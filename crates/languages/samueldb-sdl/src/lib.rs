//! Explicit SDL edition 0.1 local read syntax only, not execution.
#![forbid(unsafe_code)]
#[cfg(any(feature = "sdl0-q0", feature = "sdl-k1-local"))]
mod ast;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-k1-local"))]
mod lexer;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-k1-local"))]
mod lowering;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-k1-local"))]
mod parser;
#[cfg(feature = "sdl0-q0")]
pub use ast::Parsed;
#[cfg(feature = "sdl0-q0")]
pub use parser::parse_sdl0;

#[cfg(feature = "sdl-k1-local")]
pub use ast::ParsedK1;
#[cfg(feature = "sdl-k1-local")]
pub use parser::parse_sdl_k1;
