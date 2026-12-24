//! Logical-only comparison under exact complete synthetic challenge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Challenge {
    pub group: [u8; 16],
    pub scope: [u8; 16],
    pub incarnation: u64,
    pub config: u64,
    pub profile: [u8; 16],
    pub cut: u64,
    pub coverage: [u8; 32],
    pub challenge: [u8; 32],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RootObservation {
    pub challenge: Challenge,
    pub logical: [u8; 32],
    pub physical: [u8; 32],
    pub complete: bool,
    pub authenticated_fixture: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    NotComparable,
    LogicalMatch,
    LogicalMismatch,
}
pub fn compare_roots(a: RootObservation, b: RootObservation) -> Comparison {
    if a.challenge != b.challenge
        || !a.complete
        || !b.complete
        || !a.authenticated_fixture
        || !b.authenticated_fixture
    {
        Comparison::NotComparable
    } else if a.logical == b.logical {
        Comparison::LogicalMatch
    } else {
        Comparison::LogicalMismatch
    }
}
