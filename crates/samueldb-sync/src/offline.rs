#[cfg(feature = "off1-settle0-reference")]
mod settlement {
    //! Original group-local scalar transfer and unknown dispositions.
    use crate::{step, GroupKey};
    use core::sync::atomic::AtomicBool;
    use samueldb_error::Result;
    use samueldb_resource::RequestGrant;
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Decision {
        Accepted,
        Rejected,
        Conflict,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Terminal {
        pub group: GroupKey,
        pub decision: Decision,
        pub identity: [u8; 32],
        pub complete_owner_marker: bool,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum State {
        Provisional,
        Submitted,
        Unknown,
        Terminal(Terminal),
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Transfer {
        Acknowledged,
        LostResult,
    }
    pub fn transfer(
        original: GroupKey,
        state: State,
        observed: GroupKey,
        event: Transfer,
        g: &mut RequestGrant<'_>,
        s: &AtomicBool,
    ) -> Result<State> {
        step(g, s)?;
        if original != observed {
            return Ok(state);
        }
        let result = match (state, event) {
            (State::Provisional, Transfer::Acknowledged) => State::Submitted,
            (State::Provisional | State::Submitted, Transfer::LostResult) => State::Unknown,
            _ => state,
        };
        step(g, s)?;
        Ok(result)
    }
}
#[cfg(feature = "off1-settle0-reference")]
pub use settlement::*;

// OFF1-EXPIRY0: isolated fixed-size fixture. No clock, signature, durable
// spend, access grant, actual write, destination authority or receipt.
#[cfg(feature = "off1-expiry0-reference")]
mod expiry {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Scope {
        pub tenant: [u8; 16],
        pub device: [u8; 16],
        pub grant: [u8; 16],
        pub incarnation: u64,
        pub epoch: u64,
        pub class: u8,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Operation {
        pub scope: Scope,
        pub key: [u8; 16],
        pub digest: [u8; 32],
    }
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Usage {
        pub operations: u64,
        pub bytes: u64,
        pub work: u64,
    }
    impl Usage {
        fn within(self, limit: Self) -> bool {
            self.operations <= limit.operations
                && self.bytes <= limit.bytes
                && self.work <= limit.work
        }
        fn add(self, bytes: u64, work: u64) -> Option<Self> {
            Some(Self {
                operations: self.operations.checked_add(1)?,
                bytes: self.bytes.checked_add(bytes)?,
                work: self.work.checked_add(work)?,
            })
        }
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Descriptor {
        pub scope: Scope,
        pub validity: (u64, u64),
        pub anchor: (u64, u64),
        pub continuity: [u8; 32],
        pub limits: Usage,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Observation {
        pub current_scope: Scope,
        pub current_authorization: bool,
        pub current_disclosure: bool,
        pub issuer_qualified_fixture: bool,
        pub continuity: [u8; 32],
        pub continuity_current: bool,
        pub spend_current: bool,
        pub anchor_current: bool,
        pub elapsed: (u64, u64),
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Prior {
        Absent,
        Unknown(Operation),
        Known(Operation, Usage),
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct SpendState {
        pub scope: Scope,
        pub usage: Usage,
        pub prior: Prior,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Candidate {
        original: SpendState,
        operation: Operation,
        after: Usage,
        interval: (u64, u64),
    }
    impl Candidate {
        pub fn after(self) -> Usage {
            self.after
        }
        pub fn interval(self) -> (u64, u64) {
            self.interval
        }
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    #[allow(clippy::large_enum_variant)] // Approved fixed-size by-value fixture; no heap allocation.
    pub enum Evaluation {
        Refused,
        Existing,
        Conflict,
        HoldOriginal,
        Candidate(Candidate),
    }
    pub fn evaluate(
        d: Descriptor,
        state: SpendState,
        obs: Observation,
        op: Operation,
        bytes: u64,
        work: u64,
    ) -> Evaluation {
        if d.scope != state.scope
            || d.scope != op.scope
            || d.scope != obs.current_scope
            || !obs.current_authorization
            || !obs.current_disclosure
        {
            return Evaluation::Refused;
        }
        match state.prior {
            Prior::Absent => {}
            Prior::Known(old, after) => {
                if old.scope != d.scope || after != state.usage {
                    return Evaluation::Refused;
                }
                if old.key == op.key {
                    return if old.digest == op.digest {
                        Evaluation::Existing
                    } else {
                        Evaluation::Conflict
                    };
                }
            }
            Prior::Unknown(old) => {
                if old.scope != d.scope {
                    return Evaluation::Refused;
                }
                return if old.key == op.key && old.digest != op.digest {
                    Evaluation::Conflict
                } else {
                    Evaluation::HoldOriginal
                };
            }
        }
        if !obs.issuer_qualified_fixture
            || !obs.continuity_current
            || !obs.spend_current
            || !obs.anchor_current
            || d.continuity != obs.continuity
            || !state.usage.within(d.limits)
            || d.validity.0 >= d.validity.1
            || d.anchor.0 > d.anchor.1
            || obs.elapsed.0 > obs.elapsed.1
        {
            return Evaluation::Refused;
        }
        let Some(lo) = d.anchor.0.checked_add(obs.elapsed.0) else {
            return Evaluation::Refused;
        };
        let Some(hi) = d.anchor.1.checked_add(obs.elapsed.1) else {
            return Evaluation::Refused;
        };
        if lo < d.validity.0 || hi >= d.validity.1 {
            return Evaluation::Refused;
        }
        let Some(after) = state.usage.add(bytes, work) else {
            return Evaluation::Refused;
        };
        if !after.within(d.limits) {
            return Evaluation::Refused;
        }
        Evaluation::Candidate(Candidate {
            original: state,
            operation: op,
            after,
            interval: (lo, hi),
        })
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Completion {
        pub operation: Operation,
        pub before: Usage,
        pub after: Usage,
        pub complete_atomic_fixture: bool,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum CompleteResult {
        Known(SpendState),
        Existing(SpendState),
        Unknown(SpendState),
        Refused,
    }
    pub fn complete(state: SpendState, c: Candidate, m: Completion) -> CompleteResult {
        if state.scope != c.operation.scope
            || m.operation != c.operation
            || m.before != c.original.usage
            || m.after != c.after
        {
            return CompleteResult::Refused;
        }
        if state.prior == Prior::Known(c.operation, c.after) && state.usage == c.after {
            return CompleteResult::Existing(state);
        }
        if state != c.original
            && !(state.usage == c.original.usage && state.prior == Prior::Unknown(c.operation))
        {
            return CompleteResult::Refused;
        }
        if !m.complete_atomic_fixture {
            return CompleteResult::Unknown(SpendState {
                prior: Prior::Unknown(c.operation),
                ..state
            });
        }
        CompleteResult::Known(SpendState {
            usage: c.after,
            prior: Prior::Known(c.operation, c.after),
            ..state
        })
    }
}
#[cfg(feature = "off1-expiry0-reference")]
pub use expiry::*;
