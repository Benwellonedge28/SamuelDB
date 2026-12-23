//! # Ownership
//! Native G1-V inert error classification and redacted diagnostic facade.
//! # Does not own
//! Owner terminal evidence, transaction success or retry dispatch.
//! # Invariants
//! No provider, allocation or I/O is initialized by this crate.
//! # Integration
//! Operation owner → checked classification → authorized native result.
//! # Testing
//! Explicit feature selection; local classification and projection fixtures.

#![forbid(unsafe_code)]

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod diagnostic;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod error;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod error_category;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod error_code;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod error_context;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod result;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use diagnostic::Diagnostic;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use error::{EffectDisposition, G1vError, InvalidProjection, RetryAdvice};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use error_category::ErrorCategory;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use error_code::ErrorCode;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use error_context::{ErrorReason, OperationPhase};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use result::Result;

#[cfg(feature = "d1c-id1")]
pub use result::{project_durable, DurableOwnerObservation, DurableProjection};
