//! Exact complete synthetic occurrence count; no live sampling.
use super::{count, denied, invalid, step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cohort {
    pub fixture: [u8; 16],
    pub descriptor_epoch: u64,
    pub scope: [u8; 16],
    pub units: [u8; 16],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation {
    pub cohort: Cohort,
    pub observed_count: u64,
}
pub fn observe_count(
    expected: Cohort,
    actual: Cohort,
    occurrences: &[[u8; 16]],
    complete: bool,
    allowed: bool,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Observation> {
    step(g, s)?;
    if expected != actual || !complete || !allowed {
        return Err(denied());
    }
    for (i, r) in occurrences.iter().enumerate() {
        step(g, s)?;
        for p in &occurrences[..i] {
            step(g, s)?;
            if p == r {
                return Err(invalid());
            }
        }
    }
    let observed_count = count(occurrences.len())?;
    step(g, s)?;
    Ok(Observation {
        cohort: actual,
        observed_count,
    })
}
