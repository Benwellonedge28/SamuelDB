//! Exact immutable enrolled participant and prepare coverage.
use crate::{invalid, step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operation {
    pub scope: [u8; 16],
    pub tx: [u8; 16],
    pub request: [u8; 32],
    pub home: [u8; 16],
    pub home_incarnation: u64,
    pub participants: [u8; 32],
    pub epoch: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Participant {
    pub id: [u8; 16],
    pub incarnation: u64,
    pub range_generation: u64,
    pub effect: [u8; 32],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prepare {
    pub operation: Operation,
    pub participant: Participant,
    pub durable_marker: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrepareStatus {
    Incomplete,
    Conflict,
    CommitCandidate,
}
pub struct Enrolled<'p> {
    pub(crate) operation: Operation,
    pub(crate) members: &'p [Participant],
}
impl<'p> Enrolled<'p> {
    pub fn checked(
        operation: Operation,
        members: &'p [Participant],
        g: &mut RequestGrant<'_>,
        s: &AtomicBool,
    ) -> Result<Self> {
        step(g, s)?;
        if members.is_empty() {
            return Err(invalid());
        }
        let mut prev = None;
        for p in members {
            step(g, s)?;
            if prev.is_some_and(|x| x >= p.id) {
                return Err(invalid());
            }
            prev = Some(p.id);
        }
        step(g, s)?;
        Ok(Self { operation, members })
    }
    pub fn prepare_status(
        &self,
        receipts: &[Prepare],
        authorized: bool,
        validated: bool,
        g: &mut RequestGrant<'_>,
        s: &AtomicBool,
    ) -> Result<PrepareStatus> {
        let mut prev = None;
        let mut status = PrepareStatus::CommitCandidate;
        step(g, s)?;
        for r in receipts {
            step(g, s)?;
            if prev.is_some_and(|x| x >= r.participant.id) {
                return Err(invalid());
            }
            prev = Some(r.participant.id);
        }
        let mut i = 0;
        let mut j = 0;
        while i < self.members.len() || j < receipts.len() {
            step(g, s)?;
            match (self.members.get(i), receipts.get(j)) {
                (Some(p), Some(r)) => {
                    step(g, s)?;
                    match p.id.cmp(&r.participant.id) {
                        core::cmp::Ordering::Less => {
                            if status != PrepareStatus::Conflict {
                                status = PrepareStatus::Incomplete;
                            }
                            i += 1;
                        }
                        core::cmp::Ordering::Greater => {
                            status = PrepareStatus::Conflict;
                            j += 1;
                        }
                        core::cmp::Ordering::Equal => {
                            step(g, s)?;
                            if r.operation != self.operation || r.participant != *p {
                                status = PrepareStatus::Conflict;
                            } else if !r.durable_marker && status != PrepareStatus::Conflict {
                                status = PrepareStatus::Incomplete;
                            }
                            i += 1;
                            j += 1;
                        }
                    }
                }
                (Some(_), None) => {
                    if status != PrepareStatus::Conflict {
                        status = PrepareStatus::Incomplete;
                    }
                    i += 1;
                }
                (None, Some(_)) => {
                    status = PrepareStatus::Conflict;
                    j += 1;
                }
                _ => break,
            }
        }
        step(g, s)?;
        if (!authorized || !validated) && status == PrepareStatus::CommitCandidate {
            status = PrepareStatus::Incomplete;
        }
        Ok(status)
    }
}
