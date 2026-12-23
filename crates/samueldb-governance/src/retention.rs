//! Exact copy closure evidence only; no deletion or destruction.
use crate::*;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CopyState {
    Removed,
    Retained,
    Unknown,
}
pub struct RetentionInput<'a> {
    pub copies: &'a [Fact<CopyState>],
    pub complete: bool,
    pub hold: Fact<Known<bool>>,
    pub pin: Fact<Known<bool>>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetentionResult {
    Blocked,
    Unresolved,
    ResidualCopies,
    ObservedClosed,
}
pub(crate) fn reduce(
    basis: Basis,
    input: RetentionInput<'_>,
    work: &mut u64,
) -> Result<RetentionResult, EvidenceError> {
    charge(
        work,
        units(input.copies.len())?
            .checked_add(2)
            .ok_or(EvidenceError::Exhausted)?,
    )?;
    same_basis(basis, input.hold.basis)?;
    same_basis(basis, input.pin.basis)?;
    let blocked =
        input.hold.value == Known::Present(true) || input.pin.value == Known::Present(true);
    let mut unresolved = !input.complete
        || input.copies.is_empty()
        || input.hold.value == Known::Unknown
        || input.pin.value == Known::Unknown;
    let mut retained = false;
    for copy in input.copies {
        same_basis(basis, copy.basis)?;
        match copy.value {
            CopyState::Retained => retained = true,
            CopyState::Unknown => unresolved = true,
            _ => {}
        }
    }
    Ok(if blocked {
        RetentionResult::Blocked
    } else if unresolved {
        RetentionResult::Unresolved
    } else if retained {
        RetentionResult::ResidualCopies
    } else {
        RetentionResult::ObservedClosed
    })
}
