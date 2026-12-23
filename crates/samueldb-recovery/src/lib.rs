//! Pure synthetic recovery evidence reports. No provider, root or repair authority.
//! A report cannot be promoted to actual recovered or writable authority.
//! ```compile_fail
//! use samueldb_recovery::EvidenceReport;
//! fn promote(r: EvidenceReport) { r.restore_root(); }
//! ```
//! ```compile_fail
//! use samueldb_recovery::{EvidenceReport,Comparison};
//! let forged = EvidenceReport { dimensions:[Comparison::Match;11], bootstrap:Comparison::Match,
//!   frame_manifest:Comparison::Match, freshness:Comparison::Match, writer_lease:Comparison::Match,
//!   outcome:Comparison::Match };
//! ```
#![forbid(unsafe_code)]
#[cfg(any(feature = "rec-evidence-v1", feature = "rec-boot-struct1"))]
mod protected_authority;
#[cfg(feature = "rec-evidence-v1")]
mod scrub;
#[cfg(feature = "rec-evidence-v1")]
pub use protected_authority::{
    reconcile, reconcile_rewrap, AuthorityTuple, Comparison, Evidence, EvidenceReport, FixtureBank,
    Purpose, RewrapCursor, RewrapObservation, RewrapProposal,
};
#[cfg(feature = "rec-evidence-v1")]
pub use scrub::{compare_inventory, Coordinate, Finding, Member, ScrubReport, Slot, Work};

#[cfg(feature = "d1c-id1")]
mod analysis;
#[cfg(feature = "d1c-id1")]
mod recovery_state;
#[cfg(feature = "d1c-id1")]
mod redo;
#[cfg(feature = "d1c-id1")]
mod replay;
#[cfg(feature = "d1c-id1")]
mod undo;
#[cfg(feature = "d1c-id1")]
mod validation;

#[cfg(feature = "d1c-id1")]
pub use analysis::{
    classify_selected_authority, AuthorityDisposition, AuthorityObservation, RecoveryCut,
};
#[cfg(feature = "d1c-id1")]
pub use recovery_state::{RecoveryState, RecoveryStatus, TerminalInventory};
#[cfg(feature = "d1c-id1")]
pub use replay::{
    replay_candidate, replay_materialized_candidate, replay_reopened_candidate,
    replay_reopened_mixed_candidate, replay_reopened_typed_candidate, HistoricalCut,
    HistoricalPoint, HistoricalScope, HistoricalSelection, HistoricalSelectionResult,
    HistoricalTarget, HistoricalTerminalKind, MaterializedRecoveryProof, MixedReopenedCandidate,
    ObservedSegment, RecoveryInput, ReopenedRecoveryCandidate, TypedReopenedCandidate,
};

#[cfg(feature = "d1c-id1")]
pub use validation::PhysicalCoordinate;

#[cfg(all(
    feature = "rec-boot-struct1",
    any(feature = "rec-evidence-v1", feature = "d1c-id1")
))]
compile_error!("select REC-BOOT-STRUCT1 independently");

#[cfg(feature = "archive-typed-fixture")]
pub use replay::{
    replay_archive_continuation_fixture, replay_archive_genesis_fixture, ArchiveFixtureCut,
    ArchiveFixtureExpected, ArchiveFixtureMember, ArchiveFixtureOutcome, ArchiveFixtureSelection,
    ArchiveFixtureTarget, ArchiveTypedFixture,
};
