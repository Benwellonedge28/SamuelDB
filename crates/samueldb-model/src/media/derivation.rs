//! Inert exact lineage to immutable original source; no processor or publish proof.
use super::{check, valid, CheckedRange, Id, Scope};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DerivationInput {
    pub scope: Scope,
    pub source: CheckedRange,
    pub output: Id,
    pub processor: Id,
    pub config: Id,
    pub attempt: Id,
    pub profile: Id,
    pub output_digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Derivation {
    input: DerivationInput,
}
impl Derivation {
    pub fn source(self) -> CheckedRange {
        self.input.source
    }
    pub fn descriptor(self) -> DerivationInput {
        self.input
    }
}
pub fn derive_candidate(
    expected: DerivationInput,
    input: DerivationInput,
    g: &mut RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Derivation> {
    check(c, g)?;
    if input != expected
        || input.scope != input.source.source().scope
        || ![
            input.output,
            input.processor,
            input.config,
            input.attempt,
            input.profile,
        ]
        .into_iter()
        .all(valid)
    {
        return Err(crate::invalid());
    }
    check(c, g)?;
    Ok(Derivation { input })
}
