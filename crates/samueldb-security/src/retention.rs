//! Local copy/hold closure classification and disposal proposal only.
use crate::{check_fact, CustodyBasis, CustodyError, VerifiedFact};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetentionAction {
    Inspect,
    ProposeDispose,
}
/// Distinct observed action; Inspect evidence cannot become disposal evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetentionAuthorization {
    pub action: RetentionAction,
    pub fact: VerifiedFact,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClosureFact {
    Unknown,
    Clear,
    Present,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetentionEvidence {
    pub basis: CustodyBasis,
    pub hold: ClosureFact,
    pub complete: bool,
    pub references: ClosureFact,
    pub pins: ClosureFact,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DisposalProposal(CustodyBasis);
impl DisposalProposal {
    pub fn basis(&self) -> CustodyBasis {
        self.0
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetentionDisposition {
    Blocked,
    Unresolved,
    ObservedClosed,
    Propose(DisposalProposal),
}
pub fn retention(
    basis: CustodyBasis,
    action: RetentionAction,
    authorization: RetentionAuthorization,
    evidence: RetentionEvidence,
) -> Result<RetentionDisposition, CustodyError> {
    if !basis.valid() || basis != evidence.basis {
        return Err(CustodyError::Stale);
    }
    if authorization.action != action {
        return Err(CustodyError::Denied);
    }
    check_fact(basis, authorization.fact)?;
    let f = [evidence.hold, evidence.references, evidence.pins];
    Ok(if f.contains(&ClosureFact::Present) {
        RetentionDisposition::Blocked
    } else if !evidence.complete || f.contains(&ClosureFact::Unknown) {
        RetentionDisposition::Unresolved
    } else if action == RetentionAction::Inspect {
        RetentionDisposition::ObservedClosed
    } else {
        RetentionDisposition::Propose(DisposalProposal(basis))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspection_cannot_authorize_disposal() {
        let b = CustodyBasis {
            instance: 1,
            tenant: 2,
            generation: 3,
            principal: 4,
            scope: 5,
            purpose: 6,
            recipient: 7,
            resource: 8,
            version: 9,
            cut: 10,
        };
        let yes = VerifiedFact::Observed {
            basis: b,
            eligible: true,
        };
        let ev = RetentionEvidence {
            basis: b,
            hold: ClosureFact::Clear,
            complete: true,
            references: ClosureFact::Clear,
            pins: ClosureFact::Clear,
        };
        let inspect = RetentionAuthorization {
            action: RetentionAction::Inspect,
            fact: yes,
        };
        let dispose = RetentionAuthorization {
            action: RetentionAction::ProposeDispose,
            fact: yes,
        };
        assert_eq!(
            retention(b, RetentionAction::Inspect, inspect, ev),
            Ok(RetentionDisposition::ObservedClosed)
        );
        assert_eq!(
            retention(b, RetentionAction::ProposeDispose, inspect, ev),
            Err(CustodyError::Denied)
        );
        assert_eq!(
            retention(
                b,
                RetentionAction::ProposeDispose,
                dispose,
                RetentionEvidence {
                    hold: ClosureFact::Unknown,
                    ..ev
                }
            ),
            Ok(RetentionDisposition::Unresolved)
        );
        assert!(
            matches!(retention(b,RetentionAction::ProposeDispose,dispose,ev),Ok(RetentionDisposition::Propose(p)) if p.basis()==b)
        );
    }
}
