//! Exact same-edition token presentation, with no execution or source mutation.
use crate::{
    lexer::{Kind, Lexer},
    parser::{overflow, resource, Result},
    Parsed,
};
use samueldb_language_api::{Atom, AtomKind, ExprKind, Name, Source};
use samueldb_resource::{ChargedBuffer, RequestGrant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TokenMap {
    pub source: (usize, usize),
    pub formatted: (usize, usize),
}
pub struct Formatted<'s, 'g> {
    source: Source<'s>,
    text: ChargedBuffer<'g, Vec<u8>>,
    map: ChargedBuffer<'g, Vec<TokenMap>>,
}
impl<'s> Formatted<'s, '_> {
    pub fn source(&self) -> Source<'s> {
        self.source
    }
    pub fn text(&self) -> &str {
        core::str::from_utf8(self.text.as_slice()).expect("copied complete UTF-8 tokens")
    }
    pub fn map(&self) -> &[TokenMap] {
        self.map.as_slice()
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.text.release_checked().and(self.map.release_checked())
    }
}
fn ulen<'s>(x: usize) -> Result<'s, u64> {
    u64::try_from(x).map_err(|_| overflow())
}
fn same_name(a: Name<'_>, b: Name<'_>) -> bool {
    a.quoted == b.quoted && a.span.raw() == b.span.raw()
}
fn same_atom(a: Atom<'_>, b: Atom<'_>) -> bool {
    let kind = match (a.kind, b.kind) {
        (AtomKind::Field(x), AtomKind::Field(y)) => same_name(x, y),
        (x, y) => core::mem::discriminant(&x) == core::mem::discriminant(&y),
    };
    kind && a.body.map(|x| x.raw()) == b.body.map(|x| x.raw())
}
fn same_expr(a: ExprKind<'_>, b: ExprKind<'_>) -> bool {
    match (a, b) {
        (ExprKind::Bool(x), ExprKind::Bool(y)) => same_atom(x, y),
        (ExprKind::IsNull(x, n), ExprKind::IsNull(y, m)) => n == m && same_atom(x, y),
        (ExprKind::Compare(o, x, y), ExprKind::Compare(p, u, v)) => {
            o == p && same_atom(x, u) && same_atom(y, v)
        }
        (ExprKind::Not(x), ExprKind::Not(y)) => x == y,
        (ExprKind::And(x, y), ExprKind::And(u, v)) | (ExprKind::Or(x, y), ExprKind::Or(u, v)) => {
            x == u && y == v
        }
        _ => false,
    }
}
fn same_ast(a: &Parsed<'_, '_>, b: &Parsed<'_, '_>) -> bool {
    let (ap, bp) = (a.projection.as_slice(), b.projection.as_slice());
    let (ae, be) = (a.predicate.as_slice(), b.predicate.as_slice());
    same_name(a.relation, b.relation)
        && ap.len() == bp.len()
        && ap.iter().zip(bp).all(|(x, y)| same_name(*x, *y))
        && ae.len() == be.len()
        && ae
            .iter()
            .zip(be)
            .all(|(x, y)| x.first == y.first && same_expr(x.kind, y.kind))
        && a.order.is_some() == b.order.is_some()
        && a.limit.is_some() == b.limit.is_some()
}
fn separate(prior: Option<Kind>, next: Kind) -> bool {
    prior.is_some_and(|p| p != Kind::Open)
        && !matches!(next, Kind::Comma | Kind::Semi | Kind::Close)
}
pub fn format_sdl_q0<'s, 'g>(
    input: &'s str,
    g: &mut RequestGrant<'g>,
) -> Result<'s, Formatted<'s, 'g>> {
    let parsed = crate::parse_sdl0(input, g)?;
    let source = Source::new(input);
    let mut count = 0usize;
    let mut bytes = 1usize;
    let mut prior = None;
    let mut lex = Lexer::new(source);
    g.consume_work(ulen(input.len())?).map_err(resource)?;
    loop {
        g.consume_work(1).map_err(resource)?;
        let t = lex.next()?;
        if t.kind == Kind::Eof {
            break;
        }
        count = count.checked_add(1).ok_or_else(overflow)?;
        bytes = bytes
            .checked_add(t.span.raw().len())
            .and_then(|x| x.checked_add(usize::from(separate(prior, t.kind))))
            .ok_or_else(overflow)?;
        prior = Some(t.kind);
    }
    let mut text = g.try_retained_vector(ulen(bytes)?).map_err(resource)?;
    let mut map = g.try_retained_vector(ulen(count)?).map_err(resource)?;
    g.consume_work(
        ulen(input.len())?
            .checked_add(ulen(bytes)?)
            .ok_or_else(overflow)?,
    )
    .map_err(resource)?;
    let mut lex = Lexer::new(source);
    prior = None;
    loop {
        let t = lex.next()?;
        if t.kind == Kind::Eof {
            break;
        }
        if separate(prior, t.kind) {
            text.try_push(b' ').map_err(resource)?;
        }
        let start = text.as_slice().len();
        for &b in t.span.raw().as_bytes() {
            text.try_push(b).map_err(resource)?;
        }
        map.try_push(TokenMap {
            source: t.span.offsets(),
            formatted: (start, text.as_slice().len()),
        })
        .map_err(resource)?;
        prior = Some(t.kind);
    }
    text.try_push(b'\n').map_err(resource)?;
    let output = core::str::from_utf8(text.as_slice()).expect("complete UTF-8 lexemes");
    let error = || {
        samueldb_language_api::Diagnostic::syntax(
            source.range(0, input.len()).expect("entire source"),
        )
    };
    let reparsed = crate::parse_sdl0(output, g).map_err(|e| {
        if e.kind() == samueldb_language_api::DiagnosticKind::Resource {
            resource(e.error())
        } else {
            error()
        }
    })?;
    g.consume_work(
        ulen(input.len())?
            .checked_add(ulen(output.len())?)
            .and_then(|x| x.checked_mul(2))
            .ok_or_else(overflow)?,
    )
    .map_err(resource)?;
    let mut a = Lexer::new(source);
    let mut b = Lexer::new(Source::new(output));
    let mut equivalent = same_ast(&parsed, &reparsed);
    loop {
        let x = a.next()?;
        let y = b.next().map_err(|_| error())?;
        if x.kind != y.kind || x.span.raw() != y.span.raw() {
            equivalent = false;
            break;
        }
        if x.kind == Kind::Eof {
            break;
        }
    }
    reparsed.release_checked().map_err(resource)?;
    parsed.release_checked().map_err(resource)?;
    if !equivalent {
        return Err(error());
    }
    g.consume_work(1).map_err(resource)?;
    Ok(Formatted { source, text, map })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn exact_layout_idempotent_original_mapping_and_refusal() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000000)
            .with(Dimension::RetainedBytes, 1000000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::NestingDepth, 100);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let src = " FROM items\tWHERE (price=DEC \"1.2300\") SELECT label , id ; ";
        let v = format_sdl_q0(src, &mut g).unwrap();
        assert_eq!(
            v.text(),
            "FROM items WHERE (price = DEC \"1.2300\") SELECT label, id;\n"
        );
        for m in v.map() {
            assert_eq!(
                &src[m.source.0..m.source.1],
                &v.text()[m.formatted.0..m.formatted.1]
            );
        }
        let again = format_sdl_q0(v.text(), &mut g).unwrap();
        assert_eq!(again.text(), v.text());
        again.release_checked().unwrap();
        v.release_checked().unwrap();
        assert!(format_sdl_q0("FROM items SELECT id; FROM items SELECT id", &mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
#[cfg(all(test, feature = "sdl-fmt1-q0-syntax"))]
#[path = "../../../../tests/integration/sdl_editor_and_migration_profiles.rs"]
mod editor_fixture;
