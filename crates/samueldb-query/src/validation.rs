//! Exact structural type binding after owner field-use preauthorization.
//! No permission is minted; this private derivation cannot start a source.
use crate::{
    expression::{invalid, CheckedExpression, FieldBinding},
    parameter::{count, Domain, FrozenParameters},
    statement::FieldManifest,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::{FieldSpec, RecordLayout};

fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}

/// Owner descriptor is retained as a borrowed reference rather than a raw
/// reconstructed root/cut identifier. A later owner binding must separately
/// enforce that exact identity before scan and publication.
pub(crate) struct StructuralBinding<'m, 's, 'v, 'p, 'a, 'r, 'h> {
    pub(crate) manifest: &'m FieldManifest<'s, 'v, 'p, 'a>,
    pub(crate) layout: &'r RecordLayout<'h, 'a, 'r>,
    predicates: ChargedBuffer<'a, Vec<FieldBinding>>,
    projection: ChargedBuffer<'a, Vec<FieldBinding>>,
}
fn bind_field(
    specs: &[FieldSpec],
    id: [u8; 16],
    grant: &mut RequestGrant<'_>,
) -> Result<FieldBinding> {
    for spec in specs {
        grant.consume_work(1)?;
        if spec.field_id() == id {
            return Ok(FieldBinding {
                id,
                domain: Domain {
                    declared: spec.declared(),
                    nullable: spec.nullable(),
                },
            });
        }
    }
    Err(denied())
}
impl<'m, 's, 'v, 'p, 'a, 'r, 'h> StructuralBinding<'m, 's, 'v, 'p, 'a, 'r, 'h> {
    /// PRIVATE structural derivation. Called only after actual Security owner
    /// authorizes manifest roles; no code here substitutes for that check.
    pub(crate) fn derive(
        manifest: &'m FieldManifest<'s, 'v, 'p, 'a>,
        layout: &'r RecordLayout<'h, 'a, 'r>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !manifest.same_ledger(grant) {
            return Err(denied());
        }
        let mut projection = grant.try_retained_vector(manifest.projection_len()?)?;
        let mut predicates = grant.try_retained_vector(count(manifest.predicate().len())?)?;
        for id in manifest.projection() {
            grant.consume_work(1)?;
            projection.try_push(bind_field(layout.fields(), *id, grant)?)?;
        }
        for id in manifest.predicate() {
            grant.consume_work(1)?;
            predicates.try_push(bind_field(layout.fields(), *id, grant)?)?;
        }
        Ok(Self {
            manifest,
            layout,
            predicates,
            projection,
        })
    }
    pub(crate) fn release_checked(self) -> Result<()> {
        self.predicates
            .release_checked()
            .and(self.projection.release_checked())
    }
    pub(crate) fn projection(&self) -> &[FieldBinding] {
        self.projection.as_slice()
    }
    pub(crate) fn predicates(&self) -> &[FieldBinding] {
        self.predicates.as_slice()
    }
    pub(crate) fn primary(&self) -> FieldSpec {
        self.layout.primary()
    }
    pub(crate) fn check_expression<'b>(
        &'b self,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Option<CheckedExpression<'b, 'a>>> {
        if !self.predicates.same_ledger(grant) || !self.projection.same_ledger(grant) {
            return Err(denied());
        }
        let statement = self.manifest.statement;
        let params = FrozenParameters::bind(statement.domains, statement.arguments, grant)?;
        match statement.predicate {
            Some(nodes) => {
                let checked = CheckedExpression::check(nodes, self.predicates(), params, grant)?;
                let exact = checked.referenced_fields(grant)?;
                grant.consume_work(count(exact.as_slice().len())?)?;
                let same = exact.as_slice() == self.manifest.predicate();
                exact.release_checked()?;
                if !same {
                    return Err(invalid());
                }
                Ok(Some(checked))
            }
            None => Ok(None),
        }
    }
}

#[cfg(any(
    feature = "sql0-q0",
    feature = "sdl0-q0",
    feature = "sqlj1-local",
    feature = "sdl-k1-local"
))]
pub(crate) mod language_values {
    use crate::{expression::invalid, parameter::count};
    use samueldb_error::Result;
    use samueldb_numeric::{parse_integer, BigInt};
    #[cfg(any(feature = "sql0-q0", feature = "sdl0-q0", feature = "sqlj1-local"))]
    use samueldb_numeric::{BigDecimal, Sign};
    use samueldb_resource::RequestGrant;
    use samueldb_types::CheckedText;
    // Normalize explicitly admitted language leading-zero allowance before invoking the Numeric owner
    // canonical Integer parser. Decimal concatenates lexical digits, omitting
    // the sole point and using the exact negative fractional extent as exponent.
    pub(crate) fn coefficient<'a>(raw: &str, g: &mut RequestGrant<'a>) -> Result<BigInt<'a>> {
        let negative = raw.starts_with('-');
        let bytes = raw.as_bytes();
        g.consume_work(count(bytes.len())?)?;
        let mut normalized = g.try_retained_vector::<u8>(count(bytes.len())?)?;
        let result = (|| {
            let mut started = false;
            for b in bytes.iter().copied().filter(|b| *b != b'-' && *b != b'.') {
                if !b.is_ascii_digit() {
                    return Err(invalid());
                }
                if !started && b == b'0' {
                    continue;
                }
                if !started && negative {
                    normalized.try_push(b'-')?;
                }
                started = true;
                normalized.try_push(b)?;
            }
            if !started {
                normalized.try_push(b'0')?;
            }
            parse_integer(normalized.as_slice(), g)
        })();
        match (result, normalized.release_checked()) {
            (Ok(v), Ok(())) => Ok(v),
            (Err(e), Ok(())) => Err(e),
            (Ok(v), Err(e)) => {
                v.release_checked()?;
                Err(e)
            }
            (_, Err(e)) => Err(e),
        }
    }

    pub(crate) fn text_literal<'a>(
        raw: &str,
        delimiter: u8,
        reject_nul: bool,
        g: &mut RequestGrant<'a>,
    ) -> Result<CheckedText<'a>> {
        let bytes = raw.as_bytes();
        let inner = bytes
            .get(1..bytes.len().checked_sub(1).ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        g.consume_work(count(inner.len())?)?;
        let mut decoded = g.try_retained_vector::<u8>(count(inner.len())?)?;
        let result = (|| {
            let mut bytes = inner.iter().copied();
            while let Some(b) = bytes.next() {
                if b == delimiter && bytes.next() != Some(delimiter) {
                    return Err(invalid());
                }
                if reject_nul && b == 0 {
                    return Err(invalid());
                }
                decoded.try_push(b)?;
            }
            CheckedText::from_utf8(decoded.as_slice(), g)
        })();
        match (result, decoded.release_checked()) {
            (Ok(v), Ok(())) => Ok(v),
            (Err(e), Ok(())) => Err(e),
            (Ok(v), Err(e)) => {
                v.release_checked()?;
                Err(e)
            }
            (_, Err(e)) => Err(e),
        }
    }

    #[cfg(any(feature = "sql0-q0", feature = "sdl0-q0", feature = "sqlj1-local"))]
    pub(crate) fn decimal<'a>(raw: &str, g: &mut RequestGrant<'a>) -> Result<BigDecimal<'a>> {
        let (_, frac) = raw.split_once('.').ok_or_else(invalid)?;
        let n = count(frac.len())?;
        if n == 0 {
            return Err(invalid());
        }
        let limbs = [(n & 0xffff_ffff) as u32, (n >> 32) as u32];
        let c = coefficient(raw, g)?;
        let result = (|| {
            let exponent = BigInt::from_limbs(
                Sign::Negative,
                &limbs[..if limbs[1] == 0 { 1 } else { 2 }],
                g,
            )?;
            let result = BigDecimal::new(&c, &exponent, g);
            match (result, exponent.release_checked()) {
                (Ok(v), Ok(())) => Ok(v),
                (Err(e), Ok(())) => Err(e),
                (Ok(v), Err(e)) => {
                    v.release_checked()?;
                    Err(e)
                }
                (_, Err(e)) => Err(e),
            }
        })();
        Ok(match (result, c.release_checked()) {
            (Ok(v), Ok(())) => v,
            (Err(e), Ok(())) => return Err(e),
            (Ok(v), Err(e)) => {
                v.release_checked()?;
                return Err(e);
            }
            (_, Err(e)) => return Err(e),
        })
    }
}

#[cfg(feature = "sdl0-q0")]
pub(crate) mod sdl {
    use crate::{
        expression::{invalid, CompareOp, Operand, Predicate},
        parameter::{count, Argument, Domain, NamedArgument},
        profile::Q0Intent,
        statement::Statement,
        validation::language_values::{coefficient, decimal, text_literal},
    };
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_language_api::{
        Atom, AtomKind, Compare, ExprKind, LocalRead, Name, Source, SourceRange,
    };
    use samueldb_model::ModelDescriptor;
    use samueldb_numeric::BigRational;
    use samueldb_resource::{ChargedBuffer, Dimension, RequestGrant};
    use samueldb_types::{DeclaredType, RecordLayout, Value};

    fn denied() -> G1vError {
        G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
    }
    fn exhausted() -> G1vError {
        G1vError::budget_exceeded(OperationPhase::Admission)
    }
    fn whitespace(c: char) -> bool {
        matches!(c, ' ' | '\t' | '\r' | '\n')
    }
    fn trim(s: &str) -> &str {
        s.trim_matches(whitespace)
    }
    fn bare(s: &str) -> bool {
        let mut bytes = s.bytes();
        bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
    }
    fn keyword(s: &str) -> bool {
        [
            "FROM", "SELECT", "WHERE", "ORDER", "BY", "ASC", "LIMIT", "AND", "OR", "NOT", "IS",
            "TRUE", "FALSE", "NULL", "INT", "DEC", "RAT",
        ]
        .iter()
        .any(|k| s.eq_ignore_ascii_case(k))
    }
    fn quoted(raw: &str, delimiter: u8, reject_nul: bool) -> bool {
        let bytes = raw.as_bytes();
        if bytes.len() < 2 || bytes.first() != Some(&delimiter) || bytes.last() != Some(&delimiter)
        {
            return false;
        }
        let mut inner = bytes[1..bytes.len() - 1].iter().copied();
        while let Some(b) = inner.next() {
            if (reject_nul && b == 0) || (b == delimiter && inner.next() != Some(delimiter)) {
                return false;
            }
        }
        true
    }
    fn token_boundary(source: Source<'_>, span: SourceRange<'_>, left: bool, right: bool) -> bool {
        let (a, b) = span.offsets();
        let bytes = source.text().as_bytes();
        let name_byte = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
        (!left
            || !a
                .checked_sub(1)
                .and_then(|i| bytes.get(i))
                .is_some_and(name_byte))
            && (!right || !bytes.get(b).is_some_and(name_byte))
    }
    fn name_valid(name: Name<'_>, source: Source<'_>, g: &mut RequestGrant<'_>) -> Result<()> {
        let raw = range_text(name.span, source, g)?;
        if if name.quoted {
            raw.len() > 2 && quoted(raw, b'`', true)
        } else {
            bare(raw) && !keyword(raw) && token_boundary(source, name.span, true, true)
        } {
            Ok(())
        } else {
            Err(invalid())
        }
    }
    fn range_text<'s>(
        r: SourceRange<'s>,
        source: Source<'s>,
        g: &mut RequestGrant<'_>,
    ) -> Result<&'s str> {
        if !r.source_matches(source) {
            return Err(invalid());
        }
        let raw = r.raw();
        g.consume_work(count(raw.len())?)?;
        Ok(raw)
    }
    fn segment<'s>(
        source: Source<'s>,
        start: usize,
        end: usize,
        g: &mut RequestGrant<'_>,
    ) -> Result<&'s str> {
        let s = source.text().get(start..end).ok_or_else(invalid)?;
        g.consume_work(count(s.len())?)?;
        Ok(s)
    }
    fn atom_list(kind: ExprKind<'_>) -> [Option<Atom<'_>>; 2] {
        match kind {
            ExprKind::Bool(a) | ExprKind::IsNull(a, _) => [Some(a), None],
            ExprKind::Compare(_, a, b) => [Some(a), Some(b)],
            _ => [None, None],
        }
    }
    fn digits(s: &str) -> bool {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
    }
    fn signed(s: &str) -> bool {
        digits(s.strip_prefix('-').unwrap_or(s))
    }
    fn body_of<'s>(
        atom: Atom<'s>,
        source: Source<'s>,
        g: &mut RequestGrant<'_>,
    ) -> Result<(SourceRange<'s>, &'s str)> {
        let r = atom.body.ok_or_else(invalid)?;
        let (a, b) = atom.span.offsets();
        let (c, d) = r.offsets();
        if a > c || d > b {
            return Err(invalid());
        }
        Ok((r, range_text(r, source, g)?))
    }
    fn check_atom(atom: Atom<'_>, source: Source<'_>, g: &mut RequestGrant<'_>) -> Result<()> {
        let raw = range_text(atom.span, source, g)?;
        if raw.is_empty() {
            return Err(invalid());
        }
        let valid = match atom.kind {
            AtomKind::Field(n) => {
                name_valid(n, source, g)?;
                n.span.offsets() == atom.span.offsets() && atom.body.is_none()
            }
            AtomKind::Parameter => {
                let (body, text) = body_of(atom, source, g)?;
                let (a, b) = atom.span.offsets();
                body.offsets() == (a.checked_add(1).ok_or_else(invalid)?, b)
                    && raw.starts_with('$')
                    && bare(text)
                    && token_boundary(source, atom.span, false, true)
            }
            AtomKind::True => {
                atom.body.is_none()
                    && raw.eq_ignore_ascii_case("TRUE")
                    && token_boundary(source, atom.span, true, true)
            }
            AtomKind::False => {
                atom.body.is_none()
                    && raw.eq_ignore_ascii_case("FALSE")
                    && token_boundary(source, atom.span, true, true)
            }
            AtomKind::Null => {
                atom.body.is_none()
                    && raw.eq_ignore_ascii_case("NULL")
                    && token_boundary(source, atom.span, true, true)
            }
            AtomKind::Text => {
                let (r, _) = body_of(atom, source, g)?;
                let (a, b) = atom.span.offsets();
                quoted(raw, b'"', false)
                    && r.offsets()
                        == (
                            a.checked_add(1).ok_or_else(invalid)?,
                            b.checked_sub(1).ok_or_else(invalid)?,
                        )
            }
            AtomKind::Int | AtomKind::Dec | AtomKind::Rat => {
                let (r, text) = body_of(atom, source, g)?;
                let (a, b) = atom.span.offsets();
                let (c, d) = r.offsets();
                let prefix = segment(source, a, c.checked_sub(1).ok_or_else(invalid)?, g)?;
                let quote = segment(source, c.checked_sub(1).ok_or_else(invalid)?, c, g)?;
                let end = segment(source, d, b, g)?;
                let tag = match atom.kind {
                    AtomKind::Int => "INT",
                    AtomKind::Dec => "DEC",
                    _ => "RAT",
                };
                let number = match atom.kind {
                    AtomKind::Int => signed(text),
                    AtomKind::Dec => text
                        .split_once('.')
                        .is_some_and(|(l, r)| signed(l) && digits(r)),
                    _ => text.split_once('/').is_some_and(|(l, r)| {
                        signed(l) && digits(r) && r.bytes().any(|b| b != b'0')
                    }),
                };
                quote == "\""
                    && end == "\""
                    && trim(prefix).eq_ignore_ascii_case(tag)
                    && token_boundary(source, atom.span, true, false)
                    && number
            }
        };
        if valid {
            Ok(())
        } else {
            Err(invalid())
        }
    }
    // Strip only local syntactic parentheses around the already-checked child
    // extent. A forged operator marker cannot change source spelling.
    fn wrapper_prefix(s: &str) -> (u64, &str) {
        let mut rest = trim(s);
        let mut n = 0;
        while let Some(r) = rest.strip_prefix('(') {
            n += 1;
            rest = trim(r)
        }
        (n, rest)
    }
    fn wrapper_suffix(s: &str) -> (u64, &str) {
        let mut rest = trim(s);
        let mut n = 0;
        while let Some(r) = rest.strip_suffix(')') {
            n += 1;
            rest = trim(r)
        }
        (n, rest)
    }
    fn local_node(
        outer: SourceRange<'_>,
        first: SourceRange<'_>,
        last: SourceRange<'_>,
        before: &str,
        after: &str,
        source: Source<'_>,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let (a, b) = outer.offsets();
        let (c, _) = first.offsets();
        let (_, d) = last.offsets();
        let (l, p) = wrapper_prefix(segment(source, a, c, g)?);
        let (r, s) = wrapper_suffix(segment(source, d, b, g)?);
        if l > g.held().get(Dimension::NestingDepth) {
            return Err(exhausted());
        }
        if l != r || !p.eq_ignore_ascii_case(before) || !s.eq_ignore_ascii_case(after) {
            return Err(invalid());
        }
        Ok(())
    }
    fn op_text(op: Compare) -> &'static str {
        match op {
            Compare::Eq => "=",
            Compare::Ne => "!=",
            Compare::Lt => "<",
            Compare::Le => "<=",
            Compare::Gt => ">",
            Compare::Ge => ">=",
        }
    }
    fn compare_op(op: Compare) -> CompareOp {
        match op {
            Compare::Eq => CompareOp::Eq,
            Compare::Ne => CompareOp::Ne,
            Compare::Lt => CompareOp::Lt,
            Compare::Le => CompareOp::Le,
            Compare::Gt => CompareOp::Gt,
            Compare::Ge => CompareOp::Ge,
        }
    }

    /// Untrusted inert carrier recheck, not a claim of SDL parser provenance.
    /// All parsing-derived spans, arity, original token kinds and source order
    /// are rechecked under Query's existing attempt grant.
    pub(crate) fn preflight(parsed: &LocalRead<'_, '_>, g: &mut RequestGrant<'_>) -> Result<()> {
        let source = parsed.source();
        g.check_input_bytes(count(source.text().len())?)?;
        g.consume_work(count(source.text().len())?)?;
        let work = count(parsed.predicates().len())?
            .checked_add(count(parsed.projection().len())?)
            .ok_or_else(exhausted)?;
        g.consume_work(work)?;
        // Validate structure independently of the originally constructed carrier.
        if LocalRead::from_syntax(
            source,
            parsed.relation(),
            parsed.projection(),
            parsed.predicates(),
        )
        .is_none()
        {
            return Err(invalid());
        }
        name_valid(parsed.relation(), source, g)?;
        let (a, b) = parsed.relation().span.offsets();
        if !trim(segment(source, 0, a, g)?).eq_ignore_ascii_case("FROM") {
            return Err(invalid());
        }
        let exprs = parsed.predicates();
        let mut before_projection = b;
        if let Some(root) = exprs.last() {
            let (c, d) = root.span.offsets();
            if !trim(segment(source, b, c, g)?).eq_ignore_ascii_case("WHERE") {
                return Err(invalid());
            }
            before_projection = d;
        }
        let mut previous = before_projection;
        for (i, n) in parsed.projection().iter().enumerate() {
            name_valid(*n, source, g)?;
            let (c, d) = n.span.offsets();
            let gap = trim(segment(source, previous, c, g)?);
            if if i == 0 {
                !gap.eq_ignore_ascii_case("SELECT")
            } else {
                gap != ","
            } {
                return Err(invalid());
            }
            previous = d;
        }
        let suffix = trim(segment(source, previous, source.text().len(), g)?);
        if !matches!(suffix, "" | ";") {
            return Err(invalid());
        }
        for (i, e) in exprs.iter().enumerate() {
            g.consume_work(1)?;
            let _ = range_text(e.span, source, g)?;
            for a in atom_list(e.kind).into_iter().flatten() {
                check_atom(a, source, g)?;
            }
            match e.kind {
                ExprKind::Bool(a) => local_node(e.span, a.span, a.span, "", "", source, g)?,
                ExprKind::IsNull(a, neg) => {
                    // Exact suffix keywords, preserving permitted ASCII separators.
                    let (_, end) = e.span.offsets();
                    let (_, d) = a.span.offsets();
                    let (r, suffix) = wrapper_suffix(segment(source, d, end, g)?);
                    let (start, _) = e.span.offsets();
                    let (c, _) = a.span.offsets();
                    let (l, prefix) = wrapper_prefix(segment(source, start, c, g)?);
                    if l > g.held().get(Dimension::NestingDepth) {
                        return Err(exhausted());
                    }
                    if l != r || !prefix.is_empty() {
                        return Err(invalid());
                    }
                    let mut words = suffix.split(whitespace).filter(|s| !s.is_empty());
                    if !words.next().is_some_and(|s| s.eq_ignore_ascii_case("IS"))
                        || (neg && !words.next().is_some_and(|s| s.eq_ignore_ascii_case("NOT")))
                        || !words.next().is_some_and(|s| s.eq_ignore_ascii_case("NULL"))
                        || words.next().is_some()
                    {
                        return Err(invalid());
                    }
                }
                ExprKind::Compare(op, a, b) => {
                    local_node(e.span, a.span, b.span, "", "", source, g)?;
                    let (_, d) = a.span.offsets();
                    let (c, _) = b.span.offsets();
                    if trim(segment(source, d, c, g)?) != op_text(op) {
                        return Err(invalid());
                    }
                }
                ExprKind::Not(child) => {
                    let node = exprs.get(child).filter(|_| child < i).ok_or_else(invalid)?;
                    local_node(e.span, node.span, node.span, "NOT", "", source, g)?;
                }
                ExprKind::And(l, r) | ExprKind::Or(l, r) => {
                    let left = exprs.get(l).filter(|_| l < i).ok_or_else(invalid)?;
                    let right = exprs.get(r).filter(|_| r < i).ok_or_else(invalid)?;
                    local_node(e.span, left.span, right.span, "", "", source, g)?;
                    let (_, d) = left.span.offsets();
                    let (c, _) = right.span.offsets();
                    let op = if matches!(e.kind, ExprKind::And(..)) {
                        "AND"
                    } else {
                        "OR"
                    };
                    if !trim(segment(source, d, c, g)?).eq_ignore_ascii_case(op) {
                        return Err(invalid());
                    }
                }
            }
        }
        Ok(())
    }

    fn spelling(name: Name<'_>) -> impl Iterator<Item = u8> + '_ {
        let bytes = name.span.raw().as_bytes();
        let inner = if name.quoted {
            &bytes[1..bytes.len() - 1]
        } else {
            bytes
        };
        let mut iter = inner.iter().copied();
        core::iter::from_fn(move || {
            let b = iter.next()?;
            if name.quoted {
                if b == b'`' {
                    let _ = iter.next();
                }
                Some(b)
            } else {
                Some(b.to_ascii_lowercase())
            }
        })
    }
    fn same_name(a: Name<'_>, b: Name<'_>, g: &mut RequestGrant<'_>) -> Result<bool> {
        g.consume_work(count(a.span.raw().len())?)?;
        g.consume_work(count(b.span.raw().len())?)?;
        Ok(spelling(a).eq(spelling(b)))
    }
    fn name_matches(name: Name<'_>, descriptor: &[u8], g: &mut RequestGrant<'_>) -> Result<bool> {
        g.consume_work(count(name.span.raw().len())?)?;
        g.consume_work(count(descriptor.len())?)?;
        Ok(spelling(name).eq(descriptor.iter().copied()))
    }
    type FieldOccurrence = ((usize, usize), [u8; 16]);
    pub(crate) struct Resolved<'a> {
        pub(crate) projection: ChargedBuffer<'a, Vec<[u8; 16]>>,
        pub(crate) predicate: ChargedBuffer<'a, Vec<[u8; 16]>>,
        named: ChargedBuffer<'a, Vec<FieldOccurrence>>,
    }
    impl<'a> Resolved<'a> {
        pub(crate) fn bind(
            parsed: &LocalRead<'_, '_>,
            expected: [u8; 16],
            descriptor: &ModelDescriptor<'_, '_, 'a>,
            g: &mut RequestGrant<'a>,
        ) -> Result<Self> {
            if descriptor.view().id().bytes() != expected {
                return Err(denied());
            }
            let layout = descriptor.relation().ok_or_else(denied)?.layout();
            if !name_matches(parsed.relation(), descriptor.view().name_bytes(), g)? {
                return Err(denied());
            }
            let max = count(parsed.predicates().len())?
                .checked_mul(2)
                .ok_or_else(exhausted)?;
            let resolve = |n: Name<'_>, g: &mut RequestGrant<'a>| -> Result<[u8; 16]> {
                let mut found = None;
                for (i, f) in layout.fields().iter().enumerate() {
                    g.consume_work(1)?;
                    if name_matches(n, descriptor.view().field_name(i).ok_or_else(denied)?, g)?
                        && found.replace(f.field_id()).is_some()
                    {
                        return Err(denied());
                    }
                }
                Ok(found.unwrap_or([0; 16]))
            };
            let mut projection = g.try_retained_vector(count(parsed.projection().len())?)?;
            let mut predicate = match g.try_retained_vector(max) {
                Ok(v) => v,
                Err(e) => return projection.release_checked().and(Err(e)),
            };
            let mut named = match g.try_retained_vector(max) {
                Ok(v) => v,
                Err(e) => {
                    return projection
                        .release_checked()
                        .and(predicate.release_checked())
                        .and(Err(e))
                }
            };
            let result = (|| {
                for n in parsed.projection() {
                    projection.try_push(resolve(*n, g)?)?;
                }
                // Dedup based solely on syntax, including absent names, so
                // hidden and absent fields have the same role count/work.
                let mut prior = g.try_retained_vector::<Name<'_>>(max)?;
                let filled = (|| {
                    for e in parsed.predicates() {
                        g.consume_work(1)?;
                        for a in atom_list(e.kind).into_iter().flatten() {
                            if let AtomKind::Field(n) = a.kind {
                                let id = resolve(n, g)?;
                                let mut seen = false;
                                for p in prior.as_slice() {
                                    g.consume_work(1)?;
                                    seen |= same_name(*p, n, g)?;
                                }
                                prior.try_push(n)?;
                                named.try_push((n.span.offsets(), id))?;
                                if !seen {
                                    predicate.try_push(id)?;
                                }
                            }
                        }
                    }
                    Ok(())
                })();
                prior.release_checked().and(filled)
            })();
            let out = Self {
                projection,
                predicate,
                named,
            };
            if let Err(e) = result {
                return out.release_checked().and(Err(e));
            }
            Ok(out)
        }
        pub(crate) fn release_checked(self) -> Result<()> {
            self.projection
                .release_checked()
                .and(self.predicate.release_checked())
                .and(self.named.release_checked())
        }
        fn id(&self, span: SourceRange<'_>, g: &mut RequestGrant<'a>) -> Result<[u8; 16]> {
            for (s, id) in self.named.as_slice() {
                g.consume_work(1)?;
                if *s == span.offsets() {
                    return Ok(*id);
                }
            }
            Err(denied())
        }
    }
    fn rational<'a>(raw: &str, g: &mut RequestGrant<'a>) -> Result<BigRational<'a>> {
        let (n, d) = raw.split_once('/').ok_or_else(invalid)?;
        let n = coefficient(n, g)?;
        let d = match coefficient(d, g) {
            Ok(v) => v,
            Err(e) => return n.release_checked().and(Err(e)),
        };
        let r = BigRational::new(&n, &d, g);
        match (r, n.release_checked().and(d.release_checked())) {
            (Ok(v), Ok(())) => Ok(v),
            (Err(e), Ok(())) => Err(e),
            (Ok(v), Err(e)) => v.release_checked().and(Err(e)),
            (_, Err(e)) => Err(e),
        }
    }
    fn literal<'a>(atom: Atom<'_>, g: &mut RequestGrant<'a>) -> Result<Value<'a>> {
        let body = || atom.body.map(SourceRange::raw).ok_or_else(invalid);
        Ok(match atom.kind {
            AtomKind::True => Value::Boolean(true),
            AtomKind::False => Value::Boolean(false),
            AtomKind::Null => Value::Null,
            AtomKind::Int => Value::Integer(coefficient(body()?, g)?),
            AtomKind::Dec => Value::Decimal(decimal(body()?, g)?),
            AtomKind::Rat => Value::Rational(rational(body()?, g)?),
            AtomKind::Text => Value::Text(text_literal(atom.span.raw(), b'"', false, g)?),
            _ => return Err(invalid()),
        })
    }
    struct Materialized<'a, 'v> {
        literals: ChargedBuffer<'a, Vec<((usize, usize), Value<'a>)>>,
        arguments: ChargedBuffer<'a, Vec<Argument<'v, 'a>>>,
        names: ChargedBuffer<'a, Vec<&'v str>>,
        domains: ChargedBuffer<'a, Vec<Domain>>,
    }
    impl<'a, 'v> Materialized<'a, 'v> {
        fn new(
            parsed: &LocalRead<'_, 'v>,
            supplied: &[NamedArgument<'v, 'a>],
            g: &mut RequestGrant<'a>,
        ) -> Result<Self> {
            let max = count(parsed.predicates().len())?
                .checked_mul(2)
                .ok_or_else(exhausted)?;
            let literals = g.try_retained_vector(max)?;
            let arguments = match g.try_retained_vector(count(supplied.len())?) {
                Ok(v) => v,
                Err(e) => return literals.release_checked().and(Err(e)),
            };
            let names = match g.try_retained_vector(count(supplied.len())?) {
                Ok(v) => v,
                Err(e) => {
                    return arguments
                        .release_checked()
                        .and(literals.release_checked())
                        .and(Err(e))
                }
            };
            let domains = match g.try_retained_vector(count(supplied.len())?) {
                Ok(v) => v,
                Err(e) => {
                    return names
                        .release_checked()
                        .and(arguments.release_checked())
                        .and(literals.release_checked())
                        .and(Err(e))
                }
            };
            let mut out = Self {
                literals,
                arguments,
                names,
                domains,
            };
            let result = (|| {
                // Validate exact named host map after Security role admission.
                for (i, arg) in supplied.iter().enumerate() {
                    g.consume_work(count(arg.name.len())?)?;
                    if !bare(arg.name) {
                        return Err(invalid());
                    }
                    for p in &supplied[..i] {
                        g.consume_work(
                            count(p.name.len())?
                                .checked_add(count(arg.name.len())?)
                                .ok_or_else(exhausted)?,
                        )?;
                        if p.name == arg.name {
                            return Err(invalid());
                        }
                    }
                }
                for e in parsed.predicates() {
                    g.consume_work(1)?;
                    for atom in atom_list(e.kind).into_iter().flatten() {
                        match atom.kind {
                            AtomKind::Field(_) => {}
                            AtomKind::Parameter => {
                                let name = atom.body.ok_or_else(invalid)?.raw();
                                if out.find_slot(name, g)?.is_none() {
                                    let mut found = None;
                                    for a in supplied {
                                        g.consume_work(
                                            count(a.name.len())?
                                                .checked_add(count(name.len())?)
                                                .ok_or_else(exhausted)?,
                                        )?;
                                        if a.name == name {
                                            found = Some(a);
                                        }
                                    }
                                    let a = found.ok_or_else(invalid)?;
                                    let slot = count(out.names.as_slice().len())?
                                        .checked_add(1)
                                        .ok_or_else(exhausted)?;
                                    out.names.try_push(name)?;
                                    out.domains.try_push(a.domain)?;
                                    let entry = Argument {
                                        slot,
                                        domain: a.domain,
                                        value: a.value,
                                    };
                                    if out.arguments.try_push_owned(entry).is_err() {
                                        return Err(exhausted());
                                    }
                                }
                            }
                            _ => {
                                let v = literal(atom, g)?;
                                if let Err((_, v)) =
                                    out.literals.try_push_owned((atom.span.offsets(), v))
                                {
                                    v.release_checked()?;
                                    return Err(exhausted());
                                }
                            }
                        }
                    }
                }
                if out.names.as_slice().len() != supplied.len() {
                    return Err(invalid());
                }
                Ok(())
            })();
            if let Err(e) = result {
                return out.release_checked().and(Err(e));
            }
            Ok(out)
        }
        fn find_slot(&self, name: &str, g: &mut RequestGrant<'a>) -> Result<Option<u64>> {
            for (i, p) in self.names.as_slice().iter().enumerate() {
                g.consume_work(
                    count(p.len())?
                        .checked_add(count(name.len())?)
                        .ok_or_else(exhausted)?,
                )?;
                if *p == name {
                    return Ok(Some(count(i)?.checked_add(1).ok_or_else(exhausted)?));
                }
            }
            Ok(None)
        }
        fn slot(&self, a: Atom<'_>, g: &mut RequestGrant<'a>) -> Result<u64> {
            self.find_slot(a.body.ok_or_else(invalid)?.raw(), g)?
                .ok_or_else(invalid)
        }
        fn get(&self, span: SourceRange<'_>, g: &mut RequestGrant<'a>) -> Result<&Value<'a>> {
            for (s, v) in self.literals.as_slice() {
                g.consume_work(1)?;
                if *s == span.offsets() {
                    return Ok(v);
                }
            }
            Err(invalid())
        }
        fn release_checked(mut self) -> Result<()> {
            let mut result = Ok(());
            while let Some(i) = self.literals.as_slice().len().checked_sub(1) {
                let (_, v) = self.literals.swap_remove_owned(i).ok_or_else(invalid)?;
                result = result.and(v.release_checked())
            }
            result
                .and(self.literals.release_checked())
                .and(self.arguments.release_checked())
                .and(self.names.release_checked())
                .and(self.domains.release_checked())
        }
    }
    struct Binding<'b, 'v, 'a> {
        resolved: &'b Resolved<'a>,
        material: &'b Materialized<'a, 'v>,
        layout: &'b RecordLayout<'b, 'a, 'b>,
    }
    impl<'b, 'a> Binding<'b, '_, 'a> {
        fn domain(&self, a: Atom<'_>, g: &mut RequestGrant<'a>) -> Result<Option<DeclaredType>> {
            Ok(match a.kind {
                AtomKind::Field(_) => {
                    let id = self.resolved.id(a.span, g)?;
                    let mut found = None;
                    for f in self.layout.fields() {
                        g.consume_work(1)?;
                        if f.field_id() == id {
                            found = Some(f.declared())
                        }
                    }
                    Some(found.ok_or_else(denied)?)
                }
                AtomKind::Parameter => {
                    let slot = self.material.slot(a, g)?;
                    let i = usize::try_from(slot.checked_sub(1).ok_or_else(invalid)?)
                        .map_err(|_| invalid())?;
                    Some(
                        self.material
                            .arguments
                            .as_slice()
                            .get(i)
                            .ok_or_else(invalid)?
                            .domain
                            .declared,
                    )
                }
                _ => self.material.get(a.span, g)?.declared_type(),
            })
        }
        fn operand(
            &self,
            a: Atom<'_>,
            expected: DeclaredType,
            g: &mut RequestGrant<'a>,
        ) -> Result<Operand<'b, 'a>> {
            Ok(match a.kind {
                AtomKind::Field(_) => Operand::Field(self.resolved.id(a.span, g)?),
                AtomKind::Parameter => Operand::Parameter(self.material.slot(a, g)?),
                _ => {
                    let value = self.material.get(a.span, g)?;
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
        fn node(&self, kind: ExprKind<'_>, g: &mut RequestGrant<'a>) -> Result<Predicate<'b, 'a>> {
            Ok(match kind {
                ExprKind::Bool(a) => Predicate::Bool(self.operand(a, DeclaredType::Boolean, g)?),
                ExprKind::IsNull(a, n) => {
                    Predicate::IsNull(self.operand(a, DeclaredType::Boolean, g)?, n)
                }
                ExprKind::Compare(op, a, b) => {
                    let l = self.domain(a, g)?;
                    let r = self.domain(b, g)?;
                    let chosen = l.or(r).ok_or_else(invalid)?;
                    Predicate::Compare(
                        compare_op(op),
                        self.operand(a, chosen, g)?,
                        self.operand(b, chosen, g)?,
                    )
                }
                ExprKind::Not(x) => Predicate::Not(x),
                ExprKind::And(a, b) => Predicate::And(a, b),
                ExprKind::Or(a, b) => Predicate::Or(a, b),
            })
        }
    }
    pub(crate) fn with_typed<'a, R>(
        request: &Statement<'_, '_, 'a>,
        resolved: &Resolved<'a>,
        layout: &RecordLayout<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        f: impl FnOnce(&Statement<'_, '_, 'a>, &mut RequestGrant<'a>) -> Result<R>,
        dispose: impl FnOnce(R) -> Result<()>,
    ) -> Result<R> {
        let parsed = request.sdl.ok_or_else(invalid)?;
        let material = Materialized::new(parsed, request.named_arguments, g)?;
        let result = (|| {
            let binding = Binding {
                resolved,
                material: &material,
                layout,
            };
            let mut nodes =
                g.try_retained_vector::<Predicate>(count(parsed.predicates().len())?)?;
            let result = (|| {
                for e in parsed.predicates() {
                    g.consume_work(1)?;
                    nodes.try_push(binding.node(e.kind, g)?)?;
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
                    material.domains.as_slice(),
                    material.arguments.as_slice(),
                )?;
                f(&typed, g)
            })();
            Ok((result, nodes.release_checked()))
        })();
        let m = material.release_checked();
        let (result, cleanup) = match result {
            Ok(v) => v,
            Err(e) => return m.and(Err(e)),
        };
        match (result, cleanup.and(m)) {
            (Ok(v), Ok(())) => Ok(v),
            (Err(e), Ok(())) => Err(e),
            (Ok(v), Err(e)) => dispose(v).and(Err(e)),
            (_, Err(e)) => Err(e),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use samueldb_language_api::Expr;
        use samueldb_resource::{Estimate, Quantities, ResourceLedger};
        fn bounds() -> Quantities {
            Quantities::ZERO
                .with(Dimension::InputBytes, 100_000)
                .with(Dimension::MemoryBytes, 1_000_000)
                .with(Dimension::RetainedBytes, 1_000_000)
                .with(Dimension::NestingDepth, 100)
                .with(Dimension::WorkUnits, 1_000_000)
        }
        fn range<'s>(s: Source<'s>, text: &str) -> SourceRange<'s> {
            let i = s.text().find(text).unwrap();
            s.range(i, i + text.len()).unwrap()
        }
        fn name<'s>(s: Source<'s>, text: &str) -> Name<'s> {
            Name {
                span: range(s, text),
                quoted: false,
            }
        }
        #[test]
        fn sdl_rechecks_forged_tags_operator_and_omitted_source() {
            let q = bounds();
            let ledger = ResourceLedger::new(q);
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            let s = Source::new("FROM t WHERE active != INT \"3\" SELECT out");
            let relation = name(s, "t");
            let fields = [name(s, "out")];
            let left = Atom {
                span: range(s, "active"),
                kind: AtomKind::Field(name(s, "active")),
                body: None,
            };
            let right = Atom {
                span: range(s, "INT \"3\""),
                kind: AtomKind::Int,
                body: Some(range(s, "3")),
            };
            let span = left.span.through(right.span).unwrap();
            let good = [Expr {
                span,
                kind: ExprKind::Compare(Compare::Ne, left, right),
                first: 0,
            }];
            let p = LocalRead::from_syntax(s, relation, &fields, &good).unwrap();
            preflight(&p, &mut g).unwrap();

            let forged_op = [Expr {
                span,
                kind: ExprKind::Compare(Compare::Eq, left, right),
                first: 0,
            }];
            let p = LocalRead::from_syntax(s, relation, &fields, &forged_op).unwrap();
            assert_eq!(
                preflight(&p, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
            let forged_tag = [Expr {
                span,
                kind: ExprKind::Compare(
                    Compare::Ne,
                    left,
                    Atom {
                        kind: AtomKind::Dec,
                        ..right
                    },
                ),
                first: 0,
            }];
            let p = LocalRead::from_syntax(s, relation, &fields, &forged_tag).unwrap();
            assert_eq!(
                preflight(&p, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
            let p = LocalRead::from_syntax(s, relation, &fields, &[]).unwrap();
            assert_eq!(
                preflight(&p, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
            let s = Source::new("FROMt SELECT out");
            let fields = [name(s, "out")];
            let p = LocalRead::from_syntax(s, name(s, "t"), &fields, &[]).unwrap();
            assert_eq!(
                preflight(&p, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
            let s = Source::new("FROM t SELECT out LIMIT 0");
            let relation = name(s, "t");
            let fields = [name(s, "out")];
            let p = LocalRead::from_syntax(s, relation, &fields, &[]).unwrap();
            assert_eq!(
                preflight(&p, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
        }
        #[test]
        fn sdl_neutral_uses_no_unchecked_source_extent_or_foreign_ranges() {
            let source_text = String::from("FROM t SELECT out");
            let other = source_text.clone();
            let s = Source::new(&source_text);
            let foreign = Source::new(&other);
            let fields = [name(s, "out")];
            assert!(LocalRead::from_syntax(foreign, name(s, "t"), &fields, &[]).is_none());
            let p = LocalRead::from_syntax(s, name(s, "t"), &fields, &[]).unwrap();
            let q = bounds().with(Dimension::InputBytes, 1);
            let ledger = ResourceLedger::new(q);
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            assert_eq!(
                preflight(&p, &mut g).unwrap_err().code(),
                ErrorCode::ResourceExhausted
            );
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        #[test]
        fn sdl_named_materialization_first_source_occurrence_and_exact_case() {
            let s = Source::new("FROM t WHERE a = $z OR b = $x OR c = $z SELECT out");
            let text = s.text();
            let make = |field: &str, param_start: usize| {
                let name_start = text[param_start + 1..]
                    .find(|c: char| !c.is_ascii_alphanumeric())
                    .map_or(text.len(), |n| param_start + 1 + n);
                let full = range(s, field);
                let start = full.offsets().0;
                let span = s.range(start, start + 1).unwrap();
                let a = Atom {
                    span,
                    kind: AtomKind::Field(Name {
                        span,
                        quoted: false,
                    }),
                    body: None,
                };
                let body = s.range(param_start + 1, name_start).unwrap();
                let b = Atom {
                    span: s.range(param_start, name_start).unwrap(),
                    kind: AtomKind::Parameter,
                    body: Some(body),
                };
                (a, b)
            };
            // Use exact lexical offsets for the case-sensitive name occurrences.
            let z = text.find("$z").unwrap();
            let x = text.find("$x").unwrap();
            let z2 = text.rfind("$z").unwrap();
            let (a, p) = make("a =", z);
            let (b, xp) = make("b =", x);
            let (c, p2) = make("c =", z2);
            let first = Expr {
                span: a.span.through(p.span).unwrap(),
                kind: ExprKind::Compare(Compare::Eq, a, p),
                first: 0,
            };
            let second = Expr {
                span: b.span.through(xp.span).unwrap(),
                kind: ExprKind::Compare(Compare::Eq, b, xp),
                first: 1,
            };
            let third = Expr {
                span: first.span.through(second.span).unwrap(),
                kind: ExprKind::Or(0, 1),
                first: 0,
            };
            let fourth = Expr {
                span: c.span.through(p2.span).unwrap(),
                kind: ExprKind::Compare(Compare::Eq, c, p2),
                first: 3,
            };
            let root = Expr {
                span: third.span.through(fourth.span).unwrap(),
                kind: ExprKind::Or(2, 3),
                first: 0,
            };
            let nodes = [first, second, third, fourth, root];
            let fields = [name(s, "out")];
            let parsed = LocalRead::from_syntax(s, name(s, "t"), &fields, &nodes).unwrap();
            let q = bounds();
            let ledger = ResourceLedger::new(q);
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            preflight(&parsed, &mut g).unwrap();
            let yes = Value::Boolean(true);
            let no = Value::Boolean(false);
            let domain = Domain {
                declared: DeclaredType::Boolean,
                nullable: false,
            };
            let supplied = [
                NamedArgument {
                    name: "x",
                    domain,
                    value: &no,
                },
                NamedArgument {
                    name: "z",
                    domain,
                    value: &yes,
                },
            ];
            let m = Materialized::new(&parsed, &supplied, &mut g).unwrap();
            assert_eq!(m.names.as_slice(), &["z", "x"]);
            assert_eq!(m.slot(p, &mut g).unwrap(), 1);
            assert_eq!(m.slot(xp, &mut g).unwrap(), 2);
            assert_eq!(m.slot(p2, &mut g).unwrap(), 1);
            assert!(core::ptr::eq(m.arguments.as_slice()[0].value, &yes));
            m.release_checked().unwrap();
            let wrong = [
                NamedArgument {
                    name: "x",
                    domain,
                    value: &no,
                },
                NamedArgument {
                    name: "Z",
                    domain,
                    value: &yes,
                },
            ];
            assert!(Materialized::new(&parsed, &wrong, &mut g).is_err());
        }
    }
}

// Independent shape validation: do not infer grammar from a public neutral
// carrier. K1 has fixed syntax extent; no AST traversal or relation scan.
#[cfg(feature = "sdl-k1-local")]
pub(crate) mod k1 {
    use crate::{
        expression::invalid,
        parameter::count,
        statement::K1Statement,
        validation::language_values::{coefficient, text_literal},
    };
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_language_api::{AtomKind, Edition, LocalLookup, Name, Source, SourceRange};
    use samueldb_model::{ModelDescriptor, ModelKind, ObjectHandle};
    use samueldb_resource::RequestGrant;
    use samueldb_types::{DeclaredType, Value};
    fn denied() -> G1vError {
        G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
    }
    fn is_ws(c: char) -> bool {
        matches!(c, ' ' | '\t' | '\r' | '\n')
    }
    fn trim(s: &str) -> &str {
        s.trim_matches(is_ws)
    }
    fn leading_ws(s: &str) -> bool {
        s.chars().next().is_some_and(is_ws)
    }
    fn trailing_ws(s: &str) -> bool {
        s.chars().next_back().is_some_and(is_ws)
    }
    fn bare(s: &str) -> bool {
        let mut b = s.bytes();
        b.next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
            && b.all(|c| c.is_ascii_alphanumeric() || c == b'_')
    }
    fn keyword(s: &str) -> bool {
        [
            "FROM", "SELECT", "WHERE", "ORDER", "BY", "ASC", "LIMIT", "AND", "OR", "NOT", "IS",
            "TRUE", "FALSE", "NULL", "INT", "DEC", "RAT", "LOOKUP", "KEY", "RETURN", "VALUE",
        ]
        .iter()
        .any(|k| s.eq_ignore_ascii_case(k))
    }
    fn quoted(raw: &str, delimiter: u8, reject_nul: bool) -> bool {
        let bytes = raw.as_bytes();
        if bytes.len() < 2 || bytes.first() != Some(&delimiter) || bytes.last() != Some(&delimiter)
        {
            return false;
        }
        let mut inner = bytes[1..bytes.len() - 1].iter().copied();
        while let Some(b) = inner.next() {
            if (reject_nul && b == 0) || (b == delimiter && inner.next() != Some(delimiter)) {
                return false;
            }
        }
        true
    }
    fn raw<'s>(source: Source<'s>, span: SourceRange<'s>) -> Result<&'s str> {
        if !span.source_matches(source) {
            return Err(invalid());
        }
        Ok(span.raw())
    }
    fn segment(source: Source<'_>, a: usize, b: usize) -> Result<&str> {
        source.text().get(a..b).ok_or_else(invalid)
    }
    fn suffix_valid(s: &str) -> bool {
        let tail = s.trim_start_matches(is_ws);
        let Some(ret) = tail.get(..6) else {
            return false;
        };
        if !ret.eq_ignore_ascii_case("RETURN") {
            return false;
        }
        let rest = &tail[6..];
        if !leading_ws(rest) {
            return false;
        }
        let rest = rest.trim_start_matches(is_ws);
        let Some(value) = rest.get(..5) else {
            return false;
        };
        if !value.eq_ignore_ascii_case("VALUE") {
            return false;
        }
        let rest = trim(&rest[5..]);
        rest.is_empty() || rest == ";"
    }
    fn key_domain(lookup: &LocalLookup<'_>) -> Result<Option<DeclaredType>> {
        Ok(match lookup.key().kind {
            AtomKind::Int => Some(DeclaredType::Integer),
            AtomKind::Text => Some(DeclaredType::Text),
            AtomKind::Parameter => None,
            _ => return Err(invalid()),
        })
    }

    /// Verify exact full source, token boundaries, same-source spans and one
    /// key atom. All bounded lexical work is paid by the original owner.
    pub(super) fn shape(lookup: &LocalLookup<'_>, g: &mut RequestGrant<'_>) -> Result<()> {
        if lookup.profile() != "sdl-k1-local" || lookup.edition() != Edition::Sdl01 {
            return Err(invalid());
        }
        let source = lookup.source();
        let len = count(source.text().len())?;
        g.check_input_bytes(len)?;
        // Constant number of independent lexical checks; original input
        // spans are immutable and all offsets are UTF-8 checked.
        g.consume_work(
            len.checked_mul(3)
                .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?,
        )?;
        let name = lookup.namespace();
        let key = lookup.key();
        let name_raw = raw(source, name.span)?;
        if if name.quoted {
            name_raw.len() <= 2 || !quoted(name_raw, b'`', true)
        } else {
            !bare(name_raw) || keyword(name_raw)
        } {
            return Err(invalid());
        }
        let (na, nb) = name.span.offsets();
        let (ka, kb) = key.span.offsets();
        let prefix = segment(source, 0, na)?;
        if !trim(prefix).eq_ignore_ascii_case("LOOKUP") || (!name.quoted && !trailing_ws(prefix)) {
            return Err(invalid());
        }
        let sep = segment(source, nb, ka)?;
        if !trim(sep).eq_ignore_ascii_case("KEY")
            || (!name.quoted && !leading_ws(sep))
            || (matches!(key.kind, AtomKind::Int) && !trailing_ws(sep))
        {
            return Err(invalid());
        }
        let suffix = segment(source, kb, source.text().len())?;
        if !suffix_valid(suffix) || (matches!(key.kind, AtomKind::Parameter) && !leading_ws(suffix))
        {
            return Err(invalid());
        }
        let key_raw = raw(source, key.span)?;
        let body = key.body.ok_or_else(invalid)?;
        let body_raw = raw(source, body)?;
        let (a, b) = key.span.offsets();
        let (c, d) = body.offsets();
        let valid = match key.kind {
            AtomKind::Parameter => {
                key_raw.starts_with('$') && bare(body_raw) && a.checked_add(1) == Some(c) && d == b
            }
            AtomKind::Text => {
                quoted(key_raw, b'"', false)
                    && a.checked_add(1) == Some(c)
                    && d.checked_add(1) == Some(b)
            }
            AtomKind::Int => {
                let left = c.checked_sub(1).ok_or_else(invalid)?;
                let right = d.checked_add(1).ok_or_else(invalid)?;
                let tag = segment(source, a, left)?;
                let open = segment(source, left, c)?;
                let close = segment(source, d, right)?;
                let digits = body_raw.strip_prefix('-').unwrap_or(body_raw);
                tag.trim_end_matches(is_ws).eq_ignore_ascii_case("INT")
                    && open == "\""
                    && close == "\""
                    && right == b
                    && !digits.is_empty()
                    && digits.bytes().all(|x| x.is_ascii_digit())
            }
            _ => false,
        };
        if valid {
            Ok(())
        } else {
            Err(invalid())
        }
    }

    pub(crate) fn preflight<'a>(
        request: &K1Statement<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        shape(request.lookup, g)?;
        let expected = key_domain(request.lookup)?;
        match (expected, request.arguments) {
            (Some(_), []) => Ok(()),
            (None, [arg]) => {
                let name = request.lookup.key().body.ok_or_else(invalid)?.raw();
                g.consume_work(count(arg.name.len())?)?;
                if name != arg.name
                    || !matches!(
                        arg.domain.declared,
                        DeclaredType::Integer | DeclaredType::Text | DeclaredType::Bytes
                    )
                    || arg.domain.nullable
                    || arg.value.declared_type() != Some(arg.domain.declared)
                {
                    return Err(invalid());
                }
                if !arg.value.same_ledger(g) {
                    return Err(denied());
                }
                Ok(())
            }
            _ => Err(invalid()),
        }
    }

    // Borrow exact owner-issued descriptor only. No additional Catalog lookup,
    // provider Get, namespace discovery or unauthorized name escapes here.
    fn name_matches(name: Name<'_>, actual: &[u8], g: &mut RequestGrant<'_>) -> Result<bool> {
        let raw = name.span.raw();
        g.consume_work(count(raw.len())?)?;
        g.consume_work(count(actual.len())?)?;
        if !name.quoted {
            return Ok(raw.len() == actual.len()
                && raw
                    .bytes()
                    .zip(actual)
                    .all(|(x, y)| x.to_ascii_lowercase() == *y));
        }
        let bytes = raw
            .as_bytes()
            .get(1..raw.len().checked_sub(1).ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        let mut b = bytes.iter().copied();
        let mut target = actual.iter().copied();
        let mut ok = true;
        while let Some(c) = b.next() {
            if c == b'`' && b.next() != Some(b'`') {
                return Err(invalid());
            }
            ok &= target.next() == Some(c);
        }
        Ok(ok && target.next().is_none())
    }
    pub(crate) fn bind_key<'a>(
        request: &K1Statement<'_, 'a>,
        descriptor: &ModelDescriptor<'_, '_, 'a>,
        handle: &ObjectHandle<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Value<'a>> {
        preflight(request, g)?;
        if handle.kind() != ModelKind::Kv
            || handle.id().bytes() != request.expected_id
            || handle.captured_epoch() != descriptor.view().captured_epoch()
            || descriptor.kv().is_none()
            || descriptor.view().id().bytes() != request.expected_id
            || !name_matches(
                request.lookup.namespace(),
                descriptor.view().name_bytes(),
                g,
            )?
        {
            return Err(denied());
        }
        let key = descriptor.key_descriptor()?;
        let declared = key.declared();
        if !matches!(
            declared,
            DeclaredType::Integer | DeclaredType::Text | DeclaredType::Bytes
        ) || key.allows_null()
        {
            return Err(invalid());
        }
        let expected = key_domain(request.lookup)?
            .or_else(|| request.arguments.first().map(|a| a.domain.declared));
        if expected != Some(declared) {
            return Err(invalid());
        }
        let atom = request.lookup.key();
        let value = match atom.kind {
            AtomKind::Int => Value::Integer(coefficient(atom.body.ok_or_else(invalid)?.raw(), g)?),
            AtomKind::Text => Value::Text(text_literal(atom.span.raw(), b'"', false, g)?),
            AtomKind::Parameter => request
                .arguments
                .first()
                .ok_or_else(invalid)?
                .value
                .copy_charged(g)?,
            _ => return Err(invalid()),
        };
        if let Err(e) = descriptor.validate_key(&value, g) {
            value.release_checked()?;
            return Err(e);
        }
        Ok(value)
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::{K1Intent, K1NamedArgument, K1Statement, Q0Domain};
        use samueldb_language_api::{Atom, Name, Source};
        use samueldb_numeric::BigInt;
        use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
        use samueldb_types::{CheckedBytes, CheckedText};
        fn budget() -> Quantities {
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::InputBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000)
        }
        fn neutral<'s>(
            s: &'s str,
            name: (usize, usize),
            quoted: bool,
            key: (usize, usize),
            body: (usize, usize),
            kind: AtomKind<'s>,
        ) -> LocalLookup<'s> {
            let source = Source::new(s);
            let namespace = Name {
                span: source.range(name.0, name.1).unwrap(),
                quoted,
            };
            let key = Atom {
                kind,
                span: source.range(key.0, key.1).unwrap(),
                body: source.range(body.0, body.1),
            };
            LocalLookup::from_syntax(source, namespace, key).unwrap()
        }
        #[test]
        fn k1_query_revalidates_exact_full_neutral_shape_not_only_spans() {
            let owner = ResourceLedger::new(budget());
            let mut g = owner.admit(Estimate::known(budget())).unwrap();
            let valid = neutral(
                "LOOKUP t KEY $a RETURN VALUE;",
                (7, 8),
                false,
                (13, 15),
                (14, 15),
                AtomKind::Parameter,
            );
            assert!(shape(&valid, &mut g).is_ok());
            for source in [
                "LOOKUP t KEY $a RETURN VALUE; LOOKUP other KEY $b RETURN VALUE",
                "LOOKUP t KEY $a RETURN VALUE LIMIT 0",
                "LOOKUP t KEY $a RETURN VALUE;;",
                "LOOKUP t KEY $aRETURN VALUE",
                "LOOKUP t KEY $a RETURNVALUES",
                "LOOKUP t KEY $a RETURN VALUE -- comment",
                "LOOKUP t KEY $a RETURN VALUE ",
            ] {
                let forged = neutral(
                    source,
                    (7, 8),
                    false,
                    (13, 15),
                    (14, 15),
                    AtomKind::Parameter,
                );
                assert_eq!(
                    shape(&forged, &mut g).unwrap_err().code(),
                    ErrorCode::InvalidValue,
                    "{source}"
                );
            }
            let spoof = neutral(
                "LOOKUP t KEY $a RETURN VALUE",
                (7, 8),
                false,
                (13, 15),
                (14, 15),
                AtomKind::Text,
            );
            assert!(shape(&spoof, &mut g).is_err());
            let spoof_body = neutral(
                "LOOKUP t KEY $ab RETURN VALUE",
                (7, 8),
                false,
                (13, 16),
                (14, 15),
                AtomKind::Parameter,
            );
            assert!(shape(&spoof_body, &mut g).is_err());
            let quoted = neutral(
                "LOOKUP `a``b` KEY \"é\"\"z\" RETURN VALUE",
                (7, 13),
                true,
                (18, 25),
                (19, 24),
                AtomKind::Text,
            );
            assert!(shape(&quoted, &mut g).is_ok());
            assert!(name_matches(quoted.namespace(), b"a`b", &mut g).unwrap());
            assert!(!name_matches(quoted.namespace(), b"A`b", &mut g).unwrap());
        }
        #[test]
        fn k1_query_requires_one_exact_named_nonnull_owned_typed_key() {
            let owner = ResourceLedger::new(budget());
            let foreign = ResourceLedger::new(budget());
            let mut g = owner.admit(Estimate::known(budget())).unwrap();
            let mut f = foreign.admit(Estimate::known(budget())).unwrap();
            let neutral = neutral(
                "LOOKUP t KEY $Key RETURN VALUE",
                (7, 8),
                false,
                (13, 17),
                (14, 17),
                AtomKind::Parameter,
            );
            let int = Value::Integer(BigInt::from_i64(9007199254740993, &mut g).unwrap());
            let bytes = Value::Bytes(CheckedBytes::from_bytes(&[], &mut g).unwrap());
            let foreign_value = Value::Text(CheckedText::from_str("t", &mut f).unwrap());
            let bool_value = Value::Boolean(true);
            let null = Value::Null;
            let named = |name, value, declared, nullable| K1NamedArgument {
                name,
                value,
                domain: Q0Domain { declared, nullable },
            };
            let intent = K1Intent::from_selector("sdl-k1-local").unwrap();
            macro_rules! check {
                ($args:expr) => {{
                    let args = $args;
                    let req = K1Statement::from_sdl_k1_neutral(
                        intent,
                        2_u128.to_be_bytes(),
                        &neutral,
                        args,
                    )
                    .unwrap();
                    preflight(&req, &mut g)
                }};
            }
            assert!(check!(&[named("Key", &int, DeclaredType::Integer, false)]).is_ok());
            assert!(check!(&[named("Key", &bytes, DeclaredType::Bytes, false)]).is_ok());
            assert!(check!(&[]).is_err());
            assert!(check!(&[named("key", &int, DeclaredType::Integer, false)]).is_err());
            assert!(check!(&[
                named("Key", &int, DeclaredType::Integer, false),
                named("Key", &int, DeclaredType::Integer, false)
            ])
            .is_err());
            assert!(check!(&[named("Key", &null, DeclaredType::Integer, true)]).is_err());
            assert!(check!(&[named("Key", &bool_value, DeclaredType::Boolean, false)]).is_err());
            assert!(check!(&[named("Key", &bytes, DeclaredType::Text, false)]).is_err());
            assert_eq!(
                check!(&[named("Key", &foreign_value, DeclaredType::Text, false)])
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
        }
    }
}
