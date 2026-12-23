//! Charged frontend-owned syntax; no execution state.
#[cfg(feature = "sdl0-q0")]
use samueldb_language_api::{Expr, Name, Source, SourceRange};
use samueldb_resource::ChargedBuffer;
#[cfg(feature = "sdl0-q0")]
pub struct Parsed<'s, 'g> {
    pub(crate) source: Source<'s>,
    pub(crate) relation: Name<'s>,
    pub(crate) projection: ChargedBuffer<'g, Vec<Name<'s>>>,
    pub(crate) predicate: ChargedBuffer<'g, Vec<Expr<'s>>>,
    pub(crate) order: Option<SourceRange<'s>>,
    pub(crate) limit: Option<SourceRange<'s>>,
}
#[cfg(feature = "sdl0-q0")]
impl Parsed<'_, '_> {
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.projection
            .release_checked()
            .and(self.predicate.release_checked())
    }
}

#[cfg(feature = "sdl-k1-local")]
pub struct ParsedK1<'s, 'g> {
    pub(crate) neutral: ChargedBuffer<'g, Vec<samueldb_language_api::LocalLookup<'s>>>,
}
#[cfg(feature = "sdl-k1-local")]
impl ParsedK1<'_, '_> {
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.neutral.release_checked()
    }
}
