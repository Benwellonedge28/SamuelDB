//! Immutable inert decision transition proposal; no acceptance/publication effect.
use super::{check, valid, CheckedRange, Id, Scope};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewState {
    Proposed,
    Accepted,
    Rejected,
    Retracted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewBasis {
    pub scope: Scope,
    pub decision: Id,
    pub source: CheckedRange,
    pub derived: Id,
    pub generation: u64,
    pub state: ReviewState,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewInput {
    pub basis: ReviewBasis,
    pub target: ReviewState,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewCandidate {
    input: ReviewInput,
}
impl ReviewCandidate {
    pub fn proposal(self) -> ReviewInput {
        self.input
    }
}
pub fn review_candidate(
    expected: ReviewBasis,
    input: ReviewInput,
    g: &mut RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<ReviewCandidate> {
    check(c, g)?;
    if input.basis != expected
        || expected.scope != expected.source.source().scope
        || !valid(expected.decision)
        || !valid(expected.derived)
        || !matches!(
            (expected.state, input.target),
            (
                ReviewState::Proposed,
                ReviewState::Accepted | ReviewState::Rejected
            ) | (ReviewState::Accepted, ReviewState::Retracted)
        )
    {
        return Err(crate::invalid());
    }
    check(c, g)?;
    Ok(ReviewCandidate { input })
}

#[cfg(all(
    test,
    feature = "model-fixture-verification",
    feature = "model-media-lineage1-fixture"
))]
#[path = "../../../../tests/integration/multimodal_qualification.rs"]
mod verification;
