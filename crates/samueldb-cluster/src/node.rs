//! Exact synthetic membership node identity, not an address-derived voter.
use crate::{step, Binding};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NodeKey {
    pub id: [u8; 16],
    pub incarnation: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Peer {
    pub binding: Binding,
    pub key: NodeKey,
    pub endpoint: [u8; 16],
    pub observer: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerComparison {
    Same,
    Replacement,
    NotComparable,
}
pub fn compare_peer(
    expected: Peer,
    observed: Peer,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<PeerComparison> {
    step(g, stop)?;
    let result = if expected.binding != observed.binding {
        PeerComparison::NotComparable
    } else if expected.endpoint == observed.endpoint && expected.key != observed.key {
        PeerComparison::Replacement
    } else if expected == observed {
        PeerComparison::Same
    } else {
        PeerComparison::NotComparable
    };
    step(g, stop)?;
    Ok(result)
}
