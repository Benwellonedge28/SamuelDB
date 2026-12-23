//! Private ordered-cell staging and exact stable permutation. Source drain
//! and final result authority remain Transaction and Core respectively.
use crate::{
    execution::{
        filter::{filter, FilterDecision},
        operator::{InputCell, StagedProjection},
    },
    expression::{invalid, FieldBinding},
    parameter::{count, Domain},
    physical_plan::ReferencePlan,
    statement::Order1Statement,
};
use core::cmp::Ordering;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_numeric::integer_cmp;
use samueldb_resource::{AttemptLineage, ChargedBuffer, Dimension, Quantities, RequestGrant};
use samueldb_transaction::{
    release_q0_row, release_q0_rows, Q0OrderCheckpoint, Q0OrderScanner, Q0Row,
};
use samueldb_types::{DeclaredType, RecordLayout, Value};
fn corrupt() -> G1vError {
    G1vError::refusal(ErrorCode::Corrupt, OperationPhase::Validation)
}
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
struct StageRow<'a> {
    key: Value<'a>,
    row: Q0Row<'a>,
}
impl StageRow<'_> {
    fn release_checked(self) -> Result<()> {
        self.key.release_checked().and(release_q0_row(self.row))
    }
}
/// Owning private stage returned only through the registered order evaluator.
/// Fields, accepted keys, ordinal (vector index), and grants are inaccessible
/// to callers. Stage construction is not proof of exhaustion or drain.
pub struct OrderStage<'a> {
    lineage: AttemptLineage<'a>,
    ranking_domain: Domain,
    rows: ChargedBuffer<'a, Vec<StageRow<'a>>>,
    index_grant: Option<RequestGrant<'a>>,
    output_grant: RequestGrant<'a>,
}
fn rows_bound<T>(capacity: u64) -> Result<Quantities> {
    let bytes = capacity
        .checked_mul(count(core::mem::size_of::<T>())?)
        .ok_or_else(overflow)?;
    let retained = bytes
        .checked_add(count(core::mem::size_of::<Vec<T>>())?)
        .ok_or_else(overflow)?;
    Ok(Quantities::ZERO
        .with(Dimension::MemoryBytes, bytes)
        .with(Dimension::RetainedBytes, retained)
        .with(Dimension::BufferedRows, capacity))
}
fn index_bound(capacity: u64) -> Result<Quantities> {
    let bytes = capacity
        .checked_mul(count(core::mem::size_of::<usize>())?)
        .and_then(|n| n.checked_mul(2))
        .ok_or_else(overflow)?;
    Ok(Quantities::ZERO
        .with(Dimension::MemoryBytes, bytes)
        .with(Dimension::RetainedBytes, bytes))
}
pub(super) fn ranking_domain(
    layout: &RecordLayout<'_, '_, '_>,
    id: [u8; 16],
    g: &mut RequestGrant<'_>,
) -> Result<Domain> {
    let mut domain = None;
    for f in layout.fields() {
        g.consume_work(1)?;
        if f.field_id() == id {
            if f.declared() != DeclaredType::Integer {
                return Err(invalid());
            }
            if domain
                .replace(Domain {
                    declared: f.declared(),
                    nullable: f.nullable(),
                })
                .is_some()
            {
                return Err(corrupt());
            }
        }
    }
    domain.ok_or_else(denied)
}
impl<'a> OrderStage<'a> {
    pub(super) fn prepare(
        req: &Order1Statement<'_, '_, 'a>,
        layout: &RecordLayout<'_, 'a, '_>,
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !lineage.matches_grant(g) {
            return Err(denied());
        }
        let ranking_domain = ranking_domain(layout, req.ranking, g)?;
        let stage_bound = rows_bound::<StageRow<'a>>(req.stage_capacity)?;
        let output_min = rows_bound::<Q0Row<'a>>(req.stage_capacity)?;
        if !output_min.fits(req.output_entitlement) {
            return Err(exhausted());
        }
        // Capacity and disjoint output/index backing entitlement are admitted
        // before physical source acquisition; no growth or capacity guessing.
        let output_grant = g.split(req.output_entitlement)?;
        let index_grant = if req.stage_capacity >= 2 {
            match index_bound(req.stage_capacity).and_then(|b| g.split(b)) {
                Ok(grant) => Some(grant),
                Err(e) => return output_grant.release_checked().and(Err(e)),
            }
        } else {
            None
        };
        let rows = match g
            .split(stage_bound)
            .and_then(|g| g.try_vector(req.stage_capacity))
        {
            Ok(v) => v,
            Err(e) => {
                return release_index(index_grant)
                    .and(output_grant.release_checked())
                    .and(Err(e))
            }
        };
        Ok(Self {
            lineage,
            ranking_domain,
            rows,
            index_grant,
            output_grant,
        })
    }
    pub(super) fn release_checked(self) -> Result<()> {
        let Self {
            rows,
            index_grant,
            output_grant,
            ..
        } = self;
        release_stage_rows(rows)
            .and(release_index(index_grant))
            .and(output_grant.release_checked())
    }
    fn consistent(&self, lineage: AttemptLineage<'a>, g: &RequestGrant<'a>) -> bool {
        lineage.matches_grant(g)
            && self.lineage.matches_grant(g)
            && self.lineage.matches_buffer(&self.rows)
            && lineage.matches_buffer(&self.rows)
            && lineage.matches_grant(&self.output_grant)
            && self
                .index_grant
                .as_ref()
                .is_none_or(|x| lineage.matches_grant(x))
    }
}
fn release_index(index: Option<RequestGrant<'_>>) -> Result<()> {
    index.map_or(Ok(()), RequestGrant::release_checked)
}
fn release_stage_rows(mut rows: ChargedBuffer<'_, Vec<StageRow<'_>>>) -> Result<()> {
    let mut settled = Ok(());
    while let Some(i) = rows.as_slice().len().checked_sub(1) {
        let row = rows.swap_remove_owned(i).ok_or_else(corrupt)?;
        settled = settled.and(row.release_checked())
    }
    settled.and(rows.release_checked())
}
fn copy_projection<'a>(
    bindings: &[FieldBinding],
    values: &[&Value<'a>],
    g: &mut RequestGrant<'a>,
) -> Result<Q0Row<'a>> {
    if bindings.len() != values.len() {
        return Err(corrupt());
    }
    let mut inputs = g.try_retained_vector::<InputCell<'_, 'a>>(count(bindings.len())?)?;
    let prepared = (|| {
        for (binding, value) in bindings.iter().zip(values) {
            g.consume_work(1)?;
            inputs.try_push(InputCell {
                field: binding.id,
                value,
            })?;
        }
        StagedProjection::stage(bindings, inputs.as_slice(), g)
    })();
    let settled = inputs.release_checked();
    match (prepared, settled) {
        (Ok(p), Ok(())) => Ok(p.into_cells()),
        (Err(e), Ok(())) => Err(e),
        (Ok(p), Err(e)) => p.release_checked().and(Err(e)),
        (_, Err(e)) => Err(e),
    }
}
pub(super) fn collect<'a>(
    plan: &ReferencePlan<'_, '_, 'a>,
    mut stage: OrderStage<'a>,
    scan: &mut dyn Q0OrderScanner<'a>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<OrderStage<'a>> {
    let result = (|| {
        if !stage.consistent(lineage, g) {
            return Err(denied());
        }
        scan.checkpoint()?;
        let physical = scan.row_bound();
        let mut seen = 0u64;
        let logical = plan.logical();
        while let Some(row) = scan.next(g)? {
            // Lending owner row is settled on every path, including capacity failure
            // before any key/projection copy in the accepted stage.
            let prepared = (|| {
                seen = seen.checked_add(1).ok_or_else(overflow)?;
                if seen > physical {
                    return Err(corrupt());
                }
                let selected = match logical.predicate() {
                    Some(predicate) => {
                        filter(predicate, row.predicate(), g)? == FilterDecision::Retain
                    }
                    None => {
                        if !row.predicate().is_empty() {
                            return Err(corrupt());
                        }
                        true
                    }
                };
                if !selected {
                    return Ok(None);
                }
                if stage.rows.as_slice().len() == stage.rows.capacity() {
                    return Err(exhausted());
                }
                stage.ranking_domain.validate(row.ranking())?;
                if !row.ranking().same_ledger(g) {
                    return Err(denied());
                }
                let key = row.ranking().copy_charged(g)?;
                match copy_projection(logical.projection(), row.projection(), g) {
                    Ok(row) => Ok(Some(StageRow { key, row })),
                    Err(e) => key.release_checked().and(Err(e)),
                }
            })();
            let drained = row.release_checked();
            let prepared = match (prepared, drained) {
                (Ok(row), Ok(())) => row,
                (Err(e), Ok(())) => return Err(e),
                (Ok(Some(row)), Err(e)) => return row.release_checked().and(Err(e)),
                (_, Err(e)) => return Err(e),
            };
            if let Err(e) = scan.checkpoint() {
                if let Some(row) = prepared {
                    row.release_checked()?
                }
                return Err(e);
            }
            if let Some(row) = prepared {
                if let Err(row) = stage.rows.try_push_owned(row) {
                    row.release_checked()?;
                    return Err(exhausted());
                }
            }
        }
        if seen != physical {
            return Err(corrupt());
        }
        scan.checkpoint()
    })();
    match result {
        Ok(()) => Ok(stage),
        Err(e) => stage.release_checked().and(Err(e)),
    }
}
fn rank(
    a: &StageRow<'_>,
    ai: usize,
    b: &StageRow<'_>,
    bi: usize,
    g: &mut RequestGrant<'_>,
) -> Result<Ordering> {
    g.consume_work(1)?;
    let order = match (&a.key, &b.key) {
        (Value::Null, Value::Null) => Ordering::Equal,
        (Value::Null, Value::Integer(_)) => Ordering::Greater,
        (Value::Integer(_), Value::Null) => Ordering::Less,
        (Value::Integer(x), Value::Integer(y)) => integer_cmp(x, y, g)?,
        _ => return Err(corrupt()),
    };
    Ok(order.then_with(|| ai.cmp(&bi)))
}
fn endpoints(l: usize, w: usize, n: usize) -> Result<(usize, usize)> {
    let a = l
        .checked_add(w.min(n.checked_sub(l).ok_or_else(overflow)?))
        .ok_or_else(overflow)?;
    let b = a
        .checked_add(w.min(n.checked_sub(a).ok_or_else(overflow)?))
        .ok_or_else(overflow)?;
    Ok((a, b))
}
fn next_width(w: usize, n: usize) -> Result<usize> {
    w.checked_add(w.min(n.checked_sub(w).ok_or_else(overflow)?))
        .ok_or_else(overflow)
}
fn merge_pass<'a>(
    rows: &[StageRow<'a>],
    input: &[usize],
    scratch: &mut ChargedBuffer<'a, Vec<usize>>,
    width: usize,
    checkpoint: &dyn Q0OrderCheckpoint,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    let n = rows.len();
    if input.len() != n
        || width == 0
        || width >= n
        || (!scratch.as_slice().is_empty() && scratch.as_slice().len() != n)
    {
        return Err(corrupt());
    }
    let mut l = 0usize;
    let mut written = 0usize;
    while l < n {
        let (a, b) = endpoints(l, width, n)?;
        if b <= l {
            return Err(corrupt());
        }
        let (mut i, mut j) = (l, a);
        while i < a || j < b {
            checkpoint.checkpoint()?;
            g.consume_work(1)?;
            let index = if j == b {
                let index = *input.get(i).ok_or_else(corrupt)?;
                i = i.checked_add(1).ok_or_else(overflow)?;
                index
            } else if i == a {
                let index = *input.get(j).ok_or_else(corrupt)?;
                j = j.checked_add(1).ok_or_else(overflow)?;
                index
            } else {
                let x = *input.get(i).ok_or_else(corrupt)?;
                let y = *input.get(j).ok_or_else(corrupt)?;
                if rank(
                    rows.get(x).ok_or_else(corrupt)?,
                    x,
                    rows.get(y).ok_or_else(corrupt)?,
                    y,
                    g,
                )? != Ordering::Greater
                {
                    i = i.checked_add(1).ok_or_else(overflow)?;
                    x
                } else {
                    j = j.checked_add(1).ok_or_else(overflow)?;
                    y
                }
            };
            if index >= n {
                return Err(corrupt());
            }
            g.consume_work(1)?;
            if written == scratch.as_slice().len() {
                scratch.try_push(index)?
            } else {
                *scratch
                    .as_mut_slice()
                    .get_mut(written)
                    .ok_or_else(corrupt)? = index
            }
            written = written.checked_add(1).ok_or_else(overflow)?;
        }
        if written != b {
            return Err(corrupt());
        }
        l = b;
    }
    if written != n || scratch.as_slice().len() != n {
        return Err(corrupt());
    }
    checkpoint.checkpoint()
}
enum Permutation<'a> {
    Identity,
    Explicit(ChargedBuffer<'a, Vec<usize>>),
}
impl Permutation<'_> {
    fn index(&self, i: usize) -> Result<usize> {
        match self {
            Self::Identity => Ok(i),
            Self::Explicit(b) => b.as_slice().get(i).copied().ok_or_else(corrupt),
        }
    }
    fn release_checked(self) -> Result<()> {
        match self {
            Self::Identity => Ok(()),
            Self::Explicit(b) => b.release_checked(),
        }
    }
}
fn permutation<'a>(
    rows: &[StageRow<'a>],
    index: &mut Option<RequestGrant<'a>>,
    checkpoint: &dyn Q0OrderCheckpoint,
    g: &mut RequestGrant<'a>,
) -> Result<Permutation<'a>> {
    let n = rows.len();
    checkpoint.checkpoint()?;
    if n <= 1 {
        return Ok(Permutation::Identity);
    }
    let index = index.as_mut().ok_or_else(exhausted)?;
    let mut input = index.try_retained_vector::<usize>(count(n)?)?;
    let mut scratch = match index.try_retained_vector::<usize>(count(n)?) {
        Ok(v) => v,
        Err(e) => return input.release_checked().and(Err(e)),
    };
    let result = (|| {
        // Both exact measured capacities are now admitted, neither initialized
        // length is inferred from capacity.
        for i in 0..n {
            checkpoint.checkpoint()?;
            g.consume_work(1)?;
            input.try_push(i)?;
        }
        let mut width = 1usize;
        while width < n {
            merge_pass(rows, input.as_slice(), &mut scratch, width, checkpoint, g)?;
            core::mem::swap(&mut input, &mut scratch);
            width = next_width(width, n)?;
        }
        checkpoint.checkpoint()
    })();
    match result {
        Ok(()) => match scratch.release_checked() {
            Ok(()) => Ok(Permutation::Explicit(input)),
            Err(e) => input.release_checked().and(Err(e)),
        },
        Err(e) => input
            .release_checked()
            .and(scratch.release_checked())
            .and(Err(e)),
    }
}
fn copy_output_row<'a>(
    row: &Q0Row<'a>,
    lineage: AttemptLineage<'a>,
    checkpoint: &dyn Q0OrderCheckpoint,
    g: &mut RequestGrant<'a>,
) -> Result<Q0Row<'a>> {
    if !lineage.matches_buffer(row) {
        return Err(denied());
    }
    let mut out = g.try_retained_vector(count(row.as_slice().len())?)?;
    let result = (|| {
        for cell in row.as_slice() {
            checkpoint.checkpoint()?;
            if !cell.matches_attempt(lineage) {
                return Err(denied());
            }
            let value = cell.copy_charged(g)?;
            if let Err(value) = out.try_push_owned(value) {
                return value.release_checked().and(Err(exhausted()));
            }
        }
        checkpoint.checkpoint()
    })();
    match result {
        Ok(()) => Ok(out),
        Err(e) => release_q0_row(out).and(Err(e)),
    }
}
pub(super) fn materialize<'a>(
    mut stage: OrderStage<'a>,
    checkpoint: &dyn Q0OrderCheckpoint,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>> {
    // This entry is invoked only by Transaction AFTER its original actual EOF
    // and checked drain. The checkpoint port is only a current owner check;
    // it cannot acquire another source or grant publication permission.
    if !stage.consistent(lineage, g) {
        return stage.release_checked().and(Err(denied()));
    }
    let checked = (|| {
        for row in stage.rows.as_slice() {
            checkpoint.checkpoint()?;
            g.consume_work(1)?;
            if !row.key.matches_attempt(lineage) || !lineage.matches_buffer(&row.row) {
                return Err(denied());
            }
            stage.ranking_domain.validate(&row.key)?;
        }
        Ok(())
    })();
    if let Err(e) = checked {
        return stage.release_checked().and(Err(e));
    }
    let perm = match permutation(stage.rows.as_slice(), &mut stage.index_grant, checkpoint, g) {
        Ok(v) => v,
        Err(e) => return stage.release_checked().and(Err(e)),
    };
    let result = (|| {
        checkpoint.checkpoint()?;
        let n = stage.rows.as_slice().len();
        let mut out = stage
            .output_grant
            .split(rows_bound::<Q0Row<'a>>(count(n)?)?)?
            .try_vector(count(n)?)?;
        let result = (|| {
            for i in 0..n {
                checkpoint.checkpoint()?;
                g.consume_work(1)?;
                let row = stage
                    .rows
                    .as_slice()
                    .get(perm.index(i)?)
                    .ok_or_else(corrupt)?;
                if !row.key.matches_attempt(lineage) {
                    return Err(denied());
                }
                let copied =
                    copy_output_row(&row.row, lineage, checkpoint, &mut stage.output_grant)?;
                if let Err(copied) = out.try_push_owned(copied) {
                    return release_q0_row(copied).and(Err(exhausted()));
                }
            }
            if out.as_slice().len() != n {
                return Err(corrupt());
            }
            checkpoint.checkpoint()
        })();
        match result {
            Ok(()) => Ok(out),
            Err(e) => release_q0_rows(out).and(Err(e)),
        }
    })();
    let cleanup = perm.release_checked().and(stage.release_checked());
    match (result, cleanup) {
        (Ok(out), Ok(())) => Ok(out),
        (Err(e), Ok(())) => Err(e),
        (Ok(out), Err(e)) => release_q0_rows(out).and(Err(e)),
        (_, Err(e)) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;
    use samueldb_numeric::BigInt;
    use samueldb_resource::{Estimate, ResourceLedger};
    use samueldb_types::CheckedText;
    struct Current;
    impl Q0OrderCheckpoint for Current {
        fn checkpoint(&self) -> Result<()> {
            Ok(())
        }
    }
    struct Interrupted(Cell<usize>);
    impl Q0OrderCheckpoint for Interrupted {
        fn checkpoint(&self) -> Result<()> {
            let n = self.0.get();
            if n == 0 {
                return Err(G1vError::refusal(
                    ErrorCode::Cancelled,
                    OperationPhase::Scope,
                ));
            }
            self.0.set(n - 1);
            Ok(())
        }
    }
    fn q() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::BufferedRows, 100)
            .with(Dimension::WorkUnits, 1_000_000)
            .with(Dimension::InputBytes, 1000)
    }
    fn rows<'a>(g: &mut RequestGrant<'a>) -> ChargedBuffer<'a, Vec<StageRow<'a>>> {
        let mut out = g.try_retained_rows(7).unwrap();
        for (label, key) in [
            ("A", Some(9007199254740993)),
            ("B", None),
            ("C", Some(9007199254740992)),
            ("D", Some(-1)),
            ("E", None),
            ("F", Some(9007199254740992)),
            ("G", Some(0)),
        ] {
            let key = key.map_or(Value::Null, |n| {
                Value::Integer(BigInt::from_i64(n, g).unwrap())
            });
            let mut row = g.try_retained_vector(1).unwrap();
            assert!(row
                .try_push_owned(Value::Text(CheckedText::from_str(label, g).unwrap()))
                .is_ok());
            assert!(out.try_push_owned(StageRow { key, row }).is_ok());
        }
        out
    }
    #[test]
    fn order1_exact_three_permutation_passes_and_checked_endpoints() {
        let owner = ResourceLedger::new(q());
        let mut grant = owner.admit(Estimate::known(q())).unwrap();
        let rows = rows(&mut grant);
        let mut p = grant.try_retained_vector::<usize>(7).unwrap();
        let mut scratch = grant.try_retained_vector::<usize>(7).unwrap();
        for i in 0..7 {
            p.try_push(i).unwrap()
        }
        for (width, expected) in [
            (1, [0, 1, 3, 2, 5, 4, 6]),
            (2, [3, 2, 0, 1, 6, 5, 4]),
            (4, [3, 6, 2, 5, 0, 1, 4]),
        ] {
            merge_pass(
                rows.as_slice(),
                p.as_slice(),
                &mut scratch,
                width,
                &Current,
                &mut grant,
            )
            .unwrap();
            assert_eq!(scratch.as_slice(), expected);
            core::mem::swap(&mut p, &mut scratch);
        }
        let n = usize::MAX;
        assert_eq!(endpoints(n - 5, n - 2, n).unwrap(), (n, n));
        assert_eq!(next_width(n - 2, n).unwrap(), n);
        assert!(endpoints(n, 1, n - 1).is_err());
        p.release_checked().unwrap();
        scratch.release_checked().unwrap();
        release_stage_rows(rows).unwrap();
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn order1_second_buffer_refusal_precedes_identity_or_comparison_work() {
        let owner = ResourceLedger::new(q());
        let mut grant = owner.admit(Estimate::known(q())).unwrap();
        let rows = rows(&mut grant);
        let only_one = count(7 * core::mem::size_of::<usize>()).unwrap();
        let mut index = Some(
            grant
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, only_one)
                        .with(Dimension::RetainedBytes, only_one),
                )
                .unwrap(),
        );
        let before = owner
            .snapshot()
            .unwrap()
            .consumed()
            .get(Dimension::WorkUnits);
        assert!(
            matches!(permutation(rows.as_slice(),&mut index,&Current,&mut grant),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        assert_eq!(
            owner
                .snapshot()
                .unwrap()
                .consumed()
                .get(Dimension::WorkUnits),
            before
        );
        release_index(index).unwrap();
        release_stage_rows(rows).unwrap();
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn order1_interrupted_pass_refuses_and_empty_singleton_need_no_index_buffer() {
        let owner = ResourceLedger::new(q());
        let mut grant = owner.admit(Estimate::known(q())).unwrap();
        let rows = rows(&mut grant);
        assert!(matches!(
            permutation(&[], &mut None, &Current, &mut grant),
            Ok(Permutation::Identity)
        ));
        assert!(matches!(
            permutation(&rows.as_slice()[..1], &mut None, &Current, &mut grant),
            Ok(Permutation::Identity)
        ));
        let mut index = Some(grant.split(index_bound(7).unwrap()).unwrap());
        let cancel = Interrupted(Cell::new(30));
        assert!(
            matches!(permutation(rows.as_slice(),&mut index,&cancel,&mut grant),Err(e) if e.code()==ErrorCode::Cancelled)
        );
        release_index(index).unwrap();
        release_stage_rows(rows).unwrap();
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn order1_materialization_retains_only_independent_projection_backing() {
        let total = q();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let (mut grant, lineage) = root.split_attempt(total).unwrap();
        let rows = rows(&mut grant);
        let output = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100_000)
            .with(Dimension::RetainedBytes, 100_000)
            .with(Dimension::BufferedRows, 7)
            .with(Dimension::WorkUnits, 1000)
            .with(Dimension::InputBytes, 100);
        let output_grant = grant.split(output).unwrap();
        let index_grant = Some(grant.split(index_bound(7).unwrap()).unwrap());
        let stage = OrderStage {
            lineage,
            ranking_domain: Domain {
                declared: DeclaredType::Integer,
                nullable: true,
            },
            rows,
            index_grant,
            output_grant,
        };
        let result = match materialize(stage, &Current, lineage, &mut grant) {
            Ok(v) => v,
            Err(e) => panic!("materialize: {e:?}"),
        };
        assert!(lineage.matches_buffer(&result));
        for (row, label) in result
            .as_slice()
            .iter()
            .zip(["D", "G", "C", "F", "A", "B", "E"])
        {
            assert_eq!(row.as_slice().len(), 1);
            assert!(lineage.matches_buffer(row));
            let Value::Text(value) = &row.as_slice()[0] else {
                panic!("not projected text")
            };
            assert_eq!(value.as_str(&mut grant).unwrap(), label);
        }
        grant.release_checked().unwrap();
        root.release_checked().unwrap();
        assert!(
            owner
                .snapshot()
                .unwrap()
                .held()
                .get(Dimension::RetainedBytes)
                > 0
        );
        release_q0_rows(result).unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
