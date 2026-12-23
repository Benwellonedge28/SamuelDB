//! MODEL-TS1-window-pure exact signed Integer ticks and half-open bucket.
mod sample;
mod timestamp;
mod window;
use core::sync::atomic::{AtomicBool, Ordering};
pub use sample::{sample, Sample, SampleInput};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
pub use timestamp::{tick, Axis, Tick};
pub use window::{bucket, Bucket, Window};
pub type Id = [u8; 16];
fn check(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
