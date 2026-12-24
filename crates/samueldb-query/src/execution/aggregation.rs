//! Exact global AGG0 private reducer and positional result staging. Only the
//! registered original Transaction scanner and Core final-transfer gate
//! provide source completion and release authority.
#[cfg(feature = "agg0-global")]
use crate::statement::Agg0Statement;
#[cfg(feature = "agg0-grouped")]
use crate::statement::Group0Statement;
use crate::{
    expression::invalid,
    parameter::{count, Domain},
    statement::Agg0Reducer,
};
#[cfg(feature = "agg0-grouped")]
use core::cmp::Ordering;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "agg0-grouped")]
use samueldb_numeric::integer_cmp;
use samueldb_numeric::{integer_add, BigInt, Sign};
use samueldb_resource::{AttemptLineage, ChargedBuffer, Dimension, Quantities, RequestGrant};
#[cfg(feature = "agg0-global")]
use samueldb_transaction::Q0AggregateScanner;
#[cfg(feature = "agg0-grouped")]
use samueldb_transaction::Q0GroupedScanner;
use samueldb_transaction::{release_q0_row, Q0Row};
use samueldb_types::{DeclaredType, RecordLayout, Value};

fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}

fn corrupt() -> G1vError {
    G1vError::refusal(ErrorCode::Corrupt, OperationPhase::Validation)
}

/// Positional roles are resolved and authorized outside this module. A role
/// index addresses the owner's unique projected input fields, not a FieldId.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reducer {
    CountRows,
    CountField(usize),
    SumInteger(usize),
}

struct Slot<'a> {
    reducer: Reducer,
    domain: Option<Domain>,
    // Null is the never-seen-nonnull SUM state. Integer(0) is an actual
    // value, not absence. Counts always hold a nonnegative Integer.
    value: Value<'a>,
}

/// Owning private accumulator with no public result or permission interface.
/// Consuming each state on observe/refusal prevents continuing a partial fold.
pub(super) struct GlobalState<'a> {
    lineage: AttemptLineage<'a>,
    input_len: usize,
    slots: ChargedBuffer<'a, Vec<Slot<'a>>>,
    // One exact increment operand for count reducers only.
    one: BigInt<'a>,
}

impl<'a> GlobalState<'a> {
    /// The caller has already pre-authorized all roles and fixed their order.
    /// The domains are evidence supplied by that owner, not inferred from rows.
    pub(super) fn new(
        reducers: &[Reducer],
        domains: &[Domain],
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !lineage.matches_grant(g) {
            return Err(denied());
        }
        if reducers.is_empty() {
            return Err(invalid());
        }
        let mut has_count = false;
        for reducer in reducers {
            g.consume_work(1)?;
            match *reducer {
                Reducer::CountRows => has_count = true,
                Reducer::CountField(index) => {
                    domains.get(index).ok_or_else(invalid)?;
                    has_count = true;
                }
                Reducer::SumInteger(index) => {
                    if domains.get(index).ok_or_else(invalid)?.declared != DeclaredType::Integer {
                        return Err(invalid());
                    }
                }
            }
        }
        // Do not accept unexpected/unused source slots. No additional hidden
        // columns are needed to compute this exact reducer list.
        for index in 0..domains.len() {
            let mut used = false;
            for reducer in reducers {
                g.consume_work(1)?;
                if matches!(reducer, Reducer::CountField(i) | Reducer::SumInteger(i) if *i == index)
                {
                    used = true;
                    break;
                }
            }
            if !used {
                return Err(invalid());
            }
        }
        let slots = g.try_retained_vector(count(reducers.len())?)?;
        let mut state = Self {
            lineage,
            input_len: domains.len(),
            slots,
            one: BigInt::zero(),
        };
        let initialized = (|| {
            if has_count {
                state.one = BigInt::from_u64(1, g)?;
            }
            for reducer in reducers {
                g.consume_work(1)?;
                let domain = match *reducer {
                    Reducer::CountRows => None,
                    Reducer::CountField(i) | Reducer::SumInteger(i) => {
                        Some(*domains.get(i).ok_or_else(corrupt)?)
                    }
                };
                let value = match reducer {
                    Reducer::SumInteger(_) => Value::Null,
                    _ => Value::Integer(BigInt::zero()),
                };
                if let Err(slot) = state.slots.try_push_owned(Slot {
                    reducer: *reducer,
                    domain,
                    value,
                }) {
                    slot.value.release_checked()?;
                    return Err(corrupt());
                }
            }
            Ok(())
        })();
        match initialized {
            Ok(()) => Ok(state),
            Err(e) => {
                state.release_checked()?;
                Err(e)
            }
        }
    }

    fn validate_row(&self, row: &[&Value<'a>], g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_grant(g) || !self.lineage.matches_buffer(&self.slots) {
            return Err(denied());
        }
        if row.len() != self.input_len {
            return Err(invalid());
        }
        for slot in self.slots.as_slice() {
            g.consume_work(1)?;
            if let Reducer::CountField(i) | Reducer::SumInteger(i) = slot.reducer {
                let value = row.get(i).ok_or_else(invalid)?;
                // Source scalar storage may belong to a prior admitted
                // attempt; it must be a loan from this same ledger. All new
                // accumulators are created under the exact current lineage.
                if !value.same_ledger(g) {
                    return Err(denied());
                }
                slot.domain.ok_or_else(corrupt)?.validate(value)?;
            }
        }
        Ok(())
    }

    fn update(&mut self, row: &[&Value<'a>], g: &mut RequestGrant<'a>) -> Result<()> {
        self.validate_row(row, g)?;
        for slot in self.slots.as_mut_slice() {
            g.consume_work(1)?;
            let add = match slot.reducer {
                Reducer::CountRows => &self.one,
                Reducer::CountField(i) => match row.get(i).ok_or_else(corrupt)? {
                    Value::Null => continue,
                    _ => &self.one,
                },
                Reducer::SumInteger(i) => match row.get(i).ok_or_else(corrupt)? {
                    Value::Null => continue,
                    Value::Integer(value) => value,
                    _ => return Err(corrupt()),
                },
            };
            let next = match &slot.value {
                Value::Null if matches!(slot.reducer, Reducer::SumInteger(_)) => {
                    // Exact Numeric copy, including first nonnull zero.
                    add.copy_charged(g)?
                }
                Value::Integer(previous) => integer_add(previous, add, g)?,
                _ => return Err(corrupt()),
            };
            if !next.matches_attempt(self.lineage) {
                next.release_checked()?;
                return Err(corrupt());
            }
            let old = core::mem::replace(&mut slot.value, Value::Integer(next));
            old.release_checked()?;
        }
        Ok(())
    }

    /// Consume one authorized source occurrence exactly once as directed by
    /// the owner. This does not attest source coverage or perform cancellation.
    /// Any refusal destroys all prior/partially updated accumulator values.
    pub(super) fn observe(mut self, row: &[&Value<'a>], g: &mut RequestGrant<'a>) -> Result<Self> {
        match self.update(row, g) {
            Ok(()) => Ok(self),
            Err(e) => {
                self.release_checked()?;
                Err(e)
            }
        }
    }

    /// Stage private positional values after reaching EOF. The controlling
    /// Transaction still checks actual scanner close/drain and cannot use
    /// these staged values alone as completion or transfer evidence.
    #[cfg(feature = "agg0-global")]
    pub(super) fn stage_private_values(self, g: &mut RequestGrant<'a>) -> Result<Q0Row<'a>> {
        self.stage_values_with_prefix(None, g)
    }

    fn stage_values_with_prefix(
        mut self,
        mut prefix: Option<Value<'a>>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Q0Row<'a>> {
        if !self.lineage.matches_grant(g)
            || !self.lineage.matches_buffer(&self.slots)
            || prefix
                .as_ref()
                .is_some_and(|v| !v.matches_attempt(self.lineage))
        {
            let cleanup = prefix.map_or(Ok(()), Value::release_checked);
            return cleanup.and(self.release_checked()).and(Err(denied()));
        }
        let capacity = self
            .slots
            .as_slice()
            .len()
            .checked_add(usize::from(prefix.is_some()))
            .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))
            .and_then(count);
        let result = match capacity.and_then(|n| g.try_retained_vector(n)) {
            Ok(mut row) => {
                let staged = (|| {
                    if let Some(value) = prefix.take() {
                        // Charge the move before changing the private row.
                        if let Err(e) = g.consume_work(1) {
                            value.release_checked()?;
                            return Err(e);
                        }
                        if let Err(value) = row.try_push_owned(value) {
                            value.release_checked()?;
                            return Err(corrupt());
                        }
                    }
                    for slot in self.slots.as_mut_slice() {
                        g.consume_work(1)?;
                        if !slot.value.matches_attempt(self.lineage) {
                            return Err(corrupt());
                        }
                        let value = core::mem::replace(&mut slot.value, Value::Null);
                        if let Err(value) = row.try_push_owned(value) {
                            value.release_checked()?;
                            return Err(corrupt());
                        }
                    }
                    Ok(())
                })();
                match staged {
                    Ok(()) => Ok(row),
                    Err(e) => release_q0_row(row).and(Err(e)),
                }
            }
            Err(e) => Err(e),
        };
        let drained = prefix
            .map_or(Ok(()), Value::release_checked)
            .and(self.release_checked());
        match result {
            Ok(row) => match drained {
                Ok(()) => Ok(row),
                Err(e) => release_q0_row(row).and(Err(e)),
            },
            Err(e) => drained.and(Err(e)),
        }
    }

    pub(super) fn release_checked(mut self) -> Result<()> {
        let mut state = Ok(());
        while let Some(i) = self.slots.as_slice().len().checked_sub(1) {
            let slot = self.slots.swap_remove_owned(i).ok_or_else(corrupt)?;
            state = state.and(slot.value.release_checked());
        }
        state
            .and(self.one.release_checked())
            .and(self.slots.release_checked())
    }
}

/// The checked operand positions and domains derive only from the owner
/// authorized immutable layout, never from a candidate row or caller bytes.
struct Binding<'a> {
    reducers: ChargedBuffer<'a, Vec<Reducer>>,
    domains: ChargedBuffer<'a, Vec<Domain>>,
}
impl<'a> Binding<'a> {
    fn new(
        requested: &[Agg0Reducer],
        expected: ChargedBuffer<'a, Vec<[u8; 16]>>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let same = count(operands.len())
            .and_then(|n| g.consume_work(n))
            .and_then(|()| {
                if expected.as_slice() != operands {
                    Err(denied())
                } else {
                    Ok(())
                }
            });
        expected.release_checked().and(same)?;
        let mut domains = g.try_retained_vector(count(operands.len())?)?;
        let domain_status = (|| {
            for id in operands {
                let mut found = None;
                for f in layout.fields() {
                    g.consume_work(1)?;
                    if f.field_id() == *id {
                        found = Some(Domain {
                            declared: f.declared(),
                            nullable: f.nullable(),
                        });
                        break;
                    }
                }
                domains.try_push(found.ok_or_else(denied)?)?;
            }
            Ok(())
        })();
        if let Err(e) = domain_status {
            return domains.release_checked().and(Err(e));
        }
        let mut reducers = match count(requested.len()).and_then(|n| g.try_retained_vector(n)) {
            Ok(v) => v,
            Err(e) => return domains.release_checked().and(Err(e)),
        };
        let built = (|| {
            for reducer in requested {
                g.consume_work(1)?;
                let resolved = match reducer {
                    Agg0Reducer::CountRows => Reducer::CountRows,
                    Agg0Reducer::CountField(id) | Agg0Reducer::SumInteger(id) => {
                        let mut position = None;
                        for (i, field) in operands.iter().enumerate() {
                            g.consume_work(1)?;
                            if field == id {
                                position = Some(i);
                                break;
                            }
                        }
                        let i = position.ok_or_else(denied)?;
                        if matches!(reducer, Agg0Reducer::SumInteger(_)) {
                            if domains.as_slice().get(i).ok_or_else(corrupt)?.declared
                                != DeclaredType::Integer
                            {
                                return Err(invalid());
                            }
                            Reducer::SumInteger(i)
                        } else {
                            Reducer::CountField(i)
                        }
                    }
                };
                reducers.try_push(resolved)?;
            }
            Ok(())
        })();
        let binding = Self { reducers, domains };
        match built {
            Ok(()) => Ok(binding),
            Err(e) => binding.release_checked().and(Err(e)),
        }
    }
    fn release_checked(self) -> Result<()> {
        self.reducers
            .release_checked()
            .and(self.domains.release_checked())
    }
}

#[cfg(feature = "agg0-global")]
pub(super) fn validate<'a>(
    req: &Agg0Statement<'_, '_, 'a>,
    layout: &RecordLayout<'_, 'a, '_>,
    operands: &[[u8; 16]],
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    Binding::new(req.reducers, req.operands(g)?, layout, operands, g)?.release_checked()
}

/// Opaque synthetic identity of a position within this result only. No stored
/// FieldId or wire code. Count is nonnullable Integer, Sum nullable Integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(feature = "agg0-global")]
pub struct AggregateSlot {
    position: u64,
    nullable: bool,
}
#[cfg(feature = "agg0-global")]
impl AggregateSlot {
    pub const fn position(&self) -> u64 {
        self.position
    }
    pub const fn declared_type(&self) -> DeclaredType {
        DeclaredType::Integer
    }
    pub const fn nullable(&self) -> bool {
        self.nullable
    }
}

/// No public construction, cloning, or conversion to an ordinary query row.
/// The private tuple is independently charged and may move only after the
/// original Core gate executes the selected Transaction owner route.
///
/// ```compile_fail
/// fn clone_row(row: &samueldb_query::AggregateOutputRow<'_>) {
///     let _: samueldb_query::AggregateOutputRow<'_> = row.clone();
/// }
/// ```
#[cfg(feature = "agg0-global")]
pub struct AggregateOutputRow<'a> {
    descriptors: ChargedBuffer<'a, Vec<AggregateSlot>>,
    values: Q0Row<'a>,
}
#[cfg(feature = "agg0-global")]
impl<'a> AggregateOutputRow<'a> {
    pub fn descriptors(&self) -> &[AggregateSlot] {
        self.descriptors.as_slice()
    }
    pub fn values(&self) -> &[Value<'a>] {
        self.values.as_slice()
    }
    fn release_checked(self) -> Result<()> {
        self.descriptors
            .release_checked()
            .and(release_q0_row(self.values))
    }
}

/// Distinct type from the ordinary projection backing `Vec<Q0Row>`. One row
/// of this type contains independent descriptor and scalar backing.
#[cfg(feature = "agg0-global")]
pub type CompleteAggregate<'a> = Vec<AggregateOutputRow<'a>>;

/// Settle the exact moved output and child tickets. Never recall transferred
/// result via cancellation, never dispose the original read.
#[cfg(feature = "agg0-global")]
pub fn release_aggregate(mut result: ChargedBuffer<'_, CompleteAggregate<'_>>) -> Result<()> {
    let mut cleaned = Ok(());
    while let Some(i) = result.as_slice().len().checked_sub(1) {
        let row = result.swap_remove_owned(i).ok_or_else(corrupt)?;
        cleaned = cleaned.and(row.release_checked());
    }
    cleaned.and(result.release_checked())
}

#[cfg(feature = "agg0-global")]
fn stage<'a>(
    req: &Agg0Statement<'_, '_, 'a>,
    values: Q0Row<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, CompleteAggregate<'a>>> {
    let mut descriptors = match count(req.reducers.len()).and_then(|n| g.try_retained_vector(n)) {
        Ok(d) => d,
        Err(e) => return release_q0_row(values).and(Err(e)),
    };
    let filled = (|| {
        for (i, r) in req.reducers.iter().enumerate() {
            g.consume_work(1)?;
            descriptors.try_push(AggregateSlot {
                position: count(i)?,
                nullable: matches!(r, Agg0Reducer::SumInteger(_)),
            })?;
        }
        Ok(())
    })();
    let row = AggregateOutputRow {
        descriptors,
        values,
    };
    if let Err(e) = filled {
        return row.release_checked().and(Err(e));
    }
    let reserve = (|| {
        let bytes = count(core::mem::size_of::<AggregateOutputRow<'a>>())?;
        let retained = bytes
            .checked_add(count(core::mem::size_of::<CompleteAggregate<'a>>())?)
            .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?;
        g.split(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, bytes)
                .with(Dimension::RetainedBytes, retained)
                .with(Dimension::BufferedRows, 1),
        )?
        .try_vector(1)
    })();
    let mut result = match reserve {
        Ok(v) => v,
        Err(e) => return row.release_checked().and(Err(e)),
    };
    if let Err(row) = result.try_push_owned(row) {
        return row
            .release_checked()
            .and(result.release_checked())
            .and(Err(corrupt()));
    }
    Ok(result)
}

/// No inspection by Core or re-interpretation as source FieldIds; the
/// statically reviewed evaluator validates the full synthetic backing.
#[cfg(feature = "agg0-global")]
pub(super) fn validate_output<'a>(
    req: &Agg0Statement<'_, '_, 'a>,
    result: &ChargedBuffer<'a, CompleteAggregate<'a>>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    g.consume_work(1)?;
    if !lineage.matches_grant(g) || !lineage.matches_buffer(result) || result.as_slice().len() != 1
    {
        return Err(denied());
    }
    let row = result.as_slice().first().ok_or_else(corrupt)?;
    if !lineage.matches_buffer(&row.descriptors)
        || !lineage.matches_buffer(&row.values)
        || row.descriptors().len() != req.reducers.len()
        || row.values().len() != req.reducers.len()
    {
        return Err(denied());
    }
    for (i, ((reducer, descriptor), value)) in req
        .reducers
        .iter()
        .zip(row.descriptors())
        .zip(row.values())
        .enumerate()
    {
        g.consume_work(1)?;
        let nullable = matches!(reducer, Agg0Reducer::SumInteger(_));
        if descriptor.position() != count(i)?
            || descriptor.nullable() != nullable
            || !value.matches_attempt(lineage)
        {
            return Err(denied());
        }
        match value {
            Value::Null if nullable => (),
            Value::Integer(n) if nullable || n.sign() != Sign::Negative => (),
            _ => return Err(corrupt()),
        }
    }
    Ok(())
}

/// One original complete row scan. Structural counts are never exposed to
/// this reducer. All lending references settle
/// before checkpoint or next; current cancellation/clock/scope stays with the
/// original Transaction owner, which also closes and proves drain.
#[cfg(feature = "agg0-global")]
pub(super) fn execute<'a>(
    req: &Agg0Statement<'_, '_, 'a>,
    layout: &RecordLayout<'_, 'a, '_>,
    operands: &[[u8; 16]],
    scan: &mut dyn Q0AggregateScanner<'a>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, CompleteAggregate<'a>>> {
    scan.checkpoint()?;
    let binding = Binding::new(req.reducers, req.operands(g)?, layout, operands, g)?;
    let initialized = GlobalState::new(
        binding.reducers.as_slice(),
        binding.domains.as_slice(),
        lineage,
        g,
    );
    let cleanup = binding.release_checked();
    let mut state = match initialized {
        Ok(state) => {
            if let Err(e) = cleanup {
                return state.release_checked().and(Err(e));
            }
            state
        }
        Err(e) => return cleanup.and(Err(e)),
    };
    loop {
        let row = match scan.next(g) {
            Ok(Some(r)) => r,
            Ok(None) => break,
            Err(e) => return state.release_checked().and(Err(e)),
        };
        let next = state.observe(row.operands(), g);
        let drained = row.release_checked();
        state = match next {
            Ok(state) => {
                if let Err(e) = drained {
                    return state.release_checked().and(Err(e));
                }
                state
            }
            Err(e) => return drained.and(Err(e)),
        };
        if let Err(e) = scan.checkpoint() {
            return state.release_checked().and(Err(e));
        }
    }
    if let Err(e) = scan.checkpoint() {
        return state.release_checked().and(Err(e));
    }
    let values = state.stage_private_values(g)?;
    let result = stage(req, values, g)?;
    if let Err(e) = scan.checkpoint() {
        return release_aggregate(result).and(Err(e));
    }
    Ok(result)
}

// The GROUP0 subprofile owns one fixed, measured charged table of entries.
// All shifts happen over initialized elements only and never allocate or
// compare. The renderer walks this existing ascending table without sorting.
#[cfg(feature = "agg0-grouped")]
struct GroupEntry<'a> {
    key: Option<Value<'a>>,
    state: Option<GlobalState<'a>>,
}
#[cfg(feature = "agg0-grouped")]
impl GroupEntry<'_> {
    fn release_checked(self) -> Result<()> {
        self.key
            .map_or(Ok(()), Value::release_checked)
            .and(self.state.map_or(Ok(()), GlobalState::release_checked))
    }
}

#[cfg(feature = "agg0-grouped")]
fn key_cmp(a: &Value<'_>, b: &Value<'_>, g: &mut RequestGrant<'_>) -> Result<Ordering> {
    g.consume_work(1)?;
    match (a, b) {
        (Value::Null, Value::Null) => Ok(Ordering::Equal),
        (Value::Null, Value::Integer(_)) => Ok(Ordering::Greater),
        (Value::Integer(_), Value::Null) => Ok(Ordering::Less),
        (Value::Integer(a), Value::Integer(b)) => integer_cmp(a, b, g),
        _ => Err(invalid()),
    }
}

#[cfg(feature = "agg0-grouped")]
struct GroupTable<'a> {
    entries: ChargedBuffer<'a, Vec<GroupEntry<'a>>>,
    lineage: AttemptLineage<'a>,
    limit: u64,
}
#[cfg(feature = "agg0-grouped")]
impl<'a> GroupTable<'a> {
    fn new(limit: u64, lineage: AttemptLineage<'a>, g: &mut RequestGrant<'a>) -> Result<Self> {
        if !lineage.matches_grant(g) {
            return Err(denied());
        }
        let entries = g.try_retained_vector(limit)?;
        let capacity = count(entries.capacity());
        match capacity {
            Ok(measured) if measured == limit && lineage.matches_buffer(&entries) => Ok(Self {
                entries,
                lineage,
                limit,
            }),
            Ok(_) => entries.release_checked().and(Err(corrupt())),
            Err(e) => entries.release_checked().and(Err(e)),
        }
    }
    // A checked lower-bound; no infallible comparator or skipped work.
    fn locate(&self, key: &Value<'a>, g: &mut RequestGrant<'a>) -> Result<(usize, bool)> {
        let mut low = 0usize;
        let mut high = self.entries.as_slice().len();
        while low < high {
            g.consume_work(1)?;
            let mid = low
                .checked_add(high.checked_sub(low).ok_or_else(corrupt)? / 2)
                .ok_or_else(corrupt)?;
            let entry = self.entries.as_slice().get(mid).ok_or_else(corrupt)?;
            let entry_key = entry.key.as_ref().ok_or_else(corrupt)?;
            if !entry_key.matches_attempt(self.lineage) {
                return Err(denied());
            }
            match key_cmp(entry_key, key, g)? {
                Ordering::Less => low = mid.checked_add(1).ok_or_else(corrupt)?,
                _ => high = mid,
            }
        }
        let found = if let Some(entry) = self.entries.as_slice().get(low) {
            let entry_key = entry.key.as_ref().ok_or_else(corrupt)?;
            if !entry_key.matches_attempt(self.lineage) {
                return Err(denied());
            }
            key_cmp(entry_key, key, g)? == Ordering::Equal
        } else {
            false
        };
        Ok((low, found))
    }
    fn observe_inner(
        &mut self,
        key: &Value<'a>,
        operands: &[&Value<'a>],
        binding: &Binding<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.lineage.matches_grant(g)
            || !self.lineage.matches_buffer(&self.entries)
            || !self.lineage.matches_buffer(&binding.reducers)
            || !self.lineage.matches_buffer(&binding.domains)
            || !key.same_ledger(g)
        {
            return Err(denied());
        }
        g.consume_work(1)?;
        if !matches!(key, Value::Null | Value::Integer(_)) {
            return Err(invalid());
        }
        let (index, found) = self.locate(key, g)?;
        if found {
            let entry = self
                .entries
                .as_mut_slice()
                .get_mut(index)
                .ok_or_else(corrupt)?;
            let state = entry.state.take().ok_or_else(corrupt)?;
            entry.state = Some(state.observe(operands, g)?);
            return Ok(());
        }
        let len = self.entries.as_slice().len();
        let next = len
            .checked_add(1)
            .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?;
        if count(next)? > self.limit || next > self.entries.capacity() {
            return Err(G1vError::budget_exceeded(OperationPhase::Admission));
        }
        // Reserve every shift's work and the new entry/key/reducer backing
        // before moving any existing entry. No table growth is permitted.
        let shift = len.checked_sub(index).ok_or_else(corrupt)?;
        g.consume_work(
            count(shift)?
                .checked_add(1)
                .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?,
        )?;
        let key = key.copy_charged(g)?;
        if !key.matches_attempt(self.lineage) {
            key.release_checked()?;
            return Err(denied());
        }
        let state = match GlobalState::new(
            binding.reducers.as_slice(),
            binding.domains.as_slice(),
            self.lineage,
            g,
        )
        .and_then(|state| state.observe(operands, g))
        {
            Ok(s) => s,
            Err(e) => return key.release_checked().and(Err(e)),
        };
        let entry = GroupEntry {
            key: Some(key),
            state: Some(state),
        };
        if let Err(entry) = self.entries.try_push_owned(entry) {
            return entry.release_checked().and(Err(corrupt()));
        }
        // Proof: index<=len, initialized span len+1<=measured capacity.
        // Exactly len-index adjacent swaps. No arbitrary comparator, allocator,
        // cloning, user callback, nested release or final sort.
        for i in (index..len).rev() {
            self.entries.as_mut_slice().swap(i, i + 1);
        }
        Ok(())
    }
    /// Consume on every row; refusal drains existing prefix and any partial
    /// private reducer state. No failing state remains reusable.
    fn observe(
        mut self,
        key: &Value<'a>,
        operands: &[&Value<'a>],
        binding: &Binding<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        match self.observe_inner(key, operands, binding, g) {
            Ok(()) => Ok(self),
            Err(e) => self.release_checked().and(Err(e)),
        }
    }
    fn release_checked(mut self) -> Result<()> {
        let mut released = Ok(());
        while let Some(i) = self.entries.as_slice().len().checked_sub(1) {
            let entry = self.entries.swap_remove_owned(i).ok_or_else(corrupt)?;
            released = released.and(entry.release_checked());
        }
        released.and(self.entries.release_checked())
    }
}

/// Move-only private preflight state, owned by the exact selected grouped
/// evaluator. Construction does not prove source access, EOF or transfer.
#[cfg(feature = "agg0-grouped")]
pub struct Group0Prepared<'a> {
    table: GroupTable<'a>,
    binding: Binding<'a>,
    requested: ChargedBuffer<'a, Vec<Agg0Reducer>>,
    operands: ChargedBuffer<'a, Vec<[u8; 16]>>,
    key: [u8; 16],
}
#[cfg(feature = "agg0-grouped")]
impl Group0Prepared<'_> {
    pub(super) fn release_checked(self) -> Result<()> {
        self.table
            .release_checked()
            .and(self.binding.release_checked())
            .and(self.requested.release_checked())
            .and(self.operands.release_checked())
    }
}

#[cfg(feature = "agg0-grouped")]
fn copy_requested<'a, T: Copy>(
    input: &[T],
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<T>>> {
    let mut output = g.try_retained_vector(count(input.len())?)?;
    let filled = (|| {
        for item in input {
            g.consume_work(1)?;
            output.try_push(*item)?;
        }
        Ok(())
    })();
    match filled {
        Ok(()) => Ok(output),
        Err(e) => output.release_checked().and(Err(e)),
    }
}

/// Performed on the preauthorized pinned group/operand descriptor before
/// Transaction opens the physical source. The measured table capacity is
/// fixed here, never enlarged even if later rows contain a new key.
#[cfg(feature = "agg0-grouped")]
pub(super) fn prepare_grouped<'a>(
    req: &Group0Statement<'_, '_, 'a>,
    layout: &RecordLayout<'_, 'a, '_>,
    operands: &[[u8; 16]],
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<Group0Prepared<'a>> {
    if !lineage.matches_grant(g) {
        return Err(denied());
    }
    let mut key_domain = None;
    for field in layout.fields() {
        g.consume_work(1)?;
        if field.field_id() == req.key {
            key_domain = Some(Domain {
                declared: field.declared(),
                nullable: field.nullable(),
            });
            break;
        }
    }
    let key_domain = key_domain.ok_or_else(denied)?;
    if key_domain.declared != DeclaredType::Integer || !key_domain.nullable {
        return Err(invalid());
    }
    let binding = Binding::new(req.reducers, req.operands(g)?, layout, operands, g)?;
    let requested = match copy_requested(req.reducers, g) {
        Ok(v) => v,
        Err(e) => return binding.release_checked().and(Err(e)),
    };
    let operand_snapshot = match copy_requested(operands, g) {
        Ok(v) => v,
        Err(e) => {
            return requested
                .release_checked()
                .and(binding.release_checked())
                .and(Err(e))
        }
    };
    let table = match GroupTable::new(req.group_capacity, lineage, g) {
        Ok(t) => t,
        Err(e) => {
            return operand_snapshot
                .release_checked()
                .and(requested.release_checked())
                .and(binding.release_checked())
                .and(Err(e))
        }
    };
    Ok(Group0Prepared {
        table,
        binding,
        requested,
        operands: operand_snapshot,
        key: req.key,
    })
}

/// Synthetic ordered descriptor (key first, then reducer slots). No source
/// FieldId; typed nullable Integer key and SUM, nonnullable Integer counts.
#[cfg(feature = "agg0-grouped")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group0Slot {
    position: u64,
    nullable: bool,
}
#[cfg(feature = "agg0-grouped")]
impl Group0Slot {
    pub const fn position(&self) -> u64 {
        self.position
    }
    pub const fn declared_type(&self) -> DeclaredType {
        DeclaredType::Integer
    }
    pub const fn nullable(&self) -> bool {
        self.nullable
    }
}

/// No publicly constructible or clonable row, and not an ordinary Q0Row.
///
/// ```compile_fail
/// fn clone_row(row: &samueldb_query::GroupedOutputRow<'_>) {
///     let _: samueldb_query::GroupedOutputRow<'_> = row.clone();
/// }
/// ```
#[cfg(feature = "agg0-grouped")]
pub struct GroupedOutputRow<'a> {
    values: Q0Row<'a>,
}
#[cfg(feature = "agg0-grouped")]
impl<'a> GroupedOutputRow<'a> {
    pub fn values(&self) -> &[Value<'a>] {
        self.values.as_slice()
    }
}

/// One independent result-envelope carries the schema even for zero groups.
/// Its rows are key-ordered; private metadata is not a synthetic data row.
#[cfg(feature = "agg0-grouped")]
pub struct GroupedAggregateResult<'a> {
    descriptors: ChargedBuffer<'a, Vec<Group0Slot>>,
    rows: ChargedBuffer<'a, Vec<GroupedOutputRow<'a>>>,
}
#[cfg(feature = "agg0-grouped")]
impl<'a> GroupedAggregateResult<'a> {
    pub fn descriptors(&self) -> &[Group0Slot] {
        self.descriptors.as_slice()
    }
    pub fn rows(&self) -> &[GroupedOutputRow<'a>] {
        self.rows.as_slice()
    }
    fn release_checked(self) -> Result<()> {
        self.descriptors
            .release_checked()
            .and(release_grouped_rows(self.rows))
    }
}
#[cfg(feature = "agg0-grouped")]
pub type CompleteGroupedAggregate<'a> = Vec<GroupedAggregateResult<'a>>;

#[cfg(feature = "agg0-grouped")]
fn release_grouped_rows(mut rows: ChargedBuffer<'_, Vec<GroupedOutputRow<'_>>>) -> Result<()> {
    let mut clean = Ok(());
    while let Some(i) = rows.as_slice().len().checked_sub(1) {
        let row = rows.swap_remove_owned(i).ok_or_else(corrupt)?;
        clean = clean.and(release_q0_row(row.values));
    }
    clean.and(rows.release_checked())
}
#[cfg(feature = "agg0-grouped")]
pub fn release_grouped_aggregate(
    mut result: ChargedBuffer<'_, CompleteGroupedAggregate<'_>>,
) -> Result<()> {
    let mut clean = Ok(());
    while let Some(i) = result.as_slice().len().checked_sub(1) {
        let envelope = result.swap_remove_owned(i).ok_or_else(corrupt)?;
        clean = clean.and(envelope.release_checked());
    }
    clean.and(result.release_checked())
}

#[cfg(feature = "agg0-grouped")]
fn reserve_grouped_rows<'a>(
    n: u64,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<GroupedOutputRow<'a>>>> {
    let bytes = n
        .checked_mul(count(core::mem::size_of::<GroupedOutputRow<'a>>())?)
        .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?;
    let retained = bytes
        .checked_add(count(core::mem::size_of::<Vec<GroupedOutputRow<'a>>>())?)
        .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?;
    g.split(
        Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, retained)
            .with(Dimension::BufferedRows, n),
    )?
    .try_vector(n)
}

#[cfg(feature = "agg0-grouped")]
fn stage_grouped<'a>(
    req: &Group0Statement<'_, '_, 'a>,
    mut table: GroupTable<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, CompleteGroupedAggregate<'a>>> {
    if !table.lineage.matches_grant(g) || !table.lineage.matches_buffer(&table.entries) {
        return table.release_checked().and(Err(denied()));
    }
    let row_bound = count(table.entries.as_slice().len());
    let mut rows = match row_bound.and_then(|n| reserve_grouped_rows(n, g)) {
        Ok(v) => v,
        Err(e) => return table.release_checked().and(Err(e)),
    };
    let staged = (|| {
        for entry in table.entries.as_mut_slice() {
            g.consume_work(1)?;
            let key = entry.key.take().ok_or_else(corrupt)?;
            let state = match entry.state.take() {
                Some(s) => s,
                None => return key.release_checked().and(Err(corrupt())),
            };
            let values = state.stage_values_with_prefix(Some(key), g)?;
            if let Err(row) = rows.try_push_owned(GroupedOutputRow { values }) {
                return release_q0_row(row.values).and(Err(corrupt()));
            }
        }
        Ok(())
    })();
    let cleaned = table.release_checked().and(staged);
    if let Err(e) = cleaned {
        return release_grouped_rows(rows).and(Err(e));
    }
    let width = req
        .reducers
        .len()
        .checked_add(1)
        .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))
        .and_then(count);
    let mut descriptors = match width.and_then(|n| g.try_retained_vector(n)) {
        Ok(v) => v,
        Err(e) => return release_grouped_rows(rows).and(Err(e)),
    };
    let descriptor_status = (|| {
        g.consume_work(1)?;
        descriptors.try_push(Group0Slot {
            position: 0,
            nullable: true,
        })?;
        for (i, r) in req.reducers.iter().enumerate() {
            g.consume_work(1)?;
            descriptors.try_push(Group0Slot {
                position: count(i)?
                    .checked_add(1)
                    .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?,
                nullable: matches!(r, Agg0Reducer::SumInteger(_)),
            })?;
        }
        Ok(())
    })();
    let envelope = GroupedAggregateResult { descriptors, rows };
    if let Err(e) = descriptor_status {
        return envelope.release_checked().and(Err(e));
    }
    let reserve = (|| {
        let bytes = count(core::mem::size_of::<GroupedAggregateResult<'a>>())?;
        let retained = bytes
            .checked_add(count(core::mem::size_of::<CompleteGroupedAggregate<'a>>())?)
            .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?;
        g.split(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, bytes)
                .with(Dimension::RetainedBytes, retained),
        )?
        .try_vector(1)
    })();
    let mut result = match reserve {
        Ok(v) => v,
        Err(e) => return envelope.release_checked().and(Err(e)),
    };
    if let Err(envelope) = result.try_push_owned(envelope) {
        return envelope
            .release_checked()
            .and(result.release_checked())
            .and(Err(corrupt()));
    }
    Ok(result)
}

#[cfg(feature = "agg0-grouped")]
pub(super) fn validate_grouped_output<'a>(
    req: &Group0Statement<'_, '_, 'a>,
    candidate: &ChargedBuffer<'a, CompleteGroupedAggregate<'a>>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    g.consume_work(1)?;
    if !lineage.matches_grant(g)
        || !lineage.matches_buffer(candidate)
        || candidate.as_slice().len() != 1
    {
        return Err(denied());
    }
    let envelope = candidate.as_slice().first().ok_or_else(corrupt)?;
    let width = req.reducers.len().checked_add(1).ok_or_else(corrupt)?;
    if !lineage.matches_buffer(&envelope.descriptors)
        || !lineage.matches_buffer(&envelope.rows)
        || envelope.descriptors().len() != width
        || count(envelope.rows().len())? > req.group_capacity
    {
        return Err(denied());
    }
    let first = envelope.descriptors().first().ok_or_else(corrupt)?;
    if first.position() != 0 || !first.nullable() {
        return Err(corrupt());
    }
    for (i, (slot, reducer)) in envelope.descriptors()[1..]
        .iter()
        .zip(req.reducers)
        .enumerate()
    {
        g.consume_work(1)?;
        if slot.position() != count(i)?.checked_add(1).ok_or_else(corrupt)?
            || slot.nullable() != matches!(reducer, Agg0Reducer::SumInteger(_))
        {
            return Err(corrupt());
        }
    }
    let mut prior = None;
    for row in envelope.rows() {
        g.consume_work(1)?;
        if !lineage.matches_buffer(&row.values) || row.values().len() != width {
            return Err(denied());
        }
        let key = row.values().first().ok_or_else(corrupt)?;
        if !key.matches_attempt(lineage) || !matches!(key, Value::Null | Value::Integer(_)) {
            return Err(denied());
        }
        if let Some(p) = prior {
            if key_cmp(p, key, g)? != Ordering::Less {
                return Err(corrupt());
            }
        }
        prior = Some(key);
        for (value, reducer) in row.values()[1..].iter().zip(req.reducers) {
            g.consume_work(1)?;
            if !value.matches_attempt(lineage) {
                return Err(denied());
            }
            match (reducer, value) {
                (Agg0Reducer::SumInteger(_), Value::Integer(_) | Value::Null) => (),
                (Agg0Reducer::CountRows, Value::Integer(n)) if n.sign() == Sign::Positive => (),
                (Agg0Reducer::CountField(_), Value::Integer(n)) if n.sign() != Sign::Negative => (),
                _ => return Err(corrupt()),
            }
        }
    }
    Ok(())
}

#[cfg(feature = "agg0-grouped")]
pub(super) fn execute_grouped<'a>(
    req: &Group0Statement<'_, '_, 'a>,
    _layout: &RecordLayout<'_, 'a, '_>,
    operands: &[[u8; 16]],
    prepared: Group0Prepared<'a>,
    scan: &mut dyn Q0GroupedScanner<'a>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, CompleteGroupedAggregate<'a>>> {
    let prechecked = (|| {
        scan.checkpoint()?;
        g.consume_work(count(req.reducers.len())?)?;
        g.consume_work(count(operands.len())?)?;
        if !lineage.matches_grant(g)
            || !lineage.matches_buffer(&prepared.table.entries)
            || !lineage.matches_buffer(&prepared.requested)
            || !lineage.matches_buffer(&prepared.operands)
            || prepared.key != req.key
            || prepared.table.limit != req.group_capacity
            || prepared.requested.as_slice() != req.reducers
            || prepared.operands.as_slice() != operands
        {
            return Err(denied());
        }
        Ok(())
    })();
    if let Err(e) = prechecked {
        return prepared.release_checked().and(Err(e));
    }
    let Group0Prepared {
        mut table,
        binding,
        requested,
        operands: operand_snapshot,
        ..
    } = prepared;
    let metadata = requested
        .release_checked()
        .and(operand_snapshot.release_checked());
    if let Err(e) = metadata {
        return table
            .release_checked()
            .and(binding.release_checked())
            .and(Err(e));
    }
    // Consume the exact original group table; every lending row is settled
    // before the next owner checkpoint or physical source step.
    let folded = (|| {
        loop {
            let row = match scan.next(g) {
                Ok(Some(row)) => row,
                Ok(None) => break,
                Err(e) => return table.release_checked().and(Err(e)),
            };
            let next = table.observe(row.key(), row.operands(), &binding, g);
            let drained = row.release_checked();
            table = match next {
                Ok(t) => {
                    if let Err(e) = drained {
                        return t.release_checked().and(Err(e));
                    }
                    t
                }
                Err(e) => return drained.and(Err(e)),
            };
            if let Err(e) = scan.checkpoint() {
                return table.release_checked().and(Err(e));
            }
        }
        if let Err(e) = scan.checkpoint() {
            return table.release_checked().and(Err(e));
        }
        Ok(table)
    })();
    let clean = binding.release_checked();
    let table = match folded {
        Ok(t) => {
            if let Err(e) = clean {
                return t.release_checked().and(Err(e));
            }
            t
        }
        Err(e) => return clean.and(Err(e)),
    };
    let result = stage_grouped(req, table, g)?;
    if let Err(e) = scan.checkpoint() {
        return release_grouped_aggregate(result).and(Err(e));
    }
    Ok(result)
}

#[cfg(all(test, feature = "agg0-global"))]
mod tests {
    use super::*;
    use samueldb_numeric::{integer_cmp, parse_integer};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    const NULLABLE_INTEGER: Domain = Domain {
        declared: DeclaredType::Integer,
        nullable: true,
    };

    fn bound() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 100_000)
            .with(Dimension::RetainedBytes, 100_000)
            .with(Dimension::InputBytes, 1_000)
            .with(Dimension::WorkUnits, 100_000)
    }

    fn compare_integer(v: &Value<'_>, expected: &str, g: &mut RequestGrant<'_>) {
        let reference = parse_integer(expected.as_bytes(), g).unwrap();
        assert!(matches!(v, Value::Integer(n)
            if integer_cmp(n, &reference, g).unwrap() == core::cmp::Ordering::Equal));
        reference.release_checked().unwrap();
    }

    #[test]
    fn agg0_order_multiplicity_and_exact_null_empty_semantics() {
        let quantities = bound();
        let owner = ResourceLedger::new(quantities);
        let mut root = owner.admit(Estimate::known(quantities)).unwrap();
        let x = Value::Integer(BigInt::from_i64(3, &mut root).unwrap());
        let (mut g, lineage) = root
            .split_attempt(
                quantities
                    .with(Dimension::MemoryBytes, 30_000)
                    .with(Dimension::RetainedBytes, 30_000)
                    .with(Dimension::InputBytes, 100)
                    .with(Dimension::WorkUnits, 10_000),
            )
            .unwrap();
        let reducers = [
            Reducer::CountRows,
            Reducer::SumInteger(0),
            Reducer::CountField(0),
            Reducer::SumInteger(0),
        ];
        let scenarios: &[(&[&Value<'_>], [&str; 4])] = &[
            (&[&x, &x, &Value::Null], ["3", "6", "2", "6"]),
            (&[], ["0", "null", "0", "null"]),
            (&[&Value::Null, &Value::Null], ["2", "null", "0", "null"]),
        ];
        for (inputs, expected) in scenarios {
            let mut state =
                GlobalState::new(&reducers, &[NULLABLE_INTEGER], lineage, &mut g).unwrap();
            for &value in *inputs {
                state = state.observe(&[value], &mut g).unwrap();
            }
            let row = state.stage_private_values(&mut g).unwrap();
            assert!(lineage.matches_buffer(&row));
            assert_eq!(row.as_slice().len(), expected.len());
            for (value, text) in row.as_slice().iter().zip(expected) {
                assert!(value.matches_attempt(lineage));
                if *text == "null" {
                    assert!(matches!(value, Value::Null));
                } else {
                    compare_integer(value, text, &mut g);
                }
            }
            release_q0_row(row).unwrap();
        }
        x.release_checked().unwrap();
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn agg0_wide_signed_sum_and_wide_count_arithmetic() {
        let quantities = bound();
        let owner = ResourceLedger::new(quantities);
        let mut root = owner.admit(Estimate::known(quantities)).unwrap();
        let plus =
            Value::Integer(parse_integer(b"1267650600228229401496703205376", &mut root).unwrap());
        let minus =
            Value::Integer(parse_integer(b"-1267650600228229401496703205376", &mut root).unwrap());
        let (mut g, lineage) = root
            .split_attempt(
                quantities
                    .with(Dimension::MemoryBytes, 30_000)
                    .with(Dimension::RetainedBytes, 30_000)
                    .with(Dimension::InputBytes, 100)
                    .with(Dimension::WorkUnits, 10_000),
            )
            .unwrap();
        let reducers = [Reducer::CountRows, Reducer::SumInteger(0)];
        let mut state = GlobalState::new(&reducers, &[NULLABLE_INTEGER], lineage, &mut g).unwrap();
        // White-box arithmetic boundary, not a claim to have physically
        // visited 2^64-1 source records.
        state.slots.as_mut_slice()[0].value =
            Value::Integer(parse_integer(b"18446744073709551615", &mut g).unwrap());
        let state = state
            .observe(&[&plus], &mut g)
            .unwrap()
            .observe(&[&minus], &mut g)
            .unwrap();
        let row = state.stage_private_values(&mut g).unwrap();
        compare_integer(&row.as_slice()[0], "18446744073709551617", &mut g);
        compare_integer(&row.as_slice()[1], "0", &mut g);
        release_q0_row(row).unwrap();
        plus.release_checked().unwrap();
        minus.release_checked().unwrap();
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn agg0_invalid_or_missing_carrier_discards_prior_accumulation() {
        let quantities = bound();
        let owner = ResourceLedger::new(quantities);
        let mut root = owner.admit(Estimate::known(quantities)).unwrap();
        let input = Value::Integer(BigInt::from_i64(7, &mut root).unwrap());
        let (mut g, lineage) = root
            .split_attempt(
                quantities
                    .with(Dimension::MemoryBytes, 30_000)
                    .with(Dimension::RetainedBytes, 30_000)
                    .with(Dimension::InputBytes, 100)
                    .with(Dimension::WorkUnits, 10_000),
            )
            .unwrap();
        let reducers = [Reducer::CountRows, Reducer::SumInteger(0)];
        for wrong in [&[][..], &[&Value::Boolean(true)][..]] {
            let state = GlobalState::new(&reducers, &[NULLABLE_INTEGER], lineage, &mut g)
                .unwrap()
                .observe(&[&input], &mut g)
                .unwrap();
            assert!(matches!(state.observe(wrong, &mut g),
                Err(e) if e.code() == ErrorCode::InvalidValue));
        }
        // Integer SUM must fail admission independently of observations.
        assert!(matches!(
            GlobalState::new(&reducers, &[Domain {
                declared: DeclaredType::Decimal, nullable: true,
            }], lineage, &mut g), Err(e) if e.code() == ErrorCode::InvalidValue
        ));
        input.release_checked().unwrap();
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn agg0_exact_intermediate_refusal_never_returns_cancellation_to_zero() {
        let quantities = bound();
        let owner = ResourceLedger::new(quantities);
        let mut root = owner.admit(Estimate::known(quantities)).unwrap();
        let input =
            Value::Integer(parse_integer(b"1267650600228229401496703205376", &mut root).unwrap());
        // Reserve the accumulator slot and too few limbs to preserve first
        // nonzero input. A hypothetical later negative input cannot license
        // approximation or skipping this required intermediate.
        let bytes = count(core::mem::size_of::<Slot<'_>>()).unwrap() + 15;
        let (mut g, lineage) = root
            .split_attempt(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 100),
            )
            .unwrap();
        let state = GlobalState::new(
            &[Reducer::SumInteger(0)],
            &[NULLABLE_INTEGER],
            lineage,
            &mut g,
        )
        .unwrap();
        assert!(matches!(state.observe(&[&input], &mut g),
            Err(e) if e.code() == ErrorCode::ResourceExhausted));
        input.release_checked().unwrap();
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn agg0_partial_row_refusal_cleans_every_slot_and_output_staging() {
        let quantities = bound();
        let owner = ResourceLedger::new(quantities);
        let mut root = owner.admit(Estimate::known(quantities)).unwrap();
        let bytes = count(core::mem::size_of::<Slot<'_>>() * 2).unwrap() + 8;
        let (mut g, lineage) = root
            .split_attempt(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 100),
            )
            .unwrap();
        let reducers = [Reducer::CountRows, Reducer::CountRows];
        let state = GlobalState::new(&reducers, &[], lineage, &mut g).unwrap();
        // 4 bytes for one; 4 for first slot; no budget for second slot.
        assert!(matches!(state.observe(&[], &mut g),
            Err(e) if e.code() == ErrorCode::ResourceExhausted));
        g.release_checked().unwrap();
        let bytes = count(core::mem::size_of::<Slot<'_>>() * 2).unwrap() + 4;
        let (mut g, lineage) = root
            .split_attempt(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 100),
            )
            .unwrap();
        let state = GlobalState::new(&reducers, &[], lineage, &mut g).unwrap();
        assert!(matches!(state.stage_private_values(&mut g),
            Err(e) if e.code() == ErrorCode::ResourceExhausted));
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn agg0_state_refuses_foreign_attempt_or_input_ledger() {
        let quantities = bound();
        let owner = ResourceLedger::new(quantities);
        let other = ResourceLedger::new(quantities);
        let mut root = owner.admit(Estimate::known(quantities)).unwrap();
        let mut foreign = other.admit(Estimate::known(quantities)).unwrap();
        let foreign_value = Value::Integer(BigInt::from_i64(1, &mut foreign).unwrap());
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10_000)
            .with(Dimension::RetainedBytes, 10_000)
            .with(Dimension::WorkUnits, 1_000);
        let (mut a, a_lineage) = root.split_attempt(q).unwrap();
        let (mut b, _) = root.split_attempt(q).unwrap();
        let reducers = [Reducer::SumInteger(0)];
        let state = GlobalState::new(&reducers, &[NULLABLE_INTEGER], a_lineage, &mut a).unwrap();
        assert!(matches!(state.observe(&[&foreign_value], &mut a),
            Err(e) if e.code() == ErrorCode::Denied));
        let state = GlobalState::new(&reducers, &[NULLABLE_INTEGER], a_lineage, &mut a).unwrap();
        assert!(matches!(state.observe(&[&Value::Null], &mut b),
            Err(e) if e.code() == ErrorCode::Denied));
        let state = GlobalState::new(&reducers, &[NULLABLE_INTEGER], a_lineage, &mut a).unwrap();
        assert!(matches!(state.stage_private_values(&mut b),
            Err(e) if e.code() == ErrorCode::Denied));
        foreign_value.release_checked().unwrap();
        foreign.release_checked().unwrap();
        a.release_checked().unwrap();
        b.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(other.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn agg0_count_field_counts_false_zero_empty_and_each_other_nonnull_scalar() {
        use samueldb_numeric::{BigDecimal, BigRational};
        use samueldb_types::{CheckedBytes, CheckedText};
        let quantities = bound();
        let owner = ResourceLedger::new(quantities);
        let mut root = owner.admit(Estimate::known(quantities)).unwrap();
        let one = BigInt::from_u64(1, &mut root).unwrap();
        let values = [
            Value::Boolean(false),
            Value::Integer(BigInt::zero()),
            Value::Decimal(BigDecimal::zero()),
            Value::Rational(BigRational::new(&BigInt::zero(), &one, &mut root).unwrap()),
            Value::Text(CheckedText::from_str("", &mut root).unwrap()),
            Value::Bytes(CheckedBytes::from_bytes(b"", &mut root).unwrap()),
        ];
        let (mut g, lineage) = root
            .split_attempt(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 30_000)
                    .with(Dimension::RetainedBytes, 30_000)
                    .with(Dimension::WorkUnits, 10_000)
                    .with(Dimension::InputBytes, 100),
            )
            .unwrap();
        for value in values {
            let domain = Domain {
                declared: value.declared_type().unwrap(),
                nullable: true,
            };
            let state = GlobalState::new(&[Reducer::CountField(0)], &[domain], lineage, &mut g)
                .unwrap()
                .observe(&[&value], &mut g)
                .unwrap()
                .observe(&[&Value::Null], &mut g)
                .unwrap();
            let row = state.stage_private_values(&mut g).unwrap();
            compare_integer(&row.as_slice()[0], "1", &mut g);
            release_q0_row(row).unwrap();
            value.release_checked().unwrap();
        }
        one.release_checked().unwrap();
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn agg0_nonnullable_null_and_unreferenced_input_refuse() {
        let q = bound();
        let owner = ResourceLedger::new(q);
        let mut root = owner.admit(Estimate::known(q)).unwrap();
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        assert!(
            matches!(GlobalState::new(&[Reducer::CountRows], &[NULLABLE_INTEGER],
            lineage, &mut g), Err(e) if e.code() == ErrorCode::InvalidValue)
        );
        let state = GlobalState::new(
            &[Reducer::CountField(0)],
            &[Domain {
                declared: DeclaredType::Integer,
                nullable: false,
            }],
            lineage,
            &mut g,
        )
        .unwrap();
        assert!(matches!(state.observe(&[&Value::Null], &mut g),
            Err(e) if e.code() == ErrorCode::InvalidValue));
        assert!(matches!(GlobalState::new(&[], &[], lineage, &mut g),
            Err(e) if e.code() == ErrorCode::InvalidValue));
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn agg0_exact_intent_and_synthetic_backing_shape_are_disjoint() {
        use samueldb_model::ObjectRef;
        use samueldb_types::CheckedText;
        let quantities = bound().with(Dimension::BufferedRows, 4);
        let owner = ResourceLedger::new(quantities);
        let mut root = owner.admit(Estimate::known(quantities)).unwrap();
        for invalid in [
            "",
            "q0-reference",
            "agg0-grouped",
            "AGG0-global",
            "agg0-global ",
        ] {
            assert!(
                matches!(crate::Agg0Intent::from_selector(invalid),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        let object = ObjectRef::ExactName(CheckedText::from_str("t", &mut root).unwrap());
        let (mut g, lineage) = root
            .split_attempt(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 30_000)
                    .with(Dimension::RetainedBytes, 30_000)
                    .with(Dimension::WorkUnits, 10_000)
                    .with(Dimension::BufferedRows, 2),
            )
            .unwrap();
        let reducers = [
            Agg0Reducer::CountRows,
            Agg0Reducer::SumInteger([1; 16]),
            Agg0Reducer::CountField([1; 16]),
        ];
        let req = Agg0Statement::new(
            crate::Agg0Intent::from_selector("agg0-global").unwrap(),
            &object,
            &reducers,
        )
        .unwrap();
        let operand_ids = req.operands(&mut g).unwrap();
        assert_eq!(operand_ids.as_slice(), &[[1; 16]]);
        operand_ids.release_checked().unwrap();
        let state = GlobalState::new(
            &[
                Reducer::CountRows,
                Reducer::SumInteger(0),
                Reducer::CountField(0),
            ],
            &[NULLABLE_INTEGER],
            lineage,
            &mut g,
        )
        .unwrap();
        let values = state.stage_private_values(&mut g).unwrap();
        let mut complete = stage(&req, values, &mut g).unwrap();
        validate_output(&req, &complete, lineage, &mut g).unwrap();
        assert_eq!(complete.as_slice().len(), 1);
        let row = &mut complete.as_mut_slice()[0];
        assert_eq!(
            row.descriptors()
                .iter()
                .map(|d| (d.position(), d.declared_type(), d.nullable()))
                .collect::<Vec<_>>(),
            vec![
                (0, DeclaredType::Integer, false),
                (1, DeclaredType::Integer, true),
                (2, DeclaredType::Integer, false)
            ]
        );
        assert!(matches!(row.values()[1], Value::Null));
        row.descriptors.as_mut_slice()[0].position = 2;
        assert!(
            matches!(validate_output(&req,&complete,lineage,&mut g),Err(e) if e.code()==ErrorCode::Denied)
        );
        release_aggregate(complete).unwrap();
        g.release_checked().unwrap();
        match object {
            ObjectRef::ExactName(name) => name.release_checked().unwrap(),
            _ => unreachable!(),
        }
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn agg0_nested_sibling_ticket_cannot_be_sealed_as_complete() {
        use samueldb_model::ObjectRef;
        use samueldb_types::CheckedText;
        let q = bound().with(Dimension::BufferedRows, 4);
        let owner = ResourceLedger::new(q);
        let mut root = owner.admit(Estimate::known(q)).unwrap();
        let object = ObjectRef::ExactName(CheckedText::from_str("t", &mut root).unwrap());
        let req = Agg0Statement::new(
            crate::Agg0Intent::from_selector("agg0-global").unwrap(),
            &object,
            &[Agg0Reducer::CountRows],
        )
        .unwrap();
        let limits = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10_000)
            .with(Dimension::RetainedBytes, 10_000)
            .with(Dimension::WorkUnits, 1000)
            .with(Dimension::BufferedRows, 1);
        let (mut a, lineage) = root.split_attempt(limits).unwrap();
        let (mut b, _) = root.split_attempt(limits).unwrap();
        let mut values = a.try_retained_vector(1).unwrap();
        let foreign = Value::Integer(BigInt::from_u64(1, &mut b).unwrap());
        assert!(values.try_push_owned(foreign).is_ok());
        let complete = stage(&req, values, &mut a).unwrap();
        assert!(
            matches!(validate_output(&req,&complete,lineage,&mut a),Err(e) if e.code()==ErrorCode::Denied)
        );
        release_aggregate(complete).unwrap();
        a.release_checked().unwrap();
        b.release_checked().unwrap();
        match object {
            ObjectRef::ExactName(name) => name.release_checked().unwrap(),
            _ => unreachable!(),
        }
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(all(test, feature = "agg0-grouped"))]
mod grouped_tests {
    use super::*;
    use samueldb_model::ObjectRef;
    use samueldb_numeric::parse_integer;
    use samueldb_resource::{Estimate, ResourceLedger};
    use samueldb_types::CheckedText;
    fn budgets() -> (Quantities, Quantities) {
        let total = Quantities::ZERO
            .with(Dimension::MemoryBytes, 2_000_000)
            .with(Dimension::RetainedBytes, 2_000_000)
            .with(Dimension::WorkUnits, 2_000_000)
            .with(Dimension::InputBytes, 1000)
            .with(Dimension::BufferedRows, 100);
        let attempt = Quantities::ZERO
            .with(Dimension::MemoryBytes, 500_000)
            .with(Dimension::RetainedBytes, 500_000)
            .with(Dimension::WorkUnits, 500_000)
            .with(Dimension::InputBytes, 100)
            .with(Dimension::BufferedRows, 10);
        (total, attempt)
    }
    fn integer<'a>(s: &str, g: &mut RequestGrant<'a>) -> Value<'a> {
        Value::Integer(parse_integer(s.as_bytes(), g).unwrap())
    }
    fn exact(v: &Value<'_>, s: &str, g: &mut RequestGrant<'_>) {
        if s == "NULL" {
            assert!(matches!(v, Value::Null));
            return;
        }
        let expected = parse_integer(s.as_bytes(), g).unwrap();
        assert!(
            matches!(v,Value::Integer(n) if integer_cmp(n,&expected,g).unwrap()==Ordering::Equal)
        );
        expected.release_checked().unwrap();
    }
    fn binding<'a>(
        reducers: &[Reducer],
        domains: &[Domain],
        g: &mut RequestGrant<'a>,
    ) -> Binding<'a> {
        Binding {
            reducers: copy_requested(reducers, g).unwrap(),
            domains: copy_requested(domains, g).unwrap(),
        }
    }
    const INT: Domain = Domain {
        declared: DeclaredType::Integer,
        nullable: true,
    };
    fn finish_object(object: ObjectRef<'_, '_>) {
        match object {
            ObjectRef::ExactName(name) => name.release_checked().unwrap(),
            _ => unreachable!(),
        }
    }

    #[test]
    fn group0_exact_wide_signed_null_last_and_repeated_reducer_positions() {
        let (total, q) = budgets();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let object = ObjectRef::ExactName(CheckedText::from_str("t", &mut root).unwrap());
        let huge = integer("1267650600228229401496703205376", &mut root);
        let minus_two = integer("-2", &mut root);
        let i3 = integer("3", &mut root);
        let m3 = integer("-3", &mut root);
        let i7 = integer("7", &mut root);
        let m7 = integer("-7", &mut root);
        let spec = [
            Agg0Reducer::CountRows,
            Agg0Reducer::CountField([1; 16]),
            Agg0Reducer::SumInteger([1; 16]),
            Agg0Reducer::SumInteger([1; 16]),
        ];
        let req = Group0Statement::new(
            crate::Group0Intent::from_selector("agg0-grouped").unwrap(),
            &object,
            [2; 16],
            &spec,
            3,
        )
        .unwrap();
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        let b = binding(
            &[
                Reducer::CountRows,
                Reducer::CountField(0),
                Reducer::SumInteger(0),
                Reducer::SumInteger(0),
            ],
            &[INT],
            &mut g,
        );
        let mut table = GroupTable::new(3, lineage, &mut g).unwrap();
        for (key, operand) in [
            (&Value::Null, &Value::Null),
            (&huge, &i3),
            (&minus_two, &i7),
            (&huge, &m3),
            (&minus_two, &m7),
        ] {
            table = table.observe(key, &[operand], &b, &mut g).unwrap();
        }
        assert_eq!(table.entries.capacity(), 3);
        b.release_checked().unwrap();
        let complete = stage_grouped(&req, table, &mut g).unwrap();
        validate_grouped_output(&req, &complete, lineage, &mut g).unwrap();
        let envelope = &complete.as_slice()[0];
        let schema = envelope.descriptors();
        assert_eq!(schema.len(), 5);
        for (i, slot) in schema.iter().enumerate() {
            assert_eq!(slot.position(), i as u64);
            assert_eq!(slot.declared_type(), DeclaredType::Integer);
            assert_eq!(slot.nullable(), i == 0 || i >= 3);
        }
        let expected = [
            ["-2", "2", "2", "0", "0"],
            ["1267650600228229401496703205376", "2", "2", "0", "0"],
            ["NULL", "1", "0", "NULL", "NULL"],
        ];
        assert_eq!(envelope.rows().len(), 3);
        for (row, want) in envelope.rows().iter().zip(expected) {
            for (value, s) in row.values().iter().zip(want) {
                exact(value, s, &mut g);
            }
        }
        release_grouped_aggregate(complete).unwrap();
        for v in [huge, minus_two, i3, m3, i7, m7] {
            v.release_checked().unwrap();
        }
        finish_object(object);
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn group0_fixed_full_capacity_existing_key_updates_and_new_key_refuses() {
        let (total, q) = budgets();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let k3 = integer("3", &mut root);
        let km2 = integer("-2", &mut root);
        let k0 = integer("0", &mut root);
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        let b = binding(&[Reducer::CountRows], &[], &mut g);
        let table = GroupTable::new(2, lineage, &mut g)
            .unwrap()
            .observe(&k3, &[], &b, &mut g)
            .unwrap()
            .observe(&km2, &[], &b, &mut g)
            .unwrap()
            .observe(&k3, &[], &b, &mut g)
            .unwrap();
        assert_eq!(table.entries.capacity(), 2);
        let entries = table.entries.as_slice();
        exact(entries[0].key.as_ref().unwrap(), "-2", &mut g);
        exact(entries[1].key.as_ref().unwrap(), "3", &mut g);
        exact(
            &entries[1].state.as_ref().unwrap().slots.as_slice()[0].value,
            "2",
            &mut g,
        );
        assert!(
            matches!(table.observe(&k0,&[],&b,&mut g),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        b.release_checked().unwrap();
        for key in [k3, km2, k0] {
            key.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn group0_c_zero_empty_schema_and_first_row_refusal() {
        let (total, q) = budgets();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let object = ObjectRef::ExactName(CheckedText::from_str("t", &mut root).unwrap());
        let req = Group0Statement::new(
            crate::Group0Intent::from_selector("agg0-grouped").unwrap(),
            &object,
            [2; 16],
            &[Agg0Reducer::CountRows],
            0,
        )
        .unwrap();
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        let table = GroupTable::new(0, lineage, &mut g).unwrap();
        let complete = stage_grouped(&req, table, &mut g).unwrap();
        validate_grouped_output(&req, &complete, lineage, &mut g).unwrap();
        let envelope = &complete.as_slice()[0];
        assert_eq!(envelope.rows().len(), 0);
        assert_eq!(envelope.descriptors().len(), 2);
        assert!(envelope.descriptors()[0].nullable());
        assert!(!envelope.descriptors()[1].nullable());
        release_grouped_aggregate(complete).unwrap();
        let b = binding(&[Reducer::CountRows], &[], &mut g);
        let table = GroupTable::new(0, lineage, &mut g).unwrap();
        assert!(
            matches!(table.observe(&Value::Null,&[],&b,&mut g),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        b.release_checked().unwrap();
        finish_object(object);
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn group0_precharged_shift_and_owned_key_refusal_discard_prefix() {
        let (total, q) = budgets();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let k3 = integer("3", &mut root);
        let k5 = integer("5", &mut root);
        let k1 = integer("1", &mut root);
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        let b = binding(&[Reducer::CountRows], &[], &mut g);
        for shift_denied in [true, false] {
            let table = GroupTable::new(3, lineage, &mut g)
                .unwrap()
                .observe(&k3, &[], &b, &mut g)
                .unwrap()
                .observe(&k5, &[], &b, &mut g)
                .unwrap();
            let work_before = g.held().get(Dimension::WorkUnits);
            assert_eq!(table.locate(&k1, &mut g).unwrap(), (0, false));
            let search = work_before - g.held().get(Dimension::WorkUnits);
            // exact locate+row inspection admits comparison, one unit less
            // than shift+insert denies before any key copy; alternate grant
            // admits shift but cannot reserve a new nonzero Integer limb.
            let work = if shift_denied { search + 1 + 2 } else { 10_000 };
            let mut short = g
                .split(Quantities::ZERO.with(Dimension::WorkUnits, work))
                .unwrap();
            assert!(
                matches!(table.observe(&k1,&[],&b,&mut short),Err(e) if e.code()==ErrorCode::ResourceExhausted)
            );
            if shift_denied {
                assert_eq!(short.held().get(Dimension::WorkUnits), 2);
            }
            short.release_checked().unwrap();
        }
        b.release_checked().unwrap();
        for v in [k3, k5, k1] {
            v.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn group0_output_second_group_budget_refuses_no_prefix() {
        let (total, q) = budgets();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let object = ObjectRef::ExactName(CheckedText::from_str("t", &mut root).unwrap());
        let req = Group0Statement::new(
            crate::Group0Intent::from_selector("agg0-grouped").unwrap(),
            &object,
            [2; 16],
            &[Agg0Reducer::CountRows],
            2,
        )
        .unwrap();
        let first = integer("-1", &mut root);
        let second = integer("1", &mut root);
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        let b = binding(&[Reducer::CountRows], &[], &mut g);
        let table = GroupTable::new(2, lineage, &mut g)
            .unwrap()
            .observe(&first, &[], &b, &mut g)
            .unwrap()
            .observe(&second, &[], &b, &mut g)
            .unwrap();
        b.release_checked().unwrap();
        let bytes = count(
            2 * core::mem::size_of::<GroupedOutputRow<'_>>()
                + 2 * core::mem::size_of::<Value<'_>>(),
        )
        .unwrap();
        let mut short = g
            .split(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes + 1000)
                    .with(Dimension::BufferedRows, 2)
                    .with(Dimension::WorkUnits, 1000),
            )
            .unwrap();
        assert!(
            matches!(stage_grouped(&req,table,&mut short),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        short.release_checked().unwrap();
        for v in [first, second] {
            v.release_checked().unwrap();
        }
        finish_object(object);
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn group0_output_order_shape_and_nested_lineage_tamper_refused() {
        let (total, q) = budgets();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let object = ObjectRef::ExactName(CheckedText::from_str("t", &mut root).unwrap());
        let req = Group0Statement::new(
            crate::Group0Intent::from_selector("agg0-grouped").unwrap(),
            &object,
            [2; 16],
            &[Agg0Reducer::CountRows],
            2,
        )
        .unwrap();
        let first = integer("-1", &mut root);
        let second = integer("1", &mut root);
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        let (mut other, _) = root.split_attempt(q).unwrap();
        let b = binding(&[Reducer::CountRows], &[], &mut g);
        let table = GroupTable::new(2, lineage, &mut g)
            .unwrap()
            .observe(&first, &[], &b, &mut g)
            .unwrap()
            .observe(&second, &[], &b, &mut g)
            .unwrap();
        b.release_checked().unwrap();
        let mut result = stage_grouped(&req, table, &mut g).unwrap();
        validate_grouped_output(&req, &result, lineage, &mut g).unwrap();
        result.as_mut_slice()[0].rows.as_mut_slice().swap(0, 1);
        assert!(
            matches!(validate_grouped_output(&req,&result,lineage,&mut g),Err(e) if e.code()==ErrorCode::Corrupt)
        );
        result.as_mut_slice()[0].rows.as_mut_slice().swap(0, 1);
        let old = core::mem::replace(
            &mut result.as_mut_slice()[0].rows.as_mut_slice()[0]
                .values
                .as_mut_slice()[1],
            integer("1", &mut other),
        );
        old.release_checked().unwrap();
        assert!(
            matches!(validate_grouped_output(&req,&result,lineage,&mut g),Err(e) if e.code()==ErrorCode::Denied)
        );
        release_grouped_aggregate(result).unwrap();
        for v in [first, second] {
            v.release_checked().unwrap();
        }
        finish_object(object);
        g.release_checked().unwrap();
        other.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn group0_request_exact_selector_and_separate_same_key_operand() {
        let (total, q) = budgets();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let object = ObjectRef::ExactName(CheckedText::from_str("t", &mut root).unwrap());
        for selector in [
            "",
            "agg0-global",
            "q0-reference",
            "sql0-q0",
            "AGG0-grouped",
            "agg0-grouped ",
        ] {
            assert!(
                matches!(crate::Group0Intent::from_selector(selector),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        let intent = crate::Group0Intent::from_selector("agg0-grouped").unwrap();
        assert!(
            matches!(Group0Statement::new(intent,&object,[0;16],&[Agg0Reducer::CountRows],0),
            Err(e) if e.code()==ErrorCode::InvalidValue)
        );
        assert!(matches!(Group0Statement::new(intent,&object,[2;16],&[],0),
            Err(e) if e.code()==ErrorCode::InvalidValue));
        let count =
            Group0Statement::new(intent, &object, [2; 16], &[Agg0Reducer::CountRows], 0).unwrap();
        let same = Group0Statement::new(
            intent,
            &object,
            [2; 16],
            &[
                Agg0Reducer::CountField([2; 16]),
                Agg0Reducer::CountRows,
                Agg0Reducer::SumInteger([2; 16]),
            ],
            3,
        )
        .unwrap();
        let (mut g, _) = root.split_attempt(q).unwrap();
        let ids = count.operands(&mut g).unwrap();
        assert!(ids.as_slice().is_empty());
        ids.release_checked().unwrap();
        let ids = same.operands(&mut g).unwrap();
        assert_eq!(ids.as_slice(), &[[2; 16]]);
        ids.release_checked().unwrap();
        finish_object(object);
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
