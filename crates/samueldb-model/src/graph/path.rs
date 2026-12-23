//! Exact directed simple-path validation and charged identity sequence.
use super::{check, units, Fixture, Id};
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
pub struct Path<'a> {
    nodes: ChargedBuffer<'a, Vec<Id>>,
    edges: ChargedBuffer<'a, Vec<Id>>,
}
impl<'a> Path<'a> {
    pub fn nodes(&self) -> &[Id] {
        self.nodes.as_slice()
    }
    pub fn edges(&self) -> &[Id] {
        self.edges.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.nodes
            .release_checked()
            .and(self.edges.release_checked())
    }
}
pub(super) fn copy<'a>(
    nodes: &[Id],
    edges: &[Id],
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<Path<'a>> {
    let mut n = g.try_retained_vector(units(nodes.len())?)?;
    let mut e = match g.try_retained_vector(units(edges.len())?) {
        Ok(v) => v,
        Err(err) => {
            n.release_checked()?;
            return Err(err);
        }
    };
    let result = (|| -> Result<()> {
        for v in nodes {
            check(cancel, g)?;
            n.try_push(*v)?;
        }
        for v in edges {
            check(cancel, g)?;
            e.try_push(*v)?;
        }
        check(cancel, g)
    })();
    match result {
        Ok(()) => Ok(Path { nodes: n, edges: e }),
        Err(err) => {
            n.release_checked().and(e.release_checked())?;
            Err(err)
        }
    }
}
pub fn validate_path<'a>(
    f: &Fixture<'_, 'a>,
    start: Id,
    edge_ids: &[Id],
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<Path<'a>> {
    f.validate(g, cancel)?;
    if !f.node(start, g, cancel)? {
        return Err(crate::invalid());
    }
    g.check_input_bytes(super::extent::<Id>(edge_ids.len())?)?;
    let mut nodes = g.try_retained_vector(
        units(edge_ids.len())?
            .checked_add(1)
            .ok_or_else(crate::exhausted)?,
    )?;
    let result = (|| -> Result<Path<'a>> {
        nodes.try_push(start)?;
        let mut at = start;
        for id in edge_ids {
            check(cancel, g)?;
            let e = f.edge(*id, g, cancel)?;
            if e.from != at {
                return Err(crate::invalid());
            }
            for seen in nodes.as_slice() {
                check(cancel, g)?;
                if *seen == e.to {
                    return Err(crate::invalid());
                }
            }
            nodes.try_push(e.to)?;
            at = e.to;
        }
        copy(nodes.as_slice(), edge_ids, g, cancel)
    })();
    let dispose = nodes.release_checked();
    match result {
        Ok(p) => {
            if let Err(e) = dispose.and_then(|()| check(cancel, g)) {
                p.release_checked()?;
                return Err(e);
            }
            Ok(p)
        }
        Err(e) => {
            dispose?;
            Err(e)
        }
    }
}
