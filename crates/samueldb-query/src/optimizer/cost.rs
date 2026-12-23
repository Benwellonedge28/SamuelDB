//! Exact nonnegative BigInt abstract work-unit estimates only.
use super::{denied, invalid, step, Cohort};
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_numeric::{integer_cmp, BigInt, Sign};
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
pub struct Cost<'v, 'a> {
    pub model: [u8; 16],
    pub version: u64,
    pub cohort: Cohort,
    pub work: Option<&'v BigInt<'a>>,
}
pub fn compare_cost<'a>(
    a: Cost<'_, 'a>,
    b: Cost<'_, 'a>,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Option<Ordering>> {
    step(g, s)?;
    for c in [a, b] {
        if let Some(v) = c.work {
            if !v.same_ledger(g) {
                return Err(denied());
            }
            if v.sign() == Sign::Negative {
                return Err(invalid());
            }
        }
    }
    if a.model != b.model || a.version != b.version || a.cohort != b.cohort {
        return Ok(None);
    }
    let (Some(x), Some(y)) = (a.work, b.work) else {
        return Ok(None);
    };
    let result = integer_cmp(x, y, g)?;
    step(g, s)?;
    Ok(Some(result))
}
