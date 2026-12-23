//! Distinct inert source metadata, not digest or receipt authentication.
use super::{check, valid, Id};
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceRole {
    Measured,
    Simulated,
    Derived,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Source {
    pub scope: Id,
    pub identity: Id,
    pub epoch: u64,
    pub role: SourceRole,
    pub artifact: Id,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProvenanceInput {
    pub source: Source,
    pub observation: Id,
    pub sequence: u64,
    pub artifact_digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Provenance {
    input: ProvenanceInput,
}
impl Provenance {
    pub fn input(&self) -> ProvenanceInput {
        self.input
    }
}
pub fn validate_provenance(
    expected: Source,
    observation: Id,
    sequence: u64,
    input: ProvenanceInput,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<Provenance> {
    check(c, g)?;
    if input.source != expected
        || input.observation != observation
        || input.sequence != sequence
        || ![
            expected.scope,
            expected.identity,
            expected.artifact,
            observation,
        ]
        .into_iter()
        .all(valid)
        || input.artifact_digest == [0; 32]
    {
        return Err(crate::invalid());
    }
    Ok(Provenance { input })
}
