mod expression;
#[cfg(feature = "sdl-k1-local")]
mod key_lookup;
mod statement;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
use crate::ast::Parsed;
use crate::lexer::{Kind, Lexer, Token};
#[cfg(feature = "sdl-k1-local")]
pub use key_lookup::parse_sdl_k1;
use samueldb_error::{G1vError, OperationPhase};
use samueldb_language_api::{Diagnostic, Source};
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
use samueldb_resource::Dimension;
use samueldb_resource::RequestGrant;
pub(crate) type Result<'s, T> = core::result::Result<T, Diagnostic<'s>>;
pub(crate) fn resource<'s>(e: G1vError) -> Diagnostic<'s> {
    Diagnostic::resource(e)
}
pub(crate) fn overflow<'s>() -> Diagnostic<'s> {
    resource(G1vError::checked_bound_overflow(OperationPhase::Admission))
}
#[cfg_attr(feature = "sdl-proc0-syntax", allow(dead_code))]
pub(crate) struct Parser<'s, 'a, 'g> {
    source: Source<'s>,
    lexer: Lexer<'s>,
    token: Token<'s>,
    pub(crate) grant: &'a mut RequestGrant<'g>,
    #[cfg(feature = "sdl-d1-syntax")]
    doc_extra:
        Option<samueldb_resource::ChargedBuffer<'g, Vec<samueldb_language_api::DocumentExtra<'s>>>>,
    #[cfg(feature = "sdl-d1-syntax")]
    doc_root: Option<samueldb_language_api::Name<'s>>,
}
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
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
#[cfg_attr(feature = "sdl-proc0-syntax", allow(dead_code))]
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

#[cfg(feature = "sdl-media1-syntax")]
mod media_read;
#[cfg(feature = "sdl-media1-syntax")]
pub use media_read::parse_media1_syntax;

#[cfg(feature = "sdl-mediaq1-syntax")]
mod media_search;
#[cfg(feature = "sdl-mediaq1-syntax")]
pub use media_search::parse_mediaq1_syntax;

#[cfg(feature = "sdl-tensor1-syntax")]
mod tensor_slice;
#[cfg(feature = "sdl-tensor1-syntax")]
pub use tensor_slice::parse_tensor1_syntax;

#[cfg(feature = "sdl-v1-syntax")]
mod vector_search;
#[cfg(feature = "sdl-v1-syntax")]
pub use vector_search::parse_v1_syntax;

#[cfg(feature = "sdl-sp1-syntax")]
mod spatial;
#[cfg(feature = "sdl-sp1-syntax")]
pub use spatial::parse_sp1_syntax;

#[cfg(feature = "sdl-t1-syntax")]
mod temporal;
#[cfg(feature = "sdl-t1-syntax")]
pub use temporal::parse_t1_syntax;

#[cfg(feature = "sdl-stream1-syntax")]
mod subscription;
#[cfg(feature = "sdl-stream1-syntax")]
pub use subscription::parse_stream1_syntax;

#[cfg(feature = "sdl-ts1-syntax")]
mod time_series;
#[cfg(feature = "sdl-ts1-syntax")]
pub use time_series::parse_ts1_syntax;

#[cfg(any(
    feature = "sdl-media1-syntax",
    feature = "sdl-mediaq1-syntax",
    feature = "sdl-tensor1-syntax",
    feature = "sdl-v1-syntax",
    feature = "sdl-sp1-syntax",
    feature = "sdl-t1-syntax",
    feature = "sdl-stream1-syntax",
    feature = "sdl-ts1-syntax",
    feature = "sdl-g1-syntax",
    feature = "sdl-d1-syntax",
    feature = "sdl-pol1-syntax",
    feature = "sdl-w1-syntax",
    feature = "sdl-proc0-syntax"
))]
#[cfg_attr(feature = "sdl-proc0-syntax", allow(dead_code))]
pub(super) fn begin_syntax<'s, 'a, 'g>(
    source: &'s str,
    grant: &'a mut RequestGrant<'g>,
) -> Result<'s, (Parser<'s, 'a, 'g>, u64)> {
    let bytes = u64::try_from(source.len()).map_err(|_| overflow())?;
    grant.check_input_bytes(bytes).map_err(resource)?;
    grant.consume_work(bytes).map_err(resource)?;
    let source = Source::new(source);
    let mut scan = Lexer::new(source);
    let mut count = 0u64;
    loop {
        grant.consume_work(1).map_err(resource)?;
        if scan.next()?.kind == Kind::Eof {
            break;
        }
        count = count.checked_add(1).ok_or_else(overflow)?
    }
    grant.consume_work(bytes).map_err(resource)?;
    let mut lexer = Lexer::new(source);
    let token = lexer.next()?;
    Ok((
        Parser {
            source,
            lexer,
            token,
            grant,
            #[cfg(feature = "sdl-d1-syntax")]
            doc_extra: None,
            #[cfg(feature = "sdl-d1-syntax")]
            doc_root: None,
        },
        count,
    ))
}

#[cfg(feature = "sdl-g1-syntax")]
mod graph;
#[cfg(feature = "sdl-g1-syntax")]
pub use graph::parse_g1_syntax;
#[cfg(feature = "sdl-d1-syntax")]
mod document_read;
#[cfg(feature = "sdl-d1-syntax")]
pub use document_read::parse_d1_syntax;
#[cfg(feature = "sdl-pol1-syntax")]
mod policy;
#[cfg(feature = "sdl-pol1-syntax")]
pub use policy::parse_pol1_syntax;
#[cfg(feature = "sdl-w1-syntax")]
mod write;
#[cfg(feature = "sdl-w1-syntax")]
pub use write::parse_w1_syntax;
