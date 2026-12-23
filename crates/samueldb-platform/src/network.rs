//! Exclusive local channel credit metadata; no socket, business receipt,
//! actual network delivery, or connection discovery.
#![forbid(unsafe_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Basis {
    pub(crate) scope: [u8; 16],
    pub(crate) channel: [u8; 16],
    pub(crate) generation: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Record {
    Empty,
    Outstanding { op: [u8; 16], debit: u64 },
    Resolved { op: [u8; 16] },
}
#[derive(Clone, Copy)]
pub(crate) struct Slot(Record);
impl Slot {
    pub(crate) const fn empty() -> Self {
        Self(Record::Empty)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Disposition {
    Unknown,
    Delivered,
    NotDelivered,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Observation {
    Retained,
    Settled,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Refusal {
    Invalid,
    Foreign,
    Closed,
    Duplicate,
    Capacity,
    Missing,
    Corrupt,
}
pub(crate) struct Credit<'a> {
    basis: Basis,
    limit: u64,
    used: u64,
    open: bool,
    slots: &'a mut [Slot],
}
impl<'a> Credit<'a> {
    pub(crate) fn new(basis: Basis, limit: u64, slots: &'a mut [Slot]) -> Result<Self, Refusal> {
        if basis.scope == [0; 16]
            || basis.channel == [0; 16]
            || basis.generation == 0
            || slots.iter().any(|s| s.0 != Record::Empty)
        {
            return Err(Refusal::Invalid);
        }
        Ok(Self {
            basis,
            limit,
            used: 0,
            open: true,
            slots,
        })
    }
    pub(crate) fn used(&self) -> u64 {
        self.used
    }
    pub(crate) fn send(&mut self, basis: Basis, op: [u8; 16], debit: u64) -> Result<(), Refusal> {
        if basis != self.basis {
            return Err(Refusal::Foreign);
        }
        if !self.open {
            return Err(Refusal::Closed);
        }
        if op == [0; 16] || debit == 0 {
            return Err(Refusal::Invalid);
        }
        let mut empty = None;
        for (i, slot) in self.slots.iter().enumerate() {
            match slot.0 {
                Record::Outstanding { op: old, .. } | Record::Resolved { op: old } if old == op => {
                    return Err(Refusal::Duplicate)
                }
                Record::Empty if empty.is_none() => empty = Some(i),
                _ => {}
            }
        }
        let index = empty.ok_or(Refusal::Capacity)?;
        let next = self
            .used
            .checked_add(debit)
            .filter(|v| *v <= self.limit)
            .ok_or(Refusal::Capacity)?;
        self.slots[index].0 = Record::Outstanding { op, debit };
        self.used = next;
        Ok(())
    }
    pub(crate) fn close(&mut self, basis: Basis) -> Result<(), Refusal> {
        if basis != self.basis {
            return Err(Refusal::Foreign);
        }
        self.open = false;
        Ok(())
    }
    pub(crate) fn acknowledge(
        &mut self,
        basis: Basis,
        op: [u8; 16],
        disposition: Disposition,
    ) -> Result<Observation, Refusal> {
        if basis != self.basis {
            return Err(Refusal::Foreign);
        }
        if op == [0; 16] {
            return Err(Refusal::Invalid);
        }
        for slot in self.slots.iter_mut() {
            match slot.0 {
                Record::Resolved { op: old } if old == op => return Err(Refusal::Duplicate),
                Record::Outstanding { op: old, debit } if old == op => {
                    if disposition == Disposition::Unknown {
                        return if self.open {
                            Ok(Observation::Retained)
                        } else {
                            Err(Refusal::Closed)
                        };
                    }
                    let next = self.used.checked_sub(debit).ok_or(Refusal::Corrupt)?;
                    self.used = next;
                    slot.0 = Record::Resolved { op };
                    return Ok(Observation::Settled);
                }
                _ => {}
            }
        }
        Err(Refusal::Missing)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const BASIS: Basis = Basis {
        scope: [1; 16],
        channel: [2; 16],
        generation: 3,
    };
    #[test]
    fn close_preserves_unknown_credit_and_tombstones_prevent_reuse() {
        let mut slots = [Slot::empty(); 2];
        let mut c = Credit::new(BASIS, 10, &mut slots).unwrap();
        let k = [3; 16];
        let l = [4; 16];
        let foreign = Basis {
            generation: 4,
            ..BASIS
        };
        c.send(BASIS, k, 6).unwrap();
        assert_eq!(c.used(), 6);
        assert_eq!(c.send(BASIS, k, 1), Err(Refusal::Duplicate));
        assert_eq!(c.send(BASIS, l, 5), Err(Refusal::Capacity));
        assert_eq!(c.used(), 6);
        assert_eq!(
            c.acknowledge(BASIS, k, Disposition::Unknown),
            Ok(Observation::Retained)
        );
        c.close(BASIS).unwrap();
        assert_eq!(
            c.acknowledge(foreign, k, Disposition::Delivered),
            Err(Refusal::Foreign)
        );
        assert_eq!(
            c.acknowledge(BASIS, k, Disposition::Unknown),
            Err(Refusal::Closed)
        );
        assert_eq!(c.used(), 6);
        assert_eq!(
            c.acknowledge(BASIS, k, Disposition::Delivered),
            Ok(Observation::Settled)
        );
        assert_eq!(c.used(), 0);
        assert_eq!(
            c.acknowledge(BASIS, k, Disposition::Delivered),
            Err(Refusal::Duplicate)
        );
        assert_eq!(c.send(BASIS, l, 1), Err(Refusal::Closed));
    }
    #[test]
    fn tombstones_keep_original_identity_without_refunding_new_debit() {
        let mut slots = [Slot::empty(); 2];
        let mut c = Credit::new(BASIS, 10, &mut slots).unwrap();
        let k = [3; 16];
        let l = [4; 16];
        c.send(BASIS, k, 6).unwrap();
        c.acknowledge(BASIS, k, Disposition::NotDelivered).unwrap();
        assert_eq!(c.send(BASIS, k, 1), Err(Refusal::Duplicate));
        c.send(BASIS, l, 4).unwrap();
        assert_eq!(
            c.acknowledge(BASIS, k, Disposition::Delivered),
            Err(Refusal::Duplicate)
        );
        assert_eq!(c.used(), 4);
        assert_eq!(c.send(BASIS, [5; 16], 1), Err(Refusal::Capacity));
        c.acknowledge(BASIS, l, Disposition::Delivered).unwrap();
        assert_eq!(c.used(), 0);
        assert_eq!(c.send(BASIS, [5; 16], 1), Err(Refusal::Capacity));
    }
}
