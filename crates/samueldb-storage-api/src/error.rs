//! Use the original bounded native error vocabulary, not a storage-specific alias.
use samueldb_error::OperationPhase;
pub use samueldb_error::{ErrorCode, G1vError, Result};
pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
pub(crate) fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
pub(crate) fn unsupported() -> G1vError {
    G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Admission)
}
pub(crate) fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
