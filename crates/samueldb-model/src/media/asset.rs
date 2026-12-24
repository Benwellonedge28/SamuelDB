//! Exact supplied asset identity, complete immutable revision set, optional current pointer.
use super::{
    check, extent, revision::validate_revision, valid, CheckedRevision, Id, Revision, Scope,
};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
pub struct Asset<'v> {
    pub scope: Scope,
    pub id: Id,
    pub revisions: &'v [Revision],
    pub current: Option<Id>,
}
pub struct CheckedAsset<'v> {
    asset: Asset<'v>,
}
impl CheckedAsset<'_> {
    pub fn id(&self) -> Id {
        self.asset.id
    }
    pub fn scope(&self) -> Scope {
        self.asset.scope
    }
    pub fn current(&self) -> Option<Id> {
        self.asset.current
    }
    pub fn revision(
        &self,
        id: Id,
        g: &mut RequestGrant<'_>,
        c: &core::sync::atomic::AtomicBool,
    ) -> Result<CheckedRevision> {
        check(c, g)?;
        for r in self.asset.revisions {
            check(c, g)?;
            if r.id == id {
                return validate_revision(self.asset.scope, self.asset.id, *r, g, c);
            }
        }
        Err(crate::invalid())
    }
}
pub fn validate_asset<'v>(
    asset: Asset<'v>,
    g: &mut RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<CheckedAsset<'v>> {
    check(c, g)?;
    if !valid(asset.id) || !valid(asset.scope.fixture) || !valid(asset.scope.provenance) {
        return Err(crate::invalid());
    }
    extent::<Revision>(asset.revisions.len(), g)?;
    let mut current = asset.current.is_none();
    for (i, r) in asset.revisions.iter().enumerate() {
        validate_revision(asset.scope, asset.id, *r, g, c)?;
        for old in &asset.revisions[..i] {
            check(c, g)?;
            if old.id == r.id {
                return Err(crate::invalid());
            }
        }
        current |= asset.current == Some(r.id);
    }
    if !current {
        return Err(crate::invalid());
    }
    check(c, g)?;
    Ok(CheckedAsset { asset })
}
