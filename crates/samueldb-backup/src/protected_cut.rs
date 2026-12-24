//! Independent synthetic cold custody evidence comparator, no crypto operation.
use crate::{invalid, step, unavailable, AtomicBool, RequestGrant, Result};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProtectedContext {
    pub source: [u8; 16],
    pub cut: [u8; 16],
    pub outcome: [u8; 16],
    pub destination: [u8; 16],
    pub epoch: u64,
    pub admitted: bool,
    pub outcome_resolved: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemberProof {
    pub member: [u8; 16],
    pub wrapper: [u8; 16],
}
pub struct ColdEvidence<'b> {
    pub context: ProtectedContext,
    pub observed: &'b [MemberProof],
    pub independent_authority: bool,
    pub isolated_read_only: bool,
    pub complete: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProtectedReport {
    context: ProtectedContext,
    count: u64,
}
impl ProtectedReport {
    pub fn context(self) -> ProtectedContext {
        self.context
    }
    pub fn count(self) -> u64 {
        self.count
    }
}
pub fn compare_protected(
    expected: ProtectedContext,
    members: &[MemberProof],
    cold: ColdEvidence<'_>,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<ProtectedReport> {
    step(g, c, 1)?;
    if !expected.admitted
        || !expected.outcome_resolved
        || expected.source == [0; 16]
        || expected.cut == [0; 16]
        || expected.outcome == [0; 16]
        || expected.destination == [0; 16]
        || expected.source == expected.destination
        || expected.epoch == 0
        || cold.context != expected
        || !cold.independent_authority
        || !cold.isolated_read_only
        || !cold.complete
        || members.len() != cold.observed.len()
    {
        return Err(unavailable());
    }
    let mut previous = [0; 16];
    for (a, b) in members.iter().zip(cold.observed) {
        step(g, c, 1)?;
        if a.member <= previous || a.wrapper == [0; 16] {
            return Err(invalid());
        }
        previous = a.member;
        if a != b {
            return Err(unavailable());
        }
    }
    step(g, c, 1)?;
    Ok(ProtectedReport {
        context: expected,
        count: crate::n(members.len())?,
    })
}
#[cfg(all(test, feature = "bkp-cut-v1"))]
#[path = "../../../tests/integration/protected_media_and_replica_evidence.rs"]
mod protected_media_and_replica_evidence;
