//! Private G1-V writer overlay. Logical order uses the selected Model key
//! comparator, never CV1 bytes. The first pinned-base witness is retained
//! through every replacement; publication and terminal writer custody remain
//! with the coordinator. No durable outcome or grant issuance.
#[cfg(feature = "g1-v")]
use core::cmp::Ordering;
#[cfg(feature = "g1-v")]
use samueldb_catalog::{ObjectId, PreparedCreate};
#[cfg(feature = "g1-v")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "g1-v")]
use samueldb_model::{compare_keys, Key, ModelDescriptor, RowOrValue, StagedEffect};
#[cfg(feature = "g1-v")]
use samueldb_resource::{ChargedBuffer, RequestGrant};

#[cfg(feature = "g1-v")]
fn error(code: ErrorCode) -> G1vError {
    G1vError::refusal(code, OperationPhase::Validation)
}
#[cfg(feature = "g1-v")]
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
#[cfg(feature = "g1-v")]
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}

/// Original typed key and pinned base position; no rebase. A proposed None
/// is deletion of an originally present row, never a physical tombstone.
#[cfg(feature = "g1-v")]
pub(crate) struct DataEffect<'p, 'a> {
    pub(crate) object_id: ObjectId,
    pub(crate) key: Key<'a>,
    pub(crate) base_position: Option<u64>,
    pub(crate) proposed: Option<RowOrValue<'p, 'a>>,
}

/// The active writer owns this private state. A successful DDL is exclusive;
/// even a collapsed data stage does not switch back to pristine mode.
#[cfg(feature = "g1-v")]
pub(crate) struct Stage<'p, 'a> {
    generation: u64,
    ddl: Option<PreparedCreate<'p, 'a>>,
    data: Option<ChargedBuffer<'a, Vec<DataEffect<'p, 'a>>>>,
}
#[cfg(feature = "g1-v")]
impl<'p, 'a> Stage<'p, 'a> {
    pub(crate) const fn new() -> Self {
        Self {
            generation: 0,
            ddl: None,
            data: None,
        }
    }
    pub(crate) const fn generation(&self) -> u64 {
        self.generation
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.ddl.is_none() && self.effects().is_empty()
    }
    pub(crate) const fn can_create(&self) -> bool {
        self.generation == 0 && self.ddl.is_none() && self.data.is_none()
    }
    pub(crate) fn ddl(&self) -> Option<&PreparedCreate<'p, 'a>> {
        self.ddl.as_ref()
    }
    /// Only the coordinator's consumed Commit may transfer this candidate.
    pub(crate) fn take_ddl(&mut self) -> Option<PreparedCreate<'p, 'a>> {
        self.ddl.take()
    }
    pub(crate) fn effects(&self) -> &[DataEffect<'p, 'a>] {
        self.data.as_ref().map_or(&[], |b| b.as_slice())
    }
    /// Dispose only this detached unpublished stage. Every charged child
    /// settles before its outer buffer; first refusal remains observable.
    pub(crate) fn release_checked(self) -> Result<()> {
        let mut outcome = Ok(());
        if let Some(ddl) = self.ddl {
            outcome = ddl.release_checked();
        }
        if let Some(mut data) = self.data {
            while let Some(effect) = data.swap_remove_owned(0) {
                let key = effect.key.release_checked();
                if outcome.is_ok() {
                    outcome = key;
                }
                let value = match effect.proposed {
                    Some(RowOrValue::Row(row)) => row.release_checked(),
                    Some(RowOrValue::Value(value)) => value.release_checked(),
                    None => Ok(()),
                };
                if outcome.is_ok() {
                    outcome = value;
                }
            }
            let observed = data.release_checked();
            if outcome.is_ok() {
                outcome = observed;
            }
        }
        outcome
    }
    fn next(&self) -> Result<(u64, StagedEffect)> {
        let next = self.generation.checked_add(1).ok_or_else(overflow)?;
        Ok((next, StagedEffect::from_owner_observation(next, next)?))
    }
    pub(crate) fn stage_create(
        &mut self,
        prepared: PreparedCreate<'p, 'a>,
    ) -> Result<StagedEffect> {
        let admitted = if self.can_create() {
            self.next()
        } else {
            Err(error(ErrorCode::Constraint))
        };
        let (next, result) = match admitted {
            Ok(observation) => observation,
            Err(error) => {
                prepared
                    .release_checked()
                    .map_err(|_| crate::unavailable())?;
                return Err(error);
            }
        };
        self.ddl = Some(prepared);
        self.generation = next;
        Ok(result)
    }
    fn index(
        &self,
        desc: &ModelDescriptor<'_, 'p, 'a>,
        key: &Key<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<usize>> {
        if self.data.as_ref().is_some_and(|b| !b.same_ledger(g)) {
            return Err(error(ErrorCode::Denied));
        }
        desc.validate_key(key, g)?;
        let key_type = desc.key_descriptor()?;
        let object = desc.view().id();
        for (i, e) in self.effects().iter().enumerate() {
            g.consume_work(1)?;
            if e.object_id == object && compare_keys(key_type, &e.key, key, g)? == Ordering::Equal {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }
    pub(crate) fn find(
        &self,
        desc: &ModelDescriptor<'_, 'p, 'a>,
        key: &Key<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<&DataEffect<'p, 'a>>> {
        let index = self.index(desc, key, g)?;
        Ok(index.and_then(|i| self.effects().get(i)))
    }
    fn data_allowed(&self, base_position: Option<u64>) -> Result<()> {
        if self.ddl.is_some() {
            return Err(error(ErrorCode::Constraint));
        }
        if base_position == Some(0) {
            return Err(error(ErrorCode::InvalidValue));
        }
        Ok(())
    }
    fn append(&mut self, effect: DataEffect<'p, 'a>, g: &mut RequestGrant<'a>) -> Result<()> {
        // A growth attempt retains the complete previous stage until the
        // successor backing is admitted. No copy of unrelated typed records.
        if let Some(old) = self.data.as_mut() {
            if old.as_slice().len() < old.capacity() {
                return old.try_push_owned(effect).map_err(|_| exhausted());
            }
        }
        let count = self.effects().len().checked_add(1).ok_or_else(overflow)?;
        let mut replacement =
            g.try_retained_vector(u64::try_from(count).map_err(|_| overflow())?)?;
        // Insert the new record privately first. Resource only transfers
        // previous entries after checking work and actual capacity. Every
        // refusal therefore leaves the original stage untouched.
        replacement
            .try_push_owned(effect)
            .map_err(|_| exhausted())?;
        if let Some(old) = self.data.as_mut() {
            old.move_all_into(&mut replacement, g)?;
        }
        self.data = Some(replacement);
        Ok(())
    }
    pub(crate) fn put(
        &mut self,
        desc: &ModelDescriptor<'_, 'p, 'a>,
        key: Key<'a>,
        row: RowOrValue<'p, 'a>,
        base_position: Option<u64>,
        g: &mut RequestGrant<'a>,
    ) -> Result<StagedEffect> {
        self.data_allowed(base_position)?;
        desc.validate_value(&key, &row, g)?;
        let found = self.index(desc, &key, g)?;
        if let Some(i) = found {
            if self.effects()[i].base_position != base_position {
                return Err(error(ErrorCode::Serialization));
            }
        }
        let (next, result) = self.next()?;
        if let Some(i) = found {
            let entry = self
                .data
                .as_mut()
                .and_then(|b| b.as_mut_slice().get_mut(i))
                .ok_or_else(|| error(ErrorCode::Corrupt))?;
            entry.proposed = Some(row);
        } else {
            self.append(
                DataEffect {
                    object_id: desc.view().id(),
                    key,
                    base_position,
                    proposed: Some(row),
                },
                g,
            )?;
        }
        self.generation = next;
        Ok(result)
    }
    pub(crate) fn delete(
        &mut self,
        desc: &ModelDescriptor<'_, 'p, 'a>,
        key: Key<'a>,
        base_position: Option<u64>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<StagedEffect>> {
        self.data_allowed(base_position)?;
        let found = self.index(desc, &key, g)?;
        if let Some(i) = found {
            let current = &self.effects()[i];
            if current.base_position != base_position {
                return Err(error(ErrorCode::Serialization));
            }
            if current.proposed.is_none() {
                return Ok(None);
            }
        } else if base_position.is_none() {
            return Ok(None);
        }
        let (next, result) = self.next()?;
        if let Some(i) = found {
            let data = self
                .data
                .as_mut()
                .ok_or_else(|| error(ErrorCode::Corrupt))?;
            if base_position.is_none() {
                // Net absent→insert→delete collapses entirely. The data-mode
                // backing stays owned and the successful generation advances.
                data.swap_remove_owned(i)
                    .ok_or_else(|| error(ErrorCode::Corrupt))?;
            } else {
                data.as_mut_slice()
                    .get_mut(i)
                    .ok_or_else(|| error(ErrorCode::Corrupt))?
                    .proposed = None;
            }
        } else {
            self.append(
                DataEffect {
                    object_id: desc.view().id(),
                    key,
                    base_position,
                    proposed: None,
                },
                g,
            )?;
        }
        self.generation = next;
        Ok(Some(result))
    }
}

#[cfg(test)]
#[cfg(feature = "g1-v")]
mod tests {
    use super::*;
    #[test]
    fn exact_typed_text_and_bytes_disposal_remains_owner_charged() {
        use samueldb_model::{CheckedBytes, CheckedText, Value};
        use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 128)
            .with(Dimension::RetainedBytes, 128)
            .with(Dimension::InputBytes, 32)
            .with(Dimension::WorkUnits, 128);
        let owner = ResourceLedger::new(bounds);
        let mut g = owner.admit(Estimate::known(bounds)).unwrap();
        let t = Value::Text(CheckedText::from_str("abc", &mut g).unwrap());
        let b = Value::Bytes(CheckedBytes::from_bytes(&[0, 1], &mut g).unwrap());
        let before = owner.snapshot().unwrap().held();
        t.release_checked().unwrap();
        b.release_checked().unwrap();
        let after = owner.snapshot().unwrap().held();
        assert_eq!(
            before.get(Dimension::MemoryBytes) - after.get(Dimension::MemoryBytes),
            5
        );
        assert_eq!(
            before.get(Dimension::RetainedBytes) - after.get(Dimension::RetainedBytes),
            5
        );
        Stage::new().release_checked().unwrap();
        drop(g);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn empty_and_exhausted_generation_do_not_mint_stage() {
        let mut stage = Stage::new();
        assert!(stage.can_create());
        assert!(stage.is_empty());
        assert_eq!(stage.generation(), 0);
        let (generation, projected) = stage.next().unwrap();
        assert_eq!(generation, 1);
        assert_eq!(projected.effect(), 1);
        assert_eq!(stage.generation(), 0);
        stage.generation = u64::MAX;
        assert_eq!(
            stage.next().unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert!(!stage.can_create());
        assert!(stage.is_empty());
    }
}

/// Move-only inert recovery candidate. No provider proof/Ready is minted here;
/// actual qualification must verify the exact active provider/fence and applied cut.
#[cfg(feature = "d1c-id1")]
pub struct RecoveredStateCandidate<'a>(crate::retry::ReplayState<'a>);
#[cfg(feature = "d1c-id1")]
impl<'a> RecoveredStateCandidate<'a> {
    pub fn from_replay(state: crate::retry::ReplayState<'a>) -> samueldb_error::Result<Self> {
        if !state.complete_candidate() {
            return Err(crate::replay_corrupt());
        }
        Ok(Self(state))
    }
    /// Reconstruct a private, fresh-store create-only boundary from an exact
    /// independently retained active prefix and the original planned create
    /// operation bindings. This is an inert recovery candidate, not a new
    /// writer, receipt, admission permit, or authorization to reuse a gate.
    pub fn from_private_import_prefix(
        scan: &samueldb_wal::SegmentScan<'_, 'a>,
        expected_context: samueldb_wal::WalContext,
        expected_digest: [u8; 32],
        planned: &[crate::ReplayBinding<'_>],
        grant: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<Self> {
        use core::sync::atomic::Ordering;
        let count = u64::try_from(planned.len()).map_err(|_| crate::replay_exhausted())?;
        let expected_end = u128::from(count)
            .checked_add(1)
            .ok_or_else(crate::replay_exhausted)?;
        if cancel.load(Ordering::Acquire) {
            return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
        }
        if count == 0
            || expected_context.previous_commit != 0
            || expected_context.preceding_sealed_digest != [0; 32]
            || scan.context() != expected_context
            || !scan.same_ledger(grant)
            || !scan.complete()
            || scan.sealed()
            || scan.has_open_batch()
            || scan.observed_digest() != expected_digest
            || scan.last_commit() != count
        {
            return Err(crate::replay_denied());
        }
        let mut replay =
            crate::ReplayState::from_seed(expected_context.store, 0, 0, 1, None, count, grant)?;
        let checked = (|| {
            replay.finish_seed()?;
            for index in 0..scan.records().len() {
                grant.consume_work(1)?;
                replay.observe_scanned_create_record(scan, index, grant, cancel)?;
            }
            if !replay.complete_candidate()
                || replay.frontier() != count
                || replay.catalog_epoch() != count
                || replay.high_water() != expected_end
                || replay.entries().len() != planned.len()
            {
                return Err(crate::replay_denied());
            }
            for (index, (entry, expected)) in replay.entries().iter().zip(planned).enumerate() {
                if cancel.load(Ordering::Acquire) {
                    return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
                }
                let actual = entry.binding();
                let work =
                    u64::try_from(expected.key.key.len()).map_err(|_| crate::replay_exhausted())?;
                grant.consume_work(work.checked_add(1).ok_or_else(crate::replay_exhausted)?)?;
                let position = u64::try_from(index)
                    .map_err(|_| crate::replay_exhausted())?
                    .checked_add(1)
                    .ok_or_else(crate::replay_exhausted)?;
                if actual.key != expected.key
                    || actual.tx != expected.tx
                    || actual.object != expected.object
                    || actual.digest != expected.digest
                    || !matches!(entry.terminal(), Some(crate::TerminalCandidate::Committed { position: p, .. }) if p == position)
                {
                    return Err(crate::replay_denied());
                }
            }
            if cancel.load(Ordering::Acquire) {
                return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
            }
            Ok(())
        })();
        match checked {
            Ok(()) => Self::from_replay(replay),
            Err(e) => {
                replay.release_checked()?;
                Err(e)
            }
        }
    }
    pub const fn replay(&self) -> &crate::retry::ReplayState<'a> {
        &self.0
    }
    pub fn into_replay(self) -> crate::retry::ReplayState<'a> {
        self.0
    }
}
/// Injected owner supplies an independently verified recovered candidate;
/// transaction must separately prove current provider identity, fence and typed
/// publication before adoption. This prerequisite does not implement adoption.
#[cfg(feature = "d1c-id1")]
pub trait RecoveredStateSource<'a> {
    type ProviderProof;
    fn recovered_candidate(
        &self,
        permit: &samueldb_core::context::DurableOpenPermit<'_, 'a>,
        grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> samueldb_error::Result<(RecoveredStateCandidate<'a>, Self::ProviderProof)>;
}

/// Retained planned row identity and exact canonical request preimage.
#[cfg(feature = "d1c-id1")]
pub struct PrivateImportStage<'p> {
    pub binding: crate::RowReplayBinding<'p>,
    pub request: &'p [u8],
}

/// Inert exact create plus insert-only staged operation census. No recovered
/// owner admission, typed Model publication, receipt or writer capability.
#[cfg(feature = "d1c-id1")]
pub struct RecoveredImportStageCandidate<'a> {
    creates: RecoveredStateCandidate<'a>,
    rows: crate::RowOutcomeLedger<'a>,
}
#[cfg(feature = "d1c-id1")]
impl<'a> RecoveredImportStageCandidate<'a> {
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.rows.coordinates()
    }
    pub fn creates(&self) -> &crate::ReplayState<'a> {
        self.creates.replay()
    }
    pub fn rows(&self) -> &crate::RowOutcomeLedger<'a> {
        &self.rows
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.rows
            .release_checked()
            .and(self.creates.into_replay().release_checked())
    }

    /// Compare exact independently retained create and staged active prefixes.
    /// Every stage is a fresh mapped target insert; replacements, deletion,
    /// source receipts, repeated keys, absent or extra stages are refused.
    #[allow(clippy::too_many_arguments)]
    pub fn verify(
        create: &samueldb_wal::SegmentScan<'_, 'a>,
        staged: &samueldb_wal::SegmentScan<'_, 'a>,
        context: samueldb_wal::WalContext,
        create_digest: [u8; 32],
        stage_digest: [u8; 32],
        planned_creates: &[crate::ReplayBinding<'_>],
        planned_rows: &[PrivateImportStage<'_>],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<Self> {
        use core::sync::atomic::Ordering;
        use samueldb_storage_api::{D1cObjectDescriptor, D1cRowEffect};
        use samueldb_wal::Record;
        if c.load(Ordering::Acquire) {
            return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
        }
        let creates_count =
            u64::try_from(planned_creates.len()).map_err(|_| crate::replay_exhausted())?;
        let rows_count =
            u64::try_from(planned_rows.len()).map_err(|_| crate::replay_exhausted())?;
        let end = creates_count
            .checked_add(rows_count)
            .ok_or_else(crate::replay_exhausted)?;
        if rows_count == 0
            || !staged.same_ledger(g)
            || staged.context() != context
            || !staged.complete()
            || staged.sealed()
            || staged.has_open_batch()
            || staged.observed_digest() != stage_digest
            || staged.last_commit() != end
        {
            return Err(crate::replay_denied());
        }
        let prefix = create.bytes();
        g.check_input_bytes(u64::try_from(prefix.len()).map_err(|_| crate::replay_exhausted())?)?;
        for chunk in prefix.chunks(64).zip(staged.bytes().chunks(64)) {
            g.consume_work(u64::try_from(chunk.0.len()).map_err(|_| crate::replay_exhausted())?)?;
            if c.load(Ordering::Acquire) {
                return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
            }
            if !chunk.1.starts_with(chunk.0) {
                return Err(crate::replay_denied());
            }
        }
        if staged.bytes().len() < prefix.len() {
            return Err(crate::replay_denied());
        }
        let creates = RecoveredStateCandidate::from_private_import_prefix(
            create,
            context,
            create_digest,
            planned_creates,
            g,
            c,
        )?;
        let checked = (|| {
            let mut parsed = g.try_retained_vector(creates_count)?;
            let build = (|| {
                for (i, rec) in create
                    .records()
                    .iter()
                    .filter(|r| matches!(r.record(), Record::Mutation(_)))
                    .enumerate()
                {
                    let Record::Mutation(m) = rec.record() else {
                        return Err(crate::replay_corrupt());
                    };
                    let expected = planned_creates.get(i).ok_or_else(crate::replay_corrupt)?;
                    if expected.key.tenant != context.store {
                        return Err(crate::replay_denied());
                    }
                    parsed
                        .try_push_owned((
                            expected.object,
                            samueldb_storage_api::decode_d1c_descriptor(m.value, g, c)?,
                        ))
                        .map_err(|_| crate::replay_exhausted())?;
                }
                if parsed.as_slice().len() != planned_creates.len() {
                    return Err(crate::replay_corrupt());
                }
                let mut descriptors = g.try_retained_vector(creates_count)?;
                let result = (|| {
                    for (object_id, descriptor) in parsed.as_slice() {
                        descriptors
                            .try_push_owned(D1cObjectDescriptor {
                                object_id: *object_id,
                                descriptor,
                            })
                            .map_err(|_| crate::replay_exhausted())?;
                    }
                    let mut rows = crate::RowOutcomeLedger::from_candidate(
                        context.store,
                        creates_count,
                        creates_count,
                        u128::from(creates_count) + 1,
                        creates.replay().coverage(),
                        rows_count,
                        g,
                    )?;
                    let result = (|| {
                        let mut first = create.records().len();
                        let records = staged.records();
                        for plan in planned_rows {
                            let binding = plan.binding;
                            let decoded = samueldb_storage_api::decode_d1c_write_request(
                                plan.request,
                                descriptors.as_slice(),
                                g,
                                c,
                            )?;
                            if decoded.store() != context.store
                                || decoded.tenant() != context.store
                                || decoded.epoch() != creates_count
                            {
                                return Err(crate::replay_denied());
                            }
                            let mut cursor = decoded.mutations();
                            while let Some(m) = cursor.next(g, c)? {
                                if m.old_position.is_some()
                                    || !matches!(m.effect, D1cRowEffect::Put(_))
                                {
                                    return Err(crate::replay_denied());
                                }
                            }
                            cursor.finish()?;
                            let mut terminal =
                                first.checked_add(1).ok_or_else(crate::replay_exhausted)?;
                            while matches!(
                                records.get(terminal).map(|r| r.record()),
                                Some(Record::Mutation(_))
                            ) {
                                g.consume_work(1)?;
                                if c.load(Ordering::Acquire) {
                                    return Err(crate::replay_error(
                                        samueldb_error::ErrorCode::Cancelled,
                                    ));
                                }
                                terminal = terminal
                                    .checked_add(1)
                                    .ok_or_else(crate::replay_exhausted)?;
                            }
                            if !matches!(
                                records.get(terminal).map(|r| r.record()),
                                Some(Record::Commit(_))
                            ) {
                                return Err(crate::replay_denied());
                            }
                            rows.observe_scanned_terminal(
                                binding,
                                staged,
                                u64::try_from(first).map_err(|_| crate::replay_exhausted())?,
                                terminal,
                                Some(plan.request),
                                descriptors.as_slice(),
                                g,
                                c,
                            )?;
                            first = terminal
                                .checked_add(1)
                                .ok_or_else(crate::replay_exhausted)?;
                        }
                        if first != records.len()
                            || rows.len() != planned_rows.len()
                            || rows.coordinates()
                                != (end, creates_count, u128::from(creates_count) + 1)
                            || rows.is_blocked()
                        {
                            return Err(crate::replay_denied());
                        }
                        verify_distinct_import_keys(
                            records
                                .get(create.records().len()..)
                                .ok_or_else(crate::replay_corrupt)?,
                            g,
                            c,
                        )?;
                        if c.load(Ordering::Acquire) {
                            return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
                        }
                        Ok(())
                    })();
                    match result {
                        Ok(()) => Ok(rows),
                        Err(e) => {
                            rows.release_checked()?;
                            Err(e)
                        }
                    }
                })();
                if let Err(e) = descriptors.release_checked() {
                    if let Ok(rows) = result {
                        rows.release_checked()?;
                    }
                    return Err(e);
                }
                result
            })();
            if let Err(e) = parsed.release_checked() {
                if let Ok(rows) = build {
                    rows.release_checked()?;
                }
                return Err(e);
            }
            build
        })();
        match checked {
            Ok(rows) => Ok(Self { creates, rows }),
            Err(e) => {
                creates.into_replay().release_checked()?;
                Err(e)
            }
        }
    }
}

/// Internal exact canonical equality key; ordering here is only for duplicate
/// detection and is never a database's typed key ordering.
#[cfg(feature = "d1c-id1")]
type ImportKey<'b> = ([u8; 16], &'b [u8]);

#[cfg(feature = "d1c-id1")]
fn compare_import_keys(
    a: ImportKey<'_>,
    b: ImportKey<'_>,
    g: &mut samueldb_resource::RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<core::cmp::Ordering> {
    if c.load(core::sync::atomic::Ordering::Acquire) {
        return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
    }
    // Charge a conservative bound for the fixed ID and each compared byte.
    let work = u64::try_from(a.1.len().min(b.1.len()))
        .map_err(|_| crate::replay_exhausted())?
        .checked_add(17)
        .ok_or_else(crate::replay_exhausted)?;
    g.consume_work(work)?;
    Ok(a.cmp(&b))
}

#[cfg(feature = "d1c-id1")]
fn sift_import_keys(
    keys: &mut [ImportKey<'_>],
    mut root: usize,
    end: usize,
    g: &mut samueldb_resource::RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<()> {
    use core::cmp::Ordering;
    while root < end / 2 {
        let left = root
            .checked_mul(2)
            .and_then(|v| v.checked_add(1))
            .ok_or_else(crate::replay_exhausted)?;
        let right = left.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        let greatest = if right < end
            && compare_import_keys(keys[left], keys[right], g, c)? == Ordering::Less
        {
            right
        } else {
            left
        };
        if compare_import_keys(keys[root], keys[greatest], g, c)? != Ordering::Less {
            break;
        }
        g.consume_work(1)?;
        keys.swap(root, greatest);
        root = greatest;
    }
    Ok(())
}

#[cfg(feature = "d1c-id1")]
fn validate_sorted_import_keys(
    keys: &mut [ImportKey<'_>],
    g: &mut samueldb_resource::RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<()> {
    // Deterministic in-place heapsort: O(N log N) comparisons/moves, O(1)
    // additional backing. Each comparison receives fallible work/cancel.
    let len = keys.len();
    for root in (0..len / 2).rev() {
        sift_import_keys(keys, root, len, g, c)?;
    }
    for end in (1..len).rev() {
        g.consume_work(1)?;
        keys.swap(0, end);
        sift_import_keys(keys, 0, end, g, c)?;
    }
    for adjacent in keys.windows(2) {
        if compare_import_keys(adjacent[0], adjacent[1], g, c)? == core::cmp::Ordering::Equal {
            return Err(crate::replay_denied());
        }
    }
    Ok(())
}

#[cfg(feature = "d1c-id1")]
fn verify_distinct_import_keys<'a>(
    records: &[samueldb_wal::CheckedRecord<'_>],
    g: &mut samueldb_resource::RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<()> {
    use samueldb_wal::Record;
    let mut n = 0u64;
    for r in records {
        if c.load(core::sync::atomic::Ordering::Acquire) {
            return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
        }
        g.consume_work(1)?;
        if matches!(r.record(), Record::Mutation(_)) {
            n = n.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        }
    }
    let mut keys = g.try_retained_vector(n)?;
    let checked = (|| {
        for r in records {
            if c.load(core::sync::atomic::Ordering::Acquire) {
                return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
            }
            g.consume_work(1)?;
            if let Record::Mutation(m) = r.record() {
                keys.try_push_owned((m.object, m.key))
                    .map_err(|_| crate::replay_exhausted())?;
            }
        }
        validate_sorted_import_keys(keys.as_mut_slice(), g, c)
    })();
    keys.release_checked()?;
    checked
}

#[cfg(all(test, feature = "d1c-id1"))]
mod import_key_tests {
    use super::*;
    use core::sync::atomic::AtomicBool;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn bounded_import_duplicate_sort_exact_scope_and_exhaustion() {
        let budget = Quantities::ZERO.with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(budget);
        let mut g = ledger.admit(Estimate::known(budget)).unwrap();
        let c = AtomicBool::new(false);
        let mut keys = Vec::new();
        let raw: Vec<[u8; 2]> = (0u16..256).rev().map(u16::to_be_bytes).collect();
        for k in &raw {
            keys.push(([1; 16], k.as_slice()));
        }
        // Same exact byte key on a distinct object is not a duplicate.
        keys.push(([2; 16], raw[0].as_slice()));
        validate_sorted_import_keys(&mut keys, &mut g, &c).unwrap();
        assert!(keys.windows(2).all(|w| w[0] < w[1]));
        keys.push(([1; 16], raw[0].as_slice()));
        assert!(validate_sorted_import_keys(&mut keys, &mut g, &c).is_err());
        c.store(true, core::sync::atomic::Ordering::Release);
        assert!(validate_sorted_import_keys(&mut keys, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let tiny = Quantities::ZERO.with(Dimension::WorkUnits, 1);
        let ledger = ResourceLedger::new(tiny);
        let mut g = ledger.admit(Estimate::known(tiny)).unwrap();
        c.store(false, core::sync::atomic::Ordering::Release);
        assert!(validate_sorted_import_keys(&mut keys, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

/// Exact owned proposal, not a submitted operation or a terminal receipt.
#[cfg(feature = "d1c-id1")]
pub struct PlannedPrivateImportOperation<'a> {
    store: [u8; 16],
    client: [u8; 16],
    key: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    tx: [u8; 16],
    digest: [u8; 32],
    request: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    position: u64,
    first: u64,
    terminal: u64,
}
#[cfg(feature = "d1c-id1")]
impl<'a> PlannedPrivateImportOperation<'a> {
    pub fn binding(&self) -> crate::RowReplayBinding<'_> {
        crate::RowReplayBinding {
            key: crate::ReplayKey {
                store: self.store,
                tenant: self.store,
                client: self.client,
                window: 1,
                kind: "d1c.write",
                key: self.key.as_slice(),
            },
            tx: self.tx,
            digest: self.digest,
        }
    }
    pub fn request(&self) -> &[u8] {
        self.request.as_slice()
    }
    pub fn proposed_position(&self) -> u64 {
        self.position
    }
    pub fn proposed_ordinals(&self) -> (u64, u64) {
        (self.first, self.terminal)
    }
    fn release_checked(self) -> samueldb_error::Result<()> {
        self.key
            .release_checked()
            .and(self.request.release_checked())
    }
}

/// Move-only private plan built from two independently retained observations
/// of an actual create-only target. No native object, grant, authority,
/// admitted operation, frame, receipt or publication token is retained.
#[cfg(feature = "d1c-id1")]
pub struct PreparedPrivateImportPlan<'a> {
    context: samueldb_wal::WalContext,
    digest: [u8; 32],
    prefix: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    creates: RecoveredStateCandidate<'a>,
    operations: samueldb_resource::ChargedBuffer<'a, Vec<PlannedPrivateImportOperation<'a>>>,
    coordinates: (u64, u64, u128),
}
#[cfg(feature = "d1c-id1")]
fn import_cancel(c: &core::sync::atomic::AtomicBool) -> samueldb_error::Result<()> {
    if c.load(core::sync::atomic::Ordering::Acquire) {
        Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled))
    } else {
        Ok(())
    }
}
#[cfg(feature = "d1c-id1")]
fn import_bytes_equal(
    a: &[u8],
    b: &[u8],
    g: &mut samueldb_resource::RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<bool> {
    import_cancel(c)?;
    if a.len() != b.len() {
        return Ok(false);
    }
    let n = u64::try_from(a.len()).map_err(|_| crate::replay_exhausted())?;
    g.check_input_bytes(n)?;
    for (a, b) in a.chunks(64).zip(b.chunks(64)) {
        import_cancel(c)?;
        g.consume_work(u64::try_from(a.len()).map_err(|_| crate::replay_exhausted())?)?;
        if a != b {
            return Ok(false);
        }
    }
    Ok(true)
}
#[cfg(feature = "d1c-id1")]
fn copy_import_bytes<'a>(
    bytes: &[u8],
    g: &mut samueldb_resource::RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<samueldb_resource::ChargedBuffer<'a, Vec<u8>>> {
    let n = u64::try_from(bytes.len()).map_err(|_| crate::replay_exhausted())?;
    g.check_input_bytes(n)?;
    let mut owned = g.try_retained_vector(n)?;
    let copied = (|| {
        for chunk in bytes.chunks(64) {
            import_cancel(c)?;
            g.consume_work(u64::try_from(chunk.len()).map_err(|_| crate::replay_exhausted())?)?;
            for &byte in chunk {
                owned.try_push(byte)?;
            }
        }
        Ok(())
    })();
    match copied {
        Ok(()) => Ok(owned),
        Err(e) => {
            owned.release_checked()?;
            Err(e)
        }
    }
}
#[cfg(feature = "d1c-id1")]
fn release_import_operations(
    mut operations: samueldb_resource::ChargedBuffer<'_, Vec<PlannedPrivateImportOperation<'_>>>,
) -> samueldb_error::Result<()> {
    let mut status = Ok(());
    while let Some(op) = operations.swap_remove_owned(0) {
        status = status.and(op.release_checked());
    }
    status.and(operations.release_checked())
}

#[cfg(feature = "d1c-id1")]
impl<'a> PreparedPrivateImportPlan<'a> {
    /// Positive proof sources remain the actual Native retired member and
    /// independent current read-only reopen owner; caller-supplied scans are
    /// inert observations and do not themselves establish either authority.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        retired: &samueldb_wal::SegmentScan<'_, 'a>,
        reopened: &samueldb_wal::SegmentScan<'_, 'a>,
        context: samueldb_wal::WalContext,
        digest: [u8; 32],
        planned_creates: &[crate::ReplayBinding<'_>],
        planned_rows: &[PrivateImportStage<'_>],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<Self> {
        use samueldb_storage_api::{D1cObjectDescriptor, D1cRowEffect};
        use samueldb_wal::Record;
        import_cancel(c)?;
        let n = u64::try_from(planned_rows.len()).map_err(|_| crate::replay_exhausted())?;
        let nc = u64::try_from(planned_creates.len()).map_err(|_| crate::replay_exhausted())?;
        let end = nc.checked_add(n).ok_or_else(crate::replay_exhausted)?;
        if n == 0
            || !retired.same_ledger(g)
            || !reopened.same_ledger(g)
            || retired.context() != context
            || reopened.context() != context
            || !reopened.complete()
            || reopened.sealed()
            || reopened.has_open_batch()
            || retired.observed_digest() != digest
            || reopened.observed_digest() != digest
            || reopened.last_commit() != nc
            || core::ptr::eq(retired.bytes(), reopened.bytes())
            || !import_bytes_equal(retired.bytes(), reopened.bytes(), g, c)?
        {
            return Err(crate::replay_denied());
        }
        let creates = RecoveredStateCandidate::from_private_import_prefix(
            retired,
            context,
            digest,
            planned_creates,
            g,
            c,
        )?;
        let prefix = match copy_import_bytes(reopened.bytes(), g, c) {
            Ok(v) => v,
            Err(e) => {
                creates.into_replay().release_checked()?;
                return Err(e);
            }
        };
        let make = (|| {
            let mut parsed = g.try_retained_vector(nc)?;
            let result = (|| {
                for (index, record) in retired
                    .records()
                    .iter()
                    .filter(|r| matches!(r.record(), Record::Mutation(_)))
                    .enumerate()
                {
                    import_cancel(c)?;
                    g.consume_work(1)?;
                    let Record::Mutation(m) = record.record() else {
                        return Err(crate::replay_corrupt());
                    };
                    let expected = planned_creates
                        .get(index)
                        .ok_or_else(crate::replay_corrupt)?;
                    if expected.key.tenant != context.store {
                        return Err(crate::replay_denied());
                    }
                    parsed
                        .try_push_owned((
                            expected.object,
                            samueldb_storage_api::decode_d1c_descriptor(m.value, g, c)?,
                        ))
                        .map_err(|_| crate::replay_exhausted())?;
                }
                if parsed.as_slice().len() != planned_creates.len() {
                    return Err(crate::replay_corrupt());
                }
                let mut descriptors = g.try_retained_vector(nc)?;
                let result = (|| {
                    for (object_id, descriptor) in parsed.as_slice() {
                        descriptors
                            .try_push_owned(D1cObjectDescriptor {
                                object_id: *object_id,
                                descriptor,
                            })
                            .map_err(|_| crate::replay_exhausted())?;
                    }
                    // First validate identities and exact request semantics;
                    // count only actual decoded selected mutations for charges.
                    let mut total = 0u64;
                    for (index, plan) in planned_rows.iter().enumerate() {
                        import_cancel(c)?;
                        let b = plan.binding;
                        if b.key.store != context.store
                            || b.key.tenant != context.store
                            || b.key.client == [0; 16]
                            || b.key.window != 1
                            || b.key.kind != "d1c.write"
                            || b.key.key.is_empty()
                            || b.tx == [0; 16]
                        {
                            return Err(crate::replay_denied());
                        }
                        for prior in planned_creates {
                            import_cancel(c)?;
                            g.consume_work(1)?;
                            if prior.tx == b.tx
                                || (prior.key.client == b.key.client
                                    && import_bytes_equal(prior.key.key, b.key.key, g, c)?)
                            {
                                return Err(crate::replay_denied());
                            }
                        }
                        for prior in &planned_rows[..index] {
                            import_cancel(c)?;
                            g.consume_work(1)?;
                            if prior.binding.tx == b.tx
                                || (prior.binding.key.client == b.key.client
                                    && import_bytes_equal(prior.binding.key.key, b.key.key, g, c)?)
                            {
                                return Err(crate::replay_denied());
                            }
                        }
                        let decoded = samueldb_storage_api::decode_d1c_write_request(
                            plan.request,
                            descriptors.as_slice(),
                            g,
                            c,
                        )?;
                        if decoded.store() != context.store
                            || decoded.tenant() != context.store
                            || decoded.epoch() != nc
                            || decoded.digest(g, c)? != b.digest
                        {
                            return Err(crate::replay_denied());
                        }
                        let mut cursor = decoded.mutations();
                        let mut count = 0u64;
                        while let Some(m) = cursor.next(g, c)? {
                            if m.old_position.is_some() || !matches!(m.effect, D1cRowEffect::Put(_))
                            {
                                return Err(crate::replay_denied());
                            }
                            count = count.checked_add(1).ok_or_else(crate::replay_exhausted)?;
                        }
                        cursor.finish()?;
                        if count == 0 {
                            return Err(crate::replay_denied());
                        }
                        total = total
                            .checked_add(count)
                            .ok_or_else(crate::replay_exhausted)?;
                    }
                    let mut keys = g.try_retained_vector(total)?;
                    let plan_result = (|| {
                        let mut operations = g.try_retained_vector(n)?;
                        let fill = (|| {
                            let mut first = retired
                                .records()
                                .last()
                                .ok_or_else(crate::replay_corrupt)?
                                .ordinal()
                                .checked_add(1)
                                .ok_or_else(crate::replay_exhausted)?;
                            let mut position = nc;
                            for plan in planned_rows {
                                import_cancel(c)?;
                                let decoded = samueldb_storage_api::decode_d1c_write_request(
                                    plan.request,
                                    descriptors.as_slice(),
                                    g,
                                    c,
                                )?;
                                let mut cursor = decoded.mutations();
                                let mut count = 0u64;
                                while let Some(m) = cursor.next(g, c)? {
                                    keys.try_push_owned((m.object_id, m.key))
                                        .map_err(|_| crate::replay_exhausted())?;
                                    count =
                                        count.checked_add(1).ok_or_else(crate::replay_exhausted)?;
                                }
                                cursor.finish()?;
                                let terminal = first
                                    .checked_add(count)
                                    .and_then(|v| v.checked_add(1))
                                    .ok_or_else(crate::replay_exhausted)?;
                                position = position
                                    .checked_add(1)
                                    .ok_or_else(crate::replay_exhausted)?;
                                let b = plan.binding;
                                let key = copy_import_bytes(b.key.key, g, c)?;
                                let request = match copy_import_bytes(plan.request, g, c) {
                                    Ok(v) => v,
                                    Err(e) => {
                                        key.release_checked()?;
                                        return Err(e);
                                    }
                                };
                                let op = PlannedPrivateImportOperation {
                                    store: context.store,
                                    client: b.key.client,
                                    key,
                                    tx: b.tx,
                                    digest: b.digest,
                                    request,
                                    position,
                                    first,
                                    terminal,
                                };
                                if let Err(op) = operations.try_push_owned(op) {
                                    op.release_checked()?;
                                    return Err(crate::replay_exhausted());
                                }
                                first = terminal
                                    .checked_add(1)
                                    .ok_or_else(crate::replay_exhausted)?;
                            }
                            if position != end || operations.as_slice().len() != planned_rows.len()
                            {
                                return Err(crate::replay_corrupt());
                            }
                            validate_sorted_import_keys(keys.as_mut_slice(), g, c)?;
                            import_cancel(c)
                        })();
                        match fill {
                            Ok(()) => Ok(operations),
                            Err(e) => {
                                release_import_operations(operations)?;
                                Err(e)
                            }
                        }
                    })();
                    if let Err(e) = keys.release_checked() {
                        if let Ok(v) = plan_result {
                            release_import_operations(v)?;
                        }
                        return Err(e);
                    }
                    plan_result
                })();
                if let Err(e) = descriptors.release_checked() {
                    if let Ok(v) = result {
                        release_import_operations(v)?;
                    }
                    return Err(e);
                }
                result
            })();
            if let Err(e) = parsed.release_checked() {
                if let Ok(v) = result {
                    release_import_operations(v)?;
                }
                return Err(e);
            }
            result
        })();
        match make {
            Ok(operations) => Ok(Self {
                context,
                digest,
                prefix,
                creates,
                operations,
                coordinates: (end, nc, u128::from(nc) + 1),
            }),
            Err(e) => {
                prefix
                    .release_checked()
                    .and(creates.into_replay().release_checked())?;
                Err(e)
            }
        }
    }
    pub fn operations(&self) -> &[PlannedPrivateImportOperation<'a>] {
        self.operations.as_slice()
    }
    pub fn proposed_coordinates(&self) -> (u64, u64, u128) {
        self.coordinates
    }
    pub fn base_coordinates(&self) -> (u64, u64, u128) {
        (
            self.creates.replay().frontier(),
            self.creates.replay().catalog_epoch(),
            self.creates.replay().high_water(),
        )
    }
    /// Verify current immutable byte observation before the plan is used.
    /// No owner freshness, permission or admission is inferred from equality.
    pub fn recheck_target(
        &self,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        if !self.prefix.same_ledger(g)
            || !current.same_ledger(g)
            || current.context() != self.context
            || current.observed_digest() != self.digest
            || !current.complete()
            || current.sealed()
            || current.has_open_batch()
            || current.last_commit() != self.base_coordinates().0
            || !import_bytes_equal(self.prefix.as_slice(), current.bytes(), g, c)?
        {
            return Err(crate::replay_denied());
        }
        import_cancel(c)
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        release_import_operations(self.operations)
            .and(self.prefix.release_checked())
            .and(self.creates.into_replay().release_checked())
    }
}

/// Exact original private create terminal, tied to the retained plan's
/// independently verified replay. It is not a public result or receipt.
#[cfg(feature = "d1c-id1")]
pub struct PrivateCreateTerminal<'p> {
    binding: crate::ReplayBinding<'p>,
    position: u64,
    location: crate::ReservationLocation,
    coordinates: (u64, u64, u128),
}
#[cfg(feature = "d1c-id1")]
impl PrivateCreateTerminal<'_> {
    pub fn binding(&self) -> crate::ReplayBinding<'_> {
        self.binding
    }
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn location(&self) -> crate::ReservationLocation {
        self.location
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.coordinates
    }
}

/// Full prospective active WAL byte image; exact verified append frames are
/// hypothetical until an independently qualified physical owner submits them.
/// No conversion to PreparedWalWrite or a durable terminal is exposed.
#[cfg(feature = "d1c-id1")]
pub struct ProspectivePrivateImportImage<'a> {
    bytes: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    digest: [u8; 32],
    coordinates: (u64, u64, u128),
}
#[cfg(feature = "d1c-id1")]
impl ProspectivePrivateImportImage<'_> {
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.coordinates
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.bytes.release_checked()
    }
}

#[cfg(feature = "d1c-id1")]
type ImportFrames<'a> =
    samueldb_resource::ChargedBuffer<'a, Vec<samueldb_resource::ChargedBuffer<'a, Vec<u8>>>>;
#[cfg(feature = "d1c-id1")]
fn push_import_frame<'a>(
    frames: &mut ImportFrames<'a>,
    frame: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
) -> samueldb_error::Result<()> {
    if let Err(frame) = frames.try_push_owned(frame) {
        frame.release_checked()?;
        return Err(crate::replay_exhausted());
    }
    Ok(())
}
#[cfg(feature = "d1c-id1")]
fn release_import_frames(mut frames: ImportFrames<'_>) -> samueldb_error::Result<()> {
    let mut status = Ok(());
    while let Some(frame) = frames.swap_remove_owned(0) {
        status = status.and(frame.release_checked());
    }
    status.and(frames.release_checked())
}

#[cfg(feature = "d1c-id1")]
impl<'a> PreparedPrivateImportPlan<'a> {
    /// Re-read complete current exact prefix and match only the actual final
    /// retained create original; earlier creates cannot resolve the held child.
    pub fn verify_original_terminal(
        &self,
        original: samueldb_core::context::OriginalOperation<'_>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<PrivateCreateTerminal<'_>> {
        use samueldb_wal::Record;
        self.recheck_target(current, g, c)?;
        let replay = self.creates.replay();
        let entry = replay.entries().last().ok_or_else(crate::replay_corrupt)?;
        let binding = entry.binding();
        if original.store_id().bytes() != binding.key.store
            || original.scope().tenant() != binding.key.tenant
            || original.scope().client() != binding.key.client
            || original.window() != binding.key.window
            || original.kind() != binding.key.kind
            || original.digest() != binding.digest
            || !import_bytes_equal(original.key(), binding.key.key, g, c)?
        {
            return Err(crate::replay_denied());
        }
        let Some(crate::TerminalCandidate::Committed { position, location }) = entry.terminal()
        else {
            return Err(crate::replay_denied());
        };
        let last = current.records().last().ok_or_else(crate::replay_corrupt)?;
        if replay.coverage() != Some(location)
            || position != self.base_coordinates().0
            || location.writer != self.context.writer
            || location.object != self.context.object
            || last.ordinal() != location.ordinal
            || !matches!(last.record(),Record::Commit(t) if t.tx==binding.tx && t.digest==binding.digest && t.position==position)
        {
            return Err(crate::replay_denied());
        }
        self.recheck_target(current, g, c)?;
        Ok(PrivateCreateTerminal {
            binding,
            position,
            location,
            coordinates: self.base_coordinates(),
        })
    }

    /// Encode exact prospective row frames using the existing WAL owner codec,
    /// then independently parse/replay the full generated image against the
    /// original create prefix and complete immutable planned operation census.
    /// No physical writer, policy permit, visibility or original resolution
    /// authority is conferred by these bytes.
    pub fn materialize_candidate(
        &self,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<ProspectivePrivateImportImage<'a>> {
        self.materialize_operations(self.operations().len(), current, g, c)
    }

    fn materialize_operations(
        &self,
        selected: usize,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<ProspectivePrivateImportImage<'a>> {
        self.materialize_range(0, selected, current, current, g, c)
    }

    // The selected range is encoded with the same owner codecs. The
    // independent original create observation supplies descriptors and the
    // independently verified actual current observation supplies prefix.
    #[allow(clippy::too_many_arguments)]
    fn materialize_range(
        &self,
        committed: usize,
        selected: usize,
        create: &samueldb_wal::SegmentScan<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<ProspectivePrivateImportImage<'a>> {
        use samueldb_storage_api::{D1cObjectDescriptor, D1cRowEffect};
        use samueldb_wal::{Begin, Commit, Mutation, OperationKey, Record};
        self.recheck_target(create, g, c)?;
        let base = self.base_coordinates();
        let prior = base
            .0
            .checked_add(u64::try_from(committed).map_err(|_| crate::replay_exhausted())?)
            .ok_or_else(crate::replay_exhausted)?;
        if !current.same_ledger(g)
            || current.context() != self.context
            || !current.complete()
            || current.sealed()
            || current.has_open_batch()
            || current.last_commit() != prior
        {
            return Err(crate::replay_denied());
        }
        if committed != 0
            && !import_bytes_equal(
                current
                    .bytes()
                    .get(..create.bytes().len())
                    .ok_or_else(crate::replay_denied)?,
                create.bytes(),
                g,
                c,
            )?
        {
            return Err(crate::replay_denied());
        }
        let operations = self
            .operations()
            .get(committed..selected)
            .ok_or_else(crate::replay_denied)?;
        let complete_operations = self
            .operations()
            .get(..selected)
            .ok_or_else(crate::replay_denied)?;
        let last = operations.last().ok_or_else(crate::replay_denied)?;
        let coordinates = (last.proposed_position(), base.1, base.2);
        let mut parsed = g.try_retained_vector(base.1)?;
        let materialized = (|| {
            for (index, record) in create
                .records()
                .iter()
                .filter(|r| matches!(r.record(), Record::Mutation(_)))
                .enumerate()
            {
                import_cancel(c)?;
                g.consume_work(1)?;
                let Record::Mutation(m) = record.record() else {
                    return Err(crate::replay_corrupt());
                };
                let entry = self
                    .creates
                    .replay()
                    .entries()
                    .get(index)
                    .ok_or_else(crate::replay_corrupt)?;
                parsed
                    .try_push_owned((
                        entry.binding().object,
                        samueldb_storage_api::decode_d1c_descriptor(m.value, g, c)?,
                    ))
                    .map_err(|_| crate::replay_exhausted())?;
            }
            if parsed.as_slice().len() != self.creates.replay().entries().len() {
                return Err(crate::replay_corrupt());
            }
            let mut descriptors = g.try_retained_vector(base.1)?;
            let result = (|| {
                for (object_id, descriptor) in parsed.as_slice() {
                    descriptors
                        .try_push_owned(D1cObjectDescriptor {
                            object_id: *object_id,
                            descriptor,
                        })
                        .map_err(|_| crate::replay_exhausted())?;
                }
                let count = operations.iter().try_fold(0u64, |count, op| {
                    op.terminal
                        .checked_sub(op.first)
                        .and_then(|n| n.checked_add(1))
                        .and_then(|n| count.checked_add(n))
                        .ok_or_else(crate::replay_exhausted)
                })?;
                let mut frames = g.try_retained_vector(count)?;
                let result = (|| {
                    let header: &[u8; 64] = current
                        .bytes()
                        .get(..64)
                        .ok_or_else(crate::replay_corrupt)?
                        .try_into()
                        .map_err(|_| crate::replay_corrupt())?;
                    for op in operations {
                        import_cancel(c)?;
                        let b = op.binding();
                        let decoded = samueldb_storage_api::decode_d1c_write_request(
                            op.request(),
                            descriptors.as_slice(),
                            g,
                            c,
                        )?;
                        if decoded.store() != self.context.store
                            || decoded.tenant() != self.context.store
                            || decoded.epoch() != base.1
                            || decoded.digest(g, c)? != b.digest
                        {
                            return Err(crate::replay_denied());
                        }
                        let start = frames.as_slice().len();
                        let begin = Begin {
                            tx: b.tx,
                            snapshot: op
                                .position
                                .checked_sub(1)
                                .ok_or_else(crate::replay_corrupt)?,
                            catalog_epoch: base.1,
                            policy_epoch: 0,
                            window: b.key.window,
                            digest: b.digest,
                            key: Some(OperationKey {
                                tenant: b.key.tenant,
                                client: b.key.client,
                                kind: b.key.kind,
                                key: b.key.key,
                            }),
                        };
                        push_import_frame(
                            &mut frames,
                            samueldb_wal::encode_begin(&begin, op.first, g, c)?,
                        )?;
                        let mut ordinal = op
                            .first
                            .checked_add(1)
                            .ok_or_else(crate::replay_exhausted)?;
                        let mut cursor = decoded.mutations();
                        while let Some(m) = cursor.next(g, c)? {
                            let D1cRowEffect::Put(value) = m.effect else {
                                return Err(crate::replay_denied());
                            };
                            if m.old_position.is_some() {
                                return Err(crate::replay_denied());
                            }
                            let mutation = Mutation {
                                tx: b.tx,
                                object: m.object_id,
                                kind: 1,
                                key: m.key,
                                old_position: None,
                                value_kind: 1,
                                value,
                            };
                            push_import_frame(
                                &mut frames,
                                samueldb_wal::encode_mutation(&mutation, ordinal, g, c)?,
                            )?;
                            ordinal = ordinal.checked_add(1).ok_or_else(crate::replay_exhausted)?;
                        }
                        cursor.finish()?;
                        if ordinal != op.terminal {
                            return Err(crate::replay_corrupt());
                        }
                        let batch = frames
                            .as_slice()
                            .get(start..)
                            .ok_or_else(crate::replay_corrupt)?;
                        let count =
                            u64::try_from(batch.len()).map_err(|_| crate::replay_exhausted())?;
                        let mut refs = g.try_retained_vector(count)?;
                        let digest_result = (|| {
                            for frame in batch {
                                refs.try_push(frame.as_slice())?;
                            }
                            samueldb_wal::batch_digest(header, refs.as_slice(), op.first, g, c)
                        })();
                        refs.release_checked()?;
                        let batch_digest = digest_result?;
                        let commit = Commit {
                            tx: b.tx,
                            position: op.position,
                            first: op.first,
                            last: op
                                .terminal
                                .checked_sub(1)
                                .ok_or_else(crate::replay_corrupt)?,
                            count: u32::try_from(count).map_err(|_| crate::replay_exhausted())?,
                            digest: b.digest,
                            batch_digest,
                        };
                        push_import_frame(
                            &mut frames,
                            samueldb_wal::encode_commit(&commit, op.terminal, g, c)?,
                        )?;
                    }
                    if u64::try_from(frames.as_slice().len())
                        .map_err(|_| crate::replay_exhausted())?
                        != count
                    {
                        return Err(crate::replay_corrupt());
                    }
                    let length = frames.as_slice().iter().try_fold(
                        u64::try_from(current.bytes().len())
                            .map_err(|_| crate::replay_exhausted())?,
                        |n, v| {
                            n.checked_add(
                                u64::try_from(v.as_slice().len())
                                    .map_err(|_| crate::replay_exhausted())?,
                            )
                            .ok_or_else(crate::replay_exhausted)
                        },
                    )?;
                    let mut bytes = g.try_retained_vector(length)?;
                    let result = (|| {
                        for part in core::iter::once(current.bytes())
                            .chain(frames.as_slice().iter().map(|f| f.as_slice()))
                        {
                            for chunk in part.chunks(64) {
                                import_cancel(c)?;
                                g.consume_work(
                                    u64::try_from(chunk.len())
                                        .map_err(|_| crate::replay_exhausted())?,
                                )?;
                                for &b in chunk {
                                    bytes.try_push(b)?;
                                }
                            }
                        }
                        Ok(())
                    })();
                    match result {
                        Ok(()) => Ok(bytes),
                        Err(e) => {
                            bytes.release_checked()?;
                            Err(e)
                        }
                    }
                })();
                if let Err(e) = release_import_frames(frames) {
                    if let Ok(bytes) = result {
                        bytes.release_checked()?;
                    }
                    return Err(e);
                }
                result
            })();
            if let Err(e) = descriptors.release_checked() {
                if let Ok(bytes) = result {
                    bytes.release_checked()?;
                }
                return Err(e);
            }
            result
        })();
        if let Err(e) = parsed.release_checked() {
            if let Ok(bytes) = materialized {
                bytes.release_checked()?;
            }
            return Err(e);
        }
        let bytes = materialized?;
        let verified = (|| {
            let staged = samueldb_wal::scan_segment(bytes.as_slice(), self.context, g, c)?;
            let digest = staged.observed_digest();
            let checked = (|| {
                let mut creates = g.try_retained_vector(base.1)?;
                let checked = (|| {
                    for entry in self.creates.replay().entries() {
                        creates
                            .try_push_owned(entry.binding())
                            .map_err(|_| crate::replay_exhausted())?;
                    }
                    let mut rows = g.try_retained_vector(
                        u64::try_from(complete_operations.len())
                            .map_err(|_| crate::replay_exhausted())?,
                    )?;
                    let result = (|| {
                        for op in complete_operations {
                            rows.try_push_owned(PrivateImportStage {
                                binding: op.binding(),
                                request: op.request(),
                            })
                            .map_err(|_| crate::replay_exhausted())?;
                        }
                        let replay = RecoveredImportStageCandidate::verify(
                            create,
                            &staged,
                            self.context,
                            self.digest,
                            digest,
                            creates.as_slice(),
                            rows.as_slice(),
                            g,
                            c,
                        )?;
                        let matches = replay.coordinates() == coordinates;
                        replay.release_checked()?;
                        if !matches {
                            return Err(crate::replay_corrupt());
                        }
                        Ok(())
                    })();
                    rows.release_checked()?;
                    result
                })();
                creates.release_checked()?;
                checked
            })();
            staged.release_checked()?;
            checked?;
            self.recheck_target(create, g, c)?;
            Ok(digest)
        })();
        match verified {
            Ok(digest) => Ok(ProspectivePrivateImportImage {
                bytes,
                digest,
                coordinates,
            }),
            Err(e) => {
                bytes.release_checked()?;
                Err(e)
            }
        }
    }
}

/// Exact private logical-dependency disposition; original child/lease grant
/// and Registry transfer belong exclusively to Core/Registry, not this value.
#[cfg(feature = "private-staging-settlement-fixture")]
pub struct PrivateImportSettlementDisposition<'p> {
    terminal: PrivateCreateTerminal<'p>,
    settlement_id: [u8; 16],
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl PrivateImportSettlementDisposition<'_> {
    pub fn terminal(&self) -> &PrivateCreateTerminal<'_> {
        &self.terminal
    }
    pub fn settlement_id(&self) -> [u8; 16] {
        self.settlement_id
    }
}

#[cfg(feature = "private-staging-settlement-fixture")]
impl<'a> PreparedPrivateImportPlan<'a> {
    /// Internal, non-persisted exact roster basis. This is one Transaction
    /// component of the static owner's full reviewed settlement preimage;
    /// Core separately retains all other identity/policy/claim evidence.
    fn emit_settlement_plan(
        &self,
        mut emit: impl FnMut(&[u8]) -> samueldb_error::Result<()>,
    ) -> samueldb_error::Result<()> {
        fn lp(
            bytes: &[u8],
            emit: &mut impl FnMut(&[u8]) -> samueldb_error::Result<()>,
        ) -> samueldb_error::Result<()> {
            let n = u64::try_from(bytes.len()).map_err(|_| crate::replay_exhausted())?;
            emit(&n.to_le_bytes())?;
            emit(bytes)
        }
        emit(b"SDB-private-plan-basis1")?;
        emit(&self.context.store)?;
        emit(&self.context.writer)?;
        emit(&self.context.object.to_le_bytes())?;
        emit(&self.context.previous_commit.to_le_bytes())?;
        emit(&self.context.preceding_sealed_digest)?;
        emit(&self.digest)?;
        lp(self.prefix.as_slice(), &mut emit)?;
        let (f, e, h) = self.base_coordinates();
        let (pf, pe, ph) = self.coordinates;
        for n in [f, e, pf, pe] {
            emit(&n.to_le_bytes())?;
        }
        emit(&h.to_le_bytes())?;
        emit(&ph.to_le_bytes())?;
        let entries = self.creates.replay().entries();
        emit(
            &u64::try_from(entries.len())
                .map_err(|_| crate::replay_exhausted())?
                .to_le_bytes(),
        )?;
        for entry in entries {
            let b = entry.binding();
            emit(&b.key.store)?;
            emit(&b.key.tenant)?;
            emit(&b.key.client)?;
            emit(&b.key.window.to_le_bytes())?;
            lp(b.key.kind.as_bytes(), &mut emit)?;
            lp(b.key.key, &mut emit)?;
            emit(&b.tx)?;
            emit(&b.object)?;
            emit(&b.digest)?;
            let reservation = entry.reservation();
            emit(&reservation.writer)?;
            emit(&reservation.object.to_le_bytes())?;
            emit(&reservation.ordinal.to_le_bytes())?;
            let Some(crate::TerminalCandidate::Committed { position, location }) = entry.terminal()
            else {
                return Err(crate::replay_denied());
            };
            emit(&position.to_le_bytes())?;
            emit(&location.writer)?;
            emit(&location.object.to_le_bytes())?;
            emit(&location.ordinal.to_le_bytes())?;
        }
        emit(
            &u64::try_from(self.operations().len())
                .map_err(|_| crate::replay_exhausted())?
                .to_le_bytes(),
        )?;
        for op in self.operations() {
            let b = op.binding();
            emit(&b.key.store)?;
            emit(&b.key.tenant)?;
            emit(&b.key.client)?;
            emit(&b.key.window.to_le_bytes())?;
            lp(b.key.kind.as_bytes(), &mut emit)?;
            lp(b.key.key, &mut emit)?;
            emit(&b.tx)?;
            emit(&b.digest)?;
            lp(op.request(), &mut emit)?;
            for n in [op.position, op.first, op.terminal] {
                emit(&n.to_le_bytes())?;
            }
        }
        Ok(())
    }

    /// Exact owned charged component prefixed by length by the static owner.
    /// No wire format, digest-only authorization or settlement authority.
    pub fn settlement_basis(
        &self,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<samueldb_resource::ChargedBuffer<'a, Vec<u8>>> {
        if !self.prefix.same_ledger(g) {
            return Err(crate::replay_denied());
        }
        let mut total = 0u64;
        self.emit_settlement_plan(|bytes| {
            import_cancel(c)?;
            g.consume_work(1)?;
            total = total
                .checked_add(u64::try_from(bytes.len()).map_err(|_| crate::replay_exhausted())?)
                .ok_or_else(crate::replay_exhausted)?;
            Ok(())
        })?;
        g.check_input_bytes(total)?;
        let mut basis = g.try_retained_vector(total)?;
        let copied = self.emit_settlement_plan(|bytes| {
            for chunk in bytes.chunks(64) {
                import_cancel(c)?;
                g.consume_work(u64::try_from(chunk.len()).map_err(|_| crate::replay_exhausted())?)?;
                for &byte in chunk {
                    basis.try_push(byte)?;
                }
            }
            Ok(())
        });
        match copied {
            Ok(()) => Ok(basis),
            Err(e) => {
                basis.release_checked()?;
                Err(e)
            }
        }
    }
    fn match_settlement_basis(
        &self,
        expected: &[u8],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        if !self.prefix.same_ledger(g) {
            return Err(crate::replay_denied());
        }
        let mut at = 0usize;
        self.emit_settlement_plan(|bytes| {
            let end = at
                .checked_add(bytes.len())
                .ok_or_else(crate::replay_exhausted)?;
            let actual = expected.get(at..end).ok_or_else(crate::replay_denied)?;
            if !import_bytes_equal(bytes, actual, g, c)? {
                return Err(crate::replay_denied());
            }
            at = end;
            Ok(())
        })?;
        if at != expected.len() {
            return Err(crate::replay_denied());
        }
        import_cancel(c)
    }

    /// Pre-effect exact logical owner settlement check. Static host supplies
    /// independently reviewed full basis bytes: u64-LE exact plan segment
    /// length, exact Transaction basis, then other owner facts. Transaction
    /// checks its own segment and both complete independently owned plans;
    /// it never authenticates other owners' policy or physical proof.
    #[allow(clippy::too_many_arguments)]
    pub fn validate_private_settlement(
        &self,
        drain: &crate::PrivateOriginalLogicalDrain<'_, 'a>,
        retained_successor: &Self,
        permit: &samueldb_core::PrivateSettlementPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        expected_basis: &[u8],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        permit.validate_current()?;
        let original = permit.original();
        let id = permit.identity();
        if !permit.same_ledger(g)
            || !drain.key.same_ledger(g)
            || !drain.prefix.same_ledger(g)
            || core::ptr::eq(self.prefix.as_slice(), retained_successor.prefix.as_slice())
            || !drain.identity.same_instance(id.instance())
            || drain.provider != id.provider()
            || drain.generation != id.generation()
            || drain.child != permit.child_sequence()
            || drain.store != original.store_id()
            || drain.scope != original.scope()
            || original.kind() != "d1c.create"
            || drain.window != original.window()
            || drain.digest != original.digest()
            || drain.terminal != permit.terminal()
            || drain.coordinates != self.base_coordinates()
            || drain.context != self.context
            || drain.prefix_digest != self.digest
            || drain.prefix_len != self.prefix.as_slice().len()
            || !import_bytes_equal(drain.key.as_slice(), original.key(), g, c)?
            || !import_bytes_equal(drain.prefix.as_slice(), self.prefix.as_slice(), g, c)?
            || !import_bytes_equal(expected_basis, permit.basis(), g, c)?
        {
            return Err(crate::replay_denied());
        }
        let actual = self.verify_original_terminal(original, current, g, c)?;
        let other = retained_successor.verify_original_terminal(original, current, g, c)?;
        let coordinates =
            |terminal: &PrivateCreateTerminal<'_>| samueldb_core::PrivateStageCommitCoordinates {
                transaction: terminal.binding().tx,
                object: terminal.binding().object,
                position: terminal.position(),
                wal_writer: terminal.location().writer,
                wal_object: terminal.location().object,
                wal_ordinal: terminal.location().ordinal,
            };
        if coordinates(&actual) != drain.terminal
            || coordinates(&other) != drain.terminal
            || actual.coordinates() != other.coordinates()
        {
            return Err(crate::replay_denied());
        }
        let len = u64::from_le_bytes(
            expected_basis
                .get(..8)
                .ok_or_else(crate::replay_denied)?
                .try_into()
                .map_err(|_| crate::replay_denied())?,
        );
        let end = usize::try_from(len)
            .map_err(|_| crate::replay_exhausted())?
            .checked_add(8)
            .ok_or_else(crate::replay_exhausted)?;
        // Other owner facts must not be omitted in the full basis.
        if end >= expected_basis.len() {
            return Err(crate::replay_denied());
        }
        let segment = expected_basis
            .get(8..end)
            .ok_or_else(crate::replay_denied)?;
        self.match_settlement_basis(segment, g, c)?;
        retained_successor.match_settlement_basis(segment, g, c)?;
        permit.validate_current()?;
        import_cancel(c)
    }

    /// S2 consumes exact original private diagnostic plan and actual logical
    /// drain marker once; the independently charged successor's exact plan
    /// remains held. Preflight refusal preserves both original slots. An
    /// uncertain checked release cannot recreate them or report a disposition.
    #[allow(clippy::too_many_arguments)]
    pub fn dispose_for_private_settlement<'s>(
        old: &mut Option<Self>,
        drain: &mut Option<crate::PrivateOriginalLogicalDrain<'_, 'a>>,
        retained_successor: &'s Self,
        permit: &samueldb_core::PrivateSettlementPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        expected_basis: &[u8],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<PrivateImportSettlementDisposition<'s>> {
        old.as_ref()
            .ok_or_else(crate::replay_denied)?
            .validate_private_settlement(
                drain.as_ref().ok_or_else(crate::replay_denied)?,
                retained_successor,
                permit,
                current,
                expected_basis,
                g,
                c,
            )?;
        let terminal =
            retained_successor.verify_original_terminal(permit.original(), current, g, c)?;
        permit.validate_current()?;
        let old = old.take().ok_or_else(crate::replay_denied)?;
        let drain = drain.take().ok_or_else(crate::replay_denied)?;
        old.release_checked()
            .and(drain.key.release_checked())
            .and(drain.prefix.release_checked())?;
        Ok(PrivateImportSettlementDisposition {
            terminal,
            settlement_id: permit.settlement_id(),
        })
    }
}

/// Selected pending-private successor intent, not a writer or a submitted
/// operation. Owns exact retained prospective roster and the current reviewed
/// full basis after one-use logical admission; no Core permit, provider object,
/// append token, terminal result or publication authority is retained.
#[cfg(feature = "private-staging-successor-fixture")]
pub struct PrivateNextStageIntent<'h, 'a> {
    plan: PreparedPrivateImportPlan<'a>,
    basis: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    record: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    successor: samueldb_core::database_id::InstanceIdentity<'h, 'a>,
    original: samueldb_core::database_id::InstanceIdentity<'h, 'a>,
    store: samueldb_core::database_id::StoreId,
    successor_provider: [u8; 32],
    successor_generation: u64,
    original_provider: [u8; 32],
    original_generation: u64,
    original_scope: samueldb_core::context::DurableScope,
    next_scope: samueldb_core::context::DurableScope,
    settlement: [u8; 16],
    child: u64,
    terminal: samueldb_core::PrivateStageCommitCoordinates,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl<'h, 'a> PrivateNextStageIntent<'h, 'a> {
    /// The exact selected first operation remains inert. Whole roster and
    /// basis stay privately owned; later stages are not admitted here.
    pub fn operation(&self) -> &PlannedPrivateImportOperation<'a> {
        &self.plan.operations()[0]
    }
    pub fn base_coordinates(&self) -> (u64, u64, u128) {
        self.plan.base_coordinates()
    }
    pub fn proposed_coordinates(&self) -> (u64, u64, u128) {
        let (_, e, h) = self.plan.base_coordinates();
        (self.operation().proposed_position(), e, h)
    }
    pub fn successor_sequence(&self) -> u64 {
        self.successor.sequence()
    }
    pub fn settlement_id(&self) -> [u8; 16] {
        self.settlement
    }
    /// Recheck the same pending owner lineage and complete actual physical
    /// typed logical base while the actual selected S5 permit is current.
    pub fn recheck(
        &self,
        permit: &samueldb_core::PrivateSuccessorPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        permit.validate_current()?;
        let id = permit.identity();
        let old = permit.original_identity();
        if !permit.same_ledger(g)
            || !self.basis.same_ledger(g)
            || !self.record.same_ledger(g)
            || !import_bytes_equal(self.record.as_slice(), permit.record(), g, c)?
            || !self.successor.same_instance(id.instance())
            || !self.original.same_instance(old.instance())
            || id.store_id() != self.store
            || old.store_id() != self.store
            || id.provider() != self.successor_provider
            || id.generation() != self.successor_generation
            || old.provider() != self.original_provider
            || old.generation() != self.original_generation
            || permit.original().scope() != self.original_scope
            || permit.next().scope() != self.next_scope
            || permit.child_sequence() != self.child
            || permit.settlement_id() != self.settlement
            || permit.terminal() != self.terminal
        {
            return Err(crate::replay_denied());
        }
        self.plan
            .validate_successor_intent(permit, current, self.basis.as_slice(), g, c)
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.plan
            .release_checked()
            .and(self.basis.release_checked())
            .and(self.record.release_checked())
    }
}

#[cfg(feature = "private-staging-successor-fixture")]
impl<'a> PreparedPrivateImportPlan<'a> {
    /// Validate the exact current pending owner, actual original settled base,
    /// complete retained reviewed roster, and distinct first successor intent
    /// in the same target scope without consuming the plan or creating a writer.
    fn validate_successor_intent(
        &self,
        permit: &samueldb_core::PrivateSuccessorPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        expected_basis: &[u8],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        permit.validate_current()?;
        import_cancel(c)?;
        let old = permit.original_identity();
        let next_id = permit.identity();
        let original = permit.original();
        let next = permit.next();
        if !permit.same_ledger(g)
            || old.same_instance(next_id)
            || old.instance().sequence() == next_id.instance().sequence()
            || old.store_id() != next_id.store_id()
            || old.store_id() != original.store_id()
            || next_id.store_id() != next.store_id()
            || next_id.store_id().bytes() != self.context.store
            || permit.child_sequence() == 0
            || permit.settlement_id() == [0; 16]
            || !import_bytes_equal(expected_basis, permit.basis(), g, c)?
        {
            return Err(crate::replay_denied());
        }
        let actual = self.verify_original_terminal(original, current, g, c)?;
        let binding = actual.binding();
        let physical = samueldb_core::PrivateStageCommitCoordinates {
            transaction: binding.tx,
            object: binding.object,
            position: actual.position(),
            wal_writer: actual.location().writer,
            wal_object: actual.location().object,
            wal_ordinal: actual.location().ordinal,
        };
        if physical != permit.terminal() || actual.coordinates() != self.base_coordinates() {
            return Err(crate::replay_denied());
        }
        let op = self.operations().first().ok_or_else(crate::replay_denied)?;
        let b = op.binding();
        let f = self.base_coordinates().0;
        let ordinal = current
            .records()
            .last()
            .ok_or_else(crate::replay_corrupt)?
            .ordinal();
        if next.store_id().bytes() != b.key.store
            || next.scope().tenant() != b.key.tenant
            || next.scope().client() != b.key.client
            || next.window() != b.key.window
            || next.kind() != b.key.kind
            || next.digest() != b.digest
            || !import_bytes_equal(next.key(), b.key.key, g, c)?
            || b.key.store != self.context.store
            || b.tx == binding.tx
            || op.position != f.checked_add(1).ok_or_else(crate::replay_exhausted)?
            || op.first != ordinal.checked_add(1).ok_or_else(crate::replay_exhausted)?
            || op.terminal <= op.first
            || samueldb_wal::request_digest(op.request(), g, c)? != b.digest
        {
            return Err(crate::replay_denied());
        }
        let len = u64::from_le_bytes(
            expected_basis
                .get(..8)
                .ok_or_else(crate::replay_denied)?
                .try_into()
                .map_err(|_| crate::replay_denied())?,
        );
        let end = usize::try_from(len)
            .map_err(|_| crate::replay_exhausted())?
            .checked_add(8)
            .ok_or_else(crate::replay_exhausted)?;
        if end >= expected_basis.len() {
            return Err(crate::replay_denied());
        }
        self.match_settlement_basis(
            expected_basis
                .get(8..end)
                .ok_or_else(crate::replay_denied)?,
            g,
            c,
        )?;
        permit.validate_current()?;
        import_cancel(c)
    }

    /// One-use selected logical intent preparation. Refusal before the slot
    /// is consumed preserves the exact prior retained successor plan and
    /// returns no intent. Physical custody, current policy, Registry S5
    /// admission, future append/barrier and visibility remain other owners.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_successor_admission<'h>(
        slot: &mut Option<Self>,
        permit: &samueldb_core::PrivateSuccessorPermit<'_, 'a>,
        host: &samueldb_core::database_id::HostRootIdentity<'h, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        expected_basis: &[u8],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<PrivateNextStageIntent<'h, 'a>> {
        let plan = slot.as_ref().ok_or_else(crate::replay_denied)?;
        plan.validate_successor_intent(permit, current, expected_basis, g, c)?;
        let id = permit.identity();
        let old = permit.original_identity();
        let successor = id.instance().project_to_host(host)?;
        let original = old.instance().project_to_host(host)?;
        let basis = copy_import_bytes(expected_basis, g, c)?;
        let record = match copy_import_bytes(permit.record(), g, c) {
            Ok(v) => v,
            Err(e) => {
                basis.release_checked()?;
                return Err(e);
            }
        };
        let checked = permit.validate_current().and(import_cancel(c));
        if let Err(e) = checked {
            basis.release_checked().and(record.release_checked())?;
            return Err(e);
        }
        let Some(plan) = slot.take() else {
            basis.release_checked().and(record.release_checked())?;
            return Err(crate::replay_denied());
        };
        Ok(PrivateNextStageIntent {
            plan,
            basis,
            record,
            successor,
            original,
            store: id.store_id(),
            successor_provider: id.provider(),
            successor_generation: id.generation(),
            original_provider: old.provider(),
            original_generation: old.generation(),
            original_scope: permit.original().scope(),
            next_scope: permit.next().scope(),
            settlement: permit.settlement_id(),
            child: permit.child_sequence(),
            terminal: permit.terminal(),
        })
    }
}

/// Immutable prospective exact first-stage extent. No Native write capability
/// nor positive terminal evidence. Full prefix is retained with canonical suffix.
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct PreparedPrivateNextExtent<'a> {
    image: ProspectivePrivateImportImage<'a>,
    prefix_len: usize,
    context: samueldb_wal::WalContext,
    settlement: [u8; 16],
    successor: u64,
    child: u64,
    tx: [u8; 16],
    request_digest: [u8; 32],
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl PreparedPrivateNextExtent<'_> {
    pub fn prefix(&self) -> &[u8] {
        &self.image.bytes()[..self.prefix_len]
    }
    pub fn suffix(&self) -> &[u8] {
        &self.image.bytes()[self.prefix_len..]
    }
    pub fn bytes(&self) -> &[u8] {
        self.image.bytes()
    }
    pub fn expected_digest(&self) -> [u8; 32] {
        self.image.digest()
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.image.coordinates()
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.image.release_checked()
    }
}

/// Exact independently replayed typed private row terminal candidate and
/// complete actual observed prefix. The static owner separately proves real
/// Native append and file barrier; copied prospective bytes are no authority.
/// This is not general Model adoption, receipt or following-stage admission.
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct PrivateStageReplayCandidate<'a> {
    replay: RecoveredImportStageCandidate<'a>,
    actual: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    key: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    store: [u8; 16],
    client: [u8; 16],
    terminal: samueldb_core::PrivateDispatchCommitCoordinates,
    digest: [u8; 32],
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl PrivateStageReplayCandidate<'_> {
    pub fn binding(&self) -> crate::RowReplayBinding<'_> {
        crate::RowReplayBinding {
            key: crate::ReplayKey {
                store: self.store,
                tenant: self.store,
                client: self.client,
                window: 1,
                kind: "d1c.write",
                key: self.key.as_slice(),
            },
            tx: self.terminal.transaction,
            digest: self.digest,
        }
    }
    pub fn position(&self) -> u64 {
        self.terminal.position
    }
    pub fn location(&self) -> crate::ReservationLocation {
        crate::ReservationLocation {
            writer: self.terminal.wal_writer,
            object: self.terminal.wal_object,
            ordinal: self.terminal.wal_ordinal,
        }
    }
    pub fn effect_count(&self) -> u64 {
        self.terminal.effect_count
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.replay.coordinates()
    }
    pub fn actual_bytes(&self) -> &[u8] {
        self.actual.as_slice()
    }
    pub fn private_commit_coordinates(&self) -> samueldb_core::PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.replay
            .release_checked()
            .and(self.actual.release_checked())
            .and(self.key.release_checked())
    }
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'h, 'a> PrivateNextStageIntent<'h, 'a> {
    fn validate_dispatch_identity(
        &self,
        permit: &samueldb_core::PrivateDispatchPermit<'_, 'a>,
        prior: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        permit.validate_current()?;
        let id = permit.identity();
        let old = permit.original_identity();
        if !permit.same_ledger(g)
            || !self.basis.same_ledger(g)
            || !self.record.same_ledger(g)
            || !self.successor.same_instance(id.instance())
            || !self.original.same_instance(old.instance())
            || id.store_id() != self.store
            || old.store_id() != self.store
            || id.provider() != self.successor_provider
            || id.generation() != self.successor_generation
            || old.provider() != self.original_provider
            || old.generation() != self.original_generation
            || permit.original().scope() != self.original_scope
            || permit.next().scope() != self.next_scope
            || permit.child_sequence() != self.child
            || permit.settlement_id() != self.settlement
            || permit.terminal() != self.terminal
            || !import_bytes_equal(self.basis.as_slice(), permit.basis(), g, c)?
            || !import_bytes_equal(self.record.as_slice(), permit.record(), g, c)?
        {
            return Err(crate::replay_denied());
        }
        let original = self
            .plan
            .verify_original_terminal(permit.original(), prior, g, c)?;
        let b = original.binding();
        let prior_terminal = samueldb_core::PrivateStageCommitCoordinates {
            transaction: b.tx,
            object: b.object,
            position: original.position(),
            wal_writer: original.location().writer,
            wal_object: original.location().object,
            wal_ordinal: original.location().ordinal,
        };
        let op = self.operation();
        let planned = op.binding();
        let next = permit.next();
        if prior_terminal != self.terminal
            || next.store_id().bytes() != planned.key.store
            || next.scope().tenant() != planned.key.tenant
            || next.scope().client() != planned.key.client
            || next.window() != planned.key.window
            || next.kind() != planned.key.kind
            || next.digest() != planned.digest
            || !import_bytes_equal(next.key(), planned.key.key, g, c)?
            || samueldb_wal::request_digest(op.request(), g, c)? != planned.digest
            || op.first
                != self
                    .terminal
                    .wal_ordinal
                    .checked_add(1)
                    .ok_or_else(crate::replay_exhausted)?
            || op.position
                != self
                    .terminal
                    .position
                    .checked_add(1)
                    .ok_or_else(crate::replay_exhausted)?
        {
            return Err(crate::replay_denied());
        }
        permit.validate_current()?;
        import_cancel(c)
    }

    /// Prepare only the first selected fresh row batch under the exact current
    /// selected Prepared permit and actual original readback. No physical effect.
    pub fn prepare_next_extent(
        &self,
        permit: &samueldb_core::PrivateDispatchPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<PreparedPrivateNextExtent<'a>> {
        if permit.phase() != samueldb_core::PrivateDispatchPhase::Prepared {
            return Err(crate::replay_denied());
        }
        self.validate_dispatch_identity(permit, current, g, c)?;
        let image = self.plan.materialize_operations(1, current, g, c)?;
        let valid = (|| {
            if image.coordinates() != self.proposed_coordinates()
                || image.bytes().len() <= current.bytes().len()
                || !import_bytes_equal(
                    image
                        .bytes()
                        .get(..current.bytes().len())
                        .ok_or_else(crate::replay_corrupt)?,
                    current.bytes(),
                    g,
                    c,
                )?
            {
                return Err(crate::replay_corrupt());
            }
            permit.validate_current()?;
            import_cancel(c)
        })();
        if let Err(e) = valid {
            image.release_checked()?;
            return Err(e);
        }
        let b = self.operation().binding();
        Ok(PreparedPrivateNextExtent {
            image,
            prefix_len: current.bytes().len(),
            context: current.context(),
            settlement: self.settlement,
            successor: self.successor.sequence(),
            child: self.child,
            tx: b.tx,
            request_digest: b.digest,
        })
    }

    /// After the static Native owner has independently obtained genuine actual
    /// append and file barrier evidence, compare its independently retained old
    /// and complete current observed scans against the exact prepared extent.
    /// A positive return is a typed replay candidate, never physical proof
    /// itself; after any unknown physical effect Core retains original debt.
    pub fn verify_written_next(
        &self,
        permit: &samueldb_core::PrivateDispatchPermit<'_, 'a>,
        extent: &PreparedPrivateNextExtent<'a>,
        prior: &samueldb_wal::SegmentScan<'_, 'a>,
        observed: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<PrivateStageReplayCandidate<'a>> {
        use samueldb_wal::Record;
        if permit.phase() != samueldb_core::PrivateDispatchPhase::DispatchPending {
            return Err(crate::replay_denied());
        }
        self.validate_dispatch_identity(permit, prior, g, c)?;
        let op = self.operation();
        let planned = op.binding();
        if !extent.image.bytes.same_ledger(g)
            || !observed.same_ledger(g)
            || extent.context != self.plan.context
            || extent.settlement != self.settlement
            || extent.successor != self.successor.sequence()
            || extent.child != self.child
            || extent.tx != planned.tx
            || extent.request_digest != planned.digest
            || extent.coordinates() != self.proposed_coordinates()
            || extent.prefix_len != prior.bytes().len()
            || core::ptr::eq(extent.prefix(), prior.bytes())
            || core::ptr::eq(extent.bytes(), observed.bytes())
            || observed.context() != extent.context
            || !observed.complete()
            || observed.sealed()
            || observed.has_open_batch()
            || observed.observed_digest() != extent.expected_digest()
            || !import_bytes_equal(extent.prefix(), prior.bytes(), g, c)?
            || !import_bytes_equal(extent.bytes(), observed.bytes(), g, c)?
        {
            return Err(crate::replay_denied());
        }
        let last = observed
            .records()
            .last()
            .ok_or_else(crate::replay_corrupt)?;
        let Record::Commit(commit) = last.record() else {
            return Err(crate::replay_denied());
        };
        let effect_count = u64::from(commit.count)
            .checked_sub(1)
            .ok_or_else(crate::replay_corrupt)?;
        if commit.tx != planned.tx
            || commit.digest != planned.digest
            || commit.position != op.position
            || commit.first != op.first
            || last.ordinal() != op.terminal
            || effect_count == 0
            || op
                .terminal
                .checked_sub(op.first)
                .and_then(|v| v.checked_sub(1))
                != Some(effect_count)
        {
            return Err(crate::replay_denied());
        }
        let mut creates = g.try_retained_vector(self.base_coordinates().1)?;
        let replay = (|| {
            for e in self.plan.creates.replay().entries() {
                creates
                    .try_push_owned(e.binding())
                    .map_err(|_| crate::replay_exhausted())?;
            }
            let r = RecoveredImportStageCandidate::verify(
                prior,
                observed,
                self.plan.context,
                self.plan.digest,
                extent.expected_digest(),
                creates.as_slice(),
                &[PrivateImportStage {
                    binding: planned,
                    request: op.request(),
                }],
                g,
                c,
            )?;
            let checked = (|| {
                let outcome = r
                    .rows()
                    .inspect_candidate(planned.key, Some(planned.digest), g)?;
                if r.coordinates() != self.proposed_coordinates()
                    || r.rows().len() != 1
                    || !matches!(outcome,crate::ReplayLookup::KnownDecision(crate::TerminalCandidate::Committed{position,location})
                        if position==commit.position&&location.writer==extent.context.writer&&location.object==extent.context.object&&location.ordinal==last.ordinal())
                {
                    return Err(crate::replay_denied());
                }
                permit.validate_current()?;
                import_cancel(c)
            })();
            match checked {
                Ok(()) => Ok(r),
                Err(e) => {
                    r.release_checked()?;
                    Err(e)
                }
            }
        })();
        if let Err(e) = creates.release_checked() {
            if let Ok(r) = replay {
                r.release_checked()?;
            }
            return Err(e);
        }
        let replay = replay?;
        let actual = match copy_import_bytes(observed.bytes(), g, c) {
            Ok(v) => v,
            Err(e) => {
                replay.release_checked()?;
                return Err(e);
            }
        };
        let key = match copy_import_bytes(planned.key.key, g, c) {
            Ok(v) => v,
            Err(e) => {
                actual.release_checked().and(replay.release_checked())?;
                return Err(e);
            }
        };
        if let Err(e) = permit.validate_current().and(import_cancel(c)) {
            actual
                .release_checked()
                .and(key.release_checked())
                .and(replay.release_checked())?;
            return Err(e);
        }
        Ok(PrivateStageReplayCandidate {
            replay,
            actual,
            key,
            store: planned.key.store,
            client: planned.key.client,
            digest: commit.digest,
            terminal: samueldb_core::PrivateDispatchCommitCoordinates {
                transaction: commit.tx,
                position: commit.position,
                wal_writer: extent.context.writer,
                wal_object: extent.context.object,
                wal_ordinal: last.ordinal(),
                effect_count,
            },
        })
    }
}

#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'a> PrivateStageReplayCandidate<'a> {
    // Independently captured physical bytes, not the retained candidate's
    // backing; the actual Native read and barrier remain the physical owner.
    fn validate_post_stage(
        &self,
        intent: &PrivateNextStageIntent<'_, 'a>,
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        expected_phase: samueldb_core::PrivatePostStagePhase,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        p.validate_current()?;
        import_cancel(c)?;
        let id = p.identity();
        let old = p.original_identity();
        let next = p.next();
        let b = self.binding();
        let planned = intent.operation().binding();
        if p.phase() != expected_phase
            || !p.same_ledger(g)
            || !self.actual.same_ledger(g)
            || !self.key.same_ledger(g)
            || !intent.successor.same_instance(id.instance())
            || !intent.original.same_instance(old.instance())
            || id.store_id() != intent.store
            || old.store_id() != intent.store
            || id.provider() != intent.successor_provider
            || id.generation() != intent.successor_generation
            || old.provider() != intent.original_provider
            || old.generation() != intent.original_generation
            || p.original().scope() != intent.original_scope
            || next.scope() != intent.next_scope
            || p.child_sequence() != intent.child
            || p.settlement_id() != intent.settlement
            || p.prior_terminal() != intent.terminal
            || p.terminal() != self.terminal
            || !intent.basis.same_ledger(g)
            || !intent.record.same_ledger(g)
            || !import_bytes_equal(intent.basis.as_slice(), p.basis(), g, c)?
            || !import_bytes_equal(intent.record.as_slice(), p.record(), g, c)?
            || next.store_id().bytes() != b.key.store
            || next.scope().tenant() != b.key.tenant
            || next.scope().client() != b.key.client
            || next.kind() != b.key.kind
            || next.window() != b.key.window
            || next.digest() != b.digest
            || !import_bytes_equal(next.key(), b.key.key, g, c)?
            || planned.tx != b.tx
            || planned.digest != b.digest
            || planned.key.store != b.key.store
            || planned.key.tenant != b.key.tenant
            || planned.key.client != b.key.client
            || planned.key.window != b.key.window
            || planned.key.kind != b.key.kind
            || !import_bytes_equal(planned.key.key, b.key.key, g, c)?
            || self.coordinates() != intent.proposed_coordinates()
            || !current.same_ledger(g)
            || current.context() != intent.plan.context
            || !current.complete()
            || current.sealed()
            || current.has_open_batch()
            || current.last_commit() != self.position()
            || core::ptr::eq(current.bytes(), self.actual_bytes())
            || !import_bytes_equal(current.bytes(), self.actual_bytes(), g, c)?
            || !self.replay.creates().complete_candidate()
            || self.replay.rows().is_blocked()
            || self.replay.rows().len() != 1
        {
            return Err(crate::replay_denied());
        }
        let original = p.original();
        let entry = self
            .replay
            .creates()
            .entries()
            .last()
            .ok_or_else(crate::replay_corrupt)?;
        let cb = entry.binding();
        let prior = p.prior_terminal();
        if original.store_id().bytes() != cb.key.store
            || original.scope().tenant() != cb.key.tenant
            || original.scope().client() != cb.key.client
            || original.window() != cb.key.window
            || original.kind() != cb.key.kind
            || original.digest() != cb.digest
            || !import_bytes_equal(original.key(), cb.key.key, g, c)?
            || cb.tx != prior.transaction
            || cb.object != prior.object
            || !matches!(entry.terminal(),Some(crate::TerminalCandidate::Committed{position,location}) if position==prior.position&&location.writer==prior.wal_writer&&location.object==prior.wal_object&&location.ordinal==prior.wal_ordinal)
        {
            return Err(crate::replay_denied());
        }
        let last = current.records().last().ok_or_else(crate::replay_corrupt)?;
        let samueldb_wal::Record::Commit(commit) = last.record() else {
            return Err(crate::replay_corrupt());
        };
        if last.ordinal() != self.terminal.wal_ordinal
            || commit.position != self.terminal.position
            || commit.tx != self.terminal.transaction
            || commit.digest != b.digest
            || u64::from(commit.count).checked_sub(1) != Some(self.effect_count())
        {
            return Err(crate::replay_denied());
        }
        if !matches!(self.replay.rows().inspect_candidate(b.key,Some(b.digest),g)?,crate::ReplayLookup::KnownDecision(crate::TerminalCandidate::Committed{position,location}) if position==self.position()&&location==self.location())
        {
            return Err(crate::replay_denied());
        }
        p.validate_current()?;
        import_cancel(c)
    }

    fn validate_recovery(
        &self,
        intent: &PrivateNextStageIntent<'_, 'a>,
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        self.validate_post_stage(
            intent,
            p,
            current,
            samueldb_core::PrivatePostStagePhase::Recovery,
            g,
            c,
        )
    }
    /// Recover permanent logical Catalog owner state from the actual exact
    /// post-stage scan. Distinct from replay proposal and ordinary create.
    pub fn recover_catalog<'h>(
        &self,
        intent: &PrivateNextStageIntent<'h, 'a>,
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<samueldb_catalog::RecoveredPrivateCatalog<'h, 'a>> {
        use samueldb_catalog::{
            RecoveredPrivateCatalog, RecoveredPrivateDescriptorInput, RecoveredPrivateFieldInput,
            RecoveredPrivateShapeInput,
        };
        use samueldb_storage_api::D1cDecodedShape;
        use samueldb_wal::Record;
        self.validate_recovery(intent, p, current, g, c)?;
        let mut catalog =
            RecoveredPrivateCatalog::begin_recovery(p, &intent.successor, self.coordinates(), g)?;
        let build = (|| {
            for entry in self.replay.creates().entries() {
                import_cancel(c)?;
                let b = entry.binding();
                let Some(crate::TerminalCandidate::Committed { position, location }) =
                    entry.terminal()
                else {
                    return Err(crate::replay_corrupt());
                };
                let idx =
                    usize::try_from(location.ordinal).map_err(|_| crate::replay_exhausted())?;
                let commit_record = current
                    .records()
                    .get(idx)
                    .ok_or_else(crate::replay_corrupt)?;
                let Record::Commit(commit) = commit_record.record() else {
                    return Err(crate::replay_corrupt());
                };
                if commit_record.ordinal() != location.ordinal
                    || commit.tx != b.tx
                    || commit.digest != b.digest
                    || commit.position != position
                {
                    return Err(crate::replay_corrupt());
                }
                let midx = usize::try_from(
                    commit
                        .first
                        .checked_add(1)
                        .ok_or_else(crate::replay_exhausted)?,
                )
                .map_err(|_| crate::replay_exhausted())?;
                let Record::Mutation(m) = current
                    .records()
                    .get(midx)
                    .ok_or_else(crate::replay_corrupt)?
                    .record()
                else {
                    return Err(crate::replay_corrupt());
                };
                // A create mutation writes the reserved Catalog object; the
                // allocated object is its canonical key, not its target.
                // Reuse the complete owner range verifier, including exact
                // descriptor-derived create request digest and allocated key.
                let prior = position.checked_sub(1).ok_or_else(crate::replay_corrupt)?;
                let checked = crate::commit::check_create_range(
                    b,
                    prior,
                    prior,
                    current,
                    commit.first,
                    idx,
                    Some(m.value),
                    g,
                    c,
                )?;
                if checked.terminal != (crate::TerminalCandidate::Committed { position, location })
                    || checked.next_frontier != position
                    || checked.next_epoch != position
                {
                    return Err(crate::replay_corrupt());
                }
                let d = samueldb_storage_api::decode_d1c_descriptor(m.value, g, c)?;
                let decode = |n: u64| {
                    samueldb_model::DeclaredType::decode_d1c_code(
                        u8::try_from(n).map_err(|_| crate::replay_corrupt())?,
                    )
                };
                let mut fields = g.try_retained_vector::<RecoveredPrivateFieldInput<'_>>(0)?;
                let built = (|| {
                    let shape = match d.shape() {
                        D1cDecodedShape::Kv {
                            key_type,
                            value_type,
                        } => RecoveredPrivateShapeInput::Kv {
                            key: decode(key_type)?,
                            value: decode(value_type)?,
                        },
                        D1cDecodedShape::Relation {
                            primary,
                            fields: mut cursor,
                        } => {
                            // Exact field count pass; no uncharged growth.
                            let mut count = 0u64;
                            while cursor.next(g, c)?.is_some() {
                                count = count.checked_add(1).ok_or_else(crate::replay_exhausted)?;
                            }
                            cursor.finish()?;
                            // Replace zero-length ticket only after checked release.
                            let mut owned = g.try_retained_vector(count)?;
                            let D1cDecodedShape::Relation {
                                fields: mut cursor, ..
                            } = d.shape()
                            else {
                                owned.release_checked()?;
                                return Err(crate::replay_corrupt());
                            };
                            let parsed = (|| {
                                while let Some(f) = cursor.next(g, c)? {
                                    let input = RecoveredPrivateFieldInput {
                                        name: f.name,
                                        spec: samueldb_model::FieldSpec::projected(
                                            f.id,
                                            decode(f.type_code)?,
                                            f.nullable,
                                            f.id == primary,
                                        )?,
                                    };
                                    owned
                                        .try_push_owned(input)
                                        .map_err(|_| crate::replay_exhausted())?;
                                }
                                cursor.finish()
                            })();
                            if let Err(e) = parsed {
                                owned.release_checked()?;
                                return Err(e);
                            }
                            core::mem::swap(&mut fields, &mut owned);
                            owned.release_checked()?;
                            RecoveredPrivateShapeInput::Relation(fields.as_slice())
                        }
                    };
                    catalog.push_replayed(
                        p,
                        RecoveredPrivateDescriptorInput {
                            object: b.object,
                            position,
                            epoch: d.epoch(),
                            transaction: b.tx,
                            digest: b.digest,
                            key: b.key.key,
                            name: d.name(),
                            bytes: m.value,
                            shape,
                        },
                        g,
                    )
                })();
                fields.release_checked()?;
                built?;
            }
            self.validate_recovery(intent, p, current, g, c)?;
            catalog.finish_recovery(p, g)
        })();
        match build {
            Ok(()) => Ok(catalog),
            Err(e) => {
                catalog.release_checked()?;
                Err(e)
            }
        }
    }
}

#[cfg(feature = "private-staging-row-recovery-fixture")]
enum RecoveredRowValue<'a> {
    Kv(samueldb_model::Value<'a>),
    Relation(samueldb_storage_api::D1cDecodedRow<'a>),
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
struct RecoveredRowInput<'p, 'a> {
    mutation: samueldb_wal::Mutation<'p>,
    key: samueldb_model::Value<'a>,
    value: RecoveredRowValue<'a>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl RecoveredRowInput<'_, '_> {
    fn release_checked(self) -> samueldb_error::Result<()> {
        self.key.release_checked().and(match self.value {
            RecoveredRowValue::Kv(v) => v.release_checked(),
            RecoveredRowValue::Relation(r) => r.release_checked(),
        })
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'a> PrivateStageReplayCandidate<'a> {
    /// Actual owner adoption: decode every independently checked row from
    /// current physical replay, not caller row projections or prospective bytes.
    pub fn recover_model<'h>(
        &self,
        intent: &PrivateNextStageIntent<'h, 'a>,
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<samueldb_model::RecoveredPrivateModel<'h, 'a>> {
        let catalog = self.recover_catalog(intent, p, current, g, c)?;
        let terminal = current.records().last().ok_or_else(crate::replay_corrupt);
        let checked = (|| {
            let samueldb_wal::Record::Commit(commit) = terminal?.record() else {
                return Err(crate::replay_corrupt());
            };
            let first = usize::try_from(
                commit
                    .first
                    .checked_add(1)
                    .ok_or_else(crate::replay_exhausted)?,
            )
            .map_err(|_| crate::replay_exhausted())?;
            let end = usize::try_from(self.terminal.wal_ordinal)
                .map_err(|_| crate::replay_exhausted())?;
            let records = current
                .records()
                .get(first..end)
                .ok_or_else(crate::replay_corrupt)?;
            if u64::try_from(records.len()).map_err(|_| crate::replay_exhausted())?
                != self.effect_count()
            {
                return Err(crate::replay_corrupt());
            }
            Ok(records)
        })();
        let records = match checked {
            Ok(v) => v,
            Err(e) => {
                catalog.release_checked()?;
                return Err(e);
            }
        };
        let mut temp = match g.try_retained_vector(self.effect_count()) {
            Ok(v) => v,
            Err(e) => {
                catalog.release_checked()?;
                return Err(e);
            }
        };
        let parsed = (|| {
            let mut field_count = 0u64;
            for rec in records {
                import_cancel(c)?;
                p.validate_current()?;
                g.consume_work(1)?;
                let samueldb_wal::Record::Mutation(m) = rec.record() else {
                    return Err(crate::replay_corrupt());
                };
                if m.tx != self.terminal.transaction
                    || m.old_position.is_some()
                    || m.kind != 1
                    || m.value_kind != 1
                {
                    return Err(crate::replay_corrupt());
                }
                // Exact selected contiguous allocation census permits an O(1)
                // index, without uncharged binary comparisons or fallback.
                let d = usize::try_from(
                    u128::from_be_bytes(m.object)
                        .checked_sub(2)
                        .ok_or_else(crate::replay_corrupt)?,
                )
                .map_err(|_| crate::replay_exhausted())?;
                let descriptor = catalog.entries().get(d).ok_or_else(crate::replay_corrupt)?;
                g.consume_work(16)?;
                if descriptor.object() != m.object {
                    return Err(crate::replay_corrupt());
                }
                let desc = samueldb_storage_api::decode_d1c_descriptor(descriptor.bytes(), g, c)?;
                let key = samueldb_storage_api::decode_d1c_key(&desc, m.key, g, c)?;
                let value = match desc.shape() {
                    samueldb_storage_api::D1cDecodedShape::Kv { .. } => {
                        samueldb_storage_api::decode_d1c_kv_value(&desc, m.value, g, c)
                            .map(RecoveredRowValue::Kv)
                    }
                    samueldb_storage_api::D1cDecodedShape::Relation { .. } => {
                        samueldb_storage_api::decode_d1c_row(&desc, m.key, m.value, g, c)
                            .map(RecoveredRowValue::Relation)
                    }
                };
                let value = match value {
                    Ok(v) => v,
                    Err(e) => {
                        key.release_checked()?;
                        return Err(e);
                    }
                };
                let row = RecoveredRowInput {
                    mutation: m,
                    key,
                    value,
                };
                let count = match &row.value {
                    RecoveredRowValue::Kv(_) => Ok(field_count),
                    RecoveredRowValue::Relation(r) => u64::try_from(r.fields().len())
                        .map_err(|_| crate::replay_exhausted())
                        .and_then(|n| {
                            field_count
                                .checked_add(n)
                                .ok_or_else(crate::replay_exhausted)
                        }),
                };
                field_count = match count {
                    Ok(v) => v,
                    Err(e) => {
                        row.release_checked()?;
                        return Err(e);
                    }
                };
                if let Err(row) = temp.try_push_owned(row) {
                    row.release_checked()?;
                    return Err(crate::replay_exhausted());
                }
            }
            Ok(field_count)
        })();
        // Keep the Catalog in a local option so only the actual Model owner
        // consumes it, and every pre-adoption failure can explicitly release.
        let mut catalog = Some(catalog);
        let adopted = (|| {
            let mut fields = g.try_retained_vector(parsed?)?;
            let result = (|| {
                for row in temp.as_slice() {
                    if let RecoveredRowValue::Relation(r) = &row.value {
                        for f in r.fields() {
                            import_cancel(c)?;
                            g.consume_work(1)?;
                            fields
                                .try_push_owned(samueldb_model::RecoveredPrivateFieldInput {
                                    id: f.id(),
                                    value: f.value(),
                                })
                                .map_err(|_| crate::replay_exhausted())?
                        }
                    }
                }
                let mut inputs = g.try_retained_vector(self.effect_count())?;
                let build = (|| {
                    let mut offset = 0usize;
                    for row in temp.as_slice() {
                        import_cancel(c)?;
                        let value = match &row.value {
                            RecoveredRowValue::Kv(v) => {
                                samueldb_model::RecoveredPrivateRowValue::Kv(v)
                            }
                            RecoveredRowValue::Relation(r) => {
                                let end = offset
                                    .checked_add(r.fields().len())
                                    .ok_or_else(crate::replay_exhausted)?;
                                let view = fields
                                    .as_slice()
                                    .get(offset..end)
                                    .ok_or_else(crate::replay_corrupt)?;
                                offset = end;
                                samueldb_model::RecoveredPrivateRowValue::Relation(view)
                            }
                        };
                        inputs
                            .try_push_owned(samueldb_model::RecoveredPrivateRowInput {
                                object: row.mutation.object,
                                position: self.position(),
                                old_position: row.mutation.old_position,
                                canonical_key: row.mutation.key,
                                canonical_row: row.mutation.value,
                                key: &row.key,
                                value,
                            })
                            .map_err(|_| crate::replay_exhausted())?;
                    }
                    if offset != fields.as_slice().len() {
                        return Err(crate::replay_corrupt());
                    }
                    self.validate_recovery(intent, p, current, g, c)?;
                    match samueldb_model::RecoveredPrivateModel::adopt_private(
                        catalog.take().ok_or_else(crate::replay_corrupt)?,
                        p,
                        inputs.as_slice(),
                        g,
                        c,
                    ) {
                        Ok(v) => Ok(v),
                        Err((e, v)) => {
                            catalog = Some(v);
                            Err(e)
                        }
                    }
                })();
                if let Err(e) = inputs.release_checked() {
                    if let Ok(mut model) = build {
                        model.retain_unresolved();
                    }
                    return Err(e);
                }
                build
            })();
            if let Err(e) = fields.release_checked() {
                if let Ok(mut model) = result {
                    model.retain_unresolved();
                }
                return Err(e);
            }
            result
        })();
        let mut cleanup = Ok(());
        while let Some(row) = temp.swap_remove_owned(0) {
            cleanup = cleanup.and(row.release_checked())
        }
        cleanup = cleanup.and(temp.release_checked());
        if let Some(v) = catalog {
            cleanup = cleanup.and(v.release_checked())
        }
        if let Err(e) = cleanup {
            if let Ok(mut model) = adopted {
                model.retain_unresolved();
            }
            return Err(e);
        }
        adopted
    }
}

/// Complete exact roster progress is diagnostic only. A missing next row
/// is an immutable planned intent, never an authorization or absent durable
/// outcome for an operation that may already have been dispatched.
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub struct PrivateImportDisposition<'v, 'a> {
    operations: &'v [PlannedPrivateImportOperation<'a>],
    committed: usize,
    committed_count: u64,
    total_count: u64,
    coordinates: (u64, u64, u128),
    terminal: samueldb_core::PrivateDispatchCommitCoordinates,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'v, 'a> PrivateImportDisposition<'v, 'a> {
    pub fn committed_count(&self) -> u64 {
        self.committed_count
    }
    pub fn total_count(&self) -> u64 {
        self.total_count
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.coordinates
    }
    pub fn terminal(&self) -> samueldb_core::PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub fn complete(&self) -> bool {
        self.committed == self.operations.len()
    }
    pub fn next(&self) -> Option<&'v PlannedPrivateImportOperation<'a>> {
        self.operations.get(self.committed)
    }
    pub fn operations(&self) -> &'v [PlannedPrivateImportOperation<'a>] {
        self.operations
    }
}

/// Actual retired row evidence and retained immutable full plan, kept
/// separately from retired Model/Native/child/lease custody. It cannot
/// establish retirement itself; only a fresh exact post-retirement permit
/// can review it. No ordinary writer or prepared append is retained.
#[cfg(feature = "private-staging-plan-disposition-fixture")]
#[must_use]
pub struct RetainedPrivateImportPlan<'h, 'a> {
    intent: Option<PrivateNextStageIntent<'h, 'a>>,
    actual: Option<samueldb_resource::ChargedBuffer<'a, Vec<u8>>>,
    observed_digest: [u8; 32],
    terminal: samueldb_core::PrivateDispatchCommitCoordinates,
    unresolved: bool,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'h, 'a> PrivateNextStageIntent<'h, 'a> {
    fn retain_plan_unresolved(&mut self) {
        self.plan.prefix.retain_unresolved();
        self.plan.operations.retain_unresolved();
        self.plan.creates.0.retain_unresolved();
        for op in self.plan.operations.as_mut_slice() {
            op.key.retain_unresolved();
            op.request.retain_unresolved();
        }
        self.basis.retain_unresolved();
        self.record.retain_unresolved();
    }

    /// Move exact previous verified actual postimage and immutable roster
    /// out of retiring row owner. This is pre-completion evidence retention,
    /// not a statement that physical/logical retirement succeeded.
    /// Preflight refusal preserves both original slots; disposal failure
    /// fences custody and requires original owner resolution.
    pub fn retain_for_disposition(
        intent: &mut Option<Self>,
        candidate: &mut Option<PrivateStageReplayCandidate<'a>>,
        p: &samueldb_core::PrivateRowRetirementPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<RetainedPrivateImportPlan<'h, 'a>> {
        let i = intent.as_ref().ok_or_else(crate::replay_denied)?;
        let row = candidate.as_ref().ok_or_else(crate::replay_denied)?;
        row.validate_post_stage(
            i,
            p,
            current,
            samueldb_core::PrivatePostStagePhase::Retirement,
            g,
            c,
        )?;
        i.plan
            .verify_actual_roster_prefix(current, row.terminal, g, c)?;
        p.validate_current()?;
        import_cancel(c)?;
        let row = candidate.take().ok_or_else(crate::replay_denied)?;
        let mut actual = row.actual;
        let terminal = row.terminal;
        if let Err(e) = row.replay.release_checked().and(row.key.release_checked()) {
            actual.retain_unresolved();
            if let Some(i) = intent.as_mut() {
                i.retain_plan_unresolved()
            }
            return Err(e);
        }
        Ok(RetainedPrivateImportPlan {
            intent: intent.take(),
            actual: Some(actual),
            observed_digest: current.observed_digest(),
            terminal,
            unresolved: false,
        })
    }
}

#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'a> PreparedPrivateImportPlan<'a> {
    /// Independently replay the entire actual selected committed prefix from
    /// retained actual create-only base and all exact planned requests in
    /// order. Known last terminal supplied by Core must match the actual last
    /// physical and typed outcome; no inference from a future proposed image.
    fn verify_actual_roster_prefix(
        &self,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        terminal: samueldb_core::PrivateDispatchCommitCoordinates,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<usize> {
        let (n, replay) = self.recover_actual_roster_prefix(current, terminal, g, c)?;
        replay.release_checked()?;
        Ok(n)
    }

    // Return the same strictly checked typed census to a separately qualified
    // actual post-barrier owner, without rebuilding or discarding it.
    fn recover_actual_roster_prefix(
        &self,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        terminal: samueldb_core::PrivateDispatchCommitCoordinates,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<(usize, RecoveredImportStageCandidate<'a>)> {
        import_cancel(c)?;
        let base = self.base_coordinates();
        if !self.prefix.same_ledger(g)
            || !self.operations.same_ledger(g)
            || !current.same_ledger(g)
            || current.context() != self.context
            || !current.complete()
            || current.sealed()
            || current.has_open_batch()
            || current.last_commit() != terminal.position
            || terminal.wal_writer != self.context.writer
            || terminal.wal_object != self.context.object
            || core::ptr::eq(current.bytes(), self.prefix.as_slice())
        {
            return Err(crate::replay_denied());
        }
        let n = terminal
            .position
            .checked_sub(base.0)
            .ok_or_else(crate::replay_denied)?;
        let committed = usize::try_from(n).map_err(|_| crate::replay_exhausted())?;
        let total =
            u64::try_from(self.operations().len()).map_err(|_| crate::replay_exhausted())?;
        if n == 0 || n > total {
            return Err(crate::replay_denied());
        }
        let operations = self
            .operations()
            .get(..committed)
            .ok_or_else(crate::replay_denied)?;
        let last = operations.last().ok_or_else(crate::replay_denied)?;
        if last.tx != terminal.transaction
            || last.terminal != terminal.wal_ordinal
            || last.position != terminal.position
            || last
                .terminal
                .checked_sub(last.first)
                .and_then(|n| n.checked_sub(1))
                != Some(terminal.effect_count)
        {
            return Err(crate::replay_denied());
        }
        let retained = samueldb_wal::scan_segment(self.prefix.as_slice(), self.context, g, c)?;
        let result = (|| {
            self.recheck_target(&retained, g, c)?;
            let mut creates = g.try_retained_vector(base.1)?;
            let result = (|| {
                for entry in self.creates.replay().entries() {
                    import_cancel(c)?;
                    g.consume_work(1)?;
                    creates.try_push(entry.binding())?;
                }
                let mut rows = g.try_retained_vector(n)?;
                let result = (|| {
                    for op in operations {
                        import_cancel(c)?;
                        g.consume_work(1)?;
                        if !op.key.same_ledger(g) || !op.request.same_ledger(g) {
                            return Err(crate::replay_denied());
                        }
                        rows.try_push_owned(PrivateImportStage {
                            binding: op.binding(),
                            request: op.request(),
                        })
                        .map_err(|_| crate::replay_exhausted())?;
                    }
                    let replay = RecoveredImportStageCandidate::verify(
                        &retained,
                        current,
                        self.context,
                        self.digest,
                        current.observed_digest(),
                        creates.as_slice(),
                        rows.as_slice(),
                        g,
                        c,
                    )?;
                    let checked = (|| {
                        if replay.coordinates() != (terminal.position, base.1, base.2)
                            || replay.rows().len() != committed
                            || replay.rows().is_blocked()
                        {
                            return Err(crate::replay_denied());
                        }
                        for op in operations {
                            import_cancel(c)?;
                            g.consume_work(1)?;
                            let Some(record) = current.records().get(
                                usize::try_from(op.terminal)
                                    .map_err(|_| crate::replay_exhausted())?,
                            ) else {
                                return Err(crate::replay_corrupt());
                            };
                            let samueldb_wal::Record::Commit(commit) = record.record() else {
                                return Err(crate::replay_corrupt());
                            };
                            if record.ordinal() != op.terminal
                                || commit.position != op.position
                                || commit.first != op.first
                                || commit.tx != op.tx
                                || commit.digest != op.digest
                                || !matches!(replay.rows().inspect_candidate(op.binding().key,Some(op.digest),g)?,crate::ReplayLookup::KnownDecision(crate::TerminalCandidate::Committed{position,location}) if position==op.position&&location.writer==self.context.writer&&location.object==self.context.object&&location.ordinal==op.terminal)
                            {
                                return Err(crate::replay_denied());
                            }
                        }
                        let last = current.records().last().ok_or_else(crate::replay_corrupt)?;
                        if last.ordinal() != terminal.wal_ordinal {
                            return Err(crate::replay_denied());
                        }
                        import_cancel(c)
                    })();
                    match checked {
                        Ok(()) => Ok(replay),
                        Err(e) => {
                            replay.release_checked()?;
                            Err(e)
                        }
                    }
                })();
                if let Err(e) = rows.release_checked() {
                    if let Ok(replay) = result {
                        replay.release_checked()?
                    }
                    return Err(e);
                }
                result
            })();
            if let Err(e) = creates.release_checked() {
                if let Ok(replay) = result {
                    replay.release_checked()?
                }
                return Err(e);
            }
            result
        })();
        if let Err(e) = retained.release_checked() {
            if let Ok(replay) = result {
                replay.release_checked()?
            }
            return Err(e);
        }
        Ok((committed, result?))
    }
}

#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'h, 'a> RetainedPrivateImportPlan<'h, 'a> {
    /// Fresh exact post-retirement permit, actual independent new current
    /// observation, full original retained basis and entire typed census.
    /// No next operation is submitted or authorized by this method.
    pub fn review_disposition<'v>(
        &'v self,
        p: &'v samueldb_core::PrivatePlanDispositionPermit<'_, 'a>,
        current: &'v samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<PrivateImportDisposition<'v, 'a>> {
        p.validate_current()?;
        import_cancel(c)?;
        let i = self.intent.as_ref().ok_or_else(crate::replay_denied)?;
        let actual = self.actual.as_ref().ok_or_else(crate::replay_denied)?;
        let id = p.identity();
        let old = p.original_identity();
        let prev = p.next();
        let b = i.operation().binding();
        let original = p.original();
        let create = i
            .plan
            .creates
            .replay()
            .entries()
            .last()
            .ok_or_else(crate::replay_corrupt)?
            .binding();
        if self.unresolved
            || !p.same_ledger(g)
            || !actual.same_ledger(g)
            || !i.basis.same_ledger(g)
            || !i.record.same_ledger(g)
            || !i.successor.same_instance(id.instance())
            || !i.original.same_instance(old.instance())
            || id.store_id() != i.store
            || old.store_id() != i.store
            || id.provider() != i.successor_provider
            || id.generation() != i.successor_generation
            || old.provider() != i.original_provider
            || old.generation() != i.original_generation
            || p.child_sequence() != i.child
            || p.settlement_id() != i.settlement
            || p.prior_terminal() != i.terminal
            || p.terminal() != self.terminal
            || original.scope() != i.original_scope
            || original.store_id().bytes() != create.key.store
            || original.scope().tenant() != create.key.tenant
            || original.scope().client() != create.key.client
            || original.window() != create.key.window
            || original.kind() != create.key.kind
            || original.digest() != create.digest
            || !import_bytes_equal(original.key(), create.key.key, g, c)?
            || prev.scope() != i.next_scope
            || prev.store_id().bytes() != b.key.store
            || prev.scope().tenant() != b.key.tenant
            || prev.scope().client() != b.key.client
            || prev.window() != b.key.window
            || prev.kind() != b.key.kind
            || prev.digest() != b.digest
            || !import_bytes_equal(prev.key(), b.key.key, g, c)?
            || !import_bytes_equal(i.basis.as_slice(), p.basis(), g, c)?
            || !import_bytes_equal(i.record.as_slice(), p.record(), g, c)?
            || core::ptr::eq(current.bytes(), actual.as_slice())
            || current.observed_digest() != self.observed_digest
            || !import_bytes_equal(current.bytes(), actual.as_slice(), g, c)?
        {
            return Err(crate::replay_denied());
        }
        // Check entire original plan preimage, including unsubmitted suffix,
        // against the original complete reviewed owner basis component.
        let basis = i.basis.as_slice();
        let n = u64::from_le_bytes(
            basis
                .get(..8)
                .ok_or_else(crate::replay_denied)?
                .try_into()
                .map_err(|_| crate::replay_denied())?,
        );
        let end = usize::try_from(n)
            .map_err(|_| crate::replay_exhausted())?
            .checked_add(8)
            .ok_or_else(crate::replay_exhausted)?;
        if end >= basis.len() {
            return Err(crate::replay_denied());
        }
        i.plan
            .match_settlement_basis(basis.get(8..end).ok_or_else(crate::replay_denied)?, g, c)?;
        let committed = i
            .plan
            .verify_actual_roster_prefix(current, self.terminal, g, c)?;
        // This selected retirement cell has one authentic prior row. Any
        // additional physical row requires its own independent typed owner
        // dispatch/recovery/retirement, not an expanded claim from bytes.
        if committed != 1 || self.terminal.transaction != b.tx {
            return Err(crate::replay_denied());
        }
        p.validate_current()?;
        import_cancel(c)?;
        Ok(PrivateImportDisposition {
            operations: i.plan.operations(),
            committed,
            committed_count: u64::try_from(committed).map_err(|_| crate::replay_exhausted())?,
            total_count: u64::try_from(i.plan.operations().len())
                .map_err(|_| crate::replay_exhausted())?,
            coordinates: (
                self.terminal.position,
                i.base_coordinates().1,
                i.base_coordinates().2,
            ),
            terminal: self.terminal,
        })
    }
    pub fn retain_unresolved(&mut self) {
        self.unresolved = true;
        if let Some(i) = self.intent.as_mut() {
            i.retain_plan_unresolved()
        }
        if let Some(a) = self.actual.as_mut() {
            a.retain_unresolved()
        }
    }
    /// Explicit diagnostic disposal, never StoreID claim release or a next
    /// writer/receipt; static owner decides when complete roster can be dropped.
    pub fn release_checked(mut self) -> samueldb_error::Result<()> {
        if self.unresolved {
            return Err(crate::replay_denied());
        }
        let i = self.intent.take().ok_or_else(crate::replay_denied)?;
        let a = self.actual.take().ok_or_else(crate::replay_denied)?;
        i.release_checked().and(a.release_checked())
    }
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl Drop for RetainedPrivateImportPlan<'_, '_> {
    fn drop(&mut self) {
        if self.intent.is_some() || self.actual.is_some() {
            self.retain_unresolved()
        }
    }
}

#[cfg(all(test, feature = "private-staging-plan-disposition-fixture"))]
mod roster_disposition_tests {
    use super::*;
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_storage_api::{
        D1cDescriptorShape, D1cObjectDescriptor, D1cRowEffect, D1cRowMutation, F1Header, FileKind,
    };
    use samueldb_wal::{Begin, Commit, Mutation, OperationKey, Reservation, WalContext};

    // Synthetic owner-codec vector exclusively for the pure prefix checker.
    // No Core disposition permit, native physical submission or actual
    // durable result is manufactured by this test. Actual owner integration
    // checks an independently read committed first stage separately.
    #[test]
    fn exact_multi_stage_prefix_full_partial_and_unresolved_controls() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 2_000_000)
            .with(Dimension::RetainedBytes, 2_000_000)
            .with(Dimension::WorkUnits, 2_000_000)
            .with(Dimension::InputBytes, 2_000_000)
            .with(Dimension::OutputBytes, 2_000_000)
            .with(Dimension::NestingDepth, 8);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let store = [1; 16];
        let writer = [7; 16];
        let object = 2u128.to_be_bytes();
        let context = WalContext {
            store,
            writer,
            object: 1,
            preceding_sealed_digest: [0; 32],
            previous_commit: 0,
        };
        let desc = samueldb_storage_api::encode_d1c_descriptor(
            1,
            "items",
            D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 1,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let req = samueldb_storage_api::encode_d1c_create_request(
            store,
            store,
            0,
            object,
            desc.as_slice(),
            &mut g,
            &c,
        )
        .unwrap();
        let digest = samueldb_wal::request_digest(req.as_slice(), &mut g, &c).unwrap();
        let key = crate::ReplayKey {
            store,
            tenant: store,
            client: [3; 16],
            window: 1,
            kind: "d1c.create",
            key: b"create",
        };
        let create = crate::ReplayBinding {
            key,
            tx: [4; 16],
            object,
            digest,
        };
        let wkey = OperationKey {
            tenant: store,
            client: key.client,
            kind: key.kind,
            key: key.key,
        };
        let header = samueldb_storage_api::encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer,
                object: 1,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let reserve = samueldb_wal::encode_reservation(
            &Reservation {
                store,
                tx: create.tx,
                object,
                window: 1,
                key: wkey,
                digest,
            },
            0,
            &mut g,
            &c,
        )
        .unwrap();
        let begin = samueldb_wal::encode_begin(
            &Begin {
                tx: create.tx,
                snapshot: 0,
                catalog_epoch: 0,
                policy_epoch: 0,
                window: 1,
                digest,
                key: Some(wkey),
            },
            1,
            &mut g,
            &c,
        )
        .unwrap();
        let obj_key = samueldb_storage_api::encode_cv1_atom(7, &object, &mut g, &c).unwrap();
        let mutation = samueldb_wal::encode_mutation(
            &Mutation {
                tx: create.tx,
                object: 1u128.to_be_bytes(),
                kind: 1,
                key: obj_key.as_slice(),
                old_position: None,
                value_kind: 1,
                value: desc.as_slice(),
            },
            2,
            &mut g,
            &c,
        )
        .unwrap();
        let batch_digest = samueldb_wal::batch_digest(
            &header,
            &[begin.as_slice(), mutation.as_slice()],
            1,
            &mut g,
            &c,
        )
        .unwrap();
        let commit = samueldb_wal::encode_commit(
            &Commit {
                tx: create.tx,
                position: 1,
                first: 1,
                last: 2,
                count: 2,
                digest,
                batch_digest,
            },
            3,
            &mut g,
            &c,
        )
        .unwrap();
        let bytes = [
            header.as_slice(),
            reserve.as_slice(),
            begin.as_slice(),
            mutation.as_slice(),
            commit.as_slice(),
        ]
        .concat();
        let second_bytes = bytes.clone();
        let base = samueldb_wal::scan_segment(&bytes, context, &mut g, &c).unwrap();
        let second = samueldb_wal::scan_segment(&second_bytes, context, &mut g, &c).unwrap();
        let view =
            samueldb_storage_api::decode_d1c_descriptor(desc.as_slice(), &mut g, &c).unwrap();
        let bindings = [D1cObjectDescriptor {
            object_id: object,
            descriptor: &view,
        }];
        let k1 = samueldb_storage_api::encode_cv1_u64(1, &mut g, &c).unwrap();
        let k2 = samueldb_storage_api::encode_cv1_u64(2, &mut g, &c).unwrap();
        let value = samueldb_storage_api::encode_cv1_u64(11, &mut g, &c).unwrap();
        let r1 = samueldb_storage_api::encode_d1c_write_request(
            store,
            store,
            1,
            &[D1cRowMutation {
                object_id: object,
                key: k1.as_slice(),
                old_position: None,
                effect: D1cRowEffect::Put(value.as_slice()),
            }],
            &bindings,
            &mut g,
            &c,
        )
        .unwrap();
        let r2 = samueldb_storage_api::encode_d1c_write_request(
            store,
            store,
            1,
            &[D1cRowMutation {
                object_id: object,
                key: k2.as_slice(),
                old_position: None,
                effect: D1cRowEffect::Put(value.as_slice()),
            }],
            &bindings,
            &mut g,
            &c,
        )
        .unwrap();
        let row_key = |key| crate::ReplayKey {
            store,
            tenant: store,
            client: [3; 16],
            window: 1,
            kind: "d1c.write",
            key,
        };
        let b1 = crate::RowReplayBinding {
            key: row_key(b"first"),
            tx: [5; 16],
            digest: samueldb_wal::request_digest(r1.as_slice(), &mut g, &c).unwrap(),
        };
        let b2 = crate::RowReplayBinding {
            key: row_key(b"second"),
            tx: [6; 16],
            digest: samueldb_wal::request_digest(r2.as_slice(), &mut g, &c).unwrap(),
        };
        let plan = PreparedPrivateImportPlan::prepare(
            &base,
            &second,
            context,
            base.observed_digest(),
            &[create],
            &[
                PrivateImportStage {
                    binding: b1,
                    request: r1.as_slice(),
                },
                PrivateImportStage {
                    binding: b2,
                    request: r2.as_slice(),
                },
            ],
            &mut g,
            &c,
        )
        .unwrap();
        let one = plan.materialize_operations(1, &base, &mut g, &c).unwrap();
        let all = plan.materialize_operations(2, &base, &mut g, &c).unwrap();
        let partial = samueldb_wal::scan_segment(one.bytes(), context, &mut g, &c).unwrap();
        let complete = samueldb_wal::scan_segment(all.bytes(), context, &mut g, &c).unwrap();
        let first_terminal = samueldb_core::PrivateDispatchCommitCoordinates {
            transaction: b1.tx,
            position: 2,
            wal_writer: writer,
            wal_object: 1,
            wal_ordinal: 6,
            effect_count: 1,
        };
        let last_terminal = samueldb_core::PrivateDispatchCommitCoordinates {
            transaction: b2.tx,
            position: 3,
            wal_writer: writer,
            wal_object: 1,
            wal_ordinal: 9,
            effect_count: 1,
        };
        assert_eq!(
            plan.verify_actual_roster_prefix(&partial, first_terminal, &mut g, &c)
                .unwrap(),
            1
        );
        assert_eq!(
            plan.verify_actual_roster_prefix(&complete, last_terminal, &mut g, &c)
                .unwrap(),
            2
        );
        assert_eq!(plan.operations()[1].binding().tx, b2.tx);
        // Pure typed census test (not a physical assertion): the same strict
        // helper returns both exact outcome records to the selected postbarrier
        // owner rather than reducing them to a count. Altering only the
        // earlier operation must refuse even with unchanged final terminal.
        #[cfg(feature = "private-staging-next-dispatch-fixture")]
        let plan = {
            let mut plan = plan;
            let (count, replay) = plan
                .recover_actual_roster_prefix(&complete, last_terminal, &mut g, &c)
                .unwrap();
            assert_eq!(count, 2);
            assert_eq!(replay.coordinates(), (3, 1, 2));
            for (b, expected_pos, expected_ordinal) in [(b1, 2, 6), (b2, 3, 9)] {
                assert!(
                    matches!(replay.rows().inspect_candidate(b.key,Some(b.digest),&mut g).unwrap(),crate::ReplayLookup::KnownDecision(crate::TerminalCandidate::Committed{position,location}) if position==expected_pos&&location.ordinal==expected_ordinal)
                );
            }
            replay.release_checked().unwrap();
            let old = plan.operations.as_slice()[0].tx;
            plan.operations.as_mut_slice()[0].tx = [0x99; 16];
            assert!(plan
                .recover_actual_roster_prefix(&complete, last_terminal, &mut g, &c)
                .is_err());
            plan.operations.as_mut_slice()[0].tx = old;
            plan
        };
        // Pure hypothetical encoder regression: encode only the second
        // planned range onto the first image, preserving its exact prefix
        // and producing precisely the same independently checked complete
        // hypothetical bytes. This is not a native observation or permit.
        #[cfg(feature = "private-staging-next-owner-fixture")]
        {
            let following = plan
                .materialize_range(1, 2, &base, &partial, &mut g, &c)
                .unwrap();
            assert_eq!(following.coordinates(), (3, 1, 2));
            assert_eq!(following.bytes(), all.bytes());
            assert_eq!(following.digest(), all.digest());
            assert_eq!(&following.bytes()[..one.bytes().len()], one.bytes());
            following.release_checked().unwrap();
            assert!(plan
                .materialize_range(1, 2, &base, &complete, &mut g, &c)
                .is_err());
            assert!(plan
                .materialize_range(1, 1, &base, &partial, &mut g, &c)
                .is_err());
        }
        assert!(plan
            .verify_actual_roster_prefix(&complete, first_terminal, &mut g, &c)
            .is_err());
        assert!(plan
            .verify_actual_roster_prefix(&partial, last_terminal, &mut g, &c)
            .is_err());
        assert!(plan
            .verify_actual_roster_prefix(
                &partial,
                samueldb_core::PrivateDispatchCommitCoordinates {
                    transaction: b2.tx,
                    ..first_terminal
                },
                &mut g,
                &c
            )
            .is_err());
        assert!(plan
            .verify_actual_roster_prefix(
                &partial,
                samueldb_core::PrivateDispatchCommitCoordinates {
                    effect_count: 2,
                    ..first_terminal
                },
                &mut g,
                &c
            )
            .is_err());
        let torn =
            samueldb_wal::scan_segment(&all.bytes()[..all.bytes().len() - 1], context, &mut g, &c)
                .unwrap();
        assert!(plan
            .verify_actual_roster_prefix(&torn, last_terminal, &mut g, &c)
            .is_err());
        c.store(true, Ordering::Release);
        assert!(plan
            .verify_actual_roster_prefix(&complete, last_terminal, &mut g, &c)
            .is_err());
        c.store(false, Ordering::Release);
        torn.release_checked().unwrap();
        complete.release_checked().unwrap();
        partial.release_checked().unwrap();
        all.release_checked().unwrap();
        one.release_checked().unwrap();
        plan.release_checked().unwrap();
        second.release_checked().unwrap();
        base.release_checked().unwrap();
        r2.release_checked().unwrap();
        r1.release_checked().unwrap();
        value.release_checked().unwrap();
        k2.release_checked().unwrap();
        k1.release_checked().unwrap();
        commit.release_checked().unwrap();
        mutation.release_checked().unwrap();
        obj_key.release_checked().unwrap();
        begin.release_checked().unwrap();
        reserve.release_checked().unwrap();
        req.release_checked().unwrap();
        desc.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

/// The same complete retained original roster, retargeted only to the
/// genuinely fresh selected next private runtime owner and exact first
/// remaining operation. Prospective suffix is inert, never actual append,
/// terminal, normal writer capability, public Model state or receipt.
#[cfg(feature = "private-staging-next-owner-fixture")]
#[must_use]
pub struct RetargetedPrivateImportIntent<'h, 'a> {
    retained: Option<RetainedPrivateImportPlan<'h, 'a>>,
    image: Option<ProspectivePrivateImportImage<'a>>,
    record: Option<samueldb_resource::ChargedBuffer<'a, Vec<u8>>>,
    fresh: samueldb_core::database_id::InstanceIdentity<'h, 'a>,
    provider: [u8; 32],
    generation: u64,
    scope: samueldb_core::context::DurableScope,
    child: u64,
    prefix_len: usize,
    index: usize,
    unresolved: bool,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
trait NextRuntimePermit<'a> {
    fn identity(&self) -> &samueldb_core::database_id::DurableIdentity<'_, 'a>;
    fn predecessor_identity(&self) -> &samueldb_core::database_id::DurableIdentity<'_, 'a>;
    fn original_identity(&self) -> &samueldb_core::database_id::DurableIdentity<'_, 'a>;
    fn original(&self) -> samueldb_core::context::OriginalOperation<'_>;
    fn previous(&self) -> samueldb_core::context::OriginalOperation<'_>;
    fn next(&self) -> samueldb_core::context::OriginalOperation<'_>;
    fn terminal(&self) -> samueldb_core::PrivateDispatchCommitCoordinates;
    fn prior_terminal(&self) -> samueldb_core::PrivateStageCommitCoordinates;
    fn settlement_id(&self) -> [u8; 16];
    fn basis(&self) -> &[u8];
    fn record(&self) -> &[u8];
    fn next_record(&self) -> &[u8];
    fn committed_count(&self) -> u64;
    fn total_count(&self) -> u64;
    fn child_sequence(&self) -> u64;
    fn same_ledger(&self, g: &samueldb_resource::RequestGrant<'a>) -> bool;
    fn validate_current(&self) -> samueldb_error::Result<()>;
}
#[cfg(feature = "private-staging-next-owner-fixture")]
macro_rules! next_runtime_permit {
    ($permit:ident) => {
        impl<'p, 'a> NextRuntimePermit<'a> for samueldb_core::$permit<'p, 'a> {
            fn identity(&self) -> &samueldb_core::database_id::DurableIdentity<'_, 'a> {
                self.identity()
            }
            fn predecessor_identity(&self) -> &samueldb_core::database_id::DurableIdentity<'_, 'a> {
                self.predecessor_identity()
            }
            fn original_identity(&self) -> &samueldb_core::database_id::DurableIdentity<'_, 'a> {
                self.original_identity()
            }
            fn original(&self) -> samueldb_core::context::OriginalOperation<'_> {
                self.original()
            }
            fn previous(&self) -> samueldb_core::context::OriginalOperation<'_> {
                self.previous()
            }
            fn next(&self) -> samueldb_core::context::OriginalOperation<'_> {
                self.next()
            }
            fn terminal(&self) -> samueldb_core::PrivateDispatchCommitCoordinates {
                self.terminal()
            }
            fn prior_terminal(&self) -> samueldb_core::PrivateStageCommitCoordinates {
                self.prior_terminal()
            }
            fn settlement_id(&self) -> [u8; 16] {
                self.settlement_id()
            }
            fn basis(&self) -> &[u8] {
                self.basis()
            }
            fn record(&self) -> &[u8] {
                self.record()
            }
            fn next_record(&self) -> &[u8] {
                self.next_record()
            }
            fn committed_count(&self) -> u64 {
                self.committed_count()
            }
            fn total_count(&self) -> u64 {
                self.total_count()
            }
            fn child_sequence(&self) -> u64 {
                self.child_sequence()
            }
            fn same_ledger(&self, g: &samueldb_resource::RequestGrant<'a>) -> bool {
                self.same_ledger(g)
            }
            fn validate_current(&self) -> samueldb_error::Result<()> {
                self.validate_current()
            }
        }
    };
}
#[cfg(feature = "private-staging-next-owner-fixture")]
next_runtime_permit!(PrivateNextOwnerPermit);
#[cfg(feature = "private-staging-next-dispatch-fixture")]
next_runtime_permit!(PrivateNextDispatchPermit);

#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'h, 'a> RetainedPrivateImportPlan<'h, 'a> {
    /// Independently derive the exact first remaining planned operation
    /// from the original retained immutable roster under a genuine fresh
    /// selected next-owner permit, not from caller-supplied replacement.
    fn validate_next_owner(
        &self,
        p: &impl NextRuntimePermit<'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<usize> {
        p.validate_current()?;
        import_cancel(c)?;
        let i = self.intent.as_ref().ok_or_else(crate::replay_denied)?;
        let actual = self.actual.as_ref().ok_or_else(crate::replay_denied)?;
        let fresh = p.identity();
        let previous = p.predecessor_identity();
        let old = p.original_identity();
        let prev = p.previous();
        let b = i.operation().binding();
        let original = p.original();
        let create = i
            .plan
            .creates
            .replay()
            .entries()
            .last()
            .ok_or_else(crate::replay_corrupt)?
            .binding();
        if self.unresolved
            || !p.same_ledger(g)
            || !actual.same_ledger(g)
            || !i.basis.same_ledger(g)
            || !i.record.same_ledger(g)
            || !i.successor.same_instance(previous.instance())
            || !i.original.same_instance(old.instance())
            || fresh.instance().same_instance(previous.instance())
            || fresh.instance().same_instance(old.instance())
            || fresh.generation() <= previous.generation()
            || fresh.store_id() != i.store
            || previous.store_id() != i.store
            || old.store_id() != i.store
            || previous.provider() != i.successor_provider
            || previous.generation() != i.successor_generation
            || old.provider() != i.original_provider
            || old.generation() != i.original_generation
            || p.child_sequence() != 1
            || p.settlement_id() != i.settlement
            || p.prior_terminal() != i.terminal
            || p.terminal() != self.terminal
            || original.scope() != i.original_scope
            || original.store_id().bytes() != create.key.store
            || original.scope().tenant() != create.key.tenant
            || original.scope().client() != create.key.client
            || original.window() != create.key.window
            || original.kind() != create.key.kind
            || original.digest() != create.digest
            || !import_bytes_equal(original.key(), create.key.key, g, c)?
            || prev.scope() != i.next_scope
            || prev.store_id().bytes() != b.key.store
            || prev.scope().tenant() != b.key.tenant
            || prev.scope().client() != b.key.client
            || prev.window() != b.key.window
            || prev.kind() != b.key.kind
            || prev.digest() != b.digest
            || !import_bytes_equal(prev.key(), b.key.key, g, c)?
            || !import_bytes_equal(i.basis.as_slice(), p.basis(), g, c)?
            || !import_bytes_equal(i.record.as_slice(), p.record(), g, c)?
            || core::ptr::eq(current.bytes(), actual.as_slice())
            || current.observed_digest() != self.observed_digest
            || !import_bytes_equal(current.bytes(), actual.as_slice(), g, c)?
            || p.next_record().is_empty()
        {
            return Err(crate::replay_denied());
        }
        // Compare complete original owner basis including the never-submitted
        // suffix, not simply the selected next request digest.
        let basis = i.basis.as_slice();
        let n = u64::from_le_bytes(
            basis
                .get(..8)
                .ok_or_else(crate::replay_denied)?
                .try_into()
                .map_err(|_| crate::replay_denied())?,
        );
        let end = usize::try_from(n)
            .map_err(|_| crate::replay_exhausted())?
            .checked_add(8)
            .ok_or_else(crate::replay_exhausted)?;
        if end >= basis.len() {
            return Err(crate::replay_denied());
        }
        i.plan
            .match_settlement_basis(basis.get(8..end).ok_or_else(crate::replay_denied)?, g, c)?;
        let committed = i
            .plan
            .verify_actual_roster_prefix(current, self.terminal, g, c)?;
        if committed != 1
            || u64::try_from(committed).map_err(|_| crate::replay_exhausted())?
                != p.committed_count()
            || u64::try_from(i.plan.operations().len()).map_err(|_| crate::replay_exhausted())?
                != p.total_count()
            || p.total_count() <= p.committed_count()
        {
            return Err(crate::replay_denied());
        }
        let op = i
            .plan
            .operations()
            .get(committed)
            .ok_or_else(crate::replay_denied)?;
        let b2 = op.binding();
        let next = p.next();
        if !op.key.same_ledger(g)
            || !op.request.same_ledger(g)
            || next.store_id().bytes() != b2.key.store
            || next.scope().tenant() != b2.key.tenant
            || next.scope().client() != b2.key.client
            || next.window() != b2.key.window
            || next.kind() != b2.key.kind
            || next.digest() != b2.digest
            || !import_bytes_equal(next.key(), b2.key.key, g, c)?
            || b2.tx == b.tx
            || b2.tx == create.tx
            || self.terminal.position.checked_add(1) != Some(op.position)
            || self.terminal.wal_ordinal.checked_add(1) != Some(op.first)
            || op.first >= op.terminal
        {
            return Err(crate::replay_denied());
        }
        // The Core owner owns canonical next_record serialization and compares
        // its exact bytes with the retained Registry Remaining record before
        // minting this permit. This lane compares the actual typed operation
        // above and retains the complete owner record, without recoding it.
        p.validate_current()?;
        import_cancel(c)?;
        Ok(committed)
    }
    /// Prepare next-only inert canonical bytes from independently observed
    /// actual prior postimage. All preflight and prospective checks precede
    /// consumption of the exact retained plan slot.
    pub fn prepare_next_owner(
        slot: &mut Option<Self>,
        p: &samueldb_core::PrivateNextOwnerPermit<'_, 'a>,
        host: &samueldb_core::database_id::HostRootIdentity<'h, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<RetargetedPrivateImportIntent<'h, 'a>> {
        let retained = slot.as_ref().ok_or_else(crate::replay_denied)?;
        let index = retained.validate_next_owner(p, current, g, c)?;
        let i = retained.intent.as_ref().ok_or_else(crate::replay_denied)?;
        let fresh = p.identity().instance().project_to_host(host)?;
        if !i
            .original
            .same_instance(&p.original_identity().instance().project_to_host(host)?)
            || !i
                .successor
                .same_instance(&p.predecessor_identity().instance().project_to_host(host)?)
        {
            return Err(crate::replay_denied());
        }
        let selected = index.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        let create = samueldb_wal::scan_segment(i.plan.prefix.as_slice(), i.plan.context, g, c)?;
        let prepared = i
            .plan
            .materialize_range(index, selected, &create, current, g, c);
        if let Err(e) = create.release_checked() {
            if let Ok(image) = prepared {
                image.release_checked()?
            }
            return Err(e);
        }
        let image = prepared?;
        let record = match copy_import_bytes(p.next_record(), g, c) {
            Ok(v) => v,
            Err(e) => {
                image.release_checked()?;
                return Err(e);
            }
        };
        let validated = (|| {
            let op = i
                .plan
                .operations()
                .get(index)
                .ok_or_else(crate::replay_denied)?;
            if image.coordinates() != (op.position, i.base_coordinates().1, i.base_coordinates().2)
                || image.bytes().len() <= current.bytes().len()
                || !import_bytes_equal(
                    image
                        .bytes()
                        .get(..current.bytes().len())
                        .ok_or_else(crate::replay_corrupt)?,
                    current.bytes(),
                    g,
                    c,
                )?
            {
                return Err(crate::replay_corrupt());
            }
            if retained.validate_next_owner(p, current, g, c)? != index {
                return Err(crate::replay_denied());
            }
            import_cancel(c)
        })();
        if let Err(e) = validated {
            image.release_checked().and(record.release_checked())?;
            return Err(e);
        }
        Ok(RetargetedPrivateImportIntent {
            retained: slot.take(),
            image: Some(image),
            record: Some(record),
            fresh,
            provider: p.identity().provider(),
            generation: p.identity().generation(),
            scope: p.next().scope(),
            child: p.child_sequence(),
            prefix_len: current.bytes().len(),
            index,
            unresolved: false,
        })
    }
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'a> RetargetedPrivateImportIntent<'_, 'a> {
    pub fn operation(&self) -> Option<&PlannedPrivateImportOperation<'a>> {
        self.retained
            .as_ref()?
            .intent
            .as_ref()?
            .plan
            .operations()
            .get(self.index)
    }
    pub fn operations(&self) -> Option<&[PlannedPrivateImportOperation<'a>]> {
        Some(self.retained.as_ref()?.intent.as_ref()?.plan.operations())
    }
    pub fn prefix(&self) -> Option<&[u8]> {
        self.image.as_ref()?.bytes().get(..self.prefix_len)
    }
    pub fn suffix(&self) -> Option<&[u8]> {
        self.image.as_ref()?.bytes().get(self.prefix_len..)
    }
    pub fn bytes(&self) -> Option<&[u8]> {
        Some(self.image.as_ref()?.bytes())
    }
    pub fn expected_digest(&self) -> Option<[u8; 32]> {
        Some(self.image.as_ref()?.digest())
    }
    pub fn coordinates(&self) -> Option<(u64, u64, u128)> {
        Some(self.image.as_ref()?.coordinates())
    }
    pub fn next_record(&self) -> Option<&[u8]> {
        Some(self.record.as_ref()?.as_slice())
    }
    pub fn recheck(
        &self,
        p: &samueldb_core::PrivateNextOwnerPermit<'_, 'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        self.recheck_runtime(p, current, g, c)
    }
    fn recheck_runtime(
        &self,
        p: &impl NextRuntimePermit<'a>,
        current: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        p.validate_current()?;
        import_cancel(c)?;
        let retained = self.retained.as_ref().ok_or_else(crate::replay_denied)?;
        let image = self.image.as_ref().ok_or_else(crate::replay_denied)?;
        let record = self.record.as_ref().ok_or_else(crate::replay_denied)?;
        if self.unresolved
            || !self.fresh.same_instance(p.identity().instance())
            || self.provider != p.identity().provider()
            || self.generation != p.identity().generation()
            || self.scope != p.next().scope()
            || self.child != p.child_sequence()
            || !record.same_ledger(g)
            || !image.bytes.same_ledger(g)
            || !import_bytes_equal(record.as_slice(), p.next_record(), g, c)?
            || retained.validate_next_owner(p, current, g, c)? != self.index
            || self.prefix_len != current.bytes().len()
            || self.suffix().ok_or_else(crate::replay_denied)?.is_empty()
            || !import_bytes_equal(
                self.prefix().ok_or_else(crate::replay_denied)?,
                current.bytes(),
                g,
                c,
            )?
        {
            return Err(crate::replay_denied());
        }
        p.validate_current()?;
        import_cancel(c)
    }
    pub fn retain_unresolved(&mut self) {
        self.unresolved = true;
        if let Some(v) = self.retained.as_mut() {
            v.retain_unresolved()
        }
        if let Some(v) = self.image.as_mut() {
            v.bytes.retain_unresolved()
        }
        if let Some(v) = self.record.as_mut() {
            v.retain_unresolved()
        }
    }
    pub fn release_checked(mut self) -> samueldb_error::Result<()> {
        if self.unresolved {
            return Err(crate::replay_denied());
        }
        let retained = self.retained.take().ok_or_else(crate::replay_denied)?;
        let image = self.image.take().ok_or_else(crate::replay_denied)?;
        let record = self.record.take().ok_or_else(crate::replay_denied)?;
        retained
            .release_checked()
            .and(image.release_checked())
            .and(record.release_checked())
    }
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl Drop for RetargetedPrivateImportIntent<'_, '_> {
    fn drop(&mut self) {
        if self.retained.is_some() || self.image.is_some() || self.record.is_some() {
            self.retain_unresolved()
        }
    }
}

/// Exact borrowed previously qualified second prospective extent under the
/// current separate dispatch Prepared permit. No physical append token,
/// barrier, terminal result or Model installation.
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub struct PrivateFollowingDispatchExtent<'v, 'a> {
    prefix: &'v [u8],
    suffix: &'v [u8],
    bytes: &'v [u8],
    digest: [u8; 32],
    coordinates: (u64, u64, u128),
    operation: &'v PlannedPrivateImportOperation<'a>,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'v, 'a> PrivateFollowingDispatchExtent<'v, 'a> {
    pub fn prefix(&self) -> &'v [u8] {
        self.prefix
    }
    pub fn suffix(&self) -> &'v [u8] {
        self.suffix
    }
    pub fn bytes(&self) -> &'v [u8] {
        self.bytes
    }
    pub fn expected_digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.coordinates
    }
    pub fn operation(&self) -> &'v PlannedPrivateImportOperation<'a> {
        self.operation
    }
}

/// Strict actual independently read complete two-row selected replay owner
/// evidence. Native separately proves real append and barrier; static owner
/// separately rechecks current Security and Core exact Pending operation.
/// No recovered serving Catalog/Model root, public receipt, third dispatch
/// or retirement capability is carried by this value.
#[cfg(feature = "private-staging-next-dispatch-fixture")]
#[must_use]
pub struct PrivateFollowingStageReplayCandidate<'a> {
    replay: RecoveredImportStageCandidate<'a>,
    actual: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    key: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    store: [u8; 16],
    client: [u8; 16],
    terminal: samueldb_core::PrivateDispatchCommitCoordinates,
    digest: [u8; 32],
    unresolved: bool,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'a> PrivateFollowingStageReplayCandidate<'a> {
    pub fn binding(&self) -> crate::RowReplayBinding<'_> {
        crate::RowReplayBinding {
            key: crate::ReplayKey {
                store: self.store,
                tenant: self.store,
                client: self.client,
                window: 1,
                kind: "d1c.write",
                key: self.key.as_slice(),
            },
            tx: self.terminal.transaction,
            digest: self.digest,
        }
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.replay.coordinates()
    }
    pub fn committed_count(&self) -> usize {
        self.replay.rows().len()
    }
    pub fn private_commit_coordinates(&self) -> samueldb_core::PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub fn actual_bytes(&self) -> &[u8] {
        self.actual.as_slice()
    }
    pub fn location(&self) -> crate::ReservationLocation {
        crate::ReservationLocation {
            writer: self.terminal.wal_writer,
            object: self.terminal.wal_object,
            ordinal: self.terminal.wal_ordinal,
        }
    }
    pub fn retain_unresolved(&mut self) {
        self.unresolved = true;
        self.replay.creates.0.retain_unresolved();
        self.replay.rows.retain_unresolved();
        self.actual.retain_unresolved();
        self.key.retain_unresolved();
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        if self.unresolved {
            return Err(crate::replay_denied());
        }
        self.replay
            .release_checked()
            .and(self.actual.release_checked())
            .and(self.key.release_checked())
    }
}

#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'a> RetargetedPrivateImportIntent<'_, 'a> {
    /// Genuine new selected Prepared attempt controls this exact second
    /// prospective extent. The previously independent actual prior image is
    /// rechecked strictly against the complete retained original roster and
    /// fresh runtime identity; do not accept prospective backing as prior.
    pub fn prepare_next_dispatch<'v>(
        &'v self,
        p: &'v samueldb_core::PrivateNextDispatchPermit<'_, 'a>,
        current: &'v samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<PrivateFollowingDispatchExtent<'v, 'a>> {
        if p.phase() != samueldb_core::PrivateNextDispatchPhase::Prepared {
            return Err(crate::replay_denied());
        }
        self.recheck_runtime(p, current, g, c)?;
        let prefix = self.prefix().ok_or_else(crate::replay_denied)?;
        if core::ptr::eq(current.bytes(), prefix) {
            return Err(crate::replay_denied());
        }
        let suffix = self.suffix().ok_or_else(crate::replay_denied)?;
        let bytes = self.bytes().ok_or_else(crate::replay_denied)?;
        let digest = self.expected_digest().ok_or_else(crate::replay_denied)?;
        let coordinates = self.coordinates().ok_or_else(crate::replay_denied)?;
        let operation = self.operation().ok_or_else(crate::replay_denied)?;
        if suffix.is_empty()
            || coordinates.0 != operation.proposed_position()
            || p.terminal().position.checked_add(1) != Some(coordinates.0)
            || p.terminal().wal_ordinal.checked_add(1) != Some(operation.first)
            || p.committed_count() != 1
        {
            return Err(crate::replay_denied());
        }
        p.validate_current()?;
        import_cancel(c)?;
        Ok(PrivateFollowingDispatchExtent {
            prefix,
            suffix,
            bytes,
            digest,
            coordinates,
            operation,
        })
    }

    /// Verify the real independently observed post-write scan only under
    /// genuine Pending. Typed actual complete committed selected roster is
    /// retained, including exact prior create and both row operation outcomes.
    /// A projected expected extent alone cannot produce a positive result.
    pub fn verify_written_next_dispatch(
        &self,
        p: &samueldb_core::PrivateNextDispatchPermit<'_, 'a>,
        prior: &samueldb_wal::SegmentScan<'_, 'a>,
        observed: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<PrivateFollowingStageReplayCandidate<'a>> {
        if p.phase() != samueldb_core::PrivateNextDispatchPhase::DispatchPending {
            return Err(crate::replay_denied());
        }
        self.recheck_runtime(p, prior, g, c)?;
        let prospective = self.bytes().ok_or_else(crate::replay_denied)?;
        let prefix = self.prefix().ok_or_else(crate::replay_denied)?;
        let expected = self.expected_digest().ok_or_else(crate::replay_denied)?;
        let coordinates = self.coordinates().ok_or_else(crate::replay_denied)?;
        let op = self.operation().ok_or_else(crate::replay_denied)?;
        let b = op.binding();
        let previous = p.terminal();
        if core::ptr::eq(prior.bytes(), prefix)
            || core::ptr::eq(observed.bytes(), prospective)
            || core::ptr::eq(observed.bytes(), prior.bytes())
            || !observed.same_ledger(g)
            || prior.context() != observed.context()
            || !observed.complete()
            || observed.sealed()
            || observed.has_open_batch()
            || observed.last_commit() != coordinates.0
            || observed.observed_digest() != expected
            || !import_bytes_equal(observed.bytes(), prospective, g, c)?
            || p.committed_count() != 1
            || previous.position.checked_add(1) != Some(op.position)
            || previous.wal_ordinal.checked_add(1) != Some(op.first)
        {
            return Err(crate::replay_denied());
        }
        let last = observed
            .records()
            .last()
            .ok_or_else(crate::replay_corrupt)?;
        let samueldb_wal::Record::Commit(commit) = last.record() else {
            return Err(crate::replay_corrupt());
        };
        let effect_count = u64::from(commit.count)
            .checked_sub(1)
            .ok_or_else(crate::replay_corrupt)?;
        if commit.tx != b.tx
            || commit.digest != b.digest
            || commit.position != op.position
            || commit.first != op.first
            || commit.last.checked_add(1) != Some(last.ordinal())
            || last.ordinal() != op.terminal
            || effect_count == 0
            || previous
                .wal_ordinal
                .checked_add(effect_count)
                .and_then(|n| n.checked_add(2))
                != Some(last.ordinal())
            || previous.wal_writer != observed.context().writer
            || previous.wal_object != observed.context().object
            || previous.transaction == b.tx
        {
            return Err(crate::replay_denied());
        }
        let terminal = samueldb_core::PrivateDispatchCommitCoordinates {
            transaction: commit.tx,
            position: commit.position,
            wal_writer: observed.context().writer,
            wal_object: observed.context().object,
            wal_ordinal: last.ordinal(),
            effect_count,
        };
        let retained = self.retained.as_ref().ok_or_else(crate::replay_denied)?;
        let plan = &retained
            .intent
            .as_ref()
            .ok_or_else(crate::replay_denied)?
            .plan;
        // Independently digest/replay the entire original create and both
        // exact committed row requests, not this last commit in isolation.
        let (n, replay) = plan.recover_actual_roster_prefix(observed, terminal, g, c)?;
        let typed = (|| {
            if n != 2
                || replay.coordinates() != coordinates
                || !matches!(replay.rows().inspect_candidate(b.key,Some(b.digest),g)?,crate::ReplayLookup::KnownDecision(crate::TerminalCandidate::Committed{position,location})if position==terminal.position&&location.writer==terminal.wal_writer&&location.object==terminal.wal_object&&location.ordinal==terminal.wal_ordinal)
            {
                return Err(crate::replay_denied());
            }
            p.validate_current()?;
            import_cancel(c)
        })();
        if let Err(e) = typed {
            replay.release_checked()?;
            return Err(e);
        }
        let actual = match copy_import_bytes(observed.bytes(), g, c) {
            Ok(v) => v,
            Err(e) => {
                replay.release_checked()?;
                return Err(e);
            }
        };
        let key = match copy_import_bytes(b.key.key, g, c) {
            Ok(v) => v,
            Err(e) => {
                actual.release_checked().and(replay.release_checked())?;
                return Err(e);
            }
        };
        if let Err(e) = p.validate_current().and(import_cancel(c)) {
            actual
                .release_checked()
                .and(key.release_checked())
                .and(replay.release_checked())?;
            return Err(e);
        }
        Ok(PrivateFollowingStageReplayCandidate {
            replay,
            actual,
            key,
            store: b.key.store,
            client: b.key.client,
            terminal,
            digest: b.digest,
            unresolved: false,
        })
    }
}
