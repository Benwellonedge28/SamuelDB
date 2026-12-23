//! Original-home immutable hint comparison.
use crate::{step, Operation};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub scope: [u8; 16],
    pub home: [u8; 16],
    pub incarnation: u64,
    pub epoch: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteStatus {
    Comparable,
    Unresolved,
}
pub fn route(
    operation: Operation,
    hint: Route,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<RouteStatus> {
    step(g, s)?;
    let matched = operation.scope == hint.scope
        && operation.home == hint.home
        && operation.home_incarnation == hint.incarnation
        && operation.epoch == hint.epoch;
    step(g, s)?;
    Ok(if matched {
        RouteStatus::Comparable
    } else {
        RouteStatus::Unresolved
    })
}
