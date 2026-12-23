//! Inert ordered policy rule syntax; no authorization facts or evaluation.
use crate::{Atom, AtomKind, Expr, ExprKind, Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContextKind {
    Subject,
    Resource,
    Request,
    Old,
    New,
}
#[derive(Clone, Copy)]
pub struct ContextRef<'s> {
    pub kind: ContextKind,
    pub name: Name<'s>,
    pub span: SourceRange<'s>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PolicyAction {
    Discover,
    RowRead,
    FieldProject,
    FieldFilter,
    InsertNew,
    UpdateOld,
    UpdateNew,
    DeleteOld,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PolicyEffect {
    Allow,
    Deny,
}
#[derive(Clone, Copy)]
pub enum PolicySubject<'s> {
    Role(SourceRange<'s>),
    Principal(SourceRange<'s>),
}
#[derive(Clone, Copy)]
pub struct PolicyCandidate<'s> {
    pub name: Name<'s>,
    pub target: SourceRange<'s>,
}
#[derive(Clone, Copy)]
pub struct PolicyRule<'s> {
    pub action: PolicyAction,
    pub effect: PolicyEffect,
    pub subject: PolicySubject<'s>,
    pub predicate_first: usize,
    pub predicate_count: usize,
    pub span: SourceRange<'s>,
}
#[derive(Clone, Copy)]
#[allow(clippy::large_enum_variant)] // One charged contiguous vector; no unaccounted per-predicate allocation.
pub enum PolicyExtra<'s> {
    Rule(PolicyRule<'s>),
    Predicate(Expr<'s>),
}
impl<'s> SourceBound<'s> for ContextRef<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.name.source_matches(s) && self.span.source_matches(s)
    }
}
impl<'s> SourceBound<'s> for PolicyCandidate<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.name.source_matches(s) && self.target.source_matches(s)
    }
}
fn atom<'s>(a: Atom<'s>, s: Source<'s>) -> bool {
    a.span.source_matches(s)
        && a.body.is_none_or(|b| b.source_matches(s))
        && match a.kind {
            AtomKind::Context(f) => f.source_matches(s),
            AtomKind::Field(_) => false,
            _ => true,
        }
}
impl<'s> SourceBound<'s> for PolicyExtra<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        match self {
            Self::Rule(r) => {
                r.span.source_matches(s)
                    && r.predicate_first.checked_add(r.predicate_count).is_some()
                    && match r.subject {
                        PolicySubject::Role(x) | PolicySubject::Principal(x) => x.source_matches(s),
                    }
            }
            Self::Predicate(e) => {
                e.span.source_matches(s)
                    && match e.kind {
                        ExprKind::Bool(a) | ExprKind::IsNull(a, _) | ExprKind::Exists(a) => {
                            atom(a, s)
                        }
                        ExprKind::Compare(_, a, b) => atom(a, s) && atom(b, s),
                        _ => true,
                    }
            }
        }
    }
}
