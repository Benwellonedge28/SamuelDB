use crate::{
    error::{eq, step},
    pool::return_fixture,
    Original, Outcome, Route,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PoolPhase {
    Idle,
    CheckedOut,
    Quarantined,
    Closed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExchangePhase {
    Prepared,
    HandedOff,
    Unresolved,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Exchange {
    pub generation: u64,
    pub id: u64,
    pub original: Original,
    pub phase: ExchangePhase,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observation {
    Refused,
    Lease(u64),
    Registered(u64),
    Exhausted,
    Accepted,
    NoDispatch,
    Outcome(Outcome),
    Returned,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Checkout {
        route: Route,
        generation: u64,
        session_epoch: u64,
    },
    Register {
        lease: u64,
        original: Original,
    },
    Handoff {
        generation: u64,
        id: u64,
    },
    Response {
        generation: u64,
        id: u64,
        outcome: Outcome,
    },
    Cancel {
        generation: u64,
        id: u64,
    },
    Disconnect {
        generation: u64,
    },
    Return {
        generation: u64,
        lease: u64,
        drained: bool,
    },
}
/// Immutable local state; only one symbolic slot in this fixture.
/// ```compile_fail
/// fn fake(s: &mut samueldb_client::Connection) { s.pending = None; }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Connection {
    route: Route,
    pub(crate) generation: u64,
    session_epoch: u64,
    next: Option<u64>,
    lease_counter: u64,
    pub(crate) phase: PoolPhase,
    pub(crate) pending: Option<Exchange>,
}
impl Connection {
    pub fn start(route: Route, generation: u64, session_epoch: u64, first_id: u64) -> Self {
        Self {
            route,
            generation,
            session_epoch,
            next: Some(first_id),
            lease_counter: 0,
            phase: PoolPhase::Idle,
            pending: None,
        }
    }
    pub fn phase(self) -> PoolPhase {
        self.phase
    }
    pub fn pending(self) -> Option<Exchange> {
        self.pending
    }
    pub fn next_id(self) -> Option<u64> {
        self.next
    }
    /// Explicit new generation candidate, leaving old unknown in returned
    /// external-resolution evidence, not reused by the replacement pool.
    pub fn reopen(
        self,
        generation: u64,
        session_epoch: u64,
        first_id: u64,
        g: &mut RequestGrant<'_>,
    ) -> Result<Option<(Self, Option<Original>)>> {
        step(g)?;
        if self.phase != PoolPhase::Closed || self.generation.checked_add(1) != Some(generation) {
            return Ok(None);
        }
        let unknown = self
            .pending
            .filter(|p| p.phase == ExchangePhase::Unresolved)
            .map(|p| p.original);
        step(g)?;
        Ok(Some((
            Self::start(self.route, generation, session_epoch, first_id),
            unknown,
        )))
    }
}
fn matches(
    p: Option<Exchange>,
    generation: u64,
    id: u64,
    g: &mut RequestGrant<'_>,
) -> Result<Option<Exchange>> {
    step(g)?;
    if let Some(p) = p {
        if eq(&p.generation, &generation, g)? && eq(&p.id, &id, g)? {
            return Ok(Some(p));
        }
    }
    Ok(None)
}
pub fn step_exchange(
    state: &Connection,
    event: Event,
    g: &mut RequestGrant<'_>,
) -> Result<(Connection, Observation)> {
    step(g)?;
    let mut next = *state;
    let o = match event {
        Event::Checkout {
            route,
            generation,
            session_epoch,
        } => {
            if eq(&state.phase, &PoolPhase::Idle, g)?
                && eq(&state.pending, &None, g)?
                && eq(&state.route, &route, g)?
                && eq(&state.generation, &generation, g)?
                && eq(&state.session_epoch, &session_epoch, g)?
            {
                step(g)?;
                if let Some(n) = state.lease_counter.checked_add(1) {
                    next.lease_counter = n;
                    next.phase = PoolPhase::CheckedOut;
                    Observation::Lease(n)
                } else {
                    Observation::Exhausted
                }
            } else {
                Observation::Refused
            }
        }
        Event::Register { lease, original } => {
            if eq(&state.phase, &PoolPhase::CheckedOut, g)?
                && eq(&state.lease_counter, &lease, g)?
                && eq(&state.pending, &None, g)?
                && eq(&state.route.scope, &original.scope, g)?
            {
                step(g)?;
                if let Some(id) = state.next {
                    next.pending = Some(Exchange {
                        generation: state.generation,
                        id,
                        original,
                        phase: ExchangePhase::Prepared,
                    });
                    next.next = id.checked_add(1);
                    Observation::Registered(id)
                } else {
                    Observation::Exhausted
                }
            } else {
                Observation::Refused
            }
        }
        Event::Handoff { generation, id } => {
            if let Some(mut p) = matches(state.pending, generation, id, g)? {
                if eq(&p.phase, &ExchangePhase::Prepared, g)?
                    && eq(&state.phase, &PoolPhase::CheckedOut, g)?
                {
                    p.phase = ExchangePhase::HandedOff;
                    next.pending = Some(p);
                    Observation::Accepted
                } else {
                    Observation::Refused
                }
            } else {
                Observation::Refused
            }
        }
        Event::Response {
            generation,
            id,
            outcome,
        } => {
            if let Some(mut p) = matches(state.pending, generation, id, g)? {
                if eq(&p.phase, &ExchangePhase::HandedOff, g)? {
                    match outcome {
                        Outcome::Known(_) => next.pending = None,
                        Outcome::Unknown => {
                            p.phase = ExchangePhase::Unresolved;
                            next.pending = Some(p)
                        }
                    }
                    Observation::Outcome(outcome)
                } else {
                    Observation::Refused
                }
            } else {
                Observation::Refused
            }
        }
        Event::Cancel { generation, id } => {
            if let Some(p) = matches(state.pending, generation, id, g)? {
                if eq(&p.phase, &ExchangePhase::Prepared, g)? {
                    next.pending = None;
                    Observation::NoDispatch
                } else {
                    Observation::Refused
                }
            } else {
                Observation::Refused
            }
        }
        Event::Disconnect { generation } => {
            if !eq(&state.generation, &generation, g)? || eq(&state.phase, &PoolPhase::Closed, g)? {
                Observation::Refused
            } else {
                next.phase = PoolPhase::Closed;
                step(g)?;
                match state.pending {
                    Some(p) if p.phase == ExchangePhase::Prepared => {
                        next.pending = None;
                        Observation::NoDispatch
                    }
                    Some(mut p) => {
                        p.phase = ExchangePhase::Unresolved;
                        next.pending = Some(p);
                        Observation::Outcome(Outcome::Unknown)
                    }
                    None => Observation::Accepted,
                }
            }
        }
        Event::Return {
            generation,
            lease,
            drained,
        } => {
            if !eq(&state.generation, &generation, g)?
                || !eq(&state.lease_counter, &lease, g)?
                || eq(&state.phase, &PoolPhase::Closed, g)?
                || eq(&state.phase, &PoolPhase::Idle, g)?
            {
                Observation::Refused
            } else {
                next = return_fixture(*state, generation, drained, g)?;
                Observation::Returned
            }
        }
    };
    step(g)?;
    Ok((next, o))
}
