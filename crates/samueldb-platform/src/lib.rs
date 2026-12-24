//! # Ownership
//! G1-V local host evidence and fallible charged byte backing.
//! # Does not own
//! Provider registry admission, durable storage, networking, cryptography,
//! native/accelerated execution, transaction authority or resource ledgers.
//! # Invariants
//! Only the explicitly selected volatile module set is reachable.
//! # Integration
//! Host owner → local volatile qualification → resource-backed memory provider.
//! # Testing
//! Actual bounded allocation, identity mismatch and feature/extent refusal.

#![forbid(unsafe_code)]

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod capabilities;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod memory;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod memory_provider;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod platform;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod provider;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use capabilities::{Capability, HostCapabilities, HostDescriptor, HostIdentity};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use memory::{checked_byte_layout, ByteBuffer};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use memory_provider::{MemoryCandidate, VolatileMemoryProvider};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use platform::VolatileHost;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use provider::{ProviderEvidence, ProviderRole};

#[cfg(all(feature = "d1c-id1", feature = "g1-v"))]
compile_error!("select only one Platform cell");
#[cfg(all(
    feature = "d1c-id1",
    not(all(
        target_arch = "x86_64",
        target_os = "linux",
        target_env = "gnu",
        target_pointer_width = "64"
    ))
))]
compile_error!("D1C-ID1 fixture platform is native x86_64-unknown-linux-gnu only");
#[cfg(feature = "d1c-id1")]
mod filesystem;
#[cfg(feature = "d1c-id1")]
pub use filesystem::{
    ActiveWal, AppendBarrier, AppendProgress, ConfirmedAppend, DetachedArchiveFixture,
    ExistingMember, Fence, FixtureRoot, FixtureScope, LocalRestoreMarkerObservation,
    LocalRestoreReadback, LocalRestoreStage, MechanicsEvidence, Name, OperationReceipt, Parent,
    PreparedReplace, ReadOutcome, ReadRetention, ReadonlyRestoreLayout, RestoreLayoutMember,
    RestoreLayoutName, RetiredWal, RootWitness, Slot, WalWitness,
};

#[cfg(feature = "relocation-authority-fixture")]
pub use filesystem::{
    AuthorityEndpoint, LocalAuthorityClosedCut, LocalAuthorityGuard, LocalAuthorityJournal,
    LocalAuthorityQuiescence, LocalAuthoritySourceWitness, LocalAuthorityWitness,
};

#[cfg(feature = "d1c-process-crash-verify")]
pub use filesystem::{
    CapturedFixtureRead, DisposableReadParent, FixtureAppendCustody, FixtureAppendEvidence,
    FixtureReadInspection, FixtureReadMember, FixtureReadTarget,
};
#[cfg(feature = "private-staging-dispatch-fixture")]
pub use filesystem::{
    FixturePrivateAppendSelection, FixturePrivateWalAppend, FixturePrivateWritableCustody,
};

#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use filesystem::FixturePrivatePostAppendWitness;

#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub use filesystem::FixturePrivateSuccessorObservation;

#[cfg(feature = "private-staging-next-owner-fixture")]
pub use filesystem::FixturePrivateNextCustody;

#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub use filesystem::FixturePrivateNextWalAppend;

#[cfg(feature = "d1c-id1")]
pub use capabilities::Mode3Requirements;

#[cfg(all(
    feature = "plat0-qualified-metadata",
    any(feature = "g1-v", feature = "d1c-id1")
))]
compile_error!("select exactly one private owner cell");

#[cfg(feature = "plat0-qualified-metadata")]
#[allow(dead_code)]
mod processor;

#[cfg(feature = "plat0-qualified-metadata")]
#[allow(dead_code)]
mod accelerator;

#[cfg(feature = "plat0-qualified-metadata")]
#[allow(dead_code)]
mod network;
