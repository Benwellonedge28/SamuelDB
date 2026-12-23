//! Scoped D1C-ID1 owner composition preflight only. Core retains lifecycle,
//! Registry retains current binding and provider owns physical/recovery proof.
#![forbid(unsafe_code)]
#[cfg(feature = "d1c-id1")]
mod builder;
#[cfg(feature = "d1c-id1")]
mod ports;
#[cfg(feature = "d1c-id1")]
mod profile;
#[cfg(feature = "d1c-id1")]
mod readiness;
#[cfg(feature = "d1c-id1")]
pub use builder::{prepare_assembly, prepare_bootstrap_assembly, PreparedAssembly};
#[cfg(feature = "d1c-id1")]
pub use profile::ProfileRequest;
#[cfg(feature = "d1c-id1")]
pub use readiness::{ReadinessReport, ReadinessState};
#[cfg(feature = "d1c-id1")]
fn denied() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::Denied,
        samueldb_error::OperationPhase::Scope,
    )
}
#[cfg(feature = "d1c-id1")]
fn unsupported() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::Unsupported,
        samueldb_error::OperationPhase::Admission,
    )
}
