//! Last-observed-value synthetic estimate, exact nearest-rank residual interval.
use crate::{
    exhausted, extent, invalid, sort_exact, units, unsupported, Context, Evidence, Ratio, Scope,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
pub(crate) struct Bucket {
    pub scope: Scope,
    pub value: Option<u64>,
    pub complete: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Forecast {
    pub point: u64,
    pub interval: Option<(i128, i128)>,
    pub cut: u64,
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn forecast<'a>(
    c: &Context<'_, 'a>,
    history: &[Bucket],
    start: u64,
    cut: u64,
    step: u64,
    horizon: u64,
    min_residuals: u64,
    lo: Ratio,
    hi: Ratio,
    g: &mut RequestGrant<'a>,
) -> Result<Evidence<Forecast>> {
    c.advice(g)?;
    extent::<Bucket>(history.len(), g)?;
    if step == 0
        || min_residuals == 0
        || start > cut
        || cut != c.scope().window
        || !lo.positive_probability()
        || !hi.positive_probability()
        || lo.cmp_exact(hi).is_gt()
    {
        return Err(invalid());
    }
    if horizon != step {
        return Err(unsupported());
    }
    let mut expected = start;
    let mut count = 0usize;
    let mut point = None;
    let mut reached = false;
    let mut future_seen = false;
    for b in history {
        c.check(c.scope(), g)?;
        if b.scope.window > cut {
            future_seen = true;
            continue; // Never consume the metric value of a post-cut bucket.
        }
        c.series(b.scope, g)?;
        if future_seen || reached || b.scope.window != expected || !b.complete || b.value.is_none()
        {
            c.advice(g)?;
            return Ok(Evidence::Unknown);
        }
        point = b.value;
        count = count.checked_add(1).ok_or_else(exhausted)?;
        if expected == cut {
            reached = true;
        } else {
            expected = expected.checked_add(step).ok_or_else(exhausted)?;
        }
    }
    if !reached {
        c.advice(g)?;
        return Ok(Evidence::Unknown);
    }
    let point = point.ok_or_else(invalid)?;
    let n = count.checked_sub(1).ok_or_else(invalid)?;
    if units(n)? < min_residuals {
        c.advice(g)?;
        return Ok(Evidence::Qualified(Forecast {
            point,
            interval: None,
            cut,
        }));
    }
    let mut residuals = g.try_retained_vector::<i128>(units(n)?)?;
    let result = (|| -> Result<(i128, i128)> {
        for pair in history[..count].windows(2) {
            c.check(c.scope(), g)?;
            let a = pair[0].value.ok_or_else(invalid)?;
            let b = pair[1].value.ok_or_else(invalid)?;
            residuals.try_push(i128::from(b) - i128::from(a))?;
        }
        sort_exact(residuals.as_mut_slice(), c, g)?;
        let values = residuals.as_slice();
        let l = i128::from(point)
            .checked_add(values[lo.rank(units(n)?)?])
            .ok_or_else(exhausted)?;
        let h = i128::from(point)
            .checked_add(values[hi.rank(units(n)?)?])
            .ok_or_else(exhausted)?;
        c.advice(g)?;
        Ok((l, h))
    })();
    let release = residuals.release_checked();
    let interval = result.and_then(|v| release.map(|()| v))?;
    c.advice(g)?;
    Ok(Evidence::Qualified(Forecast {
        point,
        interval: Some(interval),
        cut,
    }))
}
#[cfg(all(test, feature = "adaptive-local1"))]
#[path = "../../../tests/integration/forecast_explain_rebuild.rs"]
mod forecast_explain_rebuild;
