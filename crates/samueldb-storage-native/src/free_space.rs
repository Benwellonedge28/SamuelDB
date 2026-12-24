use crate::{indeterminate, invalid, overflow, refused, ExactLocator, Locator, Medium};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
type Id = [u8; 16];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtentState<'p> {
    Free,
    Active {
        locator: Locator,
        pins: &'p [Id],
    },
    PendingRemoval {
        locator: Locator,
        pins: &'p [Id],
        operation: Id,
    },
    HeldUnknown {
        locator: Locator,
        pins: &'p [Id],
        operation: Id,
    },
}
impl<'p> ExtentState<'p> {
    fn occupant(self) -> Option<Locator> {
        match self {
            Self::Free => None,
            Self::Active { locator, .. }
            | Self::PendingRemoval { locator, .. }
            | Self::HeldUnknown { locator, .. } => Some(locator),
        }
    }
    fn operation(self) -> Option<Id> {
        match self {
            Self::PendingRemoval { operation, .. } | Self::HeldUnknown { operation, .. } => {
                Some(operation)
            }
            _ => None,
        }
    }
    fn pins(self) -> &'p [Id] {
        match self {
            Self::Free => &[],
            Self::Active { pins, .. }
            | Self::PendingRemoval { pins, .. }
            | Self::HeldUnknown { pins, .. } => pins,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extent<'p> {
    pub start: u64,
    pub length: u64,
    pub state: ExtentState<'p>,
}
impl Extent<'_> {
    fn end(self) -> Result<u64> {
        self.start.checked_add(self.length).ok_or_else(overflow)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemovalReceipt {
    pub locator: Locator,
    pub operation: Id,
    pub disposal_observed: bool,
    pub barrier_observed: bool,
}
impl RemovalReceipt {
    fn check(self, medium: Medium) -> Result<()> {
        self.locator.check()?;
        if self.locator.medium != medium || self.operation == [0; 16] {
            return Err(refused());
        }
        if !self.disposal_observed || !self.barrier_observed {
            return Err(indeterminate());
        }
        Ok(())
    }
}
/// Immutable charged original synthetic interval ledger. Borrowed pin sets are
/// immutable and externally admitted; no provider/reclamation authority.
pub struct ExtentLedger<'a, 'p> {
    medium: Medium,
    rows: ChargedBuffer<'a, Vec<Extent<'p>>>,
    history: ChargedBuffer<'a, Vec<RemovalReceipt>>,
}
#[allow(clippy::large_enum_variant)] // Fixed stack carrier avoids unchecked boxing.
pub enum Retirement<'a, 'p> {
    Replay,
    Candidate(ExtentLedger<'a, 'p>),
}
#[allow(clippy::large_enum_variant)] // Fixed stack carrier avoids unchecked boxing.
pub enum Allocation<'a, 'p> {
    NoFit,
    Candidate {
        ledger: ExtentLedger<'a, 'p>,
        locator: Locator,
    },
}
fn n(v: usize) -> Result<u64> {
    u64::try_from(v).map_err(|_| overflow())
}
fn validate(
    m: Medium,
    rows: &[Extent<'_>],
    history: &[RemovalReceipt],
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    m.check()?;
    let mut end = 0;
    for (i, row) in rows.iter().enumerate() {
        g.consume_work(1)?;
        if row.start != end
            || row.length == 0
            || row.start > m.size
            || row.length > m.size - row.start
        {
            return Err(invalid());
        }
        end = row.end()?;
        if let Some(l) = row.state.occupant() {
            l.check()?;
            if l.medium != m || l.start != row.start || l.length != row.length {
                return Err(refused());
            }
            if row.state.operation() == Some([0; 16]) {
                return Err(invalid());
            }
            for prev in &rows[..i] {
                g.consume_work(1)?;
                if prev
                    .state
                    .occupant()
                    .is_some_and(|a| a.occupant == l.occupant)
                    || row
                        .state
                        .operation()
                        .is_some_and(|op| prev.state.operation() == Some(op))
                {
                    return Err(refused());
                }
            }
            for h in history {
                g.consume_work(1)?;
                if h.locator.occupant == l.occupant || row.state.operation() == Some(h.operation) {
                    return Err(refused());
                }
            }
            for (j, pin) in row.state.pins().iter().enumerate() {
                g.consume_work(1)?;
                if *pin == [0; 16] {
                    return Err(invalid());
                }
                for p in &row.state.pins()[..j] {
                    g.consume_work(1)?;
                    if p == pin {
                        return Err(refused());
                    }
                }
            }
        }
    }
    if end != m.size {
        return Err(invalid());
    }
    for (i, h) in history.iter().enumerate() {
        g.consume_work(1)?;
        h.check(m)?;
        for p in &history[..i] {
            g.consume_work(1)?;
            if p.locator.occupant == h.locator.occupant || p.operation == h.operation {
                return Err(refused());
            }
        }
    }
    Ok(())
}
fn push<'a, 'p>(
    b: &mut ChargedBuffer<'a, Vec<Extent<'p>>>,
    r: Extent<'p>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    g.consume_work(1)?;
    if r.state == ExtentState::Free {
        if let Some(last) = b.as_mut_slice().last_mut() {
            if last.state == ExtentState::Free && last.end()? == r.start {
                last.length = last.length.checked_add(r.length).ok_or_else(overflow)?;
                return Ok(());
            }
        }
    }
    b.try_push(r)
}
impl<'a, 'p> ExtentLedger<'a, 'p> {
    pub fn admit(
        m: Medium,
        closed: bool,
        rows: &[Extent<'p>],
        history: &[RemovalReceipt],
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !closed {
            return Err(indeterminate());
        }
        validate(m, rows, history, g)?;
        let mut rs = g.try_retained_vector(n(rows.len())?)?;
        let mut hs = g.try_retained_vector(n(history.len())?)?;
        for &r in rows {
            push(&mut rs, r, g)?
        }
        for &h in history {
            g.consume_work(1)?;
            hs.try_push(h)?
        }
        Ok(Self {
            medium: m,
            rows: rs,
            history: hs,
        })
    }
    pub fn intervals(&self) -> &[Extent<'p>] {
        self.rows.as_slice()
    }
    pub fn receipts(&self) -> &[RemovalReceipt] {
        self.history.as_slice()
    }
    fn check_grant(&self, g: &RequestGrant<'a>) -> Result<()> {
        if !self.rows.same_ledger(g) || !self.history.same_ledger(g) {
            return Err(refused());
        }
        Ok(())
    }
    pub fn resolve(&self, request: Locator, g: &mut RequestGrant<'a>) -> Result<ExactLocator<'_>> {
        self.check_grant(g)?;
        request.check()?;
        if request.medium != self.medium {
            return Err(refused());
        }
        for row in self.intervals() {
            g.consume_work(1)?;
            if let ExtentState::Active { locator, .. } = &row.state {
                if *locator == request {
                    return Ok(ExactLocator::new(locator));
                }
            }
        }
        Err(refused())
    }
    fn history_copy(
        &self,
        extra: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<RemovalReceipt>>> {
        let mut h = g.try_retained_vector(
            n(self.receipts().len())?
                .checked_add(extra)
                .ok_or_else(overflow)?,
        )?;
        for &r in self.receipts() {
            g.consume_work(1)?;
            h.try_push(r)?
        }
        Ok(h)
    }
    pub fn retire(
        &self,
        receipt: RemovalReceipt,
        g: &mut RequestGrant<'a>,
    ) -> Result<Retirement<'a, 'p>> {
        self.check_grant(g)?;
        receipt.check(self.medium)?;
        for h in self.receipts() {
            g.consume_work(1)?;
            if h.operation == receipt.operation || h.locator.occupant == receipt.locator.occupant {
                return if *h == receipt {
                    Ok(Retirement::Replay)
                } else {
                    Err(refused())
                };
            }
        }
        let mut found = None;
        for (i, r) in self.intervals().iter().enumerate() {
            g.consume_work(1)?;
            if let ExtentState::PendingRemoval {
                locator,
                pins,
                operation,
            } = r.state
            {
                if locator == receipt.locator && operation == receipt.operation {
                    if !pins.is_empty() {
                        return Err(refused());
                    }
                    found = Some(i)
                }
            }
        }
        let i = found.ok_or_else(refused)?;
        let mut rs = g.try_retained_vector(n(self.intervals().len())?)?;
        let mut hs = self.history_copy(1, g)?;
        g.consume_work(1)?;
        hs.try_push(receipt)?;
        for (j, &r) in self.intervals().iter().enumerate() {
            push(
                &mut rs,
                if i == j {
                    Extent {
                        state: ExtentState::Free,
                        ..r
                    }
                } else {
                    r
                },
                g,
            )?
        }
        validate(self.medium, rs.as_slice(), hs.as_slice(), g)?;
        Ok(Retirement::Candidate(Self {
            medium: self.medium,
            rows: rs,
            history: hs,
        }))
    }
    /// Known original pending operation with unavailable disposal evidence.
    /// Do not create receipt, free space or credit. The candidate retains all
    /// original pins and occupant identities; widening to an actual effect is prohibited.
    pub fn hold_unknown(
        &self,
        locator: Locator,
        operation: Id,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        self.check_grant(g)?;
        locator.check()?;
        let mut found = None;
        for (i, row) in self.intervals().iter().enumerate() {
            g.consume_work(1)?;
            if let ExtentState::PendingRemoval {
                locator: l,
                pins,
                operation: op,
            } = row.state
            {
                if l == locator && op == operation {
                    found = Some((i, pins));
                }
            }
        }
        let (index, pins) = found.ok_or_else(refused)?;
        let mut rows = g.try_retained_vector(n(self.intervals().len())?)?;
        let history = self.history_copy(0, g)?;
        for (i, &row) in self.intervals().iter().enumerate() {
            push(
                &mut rows,
                if i == index {
                    Extent {
                        state: ExtentState::HeldUnknown {
                            locator,
                            pins,
                            operation,
                        },
                        ..row
                    }
                } else {
                    row
                },
                g,
            )?;
        }
        validate(self.medium, rows.as_slice(), history.as_slice(), g)?;
        Ok(Self {
            medium: self.medium,
            rows,
            history,
        })
    }

    pub fn allocate(
        &self,
        length: u64,
        alignment: u64,
        occupant: Id,
        g: &mut RequestGrant<'a>,
    ) -> Result<Allocation<'a, 'p>> {
        self.check_grant(g)?;
        if length == 0 || alignment == 0 || occupant == [0; 16] {
            return Err(invalid());
        }
        for r in self.intervals() {
            g.consume_work(1)?;
            if r.state.occupant().is_some_and(|l| l.occupant == occupant) {
                return Err(refused());
            }
        }
        for h in self.receipts() {
            g.consume_work(1)?;
            if h.locator.occupant == occupant {
                return Err(refused());
            }
        }
        let mut fit = None;
        for (i, r) in self.intervals().iter().enumerate() {
            g.consume_work(1)?;
            if r.state != ExtentState::Free {
                continue;
            }
            let rem = r.start % alignment;
            let delta = if rem == 0 { 0 } else { alignment - rem };
            if delta > r.length || length > r.length - delta {
                continue;
            }
            fit = Some((i, r.start.checked_add(delta).ok_or_else(overflow)?));
            break;
        }
        let Some((i, start)) = fit else {
            return Ok(Allocation::NoFit);
        };
        let locator = Locator {
            medium: self.medium,
            occupant,
            start,
            length,
        };
        locator.check()?;
        let end = start.checked_add(length).ok_or_else(overflow)?;
        let mut rs = g.try_retained_vector(
            n(self.intervals().len())?
                .checked_add(2)
                .ok_or_else(overflow)?,
        )?;
        let hs = self.history_copy(0, g)?;
        for (j, &r) in self.intervals().iter().enumerate() {
            if i != j {
                push(&mut rs, r, g)?;
                continue;
            }
            if start > r.start {
                push(
                    &mut rs,
                    Extent {
                        start: r.start,
                        length: start - r.start,
                        state: ExtentState::Free,
                    },
                    g,
                )?
            }
            push(
                &mut rs,
                Extent {
                    start,
                    length,
                    state: ExtentState::Active { locator, pins: &[] },
                },
                g,
            )?;
            if end < r.end()? {
                push(
                    &mut rs,
                    Extent {
                        start: end,
                        length: r.end()? - end,
                        state: ExtentState::Free,
                    },
                    g,
                )?
            }
        }
        validate(self.medium, rs.as_slice(), hs.as_slice(), g)?;
        Ok(Allocation::Candidate {
            ledger: Self {
                medium: self.medium,
                rows: rs,
                history: hs,
            },
            locator,
        })
    }
    pub fn release_checked(self) -> Result<()> {
        let r = self.rows.release_checked();
        self.history.release_checked()?;
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
    }
    fn medium() -> Medium {
        Medium {
            identity: [1; 16],
            generation: 1,
            size: 32,
        }
    }
    fn loc(o: u8, start: u64, length: u64) -> Locator {
        Locator {
            medium: medium(),
            occupant: [o; 16],
            start,
            length,
        }
    }
    #[test]
    fn ne04_retire_allocate_replay() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let a = loc(2, 0, 8);
        let b = loc(3, 8, 8);
        let rows = [
            Extent {
                start: 0,
                length: 8,
                state: ExtentState::Active {
                    locator: a,
                    pins: &[],
                },
            },
            Extent {
                start: 8,
                length: 8,
                state: ExtentState::PendingRemoval {
                    locator: b,
                    pins: &[],
                    operation: [4; 16],
                },
            },
            Extent {
                start: 16,
                length: 16,
                state: ExtentState::Free,
            },
        ];
        let one = ExtentLedger::admit(medium(), true, &rows, &[], &mut g).unwrap();
        assert!(one.resolve(a, &mut g).is_ok());
        assert!(one.resolve(b, &mut g).is_err());
        let receipt = RemovalReceipt {
            locator: b,
            operation: [4; 16],
            disposal_observed: true,
            barrier_observed: true,
        };
        let Retirement::Candidate(two) = one.retire(receipt, &mut g).unwrap() else {
            panic!("candidate")
        };
        assert_eq!(two.intervals()[1].length, 24);
        let Allocation::Candidate {
            ledger: three,
            locator,
        } = two.allocate(5, 8, [5; 16], &mut g).unwrap()
        else {
            panic!("fit")
        };
        assert_eq!((locator.start, locator.length), (8, 5));
        assert!(matches!(
            three.retire(receipt, &mut g).unwrap(),
            Retirement::Replay
        ));
        assert!(three.resolve(b, &mut g).is_err());
        assert!(three.resolve(locator, &mut g).is_ok());
        let Allocation::Candidate {
            ledger: four,
            locator,
        } = three.allocate(2, 3, [6; 16], &mut g).unwrap()
        else {
            panic!("fit")
        };
        assert_eq!(locator.start, 15);
        four.release_checked().unwrap();
        three.release_checked().unwrap();
        two.release_checked().unwrap();
        one.release_checked().unwrap();
        g.release_checked().unwrap();
    }
    #[test]
    fn ne03_unknown_and_successor() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let a = loc(2, 0, 8);
        let b = loc(3, 8, 8);
        let rows = [
            Extent {
                start: 0,
                length: 8,
                state: ExtentState::Active {
                    locator: a,
                    pins: &[],
                },
            },
            Extent {
                start: 8,
                length: 8,
                state: ExtentState::HeldUnknown {
                    locator: b,
                    pins: &[],
                    operation: [4; 16],
                },
            },
            Extent {
                start: 16,
                length: 16,
                state: ExtentState::Free,
            },
        ];
        assert!(ExtentLedger::admit(medium(), false, &rows, &[], &mut g).is_err());
        let one = ExtentLedger::admit(medium(), true, &rows, &[], &mut g).unwrap();
        let mut foreign = a;
        foreign.medium.generation = 2;
        assert!(one.resolve(foreign, &mut g).is_err());
        foreign.medium = medium();
        foreign.medium.identity = [9; 16];
        assert!(one.resolve(foreign, &mut g).is_err());
        let Allocation::Candidate {
            ledger: two,
            locator,
        } = one.allocate(5, 8, [5; 16], &mut g).unwrap()
        else {
            panic!("fit")
        };
        assert_eq!(locator.start, 16);
        assert!(matches!(
            two.allocate(u64::MAX, u64::MAX, [7; 16], &mut g).unwrap(),
            Allocation::NoFit
        ));
        assert!(two.allocate(1, 0, [7; 16], &mut g).is_err());
        two.release_checked().unwrap();
        one.release_checked().unwrap();
        g.release_checked().unwrap();
    }
    #[test]
    fn pending_unknown_preserves_charge_and_identity() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let b = loc(3, 8, 8);
        let rows = [
            Extent {
                start: 0,
                length: 8,
                state: ExtentState::Free,
            },
            Extent {
                start: 8,
                length: 8,
                state: ExtentState::PendingRemoval {
                    locator: b,
                    pins: &[],
                    operation: [4; 16],
                },
            },
            Extent {
                start: 16,
                length: 16,
                state: ExtentState::Free,
            },
        ];
        let one = ExtentLedger::admit(medium(), true, &rows, &[], &mut g).unwrap();
        let held = one.hold_unknown(b, [4; 16], &mut g).unwrap();
        assert!(held.receipts().is_empty());
        assert!(
            matches!(held.intervals()[1].state,ExtentState::HeldUnknown{locator,..} if locator==b)
        );
        assert!(held.allocate(5, 8, b.occupant, &mut g).is_err());
        let receipt = RemovalReceipt {
            locator: b,
            operation: [4; 16],
            disposal_observed: true,
            barrier_observed: true,
        };
        assert!(held.retire(receipt, &mut g).is_err());
        held.release_checked().unwrap();
        one.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn malformed_partition_and_replay_conflict() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let rows = [
            Extent {
                start: 0,
                length: 8,
                state: ExtentState::Free,
            },
            Extent {
                start: 9,
                length: 23,
                state: ExtentState::Free,
            },
        ];
        assert!(ExtentLedger::admit(medium(), true, &rows, &[], &mut g).is_err());
        let b = loc(3, 8, 8);
        let pin = [[9; 16]];
        let rows = [
            Extent {
                start: 0,
                length: 8,
                state: ExtentState::Free,
            },
            Extent {
                start: 8,
                length: 8,
                state: ExtentState::PendingRemoval {
                    locator: b,
                    pins: &pin,
                    operation: [4; 16],
                },
            },
            Extent {
                start: 16,
                length: 16,
                state: ExtentState::Free,
            },
        ];
        let one = ExtentLedger::admit(medium(), true, &rows, &[], &mut g).unwrap();
        assert!(one
            .retire(
                RemovalReceipt {
                    locator: b,
                    operation: [4; 16],
                    disposal_observed: true,
                    barrier_observed: true
                },
                &mut g
            )
            .is_err());
        one.release_checked().unwrap();
        g.release_checked().unwrap();
    }
}
