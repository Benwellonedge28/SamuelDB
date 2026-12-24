//! Original prepared recovery only against exact home and decision fixture.
use crate::{
    apply_terminal, route, step, ApplyStatus, LocalState, Prepare, Route, RouteStatus,
    TerminalEvent,
};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub fn recover(
    prepared: Prepare,
    home: Option<Route>,
    terminal: Option<TerminalEvent>,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<ApplyStatus> {
    step(g, s)?;
    let Some(home) = home else {
        return Ok(ApplyStatus::Unresolved);
    };
    if route(prepared.operation, home, g, s)? != RouteStatus::Comparable {
        return Ok(ApplyStatus::Unresolved);
    }
    if terminal.is_some_and(|t| {
        t.operation.tx == prepared.operation.tx && t.operation != prepared.operation
    }) {
        return Ok(ApplyStatus::IntegrityFault);
    }
    apply_terminal(
        prepared.operation,
        prepared.participant,
        LocalState::Prepared(prepared),
        terminal,
        g,
        s,
    )
}
