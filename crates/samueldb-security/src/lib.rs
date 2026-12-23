//! First-profile opaque synthetic local authorization only.
//!
//! The embedding owner supplies immutable local policy facts at Core open.
//! Public labels and policy descriptors are inert; action evidence must borrow
//! an actual current Core permit. No credentials, hosted issuer, policy
//! expression/administration, cryptography or other profile is initialized.

#![forbid(unsafe_code)]

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod authorization;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod permission;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod policy;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod principal;

#[cfg(feature = "q0-read-extension")]
pub use authorization::AuthorizedK1Point;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use authorization::{
    AuthorizedLookup, AuthorizedMaintenance, AuthorizedQ0Fields, AuthorizedUse, Q0FieldRequest,
    Q0OwnerView,
};
#[cfg(feature = "q0-read-extension")]
pub use authorization::{
    AuthorizedQ0AggregateAttemptFields, AuthorizedQ0AttemptFields, Q0AggregateFieldRequest,
};
#[cfg(feature = "q0-read-extension")]
pub use authorization::{AuthorizedQ0GroupedAttemptFields, Q0GroupedFieldRequest};
#[cfg(feature = "q0-read-extension")]
pub use authorization::{AuthorizedQ0JoinAttemptFields, Q0JoinFieldRequest};
#[cfg(feature = "q0-read-extension")]
pub use authorization::{AuthorizedQ0OrderAttemptFields, Q0OrderFieldRequest};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use permission::{
    Action, ActionSet, ObjectScope, ObjectScopeEntry, PermissionSet, Q0FieldGrant, Q0FieldPolicy,
    Q0FieldUse, Q0FieldUses, Q0RelationGrant,
};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use permission::{
    JoinRole, Q0JoinFieldGrant, Q0JoinFieldUse, Q0JoinFieldUses, Q0JoinRoleGrant,
};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use policy::LocalPolicy;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use principal::LocalPrincipal;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn denied() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::Denied,
        samueldb_error::OperationPhase::Scope,
    )
}

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn invalid() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::InvalidValue,
        samueldb_error::OperationPhase::Validation,
    )
}

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn units(length: usize) -> samueldb_error::Result<u64> {
    u64::try_from(length).map_err(|_| {
        samueldb_error::G1vError::checked_bound_overflow(samueldb_error::OperationPhase::Admission)
    })
}

#[cfg(feature = "d1c-id1")]
pub use authorization::DurableAuthorization;
#[cfg(feature = "d1c-id1")]
pub use permission::{DurableAction, DurableActionSet};
#[cfg(feature = "d1c-id1")]
pub use policy::DurablePolicy;
#[cfg(feature = "d1c-id1")]
pub use principal::DurablePrincipal;
