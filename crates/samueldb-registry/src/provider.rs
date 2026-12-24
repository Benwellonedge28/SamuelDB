//! # Ownership
//! Exact live borrowed adapter identity and one private counted lease.
//! # Invariants
//! Not Clone/Copy; no public minting; release only original lease after owner drain.
//! # Resource safety
//! Registry retains unresolved records and tickets even when a token is dropped.

use crate::{Descriptor, LocalScope, Offer, Registry, RegistryView, Role};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct BindingKey {
    pub(crate) generation: u64,
    pub(crate) descriptor: Descriptor,
    pub(crate) scope: LocalScope,
}

/// Exact borrowed active binding, created only by BootstrapAuthority.
#[must_use]
pub struct ActiveBinding<'h, 'a, P> {
    pub(crate) root: &'h Registry<'a>,
    pub(crate) adapter: &'h P,
    pub(crate) key: BindingKey,
}
impl<'h, 'a, P> ActiveBinding<'h, 'a, P> {
    pub const fn generation(&self) -> u64 {
        self.key.generation
    }
    pub const fn descriptor(&self) -> Descriptor {
        self.key.descriptor
    }
    pub fn acquire(
        &self,
        view: &RegistryView<'_, 'a>,
        offer: Offer,
        role: Role,
        scope: LocalScope,
        grant: RequestGrant<'a>,
    ) -> Result<QualifiedPort<'h, 'a, P>> {
        self.root.acquire(self, view, offer, role, scope, grant)
    }
}

/// Opaque lease: dropping the caller token cannot infer provider drain. The
/// actual owned lease record and retained quota remain in the registry.
/// ```compile_fail
/// fn require_clone<T: Clone>() {}
/// require_clone::<samueldb_registry::QualifiedPort<'static,'static,()>>();
/// ```
#[must_use]
pub struct QualifiedPort<'h, 'a, P> {
    pub(crate) root: &'h Registry<'a>,
    pub(crate) adapter: &'h P,
    pub(crate) key: BindingKey,
    pub(crate) lease_id: u64,
    pub(crate) slot: usize,
    pub(crate) released: bool,
}
impl<'h, 'a, P> QualifiedPort<'h, 'a, P> {
    pub fn validate_pending_for_initialize(&self, view: &RegistryView<'_, 'a>) -> Result<()> {
        self.root.validate_pending(self, view)
    }
    /// Core's selected durable open counts one local StoreID claim before
    /// invoking its adapter. This does not prove actual writer exclusion on
    /// disk, across roots/processes, or after a restore.
    #[cfg(feature = "d1c-id1")]
    pub fn claim_durable_store(
        &self,
        view: &RegistryView<'_, 'a>,
        store: [u8; 16],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.root.claim_durable_store(self, view, store, grant)
    }
    /// Read-only comparison before Core takes close admission; the mutation
    /// path independently repeats this same comparison under its gate.
    #[cfg(feature = "relocation-fixture")]
    pub fn preflight_local_source(
        &self,
        transition: &crate::relocation::RelocationTransition,
    ) -> Result<()> {
        self.root.preflight_local_source(self, transition)
    }
    /// Irreversibly block this exact local source claim. The typed structural
    /// transition is not a physical fence or a persisted authority record.
    #[cfg(feature = "relocation-fixture")]
    pub fn freeze_local_source(
        &self,
        transition: &crate::relocation::RelocationTransition,
    ) -> Result<()> {
        self.root.freeze_local_source(self, transition)
    }
    #[cfg(feature = "relocation-fixture")]
    pub fn local_source_frozen(&self) -> Result<bool> {
        self.root.local_source_frozen(self)
    }
    pub fn adopt_pending(&mut self, view: &RegistryView<'_, 'a>) -> Result<()> {
        self.root.adopt_pending(self, view)
    }
    /// This reference is not itself permission for the provider to execute. Core
    /// supplies its own validated permit and handles provisional initialization.
    pub fn adapter_after_live_validation(&self) -> Result<&'h P> {
        self.root.validate_live_port(self)?;
        Ok(self.adapter)
    }
    /// Original borrowed adapter for cleanup only, even after pending retirement.
    /// This neither attests drain nor issues a Core cleanup permit.
    pub fn adapter_for_owner_cleanup(&self) -> Result<&'h P> {
        self.root.validate_cleanup_port(self)?;
        Ok(self.adapter)
    }
    /// Original record phase, independent of current binding generation.
    pub fn is_pending(&self) -> Result<bool> {
        self.root.is_pending(self)
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> Result<bool> {
        self.root.same_lease_ledger(self, grant)
    }
    /// Nonreused ordinal of this counted lease, not an authority constructor.
    pub const fn instance_sequence(&self) -> u64 {
        self.lease_id
    }
    pub const fn scope(&self) -> LocalScope {
        self.key.scope
    }
    /// Trusted Core owner calls only after proving exact dependent drain.
    /// Registry validates the exact record; it cannot infer provider cleanup.
    pub fn release_after_owner_drain(&mut self) -> Result<ReleasedLease<'a>> {
        self.root.release(self)
    }
    pub const fn generation(&self) -> u64 {
        self.key.generation
    }
    pub const fn descriptor(&self) -> Descriptor {
        self.key.descriptor
    }
}

/// An exact returned reservation after owner-attested drain. Disposal-only:
/// the caller cannot recover a RequestGrant or reborrow capacity.
/// ```compile_fail
/// fn reuse(x: samueldb_registry::ReleasedLease<'_>) {
///     let _ = x.grant;
/// }
/// ```
#[must_use]
pub struct ReleasedLease<'a> {
    pub(crate) grant: RequestGrant<'a>,
}
impl ReleasedLease<'_> {
    pub fn settle(self) -> Result<()> {
        self.grant.release_checked()
    }
}
