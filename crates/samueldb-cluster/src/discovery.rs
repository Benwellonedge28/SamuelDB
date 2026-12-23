//! Candidate discovery comparison only, no lookup or authentication.
use crate::{step, HealthFact};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Observer,
    Learner,
    Voter,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub id: [u8; 16],
    pub incarnation: u64,
    pub endpoint: [u8; 16],
    pub epoch: u64,
    pub authenticated_fixture: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub identity: Identity,
    pub group: [u8; 16],
    pub object: [u8; 16],
    pub policy_generation: u64,
    pub region: [u8; 16],
    pub domain: [u8; 16],
    pub class: [u8; 32],
    pub key_domain: [u8; 32],
    pub role: Role,
    pub capable: bool,
    pub authorized: bool,
    pub health: HealthFact,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discovery {
    Same,
    Replacement,
    NotComparable,
}
pub fn compare_discovery(
    expected: Identity,
    observed: Identity,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<Discovery> {
    step(g, stop)?;
    let state = if !expected.authenticated_fixture
        || !observed.authenticated_fixture
        || expected.epoch != observed.epoch
    {
        Discovery::NotComparable
    } else if expected.endpoint == observed.endpoint
        && (expected.id != observed.id || expected.incarnation != observed.incarnation)
    {
        Discovery::Replacement
    } else if expected == observed {
        Discovery::Same
    } else {
        Discovery::NotComparable
    };
    step(g, stop)?;
    Ok(state)
}
