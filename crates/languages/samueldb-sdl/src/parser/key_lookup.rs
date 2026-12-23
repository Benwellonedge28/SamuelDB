//! Exact one-statement K1 lexical production on the existing SDL scanner.
//! Contextual K1 keywords do not change the independent SDL0 grammar.
use super::expression::signed_digits;
use super::{overflow, resource, Parser, Result};
use crate::{
    lexer::{Kind, Lexer},
    ParsedK1,
};
use samueldb_language_api::{Atom, AtomKind, Diagnostic, LocalLookup, Source};
use samueldb_resource::RequestGrant;

pub fn parse_sdl_k1<'s, 'g>(
    text: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedK1<'s, 'g>> {
    let source = Source::new(text);
    if cfg!(feature = "sdl0-q0") {
        return Err(Diagnostic::unsupported(
            source.range(0, 0).ok_or_else(overflow)?,
        ));
    }
    let n = u64::try_from(text.len()).map_err(|_| overflow())?;
    grant.check_input_bytes(n).map_err(resource)?;
    // Entire input lexically checked before any retained AST allocation.
    grant.consume_work(n).map_err(resource)?;
    let mut lex = Lexer::new(source);
    loop {
        grant.consume_work(1).map_err(resource)?;
        if lex.next()?.kind == Kind::Eof {
            break;
        }
    }
    grant.consume_work(n).map_err(resource)?;
    let mut lexer = Lexer::new(source);
    let token = lexer.next()?;
    Parser {
        source,
        lexer,
        token,
        grant,
    }
    .key_lookup()
}
impl<'s, 'g> Parser<'s, '_, 'g> {
    fn keyword(&mut self, word: &str) -> Result<'s, ()> {
        if self.token.kind == Kind::Identifier(false)
            && self.token.span.raw().eq_ignore_ascii_case(word)
        {
            self.advance()?;
            Ok(())
        } else {
            Err(self.syntax())
        }
    }
    fn key_lookup(&mut self) -> Result<'s, ParsedK1<'s, 'g>> {
        if !(self.token.kind == Kind::Identifier(false)
            && self.token.span.raw().eq_ignore_ascii_case("LOOKUP"))
        {
            return Err(Diagnostic::unsupported(self.token.span));
        }
        self.keyword("LOOKUP")?;
        let namespace = self.id()?;
        if !namespace.quoted
            && ["LOOKUP", "KEY", "RETURN", "VALUE"]
                .iter()
                .any(|k| namespace.span.raw().eq_ignore_ascii_case(k))
        {
            return Err(Diagnostic::syntax(namespace.span));
        }
        self.keyword("KEY")?;
        let t = self.advance()?;
        let (kind, span, body) = match t.kind {
            Kind::Parameter => {
                let (a, b) = t.span.offsets();
                (
                    AtomKind::Parameter,
                    t.span,
                    self.source.range(a.checked_add(1).ok_or_else(overflow)?, b),
                )
            }
            Kind::String => {
                let (a, b) = t.span.offsets();
                (
                    AtomKind::Text,
                    t.span,
                    self.source.range(
                        a.checked_add(1).ok_or_else(overflow)?,
                        b.checked_sub(1).ok_or_else(overflow)?,
                    ),
                )
            }
            Kind::Int => {
                let raw = self.expect(Kind::String)?.span;
                let (a, b) = raw.offsets();
                let body = self
                    .source
                    .range(
                        a.checked_add(1).ok_or_else(overflow)?,
                        b.checked_sub(1).ok_or_else(overflow)?,
                    )
                    .ok_or_else(|| self.syntax())?;
                self.grant
                    .consume_work(u64::try_from(body.raw().len()).map_err(|_| overflow())?)
                    .map_err(resource)?;
                if !signed_digits(body.raw()) {
                    return Err(Diagnostic::syntax(body));
                }
                (
                    AtomKind::Int,
                    t.span.through(raw).ok_or_else(|| self.syntax())?,
                    Some(body),
                )
            }
            _ => return Err(Diagnostic::syntax(t.span)),
        };
        self.keyword("RETURN")?;
        self.keyword("VALUE")?;
        self.take(Kind::Semi)?;
        self.expect(Kind::Eof)?;
        let key = Atom { kind, span, body };
        let neutral = LocalLookup::from_syntax(self.source, namespace, key)
            .ok_or_else(|| Diagnostic::syntax(span))?;
        let mut backing = self.grant.try_retained_vector(1).map_err(resource)?;
        if backing.try_push_owned(neutral).is_err() {
            backing.release_checked().map_err(resource)?;
            return Err(overflow());
        }
        Ok(ParsedK1 { neutral: backing })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn bounds() -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
    }
    #[test]
    fn k1_exact_raw_key_forms_and_same_ledger_lowering() {
        let owner = ResourceLedger::new(bounds());
        let foreign = ResourceLedger::new(bounds());
        let mut g = owner.admit(Estimate::known(bounds())).unwrap();
        let mut f = foreign.admit(Estimate::known(bounds())).unwrap();
        for (s, kind, raw) in [
            (
                "loOKup ratios KEY \"e\u{301}\" RETURN VALUE;",
                AtomKind::Text,
                "e\u{301}",
            ),
            (
                "LOOKUP `a``b` KEY INT \"-0009007199254740993\" RETURN VALUE",
                AtomKind::Int,
                "-0009007199254740993",
            ),
            (
                "LOOKUP blobs KEY $Key RETURN VALUE",
                AtomKind::Parameter,
                "Key",
            ),
            ("LOOKUP blobs KEY \"\" RETURN VALUE", AtomKind::Text, ""),
        ] {
            let parsed = parse_sdl_k1(s, &mut g).unwrap();
            let neutral = parsed.lower(&mut g).unwrap();
            assert!(matches!(
                (neutral.key().kind, kind),
                (AtomKind::Text, AtomKind::Text)
                    | (AtomKind::Int, AtomKind::Int)
                    | (AtomKind::Parameter, AtomKind::Parameter)
            ));
            assert_eq!(neutral.key().body.unwrap().raw(), raw);
            assert_eq!(neutral.profile(), "sdl-k1-local");
            assert_eq!(
                parsed.lower(&mut f).err().unwrap().error().code(),
                samueldb_error::ErrorCode::Denied
            );
            parsed.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        f.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn k1_malformed_suffix_other_grammar_and_unsupported_atom_refuse() {
        let owner = ResourceLedger::new(bounds());
        let mut g = owner.admit(Estimate::known(bounds())).unwrap();
        let before = g.held();
        for text in [
            "LOOKUP t KEY 12 RETURN VALUE",
            "LOOKUP t KEY INT \"1.0\" RETURN VALUE",
            "LOOKUP t KEY INT \"+1\" RETURN VALUE",
            "LOOKUP t KEY INT \"-\" RETURN VALUE",
            "LOOKUP t KEY NULL RETURN VALUE",
            "LOOKUP t KEY TRUE RETURN VALUE",
            "LOOKUP t KEY DEC \"1.3\" RETURN VALUE",
            "LOOKUP t KEY RAT \"2/3\" RETURN VALUE",
            "LOOKUP t KEY $1 RETURN VALUE",
            "LOOKUP t KEY \"bad RETURN VALUE",
            "LOOKUP t KEY $a RETURN VALUE; LOOKUP t KEY $b RETURN VALUE",
            "LOOKUP t KEY $a RETURN VALUE LIMIT 0",
            "LOOKUP t KEY $a RETURN VALUE;;",
            "LOOKUP t KEY $a RETURN VALUE -- comment",
            "LOOKUP `` KEY $a RETURN VALUE",
            "FROM t SELECT a",
            "LOOKUP KEY KEY $a RETURN VALUE",
        ] {
            assert!(parse_sdl_k1(text, &mut g).is_err(), "{text}");
        }
        // All failures were before retained syntax creation. Work is spent,
        // but no retained storage leaked into the source owner.
        assert_eq!(
            g.held().get(Dimension::MemoryBytes),
            before.get(Dimension::MemoryBytes)
        );
    }
}
