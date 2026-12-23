//! Iterative charged predicate parser, lexical tag checks only.
#[cfg(any(
    feature = "sdl0-q0",
    feature = "sdl-fmt1-q0-syntax",
    feature = "sdl-k1-local",
    feature = "sdl-v1-syntax",
    feature = "sdl-sp1-syntax",
    feature = "sdl-t1-syntax",
    feature = "sdl-stream1-syntax",
    feature = "sdl-ts1-syntax",
    feature = "sdl-g1-syntax",
    feature = "sdl-d1-syntax",
    feature = "sdl-pol1-syntax",
    feature = "sdl-w1-syntax"
))]
pub(super) fn signed_digits(s: &str) -> bool {
    let b = s.strip_prefix('-').unwrap_or(s);
    !b.is_empty() && b.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(any(
    feature = "sdl0-q0",
    feature = "sdl-fmt1-q0-syntax",
    feature = "sdl-v1-syntax",
    feature = "sdl-sp1-syntax",
    feature = "sdl-t1-syntax",
    feature = "sdl-stream1-syntax",
    feature = "sdl-ts1-syntax",
    feature = "sdl-g1-syntax",
    feature = "sdl-d1-syntax",
    feature = "sdl-pol1-syntax",
    feature = "sdl-w1-syntax"
))]
mod relation {
    use super::super::{overflow, resource, Parser, Result};
    use crate::lexer::Kind;
    #[cfg(not(any(
        feature = "sdl-g1-syntax",
        feature = "sdl-d1-syntax",
        feature = "sdl-pol1-syntax"
    )))]
    use samueldb_language_api::Name;
    use samueldb_language_api::{Atom, AtomKind, Compare, Diagnostic, Expr, ExprKind, SourceRange};
    use samueldb_resource::ChargedBuffer;
    #[derive(Clone, Copy, Eq, PartialEq)]
    enum Op {
        Open,
        Not,
        And,
        Or,
    }
    impl Op {
        fn precedence(self) -> u8 {
            match self {
                Self::Open => 0,
                Self::Or => 1,
                Self::And => 2,
                Self::Not => 3,
            }
        }
    }
    #[derive(Clone, Copy)]
    struct Pending<'s> {
        op: Op,
        span: SourceRange<'s>,
    }
    #[derive(Clone, Copy)]
    struct Node {
        index: usize,
        depth: u64,
    }
    fn pop<T: Copy>(stack: &mut ChargedBuffer<'_, Vec<T>>) -> Option<T> {
        let x = *stack.as_slice().last()?;
        stack.truncate(stack.as_slice().len() - 1);
        Some(x)
    }
    fn unsigned_digits(s: &str) -> bool {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
    }
    fn tagged_valid(k: Kind, s: &str) -> bool {
        match k {
            Kind::Int => super::signed_digits(s),
            Kind::Dec => s
                .split_once('.')
                .is_some_and(|(a, b)| super::signed_digits(a) && unsigned_digits(b)),
            Kind::Rat => s.split_once('/').is_some_and(|(a, b)| {
                super::signed_digits(a) && unsigned_digits(b) && b.bytes().any(|b| b != b'0')
            }),
            _ => false,
        }
    }
    impl<'s, 'g> Parser<'s, '_, 'g> {
        pub(in crate::parser) fn atom(&mut self) -> Result<'s, Atom<'s>> {
            let t = self.token;
            let (kind, span, body) = match t.kind {
                #[cfg(feature = "sdl-g1-syntax")]
                Kind::Identifier(_) => {
                    let f = self.graph_field()?;
                    (AtomKind::GraphField(f), f.span, None)
                }
                #[cfg(feature = "sdl-d1-syntax")]
                Kind::Identifier(_) => {
                    let f = self.document_path()?;
                    (AtomKind::DocumentPath(f), f.span, None)
                }
                #[cfg(not(any(
                    feature = "sdl-g1-syntax",
                    feature = "sdl-d1-syntax",
                    feature = "sdl-pol1-syntax"
                )))]
                Kind::Identifier(quoted) => {
                    self.advance()?;
                    (
                        AtomKind::Field(Name {
                            span: t.span,
                            quoted,
                        }),
                        t.span,
                        None,
                    )
                }
                #[cfg(feature = "sdl-pol1-syntax")]
                Kind::ProfileKeyword => {
                    let f = self.context_ref()?;
                    (AtomKind::Context(f), f.span, None)
                }
                Kind::Parameter => {
                    self.advance()?;
                    let (a, b) = t.span.offsets();
                    (AtomKind::Parameter, t.span, self.source.range(a + 1, b))
                }
                Kind::String => {
                    self.advance()?;
                    let (a, b) = t.span.offsets();
                    (AtomKind::Text, t.span, self.source.range(a + 1, b - 1))
                }
                Kind::True => {
                    self.advance()?;
                    (AtomKind::True, t.span, None)
                }
                Kind::False => {
                    self.advance()?;
                    (AtomKind::False, t.span, None)
                }
                Kind::Null => {
                    self.advance()?;
                    (AtomKind::Null, t.span, None)
                }
                Kind::Int | Kind::Dec | Kind::Rat => {
                    self.advance()?;
                    let raw = self.expect(Kind::String)?.span;
                    let (a, b) = raw.offsets();
                    let body = self
                        .source
                        .range(a + 1, b - 1)
                        .ok_or_else(|| self.syntax())?;
                    let text = body.raw();
                    self.grant
                        .consume_work(u64::try_from(text.len()).map_err(|_| overflow())?)
                        .map_err(resource)?;
                    if !tagged_valid(t.kind, text) {
                        return Err(Diagnostic::syntax(raw));
                    }
                    let kind = match t.kind {
                        Kind::Int => AtomKind::Int,
                        Kind::Dec => AtomKind::Dec,
                        _ => AtomKind::Rat,
                    };
                    (
                        kind,
                        t.span.through(raw).ok_or_else(|| self.syntax())?,
                        Some(body),
                    )
                }
                _ => return Err(self.syntax()),
            };
            Ok(Atom { kind, span, body })
        }
        fn leaf(&mut self, i: usize) -> Result<'s, Expr<'s>> {
            #[cfg(feature = "sdl-pol1-syntax")]
            {
                let exists = self.keyword_is("EXISTS")?;
                if exists || self.keyword_is("IS_NULL")? {
                    let start = self.advance()?.span;
                    self.expect(Kind::Open)?;
                    let a = self.atom()?;
                    if exists && !matches!(a.kind, AtomKind::Context(_)) {
                        return Err(self.syntax());
                    }
                    let end = self.expect(Kind::Close)?.span;
                    return Ok(Expr {
                        kind: if exists {
                            ExprKind::Exists(a)
                        } else {
                            ExprKind::IsNull(a, false)
                        },
                        span: start.through(end).ok_or_else(|| self.syntax())?,
                        first: i,
                    });
                }
            }
            let a = self.atom()?;
            let compare = match self.token.kind {
                Kind::Eq => Some(Compare::Eq),
                Kind::Ne => Some(Compare::Ne),
                Kind::Lt => Some(Compare::Lt),
                Kind::Le => Some(Compare::Le),
                Kind::Gt => Some(Compare::Gt),
                Kind::Ge => Some(Compare::Ge),
                _ => None,
            };
            let (kind, end) = if let Some(op) = compare {
                self.advance()?;
                let b = self.atom()?;
                (ExprKind::Compare(op, a, b), b.span)
            } else if !cfg!(feature = "sdl-pol1-syntax") && self.take(Kind::Is)?.is_some() {
                let neg = self.take(Kind::Not)?.is_some();
                #[cfg(any(feature = "sdl-g1-syntax", feature = "sdl-d1-syntax"))]
                if self.keyword_is("MISSING")? {
                    let end = self.keyword("MISSING")?;
                    #[cfg(feature = "sdl-g1-syntax")]
                    if !matches!(a.kind, AtomKind::GraphField(_)) {
                        return Err(self.syntax());
                    }
                    #[cfg(feature = "sdl-d1-syntax")]
                    if !matches!(a.kind, AtomKind::DocumentPath(_)) {
                        return Err(self.syntax());
                    }
                    return Ok(Expr {
                        kind: ExprKind::IsMissing(a, neg),
                        span: a.span.through(end).ok_or_else(|| self.syntax())?,
                        first: i,
                    });
                }
                let end = self.expect(Kind::Null)?.span;
                (ExprKind::IsNull(a, neg), end)
            } else {
                #[cfg(feature = "sdl-pol1-syntax")]
                if !matches!(a.kind, AtomKind::True | AtomKind::False) {
                    return Err(self.syntax());
                }
                (ExprKind::Bool(a), a.span)
            };
            Ok(Expr {
                kind,
                span: a.span.through(end).ok_or_else(|| self.syntax())?,
                first: i,
            })
        }
        fn reduce(
            &mut self,
            p: Pending<'s>,
            nodes: &mut ChargedBuffer<'g, Vec<Node>>,
            out: &mut ChargedBuffer<'g, Vec<Expr<'s>>>,
        ) -> Result<'s, ()> {
            self.grant.consume_work(1).map_err(resource)?;
            let r = pop(nodes).ok_or_else(|| self.syntax())?;
            let re = out.as_slice()[r.index];
            let (kind, start, first, depth) = match p.op {
                Op::Not => (ExprKind::Not(r.index), p.span, re.first, r.depth),
                Op::And | Op::Or => {
                    let l = pop(nodes).ok_or_else(|| self.syntax())?;
                    let le = out.as_slice()[l.index];
                    (
                        if p.op == Op::And {
                            ExprKind::And(l.index, r.index)
                        } else {
                            ExprKind::Or(l.index, r.index)
                        },
                        le.span,
                        le.first,
                        l.depth.max(r.depth),
                    )
                }
                Op::Open => return Err(self.syntax()),
            };
            let depth = depth.checked_add(1).ok_or_else(overflow)?;
            self.depth(depth)?;
            let index = out.as_slice().len();
            out.try_push(Expr {
                kind,
                span: start.through(re.span).ok_or_else(|| self.syntax())?,
                first,
            })
            .map_err(resource)?;
            nodes.try_push(Node { index, depth }).map_err(resource)
        }
        pub(in crate::parser) fn predicate(
            &mut self,
            out: &mut ChargedBuffer<'g, Vec<Expr<'s>>>,
            count: u64,
        ) -> Result<'s, ()> {
            self.predicate_mode(out, count, false)
        }
        #[cfg(any(feature = "sdl-sp1-syntax", feature = "sdl-w1-syntax"))]
        pub(in crate::parser) fn predicate_until_close(
            &mut self,
            out: &mut ChargedBuffer<'g, Vec<Expr<'s>>>,
            count: u64,
        ) -> Result<'s, ()> {
            self.predicate_mode(out, count, true)
        }
        fn predicate_mode(
            &mut self,
            out: &mut ChargedBuffer<'g, Vec<Expr<'s>>>,
            count: u64,
            until_close: bool,
        ) -> Result<'s, ()> {
            let mut ops = self
                .grant
                .try_retained_vector::<Pending<'s>>(count)
                .map_err(resource)?;
            let mut nodes = self
                .grant
                .try_retained_vector::<Node>(count)
                .map_err(resource)?;
            let mut atom = true;
            let mut open_depth = 0u64;
            loop {
                if atom {
                    self.depth(
                        u64::try_from(ops.as_slice().len())
                            .map_err(|_| overflow())?
                            .checked_add(1)
                            .ok_or_else(overflow)?,
                    )?;
                    if let Some(t) = self.take(Kind::Not)? {
                        ops.try_push(Pending {
                            op: Op::Not,
                            span: t.span,
                        })
                        .map_err(resource)?
                    } else if let Some(t) = self.take(Kind::Open)? {
                        open_depth = open_depth.checked_add(1).ok_or_else(overflow)?;
                        ops.try_push(Pending {
                            op: Op::Open,
                            span: t.span,
                        })
                        .map_err(resource)?
                    } else {
                        let index = out.as_slice().len();
                        out.try_push(self.leaf(index)?).map_err(resource)?;
                        nodes.try_push(Node { index, depth: 1 }).map_err(resource)?;
                        atom = false
                    }
                } else if matches!(self.token.kind, Kind::And | Kind::Or) {
                    let t = self.advance()?;
                    let op = if t.kind == Kind::And { Op::And } else { Op::Or };
                    while ops
                        .as_slice()
                        .last()
                        .is_some_and(|p| p.op.precedence() >= op.precedence())
                    {
                        let p = pop(&mut ops).ok_or_else(|| self.syntax())?;
                        self.reduce(p, &mut nodes, out)?;
                    }
                    ops.try_push(Pending { op, span: t.span })
                        .map_err(resource)?;
                    atom = true;
                } else if self.at(Kind::Close) {
                    if until_close && open_depth == 0 {
                        break;
                    }
                    let mut opening = None;
                    while let Some(p) = pop(&mut ops) {
                        if p.op == Op::Open {
                            opening = Some(p);
                            break;
                        }
                        self.reduce(p, &mut nodes, out)?
                    }
                    let opening = opening.ok_or_else(|| self.syntax())?;
                    open_depth = open_depth.checked_sub(1).ok_or_else(|| self.syntax())?;
                    let end = self.advance()?.span;
                    let index = nodes.as_slice().last().ok_or_else(|| self.syntax())?.index;
                    out.as_mut_slice()[index].span =
                        opening.span.through(end).ok_or_else(|| self.syntax())?;
                } else {
                    break;
                }
            }
            while let Some(p) = pop(&mut ops) {
                if p.op == Op::Open {
                    return Err(self.syntax());
                }
                self.reduce(p, &mut nodes, out)?
            }
            if nodes.as_slice().len() != 1 {
                return Err(self.syntax());
            }
            ops.release_checked()
                .and(nodes.release_checked())
                .map_err(resource)
        }
    }
}
