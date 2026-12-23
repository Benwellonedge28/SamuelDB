//! Restrictive maximum and incomplete inheritance remain distinct.
use crate::*;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Label {
    Public,
    Internal,
    Confidential,
    Restricted,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EffectiveLabel {
    pub label: Option<Label>,
    pub complete: bool,
}
pub(crate) fn reduce(
    basis: Basis,
    facts: &[Fact<Known<Label>>],
    work: &mut u64,
) -> Result<EffectiveLabel, EvidenceError> {
    charge(work, units(facts.len())?)?;
    let mut out = EffectiveLabel {
        label: None,
        complete: !facts.is_empty(),
    };
    for fact in facts {
        same_basis(basis, fact.basis)?;
        match fact.value {
            Known::Present(label) => {
                out.label = Some(out.label.map_or(label, |prior| prior.max(label)))
            }
            Known::Unknown => out.complete = false,
        }
    }
    Ok(out)
}
