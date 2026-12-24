//! First-profile opaque synthetic local authorization only.
//!
//! The embedding owner supplies immutable local policy facts at Core open.
//! Public labels and policy descriptors are inert; action evidence must borrow
//! an actual current Core permit. No credentials, hosted issuer, policy
//! expression/administration, cryptography or other profile is initialized.
//! Historical-point policy fixture is not an externally consumable permit.
//! ```compile_fail
//! use samueldb_security::authorization::historical_policy_fixture::Permit;
//! ```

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
pub use permission::{
    DurableAction, DurableActionSet, HistoricalPointRight, HistoricalPointRights,
};
#[cfg(feature = "d1c-id1")]
pub use permission::{
    RestoreSourceRight, RestoreSourceRights, RestoreTargetRight, RestoreTargetRights,
};
#[cfg(feature = "d1c-id1")]
pub use policy::{
    check_restore_scope, RestoreCutCoordinates, RestoreGovernanceCoordinates, RestoreIntent,
    RestorePolicyRequest, RestorePolicyScope, RestoreSourceCoordinates, RestoreSourcePolicy,
    RestoreTargetCoordinates, RestoreTargetPolicy, RestoreTargetPolicyRequest,
};
#[cfg(feature = "d1c-id1")]
pub use policy::{
    DurablePolicy, HistoricalReadPolicy, HistoricalReadRequest, HistoricalSourceCoordinates,
};
#[cfg(feature = "d1c-id1")]
pub use principal::DurablePrincipal;

// Separately planned default-off fixture selectors. No activated owner edges.
#[cfg(any(
    all(
        feature = "sec0-fact-projection",
        any(
            feature = "sec1-local-custody",
            feature = "key0-metadata",
            feature = "g1-v",
            feature = "d1c-id1"
        )
    ),
    all(
        feature = "sec1-local-custody",
        any(feature = "key0-metadata", feature = "g1-v", feature = "d1c-id1")
    ),
    all(feature = "key0-metadata", any(feature = "g1-v", feature = "d1c-id1"))
))]
compile_error!("Select one independent Security metadata candidate");

#[cfg(feature = "sec0-fact-projection")]
mod classification;
#[cfg(feature = "sec0-fact-projection")]
mod masking;
#[cfg(feature = "sec0-fact-projection")]
mod policy_expression;
#[cfg(feature = "sec0-fact-projection")]
pub use classification::*;
#[cfg(feature = "sec0-fact-projection")]
pub use masking::*;
#[cfg(feature = "sec0-fact-projection")]
pub use policy_expression::*;

#[cfg(feature = "sec1-local-custody")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CustodyBasis {
    pub instance: u128,
    pub tenant: u128,
    pub generation: u64,
    pub principal: u128,
    pub scope: u128,
    pub purpose: u64,
    pub recipient: u128,
    pub resource: u128,
    pub version: u64,
    pub cut: u64,
}
#[cfg(feature = "sec1-local-custody")]
impl CustodyBasis {
    pub(crate) fn valid(self) -> bool {
        self.instance != 0
            && self.tenant != 0
            && self.principal != 0
            && self.scope != 0
            && self.recipient != 0
            && self.resource != 0
    }
}
#[cfg(feature = "sec1-local-custody")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerifiedFact {
    Unknown,
    Observed { basis: CustodyBasis, eligible: bool },
}
#[cfg(feature = "sec1-local-custody")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CustodyError {
    Stale,
    Unavailable,
    Denied,
    Invalid,
    Exhausted,
    Conflict,
}
#[cfg(feature = "sec1-local-custody")]
pub(crate) fn check_fact(basis: CustodyBasis, fact: VerifiedFact) -> Result<(), CustodyError> {
    match fact {
        VerifiedFact::Unknown => Err(CustodyError::Unavailable),
        VerifiedFact::Observed { basis: got, .. } if got != basis => Err(CustodyError::Stale),
        VerifiedFact::Observed {
            eligible: false, ..
        } => Err(CustodyError::Denied),
        _ => Ok(()),
    }
}
#[cfg(feature = "sec1-local-custody")]
mod audit;
#[cfg(feature = "sec1-local-custody")]
mod policy_admin;
#[cfg(feature = "sec1-local-custody")]
mod policy_fence;
#[cfg(feature = "sec1-local-custody")]
mod privacy;
#[cfg(feature = "sec1-local-custody")]
mod retention;
#[cfg(feature = "sec1-local-custody")]
mod share_grant;
#[cfg(feature = "sec1-local-custody")]
pub use audit::*;
#[cfg(feature = "sec1-local-custody")]
pub use policy_admin::*;
#[cfg(feature = "sec1-local-custody")]
pub use policy_fence::*;
#[cfg(feature = "sec1-local-custody")]
pub use privacy::*;
#[cfg(feature = "sec1-local-custody")]
pub use retention::*;
#[cfg(feature = "sec1-local-custody")]
pub use share_grant::*;
#[cfg(feature = "key0-metadata")]
mod key_management;
#[cfg(feature = "key0-metadata")]
mod key_registry;
#[cfg(feature = "key0-metadata")]
pub use key_management::*;
#[cfg(feature = "key0-metadata")]
pub use key_registry::*;

#[cfg(feature = "historical-point-policy-fixture")]
pub use authorization::{
    HistoricalB1FixtureSourcePolicy, HistoricalComparisonFixturePermission,
    HistoricalComparisonFixturePolicy, HistoricalComparisonFixtureRight,
    HistoricalComparisonFixtureRights, HistoricalFixturePolicy, HistoricalFixtureRight,
    HistoricalFixtureRights, HistoricalPointFixtureAuthority, HistoricalPointFixturePermit,
};

/// Opaque selected fixture terminal provenance, still not Security entitlement.
#[cfg(feature = "historical-point-policy-fixture")]
pub use samueldb_core::HistoryFixtureComparisonTerminal as HistoricalComparisonFixtureTerminal;

/// Opaque selected point terminal provenance, not ordinary entitlement.
#[cfg(feature = "historical-point-policy-fixture")]
pub use samueldb_core::HistoryFixturePointTerminal as HistoricalPointFixtureTerminal;

#[cfg(feature = "private-staging-settlement-fixture")]
pub use permission::PrivateSettlementRights;
#[cfg(feature = "private-staging-settlement-fixture")]
pub use policy::{PrivateSettlementPolicy, PrivateSettlementScope};
#[cfg(feature = "private-staging-settlement-fixture")]
pub use principal::BoundPrivateSettlementPolicy;

#[cfg(feature = "private-staging-successor-fixture")]
pub use permission::PrivateExecutionRights;
#[cfg(feature = "private-staging-next-owner-fixture")]
pub use permission::PrivateNextOwnerRights;
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub use permission::PrivatePlanReviewRights;
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use permission::PrivatePostterminalRights;
#[cfg(feature = "private-staging-successor-fixture")]
pub use policy::{PrivateExecutionPolicy, PrivateExecutionScope};
#[cfg(feature = "private-staging-next-owner-fixture")]
pub use policy::{PrivateNextOwnerPolicy, PrivateNextOwnerScope};
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub use policy::{PrivatePlanReviewPolicy, PrivatePlanReviewScope, PrivatePlannedReview};
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use policy::{PrivatePostterminalPolicy, PrivatePostterminalScope};
#[cfg(feature = "private-staging-successor-fixture")]
pub use principal::BoundPrivateExecutionPolicy;
#[cfg(feature = "private-staging-next-owner-fixture")]
pub use principal::BoundPrivateNextOwnerPolicy;
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub use principal::BoundPrivatePlanReviewPolicy;
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use principal::BoundPrivatePostterminalPolicy;
#[cfg(feature = "private-staging-dispatch-fixture")]
pub use principal::PrivateDispatchAuthorization;

#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub use permission::PrivateNextDispatchRights;
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub use policy::{PrivateNextDispatchPolicy, PrivateNextDispatchScope};
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub use principal::{BoundPrivateNextDispatchPolicy, PrivateNextDispatchAuthorization};
