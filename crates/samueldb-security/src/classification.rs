//! Fixture-only handling comparison. It is not a production taxonomy or grant.
use crate::FactBasis;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum FixtureLabel {
    Public,
    Internal,
    Confidential,
    Restricted,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LabelFact {
    Unknown,
    Observed {
        basis: FactBasis,
        verified: bool,
        complete: bool,
        label: FixtureLabel,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Handling {
    Unknown,
    Ineligible,
    CandidateEligible,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HandlingFact {
    basis: FactBasis,
    result: Handling,
}
impl HandlingFact {
    pub fn basis(self) -> FactBasis {
        self.basis
    }
    pub fn disposition(self) -> Handling {
        self.result
    }
}
pub fn handling(basis: FactBasis, clearance: FixtureLabel, fact: LabelFact) -> HandlingFact {
    let result = match fact {
        LabelFact::Observed {
            basis: observed,
            verified: true,
            complete: true,
            label,
        } if observed == basis => {
            if label <= clearance {
                Handling::CandidateEligible
            } else {
                Handling::Ineligible
            }
        }
        _ => Handling::Unknown,
    };
    HandlingFact { basis, result }
}
