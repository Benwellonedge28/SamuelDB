//! Pure admitted synthetic cut plans only; no actual backup, protected provider or restore.
#![forbid(unsafe_code)]
#[cfg(feature = "bkp-cut-v1")]
mod distributed_cut;
#[cfg(feature = "bkp-cut-v1")]
mod incremental;
#[cfg(feature = "bkp-cut-v1")]
mod protected_cut;
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "bkp-cut-v1")]
pub use distributed_cut::{
    plan_distributed, DistributedPlan, GlobalCut, Participant, ParticipantObservation,
};
#[cfg(feature = "bkp-cut-v1")]
pub use incremental::{plan_incremental, IncrementalContext, IncrementalPlan, RangeObservation};
#[cfg(feature = "bkp-cut-v1")]
pub use protected_cut::{
    compare_protected, ColdEvidence, MemberProof, ProtectedContext, ProtectedReport,
};
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
fn error(code: ErrorCode) -> G1vError {
    G1vError::refusal(
        code,
        match code {
            ErrorCode::ResourceExhausted | ErrorCode::Cancelled => OperationPhase::Admission,
            ErrorCode::Denied => OperationPhase::Scope,
            _ => OperationPhase::Validation,
        },
    )
}
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
fn unavailable() -> G1vError {
    error(ErrorCode::Unavailable)
}
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
fn invalid() -> G1vError {
    error(ErrorCode::InvalidValue)
}
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
fn shortage() -> G1vError {
    error(ErrorCode::ResourceExhausted)
}
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
fn n(v: usize) -> Result<u64> {
    u64::try_from(v).map_err(|_| shortage())
}
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
fn step(g: &mut RequestGrant<'_>, c: &AtomicBool, n: u64) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(error(ErrorCode::Cancelled));
    }
    g.consume_work(n)
}
#[cfg(any(feature = "bkp-cut-v1", feature = "archive-id1"))]
fn push<T>(b: &mut ChargedBuffer<'_, Vec<T>>, v: T) -> Result<()> {
    b.try_push_owned(v).map_err(|_| shortage())
}
#[cfg(all(test, feature = "bkp-cut-v1"))]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::WorkUnits, 1000)
    }
    #[test]
    fn exact_partition_local_coordinates_and_missing() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let cut = GlobalCut {
            id: [1; 16],
            topology: 4,
            admitted: true,
        };
        let p = [
            Participant {
                id: [1; 16],
                lo: 4,
                hi: 9,
                root: [7; 32],
                retention: [8; 16],
            },
            Participant {
                id: [2; 16],
                lo: 100,
                hi: 105,
                root: [9; 32],
                retention: [10; 16],
            },
        ];
        let o = [
            ParticipantObservation {
                global: cut,
                participant: p[0],
                retained_lo: 4,
                retained_hi: 9,
                retained: true,
            },
            ParticipantObservation {
                global: cut,
                participant: p[1],
                retained_lo: 100,
                retained_hi: 105,
                retained: true,
            },
        ];
        let plan = plan_distributed(cut, &p, &o, &mut g, &c).unwrap();
        assert_eq!(plan.participants(), p);
        plan.release_checked().unwrap();
        assert!(plan_distributed(cut, &p, &o[..1], &mut g, &c).is_err());
        let bad = [
            o[0],
            ParticipantObservation {
                retained_lo: 101,
                ..o[1]
            },
        ];
        assert!(plan_distributed(cut, &p, &bad, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_contiguous_increment_and_max_no_work() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let ctx = IncrementalContext {
            predecessor: [1; 16],
            scope: [2; 16],
            terminal: 7,
            final_position: 10,
            admitted: true,
        };
        let a = RangeObservation {
            predecessor: ctx.predecessor,
            scope: ctx.scope,
            lo: 8,
            hi: 9,
            evidence: [3; 16],
            retained: true,
        };
        let b = RangeObservation {
            lo: 10,
            hi: 10,
            ..a
        };
        let plan = plan_incremental(ctx, ctx, &[a, b], &mut g, &c).unwrap();
        assert_eq!(plan.ranges(), [a, b]);
        plan.release_checked().unwrap();
        assert!(
            plan_incremental(ctx, ctx, &[RangeObservation { lo: 9, ..a }, b], &mut g, &c).is_err()
        );
        assert!(plan_incremental(ctx, ctx, &[a, b, b], &mut g, &c).is_err());
        let max = IncrementalContext {
            terminal: u64::MAX,
            final_position: u64::MAX,
            ..ctx
        };
        plan_incremental(max, max, &[], &mut g, &c)
            .unwrap()
            .release_checked()
            .unwrap();
        assert!(plan_incremental(max, max, &[a], &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(all(feature = "bkp-cut-v1", feature = "d1c-id1"))]
compile_error!("select exact Backup profile");
#[cfg(feature = "archive-id1")]
mod archive;
#[cfg(feature = "archive-id1")]
pub use archive::*;
#[cfg(feature = "archive-id1")]
mod backup;
#[cfg(feature = "archive-id1")]
pub use backup::*;
#[cfg(feature = "archive-id1")]
mod point_in_time;
#[cfg(feature = "archive-id1")]
pub use point_in_time::*;
#[cfg(feature = "archive-id1")]
mod restore;
#[cfg(feature = "archive-id1")]
pub use restore::*;
#[cfg(feature = "archive-id1")]
mod snapshot;
#[cfg(feature = "archive-id1")]
pub use snapshot::*;
#[cfg(feature = "archive-id1")]
mod verification;
#[cfg(feature = "archive-id1")]
pub use verification::TypedB1Facts;
