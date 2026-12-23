//! Neutral syntax-only borrowed carrier; Query independently revalidates all
//! shape, lexical ranges, typed values and roles before dispatch.
#[cfg(feature = "neutral-sdl-k1-local")]
pub use crate::surface::LocalLookup;
#[cfg(feature = "neutral-sdl0-q0")]
use crate::{Atom, AtomKind, Edition, Expr, ExprKind, Name, Source, SourceRange};
#[cfg(feature = "neutral-sdl0-q0")]
pub struct LocalRead<'a, 's> {
    source: Source<'s>,
    relation: Name<'s>,
    fields: &'a [Name<'s>],
    predicates: &'a [Expr<'s>],
}
#[cfg(feature = "neutral-sdl0-q0")]
impl<'a, 's> LocalRead<'a, 's> {
    /// Inert source-bound view only. Neither construction nor borrow confers
    /// permission, proves backing charge lineage, or replaces owner checks.
    pub fn from_syntax(
        source: Source<'s>,
        relation: Name<'s>,
        fields: &'a [Name<'s>],
        predicates: &'a [Expr<'s>],
    ) -> Option<Self> {
        if fields.is_empty()
            || !relation.span.source_matches(source)
            || fields.iter().any(|n| !n.span.source_matches(source))
            || predicates.iter().any(|e| !e.span.source_matches(source))
        {
            return None;
        }
        for (i, e) in predicates.iter().enumerate() {
            let child = |n: usize| predicates.get(n).filter(|_| n < i);
            let complete = match e.kind {
                ExprKind::Bool(a) | ExprKind::IsNull(a, _) => {
                    e.first == i && atom_ok(a, e.span, source)
                }
                ExprKind::Compare(_, a, b) => {
                    e.first == i
                        && atom_ok(a, e.span, source)
                        && atom_ok(b, e.span, source)
                        && a.span.offsets().1 <= b.span.offsets().0
                }
                ExprKind::Not(n) => {
                    n.checked_add(1) == Some(i)
                        && child(n)
                            .is_some_and(|x| x.first == e.first && contains(e.span, x.span, source))
                }
                ExprKind::And(l, r) | ExprKind::Or(l, r) => {
                    r.checked_add(1) == Some(i)
                        && child(r).is_some_and(|x| {
                            l.checked_add(1) == Some(x.first) && contains(e.span, x.span, source)
                        })
                        && child(l)
                            .is_some_and(|x| x.first == e.first && contains(e.span, x.span, source))
                }
            };
            if !complete {
                return None;
            }
        }
        if predicates.last().is_some_and(|e| e.first != 0) {
            return None;
        }
        Some(Self {
            source,
            relation,
            fields,
            predicates,
        })
    }
    pub const fn edition(&self) -> Edition {
        Edition::Sdl01
    }
    pub const fn source(&self) -> Source<'s> {
        self.source
    }
    pub const fn relation(&self) -> Name<'s> {
        self.relation
    }
    pub const fn projection(&self) -> &'a [Name<'s>] {
        self.fields
    }
    pub const fn predicates(&self) -> &'a [Expr<'s>] {
        self.predicates
    }
}

#[cfg(feature = "neutral-sdl0-q0")]
fn contains(outer: SourceRange<'_>, inner: SourceRange<'_>, source: Source<'_>) -> bool {
    let (a, b) = outer.offsets();
    let (c, d) = inner.offsets();
    outer.source_matches(source) && inner.source_matches(source) && a <= c && d <= b
}
#[cfg(feature = "neutral-sdl0-q0")]
fn atom_ok(a: Atom<'_>, expr: SourceRange<'_>, source: Source<'_>) -> bool {
    if !contains(expr, a.span, source) {
        return false;
    }
    match a.kind {
        AtomKind::Field(name) => {
            name.span.offsets() == a.span.offsets()
                && name.span.source_matches(source)
                && a.body.is_none()
        }
        AtomKind::Int | AtomKind::Dec | AtomKind::Rat | AtomKind::Text | AtomKind::Parameter => {
            a.body.is_some_and(|b| contains(a.span, b, source))
        }
        AtomKind::True | AtomKind::False | AtomKind::Null => a.body.is_none(),
    }
}

#[cfg(all(test, feature = "neutral-sdl0-q0"))]
mod tests {
    use super::*;
    #[test]
    fn neutral_rejects_wrong_source_and_partial_or_forward_tree() {
        let text = String::from("FROM t WHERE a OR b SELECT a");
        let other = text.clone();
        let s = Source::new(&text);
        let stale = Source::new(&other);
        let relation = Name {
            span: s.range(5, 6).unwrap(),
            quoted: false,
        };
        let field = Name {
            span: s.range(27, 28).unwrap(),
            quoted: false,
        };
        let fields = [field];
        assert!(LocalRead::from_syntax(stale, relation, &fields, &[]).is_none());
        let a = s.range(13, 14).unwrap();
        let atom = Atom {
            span: a,
            kind: AtomKind::Field(Name {
                span: a,
                quoted: false,
            }),
            body: None,
        };
        let dangling = Expr {
            span: a,
            kind: ExprKind::Not(1),
            first: 0,
        };
        assert!(LocalRead::from_syntax(s, relation, &fields, &[dangling]).is_none());
        let leaf = Expr {
            span: a,
            kind: ExprKind::Bool(atom),
            first: 0,
        };
        let detached = Expr {
            span: a,
            kind: ExprKind::Bool(atom),
            first: 1,
        };
        assert!(LocalRead::from_syntax(s, relation, &fields, &[leaf, detached]).is_none());
    }
}
