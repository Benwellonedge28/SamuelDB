//! # Ownership
//! Explicit local registry roots, inert offers and exact static borrowed port lease custody.
//! # Does not own
//! Security authorization, provider execution, database Ready, durable or dynamic discovery.
//! # Invariants
//! A counted pending record and original resource ticket precede adoption. Retirement and
//! adoption serialize under the same gate; provider callbacks and resource disposal are outside.
//! # Integration
//! Trusted host review → registry static binding → counted QualifiedPort → Core owner.

#![forbid(unsafe_code)]
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
mod compatibility;
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
mod descriptor;
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
mod negotiation;
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
mod provider;
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
mod registration;
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
mod registry;

#[cfg(all(feature = "g1-v", not(feature = "d1c-id1")))]
pub use compatibility::compare_exact;
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
pub use compatibility::{Compatibility, SemanticEvidence};
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
pub use descriptor::{Descriptor, LocalScope, Role, StaticEdition, StaticSpecialization};
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
pub use negotiation::{Offer, Request, RequestedProfile};
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
pub use provider::{ActiveBinding, QualifiedPort, ReleasedLease};
#[cfg(all(feature = "g1-v", not(feature = "d1c-id1")))]
pub use registration::{
    K1PointConformanceEvidence, Q0AggregateConformanceEvidence, Q0ConformanceEvidence,
    Q0GroupedConformanceEvidence, Q0JoinConformanceEvidence, Q0OrderedConformanceEvidence,
    ReviewedK1PointStaticRecord, ReviewedQ0AggregateStaticRecord, ReviewedQ0GroupedStaticRecord,
    ReviewedQ0JoinStaticRecord, ReviewedQ0OrderedStaticRecord, ReviewedQ0StaticRecord,
    ReviewedStaticRecord,
};
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
pub use registry::{BootstrapAuthority, Registry, RegistryUsage, RegistryView};

#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
fn refusal(code: samueldb_error::ErrorCode) -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(code, samueldb_error::OperationPhase::Admission)
}
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
fn unavailable() -> samueldb_error::G1vError {
    samueldb_error::G1vError::unavailable_fence(samueldb_error::OperationPhase::Admission)
}

#[cfg(all(feature = "g1-v", feature = "d1c-id1"))]
compile_error!("Select D1C-ID1 Registry independently of G1-V");
#[cfg(any(
    all(feature = "g1-v", not(feature = "d1c-id1")),
    all(feature = "d1c-id1", not(feature = "g1-v"))
))]
pub use registration::ApprovedStaticBinding;
#[cfg(all(feature = "d1c-id1", not(feature = "g1-v")))]
pub use registration::{D1cConformanceEvidence, ReviewedD1cStaticRecord};

#[cfg(all(
    feature = "reg0-observation",
    any(feature = "g1-v", feature = "d1c-id1")
))]
compile_error!("select exactly one private Registry cell");
#[cfg(feature = "reg0-observation")]
#[allow(dead_code)]
mod discovery;

#[cfg(feature = "relocation-fixture")]
pub use registry::relocation;

#[cfg(feature = "private-staging-settlement-fixture")]
pub use registry::{PrivateHandoff, PrivateHandoffReservation};

#[cfg(feature = "private-staging-successor-fixture")]
pub use registry::PrivateSuccessorSelection;

#[cfg(feature = "private-staging-dispatch-fixture")]
pub use registry::{PrivateClaimDisposition, PrivateQualifiedClaim};

#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use registry::PrivateRowPhase;

#[cfg(feature = "private-staging-next-owner-fixture")]
pub use registry::PrivateNextOwnerClaim;
