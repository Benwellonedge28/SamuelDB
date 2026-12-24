use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;
pub fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
pub fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
pub fn unsupported() -> G1vError {
    G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Admission)
}
pub fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
pub(crate) fn incomplete() -> G1vError {
    G1vError::refusal(ErrorCode::Unavailable, OperationPhase::Validation)
}
pub fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| exhausted())
}
pub fn step(g: &mut RequestGrant<'_>, stop: &AtomicBool, n: u64) -> Result<()> {
    if stop.load(Ordering::Acquire) {
        return Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Admission,
        ));
    }
    g.consume_work(n)
}
