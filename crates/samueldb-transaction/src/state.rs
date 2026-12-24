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
