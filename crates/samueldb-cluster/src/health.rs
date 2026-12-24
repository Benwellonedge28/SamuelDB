//! Synthetic supplied timing only; invalid/expired observations are unknown.
use crate::step;
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    Healthy,
    Unhealthy,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HealthFact {
    pub incarnation: u64,
    pub epoch: u64,
    pub observed: u64,
    pub expiry: u64,
    pub state: Health,
}
pub fn classify_health(
    incarnation: u64,
    epoch: u64,
    now: u64,
    fact: HealthFact,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<Health> {
    for _ in 0..4 {
        step(g, stop)?;
    }
    let state = if fact.incarnation != incarnation
        || fact.epoch != epoch
        || fact.observed > now
        || now >= fact.expiry
    {
        Health::Unknown
    } else {
        fact.state
    };
    step(g, stop)?;
    Ok(state)
}
