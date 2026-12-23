//! Exact graph-scoped node identity and ordered complete scalar properties.
use super::{check, extent, valid_id, Fixture, Id, Scope};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_value, TypeDescriptor, Value};
pub struct Kind<'v> {
    pub id: Id,
    pub fields: &'v [TypeDescriptor],
}
pub struct Node<'v, 'a> {
    pub scope: Scope,
    pub id: Id,
    pub kind: Id,
    pub properties: &'v [Value<'a>],
}
pub(super) fn validate<'a>(
    f: &Fixture<'_, 'a>,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    for (i, k) in f.kinds.iter().enumerate() {
        check(cancel, g)?;
        if !valid_id(k.id) {
            return Err(crate::invalid());
        }
        g.check_input_bytes(extent::<TypeDescriptor>(k.fields.len())?)?;
        for prior in &f.kinds[..i] {
            check(cancel, g)?;
            if prior.id == k.id {
                return Err(crate::invalid());
            }
        }
    }
    for (i, n) in f.nodes.iter().enumerate() {
        check(cancel, g)?;
        if n.scope != f.scope || !valid_id(n.id) {
            return Err(crate::invalid());
        }
        for prior in &f.nodes[..i] {
            check(cancel, g)?;
            if prior.id == n.id {
                return Err(crate::invalid());
            }
        }
        let mut kind = None;
        for k in f.kinds {
            check(cancel, g)?;
            if k.id == n.kind {
                kind = Some(k);
                break;
            }
        }
        let kind = kind.ok_or_else(crate::invalid)?;
        if kind.fields.len() != n.properties.len() {
            return Err(crate::invalid());
        }
        g.check_input_bytes(extent::<Value<'_>>(n.properties.len())?)?;
        for (d, v) in kind.fields.iter().zip(n.properties) {
            check(cancel, g)?;
            if !v.same_ledger(g) {
                return Err(crate::denied());
            }
            validate_value(*d, v)?;
        }
    }
    Ok(())
}
