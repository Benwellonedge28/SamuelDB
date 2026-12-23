//! Isolated BT-V1 immutable volatile fixture, no provider authority.
#![forbid(unsafe_code)]
#[cfg(feature = "bt-v1")]
mod cursor;
#[cfg(feature = "bt-v1")]
mod engine;
#[cfg(feature = "bt-v1")]
mod node;
#[cfg(feature = "bt-v1")]
mod page;
#[cfg(feature = "bt-v1")]
mod tree;
#[cfg(feature = "bt-v1")]
pub use engine::{point, prepare, range, RangeResult};
#[cfg(feature = "bt-v1")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "bt-v1")]
pub use tree::{Edit, Row, Tree};
#[cfg(feature = "bt-v1")]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(feature = "bt-v1")]
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
#[cfg(feature = "bt-v1")]
fn n(x: usize) -> Result<u64> {
    u64::try_from(x).map_err(|_| invalid())
}
#[cfg(feature = "bt-v1")]
fn live(stop: &core::sync::atomic::AtomicBool) -> Result<()> {
    if stop.load(core::sync::atomic::Ordering::Acquire) {
        Err(denied())
    } else {
        Ok(())
    }
}
