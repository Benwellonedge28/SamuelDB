//! # Ownership
//! Native G1-V exact logical snapshot, immutable member-version observation,
//! visibility, predecessor comparison and conservative retention classification.
//! # Does not own
//! Physical root slots, counted pin/borrow registry, publication, authorization,
//! allocation of IDs or commit coordinates, reclamation, or durable history.
//! # Invariants
//! Exact owner instance/cut; no latest fallback, no fabricated absence or
//! tombstone-as-Null, no counter wrap, no independent release or refund.
//! # Integration
//! Transaction-authorized provider observation → checked MVCC classification
//! → original owner; provider must validate live tokens at actual access/switch.
//! # Resource safety
//! Borrow original provider proof and values; no owning data copies, independent
//! resource lease, mutex, provider calls, or physical detachment in MVCC.
//! # Testing
//! Checked coordinate, retention and scoped absence/visibility fixtures.
//! # Serialization
//! Native local vocabulary only; no wire, physical format or restart identity.
#![forbid(unsafe_code)]

#[cfg(any(
    feature = "g1-v",
    feature = "d1c-id1",
    feature = "predicate-fence0-reference"
))]
mod conflict;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod retention;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod snapshot;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod version;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod visibility;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use conflict::{require_current_preimage, require_expected_member};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use retention::{
    classify_retention, matches_detached_root, DependencyCounts, RetentionDecision, RootStatus,
};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use snapshot::{RootCut, SnapshotView};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use version::{checked_successor, VersionPosition};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use visibility::{
    visible_candidate, writer_candidate, MembershipObservation, OverlayObservation,
    VisibilityCandidate,
};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn refusal(code: samueldb_error::ErrorCode) -> samueldb_error::G1vError {
    use samueldb_error::{ErrorCode, G1vError, OperationPhase};
    let phase = match code {
        ErrorCode::Denied => OperationPhase::Scope,
        _ => OperationPhase::Validation,
    };
    G1vError::refusal(code, phase)
}

// Isolated synthetic design-plan profile. No live MVCC authority.
#[cfg(feature = "mvcc-plan-v1")]
mod branch_base;
#[cfg(feature = "mvcc-plan-v1")]
mod vacuum;
#[cfg(feature = "mvcc-plan-v1")]
pub use branch_base::{
    admit_branch_base, BaseFixture, BaseMode, BaseObservation, BasePlan, BaseRequest, BaseRow,
    CopiedBase, ParentCut,
};
#[cfg(feature = "mvcc-plan-v1")]
pub use vacuum::{
    plan_vacuum, FixtureRecord, RecordEffect, RecordIdentity, RetentionObservation, VacuumPlan,
};

#[cfg(feature = "mvcc-plan-v1")]
fn plan_error(code: samueldb_error::ErrorCode) -> samueldb_error::G1vError {
    use samueldb_error::{ErrorCode, G1vError, OperationPhase};
    let phase = match code {
        ErrorCode::Denied => OperationPhase::Scope,
        ErrorCode::Cancelled | ErrorCode::ResourceExhausted => OperationPhase::Admission,
        _ => OperationPhase::Validation,
    };
    G1vError::refusal(code, phase)
}

#[cfg(feature = "mvcc-plan-v1")]
fn plan_step(
    grant: &mut samueldb_resource::RequestGrant<'_>,
    cancelled: &std::sync::atomic::AtomicBool,
) -> samueldb_error::Result<()> {
    check_plan_cancel(cancelled)?;
    grant.consume_work(1)
}

#[cfg(feature = "mvcc-plan-v1")]
fn check_plan_cancel(cancelled: &std::sync::atomic::AtomicBool) -> samueldb_error::Result<()> {
    if cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(plan_error(samueldb_error::ErrorCode::Cancelled));
    }
    Ok(())
}

#[cfg(feature = "d1c-id1")]
mod garbage_collection;
#[cfg(feature = "d1c-id1")]
pub use garbage_collection::{
    assess_detachment, Coverage, DetachmentProposal, Protection, ProtectionObservations,
};

#[cfg(feature = "d1c-id1")]
pub use version::{DurableCoordinates, DurableTransition};

#[cfg(feature = "predicate-fence0-reference")]
pub use conflict::{
    evaluate_predicate_fences, ChangedRow, JournalCommit, PredicateCandidate, PredicateScope,
    ReadFootprint, SealedFootprints,
};
#[cfg(all(
    feature = "predicate-fence0-reference",
    any(feature = "g1-v", feature = "d1c-id1", feature = "mvcc-plan-v1")
))]
compile_error!("Select predicate-fence0-reference independently");
