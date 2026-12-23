//! Isolated LSM-V1 volatile reference; no provider or publication.
#![forbid(unsafe_code)]
#[cfg(feature = "lsm-v1")]
mod bloom;
#[cfg(feature = "lsm-v1")]
mod compaction;
#[cfg(feature = "lsm-v1")]
mod engine;
#[cfg(feature = "lsm-v1")]
mod manifest;
#[cfg(feature = "lsm-v1")]
mod memtable;
#[cfg(feature = "lsm-v1")]
mod run;
#[cfg(feature = "lsm-v1")]
pub use bloom::Filter;
#[cfg(feature = "lsm-v1")]
pub use compaction::compact;
#[cfg(feature = "lsm-v1")]
pub use engine::lookup;
#[cfg(feature = "lsm-v1")]
pub use manifest::{Manifest, Scope};
#[cfg(feature = "lsm-v1")]
pub use memtable::{Effect, Memtable, Record};
#[cfg(feature = "lsm-v1")]
pub use run::Run;
#[cfg(feature = "lsm-v1")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "lsm-v1")]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(feature = "lsm-v1")]
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
#[cfg(feature = "lsm-v1")]
fn n(x: usize) -> Result<u64> {
    u64::try_from(x).map_err(|_| invalid())
}
#[cfg(feature = "lsm-v1")]
fn live(stop: &core::sync::atomic::AtomicBool) -> Result<()> {
    if stop.load(core::sync::atomic::Ordering::Acquire) {
        Err(denied())
    } else {
        Ok(())
    }
}
