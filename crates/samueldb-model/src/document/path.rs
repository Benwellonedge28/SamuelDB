//! Prebind complete descriptor route and exact prefix permissions before data reads.
use super::fixture::{check, Document, DocumentBasis};
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{
    compare_keys, CheckedText, DocDescView, DocDescriptor, DocKind, DocState, DocView, Presence,
    TypeDescriptor, Value,
};
#[derive(Clone, Copy)]
pub enum PathStep<'v, 'a> {
    Member(&'v CheckedText<'a>),
    Index(&'v Value<'a>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathUse {
    Read,
    Set,
}
pub struct PathPermission<'v, 'a> {
    pub basis: DocumentBasis,
    pub use_kind: PathUse,
    pub allowed_prefix: &'v [PathStep<'v, 'a>],
}
fn same<'a>(
    a: PathStep<'_, 'a>,
    b: PathStep<'_, 'a>,
    index_type: TypeDescriptor,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<bool> {
    check(g, c)?;
    match (a, b) {
        (PathStep::Member(x), PathStep::Member(y)) => {
            if !x.same_ledger(g) || !y.same_ledger(g) {
                return Err(crate::denied());
            }
            g.consume_work(
                u64::try_from(x.as_bytes().len().min(y.as_bytes().len()))
                    .map_err(|_| crate::exhausted())?,
            )?;
            Ok(x.as_bytes() == y.as_bytes())
        }
        (PathStep::Index(x), PathStep::Index(y)) => {
            if !x.same_ledger(g) || !y.same_ledger(g) {
                return Err(crate::denied());
            }
            Ok(compare_keys(index_type, x, y, g)?.is_eq())
        }
        _ => Ok(false),
    }
}
/// Check complete declared path and exact fixture permission before reading any tree; also used for empty declared input.
#[allow(clippy::too_many_arguments)] // Exact owner basis, descriptor, route, permission and custody remain distinct.
pub fn validate_path_route<'v, 'a>(
    basis: DocumentBasis,
    descriptor: &'v DocDescriptor<'a>,
    route: &[PathStep<'_, 'a>],
    permissions: &[PathPermission<'_, 'a>],
    index_type: TypeDescriptor,
    use_kind: PathUse,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<DocDescView<'v, 'a>> {
    check(g, c)?;
    if !descriptor.same_ledger(g)
        || [basis.scope, basis.identity, basis.descriptor].contains(&[0; 16])
        || index_type.declared() != samueldb_types::DeclaredType::Integer
        || index_type.role() != samueldb_types::TypeRole::Key
        || index_type.context() != descriptor.context()
    {
        return Err(crate::invalid());
    }
    // Exact prefix-use permission checked even if the actual ancestor is missing.
    for n in 0..=route.len() {
        check(g, c)?;
        let mut allowed = false;
        for p in permissions {
            check(g, c)?;
            if p.basis != basis || p.use_kind != use_kind || p.allowed_prefix.len() != n {
                continue;
            }
            let mut equal = true;
            for (a, b) in route[..n].iter().zip(p.allowed_prefix) {
                if !same(*a, *b, index_type, g, c)? {
                    equal = false;
                    break;
                }
            }
            allowed |= equal;
        }
        if !allowed {
            return Err(crate::denied());
        }
    }
    let mut d = descriptor.root();
    for step in route {
        check(g, c)?;
        d = match step {
            PathStep::Member(name) if d.kind() == DocKind::Object => {
                d.member_decl(name, g)?.ok_or_else(crate::invalid)?.child
            }
            PathStep::Index(Value::Integer(i)) if d.kind() == DocKind::Seq => d.index_decl(i, g)?,
            _ => return Err(crate::invalid()),
        }
    }
    check(g, c)?;
    Ok(d)
}
pub(super) fn resolve_for<'v, 'a>(
    doc: &Document<'v, 'a>,
    route: &[PathStep<'_, 'a>],
    permissions: &[PathPermission<'_, 'a>],
    index_type: TypeDescriptor,
    use_kind: PathUse,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Presence<DocView<'v, 'a>>> {
    check(g, c)?;
    if !doc.value().same_ledger(g) {
        return Err(crate::denied());
    }
    validate_path_route(
        doc.basis(),
        doc.descriptor(),
        route,
        permissions,
        index_type,
        use_kind,
        g,
        c,
    )?;
    let mut actual = Presence::Present(doc.value().root());
    for step in route {
        check(g, c)?;
        actual = match actual {
            Presence::Missing | Presence::Null => Presence::Missing,
            Presence::Present(v) if matches!(v.state(), DocState::Null) => Presence::Missing,
            Presence::Present(v) => match step {
                PathStep::Member(name) => v.member(name, g)?,
                PathStep::Index(Value::Integer(i)) => v.seq_index(i, g)?,
                _ => return Err(crate::invalid()),
            },
        };
    }
    check(g, c)?;
    Ok(actual)
}
pub fn resolve<'v, 'a>(
    doc: &Document<'v, 'a>,
    route: &[PathStep<'_, 'a>],
    permissions: &[PathPermission<'_, 'a>],
    index_type: TypeDescriptor,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Presence<DocView<'v, 'a>>> {
    match resolve_for(doc, route, permissions, index_type, PathUse::Read, g, c)? {
        Presence::Present(v) if matches!(v.state(), DocState::Null) => Ok(Presence::Null),
        other => Ok(other),
    }
}
