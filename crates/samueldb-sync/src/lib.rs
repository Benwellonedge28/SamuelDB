//! OFF1-SETTLE0 immutable synthetic settlement review; no real sync.
#![forbid(unsafe_code)]
#[cfg(feature = "off1-settle0-reference")]
mod change;
#[cfg(feature = "off1-settle0-reference")]
mod checkpoint;
#[cfg(feature = "off1-settle0-reference")]
mod conflict;
#[cfg(any(feature = "off1-settle0-reference", feature = "off1-expiry0-reference"))]
mod offline;
#[cfg(feature = "off1-settle0-reference")]
mod reconciliation;
#[cfg(feature = "off1-settle0-reference")]
mod schema_sync;
#[cfg(feature = "off1-settle0-reference")]
mod synchronizer;
#[cfg(feature = "off1-settle0-reference")]
pub use change::*;
#[cfg(feature = "off1-settle0-reference")]
pub use checkpoint::*;
#[cfg(feature = "off1-settle0-reference")]
pub use conflict::*;
#[cfg(feature = "off1-settle0-reference")]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(any(feature = "off1-settle0-reference", feature = "off1-expiry0-reference"))]
pub use offline::*;
#[cfg(feature = "off1-settle0-reference")]
pub use reconciliation::*;
#[cfg(feature = "off1-settle0-reference")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "off1-settle0-reference")]
use samueldb_resource::RequestGrant;
#[cfg(feature = "off1-settle0-reference")]
pub use schema_sync::*;
#[cfg(feature = "off1-settle0-reference")]
pub use synchronizer::*;
#[cfg(feature = "off1-settle0-reference")]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(feature = "off1-settle0-reference")]
fn step(g: &mut RequestGrant<'_>, s: &AtomicBool) -> Result<()> {
    if s.load(Ordering::Acquire) {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    g.consume_work(1)
}
#[cfg(all(test, feature = "off1-settle0-reference"))]
#[path = "../../../tests/fault/offline_reconnect_disposition.rs"]
mod offline_reconnect_disposition;
#[cfg(all(test, feature = "off1-settle0-reference"))]
#[path = "../../../tests/integration/offline_scope_and_merge.rs"]
mod offline_scope_and_merge;

#[cfg(all(feature = "off1-settle0-reference", feature = "off1-expiry0-reference"))]
compile_error!("select one independent offline fixture cell");
