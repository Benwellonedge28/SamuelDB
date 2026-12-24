//! Exact distinct directed graph-scoped edges; no endpoint remapping.
use super::{check, valid_id, Fixture, Id, Scope};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub scope: Scope,
    pub id: Id,
    pub kind: Id,
    pub from: Id,
    pub to: Id,
}
pub(super) fn validate<'a>(
    f: &Fixture<'_, 'a>,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    for (i, k) in f.edge_kinds.iter().enumerate() {
        check(cancel, g)?;
        if !valid_id(*k) {
            return Err(crate::invalid());
        }
        for old in &f.edge_kinds[..i] {
            check(cancel, g)?;
            if old == k {
                return Err(crate::invalid());
            }
        }
    }
    for (i, e) in f.edges.iter().enumerate() {
        check(cancel, g)?;
        if e.scope != f.scope
            || !valid_id(e.id)
            || !f.node(e.from, g, cancel)?
            || !f.node(e.to, g, cancel)?
        {
            return Err(crate::invalid());
        }
        let mut kind = false;
        for k in f.edge_kinds {
            check(cancel, g)?;
            kind |= *k == e.kind;
        }
        if !kind {
            return Err(crate::invalid());
        }
        for old in &f.edges[..i] {
            check(cancel, g)?;
            if old.id == e.id {
                return Err(crate::invalid());
            }
        }
    }
    Ok(())
}
