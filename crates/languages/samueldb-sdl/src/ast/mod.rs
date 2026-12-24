mod statement;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
pub use statement::Parsed;
#[cfg(feature = "sdl-k1-local")]
pub use statement::ParsedK1;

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
pub use statement::ParsedSyntax;
#[cfg(feature = "sdl-w1-syntax")]
mod write;
#[cfg(feature = "sdl-w1-syntax")]
pub use write::ParsedWrite;

#[cfg(feature = "sdl-proc0-syntax")]
pub(crate) use statement::{ProcedureFixtureSyntax, ProcedureReturn};
