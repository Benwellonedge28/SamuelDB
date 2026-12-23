//! Full finite exact L2 scan. A bounded max-heap keeps only admitted top k.
use core::{
    cmp::Ordering,
    sync::atomic::{AtomicBool, Ordering as AtomicOrdering},
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::vector::{compatible, squared_l2, Space, Vector};
use samueldb_numeric::{integer_cmp, BigInt};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::Value;
pub struct Candidate<'v, 'a> {
    pub key: &'v BigInt<'a>,
    pub vector: &'v Vector<'v, 'a>,
}
pub(crate) struct Ranked<'a> {
    pub(crate) key: BigInt<'a>,
    pub(crate) score: Value<'a>,
}
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn check(g: &mut RequestGrant<'_>, s: &AtomicBool) -> Result<()> {
    if s.load(AtomicOrdering::Acquire) {
        return Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
fn score<'v, 'a>(v: &'v Value<'a>) -> Result<&'v BigInt<'a>> {
    if let Value::Integer(n) = v {
        Ok(n)
    } else {
        Err(invalid())
    }
}
fn rank(a: &Ranked<'_>, b: &Ranked<'_>, g: &mut RequestGrant<'_>) -> Result<Ordering> {
    let cmp = integer_cmp(score(&a.score)?, score(&b.score)?, g)?;
    if cmp.is_eq() {
        integer_cmp(&a.key, &b.key, g)
    } else {
        Ok(cmp)
    }
}
fn swap<'a>(h: &mut ChargedBuffer<'a, Vec<Ranked<'a>>>, a: usize, b: usize) {
    h.as_mut_slice().swap(a, b)
}
fn sift_down<'a>(
    h: &mut ChargedBuffer<'a, Vec<Ranked<'a>>>,
    mut i: usize,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<()> {
    loop {
        check(g, s)?;
        let Some(left) = i.checked_mul(2).and_then(|n| n.checked_add(1)) else {
            return Ok(());
        };
        if left >= h.as_slice().len() {
            return Ok(());
        }
        let right = left + 1;
        let child = if right < h.as_slice().len()
            && rank(&h.as_slice()[right], &h.as_slice()[left], g)?.is_gt()
        {
            right
        } else {
            left
        };
        if !rank(&h.as_slice()[child], &h.as_slice()[i], g)?.is_gt() {
            return Ok(());
        }
        swap(h, i, child);
        i = child;
    }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn scan<'a>(
    expected: Space<'_>,
    target: &Vector<'_, 'a>,
    rows: &[Candidate<'_, 'a>],
    inventory: &[&BigInt<'a>],
    k: usize,
    zero: &Value<'a>,
    allowed: bool,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<Ranked<'a>>>> {
    check(g, s)?;
    if !allowed || rows.len() != inventory.len() {
        return Err(invalid());
    }
    compatible(&expected, &target.space(), g, s)?;
    if !matches!(zero,Value::Integer(n) if n.is_zero()) || !zero.same_ledger(g) {
        return Err(invalid());
    }
    let mut heap =
        g.try_retained_vector(u64::try_from(k.min(rows.len())).map_err(|_| invalid())?)?;
    for (i, row) in rows.iter().enumerate() {
        check(g, s)?;
        if !row.key.same_ledger(g)
            || !inventory[i].same_ledger(g)
            || !integer_cmp(row.key, inventory[i], g)?.is_eq()
        {
            return Err(invalid());
        }
        for p in &rows[..i] {
            check(g, s)?;
            if integer_cmp(p.key, row.key, g)?.is_eq() {
                return Err(invalid());
            }
        }
        compatible(&expected, &row.vector.space(), g, s)?;
        let scored = squared_l2(target, row.vector, zero, g, s)?;
        let item = Ranked {
            key: row.key.copy_charged(g)?,
            score: scored,
        };
        if k == 0 {
            item.key.release_checked()?;
            item.score.release_checked()?;
            continue;
        }
        if heap.as_slice().len() < k {
            heap.try_push_owned(item).map_err(|_| invalid())?;
            let mut i = heap.as_slice().len() - 1;
            while i > 0 {
                check(g, s)?;
                let parent = (i - 1) / 2;
                if !rank(&heap.as_slice()[i], &heap.as_slice()[parent], g)?.is_gt() {
                    break;
                }
                swap(&mut heap, i, parent);
                i = parent;
            }
        } else if rank(&item, &heap.as_slice()[0], g)?.is_lt() {
            let old = core::mem::replace(&mut heap.as_mut_slice()[0], item);
            old.key.release_checked()?;
            old.score.release_checked()?;
            sift_down(&mut heap, 0, g, s)?;
        } else {
            item.key.release_checked()?;
            item.score.release_checked()?;
        }
    }
    // Drain max-heap into reverse ordered artifact; each item transferred exactly once.
    let mut sorted =
        g.try_retained_vector(u64::try_from(heap.as_slice().len()).map_err(|_| invalid())?)?;
    while !heap.as_slice().is_empty() {
        check(g, s)?;
        sorted
            .try_push_owned(heap.swap_remove_owned(0).ok_or_else(invalid)?)
            .map_err(|_| invalid())?;
        sift_down(&mut heap, 0, g, s)?;
    }
    heap.release_checked()?;
    sorted.as_mut_slice().reverse();
    check(g, s)?;
    Ok(sorted)
}
