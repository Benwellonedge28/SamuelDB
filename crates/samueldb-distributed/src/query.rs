//! Exact coherent cut coverage; no result merge.
use crate::{invalid, step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub scope: [u8; 16],
    pub descriptor: [u8; 32],
    pub participant: [u8; 16],
    pub epoch: u64,
    pub position: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    pub cut: Cut,
    pub authorized: bool,
    pub complete: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryCoverage {
    WholeCoverageCandidate,
    Incomplete,
    Gap,
}
pub fn query_coverage(
    scope: [u8; 16],
    descriptor: [u8; 32],
    expected: &[Cut],
    observed: &[Completion],
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<QueryCoverage> {
    step(g, s)?;
    if expected.is_empty() {
        return Err(invalid());
    }
    let mut prior = None;
    for c in expected {
        step(g, s)?;
        if c.scope != scope
            || c.descriptor != descriptor
            || prior.is_some_and(|p| p >= c.participant)
        {
            return Err(invalid());
        }
        prior = Some(c.participant);
    }
    prior = None;
    for c in observed {
        step(g, s)?;
        if prior.is_some_and(|p| p >= c.cut.participant) {
            return Err(invalid());
        }
        prior = Some(c.cut.participant);
    }
    let mut i = 0;
    let mut j = 0;
    let mut status = QueryCoverage::WholeCoverageCandidate;
    while i < expected.len() || j < observed.len() {
        step(g, s)?;
        match (expected.get(i), observed.get(j)) {
            (Some(e), Some(o)) => match e.participant.cmp(&o.cut.participant) {
                core::cmp::Ordering::Less => {
                    if status != QueryCoverage::Gap {
                        status = QueryCoverage::Incomplete;
                    }
                    i += 1;
                }
                core::cmp::Ordering::Greater => {
                    status = QueryCoverage::Gap;
                    j += 1;
                }
                core::cmp::Ordering::Equal => {
                    if e != &o.cut {
                        status = QueryCoverage::Gap;
                    } else if (!o.authorized || !o.complete) && status != QueryCoverage::Gap {
                        status = QueryCoverage::Incomplete;
                    }
                    i += 1;
                    j += 1;
                }
            },
            (Some(_), None) => {
                if status != QueryCoverage::Gap {
                    status = QueryCoverage::Incomplete;
                }
                i += 1;
            }
            (None, Some(_)) => {
                status = QueryCoverage::Gap;
                j += 1;
            }
            _ => break,
        }
    }
    step(g, s)?;
    Ok(status)
}
