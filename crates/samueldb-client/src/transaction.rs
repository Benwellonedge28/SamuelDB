use crate::error::{eq, step};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Original {
    pub scope: [u8; 16],
    pub key: [u8; 16],
    pub digest: [u8; 32],
    pub owner: [u8; 16],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Committed,
    Aborted,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Known(Decision),
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolutionEvidence {
    pub original: Original,
    pub permitted: bool,
    pub outcome: Outcome,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resolution {
    Nondisclosing,
    Conflict,
    Unknown,
    Known(Decision),
}
/// Existing terminal comparison only; no new effect or live receipt.
pub fn resolve_original(
    original: Original,
    evidence: ResolutionEvidence,
    g: &mut RequestGrant<'_>,
) -> Result<Resolution> {
    let out = if !eq(&evidence.permitted, &true, g)?
        || !eq(&original.scope, &evidence.original.scope, g)?
        || !eq(&original.owner, &evidence.original.owner, g)?
        || !eq(&original.key, &evidence.original.key, g)?
    {
        Resolution::Nondisclosing
    } else if !eq(&original.digest, &evidence.original.digest, g)? {
        Resolution::Conflict
    } else {
        match evidence.outcome {
            Outcome::Known(d) => Resolution::Known(d),
            Outcome::Unknown => Resolution::Unknown,
        }
    };
    step(g)?;
    Ok(out)
}

#[cfg(all(test, feature = "client-exchange0-reference"))]
#[path = "../../../tests/compatibility/opaque_outcome_adapters.rs"]
mod opaque_outcome_adapters;
