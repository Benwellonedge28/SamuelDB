//! Exact signed half-open map validation before range coverage.
use crate::{invalid, step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub id: [u8; 16],
    pub scope: [u8; 16],
    pub group: [u8; 16],
    pub generation: u64,
    pub lo: i64,
    pub hi: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    NotCovered,
    Rows { first: usize, end: usize },
}
pub fn cover(
    scope: [u8; 16],
    generation: u64,
    map: &[Range],
    lo: i64,
    hi: i64,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Coverage> {
    step(g, s)?;
    if lo >= hi {
        return Err(invalid());
    }
    let mut prior = None;
    let mut first = None;
    let mut end = None;
    for (i, r) in map.iter().enumerate() {
        step(g, s)?;
        if r.scope != scope
            || r.generation != generation
            || r.lo >= r.hi
            || prior.is_some_and(|p| p != r.lo)
        {
            return Err(invalid());
        }
        for p in &map[..i] {
            step(g, s)?;
            if p.id == r.id {
                return Err(invalid());
            }
        }
        prior = Some(r.hi);
        if r.lo <= lo && lo < r.hi {
            first = Some(i);
        }
        if r.lo < hi && hi <= r.hi {
            end = Some(i + 1);
        }
    }
    step(g, s)?;
    Ok(match (first, end) {
        (Some(first), Some(end)) if first < end => Coverage::Rows { first, end },
        _ => Coverage::NotCovered,
    })
}
