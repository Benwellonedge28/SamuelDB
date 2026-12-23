//! Independent synthetic cluster reference cells, never live authority.
#![forbid(unsafe_code)]
#[cfg(all(feature = "joint-count0-reference", feature = "place-fix0-reference"))]
compile_error!("select one cluster reference cell");
#[cfg(feature = "place-fix0-reference")]
mod discovery;
#[cfg(feature = "place-fix0-reference")]
mod health;
#[cfg(feature = "joint-count0-reference")]
mod membership;
#[cfg(feature = "joint-count0-reference")]
mod node;
#[cfg(feature = "place-fix0-reference")]
mod placement;
#[cfg(feature = "place-fix0-reference")]
mod rebalancing;
#[cfg(feature = "joint-count0-reference")]
mod topology;
#[cfg(any(feature = "place-fix0-reference", feature = "joint-count0-reference"))]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "place-fix0-reference")]
pub use discovery::{compare_discovery, Descriptor, Discovery, Identity, Role};
#[cfg(feature = "place-fix0-reference")]
pub use health::{classify_health, Health, HealthFact};
#[cfg(feature = "joint-count0-reference")]
pub use membership::{joint_count, Binding, Counts, Vote};
#[cfg(feature = "joint-count0-reference")]
pub use node::{compare_peer, NodeKey, Peer, PeerComparison};
#[cfg(feature = "place-fix0-reference")]
pub use placement::{propose, Placement, Policy};
#[cfg(feature = "place-fix0-reference")]
pub use rebalancing::{reconcile_move, Move, MoveState, Stage, Terminal};
#[cfg(any(feature = "place-fix0-reference", feature = "joint-count0-reference"))]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(any(feature = "place-fix0-reference", feature = "joint-count0-reference"))]
use samueldb_resource::RequestGrant;
#[cfg(feature = "joint-count0-reference")]
pub use topology::{compare_topology, Topology, TopologyComparison};
#[cfg(any(feature = "place-fix0-reference", feature = "joint-count0-reference"))]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(any(feature = "place-fix0-reference", feature = "joint-count0-reference"))]
fn step(g: &mut RequestGrant<'_>, stop: &AtomicBool) -> Result<()> {
    if stop.load(Ordering::Acquire) {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    g.consume_work(1)
}

#[cfg(all(test, feature = "joint-count0-reference"))]
#[path = "../../../tests/fault/network_partition.rs"]
mod network_partition;
