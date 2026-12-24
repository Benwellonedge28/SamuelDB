//! Actual selected synthetic-clock control and explicit unavailable hook cells.
//! A requested schedule is not a witness that its private publication hook ran.
//! This profile provides no persistent response resolver or durable proof.
use samueldb_core::{DatabaseHandle, EnginePort, ReadMode};
use samueldb_error::{ErrorCode, ErrorReason, G1vError};
use samueldb_resource::RequestGrant;
use samueldb_storage_memory::SyntheticClock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicFaultPoint {
    BeforePhysicalSwap,
    AfterPhysicalSwapBeforeResponse,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookStatus {
    NotRunNoOwnerHook,
}
/// Current selected public graph has no actual operation-bound pre/post-swap
/// pausing control. Return NotRun rather than synthesize a reached event,
/// mutate a test-owned root, replay a commit, or report a lost result as Pass.
pub const fn atomic_fault_support(_point: AtomicFaultPoint) -> HookStatus {
    HookStatus::NotRunNoOwnerHook
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockFault {
    Unavailable,
    /// Caller supplies the last actually observed tick and lower injected
    /// sample. The test runner does not have access to private provider tick.
    Regress {
        previously_observed: u64,
        injected: u64,
    },
}
#[derive(Debug)]
pub enum ClockFaultFailure {
    InvalidSchedule,
    Control(G1vError),
    UnexpectedAdmission,
    UnexpectedError(G1vError),
    Cleanup(G1vError),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockRefusalEvidence {
    pub requested: ClockFault,
    pub observed_code: ErrorCode,
    pub observed_reason: ErrorReason,
}
/// Route a concrete sample into the provider's actual SyntheticClock and invoke
/// the official Core begin_read path. Caller must supply the exact original
/// clock borrowed by the real MemoryStore behind db, on an otherwise live,
/// authorized, adequately budgeted instance. Require exact native clock error reason; a same-code failure alone cannot
/// establish which private provider hook ran; this is a boundary refusal
/// observation, not a verified atomic pre/post-swap schedule.
/// No clock restoration or retry is attempted after a fenced/refused operation.
pub fn clock_refusal_on_begin<'h, 'a, 'c, P: EnginePort<'a>>(
    db: &DatabaseHandle<'h, 'a, 'c, P>,
    clock: &SyntheticClock,
    fault: ClockFault,
    healthy_control: RequestGrant<'a>,
    grant: RequestGrant<'a>,
) -> core::result::Result<ClockRefusalEvidence, ClockFaultFailure> {
    // A real successful control admission and exact drain must precede
    // the injected sample. This excludes a pre-existing fenced instance
    // from masquerading as a successful fault case.
    db.begin_read(ReadMode::Snapshot, healthy_control)
        .map_err(ClockFaultFailure::Control)?
        .end()
        .map_err(ClockFaultFailure::Control)?;
    let expected = match fault {
        ClockFault::Unavailable => {
            clock.observe(None);
            ErrorReason::ClockUnavailable
        }
        ClockFault::Regress {
            previously_observed,
            injected,
        } => {
            if injected >= previously_observed || previously_observed == u64::MAX {
                return Err(ClockFaultFailure::InvalidSchedule);
            }
            clock.observe(Some(injected));
            ErrorReason::ClockRegressed
        }
    };
    match db.begin_read(ReadMode::Snapshot, grant) {
        Ok(reader) => {
            reader.end().map_err(ClockFaultFailure::Cleanup)?;
            Err(ClockFaultFailure::UnexpectedAdmission)
        }
        Err(error)
            if error.code() == ErrorCode::Unavailable && error.reason() == Some(expected) =>
        {
            Ok(ClockRefusalEvidence {
                requested: fault,
                observed_code: error.code(),
                observed_reason: expected,
            })
        }
        Err(error) => Err(ClockFaultFailure::UnexpectedError(error)),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atomic_fault_roles_remain_notrun_without_actual_hooks() {
        for point in [
            AtomicFaultPoint::BeforePhysicalSwap,
            AtomicFaultPoint::AfterPhysicalSwapBeforeResponse,
        ] {
            assert_eq!(atomic_fault_support(point), HookStatus::NotRunNoOwnerHook);
        }
    }
}
