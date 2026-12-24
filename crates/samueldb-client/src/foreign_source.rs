use crate::error::{eq, step};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceScope {
    pub adapter: [u8; 16],
    pub incarnation: u64,
    pub cut: u64,
    pub projection: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Page {
    pub source: SourceScope,
    pub ordinal: u64,
    pub terminal: bool,
    pub complete: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageObservation {
    Accepted,
    CompleteCloseCandidate,
    GapCloseCandidate,
    IncompleteCloseCandidate,
    Closed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceState {
    scope: SourceScope,
    next: u64,
    closed: bool,
}
impl SourceState {
    pub fn start(scope: SourceScope) -> Self {
        Self {
            scope,
            next: 0,
            closed: false,
        }
    }
    pub fn next(self) -> u64 {
        self.next
    }
    pub fn page(&self, page: Page, g: &mut RequestGrant<'_>) -> Result<(Self, PageObservation)> {
        let mut s = *self;
        let o = if eq(&self.closed, &true, g)? {
            PageObservation::Closed
        } else if !eq(&self.scope, &page.source, g)? || !eq(&self.next, &page.ordinal, g)? {
            s.closed = true;
            PageObservation::GapCloseCandidate
        } else if eq(&page.terminal, &true, g)? {
            s.closed = true;
            if eq(&page.complete, &true, g)? {
                PageObservation::CompleteCloseCandidate
            } else {
                PageObservation::IncompleteCloseCandidate
            }
        } else if eq(&page.complete, &true, g)? {
            s.closed = true;
            PageObservation::GapCloseCandidate
        } else {
            step(g)?;
            if let Some(n) = self.next.checked_add(1) {
                s.next = n;
                PageObservation::Accepted
            } else {
                s.closed = true;
                PageObservation::GapCloseCandidate
            }
        };
        step(g)?;
        Ok((s, o))
    }
}

#[cfg(test)]
#[path = "../../../tests/integration/federation.rs"]
mod federation;
#[cfg(test)]
#[path = "../../../tests/integration/outbox_interchange_and_federation.rs"]
mod outbox_interchange_and_federation;
