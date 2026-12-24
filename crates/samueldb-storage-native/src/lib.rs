//! Native scoped fixture models and exact plain ID1 mechanics; not a qualified production provider.
#![forbid(unsafe_code)]
#[cfg(all(feature = "native-page-v1", feature = "native-extent-v1"))]
compile_error!("Select exactly one private native storage profile");
#[cfg(feature = "native-extent-v1")]
mod free_space;
#[cfg(feature = "native-extent-v1")]
mod page_id;
#[cfg(feature = "native-extent-v1")]
pub use free_space::{Allocation, Extent, ExtentLedger, ExtentState, RemovalReceipt, Retirement};
#[cfg(feature = "native-extent-v1")]
pub use page_id::{ExactLocator, Locator, Medium};
#[cfg(feature = "native-page-v1")]
mod page;
#[cfg(feature = "native-page-v1")]
pub use page::{CheckedPage, PageFixture};
#[cfg(any(
    feature = "native-page-v1",
    feature = "native-extent-v1",
    feature = "d1c-id1"
))]
use samueldb_error::{ErrorCode, G1vError, OperationPhase};
#[cfg(any(
    feature = "native-page-v1",
    feature = "native-extent-v1",
    feature = "d1c-id1"
))]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(any(
    feature = "native-page-v1",
    feature = "native-extent-v1",
    feature = "d1c-id1"
))]
fn refused() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
#[cfg(any(
    feature = "native-page-v1",
    feature = "native-extent-v1",
    feature = "d1c-id1"
))]
fn indeterminate() -> G1vError {
    G1vError::unavailable_fence(OperationPhase::Validation)
}
#[cfg(any(
    feature = "native-page-v1",
    feature = "native-extent-v1",
    feature = "d1c-id1"
))]
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}

#[cfg(all(
    feature = "d1c-id1",
    any(feature = "native-page-v1", feature = "native-extent-v1")
))]
compile_error!("select exactly one Native Storage cell");
#[cfg(feature = "d1c-id1")]
mod allocator;
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame0"))]
mod checksum;
#[cfg(feature = "d1c-id1")]
mod file;
#[cfg(feature = "d1c-id1")]
mod io;
#[cfg(feature = "d1c-id1")]
mod manifest;
#[cfg(feature = "d1c-id1")]
mod recovery;
#[cfg(feature = "d1c-id1")]
mod segment;
#[cfg(feature = "d1c-id1")]
pub use allocator::{FilePair, PhysicalName};
#[cfg(feature = "d1c-id1")]
pub use file::{
    CurrentDescriptor, NativeFence, NativeObject, NativeSourceDrained, RetiredNativeWal, StoreMeta,
};
#[cfg(feature = "d1c-id1")]
pub use io::{NativeInstance, NativeObservation, NativePort};
#[cfg(feature = "d1c-process-crash-verify")]
pub use io::{NativePriorAppendProvenance, ProcessCrashFixtureCut};
#[cfg(feature = "d1c-id1")]
pub use manifest::{verify_manifest, ManifestView, ObjectDescriptor, SealedDescriptor};
#[cfg(feature = "d1c-id1")]
pub use recovery::{
    scan_physical, NativeReadDrainIdentity, NativeReadDrained, PhysicalScan, ReopenInspection,
    StagedInput, StagedRotation,
};
#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub use recovery::{
    NativeDetachedB1, NativeDetachedB1Layout, NativeReadonlyB1Layout, NativeRetainedDetachedB1,
    NativeRetainedRead, NativeSealedTail, NativeSealedTailExpected,
};
#[cfg(feature = "d1c-process-crash-verify")]
pub use recovery::{
    NativeDrainedRead, NativeDrainedReadView, NativePrivateReadDisposed,
    NativePrivateSuccessorCustody, ReadOnlyGenesisCapture, ReadOnlyGenesisInspection,
};
#[cfg(feature = "d1c-id1")]
pub use segment::verify_immutable;

#[cfg(all(
    feature = "p1r1-frame0",
    any(
        feature = "d1c-id1",
        feature = "native-page-v1",
        feature = "native-extent-v1"
    )
))]
compile_error!("Select P1R1 structural framing independently");
#[cfg(feature = "p1r1-frame0")]
#[cfg_attr(not(test), allow(dead_code))]
mod protected_frame;

#[cfg(feature = "relocation-authority-fixture")]
pub use io::{NativeAuthorityFence, NativeAuthorityPort};

#[cfg(feature = "private-staging-dispatch-fixture")]
pub use recovery::{NativePrivateWalAppend, NativePrivateWritableCustody};

#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use recovery::{NativePrivateRowRetired, NativePrivateRowRetirementHeld};

#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub use recovery::NativePrivateNextRead;

#[cfg(feature = "private-staging-next-owner-fixture")]
pub use recovery::NativePrivateNextCustody;

#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub use recovery::NativePrivateNextWalAppend;
