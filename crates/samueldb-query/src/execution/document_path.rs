//! Complete synthetic typed documents, exact Model route and explicit presence.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::document::{
    resolve, validate_path_route, Document, DocumentBasis, PathPermission, PathStep, PathUse,
};
use samueldb_numeric::{integer_cmp, BigInt};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::{
    CheckedText, DocDescriptor, DocKind, DocState, Presence, TypeDescriptor, Value,
};
pub struct Row<'v, 'a> {
    pub key: &'v BigInt<'a>,
    pub document: &'v Document<'v, 'a>,
}
pub struct Projection<'v, 'a> {
    pub alias: &'v CheckedText<'a>,
    pub route: &'v [PathStep<'v, 'a>],
}
pub enum Test<'v, 'a> {
    Eq(&'v Value<'a>),
    IsNull(bool),
    IsMissing(bool),
}
pub struct Filter<'v, 'a> {
    pub route: &'v [PathStep<'v, 'a>],
    pub test: Test<'v, 'a>,
}
pub struct Cell<'a> {
    pub alias: CheckedText<'a>,
    pub value: Presence<Value<'a>>,
}
pub struct ResultRows<'a>(ChargedBuffer<'a, Vec<ChargedBuffer<'a, Vec<Cell<'a>>>>>);
impl ResultRows<'_> {
    pub fn rows(&self) -> &[ChargedBuffer<'_, Vec<Cell<'_>>>] {
        self.0.as_slice()
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut r = Ok(());
        while let Some(mut row) = self.0.swap_remove_owned(0) {
            while let Some(c) = row.swap_remove_owned(0) {
                r = r.and(c.alias.release_checked());
                if let Presence::Present(v) = c.value {
                    r = r.and(v.release_checked())
                }
            }
            r = r.and(row.release_checked())
        }
        r.and(self.0.release_checked())
    }
}
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn check(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
fn scalar<'v, 'a>(p: Presence<samueldb_types::DocView<'v, 'a>>) -> Result<Presence<&'v Value<'a>>> {
    Ok(match p {
        Presence::Missing => Presence::Missing,
        Presence::Null => Presence::Null,
        Presence::Present(v) => match v.state() {
            DocState::Scalar(v) => Presence::Present(v),
            DocState::Null => Presence::Null,
            _ => return Err(invalid()),
        },
    })
}
#[allow(clippy::too_many_arguments)]
pub fn read<'a>(
    basis: DocumentBasis,
    descriptor: &DocDescriptor<'a>,
    index_type: TypeDescriptor,
    rows: &[Row<'_, 'a>],
    expected: &[&BigInt<'a>],
    project: &[Projection<'_, 'a>],
    filter: Option<Filter<'_, 'a>>,
    permissions: &[PathPermission<'_, 'a>],
    cap: usize,
    allowed: bool,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ResultRows<'a>> {
    check(g, c)?;
    if !allowed || rows.len() != expected.len() || project.is_empty() {
        return Err(invalid());
    }
    for (i, p) in project.iter().enumerate() {
        check(g, c)?;
        if p.alias.as_bytes().is_empty() || !p.alias.same_ledger(g) {
            return Err(invalid());
        }
        for a in &project[..i] {
            g.consume_work(
                u64::try_from(a.alias.as_bytes().len().min(p.alias.as_bytes().len()))
                    .map_err(|_| invalid())?,
            )?;
            if a.alias.as_bytes() == p.alias.as_bytes() {
                return Err(invalid());
            }
        }
    }
    let bind = |b, g: &mut RequestGrant<'a>| -> Result<()> {
        for p in project {
            let leaf = validate_path_route(
                b,
                descriptor,
                p.route,
                permissions,
                index_type,
                PathUse::Read,
                g,
                c,
            )?;
            if leaf.kind() != DocKind::Scalar {
                return Err(invalid());
            }
        }
        if let Some(f) = &filter {
            let d = validate_path_route(
                b,
                descriptor,
                f.route,
                permissions,
                index_type,
                PathUse::Read,
                g,
                c,
            )?;
            if d.kind() != DocKind::Scalar {
                return Err(invalid());
            }
            if let Test::Eq(v) = f.test {
                if !v.same_ledger(g) {
                    return Err(invalid());
                }
                d.validate_scalar_replacement(v, g)?;
            }
        }
        Ok(())
    };
    if rows.is_empty() {
        bind(basis, g)?
    }
    for (i, r) in rows.iter().enumerate() {
        check(g, c)?;
        let b = r.document.basis();
        if b.scope != basis.scope
            || b.descriptor != basis.descriptor
            || b.descriptor_version != basis.descriptor_version
            || !core::ptr::eq(descriptor, r.document.descriptor())
            || !r.key.same_ledger(g)
            || !expected[i].same_ledger(g)
            || !integer_cmp(r.key, expected[i], g)?.is_eq()
            || i > 0 && !integer_cmp(rows[i - 1].key, r.key, g)?.is_lt()
        {
            return Err(invalid());
        }
        bind(b, g)?;
    }
    let mut out = ResultRows(
        g.try_retained_vector(u64::try_from(cap.min(rows.len())).map_err(|_| invalid())?)?,
    );
    for r in rows {
        if out.rows().len() == cap {
            break;
        }
        check(g, c)?;
        if let Some(f) = &filter {
            let p = scalar(resolve(r.document, f.route, permissions, index_type, g, c)?)?;
            let matched = match f.test {
                Test::IsNull(not) => p.is_null() != not,
                Test::IsMissing(not) => p.is_missing() != not,
                Test::Eq(t) => {
                    if let Presence::Present(v) = p {
                        let ty = v.declared_type().ok_or_else(invalid)?;
                        crate::expression::compare(ty, crate::expression::CompareOp::Eq, v, t, g)?
                            == crate::expression::Truth::True
                    } else {
                        false
                    }
                }
            };
            if !matched {
                continue;
            }
        }
        let mut row =
            g.try_retained_vector(u64::try_from(project.len()).map_err(|_| invalid())?)?;
        for p in project {
            check(g, c)?;
            let value = match scalar(resolve(r.document, p.route, permissions, index_type, g, c)?)?
            {
                Presence::Null => Presence::Null,
                Presence::Missing => Presence::Missing,
                Presence::Present(v) => Presence::Present(v.copy_charged(g)?),
            };
            row.try_push_owned(Cell {
                alias: p.alias.copy_charged(g)?,
                value,
            })
            .map_err(|_| invalid())?;
        }
        out.0.try_push_owned(row).map_err(|_| invalid())?;
    }
    check(g, c)?;
    Ok(out)
}
