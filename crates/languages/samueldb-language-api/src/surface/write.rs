//! Inert W1 discriminants and lexical children. Not a transaction or effect.
use crate::{Atom, AtomKind, Expr, ExprKind, Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldType {
    Integer,
    Decimal,
    Rational,
    Text,
    Bytes,
    Boolean,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldConstraint {
    Default,
    PrimaryKey,
    NotNull,
    Null,
}
#[derive(Clone, Copy)]
pub struct FieldDeclaration<'s> {
    pub name: Name<'s>,
    pub field_type: FieldType,
    pub constraint: FieldConstraint,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Arithmetic {
    Add,
    Subtract,
}
#[derive(Clone, Copy)]
pub struct Assignment<'s> {
    pub field: Name<'s>,
    pub left: Atom<'s>,
    pub right: Option<(Arithmetic, Atom<'s>)>,
}
#[derive(Clone, Copy)]
pub struct PointKey<'s> {
    pub field: Name<'s>,
    pub value: Atom<'s>,
}
#[derive(Clone, Copy)]
pub enum WriteShape<'s> {
    Create { collection: Name<'s> },
    Transaction { span: SourceRange<'s> },
}
#[derive(Clone, Copy)]
pub enum WriteExtra<'s> {
    Field(FieldDeclaration<'s>),
    Insert {
        collection: Name<'s>,
        first: usize,
        count: usize,
        span: SourceRange<'s>,
    },
    Update {
        collection: Name<'s>,
        first: usize,
        count: usize,
        key: PointKey<'s>,
        guard_first: usize,
        guard_count: usize,
        span: SourceRange<'s>,
    },
    Delete {
        collection: Name<'s>,
        key: PointKey<'s>,
        guard_first: usize,
        guard_count: usize,
        span: SourceRange<'s>,
    },
    Value(Atom<'s>),
    Assignment(Assignment<'s>),
    Guard(Expr<'s>),
}
fn atom<'s>(a: Atom<'s>, s: Source<'s>) -> bool {
    a.span.source_matches(s)
        && a.body.is_none_or(|b| b.source_matches(s))
        && match a.kind {
            AtomKind::Field(n) => n.source_matches(s),
            _ => true,
        }
}
fn key<'s>(k: PointKey<'s>, s: Source<'s>) -> bool {
    k.field.source_matches(s) && atom(k.value, s) && !matches!(k.value.kind, AtomKind::Field(_))
}
impl<'s> SourceBound<'s> for WriteShape<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        match self {
            Self::Create { collection } => collection.source_matches(s),
            Self::Transaction { span } => span.source_matches(s),
        }
    }
}
impl<'s> SourceBound<'s> for WriteExtra<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        match self {
            Self::Field(f) => f.name.source_matches(s),
            Self::Insert {
                collection,
                first,
                count,
                span,
            } => {
                collection.source_matches(s)
                    && span.source_matches(s)
                    && *count > 0
                    && first.checked_add(*count).is_some()
            }
            Self::Update {
                collection,
                first,
                count,
                key: k,
                guard_first,
                guard_count,
                span,
            } => {
                collection.source_matches(s)
                    && span.source_matches(s)
                    && *count > 0
                    && first.checked_add(*count).is_some()
                    && guard_first.checked_add(*guard_count).is_some()
                    && key(*k, s)
            }
            Self::Delete {
                collection,
                key: k,
                guard_first,
                guard_count,
                span,
            } => {
                collection.source_matches(s)
                    && span.source_matches(s)
                    && guard_first.checked_add(*guard_count).is_some()
                    && key(*k, s)
            }
            Self::Value(a) => atom(*a, s) && !matches!(a.kind, AtomKind::Field(_)),
            Self::Assignment(a) => {
                a.field.source_matches(s)
                    && atom(a.left, s)
                    && a.right.is_none_or(|(_, a)| atom(a, s))
            }
            Self::Guard(e) => {
                e.span.source_matches(s)
                    && match e.kind {
                        ExprKind::Bool(a) | ExprKind::IsNull(a, _) => atom(a, s),
                        ExprKind::Compare(_, a, b) => atom(a, s) && atom(b, s),
                        _ => true,
                    }
            }
        }
    }
}
