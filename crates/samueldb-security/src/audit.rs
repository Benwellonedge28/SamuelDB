//! Caller-owned unsigned metadata ledger, never durable or signed audit proof.
use crate::{CustodyBasis, CustodyError};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventKind {
    Intent,
    Outcome,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Unknown,
    Committed,
    Aborted,
    Denied,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuditRecord {
    pub operation: u128,
    pub kind: EventKind,
    pub basis: CustodyBasis,
    pub outcome: Outcome,
    pub receipt: Option<u128>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuditDisposition {
    Pending,
    AlreadyRecorded(usize),
    Recorded(usize),
}
pub struct AuditLedger<'a> {
    instance: u128,
    tenant: u128,
    slots: &'a mut [Option<AuditRecord>],
    used: usize,
}
impl<'a> AuditLedger<'a> {
    pub fn new(
        instance: u128,
        tenant: u128,
        slots: &'a mut [Option<AuditRecord>],
        work: &mut u64,
    ) -> Result<Self, CustodyError> {
        if instance == 0 || tenant == 0 {
            return Err(CustodyError::Invalid);
        }
        *work = work
            .checked_sub(u64::try_from(slots.len()).map_err(|_| CustodyError::Exhausted)?)
            .ok_or(CustodyError::Exhausted)?;
        slots.fill(None);
        Ok(Self {
            instance,
            tenant,
            slots,
            used: 0,
        })
    }
    pub fn used(&self) -> usize {
        self.used
    }
    pub fn records(&self) -> &[Option<AuditRecord>] {
        &self.slots[..self.used]
    }
    pub fn record(
        &mut self,
        record: AuditRecord,
        work: &mut u64,
    ) -> Result<AuditDisposition, CustodyError> {
        if record.operation == 0
            || !record.basis.valid()
            || record.basis.instance != self.instance
            || record.basis.tenant != self.tenant
        {
            return Err(CustodyError::Invalid);
        }
        let valid = match (record.kind, record.outcome, record.receipt) {
            (EventKind::Intent, Outcome::Unknown, None)
            | (EventKind::Outcome, Outcome::Unknown | Outcome::Denied, None) => true,
            (EventKind::Outcome, Outcome::Committed | Outcome::Aborted, Some(r)) => r != 0,
            _ => false,
        };
        if !valid {
            return Err(CustodyError::Invalid);
        }
        *work = work
            .checked_sub(u64::try_from(self.used).map_err(|_| CustodyError::Exhausted)?)
            .ok_or(CustodyError::Exhausted)?;
        let mut matching_intent = false;
        for (i, prior) in self.records().iter().enumerate() {
            let prior = prior.ok_or(CustodyError::Invalid)?;
            if prior.operation == record.operation {
                if prior.kind == record.kind {
                    return if prior == record {
                        Ok(AuditDisposition::AlreadyRecorded(i))
                    } else {
                        Err(CustodyError::Conflict)
                    };
                }
                if prior.kind == EventKind::Intent {
                    if prior.basis != record.basis {
                        return Err(CustodyError::Conflict);
                    }
                    matching_intent = true;
                }
            }
        }
        if record.kind == EventKind::Outcome {
            if record.outcome == Outcome::Unknown {
                return Ok(AuditDisposition::Pending);
            }
            if !matching_intent {
                return Err(CustodyError::Unavailable);
            }
        }
        let next = self.used.checked_add(1).ok_or(CustodyError::Exhausted)?;
        let slot = self
            .slots
            .get_mut(self.used)
            .ok_or(CustodyError::Exhausted)?;
        if slot.is_some() {
            return Err(CustodyError::Invalid);
        }
        *slot = Some(record);
        let index = self.used;
        self.used = next;
        Ok(AuditDisposition::Recorded(index))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idempotent_exact_append_and_no_overwrite() {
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
        let intent = AuditRecord {
            operation: 11,
            kind: EventKind::Intent,
            basis: b,
            outcome: Outcome::Unknown,
            receipt: None,
        };
        let mut slots = [Some(intent); 2];
        let mut w = 1;
        assert!(AuditLedger::new(1, 2, &mut slots, &mut w).is_err());
        assert_eq!(slots, [Some(intent); 2]);
        w = 20;
        let mut ledger = AuditLedger::new(1, 2, &mut slots, &mut w).unwrap();
        assert_eq!(
            ledger.record(intent, &mut w),
            Ok(AuditDisposition::Recorded(0))
        );
        assert_eq!(
            ledger.record(intent, &mut w),
            Ok(AuditDisposition::AlreadyRecorded(0))
        );
        let pending = AuditRecord {
            kind: EventKind::Outcome,
            ..intent
        };
        assert_eq!(
            ledger.record(pending, &mut w),
            Ok(AuditDisposition::Pending)
        );
        assert_eq!(ledger.used(), 1);
        let terminal = AuditRecord {
            outcome: Outcome::Committed,
            receipt: Some(12),
            ..pending
        };
        assert_eq!(
            ledger.record(terminal, &mut w),
            Ok(AuditDisposition::Recorded(1))
        );
        assert_eq!(
            ledger.record(
                AuditRecord {
                    receipt: Some(13),
                    ..terminal
                },
                &mut w
            ),
            Err(CustodyError::Conflict)
        );
        assert_eq!(
            ledger.record(
                AuditRecord {
                    operation: 13,
                    ..intent
                },
                &mut w
            ),
            Err(CustodyError::Exhausted)
        );
        assert_eq!(ledger.records(), &[Some(intent), Some(terminal)]);
    }
}
