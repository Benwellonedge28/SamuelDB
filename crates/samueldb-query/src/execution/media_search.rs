//! Exact complete synthetic text/vector lanes and reciprocal-rank fusion.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::vector::{compatible, squared_l2, Vector};
use samueldb_numeric::{integer_add, integer_cmp, rational_cmp, BigInt, BigRational};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::Value;
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Pair {
    pub asset: [u8; 16],
    pub revision: [u8; 16],
}
pub enum Slot<T> {
    Absent,
    Ineligible,
    Eligible(T),
    Corrupt,
}
pub struct Candidate<'v, 'a> {
    pub pair: Pair,
    pub text: Slot<&'v [&'v str]>,
    pub vector: Slot<&'v Vector<'v, 'a>>,
}
pub struct Lanes<'v, 'a> {
    pub terms: Option<&'v [&'v str]>,
    pub vector: Option<&'v Vector<'v, 'a>>,
    pub text_allowed: bool,
    pub vector_allowed: bool,
    pub rank_allowed: bool,
}
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn check(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
fn score_text(
    terms: &[&str],
    segments: &[&str],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<usize> {
    let mut count = 0usize;
    for term in terms {
        let mut present = false;
        for segment in segments {
            check(g, c)?;
            for bytes in segment.as_bytes().windows(term.len()) {
                check(g, c)?;
                g.consume_work(u64::try_from(term.len()).map_err(|_| invalid())?)?;
                if bytes == term.as_bytes() {
                    present = true;
                    break;
                }
            }
            if present {
                break;
            }
        }
        if present {
            count = count.checked_add(1).ok_or_else(invalid)?
        }
    }
    Ok(count)
}
fn reciprocal<'a>(rank: usize, g: &mut RequestGrant<'a>) -> Result<BigRational<'a>> {
    let r = BigInt::from_u64(u64::try_from(rank).map_err(|_| invalid())?, g)?;
    let sixty = BigInt::from_u64(60, g)?;
    let denominator = integer_add(&r, &sixty, g)?;
    let one = BigInt::from_u64(1, g)?;
    let result = BigRational::new(&one, &denominator, g)?;
    r.release_checked()?;
    sixty.release_checked()?;
    denominator.release_checked()?;
    one.release_checked()?;
    Ok(result)
}
#[allow(clippy::too_many_arguments)]
pub fn search<'a>(
    lanes: Lanes<'_, 'a>,
    rows: &[Candidate<'_, 'a>],
    expected: &[Pair],
    top: usize,
    zero: &Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<Pair>>> {
    check(g, c)?;
    if !lanes.rank_allowed
        || (lanes.terms.is_none() && lanes.vector.is_none())
        || lanes.terms.is_some() && !lanes.text_allowed
        || lanes.vector.is_some() && !lanes.vector_allowed
        || rows.len() != expected.len()
    {
        return Err(invalid());
    }
    if let Some(terms) = lanes.terms {
        if terms.is_empty() {
            return Err(invalid());
        }
        for (i, t) in terms.iter().enumerate() {
            check(g, c)?;
            if t.is_empty() {
                return Err(invalid());
            }
            for p in &terms[..i] {
                check(g, c)?;
                g.consume_work(u64::try_from(t.len().min(p.len())).map_err(|_| invalid())?)?;
                if p == t {
                    return Err(invalid());
                }
            }
        }
    }
    if let Some(target) = lanes.vector {
        compatible(&target.space(), &target.space(), g, c)?;
        if !matches!(zero,Value::Integer(n) if n.is_zero()) || !zero.same_ledger(g) {
            return Err(invalid());
        }
    }
    let capacity = u64::try_from(rows.len()).map_err(|_| invalid())?;
    let mut text = g.try_retained_vector(capacity)?;
    let mut vector: ChargedBuffer<'a, Vec<(Pair, BigInt<'a>)>> = g.try_retained_vector(capacity)?;
    for (i, r) in rows.iter().enumerate() {
        check(g, c)?;
        if r.pair != expected[i] || r.pair.asset == [0; 16] || r.pair.revision == [0; 16] {
            return Err(invalid());
        }
        for p in &rows[..i] {
            check(g, c)?;
            if p.pair == r.pair {
                return Err(invalid());
            }
        }
        if let Some(terms) = lanes.terms {
            match r.text {
                Slot::Eligible(seg) => {
                    for part in seg {
                        check(g, c)?;
                        g.check_input_bytes(u64::try_from(part.len()).map_err(|_| invalid())?)?;
                    }
                    if top > 0 {
                        let count = score_text(terms, seg, g, c)?;
                        if count > 0 {
                            text.try_push((r.pair, count))?;
                            let mut j = text.as_slice().len() - 1;
                            while j > 0 {
                                check(g, c)?;
                                let a = text.as_slice()[j - 1];
                                let b = text.as_slice()[j];
                                if a.1 > b.1 || a.1 == b.1 && a.0 < b.0 {
                                    break;
                                }
                                text.as_mut_slice().swap(j - 1, j);
                                j -= 1;
                            }
                        }
                    }
                }
                Slot::Corrupt => return Err(invalid()),
                _ => {}
            }
        }
        if let Some(target) = lanes.vector {
            match r.vector {
                Slot::Eligible(v) => {
                    compatible(&target.space(), &v.space(), g, c)?;
                    if top > 0 {
                        let Value::Integer(score) = squared_l2(target, v, zero, g, c)? else {
                            return Err(invalid());
                        };
                        vector
                            .try_push_owned((r.pair, score))
                            .map_err(|_| invalid())?;
                        let mut j = vector.as_slice().len() - 1;
                        while j > 0 {
                            check(g, c)?;
                            let a = &vector.as_slice()[j - 1];
                            let b = &vector.as_slice()[j];
                            let order = integer_cmp(&a.1, &b.1, g)?;
                            if order.is_lt() || order.is_eq() && a.0 < b.0 {
                                break;
                            }
                            vector.as_mut_slice().swap(j - 1, j);
                            j -= 1;
                        }
                    }
                }
                Slot::Corrupt => return Err(invalid()),
                _ => {}
            }
        }
    }
    let mut out =
        g.try_retained_vector(u64::try_from(top.min(rows.len())).map_err(|_| invalid())?)?;
    match (lanes.terms, lanes.vector) {
        (Some(_), None) => {
            for (p, _) in text.as_slice().iter().take(top) {
                check(g, c)?;
                out.try_push(*p)?
            }
        }
        (None, Some(_)) => {
            for (p, _) in vector.as_slice().iter().take(top) {
                check(g, c)?;
                out.try_push(*p)?
            }
        }
        (Some(_), Some(_)) => {
            let mut fused = g.try_retained_vector(capacity)?;
            for r in rows {
                check(g, c)?;
                let mut tr = None;
                let mut vr = None;
                for (i, (p, _)) in text.as_slice().iter().enumerate() {
                    check(g, c)?;
                    if *p == r.pair {
                        tr = Some(i + 1);
                        break;
                    }
                }
                for (i, (p, _)) in vector.as_slice().iter().enumerate() {
                    check(g, c)?;
                    if *p == r.pair {
                        vr = Some(i + 1);
                        break;
                    }
                }
                let rank = match (tr, vr) {
                    (None, None) => continue,
                    (Some(i), None) | (None, Some(i)) => reciprocal(i, g)?,
                    (Some(i), Some(j)) => {
                        let a = reciprocal(i, g)?;
                        let b = reciprocal(j, g)?;
                        let s = a.add(&b, g)?;
                        a.release_checked()?;
                        b.release_checked()?;
                        s
                    }
                };
                fused
                    .try_push_owned((r.pair, rank))
                    .map_err(|_| invalid())?;
                let mut i = fused.as_slice().len() - 1;
                while i > 0 {
                    check(g, c)?;
                    let a = &fused.as_slice()[i - 1];
                    let b = &fused.as_slice()[i];
                    let ord = rational_cmp(&a.1, &b.1, g)?;
                    if ord.is_gt() || ord.is_eq() && a.0 < b.0 {
                        break;
                    }
                    fused.as_mut_slice().swap(i - 1, i);
                    i -= 1;
                }
            }
            for (p, _) in fused.as_slice().iter().take(top) {
                check(g, c)?;
                out.try_push(*p)?
            }
            while let Some((_, r)) = fused.swap_remove_owned(0) {
                r.release_checked()?
            }
            fused.release_checked()?;
        }
        (None, None) => return Err(invalid()),
    }
    text.release_checked()?;
    while let Some((_, score)) = vector.swap_remove_owned(0) {
        score.release_checked()?
    }
    vector.release_checked()?;
    check(g, c)?;
    Ok(out)
}
#[cfg(test)]
#[path = "../../../../tests/integration/media_search.rs"]
mod approved_test;
