//! Conservative scoped min floor across fixture leases and independent pins.
use crate::{step, AtomicBool, RequestGrant, Result, Scope};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PinOwner {
    Cdc,
    Backup,
    Recovery,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pin {
    pub identity: u64,
    pub scope: Scope,
    pub owner: PinOwner,
    pub floor: u64,
    pub expiration: Option<u64>,
    pub retired_proof: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetentionOutcome {
    Floor(u64),
    NoPins,
    Refused,
}
pub fn retention_floor(
    expected: Scope,
    pins: &[Pin],
    previous_tick: u64,
    tick: u64,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<RetentionOutcome> {
    step(g, c, 1)?;
    if tick < previous_tick {
        return Ok(RetentionOutcome::Refused);
    }
    let mut last = 0;
    let mut floor = None::<u64>;
    for p in pins {
        step(g, c, 5)?;
        if p.scope != expected || p.identity == 0 || p.identity <= last {
            return Ok(RetentionOutcome::Refused);
        }
        last = p.identity;
        if p.retired_proof || p.owner == PinOwner::Cdc && p.expiration.is_some_and(|x| tick >= x) {
            continue;
        }
        floor = Some(floor.map_or(p.floor, |old| old.min(p.floor)));
    }
    step(g, c, 1)?;
    Ok(floor.map_or(RetentionOutcome::NoPins, RetentionOutcome::Floor))
}
pub fn replacement_eligible(
    expected: Scope,
    old: Pin,
    new: Pin,
    admitted: bool,
    tick: u64,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<bool> {
    step(g, c, 8)?;
    Ok(admitted
        && old.scope == expected
        && new.scope == expected
        && old.owner == PinOwner::Cdc
        && new.owner == PinOwner::Cdc
        && old.identity != 0
        && old.identity != new.identity
        && new.identity != 0
        && !new.retired_proof
        && new.expiration.is_none_or(|x| tick < x))
}
