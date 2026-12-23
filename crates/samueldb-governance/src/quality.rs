//! Collector interruption cannot erase observed failures.
use crate::*;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CollectorState {
    Complete,
    Interrupted,
    Unavailable,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QualityInput {
    pub basis: Basis,
    pub expected_fixture: u64,
    pub actual_fixture: u64,
    pub expected_oracle: u64,
    pub actual_oracle: u64,
    pub observed_violation: bool,
    pub collector: CollectorState,
    pub all_required_pass: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QualityResult {
    Fail,
    Blocked,
    Interrupted,
    Pass,
    Incomplete,
}
pub(crate) fn reduce(
    basis: Basis,
    input: QualityInput,
    work: &mut u64,
) -> Result<QualityResult, EvidenceError> {
    charge(work, 1)?;
    same_basis(basis, input.basis)?;
    if input.expected_fixture != input.actual_fixture
        || input.expected_oracle != input.actual_oracle
    {
        return Err(EvidenceError::BasisMismatch);
    }
    Ok(if input.observed_violation {
        QualityResult::Fail
    } else {
        match input.collector {
            CollectorState::Unavailable => QualityResult::Blocked,
            CollectorState::Interrupted => QualityResult::Interrupted,
            CollectorState::Complete if input.all_required_pass => QualityResult::Pass,
            CollectorState::Complete => QualityResult::Incomplete,
        }
    })
}
