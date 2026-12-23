//! G1-V admission preserves the actual Core negotiation: never downgrade
//! required durable support to volatile, infer stable media, or issue a receipt.
#[cfg(feature = "g1-v")]
use samueldb_core::{
    capability::{Capability, EffectiveCapabilities},
    ReadMode,
};
#[cfg(feature = "g1-v")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

#[cfg(feature = "g1-v")]
fn unsupported() -> G1vError {
    G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Admission)
}
#[cfg(feature = "g1-v")]
pub(crate) fn require_volatile(effective: EffectiveCapabilities) -> Result<()> {
    if effective.supports(Capability::Volatile)
        && effective.supports(Capability::TypedRead)
        && effective.supports(Capability::TypedWrite)
        && effective.supports(Capability::ExactKeys)
        && !effective.supports(Capability::Durability)
        && !effective.supports(Capability::ExportedRetryIdentity)
    {
        Ok(())
    } else {
        Err(unsupported())
    }
}
#[cfg(feature = "g1-v")]
pub(crate) fn require_snapshot(mode: ReadMode) -> Result<()> {
    match mode {
        ReadMode::Snapshot => Ok(()),
        ReadMode::Serializable => Err(unsupported()),
    }
}
#[cfg(test)]
#[cfg(feature = "g1-v")]
mod tests {
    use super::*;
    #[test]
    fn local_snapshot_does_not_silently_admit_serializable() {
        assert!(require_snapshot(ReadMode::Snapshot).is_ok());
        assert_eq!(
            require_snapshot(ReadMode::Serializable).unwrap_err().code(),
            ErrorCode::Unsupported
        );
    }
}

#[cfg(feature = "d1c-id1")]
pub(crate) fn follow_ordinal(
    last: crate::retry::ReservationLocation,
    next: crate::retry::ReservationLocation,
) -> samueldb_error::Result<()> {
    if last.writer != next.writer
        || last.object != next.object
        || last.ordinal.checked_add(1) != Some(next.ordinal)
    {
        return Err(crate::replay_corrupt());
    }
    Ok(())
}

/// Exact checked owner stage assessment only; physical file barrier alone
/// is insufficient for independent provider reachability or stable identity.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DurableStageAssessment {
    NoSubmission,
    Uncertain,
    ExactFileBarrierAwaitingReachability,
}
#[cfg(feature = "d1c-id1")]
fn assessment(stage: &samueldb_wal::WalStage<'_, '_>) -> DurableStageAssessment {
    use samueldb_storage_api::PhysicalProgress;
    match stage.progress() {
        PhysicalProgress::NoSubmission => DurableStageAssessment::NoSubmission,
        PhysicalProgress::ExactFileBarrier { end } if end == stage.binding().extent().end() => {
            DurableStageAssessment::ExactFileBarrierAwaitingReachability
        }
        _ => DurableStageAssessment::Uncertain,
    }
}
#[cfg(feature = "d1c-id1")]
fn exact_original<'a>(
    binding: crate::retry::ReplayBinding<'_>,
    stage: &samueldb_wal::WalStage<'_, 'a>,
    g: &mut samueldb_resource::RequestGrant<'a>,
) -> samueldb_error::Result<()> {
    let attempt = stage.binding().attempt();
    stage.binding().validate_current(g)?;
    let original = attempt.original().ok_or_else(crate::replay_denied)?;
    let key = binding.key;
    let work = u64::try_from(key.key.len())
        .map_err(|_| crate::replay_exhausted())?
        .checked_add(u64::try_from(key.kind.len()).map_err(|_| crate::replay_exhausted())?)
        .ok_or_else(crate::replay_exhausted)?;
    g.consume_work(work.checked_add(1).ok_or_else(crate::replay_exhausted)?)?;
    if original.store_id().bytes() != key.store
        || attempt.identity().store_id().bytes() != key.store
        || original.scope().tenant() != key.tenant
        || original.scope().client() != key.client
        || original.window() != key.window
        || original.kind() != key.kind
        || original.key() != key.key
        || original.digest() != binding.digest
        || stage.binding().media().store != key.store
    {
        return Err(crate::replay_denied());
    }
    Ok(())
}
/// Verify the exact original reservation frame identity retained by WAL and
/// candidate H+1. No native owner object-label/reachability proof is present
/// in WalStage alone: no H advance, usable ObjectID or terminal receipt here.
#[cfg(feature = "d1c-id1")]
pub fn assess_reservation_stage<'a>(
    state: &crate::retry::ReplayState<'a>,
    binding: crate::retry::ReplayBinding<'_>,
    stage: &samueldb_wal::WalStage<'_, 'a>,
    g: &mut samueldb_resource::RequestGrant<'a>,
) -> samueldb_error::Result<DurableStageAssessment> {
    exact_original(binding, stage, g)?;
    crate::transaction::validate_selected_create(binding)?;
    if stage.binding().attempt().phase() != samueldb_core::context::DurablePhase::Reserve
        || state.plan_next(binding.key, g)?.bytes() != binding.object
    {
        return Err(crate::replay_denied());
    }
    let observed = stage
        .reservation_identity()
        .ok_or_else(crate::replay_corrupt)?;
    if observed.store != binding.key.store
        || observed.tx != binding.tx
        || observed.object != binding.object
        || observed.window != binding.key.window
        || observed.digest != binding.digest
    {
        return Err(crate::replay_denied());
    }
    state.check_position(crate::retry::ReservationLocation {
        writer: stage.writer(),
        object: stage.locator().object,
        ordinal: stage.locator().ordinal,
    })?;
    Ok(assessment(stage))
}
/// A terminal's exact original metadata is independent of the physical frame
/// barrier. No coherent apply proof is supplied by this phase assessment.
#[cfg(feature = "d1c-id1")]
pub fn assess_terminal_stage<'a>(
    state: &crate::retry::ReplayState<'a>,
    binding: crate::retry::ReplayBinding<'_>,
    stage: &samueldb_wal::WalStage<'_, 'a>,
    g: &mut samueldb_resource::RequestGrant<'a>,
) -> samueldb_error::Result<DurableStageAssessment> {
    exact_original(binding, stage, g)?;
    if !matches!(
        stage.binding().attempt().phase(),
        samueldb_core::context::DurablePhase::Commit | samueldb_core::context::DurablePhase::Write
    ) {
        return Err(crate::replay_denied());
    }
    state.check_position(crate::retry::ReservationLocation {
        writer: stage.writer(),
        object: stage.locator().object,
        ordinal: stage.first_ordinal(),
    })?;
    let retained = state
        .binding_for_key(binding.key, binding.digest, g)?
        .ok_or_else(crate::replay_denied)?;
    if retained.tx != binding.tx
        || retained.object != binding.object
        || !matches!(
            state.inspect_candidate(binding.key, Some(binding.digest), g)?,
            crate::retry::ReplayLookup::ReserveOnly
        )
    {
        return Err(crate::replay_denied());
    }
    let terminal = stage
        .terminal_identity()
        .ok_or_else(crate::replay_corrupt)?;
    match terminal {
        samueldb_wal::TerminalIdentity::Commit {
            tx,
            position,
            digest,
        } if tx == binding.tx && digest == binding.digest => {
            crate::commit::next_create_cut(state.frontier(), state.catalog_epoch(), position)?;
        }
        samueldb_wal::TerminalIdentity::Abort {
            tx,
            window,
            digest,
            reason,
        } if tx == binding.tx && window == binding.key.window && digest == binding.digest => {
            crate::rollback::validate_abort_reason(reason)?
        }
        _ => return Err(crate::replay_denied()),
    }
    Ok(assessment(stage))
}
