//! Local G1-V Core vocabulary and ownership-bound provider lifecycle.
//!
//! The library does not supply a database engine, storage or security authority.
//! Resource custody remains with the original Resource owner.

#![forbid(unsafe_code)]

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod capability;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod context;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod database;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod database_builder;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod database_descriptor;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod database_id;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod identity;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod lifecycle;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod prelude;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod version;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use samueldb_resource::{AttemptLineage, ChargedBuffer, RequestGrant, RetainedTicket};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use database::{
    open_volatile, CancellationObservation, DatabaseHandle, EnginePort, OpeningObservation,
    ReadMode, ReadTxn, SnapshotStamp, WriteTxn, WriterCancel,
};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use database_builder::{DatabaseBuilder, ValidatedOpenContext};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use lifecycle::{CloseDeadline, DrainObservation, LifecycleState};

#[cfg(feature = "q0-read-extension")]
pub use database::{Q0Binding, Q0EnginePort, Q0Execution};
#[cfg(feature = "q0-read-extension")]
pub use lifecycle::{
    Q0AttemptIdentity, Q0AttemptPermit, Q0Cancel, Q0CancellationObservation, Q0ReleaseWitness,
    Q0Staged, SyntheticQ0ReleaseObserver,
};

#[cfg(feature = "k1-read-extension")]
pub use lifecycle::{PointChildDrained, PointResolution, PointResolved};

#[cfg(all(feature = "g1-v", feature = "d1c-id1"))]
compile_error!("Select D1C-ID1 independently of G1-V");
#[cfg(feature = "d1c-id1")]
pub use database::{
    open_durable, DurableDatabase, DurableDisposition, DurableDrainObservation, DurableEnginePort,
    DurableObservation, DurableOpenObservation, DurableResolveResult,
};

#[cfg(feature = "d1c-id1")]
pub use database::{
    DurableAbortObservation, DurableChildCleanupPermit, DurableChildDrainObservation,
    DurableReadTxn, DurableSessionPort, DurableStageDisposition, DurableWriteTxn,
};

#[cfg(feature = "d1c-historical-release-fixture")]
pub use lifecycle::{
    HistoricalFixtureRegistration, HistoryFixtureAttempt, HistoryFixtureB1Point,
    HistoryFixtureCancel, HistoryFixtureComparison, HistoryFixtureComparisonAdmission,
    HistoryFixtureComparisonRefusalSide, HistoryFixtureComparisonSide,
    HistoryFixtureComparisonSlot, HistoryFixtureComparisonTerminal, HistoryFixtureDisposition,
    HistoryFixturePoint, HistoryFixturePointKind, HistoryFixturePointTerminal,
    HistoryFixturePolicySlot, HistoryFixturePrepared, HistoryFixtureProviderWork,
    HistoryFixtureRetentionRelease, HistoryFixtureRetentionWork, HistoryFixtureSourceSlot,
    HistoryFixtureSourceWork,
};

#[cfg(feature = "relocation-authority-fixture")]
pub use samueldb_registry::relocation::{
    Endpoint as RelocationEndpoint, RelocationPhase, RelocationRecord, Root as RelocationRoot,
    Store as RelocationStore, Writer as RelocationWriter,
};

#[cfg(feature = "private-staging-retirement-fixture")]
pub use database::{
    PrivateContinuationReview, PrivateContinuationReviewObservation,
    PrivateContinuationReviewPermit, PrivateContinuationReviewPort, PrivateStageCommitCoordinates,
    PrivateStageResolution, PrivateStageResolutionObservation, PrivateStageResolutionPermit,
    PrivateStageResolutionPort, PrivateStageResolutionRefusal, PrivateStagingCleanupPermit,
    PrivateStagingDrain, PrivateStagingDrainObservation, PrivateStagingInspection,
    PrivateStagingRetirementPort,
};

#[cfg(feature = "private-staging-settlement-fixture")]
pub use database::{
    PrivateSettlement, PrivateSettlementObservation, PrivateSettlementPermit, PrivateSettlementPort,
};

#[cfg(feature = "private-staging-successor-fixture")]
pub use database::{
    PrivatePendingSuccessor, PrivateSuccessorObservation, PrivateSuccessorPermit,
    PrivateSuccessorPort, QualifiedPrivateSuccessor,
};

#[cfg(feature = "private-staging-dispatch-fixture")]
pub use database::{
    PrivateDispatchCommitCoordinates, PrivateDispatchObservation, PrivateDispatchPermit,
    PrivateDispatchPhase, PrivateDispatchPort, PrivateDispatchResult,
};

#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use database::{
    PrivatePostStagePermit, PrivatePostStagePhase, PrivateRowRecoveryObservation,
    PrivateRowRecoveryPermit, PrivateRowRecoveryPort, PrivateRowRecoveryResult,
    PrivateRowRetirementObservation, PrivateRowRetirementPermit, PrivateRowRetirementPort,
    PrivateRowRetirementResult, RecoveredPrivateSuccessor,
};

#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub use database::{
    PrivatePlanDispositionObservation, PrivatePlanDispositionPermit, PrivatePlanDispositionPort,
    PrivatePlanDispositionResult,
};

#[cfg(feature = "private-staging-next-owner-fixture")]
pub use database::{
    PrivateNextOwnerObservation, PrivateNextOwnerPermit, PrivateNextOwnerPort,
    PrivateNextOwnerResult, QualifiedNextPrivateOwner,
};

#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub use database::{
    PrivateNextDispatchObservation, PrivateNextDispatchPermit, PrivateNextDispatchPhase,
    PrivateNextDispatchPort, PrivateNextDispatchResult,
};
