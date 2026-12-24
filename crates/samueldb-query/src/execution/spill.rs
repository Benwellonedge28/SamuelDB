//! Private volatile per-window charged runs; no real spill or persistence.
use crate::fixture::*;
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_numeric::{integer_cmp, BigInt};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::Value;
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Basis {
    pub attempt: u64,
    pub cut: u64,
    pub descriptor: [u8; 32],
    pub comparator: [u8; 32],
    pub permitted: bool,
    pub complete: bool,
}
struct Staged<'a> {
    key: BigInt<'a>,
    ordinal: usize,
    values: ChargedBuffer<'a, Vec<Value<'a>>>,
}
struct Run<'a> {
    basis: Basis,
    start: usize,
    end: usize,
    rows: ChargedBuffer<'a, Vec<Staged<'a>>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lifecycle {
    pub reserved: u64,
    pub sealed: u64,
    pub borrowed: u64,
    pub drained: u64,
    pub disposed: u64,
}
pub struct Merged<'a> {
    pub result: ResultRows<'a>,
    pub lifecycle: Lifecycle,
}
fn row_cmp<'a>(
    a: &Row<'_, 'a>,
    i: usize,
    b: &Row<'_, 'a>,
    j: usize,
    g: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    Ok(integer_cmp(a.key, b.key, g)?.then(i.cmp(&j)))
}
fn retire(mut run: Run<'_>) -> Result<()> {
    let mut result = Ok(());
    while let Some(mut row) = run.rows.swap_remove_owned(0) {
        while let Some(v) = row.values.swap_remove_owned(0) {
            result = result.and(v.release_checked());
        }
        result = result
            .and(row.values.release_checked())
            .and(row.key.release_checked());
    }
    result.and(run.rows.release_checked())
}
pub fn merge<'a>(
    basis: Basis,
    rows: &[Row<'_, 'a>],
    decl: &[Field],
    project: &[usize],
    window: usize,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Merged<'a>> {
    step(g, s)?;
    if !basis.permitted || !basis.complete || basis.attempt == 0 || window == 0 {
        return Err(denied());
    }
    fields(decl, project, None, g, s)?;
    for r in rows {
        validate_row(r, decl, g, s)?;
    }
    let run_count = rows.len().div_ceil(window);
    let mut runs = g.try_retained_vector(n(run_count)?)?;
    let mut observed = Lifecycle {
        reserved: 0,
        sealed: 0,
        borrowed: 0,
        drained: 0,
        disposed: 0,
    };
    for (start, chunk) in rows.chunks(window).enumerate() {
        step(g, s)?;
        let start = start.checked_mul(window).ok_or_else(invalid)?;
        let end = start + chunk.len();
        let mut backing = g.try_retained_vector(n(chunk.len())?)?;
        observed.reserved += 1;
        let mut indexes = g.try_retained_vector(n(chunk.len())?)?;
        for i in start..end {
            indexes.try_push(i)?;
        }
        for i in 1..indexes.as_slice().len() {
            let mut j = i;
            while j > 0 {
                step(g, s)?;
                let a = indexes.as_slice()[j - 1];
                let b = indexes.as_slice()[j];
                if row_cmp(&rows[a], a, &rows[b], b, g)? != Ordering::Greater {
                    break;
                }
                indexes.as_mut_slice().swap(j - 1, j);
                j -= 1;
            }
        }
        for &i in indexes.as_slice() {
            step(g, s)?;
            let key = rows[i].key.copy_charged(g)?;
            let mut values = g.try_retained_vector(n(project.len())?)?;
            for &f in project {
                values
                    .try_push_owned(rows[i].values[f].copy_charged(g)?)
                    .map_err(|_| invalid())?;
            }
            backing
                .try_push_owned(Staged {
                    key,
                    ordinal: i,
                    values,
                })
                .map_err(|_| invalid())?;
        }
        // Validate sealed exact permutation and order before adoption.
        for (i, r) in backing.as_slice().iter().enumerate() {
            step(g, s)?;
            if r.ordinal < start
                || r.ordinal >= end
                || backing.as_slice()[..i]
                    .iter()
                    .any(|x| x.ordinal == r.ordinal)
            {
                return Err(invalid());
            }
            if integer_cmp(&r.key, rows[r.ordinal].key, g)? != Ordering::Equal {
                return Err(invalid());
            }
            if i > 0 {
                let p = &backing.as_slice()[i - 1];
                if integer_cmp(&p.key, &r.key, g)?.then(p.ordinal.cmp(&r.ordinal)) != Ordering::Less
                {
                    return Err(invalid());
                }
            }
        }
        if backing.as_slice().len() != chunk.len() {
            return Err(invalid());
        }
        indexes.release_checked()?;
        observed.sealed += 1;
        runs.try_push_owned(Run {
            basis,
            start,
            end,
            rows: backing,
        })
        .map_err(|_| invalid())?;
    }
    let mut cursors = g.try_retained_vector(n(run_count)?)?;
    let mut at = 0;
    for r in runs.as_slice() {
        step(g, s)?;
        if r.basis != basis || r.start != at || r.end - r.start != r.rows.as_slice().len() {
            return Err(invalid());
        }
        at = r.end;
        cursors.try_push(0usize)?;
        observed.borrowed += 1;
    }
    if at != rows.len() {
        return Err(invalid());
    }
    let mut out = ResultRows(g.try_retained_vector(n(rows.len())?)?);
    let mut last: Option<(usize, usize)> = None;
    loop {
        step(g, s)?;
        let mut best: Option<(usize, &Staged<'a>)> = None;
        for (i, r) in runs.as_slice().iter().enumerate() {
            step(g, s)?;
            if let Some(h) = r.rows.as_slice().get(cursors.as_slice()[i]) {
                if let Some((_, p)) = best {
                    if integer_cmp(&h.key, &p.key, g)?.then(h.ordinal.cmp(&p.ordinal))
                        == Ordering::Less
                    {
                        best = Some((i, h));
                    }
                } else {
                    best = Some((i, h));
                }
            }
        }
        let Some((i, h)) = best else {
            break;
        };
        if let Some((r, pos)) = last {
            let p = &runs.as_slice()[r].rows.as_slice()[pos];
            if integer_cmp(&p.key, &h.key, g)?.then(p.ordinal.cmp(&h.ordinal)) != Ordering::Less {
                return Err(invalid());
            }
        }
        let mut values = g.try_retained_vector(n(h.values.as_slice().len())?)?;
        for v in h.values.as_slice() {
            step(g, s)?;
            values
                .try_push_owned(v.copy_charged(g)?)
                .map_err(|_| invalid())?;
        }
        out.0
            .try_push_owned(OwnedRow {
                label: [0; 16],
                cut: basis.cut,
                values,
            })
            .map_err(|_| invalid())?;
        last = Some((i, cursors.as_slice()[i]));
        cursors.as_mut_slice()[i] += 1;
    }
    if out.rows().len() != rows.len() {
        return Err(invalid());
    }
    for (i, r) in runs.as_slice().iter().enumerate() {
        step(g, s)?;
        if cursors.as_slice()[i] != r.rows.as_slice().len() {
            return Err(invalid());
        }
        observed.drained += 1;
    }
    cursors.release_checked()?;
    while let Some(r) = runs.swap_remove_owned(0) {
        retire(r)?;
        observed.disposed += 1;
    }
    runs.release_checked()?;
    step(g, s)?;
    Ok(Merged {
        result: out,
        lifecycle: observed,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_numeric::Sign;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::DeclaredType;
    #[test]
    fn exact_charged_stable_runs_and_disposal() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::InputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let keys =
            [3, 1, 2, 1, 3].map(|x| BigInt::from_limbs(Sign::Positive, &[x], &mut g).unwrap());
        let vals = [0, 1, 2, 3, 4].map(|x| {
            [Value::Integer(if x == 0 {
                BigInt::zero()
            } else {
                BigInt::from_limbs(Sign::Positive, &[x], &mut g).unwrap()
            })]
        });
        let rows = core::array::from_fn::<_, 5, _>(|i| Row {
            key: &keys[i],
            values: &vals[i],
        });
        let basis = Basis {
            attempt: 1,
            cut: 2,
            descriptor: [1; 32],
            comparator: [2; 32],
            permitted: true,
            complete: true,
        };
        let decl = [Field {
            id: [1; 16],
            ty: DeclaredType::Integer,
            nullable: false,
            readable: true,
        }];
        let out = merge(basis, &rows, &decl, &[0], 2, &mut g, &s).unwrap();
        assert_eq!(
            out.lifecycle,
            Lifecycle {
                reserved: 3,
                sealed: 3,
                borrowed: 3,
                drained: 3,
                disposed: 3
            }
        );
        let actual: Vec<_> = out
            .result
            .rows()
            .iter()
            .map(|r| match &r.values.as_slice()[0] {
                Value::Integer(v) => v.limbs().first().copied().unwrap_or(0),
                _ => panic!(),
            })
            .collect();
        assert_eq!(actual, [1, 3, 2, 0, 4]);
        out.result.release_checked().unwrap();
        s.store(true, core::sync::atomic::Ordering::Release);
        assert!(merge(basis, &rows, &decl, &[0], 2, &mut g, &s).is_err());
        for v in vals.into_iter().flatten() {
            v.release_checked().unwrap();
        }
        for k in keys {
            k.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
