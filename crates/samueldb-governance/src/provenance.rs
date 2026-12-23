//! Compare exact externally supplied witness metadata, no digest/signature proof.
use crate::*;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProvenanceTuple {
    pub basis: Basis,
    pub digest: [u8; 32],
    pub transform: u64,
    pub origin: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProvenanceWitness {
    pub observed: ProvenanceTuple,
    pub verified: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProvenanceResult {
    Verified,
    Mismatch,
    Unverified,
}
pub(crate) fn reduce(
    basis: Basis,
    expected: ProvenanceTuple,
    witness: Known<ProvenanceWitness>,
    work: &mut u64,
) -> Result<ProvenanceResult, EvidenceError> {
    charge(work, 1)?;
    same_basis(basis, expected.basis)?;
    Ok(match witness {
        Known::Present(w) if w.verified => {
            if w.observed == expected {
                ProvenanceResult::Verified
            } else {
                ProvenanceResult::Mismatch
            }
        }
        _ => ProvenanceResult::Unverified,
    })
}
