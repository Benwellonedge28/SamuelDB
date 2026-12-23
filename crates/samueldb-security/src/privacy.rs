//! Exact derivative policy/recipient/projection observations, no raw data.
use crate::{check_fact, CustodyBasis, CustodyError, VerifiedFact};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionFact {
    Unknown,
    Observed {
        basis: CustodyBasis,
        projection: u128,
        eligible: bool,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DerivativeDisposition {
    CandidateEligible,
    Denied,
    Unresolved,
}
pub fn derivative(
    basis: CustodyBasis,
    projection: u128,
    source: VerifiedFact,
    recipient: VerifiedFact,
    observed: ProjectionFact,
) -> DerivativeDisposition {
    use DerivativeDisposition::*;
    if !basis.valid() || projection == 0 {
        return Denied;
    }
    let a = check_fact(basis, source);
    let b = check_fact(basis, recipient);
    let p = match observed {
        ProjectionFact::Unknown => Err(CustodyError::Unavailable),
        ProjectionFact::Observed {
            basis: got,
            projection: id,
            eligible: true,
        } if got == basis && id == projection => Ok(()),
        _ => Err(CustodyError::Denied),
    };
    let facts = [a, b, p];
    if facts.iter().any(|r| {
        matches!(
            r,
            Err(CustodyError::Denied | CustodyError::Stale | CustodyError::Invalid)
        )
    }) {
        Denied
    } else if facts.iter().all(Result::is_ok) {
        CandidateEligible
    } else {
        Unresolved
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_negative_dominates_unknown() {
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
        let no = VerifiedFact::Observed {
            basis: b,
            eligible: false,
        };
        let p = ProjectionFact::Observed {
            basis: b,
            projection: 11,
            eligible: true,
        };
        assert_eq!(
            derivative(b, 11, yes, yes, p),
            DerivativeDisposition::CandidateEligible
        );
        assert_eq!(
            derivative(b, 11, yes, VerifiedFact::Unknown, p),
            DerivativeDisposition::Unresolved
        );
        assert_eq!(
            derivative(b, 11, VerifiedFact::Unknown, no, p),
            DerivativeDisposition::Denied
        );
        assert_eq!(
            derivative(b, 12, yes, yes, p),
            DerivativeDisposition::Denied
        );
    }
}
