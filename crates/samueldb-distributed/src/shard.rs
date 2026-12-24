//! Inert exact current owner predicate only.
use crate::step;
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriterFact {
    pub group: [u8; 16],
    pub epoch: u64,
    pub current_fence: bool,
    pub stage_only: bool,
}
pub fn writer_candidate(
    expected_group: [u8; 16],
    epoch: u64,
    fact: WriterFact,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<bool> {
    step(g, s)?;
    let value = fact.group == expected_group
        && fact.epoch == epoch
        && fact.current_fence
        && !fact.stage_only;
    step(g, s)?;
    Ok(value)
}
