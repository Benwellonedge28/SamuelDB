//! Immutable supplied original revision metadata; digest is inert, no byte verification.
use super::{check, valid, Id, Scope};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revision {
    pub scope: Scope,
    pub asset: Id,
    pub id: Id,
    pub original_length: i128,
    pub original_digest: [u8; 32],
    pub coordinate: Id,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckedRevision {
    revision: Revision,
    length: u128,
}
impl CheckedRevision {
    pub fn source(self) -> Revision {
        self.revision
    }
    pub fn length(self) -> u128 {
        self.length
    }
}
pub(super) fn validate_revision(
    s: Scope,
    asset: Id,
    r: Revision,
    g: &mut RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<CheckedRevision> {
    check(c, g)?;
    if r.scope != s
        || r.asset != asset
        || !valid(r.id)
        || !valid(r.coordinate)
        || !valid(asset)
        || !valid(s.fixture)
        || !valid(s.provenance)
    {
        return Err(crate::invalid());
    }
    let length = u128::try_from(r.original_length).map_err(|_| crate::invalid())?;
    check(c, g)?;
    Ok(CheckedRevision {
        revision: r,
        length,
    })
}
