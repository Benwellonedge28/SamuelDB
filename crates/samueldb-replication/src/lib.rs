//! Pure REPL-MODEL0 scalar reference only; no replica provider.
#![forbid(unsafe_code)]
#![no_std]
#[cfg(feature = "repl-model0-reference")]
mod acknowledgement;
#[cfg(feature = "repl-model0-reference")]
mod apply;
#[cfg(feature = "repl-model0-reference")]
mod lag;
#[cfg(feature = "repl-model0-reference")]
mod repair;
#[cfg(feature = "repl-model0-reference")]
mod replica;
#[cfg(feature = "repl-model0-reference")]
mod stream;
#[cfg(feature = "repl-model0-reference")]
mod verification;
#[cfg(feature = "repl-model0-reference")]
pub use acknowledgement::*;
#[cfg(feature = "repl-model0-reference")]
pub use apply::*;
#[cfg(feature = "repl-model0-reference")]
pub use lag::*;
#[cfg(feature = "repl-model0-reference")]
pub use repair::*;
#[cfg(feature = "repl-model0-reference")]
pub use replica::*;
#[cfg(feature = "repl-model0-reference")]
pub use stream::*;
#[cfg(feature = "repl-model0-reference")]
pub use verification::*;
#[cfg(all(test, feature = "repl-model0-reference"))]
#[path = "../../../tests/fault/replica_failure.rs"]
mod replica_failure;
