//! Exact independent physical coordinates and safe progression. No storage
//! accesses, checkpoint parsing, barrier qualification or authority mint.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhysicalCoordinate {
    pub writer: [u8; 16],
    pub object: u64,
    pub ordinal: u64,
}
impl PhysicalCoordinate {
    pub(crate) fn checked(self) -> Result<Self> {
        if self.writer == [0; 16] || self.object == 0 {
            return Err(corrupt());
        }
        Ok(self)
    }
    pub(crate) fn successor_ordinal(self) -> Result<u64> {
        self.ordinal.checked_add(1).ok_or_else(exhausted)
    }
}
pub(crate) fn corrupt() -> G1vError {
    G1vError::refusal(ErrorCode::Corrupt, OperationPhase::Validation)
}
pub(crate) fn exhausted() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
pub(crate) fn unavailable() -> G1vError {
    G1vError::unavailable_fence(OperationPhase::Validation)
}
pub(crate) fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
