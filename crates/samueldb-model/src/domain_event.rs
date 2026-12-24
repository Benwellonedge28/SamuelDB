//! Supplied domain provenance distinguishes observed and simulated candidates.
use crate::event::{check, valid, EventCandidate, Id};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Observed { source: Id, branch: Id },
    Simulated { source: Id, branch: Id },
}
impl Origin {
    pub(crate) fn ids(self) -> (Id, Id) {
        match self {
            Self::Observed { source, branch } | Self::Simulated { source, branch } => {
                (source, branch)
            }
        }
    }
}
pub struct DomainEvent<'v, 'a> {
    event: EventCandidate<'v, 'a>,
    origin: Origin,
}
impl<'v, 'a> DomainEvent<'v, 'a> {
    pub fn event(&self) -> &EventCandidate<'v, 'a> {
        &self.event
    }
    pub fn origin(&self) -> Origin {
        self.origin
    }
}
pub fn attach<'v, 'a>(
    event: EventCandidate<'v, 'a>,
    origin: Origin,
    expected_branch: Id,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<DomainEvent<'v, 'a>> {
    check(c, g)?;
    let (source, branch) = origin.ids();
    if source != event.descriptor().source
        || branch != expected_branch
        || !valid(source)
        || !valid(branch)
    {
        return Err(crate::invalid());
    }
    if !event.payload().same_ledger(g)
        || !event.metadata().effective().1.same_ledger(g)
        || !event.metadata().observed().1.same_ledger(g)
    {
        return Err(crate::denied());
    }
    check(c, g)?;
    Ok(DomainEvent { event, origin })
}
