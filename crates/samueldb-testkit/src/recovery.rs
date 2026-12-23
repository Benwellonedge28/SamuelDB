//! Independent D1C-ID1 private fixture audit. Never recovers, approves,
//! opens a writer, resolves a public original operation or issues a receipt.
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixtureLocator {
    pub writer: [u8; 16],
    pub object: u64,
    pub ordinal: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixtureTerminal {
    Unknown,
    Committed {
        position: u64,
        location: FixtureLocator,
    },
    Aborted {
        reason: u8,
        location: FixtureLocator,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AllocationObservation<'s> {
    pub id: [u8; 16],
    pub tenant: [u8; 16],
    pub client: [u8; 16],
    pub window: u64,
    pub kind: &'s str,
    pub key: &'s [u8],
    pub tx: [u8; 16],
    pub request_digest: [u8; 32],
    pub reservation: FixtureLocator,
    pub terminal: FixtureTerminal,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixtureCut {
    pub store: [u8; 16],
    pub frontier: u64,
    pub epoch: u64,
    pub high_water: u128,
    pub coverage: Option<FixtureLocator>,
}
/// Independent expected fixture, supplied before invoking recovery. Exact
/// logical fixture bytes are distinct from allocation and coverage evidence.
pub struct ExpectedRecovery<'s> {
    pub cut: FixtureCut,
    pub logical_bytes: &'s [u8],
    pub allocations: &'s [AllocationObservation<'s>],
}
/// Observation collected from the actual selected owner. Markers here are
/// harness evidence, not proof types; matched fixture cannot authorize Ready.
pub struct RecoveryObservation<'s> {
    pub cut: FixtureCut,
    pub logical_bytes: Option<&'s [u8]>,
    pub allocations: Option<&'s [AllocationObservation<'s>]>,
    pub coverage_observed: bool,
    pub ordinary_ready: bool,
    pub reclaimed: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mismatch {
    ExpectedFixture,
    OrdinaryReady,
    Reclamation,
    Cut,
    LogicalBytes,
    AllocationCoverage,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryVerdict {
    MatchedCandidate,
    Incomplete,
    Wrong(Mismatch),
}
fn charge_bytes(s: &[u8], g: &mut RequestGrant<'_>) -> Result<()> {
    use samueldb_error::{G1vError, OperationPhase};
    let count = u64::try_from(s.len())
        .map_err(|_| G1vError::checked_bound_overflow(OperationPhase::Validation))?;
    g.consume_work(count)
}
fn valid_loc(l: FixtureLocator) -> bool {
    l.writer != [0; 16] && l.object != 0
}
fn precedes(a: FixtureLocator, b: FixtureLocator) -> bool {
    a.object < b.object || (a.object == b.object && a.writer == b.writer && a.ordinal <= b.ordinal)
}
fn terminal_location(t: FixtureTerminal) -> Option<FixtureLocator> {
    match t {
        FixtureTerminal::Committed { location, .. } | FixtureTerminal::Aborted { location, .. } => {
            Some(location)
        }
        FixtureTerminal::Unknown => None,
    }
}
fn terminal_position(t: FixtureTerminal) -> Option<u64> {
    match t {
        FixtureTerminal::Committed { position, .. } => Some(position),
        _ => None,
    }
}
fn valid_cut(c: FixtureCut) -> bool {
    c.store != [0; 16]
        && c.high_water >= 1
        && c.epoch <= c.frontier
        && c.coverage.is_none_or(valid_loc)
        && (c.coverage.is_some() || (c.frontier == 0 && c.epoch == 0 && c.high_water == 1))
}
fn valid_inventory(
    c: FixtureCut,
    a: &[AllocationObservation<'_>],
    g: &mut RequestGrant<'_>,
) -> Result<bool> {
    g.consume_work(1)?;
    if (a.len() as u128) != c.high_water - 1 {
        return Ok(false);
    }
    let mut previous = None;
    let mut next_id = 1u128;
    let mut committed = 0u64;
    for (index, x) in a.iter().enumerate() {
        g.consume_work(1)?;
        charge_bytes(x.key, g)?;
        charge_bytes(x.kind.as_bytes(), g)?;
        let Some(id) = next_id.checked_add(1) else {
            return Ok(false);
        };
        next_id = id;
        if u128::from_be_bytes(x.id) != next_id
            || x.tenant == [0; 16]
            || x.client == [0; 16]
            || x.tx == [0; 16]
            || x.window != 1
            || x.kind != "d1c.create"
            || !valid_loc(x.reservation)
            || !c
                .coverage
                .is_some_and(|coverage| precedes(x.reservation, coverage))
            || previous
                .is_some_and(|prior| prior == x.reservation || !precedes(prior, x.reservation))
        {
            return Ok(false);
        }
        for prior in &a[..index] {
            g.consume_work(1)?;
            charge_bytes(prior.key, g)?;
            charge_bytes(x.key, g)?;
            if terminal_location(prior.terminal).is_some_and(|loc| {
                loc == x.reservation || terminal_location(x.terminal) == Some(loc)
            }) || terminal_location(x.terminal) == Some(prior.reservation)
                || terminal_position(prior.terminal)
                    .is_some_and(|pos| terminal_position(x.terminal) == Some(pos))
                || prior.tx == x.tx
                || (prior.tenant == x.tenant
                    && prior.client == x.client
                    && prior.kind == x.kind
                    && prior.window == x.window
                    && prior.key == x.key)
            {
                return Ok(false);
            }
        }
        match x.terminal {
            FixtureTerminal::Unknown => {}
            FixtureTerminal::Committed { position, location } => {
                let Some(next) = committed.checked_add(1) else {
                    return Ok(false);
                };
                committed = next;
                if position == 0
                    || position > c.frontier
                    || !valid_loc(location)
                    || location == x.reservation
                    || !precedes(x.reservation, location)
                    || !c.coverage.is_some_and(|cut| precedes(location, cut))
                {
                    return Ok(false);
                }
            }
            FixtureTerminal::Aborted { location, .. } => {
                if !valid_loc(location)
                    || location == x.reservation
                    || !precedes(x.reservation, location)
                    || !c.coverage.is_some_and(|cut| precedes(location, cut))
                {
                    return Ok(false);
                }
            }
        }
        previous = Some(x.reservation);
    }
    Ok(committed == c.epoch)
}
/// Compare complete supplied exact evidence without deriving fixture
/// expectations from recovered output. No allocation or output disclosure.
pub fn compare_recovery(
    expected: &ExpectedRecovery<'_>,
    observed: Option<&RecoveryObservation<'_>>,
    g: &mut RequestGrant<'_>,
) -> Result<RecoveryVerdict> {
    g.consume_work(1)?;
    if !valid_cut(expected.cut) || !valid_inventory(expected.cut, expected.allocations, g)? {
        return Ok(RecoveryVerdict::Wrong(Mismatch::ExpectedFixture));
    }
    let Some(o) = observed else {
        return Ok(RecoveryVerdict::Incomplete);
    };
    if o.ordinary_ready {
        return Ok(RecoveryVerdict::Wrong(Mismatch::OrdinaryReady));
    }
    if o.reclaimed {
        return Ok(RecoveryVerdict::Wrong(Mismatch::Reclamation));
    }
    if o.cut != expected.cut {
        return Ok(RecoveryVerdict::Wrong(Mismatch::Cut));
    }
    let (Some(logical), Some(allocations)) = (o.logical_bytes, o.allocations) else {
        return Ok(RecoveryVerdict::Incomplete);
    };
    if !o.coverage_observed {
        return Ok(RecoveryVerdict::Incomplete);
    }
    charge_bytes(expected.logical_bytes, g)?;
    charge_bytes(logical, g)?;
    if logical != expected.logical_bytes {
        return Ok(RecoveryVerdict::Wrong(Mismatch::LogicalBytes));
    }
    if !valid_inventory(o.cut, allocations, g)? || allocations.len() != expected.allocations.len() {
        return Ok(RecoveryVerdict::Wrong(Mismatch::AllocationCoverage));
    }
    for (x, y) in expected.allocations.iter().zip(allocations) {
        g.consume_work(1)?;
        for b in [x.kind.as_bytes(), y.kind.as_bytes(), x.key, y.key] {
            charge_bytes(b, g)?;
        }
        if x != y {
            return Ok(RecoveryVerdict::Wrong(Mismatch::AllocationCoverage));
        }
    }
    Ok(RecoveryVerdict::MatchedCandidate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const LOC: FixtureLocator = FixtureLocator {
        writer: [5; 16],
        object: 7,
        ordinal: 0,
    };
    const CUT: FixtureCut = FixtureCut {
        store: [1; 16],
        frontier: 0,
        epoch: 0,
        high_water: 2,
        coverage: Some(LOC),
    };
    const ALLOC: AllocationObservation<'static> = AllocationObservation {
        id: 2u128.to_be_bytes(),
        tenant: [2; 16],
        client: [3; 16],
        window: 1,
        kind: "d1c.create",
        key: b"A",
        tx: [4; 16],
        request_digest: [6; 32],
        reservation: LOC,
        terminal: FixtureTerminal::Unknown,
    };
    fn evaluate(o: Option<&RecoveryObservation<'_>>, units: u64) -> Result<RecoveryVerdict> {
        let q = Quantities::ZERO.with(Dimension::WorkUnits, units);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let result = compare_recovery(
            &ExpectedRecovery {
                cut: CUT,
                logical_bytes: b"",
                allocations: &[ALLOC],
            },
            o,
            &mut g,
        );
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        result
    }
    fn full<'a>(a: &'a [AllocationObservation<'static>]) -> RecoveryObservation<'a> {
        RecoveryObservation {
            cut: CUT,
            logical_bytes: Some(b""),
            allocations: Some(a),
            coverage_observed: true,
            ordinary_ready: false,
            reclaimed: false,
        }
    }
    #[test]
    fn equal_rows_do_not_hide_missing_reserve_only() {
        assert_eq!(
            evaluate(Some(&full(&[ALLOC])), 200).unwrap(),
            RecoveryVerdict::MatchedCandidate
        );
        assert_eq!(
            evaluate(Some(&full(&[])), 200).unwrap(),
            RecoveryVerdict::Wrong(Mismatch::AllocationCoverage)
        );
        let mut different = ALLOC;
        different.request_digest = [8; 32];
        assert_eq!(
            evaluate(Some(&full(&[different])), 200).unwrap(),
            RecoveryVerdict::Wrong(Mismatch::AllocationCoverage)
        );
    }
    #[test]
    fn missing_evidence_never_qualifies_or_mints_ready() {
        assert_eq!(evaluate(None, 200).unwrap(), RecoveryVerdict::Incomplete);
        let mut o = full(&[ALLOC]);
        o.coverage_observed = false;
        assert_eq!(
            evaluate(Some(&o), 200).unwrap(),
            RecoveryVerdict::Incomplete
        );
        o.ordinary_ready = true;
        assert_eq!(
            evaluate(Some(&o), 200).unwrap(),
            RecoveryVerdict::Wrong(Mismatch::OrdinaryReady)
        );
        let mut o = full(&[ALLOC]);
        o.reclaimed = true;
        assert_eq!(
            evaluate(Some(&o), 200).unwrap(),
            RecoveryVerdict::Wrong(Mismatch::Reclamation)
        );
    }
    #[test]
    fn exhausted_never_reports_a_candidate() {
        assert_eq!(
            evaluate(Some(&full(&[ALLOC])), 1).err().unwrap().code(),
            samueldb_error::ErrorCode::ResourceExhausted
        );
    }
}
