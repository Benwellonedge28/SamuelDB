#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
use super::resource;
use super::{Parser, Result};
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
use crate::ast::Parsed;
use crate::lexer::Kind;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
use samueldb_language_api::Diagnostic;
use samueldb_language_api::Name;
impl<'s, 'g> Parser<'s, '_, 'g> {
    pub(super) fn id(&mut self) -> Result<'s, Name<'s>> {
        let Kind::Identifier(quoted) = self.token.kind else {
            return Err(self.syntax());
        };
        Ok(Name {
            span: self.advance()?.span,
            quoted,
        })
    }
    #[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
    pub(super) fn statement(&mut self, count: u64) -> Result<'s, Parsed<'s, 'g>> {
        if !self.at(Kind::From) {
            return Err(Diagnostic::unsupported(self.token.span));
        }
        self.expect(Kind::From)?;
        let relation = self.id()?;
        let has_where = self.take(Kind::Where)?.is_some();
        let mut predicate = self
            .grant
            .try_retained_vector(if has_where { count } else { 0 })
            .map_err(resource)?;
        if has_where {
            self.predicate(&mut predicate, count)?
        }
        self.expect(Kind::Select)?;
        let mut projection = self.grant.try_retained_vector(count).map_err(resource)?;
        projection.try_push(self.id()?).map_err(resource)?;
        while self.take(Kind::Comma)?.is_some() {
            projection.try_push(self.id()?).map_err(resource)?
        }
        let order = if let Some(start) = self.take(Kind::Order)? {
            self.expect(Kind::By)?;
            let name = self.id()?;
            let end = self.take(Kind::Asc)?.map_or(name.span, |t| t.span);
            Some(start.span.through(end).ok_or_else(|| self.syntax())?)
        } else {
            None
        };
        let limit = if let Some(start) = self.take(Kind::Limit)? {
            let end = self.expect(Kind::Unsigned)?.span;
            Some(start.span.through(end).ok_or_else(|| self.syntax())?)
        } else {
            None
        };
        self.take(Kind::Semi)?;
        self.expect(Kind::Eof)?;
        Ok(Parsed {
            source: self.source,
            relation,
            projection,
            predicate,
            order,
            limit,
        })
    }
}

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
    feature = "sdl-w1-syntax"
))]
#[allow(dead_code)] // Exact selected grammars use different subsets of these private helpers.
impl<'s, 'g> Parser<'s, '_, 'g> {
    pub(super) fn keyword_is(&mut self, k: &str) -> Result<'s, bool> {
        self.grant
            .consume_work(
                u64::try_from(self.token.span.raw().len()).map_err(|_| super::overflow())?,
            )
            .map_err(super::resource)?;
        Ok(self.token.span.raw().eq_ignore_ascii_case(k)
            && !matches!(
                self.token.kind,
                Kind::Identifier(true) | Kind::String | Kind::Parameter
            ))
    }
    pub(super) fn keyword(
        &mut self,
        k: &str,
    ) -> Result<'s, samueldb_language_api::SourceRange<'s>> {
        if self.keyword_is(k)? {
            Ok(self.advance()?.span)
        } else {
            Err(self.syntax())
        }
    }
    pub(super) fn opt_keyword(&mut self, k: &str) -> Result<'s, bool> {
        if self.keyword_is(k)? {
            self.advance()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    pub(super) fn parameter(&mut self) -> Result<'s, samueldb_language_api::SourceRange<'s>> {
        Ok(self.expect(Kind::Parameter)?.span)
    }
    pub(super) fn unsigned(
        &mut self,
        canonical: bool,
        positive: bool,
    ) -> Result<'s, samueldb_language_api::SourceRange<'s>> {
        let span = self.expect(Kind::Unsigned)?.span;
        let raw = span.raw();
        self.grant
            .consume_work(u64::try_from(raw.len()).map_err(|_| super::overflow())?)
            .map_err(super::resource)?;
        if (canonical && raw.len() > 1 && raw.starts_with('0'))
            || (positive && raw.bytes().all(|b| b == b'0'))
        {
            return Err(samueldb_language_api::Diagnostic::syntax(span));
        }
        Ok(span)
    }
    pub(super) fn fields(
        &mut self,
        count: u64,
    ) -> Result<'s, samueldb_resource::ChargedBuffer<'g, Vec<Name<'s>>>> {
        let mut out = self
            .grant
            .try_retained_vector(count)
            .map_err(super::resource)?;
        let parsed = (|| {
            out.try_push(self.id()?).map_err(super::resource)?;
            while self.take(Kind::Comma)?.is_some() {
                out.try_push(self.id()?).map_err(super::resource)?
            }
            Ok(())
        })();
        if let Err(e) = parsed {
            out.release_checked().map_err(super::resource)?;
            return Err(e);
        }
        Ok(out)
    }
    pub(super) fn finish<T: Copy, E: Copy>(
        &mut self,
        shape: T,
        projection: samueldb_resource::ChargedBuffer<'g, Vec<Name<'s>>>,
        predicate: samueldb_resource::ChargedBuffer<'g, Vec<samueldb_language_api::Expr<'s>>>,
        extra: samueldb_resource::ChargedBuffer<'g, Vec<E>>,
    ) -> Result<'s, crate::ParsedSyntax<'s, 'g, T, E>> {
        let stage = (|| {
            self.take(Kind::Semi)?;
            self.expect(Kind::Eof)?;
            let mut out = self.grant.try_retained_vector(1).map_err(super::resource)?;
            if let Err(e) = out.try_push(shape) {
                out.release_checked().map_err(super::resource)?;
                return Err(super::resource(e));
            }
            Ok(out)
        })();
        match stage {
            Ok(shape) => Ok(crate::ParsedSyntax {
                source: self.source,
                shape,
                projection,
                predicate,
                extra,
            }),
            Err(e) => {
                projection
                    .release_checked()
                    .and(predicate.release_checked())
                    .and(extra.release_checked())
                    .map_err(super::resource)?;
                Err(e)
            }
        }
    }
}
#[cfg(any(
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
#[allow(dead_code)]
impl<'s, 'g> Parser<'s, '_, 'g> {
    pub(super) fn where_predicate(
        &mut self,
        count: u64,
    ) -> Result<'s, samueldb_resource::ChargedBuffer<'g, Vec<samueldb_language_api::Expr<'s>>>>
    {
        let has = self.take(Kind::Where)?.is_some();
        let mut out = self
            .grant
            .try_retained_vector(if has { count } else { 0 })
            .map_err(super::resource)?;
        if has {
            if let Err(e) = self.predicate(&mut out, count) {
                out.release_checked().map_err(super::resource)?;
                return Err(e);
            }
        }
        Ok(out)
    }
}
#[cfg(any(
    feature = "sdl-g1-syntax",
    feature = "sdl-d1-syntax",
    feature = "sdl-w1-syntax"
))]
impl<'s, 'g> Parser<'s, '_, 'g> {
    pub(super) fn names_equal(&mut self, a: Name<'s>, b: Name<'s>) -> Result<'s, bool> {
        let a_raw = a.span.raw();
        let b_raw = b.span.raw();
        let work = a_raw
            .len()
            .checked_add(b_raw.len())
            .ok_or_else(super::overflow)?;
        self.grant
            .consume_work(u64::try_from(work).map_err(|_| super::overflow())?)
            .map_err(super::resource)?;
        // Compare normalized streams without an allocation. Quoted escapes are doubled backticks.
        let mut a_bytes = a_raw.as_bytes().iter().copied().peekable();
        let mut b_bytes = b_raw.as_bytes().iter().copied().peekable();
        let mut aa = a_bytes
            .by_ref()
            .take(if a.quoted {
                a_raw.len().saturating_sub(1)
            } else {
                a_raw.len()
            })
            .peekable();
        let mut bb = b_bytes
            .by_ref()
            .take(if b.quoted {
                b_raw.len().saturating_sub(1)
            } else {
                b_raw.len()
            })
            .peekable();
        if a.quoted {
            aa.next();
        }
        if b.quoted {
            bb.next();
        }
        loop {
            let x = aa.next().map(|x| {
                if a.quoted {
                    if x == b'`' && aa.peek() == Some(&b'`') {
                        aa.next();
                    }
                    x
                } else {
                    x.to_ascii_lowercase()
                }
            });
            let y = bb.next().map(|x| {
                if b.quoted {
                    if x == b'`' && bb.peek() == Some(&b'`') {
                        bb.next();
                    }
                    x
                } else {
                    x.to_ascii_lowercase()
                }
            });
            if x != y {
                return Ok(false);
            }
            if x.is_none() {
                return Ok(true);
            }
        }
    }
}
#[cfg(feature = "sdl-proc0-syntax")]
#[allow(dead_code)]
pub(crate) fn parse_procedure_fixture<'s, 'g>(
    src: &'s str,
    g: &mut samueldb_resource::RequestGrant<'g>,
) -> Result<'s, samueldb_resource::ChargedBuffer<'g, Vec<crate::ast::ProcedureFixtureSyntax<'s>>>> {
    use crate::ast::{ProcedureFixtureSyntax, ProcedureReturn};
    let (mut p, _) = super::begin_syntax(src, g)?;
    p.proc_keyword("PROCEDURE")?;
    let namespace = p.proc_bare()?;
    p.grant
        .consume_work(u64::try_from(namespace.span.raw().len()).map_err(|_| super::overflow())?)
        .map_err(super::resource)?;
    if !namespace.span.raw().eq_ignore_ascii_case("main") {
        return Err(p.syntax());
    }
    p.expect(Kind::Dot)?;
    let name = p.proc_bare()?;
    p.expect(Kind::Open)?;
    let formal = p.proc_bare()?;
    p.expect(Kind::Colon)?;
    let formal_type = p.proc_keyword("BOOLEAN")?;
    p.expect(Kind::Close)?;
    p.proc_keyword("RETURNS")?;
    let return_type = p.proc_keyword("BOOLEAN")?;
    p.proc_keyword("PURE")?;
    p.expect(Kind::BraceOpen)?;
    p.proc_keyword("RETURN")?;
    let returned = if p.at(Kind::True) || p.at(Kind::False) {
        let t = p.advance()?;
        ProcedureReturn::Literal(t.kind == Kind::True, t.span)
    } else {
        let n = p.proc_bare()?;
        p.grant
            .consume_work(u64::try_from(n.span.raw().len()).map_err(|_| super::overflow())?)
            .map_err(super::resource)?;
        if !n.span.raw().eq_ignore_ascii_case(formal.span.raw()) {
            return Err(p.syntax());
        }
        ProcedureReturn::Formal(n.span)
    };
    p.expect(Kind::Semi)?;
    p.expect(Kind::BraceClose)?;
    p.expect(Kind::Eof)?;
    let mut out = p.grant.try_retained_vector(1).map_err(super::resource)?;
    out.try_push(ProcedureFixtureSyntax {
        source: p.source,
        namespace,
        name,
        formal,
        formal_type,
        return_type,
        returned,
    })
    .map_err(super::resource)?;
    Ok(out)
}
#[cfg(feature = "sdl-proc0-syntax")]
#[allow(dead_code)]
impl<'s, 'g> Parser<'s, '_, 'g> {
    fn proc_bare(&mut self) -> Result<'s, Name<'s>> {
        if !self.at(Kind::Identifier(false)) {
            return Err(self.syntax());
        }
        self.id()
    }
    fn proc_keyword(&mut self, word: &str) -> Result<'s, samueldb_language_api::SourceRange<'s>> {
        let t = self.token;
        p_work(self, word)?;
        if t.kind != Kind::ProfileKeyword || !t.span.raw().eq_ignore_ascii_case(word) {
            return Err(self.syntax());
        }
        Ok(self.advance()?.span)
    }
}
#[cfg(feature = "sdl-proc0-syntax")]
#[allow(dead_code)]
fn p_work<'s>(p: &mut Parser<'s, '_, '_>, word: &str) -> Result<'s, ()> {
    p.grant
        .consume_work(u64::try_from(word.len()).map_err(|_| super::overflow())?)
        .map_err(super::resource)
}
#[cfg(all(test, feature = "sdl-proc0-syntax"))]
#[path = "../../../../../tests/integration/sdl_bounded_procedure.rs"]
mod procedure_fixture;
