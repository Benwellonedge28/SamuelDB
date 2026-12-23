//! Whole-input SQL0 and SQL-J1 parser. Iterative operator stack; no recursive input stack.
#[cfg(feature = "sql0-q0")]
use super::ast::ParsedSql;
#[cfg(feature = "sqlj1-local")]
use super::ast::{JoinKind, JoinRole, ParsedJoin, QualifiedField};
#[cfg(feature = "sqlj1-local")]
use super::validation::same_spelling;
use super::{
    ast::{Atom, AtomKind, Expr, ExprKind, Identifier, Span},
    lexer::{Kind, Lexer, Token},
    SqlError,
};
use crate::Q0CompareOp;
use samueldb_error::{G1vError, OperationPhase};
use samueldb_resource::{ChargedBuffer, Dimension, RequestGrant};

type Result<T> = core::result::Result<T, SqlError>;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Operator {
    Not,
    And,
    Or,
    Open,
}
impl Operator {
    const fn precedence(self) -> u8 {
        match self {
            Self::Open => 0,
            Self::Or => 1,
            Self::And => 2,
            Self::Not => 3,
        }
    }
}
#[derive(Clone, Copy)]
struct Pending {
    op: Operator,
    span: Span,
}

#[derive(Clone, Copy)]
struct Node {
    index: usize,
    depth: u64,
}

struct Parser<'text, 'g, 'ledger> {
    source: &'text str,
    lexer: Lexer<'text>,
    token: Token,
    grant: &'g mut RequestGrant<'ledger>,
    #[cfg(feature = "sqlj1-local")]
    join: bool,
}

fn overflow() -> SqlError {
    G1vError::checked_bound_overflow(OperationPhase::Admission).into()
}

/// Takes borrowed validated UTF-8. Input and traversal work are charged before
/// lexical inspection. Lex every token needed to establish exact EOF or reject a
/// trailing token, then parse without
/// retaining a second token array. Each new vector has an admitted checked
/// upper bound in token count, with no fixed token or nesting cap.
#[cfg(feature = "sql0-q0")]
pub fn parse_sql0<'text, 'ledger>(
    text: &'text str,
    grant: &mut RequestGrant<'ledger>,
) -> Result<ParsedSql<'text, 'ledger>> {
    let (mut parser, count) = prepare(text, grant, false)?;
    parser.statement(count)
}
#[cfg(feature = "sqlj1-local")]
pub fn parse_sqlj1<'text, 'ledger>(
    text: &'text str,
    grant: &mut RequestGrant<'ledger>,
) -> Result<ParsedJoin<'text, 'ledger>> {
    let (mut parser, count) = prepare(text, grant, true)?;
    parser.join_statement(count)
}

fn selected_lexer(text: &str, join: bool) -> Lexer<'_> {
    #[cfg(feature = "sqlj1-local")]
    if join {
        return Lexer::new_join(text);
    }
    let _ = join;
    Lexer::new(text)
}

fn prepare<'text, 'g, 'ledger>(
    text: &'text str,
    grant: &'g mut RequestGrant<'ledger>,
    join: bool,
) -> Result<(Parser<'text, 'g, 'ledger>, u64)> {
    let bytes = u64::try_from(text.len()).map_err(|_| overflow())?;
    grant.check_input_bytes(bytes)?;
    // A constant number of lexical passes and bounded keyword comparisons.
    grant.consume_work(bytes)?;
    let mut lex = selected_lexer(text, join);
    let mut count = 0u64;
    let mut terminator = false;
    loop {
        grant.consume_work(1)?;
        let token = lex.next()?;
        if token.kind == Kind::Eof {
            break;
        }
        count = count.checked_add(1).ok_or_else(overflow)?;
        if terminator {
            break;
        }
        terminator = token.kind == Kind::Semi;
    }
    grant.consume_work(bytes)?;
    let mut lexer = selected_lexer(text, join);
    let token = lexer.next()?;
    let parser = Parser {
        source: text,
        lexer,
        token,
        grant,
        #[cfg(feature = "sqlj1-local")]
        join,
    };
    Ok((parser, count))
}

impl<'text, 'ledger> Parser<'text, '_, 'ledger> {
    fn check_depth(&self, depth: u64) -> Result<()> {
        if depth > self.grant.held().get(Dimension::NestingDepth) {
            return Err(G1vError::budget_exceeded(OperationPhase::Admission).into());
        }
        Ok(())
    }
    fn stack_depth(&self, ops: &ChargedBuffer<'ledger, Vec<Pending>>) -> Result<()> {
        self.check_depth(
            u64::try_from(ops.as_slice().len())
                .map_err(|_| overflow())?
                .checked_add(1)
                .ok_or_else(overflow)?,
        )
    }
    fn advance(&mut self) -> Result<Token> {
        self.grant.consume_work(1)?;
        let prior = self.token;
        self.token = self.lexer.next()?;
        Ok(prior)
    }
    fn at(&self, kind: Kind) -> bool {
        self.token.kind == kind
    }
    fn take(&mut self, kind: Kind) -> Result<Option<Token>> {
        if self.at(kind) {
            Ok(Some(self.advance()?))
        } else {
            Ok(None)
        }
    }
    fn expect(&mut self, kind: Kind) -> Result<Token> {
        if self.at(kind) {
            self.advance()
        } else {
            Err(self.unexpected())
        }
    }
    fn syntax(&self) -> SqlError {
        SqlError::Syntax(self.token.span)
    }
    fn unexpected(&self) -> SqlError {
        // Recognize out-of-grammar SQL constructs by context. These spellings
        // remain ordinary legal identifiers when an identifier is expected.
        let unsupported = matches!(self.token.kind, Kind::Dot)
            || (self.token.kind == Kind::Identifier(false)
                && self.token.span.raw(self.source).is_some_and(|raw| {
                    [
                        "INSERT",
                        "UPDATE",
                        "DELETE",
                        "CREATE",
                        "DROP",
                        "ALTER",
                        "JOIN",
                        "INNER",
                        "LEFT",
                        "RIGHT",
                        "FULL",
                        "CROSS",
                        "DESC",
                        "AS",
                        "GROUP",
                        "HAVING",
                        "OFFSET",
                        "UNION",
                        "INTERSECT",
                        "EXCEPT",
                        "DISTINCT",
                        "WITH",
                        "EXPLAIN",
                        "SHOW",
                        "PRAGMA",
                        "VALUES",
                        "RETURNING",
                    ]
                    .iter()
                    .any(|word| raw.eq_ignore_ascii_case(word))
                }));
        if unsupported {
            SqlError::Unsupported(self.token.span)
        } else {
            self.syntax()
        }
    }
    fn id(&mut self) -> Result<Identifier> {
        if let Kind::Identifier(quoted) = self.token.kind {
            Ok(Identifier {
                span: self.advance()?.span,
                quoted,
            })
        } else {
            Err(self.unexpected())
        }
    }
    fn atom(&mut self) -> Result<Atom> {
        #[cfg(feature = "sqlj1-local")]
        if self.join && matches!(self.token.kind, Kind::Identifier(_)) {
            let qualified = self.qualified()?;
            return Ok(Atom {
                kind: AtomKind::Qualified(qualified),
                span: qualified.span,
            });
        }
        let kind = match self.token.kind {
            Kind::Identifier(quoted) => AtomKind::Identifier(Identifier {
                span: self.token.span,
                quoted,
            }),
            Kind::Parameter => AtomKind::Parameter,
            Kind::Integer => AtomKind::Integer,
            Kind::Decimal => AtomKind::Decimal,
            Kind::Text => AtomKind::Text,
            Kind::True => AtomKind::True,
            Kind::False => AtomKind::False,
            Kind::Null => AtomKind::Null,
            _ => return Err(self.unexpected()),
        };
        let span = self.advance()?.span;
        // A function call or qualified name cannot be converted to a scalar.
        if matches!(kind, AtomKind::Identifier(_))
            && matches!(self.token.kind, Kind::Open | Kind::Dot)
        {
            return Err(SqlError::Unsupported(self.token.span));
        }
        Ok(Atom { kind, span })
    }
    #[cfg(feature = "sql0-q0")]
    fn statement(&mut self, count: u64) -> Result<ParsedSql<'text, 'ledger>> {
        self.expect(Kind::Select)?;
        let mut names = self.grant.try_retained_vector::<Identifier>(count)?;
        let star = if let Some(t) = self.take(Kind::Star)? {
            Some(t.span)
        } else {
            names.try_push(self.id()?)?;
            while self.take(Kind::Comma)?.is_some() {
                names.try_push(self.id()?)?;
            }
            if self.at(Kind::Open) {
                return Err(SqlError::Unsupported(self.token.span));
            }
            None
        };
        self.expect(Kind::From)?;
        let relation = self.id()?;
        let has_where = self.take(Kind::Where)?.is_some();
        let mut expressions =
            self.grant
                .try_retained_vector::<Expr>(if has_where { count } else { 0 })?;
        if has_where {
            self.predicate(&mut expressions, count, false)?;
        }
        let order = if let Some(start) = self.take(Kind::Order)? {
            self.expect(Kind::By)?;
            let key = self.id()?;
            let asc = self.take(Kind::Asc)?.map(|t| t.span);
            Some((key, asc, start.span))
        } else {
            None
        };
        let limit = if let Some(start) = self.take(Kind::Limit)? {
            // Integer token must be unsigned here, and no host-size narrowing.
            if !self.at(Kind::Integer)
                || self
                    .token
                    .span
                    .raw(self.source)
                    .is_some_and(|raw| raw.starts_with('-'))
            {
                return Err(self.syntax());
            }
            Some((self.advance()?.span, start.span))
        } else {
            None
        };
        let semicolon = self.take(Kind::Semi)?.map(|t| t.span);
        if !self.at(Kind::Eof) {
            // R168 narrower entry never classifies a batch/trailing statement
            // as supported. Its first trailing token is the syntax location.
            return Err(if semicolon.is_some() {
                self.syntax()
            } else {
                self.unexpected()
            });
        }
        Ok(ParsedSql {
            source: self.source,
            relation,
            names,
            star,
            expressions,
            order,
            limit,
            semicolon,
        })
    }

    #[cfg(feature = "sqlj1-local")]
    fn qualified(&mut self) -> Result<QualifiedField> {
        let role = self.id()?;
        if !self.at(Kind::Dot) {
            return Err(SqlError::Unsupported(role.span));
        }
        self.advance()?;
        let field = self.id()?;
        Ok(QualifiedField {
            role,
            field,
            span: role.span.through(field.span),
        })
    }
    #[cfg(feature = "sqlj1-local")]
    fn join_role(&mut self) -> Result<JoinRole> {
        let relation = self.id()?;
        self.expect(Kind::As)?;
        let alias = self.id()?;
        Ok(JoinRole { relation, alias })
    }
    #[cfg(feature = "sqlj1-local")]
    fn join_statement(&mut self, count: u64) -> Result<ParsedJoin<'text, 'ledger>> {
        self.expect(Kind::Select)?;
        if self.at(Kind::Star) {
            return Err(SqlError::Unsupported(self.token.span));
        }
        let mut names = self.grant.try_retained_vector::<QualifiedField>(count)?;
        names.try_push(self.qualified()?)?;
        while self.take(Kind::Comma)?.is_some() {
            names.try_push(self.qualified()?)?;
        }
        self.expect(Kind::From)?;
        let left = self.join_role()?;
        let kind = if self.at(Kind::Inner) {
            self.advance()?;
            JoinKind::Inner
        } else if self.at(Kind::Left) {
            self.advance()?;
            JoinKind::Left
        } else {
            return Err(SqlError::Unsupported(self.token.span));
        };
        self.expect(Kind::Join)?;
        let right = self.join_role()?;
        self.expect(Kind::On)?;
        let a = self.qualified()?;
        self.expect(Kind::Eq)?;
        let b = self.qualified()?;
        let has_residual = self.take(Kind::And)?.is_some();
        let mut residual =
            self.grant
                .try_retained_vector::<Expr>(if has_residual { count } else { 0 })?;
        if has_residual {
            self.expect(Kind::Open)?;
            self.predicate(&mut residual, count, true)?;
            self.expect(Kind::Close)?;
        }
        let has_where = self.take(Kind::Where)?.is_some();
        let mut expressions =
            self.grant
                .try_retained_vector::<Expr>(if has_where { count } else { 0 })?;
        if has_where {
            self.predicate(&mut expressions, count, false)?;
        }
        let order = if let Some(start) = self.take(Kind::Order)? {
            self.expect(Kind::By)?;
            self.qualified()?;
            self.take(Kind::Asc)?;
            self.expect(Kind::Comma)?;
            let right_key = self.qualified()?;
            let end = self.take(Kind::Asc)?.map_or(right_key.span, |t| t.span);
            Some(start.span.through(end))
        } else {
            None
        };
        let limit = if let Some(start) = self.take(Kind::Limit)? {
            if !self.at(Kind::Integer)
                || self
                    .token
                    .span
                    .raw(self.source)
                    .is_some_and(|raw| raw.starts_with('-'))
            {
                return Err(self.syntax());
            }
            Some(start.span.through(self.advance()?.span))
        } else {
            None
        };
        let semicolon = self.take(Kind::Semi)?.map(|t| t.span);
        if !self.at(Kind::Eof) {
            return Err(if semicolon.is_some() {
                self.syntax()
            } else {
                self.unexpected()
            });
        }
        // Syntax-based checks are separate from descriptor-dependent binding.
        if same_spelling(left.alias, right.alias, self.source, self.grant)? {
            return Err(SqlError::Syntax(right.alias.span));
        }
        if same_spelling(a.role, b.role, self.source, self.grant)? {
            return Err(SqlError::Syntax(b.role.span));
        }
        Ok(ParsedJoin {
            source: self.source,
            left,
            right,
            kind,
            names,
            equality: (a, b),
            residual,
            expressions,
            order,
            limit,
            semicolon,
        })
    }
    fn comparison(&mut self) -> Result<Expr> {
        let a = self.atom()?;
        let compare = match self.token.kind {
            Kind::Eq => Some(Q0CompareOp::Eq),
            Kind::Ne => Some(Q0CompareOp::Ne),
            Kind::Lt => Some(Q0CompareOp::Lt),
            Kind::Le => Some(Q0CompareOp::Le),
            Kind::Gt => Some(Q0CompareOp::Gt),
            Kind::Ge => Some(Q0CompareOp::Ge),
            _ => None,
        };
        if let Some(op) = compare {
            self.advance()?;
            let b = self.atom()?;
            Ok(Expr {
                kind: ExprKind::Compare(op, a, b),
                span: a.span.through(b.span),
            })
        } else if self.take(Kind::Is)?.is_some() {
            let negate = self.take(Kind::Not)?.is_some();
            let end = self.expect(Kind::Null)?.span;
            Ok(Expr {
                kind: ExprKind::IsNull(a, negate),
                span: a.span.through(end),
            })
        } else {
            Ok(Expr {
                kind: ExprKind::Bool(a),
                span: a.span,
            })
        }
    }
    fn reduce(
        &mut self,
        pending: Pending,
        stack: &mut ChargedBuffer<'ledger, Vec<Node>>,
        out: &mut ChargedBuffer<'ledger, Vec<Expr>>,
    ) -> Result<()> {
        self.grant.consume_work(1)?;
        let right = pop(stack).ok_or_else(|| self.syntax())?;
        let right_span = out
            .as_slice()
            .get(right.index)
            .ok_or_else(|| self.syntax())?
            .span;
        let (expr, depth) = match pending.op {
            Operator::Not => (
                Expr {
                    kind: ExprKind::Not(right.index),
                    span: pending.span.through(right_span),
                },
                right.depth,
            ),
            Operator::And | Operator::Or => {
                let left = pop(stack).ok_or_else(|| self.syntax())?;
                let left_span = out
                    .as_slice()
                    .get(left.index)
                    .ok_or_else(|| self.syntax())?
                    .span;
                let kind = if pending.op == Operator::And {
                    ExprKind::And(left.index, right.index)
                } else {
                    ExprKind::Or(left.index, right.index)
                };
                (
                    Expr {
                        kind,
                        span: left_span.through(right_span),
                    },
                    left.depth.max(right.depth),
                )
            }
            Operator::Open => return Err(self.syntax()),
        };
        let depth = depth.checked_add(1).ok_or_else(overflow)?;
        self.check_depth(depth)?;
        let index = out.as_slice().len();
        out.try_push(expr)?;
        stack.try_push(Node { index, depth })?;
        Ok(())
    }
    fn predicate(
        &mut self,
        out: &mut ChargedBuffer<'ledger, Vec<Expr>>,
        count: u64,
        outer: bool,
    ) -> Result<()> {
        let mut ops = self.grant.try_retained_vector::<Pending>(count)?;
        let mut nodes = self.grant.try_retained_vector::<Node>(count)?;
        let mut need_atom = true;
        let mut open_count = 0u64;
        if outer {
            self.check_depth(1)?;
        }
        loop {
            if need_atom {
                self.stack_depth(&ops)?;
                if outer {
                    self.check_depth(
                        u64::try_from(ops.as_slice().len())
                            .map_err(|_| overflow())?
                            .checked_add(2)
                            .ok_or_else(overflow)?,
                    )?;
                }
                if let Some(t) = self.take(Kind::Not)? {
                    ops.try_push(Pending {
                        op: Operator::Not,
                        span: t.span,
                    })?;
                } else if let Some(t) = self.take(Kind::Open)? {
                    open_count = open_count.checked_add(1).ok_or_else(overflow)?;
                    ops.try_push(Pending {
                        op: Operator::Open,
                        span: t.span,
                    })?;
                } else {
                    let expr = self.comparison()?;
                    let index = out.as_slice().len();
                    out.try_push(expr)?;
                    nodes.try_push(Node { index, depth: 1 })?;
                    need_atom = false;
                }
            } else if matches!(self.token.kind, Kind::And | Kind::Or) {
                let t = self.advance()?;
                let op = if t.kind == Kind::And {
                    Operator::And
                } else {
                    Operator::Or
                };
                while ops
                    .as_slice()
                    .last()
                    .is_some_and(|p| p.op.precedence() >= op.precedence())
                {
                    self.reduce(pop(&mut ops).ok_or_else(|| self.syntax())?, &mut nodes, out)?;
                }
                ops.try_push(Pending { op, span: t.span })?;
                need_atom = true;
            } else if self.at(Kind::Close) {
                if outer && open_count == 0 {
                    break;
                }
                let mut opening = None;
                while let Some(p) = pop(&mut ops) {
                    if p.op == Operator::Open {
                        opening = Some(p);
                        break;
                    }
                    self.reduce(p, &mut nodes, out)?;
                }
                let open = opening.ok_or_else(|| self.syntax())?;
                open_count = open_count.checked_sub(1).ok_or_else(overflow)?;
                let close = self.advance()?.span;
                let index = nodes.as_slice().last().ok_or_else(|| self.syntax())?.index;
                out.as_mut_slice()
                    .get_mut(index)
                    .ok_or_else(|| self.syntax())?
                    .span = open.span.through(close);
            } else {
                break;
            }
        }
        while let Some(p) = pop(&mut ops) {
            if p.op == Operator::Open {
                return Err(self.syntax());
            }
            self.reduce(p, &mut nodes, out)?;
        }
        if nodes.as_slice().len() != 1 {
            return Err(self.syntax());
        }
        // Explicitly settle both intermediate envelopes, retaining no scratch.
        let ops_result = ops.release_checked();
        let nodes_result = nodes.release_checked();
        ops_result?;
        nodes_result?;
        Ok(())
    }
}

fn pop<T: Copy>(stack: &mut ChargedBuffer<'_, Vec<T>>) -> Option<T> {
    let x = *stack.as_slice().last()?;
    stack.truncate(stack.as_slice().len() - 1);
    Some(x)
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "sql0-q0")]
    use super::super::Projection;
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn budgets() -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, 200_000)
            .with(Dimension::MemoryBytes, 5_000_000)
            .with(Dimension::RetainedBytes, 5_000_000)
            .with(Dimension::WorkUnits, 2_000_000)
            .with(Dimension::NestingDepth, 20_000)
    }

    #[cfg(feature = "sqlj1-local")]
    #[test]
    fn sqlj1_qualified_roles_residual_and_where_keep_separate_postorders() {
        let q = budgets();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let text = r#"SELECT L.id,"é".id FROM Self AS l LEFT JOIN Self AS "é" ON "é".k = L.k AND (NOT (L.x = -1.25 OR "é".x IS NULL)) WHERE L.ok AND "é".y = $1;"#;
        let p = parse_sqlj1(text, &mut g).unwrap();
        assert_eq!(p.kind(), JoinKind::Left);
        assert_eq!(p.left().relation.span.raw(text), Some("Self"));
        assert_eq!(p.right().alias.span.raw(text), Some(r#""é""#));
        assert_eq!(p.projection()[1].span.raw(text), Some(r#""é".id"#));
        assert_eq!(p.equality().0.span.raw(text), Some(r#""é".k"#));
        assert_eq!(p.equality().1.role.span.raw(text), Some("L"));
        let residual = p.residual();
        assert_eq!(residual.len(), 4);
        assert!(matches!(
            residual[0].kind,
            ExprKind::Compare(
                Q0CompareOp::Eq,
                Atom {
                    kind: AtomKind::Qualified(_),
                    ..
                },
                Atom {
                    kind: AtomKind::Decimal,
                    ..
                }
            )
        ));
        assert_eq!(residual[2].kind, ExprKind::Or(0, 1));
        assert_eq!(residual[3].kind, ExprKind::Not(2));
        assert_eq!(p.predicates()[2].kind, ExprKind::And(0, 1));
        assert!(p.same_ledger(&g));
        p.eligible_local().unwrap();
        p.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[cfg(feature = "sqlj1-local")]
    #[test]
    fn sqlj1_complete_broader_order_and_limit_refusal() {
        let q = budgets();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let text="SELECT l.id FROM t AS l INNER JOIN u AS r ON l.k=r.k ORDER BY l.id ASC,r.id ASC LIMIT 0;";
        let p = parse_sqlj1(text, &mut g).unwrap();
        assert_eq!(p.kind(), JoinKind::Inner);
        assert_eq!(
            p.order_clause_span().unwrap().raw(text),
            Some("ORDER BY l.id ASC,r.id ASC")
        );
        assert_eq!(p.limit_clause_span().unwrap().raw(text), Some("LIMIT 0"));
        assert!(matches!(p.eligible_local(), Err(SqlError::Unsupported(_))));
        p.release_checked().unwrap();
        for suffix in [" ORDER BY l.id ASC,", " LIMIT", "; SELECT ?"] {
            let invalid = format!("SELECT l.id FROM t AS l INNER JOIN u AS r ON l.k=r.k{suffix}");
            assert!(matches!(
                parse_sqlj1(&invalid, &mut g),
                Err(SqlError::Syntax(_))
            ));
        }
    }
    #[cfg(feature = "sqlj1-local")]
    #[test]
    fn sqlj1_rejects_omitted_role_and_join_extensions_and_keeps_sql0_spelling() {
        let q = budgets();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        for input in [
            "SELECT * FROM t AS l INNER JOIN u AS r ON l.k=r.k",
            "SELECT id FROM t AS l INNER JOIN u AS r ON l.k=r.k",
            "SELECT l.id FROM t l INNER JOIN u AS r ON l.k=r.k",
            "SELECT l.id FROM t AS l JOIN u AS r ON l.k=r.k",
            "SELECT l.id FROM t AS l RIGHT JOIN u AS r ON l.k=r.k",
            "SELECT l.id FROM t AS L INNER JOIN u AS l ON l.k=l.k",
            r#"SELECT l.id FROM t AS l INNER JOIN u AS "l" ON l.k="l".k"#,
            "SELECT l.id FROM t AS l INNER JOIN u AS r ON l.k=L.k",
            "SELECT l.id FROM t AS l INNER JOIN u AS r ON l.k=r.k AND l.x=r.x",
            "SELECT l.id FROM t AS l INNER JOIN u AS r ON l.k=r.k WHERE x=1",
            "SELECT l.id FROM t AS l INNER JOIN u AS r ON l.k=r.k INNER JOIN v AS s ON s.k=l.k",
        ] {
            assert!(parse_sqlj1(input, &mut g).is_err(), "{input}");
        }
        #[cfg(feature = "sql0-q0")]
        let old = parse_sql0("SELECT inner,left,join,as,on FROM join", &mut g).unwrap();
        #[cfg(feature = "sql0-q0")]
        old.eligible_q0().unwrap();
        #[cfg(feature = "sql0-q0")]
        old.release_checked().unwrap();
    }
    #[cfg(feature = "sqlj1-local")]
    #[test]
    fn sqlj1_budget_refusal_does_not_return_partial_tree() {
        let q = budgets().with(Dimension::NestingDepth, 2);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        assert!(matches!(
            parse_sqlj1(
                "SELECT l.id FROM t AS l INNER JOIN u AS r ON l.k=r.k AND (((TRUE)))",
                &mut g
            ),
            Err(SqlError::Resource(_))
        ));
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[cfg(feature = "sql0-q0")]
    #[test]
    fn sql0_parser_exact_precedence_utf8_and_whole_statement() {
        let q = budgets();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let text = "select x,\"é\"\"id\" FROM T WHERE NOT x = -001 AND y IS NOT NULL OR z = 3;";
        let p = parse_sql0(text, &mut g).unwrap();
        assert_eq!(p.relation().span.raw(text), Some("T"));
        let Projection::Names(names) = p.projection() else {
            panic!("not names")
        };
        assert_eq!(names[1].span.raw(text), Some("\"é\"\"id\""));
        assert!(names[1].quoted);
        let e = p.predicates();
        assert_eq!(e.len(), 6);
        assert_eq!(e[1].kind, ExprKind::Not(0));
        assert!(matches!(e[2].kind, ExprKind::IsNull(_, true)));
        assert_eq!(e[3].kind, ExprKind::And(1, 2));
        assert_eq!(e[5].kind, ExprKind::Or(3, 4));
        assert_eq!(
            e[5].span.raw(text),
            Some("NOT x = -001 AND y IS NOT NULL OR z = 3")
        );
        assert_eq!(p.semicolon().unwrap().raw(text), Some(";"));
        p.eligible_q0().unwrap();
        p.release_checked().unwrap();
    }

    #[cfg(feature = "sql0-q0")]
    #[test]
    fn sql0_parser_distinct_broader_shapes_and_incomplete_clauses() {
        let q = budgets();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let text = "SELECT * FROM t ORDER BY k ASC LIMIT 0;";
        let p = parse_sql0(text, &mut g).unwrap();
        assert!(matches!(p.projection(), Projection::Star(_)));
        assert_eq!(p.order().unwrap().0.span.raw(text), Some("k"));
        assert!(p.order().unwrap().1);
        assert_eq!(
            p.order_clause_span().unwrap().raw(text),
            Some("ORDER BY k ASC")
        );
        assert_eq!(p.limit().unwrap().raw(text), Some("0"));
        assert_eq!(p.limit_clause_span().unwrap().raw(text), Some("LIMIT 0"));
        assert!(matches!(p.eligible_q0(), Err(SqlError::Unsupported(_))));
        p.release_checked().unwrap();

        for text in [
            "SELECT a FROM t LIMIT",
            "SELECT a FROM t ORDER BY",
            "SELECT * FROM t WHERE",
            "SELECT a FROM t; SELECT a FROM t",
            "SELECT a FROM t;;",
            "SELECT a FROM t WHERE x <= ",
            "SELECT a FROM t WHERE x = 1e2",
            "SELECT a FROM t WHERE x AND",
            "SELECT a FROM t WHERE ((x)",
            "SELECT a FROM t WHERE x = y = z",
            "SELECT a FROM t WHERE (x) = 2",
            "SELECT a FROM t WHERE ()",
            "SELECT a FROM t WHERE x)",
            "SELECT a FROM t LIMIT -0",
            "SELECT a FROM t LIMIT 0.5",
            "SELECT a FROM t WHERE $01",
            "SELECT a FROM t WHERE x IS",
        ] {
            match parse_sql0(text, &mut g) {
                Err(SqlError::Syntax(span)) => assert!(span.raw(text).is_some()),
                _ => panic!("incorrect classification: {text}"),
            }
        }
        for text in [
            "INSERT INTO t",
            "SELECT a FROM t JOIN u",
            "SELECT a FROM t ORDER BY k DESC",
            "SELECT COUNT(a) FROM t",
            "SELECT t.a FROM t",
            "SELECT a FROM t WHERE f(x)",
        ] {
            assert!(
                matches!(parse_sql0(text, &mut g), Err(SqlError::Unsupported(_))),
                "{text}"
            );
        }
    }

    #[cfg(feature = "sql0-q0")]
    #[test]
    fn sql0_parser_deep_nesting_has_no_semantic_limit() {
        let q = budgets();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        // Tested long nesting without using the Rust call stack. Fixture
        // allocation is outside candidate execution, not parser backing.
        let text = format!(
            "SELECT a FROM t WHERE {}TRUE{}",
            "(".repeat(10_000),
            ")".repeat(10_000)
        );
        let p = parse_sql0(&text, &mut g).unwrap();
        assert_eq!(p.predicates().len(), 1);
        assert!(matches!(p.predicates()[0].kind, ExprKind::Bool(_)));
        assert_eq!(p.predicates()[0].span.start, "SELECT a FROM t WHERE ".len());
        assert_eq!(p.predicates()[0].span.end, text.len());
        p.release_checked().unwrap();
    }

    #[cfg(feature = "sql0-q0")]
    #[test]
    fn sql0_parser_tracks_depth_and_first_trailing_token() {
        for text in [
            "SELECT a FROM t WHERE (((a)))",
            "SELECT a FROM t WHERE NOT NOT NOT a",
            "SELECT a FROM t WHERE a AND b AND c AND d",
        ] {
            let q = budgets().with(Dimension::NestingDepth, 3);
            let ledger = ResourceLedger::new(q);
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            assert!(matches!(
                parse_sql0(text, &mut g),
                Err(SqlError::Resource(_))
            ));
        }
        let q = budgets();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let text = "SELECT a FROM t; SELECT ?";
        let Err(SqlError::Syntax(span)) = parse_sql0(text, &mut g) else {
            panic!("expected trailing syntax refusal")
        };
        assert_eq!(span.raw(text), Some("SELECT"));
    }

    #[cfg(feature = "sql0-q0")]
    #[test]
    fn sql0_parser_charge_lineage_and_settlement() {
        let q = budgets();
        let owner = ResourceLedger::new(q);
        let foreign = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let foreign_grant = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_sql0("SELECT x FROM t WHERE x = 0001", &mut g).unwrap();
        assert!(p.same_ledger(&g));
        assert!(!p.same_ledger(&foreign_grant));
        // Resource settlement is ordinary syntax disposal, no authority.
        p.release_checked().unwrap();
        g.release_checked().unwrap();
        foreign_grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "sql0-q0")]
    #[test]
    fn sql0_parser_budget_refusals_are_not_eof_or_syntax() {
        let text = "SELECT x FROM t WHERE x";
        for dimension in [
            Dimension::InputBytes,
            Dimension::WorkUnits,
            Dimension::MemoryBytes,
            Dimension::RetainedBytes,
        ] {
            let q = budgets().with(dimension, 1);
            let ledger = ResourceLedger::new(q);
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            let Err(SqlError::Resource(error)) = parse_sql0(text, &mut g) else {
                panic!("expected resource refusal")
            };
            assert_eq!(error.code(), samueldb_error::ErrorCode::ResourceExhausted);
            g.release_checked().unwrap();
            assert_eq!(
                ledger
                    .snapshot()
                    .unwrap()
                    .held()
                    .get(Dimension::MemoryBytes),
                0
            );
        }
    }
}
