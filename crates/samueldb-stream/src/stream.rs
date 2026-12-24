//! Immutable fixture state and exactly one metered transition.
use crate::{
    delivery::{Batch, Receipt},
    publisher, subscriber,
};
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub store: [u8; 16],
    pub source: [u8; 16],
    pub subscription: [u8; 16],
    pub process: u64,
    pub policy_epoch: u64,
    pub definition: [u8; 32],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub scope: Scope,
    pub lease: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Credits {
    pub bytes: u64,
    pub batches: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Close,
    Cancel,
    Revoke,
    Gap,
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub(crate) binding: Binding,
    pub(crate) caps: Credits,
    pub(crate) credits: Credits,
    pub(crate) terminal: Option<Reason>,
    pub(crate) frontier: u64,
    pub(crate) last: Option<Receipt>,
    pub(crate) outstanding: Option<Receipt>,
    pub(crate) serial: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Grant { binding: Binding, credit: Credits },
    Deliver(Batch),
    Ack(Receipt),
    Terminate { binding: Binding, reason: Reason },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Granted,
    Delivered(Receipt),
    Acknowledged,
    Existing,
    Closed {
        release: Option<Receipt>,
        reason: Reason,
    },
    Pause,
    Refused,
    Gap,
    Exhausted,
    Resumed,
}
pub(crate) fn meter(g: &mut RequestGrant<'_>, stop: &AtomicBool) -> Result<()> {
    if stop.load(Ordering::Acquire) {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    g.consume_work(1)
}
impl State {
    pub fn new(
        binding: Binding,
        caps: Credits,
        frontier: u64,
        g: &mut RequestGrant<'_>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        meter(g, stop)?;
        if binding.lease == 0 {
            return Err(G1vError::refusal(
                ErrorCode::InvalidValue,
                OperationPhase::Validation,
            ));
        }
        Ok(Self {
            binding,
            caps,
            credits: Credits {
                bytes: 0,
                batches: 0,
            },
            terminal: None,
            frontier,
            last: None,
            outstanding: None,
            serial: 0,
        })
    }
    pub const fn binding(self) -> Binding {
        self.binding
    }
    pub const fn credits(self) -> Credits {
        self.credits
    }
    pub const fn outstanding(self) -> Option<Receipt> {
        self.outstanding
    }
    pub const fn terminal(self) -> Option<Reason> {
        self.terminal
    }
}
pub fn step(
    old: State,
    event: Event,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<(State, Status)> {
    meter(g, stop)?;
    if old.terminal.is_some() {
        return Ok((old, Status::Refused));
    }
    let result = match event {
        Event::Grant { binding, credit } => subscriber::grant(old, binding, credit, g, stop)?,
        Event::Deliver(batch) => publisher::deliver(old, batch, g, stop)?,
        Event::Ack(receipt) => subscriber::ack(old, receipt, g, stop)?,
        Event::Terminate { binding, reason } => {
            meter(g, stop)?;
            if binding != old.binding {
                (old, Status::Refused)
            } else {
                (
                    State {
                        terminal: Some(reason),
                        outstanding: None,
                        ..old
                    },
                    Status::Closed {
                        release: old.outstanding,
                        reason,
                    },
                )
            }
        }
    };
    meter(g, stop)?;
    Ok(result)
}
