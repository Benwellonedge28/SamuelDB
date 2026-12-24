//! Default-inert WAL diagnostic fixture. No writer, replay, format or sink.
#![forbid(unsafe_code)]

//! Writer/replay/provider authority is not exposed by the diagnostic cell.
//! The projection cannot be substituted for a qualified WAL writer.
//!
//! ```compile_fail
//! use samueldb_wal::WalWriter;
//! ```

#[cfg(feature = "wal-diag-v1")]
mod log;

#[cfg(feature = "wal-diag-v1")]
pub use log::{
    project, Detail, DiagnosticAdmission, DiagnosticRecord, Disposition, FixtureScope,
    ObservedOutcome, Stage,
};

#[cfg(all(feature = "d1c-id1", feature = "wal-diag-v1"))]
compile_error!("Select D1C-ID1 WAL independently of wal-diag-v1");

#[cfg(feature = "d1c-id1")]
mod flush;
#[cfg(feature = "d1c-id1")]
mod reader;
#[cfg(feature = "d1c-id1")]
mod record;
#[cfg(feature = "d1c-id1")]
mod sequence;
#[cfg(feature = "d1c-id1")]
mod validation;
#[cfg(feature = "d1c-id1")]
mod writer;

#[cfg(feature = "d1c-id1")]
pub use flush::*;
#[cfg(feature = "d1c-id1")]
pub use reader::*;
#[cfg(feature = "d1c-id1")]
pub use record::*;
#[cfg(feature = "d1c-id1")]
pub use sequence::*;
#[cfg(feature = "d1c-id1")]
pub use validation::*;
#[cfg(feature = "d1c-id1")]
pub use writer::*;

#[cfg(feature = "d1c-id1")]
fn step(
    g: &mut samueldb_resource::RequestGrant<'_>,
    cancel: &core::sync::atomic::AtomicBool,
    work: u64,
) -> samueldb_error::Result<()> {
    check_cancel(cancel)?;
    g.consume_work(work)
}
#[cfg(feature = "d1c-id1")]
fn check_cancel(cancel: &core::sync::atomic::AtomicBool) -> samueldb_error::Result<()> {
    if cancel.load(core::sync::atomic::Ordering::Acquire) {
        Err(error(samueldb_error::ErrorCode::Cancelled))
    } else {
        Ok(())
    }
}
#[cfg(feature = "d1c-id1")]
fn error(code: samueldb_error::ErrorCode) -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(code, samueldb_error::OperationPhase::Validation)
}
#[cfg(feature = "d1c-id1")]
fn invalid() -> samueldb_error::G1vError {
    error(samueldb_error::ErrorCode::InvalidValue)
}
#[cfg(feature = "d1c-id1")]
fn exhausted() -> samueldb_error::G1vError {
    error(samueldb_error::ErrorCode::ResourceExhausted)
}
#[cfg(feature = "d1c-id1")]
fn n(x: usize) -> samueldb_error::Result<u64> {
    u64::try_from(x).map_err(|_| exhausted())
}

#[cfg(feature = "archive-id1")]
mod archive;
#[cfg(feature = "archive-id1")]
pub use archive::*;
