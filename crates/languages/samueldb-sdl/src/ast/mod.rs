mod statement;
#[cfg(feature = "sdl0-q0")]
pub use statement::Parsed;
#[cfg(feature = "sdl-k1-local")]
pub use statement::ParsedK1;
