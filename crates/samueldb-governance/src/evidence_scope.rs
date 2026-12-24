//! Fixed four observation projection; withheld is not selected Unknown.
use crate::*;
pub struct ProjectionInput<'a> {
    pub basis: Basis,
    pub source_members: [bool; 4],
    pub selected: [bool; 4],
    pub facts: &'a [Fact<Known<bool>>; 4],
}
/// Slots: classification knowledge, provenance, quality, route completeness.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Projection(pub [Option<Known<bool>>; 4]);
pub(crate) fn reduce(
    basis: Basis,
    input: ProjectionInput<'_>,
    work: &mut u64,
) -> Result<Projection, EvidenceError> {
    charge(work, 4)?;
    same_basis(basis, input.basis)?;
    let mut out = [None; 4];
    for (i, fact) in input.facts.iter().enumerate() {
        same_basis(basis, fact.basis)?;
        if input.source_members[i] && input.selected[i] {
            out[i] = Some(fact.value);
        }
    }
    Ok(Projection(out))
}
