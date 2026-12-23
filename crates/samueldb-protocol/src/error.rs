//! Native inert failure projection, never serialized W1 errors or advice.
use samueldb_error::{ErrorCode, G1vError, OperationPhase};
pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
pub(crate) fn unsupported() -> G1vError {
    G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Validation)
}
pub(crate) fn exhausted() -> G1vError {
    G1vError::refusal(ErrorCode::ResourceExhausted, OperationPhase::Admission)
}
