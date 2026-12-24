//! Exclusive volatile metadata transfer order. No recipient delivery or data.
use crate::{check_fact, CustodyBasis, CustodyError, VerifiedFact};
pub struct MetadataFence {
    instance: u128,
    tenant: u128,
    generation: u64,
    closed: bool,
    last: u64,
}
pub struct TransferProposal {
    basis: CustodyBasis,
    intent: u128,
    envelope: u128,
    sequence: u64,
}
/// Noncopy, locally constructed inert transfer observation only.
/// ```compile_fail
/// use samueldb_security::TransferObservation;
/// let _ = TransferObservation { basis: unreachable!(), intent: 1, envelope: 1, sequence: 1 };
/// ```
pub struct TransferObservation {
    basis: CustodyBasis,
    intent: u128,
    envelope: u128,
    sequence: u64,
}
impl TransferObservation {
    pub fn basis(&self) -> CustodyBasis {
        self.basis
    }
    pub fn intent(&self) -> u128 {
        self.intent
    }
    pub fn envelope(&self) -> u128 {
        self.envelope
    }
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
}
impl MetadataFence {
    pub fn new(instance: u128, tenant: u128, generation: u64) -> Result<Self, CustodyError> {
        if instance == 0 || tenant == 0 {
            return Err(CustodyError::Invalid);
        }
        Ok(Self {
            instance,
            tenant,
            generation,
            closed: false,
            last: 0,
        })
    }
    pub fn last_sequence(&self) -> u64 {
        self.last
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn is_closed(&self) -> bool {
        self.closed
    }
    fn validate(&self, basis: CustodyBasis) -> Result<(), CustodyError> {
        if self.closed {
            return Err(CustodyError::Denied);
        }
        if !basis.valid()
            || basis.instance != self.instance
            || basis.tenant != self.tenant
            || basis.generation != self.generation
        {
            return Err(CustodyError::Stale);
        }
        Ok(())
    }
    pub fn prepare(
        &self,
        basis: CustodyBasis,
        intent: u128,
        envelope: u128,
        release: VerifiedFact,
    ) -> Result<TransferProposal, CustodyError> {
        self.validate(basis)?;
        check_fact(basis, release)?;
        if intent == 0 || envelope == 0 {
            return Err(CustodyError::Invalid);
        }
        let sequence = self.last.checked_add(1).ok_or(CustodyError::Exhausted)?;
        Ok(TransferProposal {
            basis,
            intent,
            envelope,
            sequence,
        })
    }
    pub fn apply(
        &mut self,
        proposal: TransferProposal,
        release: VerifiedFact,
        cancelled: bool,
    ) -> Result<TransferObservation, CustodyError> {
        self.validate(proposal.basis)?;
        if cancelled {
            return Err(CustodyError::Denied);
        }
        check_fact(proposal.basis, release)?;
        let next = self.last.checked_add(1).ok_or(CustodyError::Exhausted)?;
        if next != proposal.sequence {
            return Err(CustodyError::Stale);
        }
        self.last = next;
        Ok(TransferObservation {
            basis: proposal.basis,
            intent: proposal.intent,
            envelope: proposal.envelope,
            sequence: next,
        })
    }
    pub fn revoke(&mut self) -> Result<(), CustodyError> {
        self.closed = true;
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or(CustodyError::Exhausted)?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_metadata_transfer_and_revoke_order() {
        let b = CustodyBasis {
            instance: 1,
            tenant: 2,
            generation: 7,
            principal: 4,
            scope: 5,
            purpose: 6,
            recipient: 7,
            resource: 8,
            version: 9,
            cut: 10,
        };
        let fact = VerifiedFact::Observed {
            basis: b,
            eligible: true,
        };
        let mut f = MetadataFence::new(1, 2, 7).unwrap();
        let p = f.prepare(b, 10, 11, fact).unwrap();
        let duplicate = f.prepare(b, 10, 11, fact).unwrap();
        let o = f.apply(p, fact, false).unwrap();
        assert_eq!(o.sequence(), 1);
        assert!(matches!(
            f.apply(duplicate, fact, false),
            Err(CustodyError::Stale)
        ));
        let p = f.prepare(b, 12, 13, fact).unwrap();
        f.revoke().unwrap();
        assert!(f.apply(p, fact, false).is_err());
        assert_eq!(o.sequence(), 1);
        let mut max = MetadataFence::new(1, 2, u64::MAX).unwrap();
        assert_eq!(max.revoke(), Err(CustodyError::Exhausted));
        assert!(max.is_closed());
    }
}
