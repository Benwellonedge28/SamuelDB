//! Exact independently expected BASE-only inert typed fixture.
use crate::fixture::*;
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_numeric::BigInt;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Base {
    pub id: [u8; 16],
    pub source: [u8; 16],
    pub incarnation: u64,
    pub cut: u64,
    pub catalog: u64,
    pub object: [u8; 16],
    pub descriptor: [u8; 32],
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Selector {
    Base,
    Commit,
    Terminal,
}
pub struct Revision<'v, 'a> {
    pub base: Base,
    pub rows: &'v [Row<'v, 'a>],
    pub complete: bool,
}
pub struct HistoricalResult<'a> {
    pub base: Base,
    pub result: ResultRows<'a>,
}
#[allow(clippy::too_many_arguments)]
pub fn select<'a>(
    selector: Selector,
    expected: Base,
    inventory: &[&BigInt<'a>],
    revisions: &[Revision<'_, 'a>],
    decl: &[Field],
    projection: &[usize],
    predicate: Option<Predicate<'_, 'a>>,
    current_allowed: bool,
    order_allowed: bool,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<HistoricalResult<'a>> {
    step(g, s)?;
    if selector != Selector::Base || !current_allowed || !order_allowed {
        return Err(denied());
    }
    let mut selected = None;
    for revision in revisions {
        step(g, s)?;
        if revision.base.id == expected.id {
            if selected.is_some() || revision.base != expected || !revision.complete {
                return Err(invalid());
            }
            selected = Some(revision);
        }
    }
    let base = selected.ok_or_else(denied)?;
    fields(decl, projection, predicate, g, s)?;
    keys(base.rows, inventory, decl, g, s)?;
    let mut count = 0u64;
    for row in base.rows {
        if pass(row, decl, predicate, g, s)? {
            count = count.checked_add(1).ok_or_else(invalid)?;
        }
    }
    let mut out = ResultRows(g.try_retained_vector(count)?);
    for row in base.rows {
        if pass(row, decl, predicate, g, s)? {
            append(&mut out, row, projection, expected.id, expected.cut, g, s)?;
        }
    }
    if n(out.rows().len())? != count {
        return Err(invalid());
    }
    step(g, s)?;
    Ok(HistoricalResult {
        base: expected,
        result: out,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_numeric::Sign;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{DeclaredType, Value};
    #[test]
    fn exact_old_base_not_latest() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::InputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let k1 = BigInt::from_limbs(Sign::Positive, &[1], &mut g).unwrap();
        let k2 = BigInt::from_limbs(Sign::Positive, &[2], &mut g).unwrap();
        let a = [Value::Integer(
            BigInt::from_limbs(Sign::Positive, &[10], &mut g).unwrap(),
        )];
        let b = [Value::Integer(
            BigInt::from_limbs(Sign::Positive, &[20], &mut g).unwrap(),
        )];
        let later = [Value::Integer(
            BigInt::from_limbs(Sign::Positive, &[99], &mut g).unwrap(),
        )];
        let base = Base {
            id: [1; 16],
            source: [2; 16],
            incarnation: 1,
            cut: 2,
            catalog: 3,
            object: [3; 16],
            descriptor: [4; 32],
        };
        let rows = [
            Row {
                key: &k1,
                values: &a,
            },
            Row {
                key: &k2,
                values: &b,
            },
        ];
        let newer = [Row {
            key: &k1,
            values: &later,
        }];
        let revisions = [
            Revision {
                base: Base {
                    id: [2; 16],
                    object: [9; 16],
                    cut: 3,
                    ..base
                },
                rows: &newer,
                complete: true,
            },
            Revision {
                base,
                rows: &rows,
                complete: true,
            },
        ];
        let decl = [Field {
            id: [1; 16],
            ty: DeclaredType::Integer,
            nullable: false,
            readable: true,
        }];
        let out = select(
            Selector::Base,
            base,
            &[&k1, &k2],
            &revisions,
            &decl,
            &[0],
            Some(Predicate {
                field: 0,
                value: &b[0],
            }),
            true,
            true,
            &mut g,
            &s,
        )
        .unwrap();
        assert_eq!(out.base.catalog, 3);
        assert_eq!(out.result.rows().len(), 1);
        let Value::Integer(v) = &out.result.rows()[0].values.as_slice()[0] else {
            panic!()
        };
        assert_eq!(v.limbs(), [20]);
        out.result.release_checked().unwrap();
        assert!(select(
            Selector::Terminal,
            base,
            &[&k1],
            &revisions,
            &decl,
            &[0],
            None,
            true,
            true,
            &mut g,
            &s
        )
        .is_err());
        assert!(select(
            Selector::Base,
            base,
            &[&k1],
            &revisions,
            &decl,
            &[0],
            None,
            true,
            true,
            &mut g,
            &s
        )
        .is_err());
        for v in [a, b, later].into_iter().flatten() {
            v.release_checked().unwrap();
        }
        k1.release_checked().unwrap();
        k2.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
