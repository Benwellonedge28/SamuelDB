//! Pure synthetic scrub reports over borrowed independent original byte spans.
//! No allocation, provider access, cryptography, mutation or repair.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Coordinate {
    pub occupant: [u8; 16],
    pub offset: u64,
}
pub struct Member<'a> {
    pub coordinate: Coordinate,
    pub generation: u64,
    pub bytes: &'a [u8],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Finding {
    ExactMatch,
    Damaged,
    Unobserved,
    Missing,
    Extra,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Slot {
    pub coordinate: Coordinate,
    pub finding: Finding,
}
impl Slot {
    pub const EMPTY: Self = Self {
        coordinate: Coordinate {
            occupant: [0; 16],
            offset: 0,
        },
        finding: Finding::Unobserved,
    };
}
/// Local caller-preheld synthetic budget. Never a Resource grant.
pub struct Work {
    remaining: u64,
}
impl Work {
    pub const fn new(remaining: u64) -> Self {
        Self { remaining }
    }
    pub const fn remaining(&self) -> u64 {
        self.remaining
    }
    fn charge(&mut self) -> bool {
        self.charge_n(1)
    }
    fn charge_n(&mut self, n: u64) -> bool {
        if let Some(next) = self.remaining.checked_sub(n) {
            self.remaining = next;
            true
        } else {
            false
        }
    }
}

pub struct ScrubReport<'a> {
    slots: &'a [Slot],
    complete: bool,
    all_match: bool,
}
impl<'a> ScrubReport<'a> {
    pub const fn slots(&self) -> &'a [Slot] {
        self.slots
    }
    pub const fn complete(&self) -> bool {
        self.complete
    }
    pub const fn all_match(&self) -> bool {
        self.all_match
    }
}

fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}

/// Caller supplies fully admitted expected members, observed inventory
/// declaration and preheld fixed result capacity. Result slots are moved in as
/// an exclusive borrow and exposed only on successful return. Inventory order
/// is strictly increasing by scoped coordinate, with one source generation.
fn validate(members: &[Member<'_>], generation: u64, work: &mut Work) -> Result<bool> {
    let mut prior = None;
    for member in members {
        if !work.charge() {
            return Ok(false);
        }
        if member.generation != generation || prior.is_some_and(|v| v >= member.coordinate) {
            return Err(invalid());
        }
        prior = Some(member.coordinate);
    }
    Ok(true)
}

/// Compare independent expected and observed members in deterministic order.
/// Work is debited before metadata/byte-pair inspection. Source closure is a
/// fixture assertion only; absent or exhausted coverage never establishes health.
/// Reserve expected + observed slots as a checked upper bound for extras.
pub fn compare_inventory<'a>(
    generation: u64,
    expected: &[Member<'_>],
    observed: &[Member<'_>],
    closed: bool,
    slots: &'a mut [Slot],
    work: &mut Work,
) -> Result<ScrubReport<'a>> {
    let max = expected
        .len()
        .checked_add(observed.len())
        .ok_or_else(exhausted)?;
    if slots.len() < max {
        return Err(exhausted());
    }
    // All reachable validation and initialization admission errors precede
    // any slot mutation. A stopped observation may return incomplete only if
    // the entire expected slot initialization still fits the remaining work.
    if !validate(expected, generation, work)? {
        return Err(exhausted());
    }
    let observed_validated = validate(observed, generation, work)?;
    let init_work = u64::try_from(expected.len()).map_err(|_| exhausted())?;
    if !work.charge_n(init_work) {
        return Err(exhausted());
    }
    for (slot, member) in slots.iter_mut().zip(expected) {
        *slot = Slot {
            coordinate: member.coordinate,
            finding: Finding::Unobserved,
        };
    }
    if !observed_validated {
        return Ok(ScrubReport {
            slots: &slots[..expected.len()],
            complete: false,
            all_match: false,
        });
    }
    let (expected_slots, extra_slots) = slots.split_at_mut(expected.len());
    let mut i = 0;
    let mut j = 0;
    let mut steps = 0_u64;
    let mut gaps = false;
    let mut matches = true;
    let mut stopped = false;
    while i < expected.len() || j < observed.len() {
        if !work.charge() {
            stopped = true;
            break;
        }
        steps = steps.checked_add(1).ok_or_else(exhausted)?;
        let (left, right) = (expected.get(i), observed.get(j));
        use core::cmp::Ordering::*;
        let order = match (left, right) {
            (Some(x), Some(y)) => x.coordinate.cmp(&y.coordinate),
            (Some(_), None) => Less,
            (None, Some(_)) => Greater,
            (None, None) => break,
        };
        match order {
            Less => {
                gaps = true;
                matches = false;
                i += 1;
            }
            Greater => {
                gaps = true;
                matches = false;
                j += 1;
            }
            Equal => {
                let x = left.ok_or_else(invalid)?;
                let y = right.ok_or_else(invalid)?;
                if !work.charge() {
                    stopped = true;
                    break;
                }
                let finding = if x.bytes.len() != y.bytes.len() {
                    Finding::Damaged
                } else {
                    let mut mismatch = false;
                    for (a, b) in x.bytes.iter().zip(y.bytes) {
                        if !work.charge() {
                            stopped = true;
                            break;
                        }
                        if a != b {
                            mismatch = true;
                            break;
                        }
                    }
                    if stopped {
                        break;
                    }
                    if mismatch {
                        Finding::Damaged
                    } else {
                        Finding::ExactMatch
                    }
                };
                matches &= finding == Finding::ExactMatch;
                expected_slots[i].finding = finding;
                i += 1;
                j += 1;
            }
        }
    }
    let mut complete = closed && !stopped;
    let mut extras = 0;
    // No provisional Missing/Extra writes or cleanup scans. After actual
    // complete closed comparison, precharge the *exact* number of merge steps
    // for replaying coordinate alignment before any missing/extra is published.
    if complete && gaps {
        if !work.charge_n(steps) {
            complete = false;
        } else {
            i = 0;
            j = 0;
            while i < expected.len() || j < observed.len() {
                use core::cmp::Ordering::*;
                match (expected.get(i), observed.get(j)) {
                    (Some(x), Some(y)) => match x.coordinate.cmp(&y.coordinate) {
                        Less => {
                            expected_slots[i].finding = Finding::Missing;
                            i += 1;
                        }
                        Greater => {
                            extra_slots[extras] = Slot {
                                coordinate: y.coordinate,
                                finding: Finding::Extra,
                            };
                            extras += 1;
                            j += 1;
                        }
                        Equal => {
                            i += 1;
                            j += 1;
                        }
                    },
                    (Some(_), None) => {
                        expected_slots[i].finding = Finding::Missing;
                        i += 1;
                    }
                    (None, Some(y)) => {
                        extra_slots[extras] = Slot {
                            coordinate: y.coordinate,
                            finding: Finding::Extra,
                        };
                        extras += 1;
                        j += 1;
                    }
                    (None, None) => break,
                }
            }
        }
    }
    let total = expected.len().checked_add(extras).ok_or_else(exhausted)?;
    Ok(ScrubReport {
        slots: &slots[..total],
        complete,
        all_match: complete && matches,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn member(id: u8, bytes: &[u8]) -> Member<'_> {
        Member {
            coordinate: Coordinate {
                occupant: [id; 16],
                offset: 0,
            },
            generation: 4,
            bytes,
        }
    }
    #[test]
    fn observed_damage_and_incomplete_coverage() {
        let expected = [member(1, &[1]), member(2, &[2]), member(3, &[3])];
        let observed = [member(1, &[1]), member(2, &[9])];
        let mut slots = [Slot::EMPTY; 6];
        let r = compare_inventory(
            4,
            &expected,
            &observed,
            false,
            &mut slots,
            &mut Work::new(100),
        )
        .unwrap();
        assert!(!r.complete());
        assert!(!r.all_match());
        assert_eq!(
            r.slots().iter().map(|s| s.finding).collect::<Vec<_>>(),
            [Finding::ExactMatch, Finding::Damaged, Finding::Unobserved]
        );
        let observed = [member(1, &[1]), member(2, &[9]), member(3, &[3])];
        let r = compare_inventory(
            4,
            &expected,
            &observed,
            true,
            &mut slots,
            &mut Work::new(100),
        )
        .unwrap();
        assert!(r.complete());
        assert!(!r.all_match());
        assert_eq!(r.slots()[2].finding, Finding::ExactMatch);
    }
    #[test]
    fn complete_only_missing_extra_and_stop() {
        let expected = [member(1, &[1]), member(3, &[3])];
        let observed = [member(2, &[2]), member(3, &[3])];
        let mut slots = [Slot::EMPTY; 4];
        for budget in 6..14 {
            let r = compare_inventory(
                4,
                &expected,
                &observed,
                true,
                &mut slots,
                &mut Work::new(budget),
            )
            .unwrap();
            assert!(!r.complete());
            assert!(r
                .slots()
                .iter()
                .all(|s| !matches!(s.finding, Finding::Missing | Finding::Extra)));
        }
        let r = compare_inventory(
            4,
            &expected,
            &observed,
            true,
            &mut slots,
            &mut Work::new(14),
        )
        .unwrap();
        assert!(r.complete());
        assert_eq!(r.slots()[0].finding, Finding::Missing);
        assert_eq!(r.slots()[2].finding, Finding::Extra);
    }
    #[test]
    fn exact_empty_and_known_length_damage() {
        let expected = [member(1, &[]), member(2, &[1, 2])];
        let observed = [member(1, &[]), member(2, &[1])];
        let mut slots = [Slot::EMPTY; 4];
        let r = compare_inventory(
            4,
            &expected,
            &observed,
            true,
            &mut slots,
            &mut Work::new(100),
        )
        .unwrap();
        assert!(r.complete());
        assert!(!r.all_match());
        assert_eq!(r.slots()[0].finding, Finding::ExactMatch);
        assert_eq!(r.slots()[1].finding, Finding::Damaged);
        let r = compare_inventory(
            4,
            &expected,
            &expected,
            true,
            &mut slots,
            &mut Work::new(100),
        )
        .unwrap();
        assert!(r.all_match());
        let r = compare_inventory(4, &[], &[], false, &mut [], &mut Work::new(0)).unwrap();
        assert!(!r.complete());
        assert!(!r.all_match());
    }
    #[test]
    fn refusal_preserves_all_raw_slots() {
        let expected = [member(1, &[1]), member(2, &[2])];
        let observed = [member(1, &[1]), member(2, &[2])];
        let malformed = [member(1, &[1]), member(1, &[2])];
        let sentinel = Slot {
            coordinate: Coordinate {
                occupant: [99; 16],
                offset: 50,
            },
            finding: Finding::Damaged,
        };
        let mut slots = [sentinel; 4];
        for budget in 0..6 {
            assert_eq!(
                compare_inventory(
                    4,
                    &expected,
                    &observed,
                    true,
                    &mut slots,
                    &mut Work::new(budget)
                )
                .err()
                .unwrap()
                .code(),
                ErrorCode::ResourceExhausted
            );
            assert_eq!(slots, [sentinel; 4]);
        }
        for (a, b) in [
            (&malformed[..], &observed[..]),
            (&expected[..], &malformed[..]),
        ] {
            assert_eq!(
                compare_inventory(4, a, b, true, &mut slots, &mut Work::new(100))
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::InvalidValue
            );
            assert_eq!(slots, [sentinel; 4]);
        }
        let result =
            compare_inventory(4, &[], &observed, true, &mut slots, &mut Work::new(0)).unwrap();
        assert!(!result.complete());
        assert!(result.slots().is_empty());
        assert_eq!(slots, [sentinel; 4]);
    }
    #[test]
    fn invalid_order_generation_and_insufficient_slots() {
        let ordered = [member(1, &[1])];
        let duplicates = [member(1, &[1]), member(1, &[1])];
        let mut slots = [Slot::EMPTY; 3];
        assert_eq!(
            compare_inventory(
                4,
                &ordered,
                &duplicates,
                true,
                &mut slots,
                &mut Work::new(100)
            )
            .err()
            .unwrap()
            .code(),
            ErrorCode::InvalidValue
        );
        assert_eq!(
            compare_inventory(5, &ordered, &ordered, true, &mut slots, &mut Work::new(100))
                .err()
                .unwrap()
                .code(),
            ErrorCode::InvalidValue
        );
        assert_eq!(
            compare_inventory(
                4,
                &ordered,
                &ordered,
                true,
                &mut slots[..1],
                &mut Work::new(100)
            )
            .err()
            .unwrap()
            .code(),
            ErrorCode::ResourceExhausted
        );
    }
}
