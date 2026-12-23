//! Explicit route inventory candidate only, not placement.
use crate::*;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HopEligibility {
    Eligible,
    Prohibited,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResidencyResult {
    Prohibited,
    Unresolved,
    CandidateEligible,
}
pub(crate) fn reduce(
    basis: Basis,
    hops: &[Fact<HopEligibility>],
    complete: bool,
    work: &mut u64,
) -> Result<ResidencyResult, EvidenceError> {
    charge(work, units(hops.len())?)?;
    let mut prohibited = false;
    let mut unresolved = !complete || hops.is_empty();
    for hop in hops {
        same_basis(basis, hop.basis)?;
        match hop.value {
            HopEligibility::Prohibited => prohibited = true,
            HopEligibility::Unknown => unresolved = true,
            _ => {}
        }
    }
    Ok(if prohibited {
        ResidencyResult::Prohibited
    } else if unresolved {
        ResidencyResult::Unresolved
    } else {
        ResidencyResult::CandidateEligible
    })
}

/// One externally observed route occurrence. Identical location labels may
/// recur with distinct occurrence identities; order and complete expected
/// inventory are fixed by the separately reviewed route owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RestoreHopFact {
    pub scope: RestoreGovernanceScope,
    pub occurrence: [u8; 16],
    pub eligibility: HopEligibility,
}
/// Exact ordered route metadata compatibility only. No network/placement
/// authority and no proof of actual physical route or complete census from
/// a caller's value or digest. CandidateEligible remains inert.
pub fn review_restore_route(
    scope: RestoreGovernanceScope,
    expected: &[[u8; 16]],
    observed: &[RestoreHopFact],
    work: &mut u64,
) -> Result<ResidencyResult, EvidenceError> {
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
            .ok_or(EvidenceError::Exhausted)?,
    )?;
    if observed.len() > expected.len() {
        return Err(EvidenceError::BasisMismatch);
    }
    for (i, id) in expected.iter().enumerate() {
        if *id == [0; 16] {
            return Err(EvidenceError::BasisMismatch);
        }
        for prior in &expected[..i] {
            if prior == id {
                return Err(EvidenceError::DuplicateOccurrence);
            }
        }
    }
    let mut prohibited = false;
    let mut unresolved = expected.is_empty() || expected.len() != observed.len();
    for (id, actual) in expected.iter().zip(observed) {
        if actual.scope != scope || actual.occurrence != *id {
            return Err(EvidenceError::BasisMismatch);
        }
        match actual.eligibility {
            HopEligibility::Prohibited => prohibited = true,
            HopEligibility::Unknown => unresolved = true,
            HopEligibility::Eligible => (),
        }
    }
    Ok(if prohibited {
        ResidencyResult::Prohibited
    } else if unresolved {
        ResidencyResult::Unresolved
    } else {
        ResidencyResult::CandidateEligible
    })
}
