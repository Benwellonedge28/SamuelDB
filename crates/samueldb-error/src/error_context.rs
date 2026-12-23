//! Named native phases and bounded typed cause vocabulary.
//! Unapproved strings, paths, source offsets and identities have no carrier here.

use crate::ErrorCode;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationPhase {
    Scope,
    Admission,
    Validation,
    Publication,
    Cleanup,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ErrorReason {
    DivisionByZero,
    CheckedBoundOverflow,
    BudgetExceeded,
    ClockUnavailable,
    ClockRegressed,
}

impl ErrorReason {
    pub(crate) const fn matches(self, code: ErrorCode) -> bool {
        matches!(
            (self, code),
            (Self::DivisionByZero, ErrorCode::InvalidValue)
                | (
                    Self::CheckedBoundOverflow | Self::BudgetExceeded,
                    ErrorCode::ResourceExhausted
                )
                | (
                    Self::ClockUnavailable | Self::ClockRegressed,
                    ErrorCode::Unavailable
                )
        )
    }
}
