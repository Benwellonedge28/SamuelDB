//! Pure process-local STREAM1-STEP0 reference, no transport or source authority.
#![forbid(unsafe_code)]
#[cfg(feature = "stream1-step0-reference")]
mod checkpoint;
#[cfg(feature = "stream1-step0-reference")]
mod delivery;
#[cfg(feature = "stream1-step0-reference")]
mod publisher;
#[cfg(feature = "stream1-step0-reference")]
mod restart_resume;
#[cfg(feature = "stream1-step0-reference")]
mod stream;
#[cfg(feature = "stream1-step0-reference")]
mod subscriber;
#[cfg(feature = "stream1-step0-reference")]
pub use checkpoint::frontier;
#[cfg(feature = "stream1-step0-reference")]
pub use delivery::{Batch, Receipt};
#[cfg(feature = "stream1-step0-reference")]
pub use restart_resume::resume;
#[cfg(feature = "stream1-step0-reference")]
pub use stream::*;
#[cfg(all(test, feature = "stream1-step0-reference"))]
#[path = "../../../tests/integration/idempotency_and_delivery_receipts.rs"]
mod idempotency_and_delivery_receipts;
