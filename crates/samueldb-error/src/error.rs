//! # Ownership
//! Checked inert native error projection; private fields.
//! # Does not own
//! Transaction facts, fresh admission or proof of a commit/abort.
//! # Invariants
//! Reason, phase, classification and retry advice are structurally consistent.
//! # Integration
//! Owner-verified observation → checked projection → native error.
//! # Security
//! Public formatting and debug expose only category and phase, no detail.
//! # Testing
//! Contradictory combinations are rejected; classification never grants authority.

use crate::{Diagnostic, ErrorCategory, ErrorCode, ErrorReason, OperationPhase};
use core::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectDisposition {
    /// Inert description of the attempted operation, not a receipt.
    NoNewPublication,
    /// Owner reports unavailable/fenced state; no inferred known abort.
    FencedUnavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetryAdvice {
    Never,
    NewTx,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidProjection;

impl fmt::Display for InvalidProjection {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("invalid native error projection")
    }
}

impl std::error::Error for InvalidProjection {}

/// Fields cannot be constructed as a public unchecked record.
/// ```compile_fail
/// use samueldb_error::*;
/// let forged = G1vError { code: ErrorCode::Denied, phase: OperationPhase::Scope,
///     reason: None, disposition: EffectDisposition::NoNewPublication, retry: RetryAdvice::NewTx };
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct G1vError {
    code: ErrorCode,
    phase: OperationPhase,
    reason: Option<ErrorReason>,
    disposition: EffectDisposition,
    retry: RetryAdvice,
}

impl G1vError {
    /// Inert no-new-publication classification for an owner-observed refusal.
    /// No receipt, retry authority, or underlying state inspection is created.
    pub const fn refusal(code: ErrorCode, phase: OperationPhase) -> Self {
        Self {
            code,
            phase,
            reason: None,
            disposition: EffectDisposition::NoNewPublication,
            retry: RetryAdvice::Never,
        }
    }

    /// Inert classification of an owner-observed unavailable fence.
    pub const fn unavailable_fence(phase: OperationPhase) -> Self {
        Self {
            code: ErrorCode::Unavailable,
            phase,
            reason: None,
            disposition: EffectDisposition::FencedUnavailable,
            retry: RetryAdvice::Never,
        }
    }

    pub const fn division_by_zero(phase: OperationPhase) -> Self {
        Self {
            code: ErrorCode::InvalidValue,
            phase,
            reason: Some(ErrorReason::DivisionByZero),
            disposition: EffectDisposition::NoNewPublication,
            retry: RetryAdvice::Never,
        }
    }

    pub const fn checked_bound_overflow(phase: OperationPhase) -> Self {
        Self {
            code: ErrorCode::ResourceExhausted,
            phase,
            reason: Some(ErrorReason::CheckedBoundOverflow),
            disposition: EffectDisposition::NoNewPublication,
            retry: RetryAdvice::Never,
        }
    }

    pub const fn budget_exceeded(phase: OperationPhase) -> Self {
        Self {
            code: ErrorCode::ResourceExhausted,
            phase,
            reason: Some(ErrorReason::BudgetExceeded),
            disposition: EffectDisposition::NoNewPublication,
            retry: RetryAdvice::Never,
        }
    }

    pub const fn clock_unavailable(phase: OperationPhase) -> Self {
        Self {
            code: ErrorCode::Unavailable,
            phase,
            reason: Some(ErrorReason::ClockUnavailable),
            disposition: EffectDisposition::FencedUnavailable,
            retry: RetryAdvice::Never,
        }
    }

    pub const fn clock_regressed(phase: OperationPhase) -> Self {
        Self {
            code: ErrorCode::Unavailable,
            phase,
            reason: Some(ErrorReason::ClockRegressed),
            disposition: EffectDisposition::FencedUnavailable,
            retry: RetryAdvice::Never,
        }
    }

    /// Constructs inert classification only. The operation owner is responsible
    /// for verifying its observation. A value never authorizes retry or effects.
    pub fn project(
        code: ErrorCode,
        phase: OperationPhase,
        reason: Option<ErrorReason>,
        disposition: EffectDisposition,
        retry: RetryAdvice,
    ) -> core::result::Result<Self, InvalidProjection> {
        if reason.is_some_and(|r| !r.matches(code))
            || (disposition == EffectDisposition::FencedUnavailable
                && code != ErrorCode::Unavailable)
            || (retry == RetryAdvice::NewTx
                && (disposition != EffectDisposition::NoNewPublication
                    || !matches!(
                        code,
                        ErrorCode::Busy
                            | ErrorCode::Expired
                            | ErrorCode::Serialization
                            | ErrorCode::Cancelled
                    )))
        {
            return Err(InvalidProjection);
        }
        Ok(Self {
            code,
            phase,
            reason,
            disposition,
            retry,
        })
    }

    pub const fn code(&self) -> ErrorCode {
        self.code
    }
    pub const fn category(&self) -> ErrorCategory {
        self.code.category()
    }
    pub const fn phase(&self) -> OperationPhase {
        self.phase
    }
    pub const fn reason(&self) -> Option<ErrorReason> {
        self.reason
    }
    pub const fn disposition(&self) -> EffectDisposition {
        self.disposition
    }
    pub const fn retry_advice(&self) -> RetryAdvice {
        self.retry
    }

    pub const fn diagnostic(&self) -> Diagnostic {
        Diagnostic::new(self.category(), self.phase)
    }
}

impl fmt::Debug for G1vError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.diagnostic().fmt(f)
    }
}

impl fmt::Display for G1vError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.diagnostic().fmt(f)
    }
}
impl std::error::Error for G1vError {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numeric_reason_and_code_consistent() {
        let e = G1vError::project(
            ErrorCode::InvalidValue,
            OperationPhase::Validation,
            Some(ErrorReason::DivisionByZero),
            EffectDisposition::NoNewPublication,
            RetryAdvice::Never,
        )
        .unwrap();
        assert_eq!(e.category(), ErrorCategory::Validation);
        assert_eq!(e.reason(), Some(ErrorReason::DivisionByZero));
        assert!(G1vError::project(
            ErrorCode::Denied,
            OperationPhase::Scope,
            Some(ErrorReason::DivisionByZero),
            EffectDisposition::NoNewPublication,
            RetryAdvice::Never
        )
        .is_err());
    }
    #[test]
    fn no_advice_for_denial_or_unknown_effect() {
        for (code, effect) in [
            (ErrorCode::Denied, EffectDisposition::NoNewPublication),
            (ErrorCode::Unavailable, EffectDisposition::FencedUnavailable),
        ] {
            assert!(G1vError::project(
                code,
                OperationPhase::Admission,
                None,
                effect,
                RetryAdvice::NewTx
            )
            .is_err());
        }
    }
    #[test]
    fn fence_cannot_disguise_validation_failure() {
        assert!(G1vError::project(
            ErrorCode::InvalidValue,
            OperationPhase::Validation,
            None,
            EffectDisposition::FencedUnavailable,
            RetryAdvice::Never
        )
        .is_err());
    }
    #[test]
    fn eligible_advice_is_only_inert_classification() {
        let e = G1vError::project(
            ErrorCode::Busy,
            OperationPhase::Admission,
            None,
            EffectDisposition::NoNewPublication,
            RetryAdvice::NewTx,
        )
        .unwrap();
        assert_eq!(e.retry_advice(), RetryAdvice::NewTx);
    }
    #[test]
    fn debug_and_display_do_not_expose_reason_or_retry() {
        let e = G1vError::project(
            ErrorCode::InvalidValue,
            OperationPhase::Validation,
            Some(ErrorReason::DivisionByZero),
            EffectDisposition::NoNewPublication,
            RetryAdvice::Never,
        )
        .unwrap();
        assert_eq!(
            format!("{e:?}"),
            "Diagnostic { category: Validation, phase: Validation }"
        );
        assert_eq!(format!("{e}"), "Validation / Validation");
    }
}
