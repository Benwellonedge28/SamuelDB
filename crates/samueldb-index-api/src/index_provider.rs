//! Exact complete expected row inventory compared with original borrowed source.
use crate::{
    exhausted, index_error::incomplete, invalid, step, units, BoundDescriptor, BoundFixture,
    Descriptor, FixtureRow, RowId,
};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub fn admit_fixture<'b, 'a, T>(
    expected: Descriptor,
    actual: Descriptor,
    ids: &[RowId],
    rows: &'b [FixtureRow<T>],
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<BoundFixture<'b, 'a, T>> {
    let bound = BoundDescriptor::bind(expected, actual, g, stop)?;
    step(g, stop, 1)?;
    if ids.len() != rows.len() {
        return Err(incomplete());
    }
    let mut ordered = g.try_retained_vector::<usize>(units(rows.len())?)?;
    let checked = (|| {
        for (i, row) in rows.iter().enumerate() {
            step(g, stop, 1)?;
            if row.id == [0; 16] {
                return Err(invalid());
            }
            ordered.try_push(i)?;
            let mut j = i;
            while j > 0 {
                step(g, stop, 1)?;
                let a = ordered.as_slice()[j - 1];
                let b = ordered.as_slice()[j];
                match rows[a].id.cmp(&rows[b].id) {
                    core::cmp::Ordering::Equal => return Err(invalid()),
                    core::cmp::Ordering::Less => break,
                    core::cmp::Ordering::Greater => {
                        ordered.as_mut_slice().swap(j - 1, j);
                        j -= 1
                    }
                }
            }
        }
        for (i, id) in ids.iter().enumerate() {
            step(g, stop, 1)?;
            if *id == [0; 16] {
                return Err(invalid());
            }
            for prior in &ids[..i] {
                step(g, stop, 1)?;
                if *prior == *id {
                    return Err(invalid());
                }
            }
            let mut found = false;
            for &j in ordered.as_slice() {
                step(g, stop, 1)?;
                if rows[j].id == *id {
                    found = true;
                    break;
                }
            }
            if !found {
                return Err(incomplete());
            }
        }
        bound.current(actual, g, stop)
    })();
    if let Err(e) = checked {
        ordered.release_checked()?;
        return Err(e);
    }
    if ordered.as_slice().len() != rows.len() {
        ordered.release_checked()?;
        return Err(exhausted());
    }
    Ok(BoundFixture {
        bound,
        rows,
        ordered,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Domain, Scope};

    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn q() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 10_000_000)
            .with(Dimension::RetainedBytes, 10_000_000)
            .with(Dimension::WorkUnits, 10_000_000)
            .with(Dimension::InputBytes, 10_000_000)
            .with(Dimension::OutputBytes, 10_000_000)
    }
    fn desc(domain: Domain) -> Descriptor {
        Descriptor {
            scope: Scope {
                source: [1; 16],
                tenant: [2; 16],
                relation: [3; 16],
                policy: [4; 16],
                catalog_epoch: 2,
                descriptor_epoch: 1,
                cut: 3,
                generation: 1,
            },
            domain,
        }
    }

    #[test]
    fn exact_independent_inventory_and_foreign_scope() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let d = desc(Domain::BtreeText);
        let ids = [[1; 16], [2; 16]];
        let rows = [
            FixtureRow {
                id: ids[1],
                value: 2,
            },
            FixtureRow {
                id: ids[0],
                value: 1,
            },
        ];
        let s = admit_fixture(d, d, &ids, &rows, &mut g, &c).unwrap();
        assert_eq!(s.ordered_indices(), &[1, 0]);
        s.release_checked().unwrap();
        assert!(admit_fixture(d, d, &ids[..1], &rows, &mut g, &c).is_err());
        assert!(admit_fixture(d, d, &[ids[0], ids[0]], &rows, &mut g, &c).is_err());
        assert!(admit_fixture(d, d, &[ids[0], [9; 16]], &rows, &mut g, &c).is_err());
        let stale = Descriptor {
            scope: Scope {
                generation: 2,
                ..d.scope
            },
            ..d
        };
        assert!(admit_fixture(d, stale, &ids, &rows, &mut g, &c).is_err());
        let dup = [
            FixtureRow {
                id: ids[0],
                value: 2,
            },
            FixtureRow {
                id: ids[0],
                value: 1,
            },
        ];
        assert!(admit_fixture(d, d, &ids, &dup, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
