//! Distinct local prepared, global terminal and all-application fixture facts.
use crate::{invalid, step, Decision, Enrolled, Operation, Participant, Prepare, TerminalEvent};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalState {
    Unseen,
    Prepared(Prepare),
    Applied(Participant, TerminalEvent),
    Aborted(Participant, TerminalEvent),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // Fixed stack fixture; no heap allowed.
pub enum ApplyStatus {
    Existing,
    Unresolved,
    IntegrityFault,
    Observed(LocalState),
}
pub fn apply_terminal(
    original: Operation,
    participant: Participant,
    local: LocalState,
    terminal: Option<TerminalEvent>,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<ApplyStatus> {
    step(g, s)?;
    let Some(t) = terminal else {
        return Ok(ApplyStatus::Unresolved);
    };
    if t.operation != original
        || !t.committed_log_marker
        || t.authority.home != original.home
        || t.authority.incarnation != original.home_incarnation
    {
        return Ok(ApplyStatus::Unresolved);
    }
    let result = match local {
        LocalState::Applied(p, old) | LocalState::Aborted(p, old) => {
            if p == participant && old == t {
                ApplyStatus::Existing
            } else {
                ApplyStatus::IntegrityFault
            }
        }
        LocalState::Prepared(p)
            if p.operation == original && p.participant == participant && p.durable_marker =>
        {
            ApplyStatus::Observed(if t.decision == Decision::Commit {
                LocalState::Applied(participant, t)
            } else {
                LocalState::Aborted(participant, t)
            })
        }
        LocalState::Unseen if t.decision == Decision::Abort => {
            ApplyStatus::Observed(LocalState::Aborted(participant, t))
        }
        _ => ApplyStatus::IntegrityFault,
    };
    step(g, s)?;
    Ok(result)
}
pub fn delayed_prepare(
    local: LocalState,
    prepare: Prepare,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<ApplyStatus> {
    step(g, s)?;
    let result = match local {
        LocalState::Aborted(participant, t)
            if participant == prepare.participant && t.operation == prepare.operation =>
        {
            ApplyStatus::Existing
        }
        LocalState::Unseen if prepare.durable_marker => {
            ApplyStatus::Observed(LocalState::Prepared(prepare))
        }
        LocalState::Prepared(p) if p == prepare => ApplyStatus::Existing,
        _ => ApplyStatus::IntegrityFault,
    };
    step(g, s)?;
    Ok(result)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Application {
    pub participant: Participant,
    pub terminal: TerminalEvent,
    pub applied_marker: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApplicationCoverage {
    pub decision: Decision,
    pub applied: u64,
    pub complete: bool,
}
pub fn application_coverage(
    enrolled: &Enrolled<'_>,
    terminal: TerminalEvent,
    observed: &[Application],
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<ApplicationCoverage> {
    step(g, s)?;
    if terminal.operation != enrolled.operation
        || !terminal.committed_log_marker
        || terminal.authority.home != enrolled.operation.home
        || terminal.authority.incarnation != enrolled.operation.home_incarnation
    {
        return Err(invalid());
    }
    let mut prev = None;
    let mut applied = 0u64;
    let mut i = 0;
    for a in observed {
        step(g, s)?;
        if prev.is_some_and(|p| p >= a.participant.id) {
            return Err(invalid());
        }
        prev = Some(a.participant.id);
        while enrolled
            .members
            .get(i)
            .is_some_and(|p| p.id < a.participant.id)
        {
            step(g, s)?;
            i += 1;
        }
        if enrolled.members.get(i) != Some(&a.participant) || a.terminal != terminal {
            return Err(invalid());
        }
        if a.applied_marker {
            applied = applied.checked_add(1).ok_or_else(invalid)?;
        }
        i += 1;
    }
    step(g, s)?;
    Ok(ApplicationCoverage {
        decision: terminal.decision,
        applied,
        complete: usize::try_from(applied).ok() == Some(enrolled.members.len()),
    })
}
