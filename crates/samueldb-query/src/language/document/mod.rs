//! Bind inert literal paths to exact typed owner routes, preserving member/index distinction.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_language_api::{
    DocumentExtra, DocumentPath, DocumentRead, PathStepKind, Source, SourceBound,
};
use samueldb_model::document::{
    validate_path_route, DocumentBasis, PathPermission, PathStep, PathUse,
};
use samueldb_numeric::{integer_cmp, parse_integer, Sign};
use samueldb_resource::RequestGrant;
use samueldb_types::{DocDescriptor, DocKind, TypeDescriptor, Value};
fn bad() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn member_matches(raw: &str, expected: &[u8], g: &mut RequestGrant<'_>) -> Result<bool> {
    // SDL uses doubled delimiters. Compare decoded bytes directly, no competing parser or buffer.
    let bytes = raw.as_bytes();
    if bytes.len() < 2 || !matches!(bytes[0], b'"' | b'\'') || bytes.last() != Some(&bytes[0]) {
        return Ok(false);
    }
    let mut i = 1;
    let mut j = 0;
    while i < bytes.len() - 1 {
        g.consume_work(1)?;
        if expected.get(j) != Some(&bytes[i]) {
            return Ok(false);
        }
        if bytes[i] == bytes[0] {
            i += 1;
            if i >= bytes.len() - 1 || bytes[i] != bytes[0] {
                return Ok(false);
            }
        }
        i += 1;
        j += 1;
    }
    Ok(j == expected.len())
}
#[allow(clippy::too_many_arguments)]
pub fn bind_route<'a>(
    source: Source<'_>,
    shape: DocumentRead<'_>,
    path: DocumentPath<'_>,
    extra: &[DocumentExtra<'_>],
    collection: &str,
    root: &str,
    route: &[PathStep<'_, 'a>],
    basis: DocumentBasis,
    descriptor: &DocDescriptor<'a>,
    permissions: &[PathPermission<'_, 'a>],
    index_type: TypeDescriptor,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    if !shape.source_matches(source)
        || !path.source_matches(source)
        || shape.collection.quoted
        || shape.root.quoted
        || path.root.quoted
        || shape.collection.span.raw() != collection
        || shape.root.span.raw() != root
        || path.root.span.raw() != root
        || path.count != route.len()
    {
        return Err(bad());
    }
    let steps = extra
        .get(path.first..path.first.checked_add(path.count).ok_or_else(bad)?)
        .ok_or_else(bad)?;
    for (s, r) in steps.iter().zip(route) {
        g.consume_work(1)?;
        let DocumentExtra::Step(s) = s else {
            return Err(bad());
        };
        if !s.span.source_matches(source) {
            return Err(bad());
        }
        match (s.kind, r) {
            (PathStepKind::Member, PathStep::Member(text))
                if text.same_ledger(g) && member_matches(s.span.raw(), text.as_bytes(), g)? => {}
            (PathStepKind::Index, PathStep::Index(Value::Integer(n)))
                if n.same_ledger(g) && n.sign() != Sign::Negative =>
            {
                let raw = s.span.raw().as_bytes();
                if raw.is_empty() || !raw.iter().all(u8::is_ascii_digit) {
                    return Err(bad());
                }
                let parsed = parse_integer(raw, g)?;
                let equal = integer_cmp(&parsed, n, g)?.is_eq();
                parsed.release_checked()?;
                if !equal {
                    return Err(bad());
                }
            }
            _ => return Err(bad()),
        }
    }
    if validate_path_route(
        basis,
        descriptor,
        route,
        permissions,
        index_type,
        PathUse::Read,
        g,
        c,
    )?
    .kind()
        != DocKind::Scalar
    {
        return Err(bad());
    }
    Ok(())
}
