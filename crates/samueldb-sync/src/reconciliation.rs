//! Exact unchanged original membership and terminal decision scope.
use crate::{checkpoint, step, Checkpoint, Decision, Group, Operation, State, Terminal};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settlement {
    Incomplete,
    ConflictEvidence,
    Existing,
    Gap,
    Candidate {
        state: State,
        remove_entire_overlay: bool,
        checkpoint: Option<u64>,
    },
}
pub fn settle(
    group: &Group<'_>,
    state: State,
    observed: &[Operation],
    terminal: Terminal,
    checkpoint: Checkpoint,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Settlement> {
    step(g, s)?;
    if terminal.group != group.key {
        return Ok(Settlement::ConflictEvidence);
    }
    if !terminal.complete_owner_marker {
        return Ok(Settlement::Incomplete);
    }
    let mut mismatch = false;
    for (a, b) in group.members.iter().zip(observed) {
        step(g, s)?;
        mismatch |= a != b;
    }
    if mismatch || observed.len() > group.members.len() {
        return Ok(Settlement::ConflictEvidence);
    }
    if observed.len() != group.members.len() {
        return Ok(Settlement::Incomplete);
    }
    if let State::Terminal(prior) = state {
        return Ok(if prior == terminal {
            Settlement::Existing
        } else {
            Settlement::ConflictEvidence
        });
    }
    let checkpoint = if terminal.decision == Decision::Accepted {
        let Some(last) = checkpoint::advance(group, checkpoint, g, s)? else {
            return Ok(Settlement::Gap);
        };
        Some(last)
    } else {
        None
    };
    step(g, s)?;
    Ok(Settlement::Candidate {
        state: State::Terminal(terminal),
        remove_entire_overlay: checkpoint.is_some(),
        checkpoint,
    })
}
