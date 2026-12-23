//! Synthetic half-open physical ordinal coverage and placement eligibility.
use crate::{exhausted, extent, invalid, Context, Eligibility, Id, Scope};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
pub(crate) struct Extent {
    pub start: u64,
    pub end: u64,
}
#[derive(Clone, Copy)]
pub(crate) struct Placement {
    pub scope: Scope,
    pub extent: Extent,
    pub owner: Id,
    pub comparator: Id,
    pub residency: Option<bool>,
    pub durability: Option<bool>,
    pub peak: Option<u64>,
}
pub(crate) fn advise<'a>(
    c: &Context<'_, 'a>,
    old: Extent,
    comparator: Id,
    new: &[Placement],
    complete: bool,
    available: Option<u64>,
    g: &mut RequestGrant<'a>,
) -> Result<Eligibility> {
    c.advice(g)?;
    extent::<Placement>(new.len(), g)?;
    if old.start >= old.end || comparator == [0; 16] {
        return Err(invalid());
    }
    if !complete || new.is_empty() {
        c.advice(g)?;
        return Ok(Eligibility::Unknown);
    }
    let mut end = old.start;
    let mut peak = 0u128;
    let mut known = true;
    let mut eligible = true;
    for p in new {
        c.check(p.scope, g)?;
        if p.extent.start != end
            || p.extent.start >= p.extent.end
            || p.extent.end > old.end
            || p.comparator != comparator
            || p.owner == [0; 16]
        {
            return Err(invalid());
        }
        end = p.extent.end;
        match (p.residency, p.durability, p.peak) {
            (Some(r), Some(d), Some(v)) => {
                eligible &= r && d;
                peak = peak.checked_add(u128::from(v)).ok_or_else(exhausted)?;
            }
            _ => known = false,
        }
    }
    if end != old.end {
        return Err(invalid());
    }
    c.advice(g)?;
    Ok(match available {
        Some(v) if known => {
            if eligible && peak <= u128::from(v) {
                Eligibility::Eligible
            } else {
                Eligibility::Retain
            }
        }
        _ => Eligibility::Unknown,
    })
}
