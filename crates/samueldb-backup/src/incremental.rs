//! Complete contiguous original predecessor fixture interval, no H1 artifact.
use crate::{invalid, n, push, step, unavailable, AtomicBool, ChargedBuffer, RequestGrant, Result};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IncrementalContext {
    pub predecessor: [u8; 16],
    pub scope: [u8; 16],
    pub terminal: u64,
    pub final_position: u64,
    pub admitted: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RangeObservation {
    pub predecessor: [u8; 16],
    pub scope: [u8; 16],
    pub lo: u64,
    pub hi: u64,
    pub evidence: [u8; 16],
    pub retained: bool,
}
pub struct IncrementalPlan<'a> {
    context: IncrementalContext,
    ranges: ChargedBuffer<'a, Vec<RangeObservation>>,
}
impl IncrementalPlan<'_> {
    pub fn context(&self) -> IncrementalContext {
        self.context
    }
    pub fn ranges(&self) -> &[RangeObservation] {
        self.ranges.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.ranges.release_checked()
    }
}
pub fn plan_incremental<'a>(
    expected: IncrementalContext,
    observed: IncrementalContext,
    ranges: &[RangeObservation],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<IncrementalPlan<'a>> {
    step(g, c, 1)?;
    if expected != observed
        || !expected.admitted
        || expected.predecessor == [0; 16]
        || expected.scope == [0; 16]
    {
        return Err(unavailable());
    }
    if expected.terminal > expected.final_position {
        return Err(invalid());
    }
    let mut out = g.try_retained_vector(n(ranges.len())?)?;
    let result = (|| {
        let mut prior = expected.terminal;
        for &r in ranges {
            step(g, c, 1)?;
            if r.predecessor != expected.predecessor
                || r.scope != expected.scope
                || !r.retained
                || r.evidence == [0; 16]
                || r.lo != prior.checked_add(1).ok_or_else(invalid)?
                || r.hi < r.lo
                || r.hi > expected.final_position
            {
                return Err(unavailable());
            }
            prior = r.hi;
            push(&mut out, r)?;
        }
        step(g, c, 1)?;
        if prior != expected.final_position {
            return Err(unavailable());
        }
        Ok(())
    })();
    if let Err(e) = result {
        out.release_checked()?;
        return Err(e);
    }
    Ok(IncrementalPlan {
        context: expected,
        ranges: out,
    })
}
