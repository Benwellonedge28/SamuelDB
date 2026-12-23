//! Charged frontend-owned syntax; no execution state.
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
use samueldb_language_api::{Expr, Name, Source, SourceRange};
#[cfg(not(feature = "sdl-proc0-syntax"))]
use samueldb_resource::ChargedBuffer;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
pub struct Parsed<'s, 'g> {
    pub(crate) source: Source<'s>,
    pub(crate) relation: Name<'s>,
    pub(crate) projection: ChargedBuffer<'g, Vec<Name<'s>>>,
    pub(crate) predicate: ChargedBuffer<'g, Vec<Expr<'s>>>,
    pub(crate) order: Option<SourceRange<'s>>,
    pub(crate) limit: Option<SourceRange<'s>>,
}
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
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
pub struct ParsedSyntax<'s, 'g, T: Copy, E: Copy = samueldb_language_api::NoExtra> {
    pub(crate) source: samueldb_language_api::Source<'s>,
    pub(crate) shape: ChargedBuffer<'g, Vec<T>>,
    pub(crate) projection: ChargedBuffer<'g, Vec<samueldb_language_api::Name<'s>>>,
    pub(crate) predicate: ChargedBuffer<'g, Vec<samueldb_language_api::Expr<'s>>>,
    pub(crate) extra: ChargedBuffer<'g, Vec<E>>,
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
impl<T: Copy, E: Copy> ParsedSyntax<'_, '_, T, E> {
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.shape
            .release_checked()
            .and(self.projection.release_checked())
            .and(self.predicate.release_checked())
            .and(self.extra.release_checked())
    }
}

#[cfg(feature = "sdl-proc0-syntax")]
#[allow(dead_code)] // Only the approved private verification child consumes this normal inert record.
#[derive(Clone, Copy)]
pub(crate) enum ProcedureReturn<'s> {
    Formal(samueldb_language_api::SourceRange<'s>),
    Literal(bool, samueldb_language_api::SourceRange<'s>),
}
#[cfg(feature = "sdl-proc0-syntax")]
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(crate) struct ProcedureFixtureSyntax<'s> {
    pub source: samueldb_language_api::Source<'s>,
    pub namespace: samueldb_language_api::Name<'s>,
    pub name: samueldb_language_api::Name<'s>,
    pub formal: samueldb_language_api::Name<'s>,
    pub formal_type: samueldb_language_api::SourceRange<'s>,
    pub return_type: samueldb_language_api::SourceRange<'s>,
    pub returned: ProcedureReturn<'s>,
}
