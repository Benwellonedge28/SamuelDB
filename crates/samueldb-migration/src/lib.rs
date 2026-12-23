//! Synthetic migration and movement plans only, independently default off.
#![forbid(unsafe_code)]
#[cfg(all(feature = "mig-plan-v1", feature = "mig-moveplan-v1"))]
compile_error!("migration fixture profiles are independent");
#[cfg(feature = "mig-plan-v1")]
mod branch_merge;
#[cfg(feature = "mig-plan-v1")]
mod compatibility;
#[cfg(feature = "mig-plan-v1")]
mod executor;
#[cfg(feature = "mig-plan-v1")]
mod mapping_plan;
#[cfg(feature = "mig-plan-v1")]
mod migration;
#[cfg(feature = "mig-plan-v1")]
mod planner;
#[cfg(feature = "mig-moveplan-v1")]
mod portable_archive;
#[cfg(feature = "mig-moveplan-v1")]
mod rollback;
#[cfg(feature = "mig-plan-v1")]
mod validator;
#[cfg(feature = "mig-plan-v1")]
pub use branch_merge::{
    merge_rows, BranchContext, BranchInput, MergeDecision, MergeOutput, MergeRow, RowState,
};
#[cfg(feature = "mig-plan-v1")]
pub use compatibility::{Context, Field, FieldDomain, Fixture, MappingEntry, SchemaIdentity};
#[cfg(feature = "mig-plan-v1")]
pub use migration::{execute_verified, VerifiedFixture};
#[cfg(feature = "mig-plan-v1")]
pub use planner::{prepare_plan, PreparedPlan};
#[cfg(feature = "mig-moveplan-v1")]
pub use portable_archive::{
    plan_transfer, ArchiveContext, ArchiveEntry, ArchiveRole, TransferInput, TransferPlan,
};
#[cfg(feature = "mig-moveplan-v1")]
pub use rollback::{
    reverse_fixture, ReversePlan, ReverseSlot, RollbackContext, RollbackInput, RollbackReceipt,
    RollbackRowState,
};
#[cfg(any(feature = "mig-plan-v1", feature = "mig-moveplan-v1"))]
pub use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "mig-plan-v1")]
pub use validator::{verify_equivalence, Equivalence};
#[cfg(any(feature = "mig-plan-v1", feature = "mig-moveplan-v1"))]
pub struct Work<'a> {
    remaining: u64,
    cancel: &'a core::sync::atomic::AtomicBool,
}
#[cfg(any(feature = "mig-plan-v1", feature = "mig-moveplan-v1"))]
impl<'a> Work<'a> {
    pub fn new(remaining: u64, cancel: &'a core::sync::atomic::AtomicBool) -> Self {
        Self { remaining, cancel }
    }
    pub fn remaining(&self) -> u64 {
        self.remaining
    }
    pub(crate) fn step(&mut self) -> Result<()> {
        if self.cancel.load(core::sync::atomic::Ordering::Acquire) {
            return Err(error(ErrorCode::Cancelled));
        }
        self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or_else(|| error(ErrorCode::ResourceExhausted))?;
        Ok(())
    }
}
#[cfg(any(feature = "mig-plan-v1", feature = "mig-moveplan-v1"))]
fn error(code: ErrorCode) -> G1vError {
    G1vError::refusal(
        code,
        match code {
            ErrorCode::Cancelled | ErrorCode::ResourceExhausted => OperationPhase::Admission,
            ErrorCode::Denied => OperationPhase::Scope,
            _ => OperationPhase::Validation,
        },
    )
}
#[cfg(any(feature = "mig-plan-v1", feature = "mig-moveplan-v1"))]
fn invalid() -> G1vError {
    error(ErrorCode::InvalidValue)
}
#[cfg(any(feature = "mig-plan-v1", feature = "mig-moveplan-v1"))]
fn shortage() -> G1vError {
    error(ErrorCode::ResourceExhausted)
}
