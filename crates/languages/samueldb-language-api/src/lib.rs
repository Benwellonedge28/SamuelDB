//! SDL-neutral borrowed local read syntax; no owner/runtime authority.
#![forbid(unsafe_code)]
#[cfg(any(
    feature = "neutral-sdl0-q0",
    feature = "neutral-sdl-k1-local",
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
mod diagnostics;
#[cfg(any(
    feature = "neutral-sdl0-q0",
    feature = "neutral-sdl-k1-local",
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
mod frontend;
#[cfg(any(
    feature = "neutral-sdl0-q0",
    feature = "neutral-sdl-k1-local",
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
mod request;
#[cfg(any(
    feature = "neutral-sdl0-q0",
    feature = "neutral-sdl-k1-local",
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
mod surface;
#[cfg(any(
    feature = "neutral-sdl0-q0",
    feature = "neutral-sdl-k1-local",
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
pub use diagnostics::{Diagnostic, DiagnosticKind};
#[cfg(any(
    feature = "neutral-sdl0-q0",
    feature = "neutral-sdl-k1-local",
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
pub use frontend::{Edition, Source, SourceRange};
#[cfg(feature = "neutral-sdl-k1-local")]
pub use request::LocalLookup;
#[cfg(feature = "neutral-sdl0-q0")]
pub use request::LocalRead;
#[cfg(any(
    feature = "neutral-sdl0-q0",
    feature = "neutral-sdl-k1-local",
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
pub use surface::{Atom, AtomKind, Compare, Expr, ExprKind, Name};

#[cfg(any(
    all(feature = "neutral-sdl-media1-syntax", feature = "neutral-sdl0-q0"),
    all(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-k1-local"
    ),
    all(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax"
    ),
    all(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-tensor1-syntax"
    ),
    all(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-v1-syntax"
    ),
    all(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-sp1-syntax"
    ),
    all(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-t1-syntax"
    ),
    all(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-stream1-syntax"
    ),
    all(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax",
        feature = "neutral-sdl-w1-syntax"
    ),
    all(feature = "neutral-sdl-mediaq1-syntax", feature = "neutral-sdl0-q0"),
    all(
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-k1-local"
    ),
    all(
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax"
    ),
    all(
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-v1-syntax"
    ),
    all(
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-sp1-syntax"
    ),
    all(
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-t1-syntax"
    ),
    all(
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-stream1-syntax"
    ),
    all(
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax",
        feature = "neutral-sdl-w1-syntax"
    ),
    all(feature = "neutral-sdl-tensor1-syntax", feature = "neutral-sdl0-q0"),
    all(
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-k1-local"
    ),
    all(
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax"
    ),
    all(
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-sp1-syntax"
    ),
    all(
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-t1-syntax"
    ),
    all(
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-stream1-syntax"
    ),
    all(
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax",
        feature = "neutral-sdl-w1-syntax"
    ),
    all(feature = "neutral-sdl-v1-syntax", feature = "neutral-sdl0-q0"),
    all(feature = "neutral-sdl-v1-syntax", feature = "neutral-sdl-k1-local"),
    all(feature = "neutral-sdl-v1-syntax", feature = "neutral-sdl-sp1-syntax"),
    all(feature = "neutral-sdl-v1-syntax", feature = "neutral-sdl-t1-syntax"),
    all(
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-stream1-syntax"
    ),
    all(feature = "neutral-sdl-v1-syntax", feature = "neutral-sdl-ts1-syntax"),
    all(feature = "neutral-sdl-sp1-syntax", feature = "neutral-sdl0-q0"),
    all(feature = "neutral-sdl-sp1-syntax", feature = "neutral-sdl-k1-local"),
    all(feature = "neutral-sdl-sp1-syntax", feature = "neutral-sdl-t1-syntax"),
    all(
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-stream1-syntax"
    ),
    all(feature = "neutral-sdl-sp1-syntax", feature = "neutral-sdl-ts1-syntax"),
    all(feature = "neutral-sdl-t1-syntax", feature = "neutral-sdl0-q0"),
    all(feature = "neutral-sdl-t1-syntax", feature = "neutral-sdl-k1-local"),
    all(
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax"
    ),
    all(feature = "neutral-sdl-t1-syntax", feature = "neutral-sdl-ts1-syntax"),
    all(feature = "neutral-sdl-stream1-syntax", feature = "neutral-sdl0-q0"),
    all(
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-k1-local"
    ),
    all(
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax",
        feature = "neutral-sdl-w1-syntax"
    ),
    all(feature = "neutral-sdl-ts1-syntax", feature = "neutral-sdl0-q0"),
    all(feature = "neutral-sdl-ts1-syntax", feature = "neutral-sdl-k1-local")
))]
compile_error!("Select separately approved SDL syntax profiles independently");
#[cfg(any(
    feature = "neutral-sdl-media1-syntax",
    feature = "neutral-sdl-mediaq1-syntax",
    feature = "neutral-sdl-tensor1-syntax",
    feature = "neutral-sdl-v1-syntax",
    feature = "neutral-sdl-sp1-syntax",
    feature = "neutral-sdl-t1-syntax",
    feature = "neutral-sdl-stream1-syntax",
    feature = "neutral-sdl-ts1-syntax",
    feature = "neutral-sdl-g1-syntax",
    feature = "neutral-sdl-d1-syntax",
    feature = "neutral-sdl-pol1-syntax",
    feature = "neutral-sdl-w1-syntax"
))]
pub use request::{NoExtra, SourceBound, SyntaxView};
#[cfg(feature = "neutral-sdl-media1-syntax")]
pub use surface::media::*;
#[cfg(feature = "neutral-sdl-mediaq1-syntax")]
pub use surface::media_search::*;
#[cfg(feature = "neutral-sdl-sp1-syntax")]
pub use surface::spatial::*;
#[cfg(feature = "neutral-sdl-stream1-syntax")]
pub use surface::subscription::*;
#[cfg(feature = "neutral-sdl-t1-syntax")]
pub use surface::temporal::*;
#[cfg(feature = "neutral-sdl-tensor1-syntax")]
pub use surface::tensor_slice::*;
#[cfg(feature = "neutral-sdl-ts1-syntax")]
pub use surface::time_series::*;
#[cfg(feature = "neutral-sdl-v1-syntax")]
pub use surface::vector_search::*;

#[cfg(all(
    feature = "neutral-sdl-g1-syntax",
    any(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl0-q0",
        feature = "neutral-sdl-k1-local"
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");

#[cfg(all(
    feature = "neutral-sdl-d1-syntax",
    any(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl0-q0",
        feature = "neutral-sdl-k1-local",
        feature = "neutral-sdl-g1-syntax"
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");

#[cfg(all(
    feature = "neutral-sdl-pol1-syntax",
    any(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl0-q0",
        feature = "neutral-sdl-k1-local",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax"
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");

#[cfg(all(
    feature = "neutral-sdl-w1-syntax",
    any(
        feature = "neutral-sdl-media1-syntax",
        feature = "neutral-sdl-mediaq1-syntax",
        feature = "neutral-sdl-tensor1-syntax",
        feature = "neutral-sdl-v1-syntax",
        feature = "neutral-sdl-sp1-syntax",
        feature = "neutral-sdl-t1-syntax",
        feature = "neutral-sdl-stream1-syntax",
        feature = "neutral-sdl-ts1-syntax",
        feature = "neutral-sdl0-q0",
        feature = "neutral-sdl-k1-local",
        feature = "neutral-sdl-g1-syntax",
        feature = "neutral-sdl-d1-syntax",
        feature = "neutral-sdl-pol1-syntax"
    )
))]
compile_error!("Select separately approved SDL syntax profiles independently");
#[cfg(feature = "neutral-sdl-g1-syntax")]
pub use surface::graph::*;
#[cfg(feature = "neutral-sdl-d1-syntax")]
pub use surface::lookup::{DocumentExtra, DocumentPath, DocumentRead, PathStep, PathStepKind};
#[cfg(feature = "neutral-sdl-pol1-syntax")]
pub use surface::policy::*;
#[cfg(feature = "neutral-sdl-w1-syntax")]
pub use surface::write::*;
