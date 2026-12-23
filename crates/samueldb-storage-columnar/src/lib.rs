//! Isolated COL-V1 synthetic immutable derived projection.
#![forbid(unsafe_code)]
#[cfg(feature = "col-v1")]
mod chunk;
#[cfg(feature = "col-v1")]
mod column;
#[cfg(feature = "col-v1")]
mod encoding;
#[cfg(feature = "col-v1")]
mod engine;
#[cfg(feature = "col-v1")]
mod segment;
#[cfg(feature = "col-v1")]
pub use chunk::Chunk;
#[cfg(feature = "col-v1")]
pub use engine::{project, Projection};
#[cfg(feature = "col-v1")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "col-v1")]
pub use segment::{FieldFrames, FieldInput, Segment};
#[cfg(feature = "col-v1")]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(feature = "col-v1")]
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
#[cfg(feature = "col-v1")]
fn n(x: usize) -> Result<u64> {
    u64::try_from(x).map_err(|_| invalid())
}
#[cfg(feature = "col-v1")]
fn live(stop: &core::sync::atomic::AtomicBool) -> Result<()> {
    if stop.load(core::sync::atomic::Ordering::Acquire) {
        Err(denied())
    } else {
        Ok(())
    }
}
