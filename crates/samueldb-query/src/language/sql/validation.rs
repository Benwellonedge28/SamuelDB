//! Owner-lent one-relation SQL binding, followed by existing typed Q0
//! validation. Never resolves parsed FROM through Catalog or authorizes data.
use super::{Atom, AtomKind, Identifier};
#[cfg(feature = "sql0-q0")]
use super::{ExprKind, ParsedSql, Projection, Span};
use crate::validation::language_values::{coefficient, decimal, text_literal};
use crate::{expression::invalid, parameter::count};
#[cfg(feature = "sql0-q0")]
use crate::{
    expression::{Operand, Predicate},
    parameter::{Argument, Domain},
    profile::Q0Intent,
    statement::Statement,
};
use samueldb_error::Result;
#[cfg(feature = "sql0-q0")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase};
#[cfg(feature = "sql0-q0")]
use samueldb_model::ModelDescriptor;
#[cfg(feature = "sql0-q0")]
use samueldb_resource::ChargedBuffer;
use samueldb_resource::RequestGrant;
use samueldb_types::Value;
#[cfg(feature = "sql0-q0")]
use samueldb_types::{DeclaredType, RecordLayout};

#[cfg(feature = "sql0-q0")]
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
#[cfg(feature = "sql0-q0")]
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}

// All backing is charged to the original attempt. Only inert IDs are retained,
// never descriptor references, field names or executable authority.
#[cfg(feature = "sql0-q0")]
pub(crate) struct ResolvedNames<'a> {
    pub(crate) projection: ChargedBuffer<'a, Vec<[u8; 16]>>,
    pub(crate) predicate: ChargedBuffer<'a, Vec<[u8; 16]>>,
    named: ChargedBuffer<'a, Vec<(Identifier, [u8; 16])>>,
}

#[cfg(feature = "sql0-q0")]
fn atoms(kind: ExprKind) -> [Option<Atom>; 2] {
    match kind {
        ExprKind::Bool(a) | ExprKind::IsNull(a, _) => [Some(a), None],
        ExprKind::Compare(_, a, b) => [Some(a), Some(b)],
        _ => [None, None],
    }
}

// Quoted identifiers are exact UTF-8 bytes with doubled delimiter escape.
// Unquoted identifiers fold only ASCII. The syntax owner already validated.
pub(crate) fn name_matches(
    ident: Identifier,
    source: &str,
    name: &[u8],
    grant: &mut RequestGrant<'_>,
) -> Result<bool> {
    let raw = ident.span.raw(source).ok_or_else(invalid)?.as_bytes();
    grant.consume_work(count(raw.len())?)?;
    grant.consume_work(count(name.len())?)?;
    if !ident.quoted {
        return Ok(raw.len() == name.len()
            && raw
                .iter()
                .zip(name)
                .all(|(a, b)| a.to_ascii_lowercase() == *b));
    }
    let raw = raw
        .get(1..raw.len().checked_sub(1).ok_or_else(invalid)?)
        .ok_or_else(invalid)?;
    let mut bytes = raw.iter().copied();
    let mut target = name.iter().copied();
    let mut same = true;
    while let Some(b) = bytes.next() {
        if b == b'"' && bytes.next() != Some(b'"') {
            return Err(invalid());
        }
        same &= target.next() == Some(b);
    }
    Ok(same && target.next().is_none())
}

// Compare normalized syntactic spelling (not resolved metadata) for the
// predicate inventory. Therefore absent versus hidden field IDs do not
// affect deduplication, extent, order or budget consumption.
fn spelling<'s>(ident: Identifier, source: &'s str) -> Result<impl Iterator<Item = u8> + 's> {
    let bytes = ident.span.raw(source).ok_or_else(invalid)?.as_bytes();
    let inner = if ident.quoted {
        bytes
            .get(1..bytes.len().checked_sub(1).ok_or_else(invalid)?)
            .ok_or_else(invalid)?
    } else {
        bytes
    };
    let mut iter = inner.iter().copied();
    Ok(core::iter::from_fn(move || {
        let b = iter.next()?;
        if ident.quoted {
            if b == b'"' {
                let _ = iter.next();
            }
            Some(b)
        } else {
            Some(b.to_ascii_lowercase())
        }
    }))
}
pub(crate) fn same_spelling(
    a: Identifier,
    b: Identifier,
    text: &str,
    g: &mut RequestGrant<'_>,
) -> Result<bool> {
    g.consume_work(count(
        a.span.end.checked_sub(a.span.start).ok_or_else(invalid)?,
    )?)?;
    g.consume_work(count(
        b.span.end.checked_sub(b.span.start).ok_or_else(invalid)?,
    )?)?;
    Ok(spelling(a, text)?.eq(spelling(b, text)?))
}

#[cfg(feature = "sql0-q0")]
impl<'a> ResolvedNames<'a> {
    pub(crate) fn bind(
        parsed: &ParsedSql<'_, 'a>,
        expected: [u8; 16],
        descriptor: &ModelDescriptor<'_, '_, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        parsed.eligible_q0().map_err(G1vError::from)?;
        if !parsed.same_ledger(grant) || descriptor.view().id().bytes() != expected {
            return Err(denied());
        }
        grant.check_input_bytes(count(parsed.source().len())?)?;
        let layout = descriptor.relation().ok_or_else(denied)?.layout();
        if !name_matches(
            parsed.relation(),
            parsed.source(),
            descriptor.view().name_bytes(),
            grant,
        )? {
            return Err(denied());
        }
        let resolve = |ident: Identifier, g: &mut RequestGrant<'a>| -> Result<[u8; 16]> {
            let mut found = None;
            for (idx, field) in layout.fields().iter().enumerate() {
                g.consume_work(1)?;
                let name = descriptor.view().field_name(idx).ok_or_else(denied)?;
                if name_matches(ident, parsed.source(), name, g)?
                    && found.replace(field.field_id()).is_some()
                {
                    return Err(denied());
                }
            }
            // Reserved non-field sentinel preserves exact complete name-use
            // inventory even when a name does not exist. Security refuses
            // this the same way as an ungranted existing field.
            Ok(found.unwrap_or([0; 16]))
        };
        let Projection::Names(names) = parsed.projection() else {
            return Err(invalid());
        };
        let max = count(parsed.predicates().len())?
            .checked_mul(2)
            .ok_or_else(exhausted)?;
        let mut projection = grant.try_retained_vector(count(names.len())?)?;
        let mut predicate = match grant.try_retained_vector(max) {
            Ok(v) => v,
            Err(e) => return projection.release_checked().and(Err(e)),
        };
        let mut named = match grant.try_retained_vector(max) {
            Ok(v) => v,
            Err(e) => {
                return projection
                    .release_checked()
                    .and(predicate.release_checked())
                    .and(Err(e))
            }
        };
        let result = (|| {
            for n in names {
                projection.try_push(resolve(*n, grant)?)?;
            }
            for expr in parsed.predicates() {
                grant.consume_work(1)?;
                for atom in atoms(expr.kind).into_iter().flatten() {
                    if let AtomKind::Identifier(n) = atom.kind {
                        let id = resolve(n, grant)?;
                        let mut seen = false;
                        for (prior, _) in named.as_slice() {
                            grant.consume_work(1)?;
                            seen |= same_spelling(*prior, n, parsed.source(), grant)?;
                        }
                        named.try_push((n, id))?;
                        if !seen {
                            predicate.try_push(id)?;
                        }
                    }
                }
            }
            Ok(())
        })();
        let out = Self {
            projection,
            predicate,
            named,
        };
        if let Err(e) = result {
            out.release_checked()?;
            return Err(e);
        }
        // Deliberately no duplicate projection or scalar/context validation
        // here: Security must authorize all complete known roles first.
        Ok(out)
    }
    pub(crate) fn release_checked(self) -> Result<()> {
        self.projection
            .release_checked()
            .and(self.predicate.release_checked())
            .and(self.named.release_checked())
    }
    fn id(&self, span: Span, g: &mut RequestGrant<'_>) -> Result<[u8; 16]> {
        for (s, id) in self.named.as_slice() {
            g.consume_work(1)?;
            if s.span == span {
                return Ok(*id);
            }
        }
        Err(denied())
    }
}

pub(crate) fn slot(raw: &str, g: &mut RequestGrant<'_>) -> Result<u64> {
    let digits = raw.strip_prefix('$').ok_or_else(invalid)?;
    g.consume_work(count(digits.len())?)?;
    if digits.is_empty() || digits.starts_with('0') {
        return Err(invalid());
    }
    let mut n = 0u64;
    for byte in digits.bytes() {
        if !byte.is_ascii_digit() {
            return Err(invalid());
        }
        n = n
            .checked_mul(10)
            .and_then(|n| n.checked_add(u64::from(byte - b'0')))
            .ok_or_else(invalid)?;
    }
    Ok(n)
}

pub(crate) fn literal<'a>(atom: Atom, source: &str, g: &mut RequestGrant<'a>) -> Result<Value<'a>> {
    let raw = atom.span.raw(source).ok_or_else(invalid)?;
    Ok(match atom.kind {
        AtomKind::True => Value::Boolean(true),
        AtomKind::False => Value::Boolean(false),
        AtomKind::Null => Value::Null,
        AtomKind::Integer => Value::Integer(coefficient(raw, g)?),
        AtomKind::Decimal => Value::Decimal(decimal(raw, g)?),
        AtomKind::Text => Value::Text(text_literal(raw, b'\'', true, g)?),
        AtomKind::Parameter | AtomKind::Identifier(_) => return Err(invalid()),
        #[cfg(feature = "sqlj1-local")]
        AtomKind::Qualified(_) => return Err(invalid()),
    })
}

#[cfg(feature = "sql0-q0")]
struct LiteralSet<'a>(ChargedBuffer<'a, Vec<(Span, Value<'a>)>>);
#[cfg(feature = "sql0-q0")]
impl<'a> LiteralSet<'a> {
    fn build(parsed: &ParsedSql<'_, 'a>, g: &mut RequestGrant<'a>) -> Result<Self> {
        let max = count(parsed.predicates().len())?
            .checked_mul(2)
            .ok_or_else(exhausted)?;
        let mut this = Self(g.try_retained_vector(max)?);
        let result = (|| {
            for expr in parsed.predicates() {
                g.consume_work(1)?;
                for atom in atoms(expr.kind).into_iter().flatten() {
                    if matches!(atom.kind, AtomKind::Identifier(_) | AtomKind::Parameter) {
                        continue;
                    }
                    let v = literal(atom, parsed.source(), g)?;
                    if let Err((_, v)) = this.0.try_push_owned((atom.span, v)) {
                        v.release_checked()?;
                        return Err(exhausted());
                    }
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            this.release_checked()?;
            return Err(e);
        }
        Ok(this)
    }
    fn get(&self, span: Span, g: &mut RequestGrant<'a>) -> Result<&Value<'a>> {
        for (s, value) in self.0.as_slice() {
            g.consume_work(1)?;
            if *s == span {
                return Ok(value);
            }
        }
        Err(invalid())
    }
    fn release_checked(mut self) -> Result<()> {
        let mut state = Ok(());
        while let Some(i) = self.0.as_slice().len().checked_sub(1) {
            let (_, v) = self.0.swap_remove_owned(i).ok_or_else(invalid)?;
            state = state.and(v.release_checked());
        }
        state.and(self.0.release_checked())
    }
}

// A context is obtained only after the owner authorized all complete field
// roles. NULL has no intrinsic domain; comparison requires a typed counterpart.
#[cfg(feature = "sql0-q0")]
struct Binding<'b, 'v, 'a> {
    resolved: &'b ResolvedNames<'a>,
    literals: &'b LiteralSet<'a>,
    arguments: &'b [Argument<'v, 'a>],
    layout: &'b RecordLayout<'b, 'a, 'b>,
    source: &'b str,
}
#[cfg(feature = "sql0-q0")]
impl<'b, 'a> Binding<'b, '_, 'a> {
    fn domain(&self, atom: Atom, g: &mut RequestGrant<'a>) -> Result<Option<DeclaredType>> {
        Ok(match atom.kind {
            AtomKind::Identifier(_) => {
                let id = self.resolved.id(atom.span, g)?;
                let mut found = None;
                for field in self.layout.fields() {
                    g.consume_work(1)?;
                    if field.field_id() == id {
                        found = Some(field.declared());
                    }
                }
                Some(found.ok_or_else(denied)?)
            }
            AtomKind::Parameter => {
                let n = slot(atom.span.raw(self.source).ok_or_else(invalid)?, g)?;
                let i = usize::try_from(n.checked_sub(1).ok_or_else(invalid)?)
                    .map_err(|_| invalid())?;
                Some(self.arguments.get(i).ok_or_else(invalid)?.domain.declared)
            }
            _ => self.literals.get(atom.span, g)?.declared_type(),
        })
    }
    fn operand(
        &self,
        atom: Atom,
        expected: DeclaredType,
        g: &mut RequestGrant<'a>,
    ) -> Result<Operand<'b, 'a>> {
        Ok(match atom.kind {
            AtomKind::Identifier(_) => Operand::Field(self.resolved.id(atom.span, g)?),
            AtomKind::Parameter => {
                Operand::Parameter(slot(atom.span.raw(self.source).ok_or_else(invalid)?, g)?)
            }
            _ => {
                let value = self.literals.get(atom.span, g)?;
                Operand::Literal(
                    Domain {
                        declared: value.declared_type().unwrap_or(expected),
                        nullable: matches!(value, Value::Null),
                    },
                    value,
                )
            }
        })
    }
    fn node(&self, kind: ExprKind, g: &mut RequestGrant<'a>) -> Result<Predicate<'b, 'a>> {
        Ok(match kind {
            ExprKind::Bool(a) => Predicate::Bool(self.operand(a, DeclaredType::Boolean, g)?),
            ExprKind::IsNull(a, negate) => {
                Predicate::IsNull(self.operand(a, DeclaredType::Boolean, g)?, negate)
            }
            ExprKind::Compare(op, a, b) => {
                let left = self.domain(a, g)?;
                let right = self.domain(b, g)?;
                let chosen = left.or(right).ok_or_else(invalid)?;
                Predicate::Compare(op, self.operand(a, chosen, g)?, self.operand(b, chosen, g)?)
            }
            ExprKind::Not(a) => Predicate::Not(a),
            ExprKind::And(a, b) => Predicate::And(a, b),
            ExprKind::Or(a, b) => Predicate::Or(a, b),
        })
    }
}

/// Materialize a temporary typed request only after Security complete role
/// admission, and feed it to the single existing Q0 validator/evaluator.
/// No tuple/cardinality or provider operation is performed by this binder.
#[cfg(feature = "sql0-q0")]
pub(crate) fn with_typed<'a, R>(
    request: &Statement<'_, '_, 'a>,
    resolved: &ResolvedNames<'a>,
    layout: &RecordLayout<'_, 'a, '_>,
    grant: &mut RequestGrant<'a>,
    f: impl FnOnce(&Statement<'_, '_, 'a>, &mut RequestGrant<'a>) -> Result<R>,
    dispose: impl FnOnce(R) -> Result<()>,
) -> Result<R> {
    let parsed = request.sql.ok_or_else(invalid)?;
    let literals = LiteralSet::build(parsed, grant)?;
    let prepared = (|| {
        let mut domains = grant.try_retained_vector::<Domain>(count(request.arguments.len())?)?;
        let result: Result<_> = (|| {
            for arg in request.arguments {
                grant.consume_work(1)?;
                domains.try_push(arg.domain)?;
            }
            let binding = Binding {
                resolved,
                literals: &literals,
                arguments: request.arguments,
                layout,
                source: parsed.source(),
            };
            let mut nodes =
                grant.try_retained_vector::<Predicate>(count(parsed.predicates().len())?)?;
            let result = (|| {
                for expr in parsed.predicates() {
                    grant.consume_work(1)?;
                    nodes.try_push(binding.node(expr.kind, grant)?)?;
                }
                let typed = Statement::new(
                    Q0Intent::from_selector("q0-reference")?,
                    request.object,
                    resolved.projection.as_slice(),
                    if nodes.as_slice().is_empty() {
                        None
                    } else {
                        Some(nodes.as_slice())
                    },
                    domains.as_slice(),
                    request.arguments,
                )?;
                f(&typed, grant)
            })();
            // Release all checked scratch before returning candidate.
            Ok((result, nodes.release_checked()))
        })();
        let domain_cleanup = domains.release_checked();
        match result {
            Ok((result, node_cleanup)) => Ok((result, node_cleanup.and(domain_cleanup))),
            Err(e) => domain_cleanup.and(Err(e)),
        }
    })();
    let literal_cleanup = literals.release_checked();
    let (result, cleanup) = match prepared {
        Ok(v) => v,
        Err(e) => {
            literal_cleanup?;
            return Err(e);
        }
    };
    match (result, cleanup.and(literal_cleanup)) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(e), Ok(())) => Err(e),
        (Ok(value), Err(e)) => {
            dispose(value)?;
            Err(e)
        }
        (_, Err(e)) => Err(e),
    }
}

#[cfg(all(test, feature = "sqlj1-local"))]
mod join_helper_tests {
    use super::*;
    use crate::language::sql::{parse_sqlj1, ExprKind};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    #[test]
    fn sqlj1_shared_name_slot_and_literal_helpers_preserve_exactness() {
        let bound = Quantities::ZERO
            .with(Dimension::InputBytes, 4096)
            .with(Dimension::MemoryBytes, 2_000_000)
            .with(Dimension::RetainedBytes, 2_000_000)
            .with(Dimension::WorkUnits, 2_000_000)
            .with(Dimension::NestingDepth, 32);
        let ledger = ResourceLedger::new(bound);
        let foreign = ResourceLedger::new(bound);
        let mut g = ledger.admit(Estimate::known(bound)).unwrap();
        let other = foreign.admit(Estimate::known(bound)).unwrap();
        let text = r#"SELECT L."é""x" FROM t AS l INNER JOIN u AS R ON L.k=R.k WHERE L.x = $12"#;
        let parsed = parse_sqlj1(text, &mut g).unwrap();
        assert!(parsed.same_ledger(&g));
        assert!(!parsed.same_ledger(&other));
        let name = parsed.projection()[0];
        assert!(same_spelling(name.role, parsed.left().alias, text, &mut g).unwrap());
        assert!(name_matches(name.field, text, "é\"x".as_bytes(), &mut g).unwrap());
        let ExprKind::Compare(_, a, b) = parsed.predicates()[0].kind else {
            panic!("missing comparison")
        };
        assert!(literal(a, text, &mut g).is_err());
        assert_eq!(slot(b.span.raw(text).unwrap(), &mut g).unwrap(), 12);
        parsed.release_checked().unwrap();
        g.release_checked().unwrap();
        other.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
