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

/// Required current active hold on an exact source member/version and exact
/// retained target-copy locator/generation. The independent lineage/current
/// governance owner supplies the expected complete ordered obligation list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RestoreHoldObligation {
    pub source_member: [u8; 32],
    pub source_version: u64,
    pub target_copy: [u8; 32],
    pub target_generation: u64,
    pub hold: [u8; 16],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestoreHoldRegistration {
    RegisteredRetained,
    Missing,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RestoreHoldFact {
    pub scope: RestoreGovernanceScope,
    pub obligation: RestoreHoldObligation,
    pub registration: Known<RestoreHoldRegistration>,
}
/// Expected complete current census digest metadata (including a known
/// empty inventory). Unknown never means no holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RestoreHoldCensus {
    pub scope: RestoreGovernanceScope,
    pub digest: Known<[u8; 32]>,
}
/// Original source must still be retained pending future checked handoff.
/// A local state value is not a physical pin proof or release grant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RestoreSourcePin {
    pub scope: RestoreGovernanceScope,
    pub state: CopyState,
}
/// Inert metadata result, not erasure, source release or target publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestoreHoldReview {
    CandidateContinuity,
    Blocked,
    Unresolved,
}

/// Exact current scoped hold continuity review. Reuses the existing copy
/// state model but never calls a disposal reducer to infer preservation from
/// deletion state. This does not establish actual complete census, policy,
/// suppression, physical holds or provider authority.
pub fn review_restore_holds(
    scope: RestoreGovernanceScope,
    census: RestoreHoldCensus,
    source: RestoreSourcePin,
    expected: &[RestoreHoldObligation],
    observed: &[RestoreHoldFact],
    work: &mut u64,
) -> Result<RestoreHoldReview, EvidenceError> {
    scope.validate()?;
    let n = units(expected.len())?;
    let m = units(observed.len())?;
    let k = n.saturating_sub(1);
    let pairs = if n % 2 == 0 {
        (n / 2).checked_mul(k)
    } else {
        n.checked_mul(k / 2)
    }
    .ok_or(EvidenceError::Exhausted)?;
    charge(
        work,
        n.checked_add(m)
            .and_then(|v| v.checked_add(pairs))
            .and_then(|v| v.checked_add(2))
            .ok_or(EvidenceError::Exhausted)?,
    )?;
    if census.scope != scope || source.scope != scope {
        return Err(EvidenceError::BasisMismatch);
    }
    let mut unresolved = expected.len() != observed.len() || source.state == CopyState::Unknown;
    let mut blocked = source.state == CopyState::Removed;
    match census.digest {
        Known::Unknown => unresolved = true,
        Known::Present(digest) if digest != scope.hold_coverage_digest => {
            return Err(EvidenceError::BasisMismatch)
        }
        _ => (),
    }
    for (i, obligation) in expected.iter().enumerate() {
        if obligation.source_member == [0; 32]
            || obligation.target_copy == [0; 32]
            || obligation.hold == [0; 16]
        {
            return Err(EvidenceError::BasisMismatch);
        }
        for prior in &expected[..i] {
            if prior == obligation {
                return Err(EvidenceError::DuplicateOccurrence);
            }
        }
    }
    // Missing known obligations cannot create positive continuity. An
    // extra observed registration has no expected scope and is refused.
    if observed.len() > expected.len() {
        return Err(EvidenceError::BasisMismatch);
    }
    for (required, fact) in expected.iter().zip(observed) {
        if fact.scope != scope || fact.obligation != *required {
            return Err(EvidenceError::BasisMismatch);
        }
        match fact.registration {
            Known::Present(RestoreHoldRegistration::Missing) => blocked = true,
            Known::Unknown => unresolved = true,
            Known::Present(RestoreHoldRegistration::RegisteredRetained) => (),
        }
    }
    Ok(if blocked {
        RestoreHoldReview::Blocked
    } else if unresolved {
        RestoreHoldReview::Unresolved
    } else {
        RestoreHoldReview::CandidateContinuity
    })
}
