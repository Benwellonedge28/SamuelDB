//! Coordinator metadata custody. The injected provider owns the sole physical
//! writer/root/pin gate. Catalog epochs are retained in charged bounded slots;
//! a candidate epoch is selectable only by an independently acquired physical
//! stamp. No physical callback runs under a catalog write guard.
#[cfg(feature = "g1-v")]
use samueldb_catalog::{CatalogAllocator, CatalogRoot};
#[cfg(feature = "g1-v")]
use samueldb_core::{database_id::InstanceIdentity, SnapshotStamp};
#[cfg(feature = "g1-v")]
use samueldb_error::Result;
#[cfg(feature = "g1-v")]
use samueldb_resource::{ChargedBuffer, Quantities, RequestGrant};
#[cfg(feature = "g1-v")]
use samueldb_security::LocalPrincipal;
#[cfg(feature = "g1-v")]
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Clone, Copy, Debug)]
#[cfg(feature = "g1-v")]
pub struct AdapterBudget {
    pub catalog_capacity: u64,
    pub provider_open: Quantities,
    pub provider_begin: Quantities,
    pub member_read: Quantities,
    pub provider_prepare: Quantities,
    pub page_limit: u64,
}
#[cfg(feature = "g1-v")]
pub(crate) struct Live<'h, 'a> {
    pub(crate) identity: InstanceIdentity<'h, 'a>,
    pub(crate) fenced: bool,
    pub(crate) principal: LocalPrincipal<'h, 'a, 'h>,
    pub(crate) allocator: CatalogAllocator<'h, 'a>,
    pub(crate) catalogs: ChargedBuffer<'a, Vec<CatalogRoot<'h, 'a>>>,
}
#[cfg(feature = "g1-v")]
impl<'h, 'a> Live<'h, 'a> {
    pub(crate) fn require_live(&self) -> Result<()> {
        if self.fenced {
            Err(crate::unavailable())
        } else {
            Ok(())
        }
    }
    pub(crate) fn retain_unresolved(&mut self) {
        for r in self.catalogs.as_mut_slice() {
            r.retain_unresolved();
        }
        self.catalogs.retain_unresolved();
    }
    pub(crate) fn release_checked(mut self) -> Result<()> {
        let mut failed = false;
        while let Some(last) = self.catalogs.as_slice().len().checked_sub(1) {
            let root = self
                .catalogs
                .swap_remove_owned(last)
                .ok_or_else(crate::unavailable)?;
            if root.release_checked().is_err() {
                failed = true;
            }
        }
        if self.catalogs.release_checked().is_err() {
            failed = true;
        }
        if failed {
            Err(crate::unavailable())
        } else {
            Ok(())
        }
    }
    pub(crate) fn catalog(
        &self,
        stamp: SnapshotStamp,
        g: &mut RequestGrant<'a>,
    ) -> Result<&CatalogRoot<'h, 'a>> {
        self.require_live()?;
        if stamp.database_id() != self.identity.database_id() || !self.catalogs.same_ledger(g) {
            return Err(crate::denied());
        }
        for root in self.catalogs.as_slice() {
            g.consume_work(1)?;
            if root.epoch() == stamp.catalog_epoch() {
                return Ok(root);
            }
        }
        Err(crate::unavailable())
    }
    pub(crate) fn catalog_index(
        &self,
        stamp: SnapshotStamp,
        g: &mut RequestGrant<'a>,
    ) -> Result<usize> {
        self.require_live()?;
        if stamp.database_id() != self.identity.database_id() || !self.catalogs.same_ledger(g) {
            return Err(crate::denied());
        }
        for (i, root) in self.catalogs.as_slice().iter().enumerate() {
            g.consume_work(1)?;
            if root.epoch() == stamp.catalog_epoch() {
                return Ok(i);
            }
        }
        Err(crate::unavailable())
    }
}
// Fixed native owner storage; boxing would introduce an uncharged allocation.
#[allow(clippy::large_enum_variant)]
#[cfg(feature = "g1-v")]
pub(crate) enum State<'h, 'a> {
    Empty,
    Initializing,
    Live(Live<'h, 'a>),
    Fenced,
    Retired,
}
#[cfg(feature = "g1-v")]
impl<'h, 'a> State<'h, 'a> {
    pub(crate) fn live(&self) -> Result<&Live<'h, 'a>> {
        match self {
            Self::Live(s) => Ok(s),
            _ => Err(crate::unavailable()),
        }
    }
    pub(crate) fn live_mut(&mut self) -> Result<&mut Live<'h, 'a>> {
        match self {
            Self::Live(s) => Ok(s),
            _ => Err(crate::unavailable()),
        }
    }
}
#[cfg(feature = "g1-v")]
pub(crate) struct Manager<'h, 'a> {
    state: RwLock<State<'h, 'a>>,
}
#[cfg(feature = "g1-v")]
impl<'h, 'a> Manager<'h, 'a> {
    pub(crate) const fn new() -> Self {
        Self {
            state: RwLock::new(State::Empty),
        }
    }
    pub(crate) fn read(&self) -> Result<RwLockReadGuard<'_, State<'h, 'a>>> {
        self.state.read().map_err(|_| crate::unavailable())
    }
    pub(crate) fn write(&self) -> Result<RwLockWriteGuard<'_, State<'h, 'a>>> {
        self.state.write().map_err(|_| crate::unavailable())
    }
}

#[cfg(feature = "g1-v")]
impl Drop for Manager<'_, '_> {
    fn drop(&mut self) {
        let state = match self.state.get_mut() {
            Ok(s) => s,
            Err(e) => e.into_inner(),
        };
        if let State::Live(live) = state {
            live.retain_unresolved();
        }
    }
}

/// Inert catalog-planned H+1, not an issued stable ObjectID or receipt.
#[cfg(feature = "d1c-id1")]
#[derive(Debug, PartialEq, Eq)]
pub struct Id1AllocationCandidate(samueldb_catalog::Id1Candidate);
#[cfg(feature = "d1c-id1")]
impl Id1AllocationCandidate {
    pub(crate) fn from_h(h: u128) -> samueldb_error::Result<Self> {
        Ok(Self(samueldb_catalog::plan_id1_candidate(h)?))
    }
    pub const fn bytes(&self) -> [u8; 16] {
        self.0.bytes()
    }
}
