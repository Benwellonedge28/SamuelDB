//! Exact complete same group/epoch fixture topology comparison.
use crate::{membership, step, NodeKey};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
pub struct Topology<'a> {
    pub group: [u8; 16],
    pub epoch: u64,
    pub complete: bool,
    pub nodes: &'a [NodeKey],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopologyComparison {
    Equal,
    Different,
    NotComparable,
}
pub fn compare_topology(
    a: Topology<'_>,
    b: Topology<'_>,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<TopologyComparison> {
    step(g, stop)?;
    if !a.complete || !b.complete || a.group != b.group || a.epoch != b.epoch {
        return Ok(TopologyComparison::NotComparable);
    }
    let x = membership::validate(a.nodes, g, stop)?;
    let y = membership::validate(b.nodes, g, stop)?;
    let mut same = x == y;
    for (a, b) in a.nodes.iter().zip(b.nodes) {
        step(g, stop)?;
        same &= a == b;
    }
    step(g, stop)?;
    Ok(if same {
        TopologyComparison::Equal
    } else {
        TopologyComparison::Different
    })
}
