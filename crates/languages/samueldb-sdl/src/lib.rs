//! Explicit SDL edition 0.1 local read syntax only, not execution.
#![forbid(unsafe_code)]
#[cfg(any(
    feature = "sdl0-q0",
    feature = "sdl-fmt1-q0-syntax",
    feature = "sdl-k1-local",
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
mod ast;
#[cfg(any(
    feature = "sdl0-q0",
    feature = "sdl-fmt1-q0-syntax",
    feature = "sdl-k1-local",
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
mod lexer;
#[cfg(any(
    feature = "sdl0-q0",
    feature = "sdl-fmt1-q0-syntax",
    feature = "sdl-k1-local",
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
mod lowering;
#[cfg(any(
    feature = "sdl0-q0",
    feature = "sdl-fmt1-q0-syntax",
    feature = "sdl-k1-local",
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
mod parser;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
pub use ast::Parsed;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
pub use parser::parse_sdl0;

#[cfg(feature = "sdl-k1-local")]
pub use ast::ParsedK1;
#[cfg(feature = "sdl-k1-local")]
pub use parser::parse_sdl_k1;

#[cfg(any(
    all(feature = "sdl-media1-syntax", feature = "sdl0-q0"),
    all(feature = "sdl-media1-syntax", feature = "sdl-k1-local"),
    all(feature = "sdl-media1-syntax", feature = "sdl-mediaq1-syntax"),
    all(feature = "sdl-media1-syntax", feature = "sdl-tensor1-syntax"),
    all(feature = "sdl-media1-syntax", feature = "sdl-v1-syntax"),
    all(feature = "sdl-media1-syntax", feature = "sdl-sp1-syntax"),
    all(feature = "sdl-media1-syntax", feature = "sdl-t1-syntax"),
    all(feature = "sdl-media1-syntax", feature = "sdl-stream1-syntax"),
    all(feature = "sdl-media1-syntax", feature = "sdl-ts1-syntax"),
    all(feature = "sdl-mediaq1-syntax", feature = "sdl0-q0"),
    all(feature = "sdl-mediaq1-syntax", feature = "sdl-k1-local"),
    all(feature = "sdl-mediaq1-syntax", feature = "sdl-tensor1-syntax"),
    all(feature = "sdl-mediaq1-syntax", feature = "sdl-v1-syntax"),
    all(feature = "sdl-mediaq1-syntax", feature = "sdl-sp1-syntax"),
    all(feature = "sdl-mediaq1-syntax", feature = "sdl-t1-syntax"),
    all(feature = "sdl-mediaq1-syntax", feature = "sdl-stream1-syntax"),
    all(feature = "sdl-mediaq1-syntax", feature = "sdl-ts1-syntax"),
    all(feature = "sdl-tensor1-syntax", feature = "sdl0-q0"),
    all(feature = "sdl-tensor1-syntax", feature = "sdl-k1-local"),
    all(feature = "sdl-tensor1-syntax", feature = "sdl-v1-syntax"),
    all(feature = "sdl-tensor1-syntax", feature = "sdl-sp1-syntax"),
    all(feature = "sdl-tensor1-syntax", feature = "sdl-t1-syntax"),
    all(feature = "sdl-tensor1-syntax", feature = "sdl-stream1-syntax"),
    all(feature = "sdl-tensor1-syntax", feature = "sdl-ts1-syntax"),
    all(feature = "sdl-v1-syntax", feature = "sdl0-q0"),
    all(feature = "sdl-v1-syntax", feature = "sdl-k1-local"),
    all(feature = "sdl-v1-syntax", feature = "sdl-sp1-syntax"),
    all(feature = "sdl-v1-syntax", feature = "sdl-t1-syntax"),
    all(feature = "sdl-v1-syntax", feature = "sdl-stream1-syntax"),
    all(feature = "sdl-v1-syntax", feature = "sdl-ts1-syntax"),
    all(feature = "sdl-sp1-syntax", feature = "sdl0-q0"),
    all(feature = "sdl-sp1-syntax", feature = "sdl-k1-local"),
    all(feature = "sdl-sp1-syntax", feature = "sdl-t1-syntax"),
    all(feature = "sdl-sp1-syntax", feature = "sdl-stream1-syntax"),
    all(feature = "sdl-sp1-syntax", feature = "sdl-ts1-syntax"),
    all(feature = "sdl-t1-syntax", feature = "sdl0-q0"),
    all(feature = "sdl-t1-syntax", feature = "sdl-k1-local"),
    all(feature = "sdl-t1-syntax", feature = "sdl-stream1-syntax"),
    all(feature = "sdl-t1-syntax", feature = "sdl-ts1-syntax"),
    all(feature = "sdl-stream1-syntax", feature = "sdl0-q0"),
    all(feature = "sdl-stream1-syntax", feature = "sdl-k1-local"),
    all(feature = "sdl-stream1-syntax", feature = "sdl-ts1-syntax"),
    all(feature = "sdl-ts1-syntax", feature = "sdl0-q0"),
    all(feature = "sdl-ts1-syntax", feature = "sdl-k1-local")
))]
compile_error!("Select separately approved SDL syntax profiles independently");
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
pub use ast::ParsedSyntax;
#[cfg(feature = "sdl-media1-syntax")]
pub use parser::parse_media1_syntax;
#[cfg(feature = "sdl-mediaq1-syntax")]
pub use parser::parse_mediaq1_syntax;
#[cfg(feature = "sdl-sp1-syntax")]
pub use parser::parse_sp1_syntax;
#[cfg(feature = "sdl-stream1-syntax")]
pub use parser::parse_stream1_syntax;
#[cfg(feature = "sdl-t1-syntax")]
pub use parser::parse_t1_syntax;
#[cfg(feature = "sdl-tensor1-syntax")]
pub use parser::parse_tensor1_syntax;
#[cfg(feature = "sdl-ts1-syntax")]
pub use parser::parse_ts1_syntax;
#[cfg(feature = "sdl-v1-syntax")]
pub use parser::parse_v1_syntax;

#[cfg(feature = "sdl-fmt1-q0-syntax")]
mod formatter;
#[cfg(feature = "sdl-fmt1-q0-syntax")]
pub use formatter::{format_sdl_q0, Formatted, TokenMap};
#[cfg(all(
    feature = "sdl-fmt1-q0-syntax",
    any(
        feature = "sdl0-q0",
        feature = "sdl-k1-local",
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
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");

#[cfg(all(
    feature = "sdl-g1-syntax",
    any(
        feature = "sdl-media1-syntax",
        feature = "sdl-mediaq1-syntax",
        feature = "sdl-tensor1-syntax",
        feature = "sdl-v1-syntax",
        feature = "sdl-sp1-syntax",
        feature = "sdl-t1-syntax",
        feature = "sdl-stream1-syntax",
        feature = "sdl-ts1-syntax",
        feature = "sdl0-q0",
        feature = "sdl-k1-local",
        feature = "sdl-fmt1-q0-syntax"
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");

#[cfg(all(
    feature = "sdl-d1-syntax",
    any(
        feature = "sdl-media1-syntax",
        feature = "sdl-mediaq1-syntax",
        feature = "sdl-tensor1-syntax",
        feature = "sdl-v1-syntax",
        feature = "sdl-sp1-syntax",
        feature = "sdl-t1-syntax",
        feature = "sdl-stream1-syntax",
        feature = "sdl-ts1-syntax",
        feature = "sdl0-q0",
        feature = "sdl-k1-local",
        feature = "sdl-fmt1-q0-syntax",
        feature = "sdl-g1-syntax"
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");

#[cfg(all(
    feature = "sdl-pol1-syntax",
    any(
        feature = "sdl-media1-syntax",
        feature = "sdl-mediaq1-syntax",
        feature = "sdl-tensor1-syntax",
        feature = "sdl-v1-syntax",
        feature = "sdl-sp1-syntax",
        feature = "sdl-t1-syntax",
        feature = "sdl-stream1-syntax",
        feature = "sdl-ts1-syntax",
        feature = "sdl0-q0",
        feature = "sdl-k1-local",
        feature = "sdl-fmt1-q0-syntax",
        feature = "sdl-g1-syntax",
        feature = "sdl-d1-syntax"
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");

#[cfg(all(
    feature = "sdl-w1-syntax",
    any(
        feature = "sdl-media1-syntax",
        feature = "sdl-mediaq1-syntax",
        feature = "sdl-tensor1-syntax",
        feature = "sdl-v1-syntax",
        feature = "sdl-sp1-syntax",
        feature = "sdl-t1-syntax",
        feature = "sdl-stream1-syntax",
        feature = "sdl-ts1-syntax",
        feature = "sdl0-q0",
        feature = "sdl-k1-local",
        feature = "sdl-fmt1-q0-syntax",
        feature = "sdl-g1-syntax",
        feature = "sdl-d1-syntax",
        feature = "sdl-pol1-syntax"
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");

#[cfg(feature = "sdl-w1-syntax")]
pub use ast::ParsedWrite;
#[cfg(feature = "sdl-d1-syntax")]
pub use parser::parse_d1_syntax;
#[cfg(feature = "sdl-g1-syntax")]
pub use parser::parse_g1_syntax;
#[cfg(feature = "sdl-pol1-syntax")]
pub use parser::parse_pol1_syntax;
#[cfg(feature = "sdl-w1-syntax")]
pub use parser::parse_w1_syntax;

#[cfg(all(
    feature = "sdl-proc0-syntax",
    any(
        feature = "sdl0-q0",
        feature = "sdl-k1-local",
        feature = "sdl-fmt1-q0-syntax",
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
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");
