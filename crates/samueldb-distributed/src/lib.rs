//! Independent inert distributed reference selectors. No network or consensus.
#![forbid(unsafe_code)]
#[cfg(all(feature = "dt1-ledger0-reference", feature = "dist-cut0-reference"))]
compile_error!("select one distributed reference cell");
#[cfg(feature = "dt1-ledger0-reference")]
mod consensus;
#[cfg(feature = "dt1-ledger0-reference")]
mod coordinator;
#[cfg(feature = "dt1-ledger0-reference")]
mod partition;
#[cfg(feature = "dist-cut0-reference")]
mod query;
#[cfg(feature = "dist-cut0-reference")]
mod rebalance;
#[cfg(feature = "dt1-ledger0-reference")]
mod recovery;
#[cfg(feature = "dt1-ledger0-reference")]
mod routing;
#[cfg(feature = "dt1-ledger0-reference")]
mod shard;
#[cfg(feature = "dt1-ledger0-reference")]
mod transaction;
#[cfg(feature = "dt1-ledger0-reference")]
pub use consensus::*;
#[cfg(feature = "dt1-ledger0-reference")]
pub use coordinator::*;
#[cfg(any(feature = "dt1-ledger0-reference", feature = "dist-cut0-reference"))]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "dt1-ledger0-reference")]
pub use partition::*;
#[cfg(feature = "dist-cut0-reference")]
pub use query::*;
#[cfg(feature = "dist-cut0-reference")]
pub use rebalance::*;
#[cfg(feature = "dt1-ledger0-reference")]
pub use recovery::*;
#[cfg(feature = "dt1-ledger0-reference")]
pub use routing::*;
#[cfg(any(feature = "dt1-ledger0-reference", feature = "dist-cut0-reference"))]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(any(feature = "dt1-ledger0-reference", feature = "dist-cut0-reference"))]
use samueldb_resource::RequestGrant;
#[cfg(feature = "dt1-ledger0-reference")]
pub use shard::*;
#[cfg(feature = "dt1-ledger0-reference")]
pub use transaction::*;
#[cfg(any(feature = "dt1-ledger0-reference", feature = "dist-cut0-reference"))]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(any(feature = "dt1-ledger0-reference", feature = "dist-cut0-reference"))]
fn step(g: &mut RequestGrant<'_>, s: &AtomicBool) -> Result<()> {
    if s.load(Ordering::Acquire) {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    g.consume_work(1)
}
#[cfg(all(
    test,
    feature = "dist-cut0-reference",
    not(feature = "dt1-ledger0-reference")
))]
#[path = "../../../tests/integration/distributed_consistency.rs"]
mod distributed_consistency;
#[cfg(all(
    test,
    feature = "dt1-ledger0-reference",
    not(feature = "dist-cut0-reference")
))]
#[path = "../../../tests/fault/distributed_prepared_recovery.rs"]
mod distributed_prepared_recovery;
