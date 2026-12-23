#[cfg(feature = "sdl0-q0")]
use super::resource;
use super::{Parser, Result};
#[cfg(feature = "sdl0-q0")]
use crate::ast::Parsed;
use crate::lexer::Kind;
#[cfg(feature = "sdl0-q0")]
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
    #[cfg(feature = "sdl0-q0")]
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
