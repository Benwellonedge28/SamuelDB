//! Advisory next action, never contact or submit.
use crate::{step, GroupKey, State};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    SubmitCandidate(GroupKey),
    ResolveOriginal(GroupKey),
    Terminal,
    Refused,
}
pub fn next_action(
    original: GroupKey,
    state: State,
    current_scope: GroupKey,
    authorized: bool,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Next> {
    step(g, s)?;
    let result = match state {
        State::Provisional if original == current_scope && authorized => {
            Next::SubmitCandidate(original)
        }
        State::Provisional => Next::Refused,
        State::Submitted | State::Unknown => Next::ResolveOriginal(original),
        State::Terminal(_) => Next::Terminal,
    };
    step(g, s)?;
    Ok(result)
}
