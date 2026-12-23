//! SDL-neutral borrowed local read syntax; no owner/runtime authority.
#![forbid(unsafe_code)]
#[cfg(any(feature = "neutral-sdl0-q0", feature = "neutral-sdl-k1-local"))]
mod diagnostics;
#[cfg(any(feature = "neutral-sdl0-q0", feature = "neutral-sdl-k1-local"))]
mod frontend;
#[cfg(any(feature = "neutral-sdl0-q0", feature = "neutral-sdl-k1-local"))]
mod request;
#[cfg(any(feature = "neutral-sdl0-q0", feature = "neutral-sdl-k1-local"))]
mod surface;
#[cfg(any(feature = "neutral-sdl0-q0", feature = "neutral-sdl-k1-local"))]
pub use diagnostics::{Diagnostic, DiagnosticKind};
#[cfg(any(feature = "neutral-sdl0-q0", feature = "neutral-sdl-k1-local"))]
pub use frontend::{Edition, Source, SourceRange};
#[cfg(feature = "neutral-sdl-k1-local")]
pub use request::LocalLookup;
#[cfg(feature = "neutral-sdl0-q0")]
pub use request::LocalRead;
#[cfg(any(feature = "neutral-sdl0-q0", feature = "neutral-sdl-k1-local"))]
pub use surface::{Atom, AtomKind, Compare, Expr, ExprKind, Name};
