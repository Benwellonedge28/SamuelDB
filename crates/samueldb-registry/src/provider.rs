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
    #[cfg(feature = "private-staging-settlement-fixture")]
    pub fn mark_private_staging_original(&self, child: u64) -> Result<()> {
        self.root.mark_private_staging_original(self, child)
    }
    #[cfg(feature = "private-staging-settlement-fixture")]
    pub fn private_lease_identity(&self) -> Result<samueldb_resource::PrivateDisposalIdentity<'a>> {
        self.root.private_lease_identity(self)
    }
    /// Exact selected Core preflight. Never yields a serving port.
    #[cfg(feature = "private-staging-settlement-fixture")]
    pub fn prepare_private_handoff<Q>(
        &self,
        successor: &ActiveBinding<'h, 'a, Q>,
        settlement: [u8; 16],
        basis: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
        successor_grant: RequestGrant<'a>,
        disposal: samueldb_resource::PrivateDisposalExpectation<'a>,
        child_disposal: samueldb_resource::PrivateDisposalExpectation<'a>,
    ) -> Result<crate::PrivateHandoffReservation<'h, 'a>> {
        self.root.prepare_private_handoff(
            self,
            successor,
            settlement,
            basis,
            successor_grant,
            disposal,
            child_disposal,
        )
    }
    #[cfg(feature = "private-staging-settlement-fixture")]
    pub fn select_private_handoff(
        &self,
        preparation: crate::PrivateHandoffReservation<'h, 'a>,
    ) -> Result<crate::PrivateHandoff<'h, 'a>> {
        self.root.select_private_handoff(self, preparation)
    }
    #[cfg(feature = "private-staging-settlement-fixture")]
    pub fn resolve_private_handoff(
        &self,
        settlement: [u8; 16],
        basis: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<u64> {
        self.root
            .resolve_private_handoff(self, settlement, basis, grant)
    }
    #[cfg(feature = "private-staging-successor-fixture")]
    pub fn preflight_private_successor<Q>(
        &self,
        handoff: &crate::PrivateHandoff<'h, 'a>,
        successor: &ActiveBinding<'h, 'a, Q>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        self.root
            .preflight_private_successor(self, handoff, successor, grant)
    }
    #[cfg(feature = "private-staging-successor-fixture")]
    #[allow(clippy::too_many_arguments)]
    pub fn select_private_successor<Q>(
        &self,
        handoff: &crate::PrivateHandoff<'h, 'a>,
        successor: &ActiveBinding<'h, 'a, Q>,
        settlement: [u8; 16],
        exact: &[u8],
        child: &RequestGrant<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<crate::PrivateSuccessorSelection<'h, 'a, Q>> {
        self.root.select_private_successor(
            self, handoff, successor, settlement, exact, child, lineage, grant,
        )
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
