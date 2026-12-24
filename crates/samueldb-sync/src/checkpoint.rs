//! Exact contiguous accepted local checkpoint candidate, no writes.
use crate::{step, Group, Scope};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub scope: Scope,
    pub sequence: u64,
    pub earlier_complete: bool,
}
pub(crate) fn advance(
    group: &Group<'_>,
    checkpoint: Checkpoint,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Option<u64>> {
    step(g, s)?;
    Ok((checkpoint.scope == group.key.scope
        && checkpoint.earlier_complete
        && checkpoint.sequence.checked_add(1) == Some(group.first()))
    .then_some(group.last()))
}
