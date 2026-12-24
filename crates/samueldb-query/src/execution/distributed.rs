//! Exact frozen typed disjoint fragment merge, no source dispatch.
use crate::fixture::*;
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_numeric::{integer_cmp, BigInt};
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Basis {
    pub scope: [u8; 16],
    pub cut: u64,
    pub attempt: u64,
    pub descriptor: [u8; 16],
    pub epoch: u64,
    pub allowed: bool,
    pub order_allowed: bool,
}
pub struct Role<'v, 'a> {
    pub id: [u8; 16],
    pub generation: u64,
    pub lo: &'v BigInt<'a>,
    pub hi: &'v BigInt<'a>,
    pub expected: &'v [&'v BigInt<'a>],
}
pub struct Fragment<'v, 'a> {
    pub basis: Basis,
    pub id: [u8; 16],
    pub generation: u64,
    pub lo: &'v BigInt<'a>,
    pub hi: &'v BigInt<'a>,
    pub rows: &'v [Row<'v, 'a>],
    pub complete: bool,
    pub drained: bool,
}
pub struct MergedFragments<'a> {
    pub basis: Basis,
    pub result: ResultRows<'a>,
}
#[allow(clippy::too_many_arguments)]
pub fn merge<'a>(
    basis: Basis,
    roles: &[Role<'_, 'a>],
    arrivals: &[Fragment<'_, 'a>],
    decl: &[Field],
    projection: &[usize],
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<MergedFragments<'a>> {
    step(g, s)?;
    if !basis.allowed || !basis.order_allowed || basis.attempt == 0 || roles.is_empty() {
        return Err(denied());
    }
    fields(decl, projection, None, g, s)?;
    let mut total = 0u64;
    for (i, r) in roles.iter().enumerate() {
        step(g, s)?;
        if !r.lo.same_ledger(g)
            || !r.hi.same_ledger(g)
            || integer_cmp(r.lo, r.hi, g)? != Ordering::Less
        {
            return Err(invalid());
        }
        if i > 0 && integer_cmp(roles[i - 1].hi, r.lo, g)? != Ordering::Equal {
            return Err(invalid());
        }
        for p in &roles[..i] {
            step(g, s)?;
            if p.id == r.id {
                return Err(invalid());
            }
        }
        total = total
            .checked_add(n(r.expected.len())?)
            .ok_or_else(invalid)?;
    }
    let mut accepted = g.try_retained_vector(n(roles.len())?)?;
    for _ in roles {
        accepted.try_push(None::<usize>)?;
    }
    for (i, a) in arrivals.iter().enumerate() {
        step(g, s)?;
        let mut found = None;
        for (j, r) in roles.iter().enumerate() {
            step(g, s)?;
            if r.id == a.id {
                found = Some(j);
                break;
            }
        }
        let j = found.ok_or_else(invalid)?;
        let r = &roles[j];
        if a.basis != basis
            || a.generation != r.generation
            || !a.complete
            || !a.drained
            || !a.lo.same_ledger(g)
            || !a.hi.same_ledger(g)
            || integer_cmp(r.lo, a.lo, g)? != Ordering::Equal
            || integer_cmp(r.hi, a.hi, g)? != Ordering::Equal
        {
            return Err(denied());
        }
        keys(a.rows, r.expected, decl, g, s)?;
        for row in a.rows {
            step(g, s)?;
            if integer_cmp(row.key, r.lo, g)? == Ordering::Less
                || integer_cmp(row.key, r.hi, g)? != Ordering::Less
            {
                return Err(invalid());
            }
        }
        if let Some(p) = accepted.as_slice()[j] {
            let old = &arrivals[p];
            for (x, y) in old.rows.iter().zip(a.rows) {
                for (v, w) in x.values.iter().zip(y.values) {
                    step(g, s)?;
                    if matches!(v, samueldb_types::Value::Null)
                        && matches!(w, samueldb_types::Value::Null)
                    {
                        continue;
                    }
                    let ty = v.declared_type().ok_or_else(invalid)?;
                    if crate::expression::compare(ty, crate::expression::CompareOp::Eq, v, w, g)?
                        != crate::expression::Truth::True
                    {
                        return Err(invalid());
                    }
                }
            }
        } else {
            accepted.as_mut_slice()[j] = Some(i);
        }
    }
    let mut out = ResultRows(g.try_retained_vector(total)?);
    for index in accepted.as_slice() {
        step(g, s)?;
        let a = &arrivals[index.ok_or_else(denied)?];
        for row in a.rows {
            append(&mut out, row, projection, [0; 16], basis.cut, g, s)?;
        }
    }
    if n(out.rows().len())? != total {
        return Err(invalid());
    }
    accepted.release_checked()?;
    step(g, s)?;
    Ok(MergedFragments { basis, result: out })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_numeric::Sign;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{DeclaredType, Value};
    #[test]
    fn exact_fragment_merge_replay_missing_and_empty() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::InputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let ints = [0, 1, 8, 10, 11, 20].map(|x| {
            if x == 0 {
                BigInt::zero()
            } else {
                BigInt::from_limbs(Sign::Positive, &[x], &mut g).unwrap()
            }
        });
        let a = [Value::Boolean(true)];
        let b = [Value::Boolean(false)];
        let c = [Value::Boolean(true)];
        let ar = [
            Row {
                key: &ints[1],
                values: &a,
            },
            Row {
                key: &ints[2],
                values: &b,
            },
        ];
        let br = [Row {
            key: &ints[4],
            values: &c,
        }];
        let ak = [&ints[1], &ints[2]];
        let bk = [&ints[4]];
        let basis = Basis {
            scope: [1; 16],
            cut: 2,
            attempt: 1,
            descriptor: [2; 16],
            epoch: 3,
            allowed: true,
            order_allowed: true,
        };
        let roles = [
            Role {
                id: [1; 16],
                generation: 1,
                lo: &ints[0],
                hi: &ints[3],
                expected: &ak,
            },
            Role {
                id: [2; 16],
                generation: 1,
                lo: &ints[3],
                hi: &ints[5],
                expected: &bk,
            },
        ];
        let af = || Fragment {
            basis,
            id: [1; 16],
            generation: 1,
            lo: &ints[0],
            hi: &ints[3],
            rows: &ar,
            complete: true,
            drained: true,
        };
        let bf = || Fragment {
            basis,
            id: [2; 16],
            generation: 1,
            lo: &ints[3],
            hi: &ints[5],
            rows: &br,
            complete: true,
            drained: true,
        };
        let decl = [Field {
            id: [1; 16],
            ty: DeclaredType::Boolean,
            nullable: false,
            readable: true,
        }];
        let out = merge(basis, &roles, &[bf(), af(), af()], &decl, &[0], &mut g, &s).unwrap();
        assert_eq!(out.result.rows().len(), 3);
        assert!(matches!(
            out.result.rows()[1].values.as_slice()[0],
            Value::Boolean(false)
        ));
        out.result.release_checked().unwrap();
        assert!(merge(basis, &roles, &[af()], &decl, &[0], &mut g, &s).is_err());
        for i in ints {
            i.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
