//! RES0-RANK local immutable ranking only. No grant, reservation or queue action.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Lane {
    Ordinary,
    Recovery,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Basis {
    pub(crate) scope: [u8; 16],
    pub(crate) epoch: u64,
    pub(crate) lane: Lane,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Entry {
    pub(crate) basis: Basis,
    pub(crate) id: [u8; 16],
    pub(crate) sequence: u64,
    pub(crate) rank: i64,
    pub(crate) eligible: bool,
    pub(crate) cancelled: bool,
}
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Refusal {
    Work,
    Duplicate,
    Invalid,
}
fn selected(basis: Basis, e: &Entry) -> bool {
    e.basis == basis && e.eligible && !e.cancelled
}

/// Precheck the entire worst-case pair scan before touching entries. Rank only
/// within the requested immutable policy lane and return inert fixture identity.
pub(crate) fn rank(
    basis: Basis,
    entries: &[Entry],
    allowance: u64,
) -> Result<Option<[u8; 16]>, Refusal> {
    if basis.scope == [0; 16] {
        return Err(Refusal::Invalid);
    }
    let n = u64::try_from(entries.len()).map_err(|_| Refusal::Work)?;
    let mut a = n;
    let mut b = n.saturating_sub(1);
    if a.is_multiple_of(2) {
        a /= 2;
    } else {
        b /= 2;
    }
    let total = a
        .checked_mul(b)
        .and_then(|v| v.checked_add(n))
        .ok_or(Refusal::Work)?;
    if allowance < total {
        return Err(Refusal::Work);
    }
    let mut best: Option<&Entry> = None;
    for (i, entry) in entries.iter().enumerate() {
        if !selected(basis, entry) {
            continue;
        }
        if entry.id == [0; 16] {
            return Err(Refusal::Invalid);
        }
        for prior in &entries[..i] {
            if selected(basis, prior) && (entry.id == prior.id || entry.sequence == prior.sequence)
            {
                return Err(Refusal::Duplicate);
            }
        }
        if best.is_none_or(|v| {
            entry.rank > v.rank || (entry.rank == v.rank && entry.sequence < v.sequence)
        }) {
            best = Some(entry);
        }
    }
    Ok(best.map(|entry| entry.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    const REC: Basis = Basis {
        scope: [1; 16],
        epoch: 4,
        lane: Lane::Recovery,
    };
    fn item(id: u8, rank: i64, seq: u64) -> Entry {
        Entry {
            basis: REC,
            id: [id; 16],
            sequence: seq,
            rank,
            eligible: true,
            cancelled: false,
        }
    }
    #[test]
    fn reserved_lane_exact_permutations_and_duplicates() {
        let ordinary = Entry {
            basis: Basis {
                lane: Lane::Ordinary,
                ..REC
            },
            ..item(1, 99, 1)
        };
        let cancelled = Entry {
            cancelled: true,
            ..item(4, 100, 1)
        };
        let stale = Entry {
            basis: Basis { epoch: 3, ..REC },
            ..item(0, 100, 7)
        };
        let a = item(2, 3, 8);
        let b = item(3, 3, 7);
        for entries in [
            [ordinary, a, b, cancelled, stale],
            [stale, b, cancelled, ordinary, a],
        ] {
            assert_eq!(rank(REC, &entries, 15), Ok(Some([3; 16])));
            assert_eq!(rank(REC, &entries, 14), Err(Refusal::Work));
        }
        assert_eq!(
            rank(REC, &[a, Entry { sequence: 8, ..b }], 3),
            Err(Refusal::Duplicate)
        );
        assert_eq!(
            rank(REC, &[a, Entry { id: a.id, ..b }], 3),
            Err(Refusal::Duplicate)
        );
        assert_eq!(rank(REC, &[ordinary, cancelled, stale], 6), Ok(None));
        assert_eq!(rank(REC, &[], 0), Ok(None));
    }
    #[test]
    fn exhaustive_three_candidate_oracle() {
        for a in -2..=2 {
            for b in -2..=2 {
                for c in -2..=2 {
                    let mut entries = [item(1, a, 9), item(2, b, 2), item(3, c, 4)];
                    for mask in 0..8 {
                        for (i, e) in entries.iter_mut().enumerate() {
                            e.eligible = mask & (1 << i) != 0;
                        }
                        let expected = entries
                            .iter()
                            .filter(|e| e.eligible)
                            .max_by_key(|e| (e.rank, core::cmp::Reverse(e.sequence)))
                            .map(|e| e.id);
                        assert_eq!(rank(REC, &entries, 6), Ok(expected));
                        entries.reverse();
                        assert_eq!(rank(REC, &entries, 6), Ok(expected));
                        entries.reverse();
                    }
                }
            }
        }
    }
}
