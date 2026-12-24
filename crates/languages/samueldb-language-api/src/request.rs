//! Neutral syntax-only borrowed carrier; Query independently revalidates all
//! shape, lexical ranges, typed values and roles before dispatch.
#[cfg(feature = "neutral-sdl-k1-local")]
pub use crate::surface::LocalLookup;
#[cfg(any(
    feature = "neutral-sdl0-q0",
    any(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax",
        feature = "neutral-sdl-w1-syntax"
    )
))]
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
        if !valid_predicates(source, predicates) {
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

#[cfg(any(
    feature = "neutral-sdl0-q0",
    any(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax",
        feature = "neutral-sdl-w1-syntax"
    )
))]
fn contains(outer: SourceRange<'_>, inner: SourceRange<'_>, source: Source<'_>) -> bool {
    let (a, b) = outer.offsets();
    let (c, d) = inner.offsets();
    outer.source_matches(source) && inner.source_matches(source) && a <= c && d <= b
}
#[cfg(any(
    feature = "neutral-sdl0-q0",
    any(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax",
        feature = "neutral-sdl-w1-syntax"
    )
))]
fn atom_ok(a: Atom<'_>, expr: SourceRange<'_>, source: Source<'_>) -> bool {
    if !contains(expr, a.span, source) {
        return false;
    }
    match a.kind {
        #[cfg(feature = "neutral-sdl-g1-syntax")]
        AtomKind::GraphField(f) => {
            f.source_matches(source) && f.span.offsets() == a.span.offsets() && a.body.is_none()
        }
        #[cfg(feature = "neutral-sdl-d1-syntax")]
        AtomKind::DocumentPath(f) => {
            f.source_matches(source) && f.span.offsets() == a.span.offsets() && a.body.is_none()
        }
        #[cfg(feature = "neutral-sdl-pol1-syntax")]
        AtomKind::Context(f) => {
            f.source_matches(source) && f.span.offsets() == a.span.offsets() && a.body.is_none()
        }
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

#[cfg(any(
    feature = "neutral-sdl0-q0",
    any(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax",
        feature = "neutral-sdl-w1-syntax"
    )
))]
fn valid_predicates(source: Source<'_>, predicates: &[Expr<'_>]) -> bool {
    for (i, e) in predicates.iter().enumerate() {
        let child = |n: usize| predicates.get(n).filter(|_| n < i);
        let complete = match e.kind {
            #[cfg(any(feature = "neutral-sdl-g1-syntax", feature = "neutral-sdl-d1-syntax"))]
            ExprKind::IsMissing(a, _) => e.first == i && atom_ok(a, e.span, source),
            #[cfg(feature = "neutral-sdl-pol1-syntax")]
            ExprKind::Exists(a) => e.first == i && atom_ok(a, e.span, source),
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
            return false;
        }
    }
    if predicates.last().is_some_and(|e| e.first != 0) {
        return false;
    }

    true
}
#[cfg(any(
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
pub trait SourceBound<'s> {
    fn source_matches(&self, source: Source<'s>) -> bool;
}
#[cfg(any(
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
#[derive(Clone, Copy)]
pub struct NoExtra(u8);
#[cfg(any(
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
impl<'s> SourceBound<'s> for NoExtra {
    fn source_matches(&self, _: Source<'s>) -> bool {
        let _ = self.0;
        false // vacant only, never a supplied extra member
    }
}
#[cfg(any(
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
impl<'s> SourceBound<'s> for Name<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.span.source_matches(s)
    }
}
#[cfg(any(
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
impl<'s> SourceBound<'s> for SourceRange<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        (*self).source_matches(s)
    }
}
/// Borrowed typed neutral syntax only; no source role authority.
#[cfg(any(
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
pub struct SyntaxView<'a, 's, T, E> {
    source: Source<'s>,
    shape: &'a T,
    projection: &'a [Name<'s>],
    predicate: &'a [Expr<'s>],
    extra: &'a [E],
}
#[cfg(any(
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
impl<'a, 's, T: SourceBound<'s>, E: SourceBound<'s>> SyntaxView<'a, 's, T, E> {
    pub fn from_syntax(
        source: Source<'s>,
        shape: &'a T,
        projection: &'a [Name<'s>],
        predicate: &'a [Expr<'s>],
        extra: &'a [E],
    ) -> Option<Self> {
        if !shape.source_matches(source)
            || projection.iter().any(|n| !n.span.source_matches(source))
            || extra.iter().any(|x| !x.source_matches(source))
            || !valid_predicates(source, predicate)
        {
            return None;
        }
        Some(Self {
            source,
            shape,
            projection,
            predicate,
            extra,
        })
    }
    pub fn edition(&self) -> Edition {
        Edition::Sdl01
    }
    pub fn source(&self) -> Source<'s> {
        self.source
    }
    pub fn shape(&self) -> &'a T {
        self.shape
    }
    pub fn projection(&self) -> &'a [Name<'s>] {
        self.projection
    }
    pub fn predicates(&self) -> &'a [Expr<'s>] {
        self.predicate
    }
    pub fn extra(&self) -> &'a [E] {
        self.extra
    }
}
