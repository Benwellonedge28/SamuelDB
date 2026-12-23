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
