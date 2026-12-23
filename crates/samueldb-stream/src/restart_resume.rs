//! Explicit fresh same-process lease, exact retained frontier, no durable restart.
use crate::{stream::meter, Binding, Credits, State, Status};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub fn resume(
    old: State,
    next: Binding,
    coverage: bool,
    history_known: bool,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<(State, Status)> {
    meter(g, s)?;
    if old.binding.scope != next.scope || next.lease <= old.binding.lease || old.terminal.is_none()
    {
        return Ok((old, Status::Refused));
    }
    if !coverage || !history_known {
        return Ok((old, Status::Gap));
    }
    meter(g, s)?;
    Ok((
        State {
            binding: next,
            credits: Credits {
                bytes: 0,
                batches: 0,
            },
            terminal: None,
            last: None,
            outstanding: None,
            ..old
        },
        Status::Resumed,
    ))
}
#[cfg(test)]
#[path = "../../../tests/integration/subscription_restart.rs"]
mod subscription_restart;
