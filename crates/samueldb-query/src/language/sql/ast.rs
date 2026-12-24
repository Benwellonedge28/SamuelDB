//! Inert borrowed SQL syntax; never owns binding or any execution capability.
use super::SqlError;
use crate::Q0CompareOp;
use samueldb_resource::{ChargedBuffer, RequestGrant};

/// Original, zero-based half-open UTF-8 byte coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
impl Span {
    pub(super) const fn through(self, end: Self) -> Self {
        Self {
            start: self.start,
            end: end.end,
        }
    }

    /// Returns the original slice only for valid boundary coordinates.
    pub fn raw(self, source: &str) -> Option<&str> {
        source.get(self.start..self.end)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Identifier {
    /// Entire original token including delimiters for quoted identifiers.
    pub span: Span,
    pub quoted: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AtomKind {
    Identifier(Identifier),
    #[cfg(feature = "sqlj1-local")]
    Qualified(QualifiedField),
    Parameter,
    Integer,
    Decimal,
    Text,
    True,
    False,
    Null,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Atom {
    pub kind: AtomKind,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExprKind {
    Bool(Atom),
    IsNull(Atom, bool),
    Compare(Q0CompareOp, Atom, Atom),
    Not(usize),
    And(usize, usize),
    Or(usize, usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "sql0-q0")]
pub enum Projection<'a> {
    Names(&'a [Identifier]),
    Star(Span),
}

/// Complete, syntactically valid SQL0 shape. Each predicate index points
/// strictly backward in postorder, and the final index is the root.
/// Retains no stable IDs, owner metadata, authorization, plan, or result.
#[cfg(feature = "sql0-q0")]
pub struct ParsedSql<'text, 'ledger> {
    pub(super) source: &'text str,
    pub(super) relation: Identifier,
    pub(super) names: ChargedBuffer<'ledger, Vec<Identifier>>,
    pub(super) star: Option<Span>,
    pub(super) expressions: ChargedBuffer<'ledger, Vec<Expr>>,
    pub(super) order: Option<(Identifier, Option<Span>, Span)>,
    pub(super) limit: Option<(Span, Span)>,
    pub(super) semicolon: Option<Span>,
}
#[cfg(feature = "sql0-q0")]
impl<'text, 'ledger> ParsedSql<'text, 'ledger> {
    pub fn source(&self) -> &'text str {
        self.source
    }
    pub fn relation(&self) -> Identifier {
        self.relation
    }
    pub fn projection(&self) -> Projection<'_> {
        match self.star {
            Some(span) => Projection::Star(span),
            None => Projection::Names(self.names.as_slice()),
        }
    }
    pub fn predicates(&self) -> &[Expr] {
        self.expressions.as_slice()
    }
    pub fn order(&self) -> Option<(Identifier, bool)> {
        self.order.map(|(name, asc, _)| (name, asc.is_some()))
    }
    pub fn order_clause_span(&self) -> Option<Span> {
        self.order
            .map(|(name, asc, start)| start.through(asc.unwrap_or(name.span)))
    }
    pub fn limit(&self) -> Option<Span> {
        self.limit.map(|(value, _)| value)
    }
    pub fn limit_clause_span(&self) -> Option<Span> {
        self.limit.map(|(value, start)| start.through(value))
    }
    pub fn semicolon(&self) -> Option<Span> {
        self.semicolon
    }
    /// Verify both syntax allocation tickets belong to the original
    /// resource ledger. This makes no claim of attempt authorization.
    #[cfg(any(feature = "sql0-q0", test))]
    pub(crate) fn same_ledger(&self, grant: &RequestGrant<'ledger>) -> bool {
        self.names.same_ledger(grant) && self.expressions.same_ledger(grant)
    }
    /// Eligibility classification only. It must precede descriptor access.
    pub fn eligible_q0(&self) -> Result<(), SqlError> {
        if let Some(span) = self
            .star
            .or(self.order_clause_span())
            .or(self.limit_clause_span())
        {
            return Err(SqlError::Unsupported(span));
        }
        Ok(())
    }
    /// Settle both independent charged syntax buffers after use. This proves
    /// only syntax-buffer disposal, never query result/transaction custody.
    pub fn release_checked(self) -> Result<(), SqlError> {
        let names = self.names.release_checked();
        let expressions = self.expressions.release_checked();
        names?;
        expressions?;
        Ok(())
    }
}

/// Exact source qualification; carries no role or catalog authority.
#[cfg(feature = "sqlj1-local")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QualifiedField {
    pub role: Identifier,
    pub field: Identifier,
    pub span: Span,
}
#[cfg(feature = "sqlj1-local")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JoinRole {
    pub relation: Identifier,
    pub alias: Identifier,
}
#[cfg(feature = "sqlj1-local")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JoinKind {
    Inner,
    Left,
}

/// Complete inert SQL-J1 syntax. Residual and WHERE each use independent
/// postorder arrays; no catalog identity or join authority is represented.
#[cfg(feature = "sqlj1-local")]
pub struct ParsedJoin<'text, 'ledger> {
    pub(super) source: &'text str,
    pub(super) left: JoinRole,
    pub(super) right: JoinRole,
    pub(super) kind: JoinKind,
    pub(super) names: ChargedBuffer<'ledger, Vec<QualifiedField>>,
    pub(super) equality: (QualifiedField, QualifiedField),
    pub(super) residual: ChargedBuffer<'ledger, Vec<Expr>>,
    pub(super) expressions: ChargedBuffer<'ledger, Vec<Expr>>,
    pub(super) order: Option<Span>,
    pub(super) limit: Option<Span>,
    pub(super) semicolon: Option<Span>,
}
#[cfg(feature = "sqlj1-local")]
impl<'text, 'ledger> ParsedJoin<'text, 'ledger> {
    pub fn source(&self) -> &'text str {
        self.source
    }
    pub fn left(&self) -> JoinRole {
        self.left
    }
    pub fn right(&self) -> JoinRole {
        self.right
    }
    pub fn kind(&self) -> JoinKind {
        self.kind
    }
    pub fn projection(&self) -> &[QualifiedField] {
        self.names.as_slice()
    }
    pub fn equality(&self) -> (QualifiedField, QualifiedField) {
        self.equality
    }
    pub fn residual(&self) -> &[Expr] {
        self.residual.as_slice()
    }
    pub fn predicates(&self) -> &[Expr] {
        self.expressions.as_slice()
    }
    pub fn order_clause_span(&self) -> Option<Span> {
        self.order
    }
    pub fn limit_clause_span(&self) -> Option<Span> {
        self.limit
    }
    pub fn semicolon(&self) -> Option<Span> {
        self.semicolon
    }
    pub(crate) fn same_ledger(&self, grant: &RequestGrant<'ledger>) -> bool {
        self.names.same_ledger(grant)
            && self.residual.same_ledger(grant)
            && self.expressions.same_ledger(grant)
    }
    pub fn eligible_local(&self) -> Result<(), SqlError> {
        if let Some(span) = self.order.or(self.limit) {
            return Err(SqlError::Unsupported(span));
        }
        Ok(())
    }
    pub fn release_checked(self) -> Result<(), SqlError> {
        let names = self.names.release_checked();
        let residual = self.residual.release_checked();
        let expressions = self.expressions.release_checked();
        names?;
        residual?;
        expressions?;
        Ok(())
    }
}
