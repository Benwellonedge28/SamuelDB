//! Inert instance ordinal and exact live registry-root identity.
//!
//! Equal ordinal bytes do not establish a live identity or authorize any operation.
use samueldb_registry::{LocalScope, RegistryView};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DatabaseId(u64);
impl DatabaseId {
    pub(crate) const fn from_lease_sequence(sequence: u64) -> Self {
        Self(sequence)
    }
    pub const fn sequence(self) -> u64 {
        self.0
    }
}

/// Inert identity-only host root projection for approved consumers that do
/// not directly import Registry. It exposes no view, active binding, provider
/// selection or authorization and cannot be constructed from raw label bytes.
pub struct HostRootIdentity<'h, 'a> {
    view: RegistryView<'h, 'a>,
}
impl<'h, 'a> HostRootIdentity<'h, 'a> {
    pub const fn from_registry_view(view: &RegistryView<'h, 'a>) -> Self {
        Self {
            view: view.project_same_root(),
        }
    }
}

/// Exact live root borrow. No constructor from raw identity bytes or an ordinal.
pub struct InstanceIdentity<'p, 'a> {
    view: RegistryView<'p, 'a>,
    id: DatabaseId,
    scope: LocalScope,
}
impl<'p, 'a> InstanceIdentity<'p, 'a> {
    pub(crate) const fn new(
        view: &RegistryView<'p, 'a>,
        id: DatabaseId,
        scope: LocalScope,
    ) -> Self {
        Self {
            view: view.project_same_root(),
            id,
            scope,
        }
    }
    pub const fn database_id(&self) -> DatabaseId {
        self.id
    }
    pub const fn sequence(&self) -> u64 {
        self.id.sequence()
    }
    pub const fn scope(&self) -> LocalScope {
        self.scope
    }
    /// Inert exact same-root projection; no permission, token, or lifetime extension.
    pub const fn project_same_instance(&self) -> Self {
        Self {
            view: self.view.project_same_root(),
            id: self.id,
            scope: self.scope,
        }
    }
    /// Project the same inert instance coordinates onto the independently
    /// retained exact original host root. A same-label foreign root refuses.
    /// This borrows only the host's existing root lifetime; it does not extend
    /// an operation permit, qualify provider readiness, or select another scope.
    pub fn project_for_host<'h>(
        &self,
        host: &RegistryView<'h, 'a>,
    ) -> samueldb_error::Result<InstanceIdentity<'h, 'a>> {
        if !self.view.same_root(host) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        Ok(InstanceIdentity::new(host, self.id, self.scope))
    }
    /// Exact-root metadata projection via the narrow Core-owned host identity.
    pub fn project_to_host<'h>(
        &self,
        host: &HostRootIdentity<'h, 'a>,
    ) -> samueldb_error::Result<InstanceIdentity<'h, 'a>> {
        self.project_for_host(&host.view)
    }
    pub fn same_instance(&self, other: &InstanceIdentity<'_, 'a>) -> bool {
        self.id == other.id && self.scope == other.scope && self.view.same_root(&other.view)
    }
}

/// Inert persisted StoreID, never a runtime token.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct StoreId([u8; 16]);
#[cfg(feature = "d1c-id1")]
impl StoreId {
    pub fn new(bytes: [u8; 16]) -> samueldb_error::Result<Self> {
        if bytes == [0; 16] {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::InvalidValue,
                samueldb_error::OperationPhase::Validation,
            ));
        }
        Ok(Self(bytes))
    }
    pub const fn bytes(self) -> [u8; 16] {
        self.0
    }
}
/// Exact live host root and nonreused incarnation, created only by Core.
#[cfg(feature = "d1c-id1")]
pub struct DurableIdentity<'p, 'a> {
    instance: InstanceIdentity<'p, 'a>,
    store: StoreId,
    provider: [u8; 32],
    generation: u64,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> DurableIdentity<'p, 'a> {
    pub(crate) fn new(
        instance: InstanceIdentity<'p, 'a>,
        store: StoreId,
        provider: [u8; 32],
        generation: u64,
    ) -> Self {
        Self {
            instance,
            store,
            provider,
            generation,
        }
    }
    pub const fn store_id(&self) -> StoreId {
        self.store
    }
    pub const fn incarnation(&self) -> u64 {
        self.instance.sequence()
    }
    pub const fn scope(&self) -> LocalScope {
        self.instance.scope()
    }
    pub const fn provider(&self) -> [u8; 32] {
        self.provider
    }
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    pub const fn instance(&self) -> &InstanceIdentity<'p, 'a> {
        &self.instance
    }
    pub fn same_instance(&self, other: &DurableIdentity<'_, 'a>) -> bool {
        self.store == other.store
            && self.provider == other.provider
            && self.generation == other.generation
            && self.instance.same_instance(&other.instance)
    }
    pub fn project_same_instance(&self) -> DurableIdentity<'_, 'a> {
        DurableIdentity::new(
            self.instance.project_same_instance(),
            self.store,
            self.provider,
            self.generation,
        )
    }
}
