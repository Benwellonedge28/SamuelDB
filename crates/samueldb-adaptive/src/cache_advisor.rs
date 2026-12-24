//! Exact complete scoped recency distance and read-only resize eligibility.
use crate::{exhausted, invalid, units, Context, Eligibility, Evidence, Id, Ratio, Scope};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[derive(Clone, Copy)]
pub(crate) struct Touch {
    pub scope: Scope,
    pub id: Id,
}
pub(crate) struct Locality<'a> {
    pub unknown: u64,
    pub counts: ChargedBuffer<'a, Vec<u64>>,
}
impl Locality<'_> {
    pub(crate) fn release_checked(self) -> Result<()> {
        self.counts.release_checked()
    }
}
pub(crate) fn locality<'a>(
    c: &Context<'_, 'a>,
    trace: &[Touch],
    bounds: &[u64],
    complete: bool,
    g: &mut RequestGrant<'a>,
) -> Result<Evidence<Locality<'a>>> {
    c.advice(g)?;
    crate::input_total(
        &[
            crate::input_bytes::<Touch>(trace.len())?,
            crate::input_bytes::<u64>(bounds.len())?,
        ],
        g,
    )?;
    if !complete {
        c.advice(g)?;
        return Ok(Evidence::Unknown);
    }
    for pair in bounds.windows(2) {
        c.check(c.scope(), g)?;
        if pair[0] >= pair[1] {
            return Err(invalid());
        }
    }
    let n = units(bounds.len())?.checked_add(1).ok_or_else(exhausted)?;
    let mut recency = g.try_retained_vector::<Id>(units(trace.len())?)?;
    let mut counts = match g.try_retained_vector::<u64>(n) {
        Ok(v) => v,
        Err(e) => {
            recency.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| -> Result<u64> {
        for _ in 0..n {
            c.check(c.scope(), g)?;
            counts.try_push(0)?;
        }
        let mut unknown = 0u64;
        for t in trace {
            c.check(t.scope, g)?;
            if t.id == [0; 16] {
                return Err(invalid());
            }
            let mut found = None;
            for (i, id) in recency.as_slice().iter().enumerate() {
                c.check(t.scope, g)?;
                if *id == t.id {
                    found = Some(i);
                    break;
                }
            }
            let index = if let Some(i) = found {
                let dist = units(i)?;
                let mut bucket = 0;
                while bucket < bounds.len() {
                    c.check(t.scope, g)?;
                    if dist <= bounds[bucket] {
                        break;
                    }
                    bucket += 1;
                }
                counts.as_mut_slice()[bucket] = counts.as_slice()[bucket]
                    .checked_add(1)
                    .ok_or_else(exhausted)?;
                i
            } else {
                unknown = unknown.checked_add(1).ok_or_else(exhausted)?;
                let i = recency.as_slice().len();
                recency.try_push(t.id)?;
                i
            };
            g.consume_work(units(index)?)?;
            c.check(t.scope, g)?;
            recency.as_mut_slice()[..=index].rotate_right(1);
        }
        c.advice(g)?;
        Ok(unknown)
    })();
    let done = recency.release_checked();
    match result.and_then(|i| done.map(|()| i)) {
        Ok(unknown) => {
            if let Err(e) = c.advice(g) {
                counts.release_checked()?;
                return Err(e);
            }
            Ok(Evidence::Qualified(Locality { unknown, counts }))
        }
        Err(e) => {
            counts.release_checked()?;
            Err(e)
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Cohort {
    pub scope: Scope,
    pub complete: bool,
    pub hits: u64,
    pub misses: u64,
    pub bypass: u64,
}
#[derive(Clone, Copy)]
pub(crate) struct Resize {
    pub scope: Scope,
    pub pinned: Option<u64>,
    pub target: Option<u64>,
    pub peak: Option<u64>,
    pub available: Option<u64>,
}
pub(crate) fn resize<'a>(
    c: &Context<'_, 'a>,
    base: Cohort,
    candidate: Cohort,
    plan: Resize,
    g: &mut RequestGrant<'a>,
) -> Result<Eligibility> {
    c.advice(g)?;
    c.check(base.scope, g)?;
    c.check(candidate.scope, g)?;
    c.check(plan.scope, g)?;
    if !base.complete || !candidate.complete {
        c.advice(g)?;
        return Ok(Eligibility::Unknown);
    }
    let (Some(pinned), Some(target), Some(peak), Some(available)) =
        (plan.pinned, plan.target, plan.peak, plan.available)
    else {
        c.advice(g)?;
        return Ok(Eligibility::Unknown);
    };
    let b = base.hits.checked_add(base.misses).ok_or_else(exhausted)?;
    let d = candidate
        .hits
        .checked_add(candidate.misses)
        .ok_or_else(exhausted)?;
    if b == 0 || d == 0 {
        c.advice(g)?;
        return Ok(Eligibility::Unknown);
    }
    let benefit = Ratio::new(candidate.hits, d)?
        .cmp_exact(Ratio::new(base.hits, b)?)
        .is_gt();
    c.advice(g)?;
    Ok(if benefit && target >= pinned && peak <= available {
        Eligibility::Eligible
    } else {
        Eligibility::Retain
    })
}
