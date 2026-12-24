//! Independently selected local extension candidates. No runtime artifact,
//! registry, cryptographic attestation, provider or publication authority.
#![forbid(unsafe_code)]
#![no_std]

#[cfg(all(feature = "ext0-bool-desc", feature = "ext1-metadata-plan"))]
compile_error!("Select exactly one independent extension candidate");

#[cfg(feature = "ext0-bool-desc")]
mod capability;
#[cfg(feature = "ext0-bool-desc")]
mod compatibility;
#[cfg(feature = "ext0-bool-desc")]
mod extension;
#[cfg(feature = "ext0-bool-desc")]
mod manifest;
#[cfg(feature = "ext0-bool-desc")]
mod portable_function;
#[cfg(feature = "ext0-bool-desc")]
mod pure_eval;
#[cfg(feature = "ext0-bool-desc")]
mod pure_validation;
#[cfg(feature = "ext0-bool-desc")]
mod version;

#[cfg(feature = "ext0-bool-desc")]
pub use capability::DeclaredEffects;
#[cfg(feature = "ext0-bool-desc")]
pub use compatibility::{compare_descriptors, Compatibility};
#[cfg(feature = "ext0-bool-desc")]
pub use extension::evaluate_local;
#[cfg(feature = "ext0-bool-desc")]
pub use manifest::ExtBoolDescR1;
#[cfg(feature = "ext0-bool-desc")]
pub use pure_eval::{FrameSlot, MemoSlot};
#[cfg(feature = "ext0-bool-desc")]
pub use version::{ValueDomain, VersionTuple};

/// Closed local typed Boolean graph input. Every edge is checked before eval.
#[cfg(feature = "ext0-bool-desc")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Node {
    Const(bool),
    Argument(u64),
    Equal(u64, u64),
    If {
        condition: u64,
        then_node: u64,
        else_node: u64,
    },
}
/// Local fixture error categories; no global Error-stable/wire assignment.
#[cfg(feature = "ext0-bool-desc")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalError {
    UnsupportedVersion,
    UnsupportedEffect,
    InvalidShape,
    InvalidNode { index: u64 },
    ValidationExhausted,
    ScratchMismatch,
    FuelExhausted,
    Invariant,
}
/// Separate explicitly caller-owned structural allowance and visit fuel. Not
/// Resource, policy or host execution admission.
#[cfg(feature = "ext0-bool-desc")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalBudget {
    validation: u64,
    fuel: u64,
}
#[cfg(feature = "ext0-bool-desc")]
impl LocalBudget {
    pub const fn new(validation: u64, fuel: u64) -> Self {
        Self { validation, fuel }
    }
    pub const fn validation_remaining(&self) -> u64 {
        self.validation
    }
    pub const fn fuel_remaining(&self) -> u64 {
        self.fuel
    }
    pub(crate) fn charge_validation(&mut self, count: u64) -> Result<(), LocalError> {
        self.validation = self
            .validation
            .checked_sub(count)
            .ok_or(LocalError::ValidationExhausted)?;
        Ok(())
    }
    pub(crate) fn charge_visit(&mut self) -> Result<(), LocalError> {
        self.fuel = self.fuel.checked_sub(1).ok_or(LocalError::FuelExhausted)?;
        Ok(())
    }
}
#[cfg(all(test, feature = "ext0-bool-desc"))]
#[path = "../../../tests/integration/policy_extension_profiles.rs"]
mod policy_extension_profiles;

#[cfg(feature = "ext1-metadata-plan")]
mod lifecycle;
#[cfg(feature = "ext1-metadata-plan")]
mod permission;
#[cfg(feature = "ext1-metadata-plan")]
pub use lifecycle::{
    plan_transition, ArtifactIdentity, ArtifactState, LifecycleError, LifecycleProposal,
    LifecycleRecord, Transition,
};
#[cfg(feature = "ext1-metadata-plan")]
pub use permission::{
    plan_execution, plan_release, AuthorizationFact, DecisionFact, ExecutionProposal,
    InvocationScope, PermissionError, PrivateResultIdentity, ReleaseProposal,
};
