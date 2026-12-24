//! Exact independent synthetic coordinator terminal marker; no quorum.
use crate::{step, Enrolled, Operation, Prepare, PrepareStatus};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Commit,
    Abort,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Authority {
    pub home: [u8; 16],
    pub incarnation: u64,
    pub term: u64,
    pub config: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalEvent {
    pub operation: Operation,
    pub decision: Decision,
    pub authority: Authority,
    pub committed_log_marker: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionStatus {
    Unresolved,
    Existing,
    IntegrityFault,
    Observed(TerminalEvent),
}
#[allow(clippy::too_many_arguments)]
pub fn decide(
    enrolled: &Enrolled<'_>,
    receipts: &[Prepare],
    authorized: bool,
    validated: bool,
    authority: Authority,
    prior: Option<TerminalEvent>,
    event: TerminalEvent,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<DecisionStatus> {
    step(g, s)?;
    if event.operation != enrolled.operation
        || event.authority != authority
        || authority.home != enrolled.operation.home
        || authority.incarnation != enrolled.operation.home_incarnation
        || !event.committed_log_marker
    {
        return Ok(DecisionStatus::Unresolved);
    }
    if let Some(old) = prior {
        step(g, s)?;
        return Ok(if old != event {
            DecisionStatus::IntegrityFault
        } else {
            DecisionStatus::Existing
        });
    }
    if event.decision == Decision::Commit
        && enrolled.prepare_status(receipts, authorized, validated, g, s)?
            != PrepareStatus::CommitCandidate
    {
        return Ok(DecisionStatus::Unresolved);
    }
    step(g, s)?;
    Ok(DecisionStatus::Observed(event))
}
