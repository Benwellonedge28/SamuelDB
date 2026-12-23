mod expression;
#[cfg(feature = "sdl-k1-local")]
mod key_lookup;
mod statement;
#[cfg(feature = "sdl0-q0")]
use crate::ast::Parsed;
use crate::lexer::{Kind, Lexer, Token};
#[cfg(feature = "sdl-k1-local")]
pub use key_lookup::parse_sdl_k1;
use samueldb_error::{G1vError, OperationPhase};
use samueldb_language_api::{Diagnostic, Source};
#[cfg(feature = "sdl0-q0")]
use samueldb_resource::Dimension;
use samueldb_resource::RequestGrant;
pub(crate) type Result<'s, T> = core::result::Result<T, Diagnostic<'s>>;
pub(crate) fn resource<'s>(e: G1vError) -> Diagnostic<'s> {
    Diagnostic::resource(e)
}
pub(crate) fn overflow<'s>() -> Diagnostic<'s> {
    resource(G1vError::checked_bound_overflow(OperationPhase::Admission))
}
pub(crate) struct Parser<'s, 'a, 'g> {
    source: Source<'s>,
    lexer: Lexer<'s>,
    token: Token<'s>,
    pub(crate) grant: &'a mut RequestGrant<'g>,
}
#[cfg(feature = "sdl0-q0")]
pub fn parse_sdl0<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, Parsed<'s, 'g>> {
    let bytes = u64::try_from(source.len()).map_err(|_| overflow())?;
    grant.check_input_bytes(bytes).map_err(resource)?;
    grant.consume_work(bytes).map_err(resource)?;
    let source = Source::new(source);
    let mut lexer = Lexer::new(source);
    let mut count = 0u64;
    loop {
        grant.consume_work(1).map_err(resource)?;
        let t = lexer.next()?;
        if t.kind == Kind::Eof {
            break;
        }
        count = count.checked_add(1).ok_or_else(overflow)?;
    }
    grant.consume_work(bytes).map_err(resource)?;
    let mut lexer = Lexer::new(source);
    let token = lexer.next()?;
    Parser {
        source,
        lexer,
        token,
        grant,
    }
    .statement(count)
}
impl<'s, 'g> Parser<'s, '_, 'g> {
    pub(crate) fn advance(&mut self) -> Result<'s, Token<'s>> {
        self.grant.consume_work(1).map_err(resource)?;
        let prior = self.token;
        self.token = self.lexer.next()?;
        Ok(prior)
    }
    pub(crate) fn at(&self, k: Kind) -> bool {
        self.token.kind == k
    }
    pub(crate) fn take(&mut self, k: Kind) -> Result<'s, Option<Token<'s>>> {
        if self.at(k) {
            self.advance().map(Some)
        } else {
            Ok(None)
        }
    }
    pub(crate) fn expect(&mut self, k: Kind) -> Result<'s, Token<'s>> {
        if self.at(k) {
            self.advance()
        } else {
            Err(self.syntax())
        }
    }
    pub(crate) fn syntax(&self) -> Diagnostic<'s> {
        Diagnostic::syntax(self.token.span)
    }
    #[cfg(feature = "sdl0-q0")]
    pub(crate) fn depth(&self, n: u64) -> Result<'s, ()> {
        if n > self.grant.held().get(Dimension::NestingDepth) {
            return Err(resource(G1vError::budget_exceeded(
                OperationPhase::Admission,
            )));
        }
        Ok(())
    }
}

#[cfg(all(test, feature = "sdl0-q0"))]
mod tests {
    use super::*;
    use samueldb_language_api::{Atom, AtomKind, Compare, DiagnosticKind, ExprKind};
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    fn bounds() -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, 100_000)
            .with(Dimension::MemoryBytes, 10_000_000)
            .with(Dimension::RetainedBytes, 10_000_000)
            .with(Dimension::WorkUnits, 200_000)
            .with(Dimension::NestingDepth, 20_000)
    }
    #[test]
    fn sdl0_tags_quotes_and_named_spans_remain_inert() {
        let text="FrOm `É\u{03b2}` WHERE NOT (x != INT \"-001\") AND y = DEC \"12.30\" OR z = RAT \"2/04\" SELECT `a``b`,c;";
        let q = bounds();
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let p = parse_sdl0(text, &mut grant).unwrap();
        let n = p.lower(&mut grant).unwrap();
        assert_eq!(n.relation().span.raw(), "`Éβ`");
        assert_eq!(n.projection()[0].span.raw(), "`a``b`");
        let e = n.predicates();
        assert!(matches!(
            e[0].kind,
            ExprKind::Compare(
                Compare::Ne,
                _,
                Atom {
                    kind: AtomKind::Int,
                    ..
                }
            )
        ));
        assert!(matches!(e[1].kind, ExprKind::Not(0)));
        assert!(matches!(
            e[2].kind,
            ExprKind::Compare(
                Compare::Eq,
                _,
                Atom {
                    kind: AtomKind::Dec,
                    ..
                }
            )
        ));
        assert!(matches!(e[3].kind, ExprKind::And(1, 2)));
        match e[4].kind {
            ExprKind::Compare(Compare::Eq, _, right) => {
                assert!(matches!(right.kind, AtomKind::Rat));
                assert_eq!(right.body.unwrap().raw(), "2/04")
            }
            _ => panic!("wrong rat"),
        }
        assert!(matches!(e[5].kind, ExprKind::Or(3, 4)));
        p.release_checked().unwrap();
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn sdl0_first_occurrence_names_preserved_for_query() {
        let q = bounds();
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let p = parse_sdl0("FROM t WHERE a = $A OR b = $a OR c = $A SELECT b,a", &mut g).unwrap();
        let read = p.lower(&mut g).unwrap();
        let mut names = Vec::new();
        for e in read.predicates() {
            if let ExprKind::Compare(_, _, arg) = e.kind {
                names.push(arg.body.unwrap().raw())
            }
        }
        assert_eq!(names, ["A", "a", "A"]);
        p.release_checked().unwrap();
    }
    #[test]
    fn sdl0_refuses_malformed_and_broader_without_lowering() {
        let q = bounds();
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        for src in [
            "FROM t WHERE x = RAT \"1/00\" SELECT x",
            "FROM t WHERE x = DEC \"1.\" SELECT x",
            "FROM t WHERE x = INT \"1e2\" SELECT x",
            "FROM t WHERE x <> INT \"1\" SELECT x",
            "FROM t WHERE x = $1 SELECT x",
            "FROM t WHERE x = INT \"1 SELECT x",
            "FROM t SELECT x; FROM u SELECT x",
            "FROM t SELECT *",
            "FROM t SELECT x LIMIT",
        ] {
            assert!(parse_sdl0(src, &mut g).is_err(), "{src}");
        }
        for src in ["FROM t SELECT x ORDER BY id ASC", "FROM t SELECT x LIMIT 0"] {
            let p = parse_sdl0(src, &mut g).unwrap();
            let Err(e) = p.lower(&mut g) else {
                panic!("not unsupported")
            };
            assert_eq!(e.kind(), DiagnosticKind::Unsupported);
            p.release_checked().unwrap();
        }
    }
    #[test]
    fn sdl0_checked_depth_resource_and_foreign_ledger() {
        let q = bounds().with(Dimension::NestingDepth, 2);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let Err(err) = parse_sdl0("FROM t WHERE (((a))) SELECT a", &mut g) else {
            panic!("unexpected")
        };
        assert_eq!(err.kind(), DiagnosticKind::Resource);
        let p = parse_sdl0("FROM t SELECT a", &mut g).unwrap();
        let foreign = ResourceLedger::new(bounds());
        let mut f = foreign.admit(Estimate::known(bounds())).unwrap();
        let Err(e) = p.lower(&mut f) else {
            panic!("unexpected")
        };
        assert_eq!(e.error().code(), samueldb_error::ErrorCode::Denied);
        p.release_checked().unwrap();
    }
}
