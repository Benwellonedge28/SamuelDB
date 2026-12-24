//! Private phase-bound invocation permits and inert local principal/scope input.
//! The owner adapter, not these labels, supplies actual action authorization.

use crate::database_id::InstanceIdentity;
pub use crate::identity::SyntheticPrincipal;
use crate::lifecycle::{ChildId, Gate};
#[cfg(feature = "q0-read-extension")]
pub use crate::lifecycle::{Q0AttemptIdentity, Q0AttemptPermit};
use samueldb_error::Result;
use samueldb_registry::LocalScope;
use samueldb_resource::Quantities;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Namespace {
    Main,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalContext {
    principal: SyntheticPrincipal,
    scope: LocalScope,
    namespace: Namespace,
    scope_revision: u64,
}
impl LocalContext {
    pub const fn new(
        principal: SyntheticPrincipal,
        scope: LocalScope,
        namespace: Namespace,
        scope_revision: u64,
    ) -> Self {
        Self {
            principal,
            scope,
            namespace,
            scope_revision,
        }
    }
    pub const fn principal(&self) -> SyntheticPrincipal {
        self.principal
    }
    pub const fn scope(&self) -> LocalScope {
        self.scope
    }
    pub const fn namespace(&self) -> Namespace {
        self.namespace
    }
    pub const fn scope_revision(&self) -> u64 {
        self.scope_revision
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortPhase {
    Open,
    BeginRead,
    BeginWrite,
    Read,
    Write,
    Commit,
    Cleanup,
}

/// Core-owned private invocation witness. Its identity and context do not
/// constitute a Security grant. The separately owned request grant is moved
/// by Core to the exact same admitted call.
pub struct OpenPermit<'p, 'a> {
    identity: InstanceIdentity<'p, 'a>,
    local: LocalContext,
    grant_bound: Quantities,
}
impl<'p, 'a> OpenPermit<'p, 'a> {
    pub(crate) const fn new(
        identity: InstanceIdentity<'p, 'a>,
        local: LocalContext,
        grant_bound: Quantities,
    ) -> Self {
        Self {
            identity,
            local,
            grant_bound,
        }
    }
    pub const fn identity(&self) -> &InstanceIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn local(&self) -> LocalContext {
        self.local
    }
    pub const fn phase(&self) -> PortPhase {
        PortPhase::Open
    }
    /// Cleanup-only projection of this original provisional operation.
    /// Borrowed from the exact permit; no new instance or payload authority.
    pub fn cleanup_projection(&self) -> CleanupPermit<'_, 'a> {
        CleanupPermit::new(self.identity.project_same_instance(), self.local, None)
    }

    pub const fn grant_bound(&self) -> Quantities {
        self.grant_bound
    }
}

/// Borrowed owner permit. Adapter rechecks current admission at its own
/// effect/visibility boundary; it must not retain this reference.
pub struct OperationPermit<'p, 'a> {
    identity: InstanceIdentity<'p, 'a>,
    local: LocalContext,
    phase: PortPhase,
    gate: &'p Gate<'a>,
    child: ChildId,
    grant_bound: Quantities,
}
impl<'p, 'a> OperationPermit<'p, 'a> {
    pub(crate) const fn new(
        identity: InstanceIdentity<'p, 'a>,
        local: LocalContext,
        phase: PortPhase,
        gate: &'p Gate<'a>,
        child: ChildId,
        grant_bound: Quantities,
    ) -> Self {
        Self {
            identity,
            local,
            phase,
            gate,
            child,
            grant_bound,
        }
    }
    pub const fn identity(&self) -> &InstanceIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn local(&self) -> LocalContext {
        self.local
    }
    pub const fn phase(&self) -> PortPhase {
        self.phase
    }
    pub const fn generation(&self) -> u64 {
        self.child.generation
    }
    pub const fn child_sequence(&self) -> u64 {
        self.child.sequence
    }
    pub const fn grant_bound(&self) -> Quantities {
        self.grant_bound
    }
    pub fn validate_current(&self) -> Result<()> {
        self.gate.validate_operation(self.child)
    }

    // Exact private registered attempt class selected by the checked adapter.
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn register_unstarted_q0_class(
        &self,
        stamp: crate::SnapshotStamp,
        class: crate::database::Q0BindingClass,
        grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> Result<crate::lifecycle::Q0Registration<'p, 'a>> {
        if self.phase != PortPhase::Read
            || stamp.database_id() != self.identity.database_id()
            || stamp.scope_revision() != self.local.scope_revision()
            || stamp.catalog_epoch() > stamp.frontier()
        {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        self.gate.reserve_q0_registration(
            self.child,
            self.identity.project_same_instance(),
            stamp,
            self.local,
            class,
            grant,
        )
    }
    #[cfg(all(feature = "q0-read-extension", test))]
    pub(crate) fn register_unstarted_q0(
        &self,
        stamp: crate::SnapshotStamp,
        grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> Result<crate::lifecycle::Q0Registration<'p, 'a>> {
        self.register_unstarted_q0_class(stamp, crate::database::Q0BindingClass::Projection, grant)
    }
    #[cfg(all(feature = "q0-read-extension", test))]
    pub(crate) fn check_unstarted_q0(
        &self,
        registration: &crate::lifecycle::Q0Registration<'_, 'a>,
        stamp: crate::SnapshotStamp,
    ) -> Result<()> {
        if self.phase != PortPhase::Read {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        registration.validate_registered(self.gate, self.child, &self.identity, stamp, self.local)
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn matches_q0(&self, attempt: &Q0AttemptPermit<'_, 'a>) -> bool {
        self.phase == PortPhase::Read
            && attempt.matches_fields(self.gate, self.child, &self.identity, self.local)
    }
    /// Original child disposal remains eligible after admission is fenced.
    /// This borrowed projection cannot authorize an effect or a new child.
    pub fn cleanup_projection(&self) -> CleanupPermit<'_, 'a> {
        CleanupPermit::new(
            self.identity.project_same_instance(),
            self.local,
            Some(self.child),
        )
    }
}

/// Cancellation-only owner permit, created by Core from a move-only
/// WriterCancel for the original live child. It grants neither writes nor
/// storage reads, cleanup, publication, or a new operation.
pub struct CancelPermit<'p, 'a> {
    identity: InstanceIdentity<'p, 'a>,
    local: LocalContext,
    gate: &'p Gate<'a>,
    child: ChildId,
}
impl<'p, 'a> CancelPermit<'p, 'a> {
    pub(crate) const fn new(
        identity: InstanceIdentity<'p, 'a>,
        local: LocalContext,
        gate: &'p Gate<'a>,
        child: ChildId,
    ) -> Self {
        Self {
            identity,
            local,
            gate,
            child,
        }
    }
    pub const fn identity(&self) -> &InstanceIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn local(&self) -> LocalContext {
        self.local
    }
    pub const fn generation(&self) -> u64 {
        self.child.generation
    }
    pub const fn child_sequence(&self) -> u64 {
        self.child.sequence
    }
    /// Recheck only the original Core child. The actual writer, cancellation
    /// and publication decision remain ordered at the provider's owner gate.
    pub fn validate_current(&self) -> Result<()> {
        self.gate.validate_cancel(self.child)
    }
}

/// Cleanup-only permits preserve the actual admitted generation. The
/// new admission fence does not invalidate original cleanup custody.
pub struct CleanupPermit<'p, 'a> {
    identity: InstanceIdentity<'p, 'a>,
    local: LocalContext,
    child: Option<ChildId>,
}
impl<'p, 'a> CleanupPermit<'p, 'a> {
    pub(crate) const fn new(
        identity: InstanceIdentity<'p, 'a>,
        local: LocalContext,
        child: Option<ChildId>,
    ) -> Self {
        Self {
            identity,
            local,
            child,
        }
    }
    pub const fn identity(&self) -> &InstanceIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn local(&self) -> LocalContext {
        self.local
    }
    pub const fn phase(&self) -> PortPhase {
        PortPhase::Cleanup
    }
    pub fn admitted_child(&self) -> Option<(u64, u64)> {
        self.child.map(|c| (c.sequence, c.generation))
    }
}

#[cfg(all(test, feature = "q0-read-extension"))]
mod q0_tests {
    use super::*;
    use crate::{database_id::DatabaseId, lifecycle::LifecycleState, SnapshotStamp};
    use samueldb_error::ErrorCode;
    use samueldb_registry::Registry;
    use samueldb_resource::{Dimension, Estimate, RequestGrant, ResourceLedger};

    fn quantities() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 1_000_000)
    }
    fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
        l.admit(Estimate::known(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 4096)
                .with(Dimension::RetainedBytes, 4096)
                .with(Dimension::WorkUnits, 4096),
        ))
        .unwrap()
    }
    fn active<'a>(gate: &Gate<'a>, ledger: &'a ResourceLedger) -> ChildId {
        let child = gate.reserve_child(&mut grant(ledger)).unwrap();
        gate.activate(child).unwrap();
        child
    }
    fn local() -> LocalContext {
        LocalContext::new(
            SyntheticPrincipal::from_host_label([1; 16]).unwrap(),
            LocalScope::from_reviewed_label([2; 16]),
            Namespace::Main,
            3,
        )
    }

    #[test]
    fn exact_gate_parent_cut_and_single_attempt_registration() {
        let ledger = ResourceLedger::new(quantities());
        let foreign_ledger = ResourceLedger::new(quantities());
        let registry = Registry::new(grant(&ledger), 2).unwrap();
        let view = registry.view().unwrap();
        let ctx = local();
        let id = DatabaseId::from_lease_sequence(1);
        let identity = InstanceIdentity::new(&view, id, ctx.scope());
        let gate = Gate::new(&mut grant(&ledger), 2).unwrap();
        let foreign_gate = Gate::new(&mut grant(&ledger), 2).unwrap();
        let parent = active(&gate, &ledger);
        let second = active(&gate, &ledger);
        let foreign = active(&foreign_gate, &ledger);
        let permit = OperationPermit::new(
            identity.project_same_instance(),
            ctx,
            PortPhase::Read,
            &gate,
            parent,
            quantities(),
        );
        let other = OperationPermit::new(
            identity.project_same_instance(),
            ctx,
            PortPhase::Read,
            &gate,
            second,
            quantities(),
        );
        let foreign_permit = OperationPermit::new(
            identity.project_same_instance(),
            ctx,
            PortPhase::Read,
            &foreign_gate,
            foreign,
            quantities(),
        );
        let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
        let wrong_stamp = SnapshotStamp::from_owner(&identity, 3, 1, 3);
        let second_registry = Registry::new(grant(&ledger), 2).unwrap();
        let second_view = second_registry.view().unwrap();
        let same_label_foreign_root = InstanceIdentity::new(&second_view, id, ctx.scope());
        let internal_negative_permit = OperationPermit::new(
            same_label_foreign_root,
            ctx,
            PortPhase::Read,
            &gate,
            parent,
            quantities(),
        );
        let held = ledger.snapshot().unwrap().held();
        assert_eq!(
            permit
                .register_unstarted_q0(stamp, &mut grant(&foreign_ledger))
                .err()
                .unwrap()
                .code(),
            ErrorCode::Denied
        );
        let attempt = permit
            .register_unstarted_q0(stamp, &mut grant(&ledger))
            .unwrap();
        permit.check_unstarted_q0(&attempt, stamp).unwrap();
        assert_eq!(
            internal_negative_permit
                .check_unstarted_q0(&attempt, stamp)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        assert_eq!(
            permit
                .register_unstarted_q0(stamp, &mut grant(&ledger))
                .err()
                .unwrap()
                .code(),
            ErrorCode::Busy
        );
        assert_eq!(
            other
                .check_unstarted_q0(&attempt, stamp)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        assert_eq!(
            foreign_permit
                .check_unstarted_q0(&attempt, stamp)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        assert_eq!(
            permit
                .check_unstarted_q0(&attempt, wrong_stamp)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        // One move consumes the registration; the original parent survives.
        attempt.cancel_unstarted().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), held);
        permit.validate_current().unwrap();
        permit
            .register_unstarted_q0(stamp, &mut grant(&ledger))
            .unwrap()
            .cancel_unstarted()
            .unwrap();
        gate.finish_child(parent).unwrap();
        gate.finish_child(second).unwrap();
        foreign_gate.finish_child(foreign).unwrap();
    }

    #[test]
    fn exact_originating_operation_and_resource_lineage_not_equal_metadata() {
        let ledger = ResourceLedger::new(quantities());
        let registry = Registry::new(grant(&ledger), 2).unwrap();
        let view = registry.view().unwrap();
        let ctx = local();
        let id = DatabaseId::from_lease_sequence(1);
        let identity = InstanceIdentity::new(&view, id, ctx.scope());
        let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
        let parent = active(&gate, &ledger);
        let permit = OperationPermit::new(
            identity.project_same_instance(),
            ctx,
            PortPhase::Read,
            &gate,
            parent,
            quantities(),
        );
        let equal_but_different = OperationPermit::new(
            identity.project_same_instance(),
            ctx,
            PortPhase::Read,
            &gate,
            parent,
            quantities(),
        );
        let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
        let registration = permit
            .register_unstarted_q0(stamp, &mut grant(&ledger))
            .unwrap();
        let mut source = grant(&ledger);
        let (owned, lineage) = source.split_attempt(Quantities::ZERO).unwrap();
        let (sibling, _) = source.split_attempt(Quantities::ZERO).unwrap();
        let clock = samueldb_resource::SyntheticClock::new(1);
        let binding = crate::Q0Binding::from_owner(
            stamp,
            &clock,
            samueldb_resource::Deadlines::from_relative(1, 100, None).unwrap(),
            1,
        );
        registration.check_binding(&binding).unwrap();
        let owner = registration.make_attempt(&permit, &binding, lineage);
        let witness = owner.identity_witness();
        assert!(owner.matches_identity(&witness));
        owner.validate_current(&permit).unwrap();
        assert_eq!(
            owner
                .validate_current(&equal_but_different)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        assert!(owner.validate_grant(&owned).is_ok());
        assert_eq!(
            owner.validate_grant(&sibling).unwrap_err().code(),
            ErrorCode::Denied
        );
        drop((owner, owned, sibling, source));
        registration.cancel_unstarted().unwrap();
        gate.finish_child(parent).unwrap();
    }

    #[test]
    fn close_first_refuses_attempt_and_old_generation_cleanup_remains_eligible() {
        let ledger = ResourceLedger::new(quantities());
        let registry = Registry::new(grant(&ledger), 2).unwrap();
        let view = registry.view().unwrap();
        let ctx = local();
        let identity =
            InstanceIdentity::new(&view, DatabaseId::from_lease_sequence(1), ctx.scope());
        let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
        let parent = active(&gate, &ledger);
        let permit = OperationPermit::new(
            identity.project_same_instance(),
            ctx,
            PortPhase::Read,
            &gate,
            parent,
            quantities(),
        );
        let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
        let baseline = ledger.snapshot().unwrap().held();
        let attempt = permit
            .register_unstarted_q0(stamp, &mut grant(&ledger))
            .unwrap();
        assert!(gate.begin_close().unwrap());
        assert_eq!(gate.state(), LifecycleState::Draining);
        assert_eq!(
            permit
                .check_unstarted_q0(&attempt, stamp)
                .unwrap_err()
                .code(),
            ErrorCode::Unavailable
        );
        assert!(gate.active_children().unwrap());
        attempt.cancel_unstarted().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), baseline);
        gate.finish_child(parent).unwrap();
        assert!(!gate.active_children().unwrap());
    }

    #[test]
    fn abandoned_registration_fences_and_retains_real_charge() {
        let ledger = ResourceLedger::new(quantities());
        let registry = Registry::new(grant(&ledger), 2).unwrap();
        let view = registry.view().unwrap();
        let ctx = local();
        let identity =
            InstanceIdentity::new(&view, DatabaseId::from_lease_sequence(1), ctx.scope());
        let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
        let parent = active(&gate, &ledger);
        let permit = OperationPermit::new(
            identity.project_same_instance(),
            ctx,
            PortPhase::Read,
            &gate,
            parent,
            quantities(),
        );
        let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
        let baseline = ledger.snapshot().unwrap().held();
        let registration = permit
            .register_unstarted_q0(stamp, &mut grant(&ledger))
            .unwrap();
        let held = ledger.snapshot().unwrap().held();
        assert_ne!(held, baseline);
        drop(registration);
        assert_eq!(gate.state(), LifecycleState::Unavailable);
        assert_eq!(ledger.snapshot().unwrap().held(), held);
        assert!(gate.finish_child(parent).is_err());
        assert!(gate.active_children().unwrap());
        assert!(gate.release_resolved_children().is_err());
        assert_eq!(ledger.snapshot().unwrap().held(), held);
    }
}

#[cfg(feature = "d1c-id1")]
use crate::database_id::DurableIdentity;
#[cfg(feature = "d1c-id1")]
use samueldb_resource::{AttemptLineage, RequestGrant};
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DurableScope {
    tenant: [u8; 16],
    client: [u8; 16],
    scope_revision: u64,
}
#[cfg(feature = "d1c-id1")]
impl DurableScope {
    pub fn new(tenant: [u8; 16], client: [u8; 16], scope_revision: u64) -> Result<Self> {
        if tenant == [0; 16] || client == [0; 16] {
            return Err(durable_denied());
        }
        Ok(Self {
            tenant,
            client,
            scope_revision,
        })
    }
    pub const fn tenant(self) -> [u8; 16] {
        self.tenant
    }
    pub const fn client(self) -> [u8; 16] {
        self.client
    }
    pub const fn scope_revision(self) -> u64 {
        self.scope_revision
    }
}
/// Inert borrowed original operation identity; not current permission.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct OriginalOperation<'p> {
    store: crate::database_id::StoreId,
    scope: DurableScope,
    window: u64,
    kind: &'p str,
    key: &'p [u8],
    digest: [u8; 32],
}
#[cfg(feature = "d1c-id1")]
impl<'p> OriginalOperation<'p> {
    pub fn new(
        store: crate::database_id::StoreId,
        scope: DurableScope,
        window: u64,
        kind: &'p str,
        key: &'p [u8],
        digest: [u8; 32],
    ) -> Result<Self> {
        if window == 0 || kind.is_empty() {
            return Err(durable_denied());
        }
        Ok(Self {
            store,
            scope,
            window,
            kind,
            key,
            digest,
        })
    }
    pub const fn store_id(self) -> crate::database_id::StoreId {
        self.store
    }
    pub const fn scope(self) -> DurableScope {
        self.scope
    }
    pub const fn window(self) -> u64 {
        self.window
    }
    pub const fn kind(self) -> &'p str {
        self.kind
    }
    pub const fn key(self) -> &'p [u8] {
        self.key
    }
    pub const fn digest(self) -> [u8; 32] {
        self.digest
    }
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DurablePhase {
    BeginRead,
    BeginWrite,
    Stage,
    Commit,
    Read,
    Write,
    Reserve,
    Resolve,
}
#[cfg(feature = "d1c-id1")]
fn durable_denied() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::Denied,
        samueldb_error::OperationPhase::Scope,
    )
}
/// Borrow of an exact original current permit. Cannot be constructed by consumers.
/// ```compile_fail
/// fn forge(p: &samueldb_core::context::DurableAttempt<'_, '_>) {
///     let _ = p.child;
/// }
/// ```
#[cfg(feature = "d1c-id1")]
pub struct DurableAttempt<'p, 'a> {
    pub(crate) identity: DurableIdentity<'p, 'a>,
    pub(crate) scope: DurableScope,
    pub(crate) original: Option<OriginalOperation<'p>>,
    pub(crate) phase: DurablePhase,
    pub(crate) dispatch_sequence: u64,
    pub(crate) gate: &'p Gate<'a>,
    pub(crate) child: ChildId,
    pub(crate) lineage: AttemptLineage<'a>,
    pub(crate) live: &'p dyn Fn() -> Result<()>,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> DurableAttempt<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn scope(&self) -> DurableScope {
        self.scope
    }
    pub const fn original(&self) -> Option<OriginalOperation<'p>> {
        self.original
    }
    pub const fn phase(&self) -> DurablePhase {
        self.phase
    }
    pub const fn sequence(&self) -> u64 {
        self.child.sequence
    }
    /// Unique checked dispatch within the original counted parent.
    pub const fn dispatch_sequence(&self) -> u64 {
        self.dispatch_sequence
    }
    pub fn validate_current(&self) -> Result<()> {
        (self.live)()?;
        self.gate.validate_operation(self.child)
    }
    pub const fn lineage(&self) -> AttemptLineage<'a> {
        self.lineage
    }
    pub fn capabilities(&self) -> Result<crate::capability::DurableCapabilities> {
        self.validate_current()?;
        Ok(crate::capability::DurableCapabilities::qualified(
            crate::version::DurableVersion::mode3(),
        ))
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
}
#[cfg(feature = "d1c-id1")]
pub struct DurableOpenPermit<'p, 'a> {
    pub(crate) identity: DurableIdentity<'p, 'a>,
    pub(crate) scope: DurableScope,
    pub(crate) lineage: AttemptLineage<'a>,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> DurableOpenPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn scope(&self) -> DurableScope {
        self.scope
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
}
#[cfg(feature = "d1c-id1")]
pub struct DurableCleanupPermit<'p, 'a> {
    pub(crate) identity: DurableIdentity<'p, 'a>,
    pub(crate) scope: DurableScope,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> DurableCleanupPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn scope(&self) -> DurableScope {
        self.scope
    }
}
