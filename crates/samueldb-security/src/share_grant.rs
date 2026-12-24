//! Local derivative batch state, no admission of actual recipient transport.
use crate::{check_fact, CustodyBasis, CustodyError, TransferObservation, VerifiedFact};
pub struct ShareState {
    basis: CustodyBasis,
    next: u64,
    last_transfer: u64,
}
pub struct BatchProposal {
    basis: CustodyBasis,
    ordinal: u64,
    intent: u128,
    envelope: u128,
    sequence: u64,
}
impl ShareState {
    pub fn new(basis: CustodyBasis) -> Result<Self, CustodyError> {
        if !basis.valid() {
            return Err(CustodyError::Invalid);
        }
        Ok(Self {
            basis,
            next: 0,
            last_transfer: 0,
        })
    }
    pub fn next_batch(&self) -> u64 {
        self.next
    }
    #[allow(clippy::too_many_arguments)] // All original binding and independent evidence are explicit.
    pub fn prepare(
        &self,
        basis: CustodyBasis,
        ordinal: u64,
        intent: u128,
        envelope: u128,
        sequence: u64,
        source: VerifiedFact,
        recipient: VerifiedFact,
    ) -> Result<BatchProposal, CustodyError> {
        if basis != self.basis || ordinal != self.next || sequence <= self.last_transfer {
            return Err(CustodyError::Stale);
        }
        if intent == 0 || envelope == 0 {
            return Err(CustodyError::Invalid);
        }
        check_fact(basis, source)?;
        check_fact(basis, recipient)?;
        Ok(BatchProposal {
            basis,
            ordinal,
            intent,
            envelope,
            sequence,
        })
    }
    pub fn advance(
        &mut self,
        proposal: BatchProposal,
        observation: TransferObservation,
        source: VerifiedFact,
        recipient: VerifiedFact,
    ) -> Result<u64, CustodyError> {
        if proposal.basis != self.basis
            || proposal.ordinal != self.next
            || proposal.sequence <= self.last_transfer
            || observation.basis() != proposal.basis
            || observation.intent() != proposal.intent
            || observation.envelope() != proposal.envelope
            || observation.sequence() != proposal.sequence
        {
            return Err(CustodyError::Stale);
        }
        check_fact(self.basis, source)?;
        check_fact(self.basis, recipient)?;
        let next = self.next.checked_add(1).ok_or(CustodyError::Exhausted)?;
        self.last_transfer = proposal.sequence;
        self.next = next;
        Ok(next)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::MetadataFence;
    #[test]
    fn batch_requires_exact_moved_observation() {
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
        let mut share = ShareState::new(b).unwrap();
        let mut fence = MetadataFence::new(1, 2, 3).unwrap();
        let plan = share.prepare(b, 0, 1, 2, 1, yes, yes).unwrap();
        let write = fence.prepare(b, 1, 2, yes).unwrap();
        assert_eq!(share.next_batch(), 0);
        let observed = fence.apply(write, yes, false).unwrap();
        assert_eq!(share.advance(plan, observed, yes, yes), Ok(1));
        assert!(share.prepare(b, 0, 1, 2, 1, yes, yes).is_err());
        assert!(share
            .prepare(CustodyBasis { generation: 4, ..b }, 1, 3, 4, 2, yes, yes)
            .is_err());
        let bad = share.prepare(b, 1, 3, 4, 2, yes, yes).unwrap();
        let write = fence.prepare(b, 3, 5, yes).unwrap();
        let obs = fence.apply(write, yes, false).unwrap();
        assert_eq!(share.advance(bad, obs, yes, yes), Err(CustodyError::Stale));
        assert_eq!(share.next_batch(), 1);
    }
}
