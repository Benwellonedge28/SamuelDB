//! Exact immutable predecessor policy proposal, not installed policy.
use crate::{check_fact, CustodyBasis, CustodyError, VerifiedFact};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PolicyRecord {
    pub tenant: u128,
    pub revision: u64,
    pub digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PolicyProposal {
    expected: PolicyRecord,
    next: PolicyRecord,
}
impl PolicyProposal {
    pub fn expected(&self) -> PolicyRecord {
        self.expected
    }
    pub fn next(&self) -> PolicyRecord {
        self.next
    }
}
pub fn plan_policy(
    current: PolicyRecord,
    expected: PolicyRecord,
    candidate: PolicyRecord,
    basis: CustodyBasis,
    approval: VerifiedFact,
) -> Result<PolicyProposal, CustodyError> {
    if !basis.valid()
        || current != expected
        || current.tenant != basis.tenant
        || current.revision != basis.generation
        || candidate.tenant != current.tenant
    {
        return Err(CustodyError::Stale);
    }
    check_fact(basis, approval)?;
    if candidate.revision
        != current
            .revision
            .checked_add(1)
            .ok_or(CustodyError::Exhausted)?
    {
        return Err(CustodyError::Stale);
    }
    Ok(PolicyProposal {
        expected,
        next: candidate,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn predecessor_approval_not_candidate() {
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
        let a = PolicyRecord {
            tenant: 2,
            revision: 3,
            digest: [1; 32],
        };
        let next = PolicyRecord {
            revision: 4,
            digest: [2; 32],
            ..a
        };
        let fact = VerifiedFact::Observed {
            basis: b,
            eligible: true,
        };
        assert_eq!(plan_policy(a, a, next, b, fact).unwrap().next(), next);
        assert_eq!(
            plan_policy(
                a,
                a,
                next,
                b,
                VerifiedFact::Observed {
                    basis: CustodyBasis { generation: 4, ..b },
                    eligible: true
                }
            ),
            Err(CustodyError::Stale)
        );
        assert_eq!(
            plan_policy(next, a, next, b, fact),
            Err(CustodyError::Stale)
        );
    }
}
