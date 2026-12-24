//! MODEL-GRAPH1-path-pure. Immutable fully supplied directed fixture only.
//! No provider, graph mutation, authorization or authoritative completeness.
mod edge;
mod node;
mod path;
mod traversal;
pub use edge::Edge;
pub use node::{Kind, Node};
pub use path::{validate_path, Path};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
pub use traversal::{enumerate, Paths};
pub type Id = [u8; 16];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub graph: Id,
    pub provenance: Id,
    pub generation: u64,
}
pub struct Fixture<'v, 'a> {
    pub scope: Scope,
    pub kinds: &'v [Kind<'v>],
    pub edge_kinds: &'v [Id],
    pub nodes: &'v [Node<'v, 'a>],
    pub edges: &'v [Edge],
}
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| crate::exhausted())
}
fn extent<T>(n: usize) -> Result<u64> {
    units(n)?
        .checked_mul(units(core::mem::size_of::<T>())?)
        .ok_or_else(crate::exhausted)
}
fn valid_id(id: Id) -> bool {
    id != [0; 16]
}
fn check(cancel: &core::sync::atomic::AtomicBool, g: &mut RequestGrant<'_>) -> Result<()> {
    if cancel.load(core::sync::atomic::Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
impl<'v, 'a> Fixture<'v, 'a> {
    pub fn validate(
        &self,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<()> {
        check(cancel, g)?;
        if !valid_id(self.scope.graph) || !valid_id(self.scope.provenance) {
            return Err(crate::invalid());
        }
        let bytes = [
            extent::<Kind<'_>>(self.kinds.len())?,
            extent::<Id>(self.edge_kinds.len())?,
            extent::<Node<'_, '_>>(self.nodes.len())?,
            extent::<Edge>(self.edges.len())?,
        ]
        .into_iter()
        .try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(crate::exhausted))?;
        g.check_input_bytes(bytes)?;
        node::validate(self, g, cancel)?;
        edge::validate(self, g, cancel)?;
        check(cancel, g)
    }
    fn node(
        &self,
        id: Id,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<bool> {
        for n in self.nodes {
            check(cancel, g)?;
            if n.id == id {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn edge(
        &self,
        id: Id,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<&Edge> {
        for e in self.edges {
            check(cancel, g)?;
            if e.id == id {
                return Ok(e);
            }
        }
        Err(crate::invalid())
    }
}
