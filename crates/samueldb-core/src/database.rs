//! The checked G1-V Core ownership boundary. A host supplies the actual
//! statically reviewed EnginePort; Core cannot manufacture reads, policy grants,
//! transaction receipts, snapshots or adapter state.
//!
//! No provider callback occurs while a Core/Registry gate is held. The original
//! lease remains counted until independently attested retirement.

use crate::{
    context::{CancelPermit, CleanupPermit, OpenPermit, OperationPermit, PortPhase},
    database_builder::ValidatedOpenContext,
    database_id::{DatabaseId, InstanceIdentity},
    lifecycle::{ChildId, CloseDeadline, DrainObservation, Gate, LifecycleState},
};
use samueldb_error::{EffectDisposition, ErrorCode, G1vError, OperationPhase, Result};
use samueldb_registry::QualifiedPort;
use samueldb_resource::RequestGrant;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadMode {
    Snapshot,
    Serializable,
}

/// Observation of cancellation ordering at the original provider publication
/// gate. Neither branch is a commit receipt, an abort receipt or retry authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CancellationObservation {
    AppliedBeforePublication,
    PublicationAlreadyWon,
}

/// Inert coherent owner observation, not a pin or a token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SnapshotStamp {
    database_id: DatabaseId,
    frontier: u64,
    catalog_epoch: u64,
    scope_revision: u64,
}
impl SnapshotStamp {
    /// Inert captured owner coordinates. A stamp alone is not a pin, current
    /// admission, root publication, or receipt; owner-issued proof must retain
    /// and recheck exact instance root and scope independently.
    pub const fn from_owner(
        identity: &InstanceIdentity<'_, '_>,
        frontier: u64,
        catalog_epoch: u64,
        scope_revision: u64,
    ) -> Self {
        Self {
            database_id: identity.database_id(),
            frontier,
            catalog_epoch,
            scope_revision,
        }
    }

    pub const fn from_operation_permit(
        permit: &OperationPermit<'_, '_>,
        frontier: u64,
        catalog_epoch: u64,
        scope_revision: u64,
    ) -> Self {
        Self::from_owner(permit.identity(), frontier, catalog_epoch, scope_revision)
    }
    pub const fn database_id(self) -> DatabaseId {
        self.database_id
    }
    pub const fn frontier(self) -> u64 {
        self.frontier
    }
    pub const fn catalog_epoch(self) -> u64 {
        self.catalog_epoch
    }
    pub const fn scope_revision(self) -> u64 {
        self.scope_revision
    }
}

/// Owner genesis evidence tied to an actual borrowed Core OpenPermit. An
/// independently created inert DatabaseId (or a foreign registry's first
/// ordinal) cannot mint this observation. Only the public historical
/// SnapshotStamp may survive the open call.
pub struct OpeningObservation<'p, 'a> {
    witness: &'p InstanceIdentity<'p, 'a>,
    stamp: SnapshotStamp,
}
impl<'p, 'a> OpeningObservation<'p, 'a> {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub fn from_open_permit(
        permit: &'p OpenPermit<'p, 'a>,
        frontier: u64,
        catalog_epoch: u64,
        scope_revision: u64,
    ) -> Self {
        Self {
            witness: permit.identity(),
            stamp: SnapshotStamp {
                database_id: permit.identity().database_id(),
                frontier,
                catalog_epoch,
                scope_revision,
            },
        }
    }
}

/// Exact statically bound owner contract. This trait deliberately imports no
/// concrete semantic, policy, transaction or storage model. Implementations
/// must independently validate action/snapshot/owner grants under a scoped
/// permit, recheck current admission at their final effect boundary, and keep
/// unresolved obligations in reserved owner state. A typed error alone does
/// not attest cleanup. Owner methods must not panic.
pub trait EnginePort<'a> {
    type ReadRequest;
    type ReadResult;
    type WriteRequest;
    type WriteResult;
    type InstanceToken;
    type ReadToken;
    type WriteToken;
    type VolatileCommit;
    type VolatileAbort;

    fn initialize<'p>(
        &self,
        permit: &'p OpenPermit<'p, 'a>,
        ctx: &ValidatedOpenContext<'_, 'a, '_>,
        grant: RequestGrant<'a>,
    ) -> Result<(Self::InstanceToken, OpeningObservation<'p, 'a>)>;
    fn begin_read(
        &self,
        permit: &OperationPermit<'_, 'a>,
        instance: &Self::InstanceToken,
        mode: ReadMode,
        grant: RequestGrant<'a>,
    ) -> Result<Self::ReadToken>;
    fn begin_write(
        &self,
        permit: &OperationPermit<'_, 'a>,
        instance: &Self::InstanceToken,
        grant: RequestGrant<'a>,
    ) -> Result<Self::WriteToken>;
    fn read(
        &self,
        permit: &OperationPermit<'_, 'a>,
        token: &Self::ReadToken,
        req: Self::ReadRequest,
        grant: RequestGrant<'a>,
    ) -> Result<Self::ReadResult>;
    fn write(
        &self,
        permit: &OperationPermit<'_, 'a>,
        token: &mut Self::WriteToken,
        req: Self::WriteRequest,
        grant: RequestGrant<'a>,
    ) -> Result<Self::WriteResult>;
    fn commit(
        &self,
        permit: &OperationPermit<'_, 'a>,
        token: &mut Self::WriteToken,
        grant: RequestGrant<'a>,
    ) -> Result<Self::VolatileCommit>;
    fn end_read(&self, permit: &CleanupPermit<'_, 'a>, token: Self::ReadToken) -> Result<()>;
    fn abort_write(
        &self,
        permit: &CleanupPermit<'_, 'a>,
        token: Self::WriteToken,
    ) -> Result<Self::VolatileAbort>;
    /// Disposal-only after committed or otherwise terminal write. This must
    /// not perform an abort, reissue an effect, or change a known receipt.
    fn drain_write(&self, permit: &CleanupPermit<'_, 'a>, token: Self::WriteToken) -> Result<()>;
    fn close_admission(
        &self,
        permit: &CleanupPermit<'_, 'a>,
        instance: &Self::InstanceToken,
        deadline: CloseDeadline,
    ) -> Result<DrainObservation>;
    fn retire_instance(
        &self,
        permit: &CleanupPermit<'_, 'a>,
        instance: &Self::InstanceToken,
        deadline: CloseDeadline,
    ) -> Result<DrainObservation>;

    /// Cancel the independently borrowed exact original writer child. A real
    /// qualified adapter must check this permit and linearize at its publication
    /// gate; unsupported adapters fail closed. No cleanup authority is created.
    fn cancel_writer(
        &self,
        _permit: &CancelPermit<'_, 'a>,
        _instance: &Self::InstanceToken,
    ) -> Result<CancellationObservation> {
        Err(G1vError::refusal(
            ErrorCode::Unsupported,
            OperationPhase::Admission,
        ))
    }

    /// Failed initialize has no public token. Its owner alone may prove the
    /// exact provisional instance was never retained or is now drained.
    fn failed_initialize_drain(&self, _permit: &CleanupPermit<'_, 'a>) -> Result<DrainObservation> {
        Ok(DrainObservation::DrainIncomplete)
    }
    /// Failed Begin likewise does not automatically release the counted child.
    fn failed_begin_drain(
        &self,
        _permit: &CleanupPermit<'_, 'a>,
        _instance: &Self::InstanceToken,
    ) -> Result<DrainObservation> {
        Ok(DrainObservation::DrainIncomplete)
    }
}

/// Closed native class labels, private and non-serializing.
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Q0BindingClass {
    Projection,
    Aggregate,
    Grouped,
    Ordered,
    Join,
    #[cfg(feature = "k1-read-extension")]
    Point,
}
#[cfg(feature = "q0-read-extension")]
impl Q0BindingClass {
    pub(crate) const fn is_point(self) -> bool {
        #[cfg(feature = "k1-read-extension")]
        {
            matches!(self, Self::Point)
        }
        #[cfg(not(feature = "k1-read-extension"))]
        {
            false
        }
    }
}

/// Native owner-supplied clock and pinned cut projection. Not a standalone
/// authorization witness. Core accepts it only from the original statically
/// reviewed live adapter, and samples the same cell under its final gate.
#[cfg(feature = "q0-read-extension")]
pub struct Q0Binding<'p> {
    stamp: SnapshotStamp,
    clock: &'p samueldb_resource::SyntheticClock,
    deadlines: samueldb_resource::Deadlines,
    observed_tick: u64,
    observer: Option<&'p crate::SyntheticQ0ReleaseObserver>,
    class: Q0BindingClass,
}
#[cfg(feature = "q0-read-extension")]
impl<'p> Q0Binding<'p> {
    pub const fn from_owner(
        stamp: SnapshotStamp,
        clock: &'p samueldb_resource::SyntheticClock,
        deadlines: samueldb_resource::Deadlines,
        observed_tick: u64,
    ) -> Self {
        Self {
            stamp,
            clock,
            deadlines,
            observed_tick,
            observer: None,
            class: Q0BindingClass::Projection,
        }
    }

    /// The exact reviewed aggregate adapter supplies this disjoint inert
    /// binding class instead of the projection constructor. The owner and
    /// Core still independently check original permit, scope, cut and clock.
    pub const fn from_aggregate_owner(
        stamp: SnapshotStamp,
        clock: &'p samueldb_resource::SyntheticClock,
        deadlines: samueldb_resource::Deadlines,
        observed_tick: u64,
    ) -> Self {
        Self {
            class: Q0BindingClass::Aggregate,
            ..Self::from_owner(stamp, clock, deadlines, observed_tick)
        }
    }

    /// The independently reviewed grouped reference supplies its distinct
    /// inert class; original scope, permit, pinned cut and clock still apply.
    pub const fn from_grouped_owner(
        stamp: SnapshotStamp,
        clock: &'p samueldb_resource::SyntheticClock,
        deadlines: samueldb_resource::Deadlines,
        observed_tick: u64,
    ) -> Self {
        Self {
            class: Q0BindingClass::Grouped,
            ..Self::from_owner(stamp, clock, deadlines, observed_tick)
        }
    }

    /// The independently reviewed ordered reference supplies its distinct
    /// inert class; original scope, permit, pinned cut and clock still apply.
    pub const fn from_ordered_owner(
        stamp: SnapshotStamp,
        clock: &'p samueldb_resource::SyntheticClock,
        deadlines: samueldb_resource::Deadlines,
        observed_tick: u64,
    ) -> Self {
        Self {
            class: Q0BindingClass::Ordered,
            ..Self::from_owner(stamp, clock, deadlines, observed_tick)
        }
    }

    /// Same original pinned owner; distinct reviewed two-role join class.
    pub const fn from_join_owner(
        stamp: SnapshotStamp,
        clock: &'p samueldb_resource::SyntheticClock,
        deadlines: samueldb_resource::Deadlines,
        observed_tick: u64,
    ) -> Self {
        Self {
            class: Q0BindingClass::Join,
            ..Self::from_owner(stamp, clock, deadlines, observed_tick)
        }
    }

    /// Same original pinned owner, independently selected private point kind.
    #[cfg(feature = "k1-read-extension")]
    pub const fn from_point_owner(
        stamp: SnapshotStamp,
        clock: &'p samueldb_resource::SyntheticClock,
        deadlines: samueldb_resource::Deadlines,
        observed_tick: u64,
    ) -> Self {
        Self {
            class: Q0BindingClass::Point,
            ..Self::from_owner(stamp, clock, deadlines, observed_tick)
        }
    }

    pub(crate) const fn class(&self) -> Q0BindingClass {
        self.class
    }

    fn matches_reviewed_class(
        &self,
        capabilities: crate::capability::EffectiveCapabilities,
    ) -> bool {
        match self.class {
            Q0BindingClass::Projection => capabilities.is_q0_projection_reference(),
            Q0BindingClass::Aggregate => capabilities.is_q0_aggregate_reference(),
            Q0BindingClass::Grouped => capabilities.is_q0_grouped_reference(),
            Q0BindingClass::Ordered => capabilities.is_q0_ordered_reference(),
            Q0BindingClass::Join => capabilities.is_q0_join_reference(),
            #[cfg(feature = "k1-read-extension")]
            Q0BindingClass::Point => capabilities.is_k1_point_reference(),
        }
    }

    pub(crate) const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub(crate) const fn clock(&self) -> &'p samueldb_resource::SyntheticClock {
        self.clock
    }
    pub(crate) const fn deadlines(&self) -> samueldb_resource::Deadlines {
        self.deadlines
    }
    pub fn with_synthetic_observer(
        mut self,
        observer: &'p crate::SyntheticQ0ReleaseObserver,
    ) -> Self {
        self.observer = Some(observer);
        self
    }
    pub(crate) const fn observer(&self) -> Option<&'p crate::SyntheticQ0ReleaseObserver> {
        self.observer
    }
    pub(crate) const fn observed_tick(&self) -> u64 {
        self.observed_tick
    }
}

/// The optional default-off, static owner extension. Ordinary adapter
/// implementations and callers cannot invoke it with invented credentials.
/// Only the stored qualified adapter receives the original private read token
/// and Core-issued attempt. No caller-supplied evaluator or callback exists.
#[cfg(feature = "q0-read-extension")]
pub trait Q0EnginePort<'a>: EnginePort<'a> {
    type Q0Request<'q>
    where
        'a: 'q,
        Self: 'q;
    type Q0Backing;
    fn q0_binding<'p>(
        &'p self,
        permit: &OperationPermit<'_, 'a>,
        token: &Self::ReadToken,
        grant: &RequestGrant<'a>,
    ) -> Result<Q0Binding<'p>>;
    fn stage_q0<'q>(
        &self,
        permit: &OperationPermit<'_, 'a>,
        token: &Self::ReadToken,
        request: Self::Q0Request<'q>,
        attempt: &mut crate::Q0AttemptPermit<'_, 'a>,
        grant: RequestGrant<'a>,
    ) -> Result<crate::Q0Staged<'a, Self::Q0Backing>>
    where
        'a: 'q,
        Self: 'q;
    /// Dispose exact unpublished result and nested backing after the Core
    /// gate unlocks. Failed disposal cannot attest successful query cleanup.
    fn dispose_q0(
        &self,
        buffer: samueldb_resource::ChargedBuffer<'a, Self::Q0Backing>,
    ) -> Result<()>;
}

#[must_use]
pub struct DatabaseHandle<'h, 'a, 'c, P: EnginePort<'a>> {
    context: ValidatedOpenContext<'h, 'a, 'c>,
    id: DatabaseId,
    opening_stamp: SnapshotStamp,
    instance: P::InstanceToken,
    adapter: &'h P,
    lease: Mutex<Option<QualifiedPort<'h, 'a, P>>>,
    gate: Gate<'a>,
}
#[must_use]
pub struct ReadTxn<'d, 'h, 'a, 'c, P: EnginePort<'a>> {
    db: &'d DatabaseHandle<'h, 'a, 'c, P>,
    key: ChildId,
    token: Option<P::ReadToken>,
}
#[derive(Clone, Copy, Eq, PartialEq)]
enum WriteState {
    Active,
    Terminal,
}
#[must_use]
pub struct WriteTxn<'d, 'h, 'a, 'c, P: EnginePort<'a>> {
    db: &'d DatabaseHandle<'h, 'a, 'c, P>,
    key: ChildId,
    token: Option<P::WriteToken>,
    state: WriteState,
    cancellation_issued: bool,
}

/// Move-only cancellation right borrowing the original database independently
/// of its writer wrapper. Holding it is not a pin, grant or cleanup obligation.
/// ```compile_fail
/// use samueldb_core::{EnginePort, WriterCancel};
/// fn duplicate<'d, 'h, 'a, 'c, P: EnginePort<'a>>(c: &WriterCancel<'d, 'h, 'a, 'c, P>) {
///     let _: WriterCancel<'d, 'h, 'a, 'c, P> = c.clone();
/// }
/// ```
#[must_use]
pub struct WriterCancel<'d, 'h, 'a, 'c, P: EnginePort<'a>> {
    db: &'d DatabaseHandle<'h, 'a, 'c, P>,
    key: ChildId,
}
fn unavailable() -> G1vError {
    G1vError::unavailable_fence(OperationPhase::Cleanup)
}
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}

/// Explicit unused pending release only. An adopted or unobservable lease is
/// not safe to dispose simply because a token was presented to open.
fn fail_before_initialize<P>(port: &mut QualifiedPort<'_, '_, P>, err: G1vError) -> G1vError {
    if !matches!(port.is_pending(), Ok(true)) {
        return unavailable();
    }
    match port.release_after_owner_drain().and_then(|l| l.settle()) {
        Ok(()) => err,
        Err(_) => unavailable(),
    }
}

pub fn open_volatile<'h, 'a, 'c, P: EnginePort<'a>>(
    context: ValidatedOpenContext<'h, 'a, 'c>,
    mut port: QualifiedPort<'h, 'a, P>,
    mut grant: RequestGrant<'a>,
) -> Result<DatabaseHandle<'h, 'a, 'c, P>> {
    if !cfg!(feature = "g1-v") {
        return Err(fail_before_initialize(
            &mut port,
            G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Admission),
        ));
    }
    let validated = (|| {
        let offer = context.capabilities().offer();
        if port.generation() != offer.generation()
            || port.descriptor() != offer.descriptor()
            || port.scope() != context.local().scope()
        {
            return Err(denied());
        }
        context.version().check_same_descriptor(port.descriptor())?;
        port.validate_pending_for_initialize(context.view())?;
        if !port.same_ledger(&grant)? {
            return Err(denied());
        }
        if !grant.held().fits(context.ceiling()) {
            return Err(G1vError::budget_exceeded(OperationPhase::Admission));
        }
        let gate = Gate::new(&mut grant, context.child_capacity())?;
        // Recheck pending after allocating only Core's charged private book.
        port.validate_pending_for_initialize(context.view())?;
        let adapter = port.adapter_after_live_validation()?;
        Ok((adapter, gate))
    })();
    let (adapter, gate) = match validated {
        Ok(v) => v,
        Err(e) => return Err(fail_before_initialize(&mut port, e)),
    };
    let id = DatabaseId::from_lease_sequence(port.instance_sequence());
    let identity = || InstanceIdentity::new(context.view(), id, context.local().scope());
    let open_permit = OpenPermit::new(identity(), context.local(), grant.held());
    let (instance, observation) = match adapter.initialize(&open_permit, &context, grant) {
        Ok(v) => v,
        Err(e) => {
            let cleanup = CleanupPermit::new(identity(), context.local(), None);
            if !matches!(
                adapter.failed_initialize_drain(&cleanup),
                Ok(DrainObservation::Closed)
            ) {
                // Counted lease remains, owner retains unresolved backing.
                return Err(unavailable());
            }
            return Err(fail_before_initialize(&mut port, e));
        }
    };
    let stamp = observation.stamp;
    let genesis_ok = observation.witness.same_instance(&identity())
        && stamp.database_id() == id
        && stamp.frontier() == 0
        && stamp.catalog_epoch() == 0
        && stamp.scope_revision() == context.local().scope_revision();
    let adopted = if genesis_ok {
        port.adopt_pending(context.view())
    } else {
        Err(G1vError::refusal(
            ErrorCode::Corrupt,
            OperationPhase::Validation,
        ))
    };
    if let Err(e) = adopted {
        let cleanup = CleanupPermit::new(identity(), context.local(), None);
        let fenced = adapter.close_admission(&cleanup, &instance, CloseDeadline::Immediate);
        let drained = if fenced.is_ok() {
            adapter.retire_instance(&cleanup, &instance, CloseDeadline::Immediate)
        } else {
            Err(unavailable())
        };
        if matches!(drained, Ok(DrainObservation::Closed)) {
            // Retirement attested exact original provisional owner, never replacement.
            drop(instance);
            return Err(fail_before_initialize(&mut port, e));
        }
        // Unresolved original instance obligations remain with the trusted adapter.
        // Do not release its counted pending lease or claim disposal.
        return Err(unavailable());
    }
    Ok(DatabaseHandle {
        context,
        id,
        opening_stamp: stamp,
        instance,
        adapter,
        lease: Mutex::new(Some(port)),
        gate,
    })
}

impl<'h, 'a, 'c, P: EnginePort<'a>> DatabaseHandle<'h, 'a, 'c, P> {
    pub fn identity(&self) -> InstanceIdentity<'h, 'a> {
        InstanceIdentity::new(self.context.view(), self.id, self.context.local().scope())
    }
    /// Historical genesis observation, not a current root lookup or status.
    pub const fn opening_stamp(&self) -> SnapshotStamp {
        self.opening_stamp
    }
    pub fn lifecycle(&self) -> LifecycleState {
        self.gate.state()
    }
    pub fn effective_capabilities(&self) -> crate::capability::EffectiveCapabilities {
        self.context.capabilities().effective()
    }
    pub fn opening_descriptor(&self) -> Result<crate::database_descriptor::DatabaseDescriptor> {
        self.gate.ready()?;
        crate::database_descriptor::DatabaseDescriptor::from_owner_cut(
            self.id,
            self.context.local().scope(),
            self.context.capabilities().effective(),
            crate::database_descriptor::DescriptorLifecycle::Open,
            crate::database_descriptor::OwnerCutObservation {
                frontier: Some(self.opening_stamp.frontier()),
                catalog_epoch: Some(self.opening_stamp.catalog_epoch()),
                durable_frontier: None,
            },
        )
    }
    fn grant(&self, grant: &RequestGrant<'a>) -> Result<()> {
        self.gate.ready()?;
        if !grant.held().fits(self.context.ceiling()) {
            return Err(G1vError::budget_exceeded(OperationPhase::Admission));
        }
        let lease = self.lease.lock().map_err(|_| unavailable())?;
        let port = lease.as_ref().ok_or_else(unavailable)?;
        if !port.same_ledger(grant)? {
            return Err(denied());
        }
        // Validate original live adopted lease, no provider call in this lock.
        port.adapter_after_live_validation()?;
        Ok(())
    }
    fn operation(
        &self,
        key: ChildId,
        phase: PortPhase,
        grant: &RequestGrant<'a>,
    ) -> Result<OperationPermit<'_, 'a>> {
        self.grant(grant)?;
        self.gate.validate_operation(key)?;
        Ok(OperationPermit::new(
            self.identity(),
            self.context.local(),
            phase,
            &self.gate,
            key,
            grant.held(),
        ))
    }
    fn check_cancel_authority(&self, key: ChildId) -> Result<()> {
        self.gate.validate_cancel(key)?;
        {
            let lease = self.lease.lock().map_err(|_| unavailable())?;
            let port = lease.as_ref().ok_or_else(unavailable)?;
            port.adapter_after_live_validation()?;
        }
        self.gate.validate_cancel(key)
    }
    fn cleanup(&self, key: Option<ChildId>) -> CleanupPermit<'_, 'a> {
        CleanupPermit::new(self.identity(), self.context.local(), key)
    }
    fn cleanup_result<T>(&self, id: ChildId, result: Result<T>) -> Result<T> {
        match result {
            Ok(value) => {
                self.gate.finish_child(id)?;
                Ok(value)
            }
            Err(err) => {
                self.gate.unresolved(id);
                Err(err)
            }
        }
    }
    fn failed_begin(&self, id: ChildId, err: G1vError) -> G1vError {
        // A provider fence and cleanup of this provisional child are separate
        // owner observations. Even when that child never retained a pin, the
        // originating instance must stop advertising Ready immediately.
        if err.disposition() == EffectDisposition::FencedUnavailable {
            self.gate.fence();
        }
        if matches!(
            self.adapter
                .failed_begin_drain(&self.cleanup(Some(id)), &self.instance),
            Ok(DrainObservation::Closed)
        ) && self.gate.finish_child(id).is_ok()
        {
            return err;
        }
        self.gate.unresolved(id);
        unavailable()
    }
    pub fn begin_read(
        &self,
        mode: ReadMode,
        mut grant: RequestGrant<'a>,
    ) -> Result<ReadTxn<'_, 'h, 'a, 'c, P>> {
        self.grant(&grant)?;
        let id = self.gate.reserve_child(&mut grant)?;
        let permit = match self.operation(id, PortPhase::BeginRead, &grant) {
            Ok(p) => p,
            Err(e) => {
                self.gate.finish_child(id)?;
                return Err(e);
            }
        };
        let token = match self
            .adapter
            .begin_read(&permit, &self.instance, mode, grant)
        {
            Ok(t) => t,
            Err(e) => return Err(self.failed_begin(id, e)),
        };
        if let Err(e) = self.gate.activate(id) {
            self.cleanup_result(id, self.adapter.end_read(&self.cleanup(Some(id)), token))?;
            return Err(e);
        }
        Ok(ReadTxn {
            db: self,
            key: id,
            token: Some(token),
        })
    }
    pub fn begin_write(&self, mut grant: RequestGrant<'a>) -> Result<WriteTxn<'_, 'h, 'a, 'c, P>> {
        self.grant(&grant)?;
        let id = self.gate.reserve_child(&mut grant)?;
        let permit = match self.operation(id, PortPhase::BeginWrite, &grant) {
            Ok(p) => p,
            Err(e) => {
                self.gate.finish_child(id)?;
                return Err(e);
            }
        };
        let token = match self.adapter.begin_write(&permit, &self.instance, grant) {
            Ok(t) => t,
            Err(e) => return Err(self.failed_begin(id, e)),
        };
        if let Err(e) = self.gate.activate(id) {
            self.cleanup_result(id, self.adapter.abort_write(&self.cleanup(Some(id)), token))?;
            return Err(e);
        }
        Ok(WriteTxn {
            db: self,
            key: id,
            token: Some(token),
            state: WriteState::Active,
            cancellation_issued: false,
        })
    }
    /// Admission closes first even with live borrowed children. Only owner
    /// attested complete retirement permits release of the original registry lease.
    pub fn close(&self, deadline: CloseDeadline) -> Result<DrainObservation> {
        if !self.gate.begin_close()? {
            return if self.gate.state() == LifecycleState::Closed {
                Ok(DrainObservation::Closed)
            } else {
                Ok(DrainObservation::DrainIncomplete)
            };
        }
        let result = self.close_owned(deadline);
        let closed = matches!(result, Ok(DrainObservation::Closed));
        if result.is_err() {
            self.gate.fence();
        }
        self.gate.end_close(closed);
        result
    }
    fn close_owned(&self, deadline: CloseDeadline) -> Result<DrainObservation> {
        let permit = self.cleanup(None);
        if !self.gate.notified()? {
            self.adapter
                .close_admission(&permit, &self.instance, deadline)?;
            self.gate.set_notified()?;
        }
        if self.gate.active_children()? {
            return Ok(DrainObservation::DrainIncomplete);
        }
        if self
            .adapter
            .retire_instance(&permit, &self.instance, deadline)?
            != DrainObservation::Closed
        {
            return Ok(DrainObservation::DrainIncomplete);
        }
        self.gate.release_resolved_children()?;
        let mut port = self
            .lease
            .lock()
            .map_err(|_| unavailable())?
            .take()
            .ok_or_else(unavailable)?;
        let returned = match port.release_after_owner_drain() {
            Ok(l) => l,
            Err(e) => {
                *self.lease.lock().map_err(|_| unavailable())? = Some(port);
                return Err(e);
            }
        };
        returned.settle()?;
        Ok(DrainObservation::Closed)
    }
}
impl<'a, P: EnginePort<'a>> Drop for DatabaseHandle<'_, 'a, '_, P> {
    fn drop(&mut self) {
        // Explicit close reports the result. Drop does not invent it and must
        // not panic; original registry record survives unproved drain.
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.close(CloseDeadline::Immediate)
        }));
    }
}

impl<'a, P: EnginePort<'a>> ReadTxn<'_, '_, 'a, '_, P> {
    pub fn read(&self, req: P::ReadRequest, grant: RequestGrant<'a>) -> Result<P::ReadResult> {
        let token = self.token.as_ref().ok_or_else(denied)?;
        let permit = self.db.operation(self.key, PortPhase::Read, &grant)?;
        let result = self.db.adapter.read(&permit, token, req, grant);
        if result.is_ok() {
            permit.validate_current()?;
        }
        if matches!(&result,Err(e) if e.disposition()==EffectDisposition::FencedUnavailable) {
            self.db.gate.fence();
        }
        result
    }
    pub fn end(mut self) -> Result<()> {
        self.end_owned()
    }
    fn end_owned(&mut self) -> Result<()> {
        if self.token.is_some() {
            if let Err(e) = self.db.gate.validate_cleanup(self.key) {
                self.db.gate.unresolved(self.key);
                return Err(e);
            }
        }
        if let Some(token) = self.token.take() {
            self.db.cleanup_result(
                self.key,
                self.db
                    .adapter
                    .end_read(&self.db.cleanup(Some(self.key)), token),
            )
        } else {
            Ok(())
        }
    }
}
/// A complete typed query borrows this exact original ReadTxn; it cannot be
/// consumed by End while that borrow is live. No raw scan or provider token is
/// returned. Core runtime still checks the Q0-specific live capability.
///
/// ```compile_fail
/// use samueldb_core::{ReadTxn, Q0EnginePort};
/// fn consume_parent_while_borrowed<'d,'h,'a,'c,P:Q0EnginePort<'a>>(
///     read: ReadTxn<'d,'h,'a,'c,P>,
/// ) {
///     let borrowed = &read;
///     let _ = read.end();
///     let _still_live = borrowed;
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
impl<'d, 'h, 'a, 'c, P: Q0EnginePort<'a>> ReadTxn<'d, 'h, 'a, 'c, P> {
    /// Pre-register the original one-shot attempt against this exact borrowed
    /// read and its existing adapter, before dispatch. No provider member
    /// borrow opens here. The independently movable cancellation-only right
    /// cannot target this original read's successor or another database.
    pub fn prepare_q0<'r>(
        &'r self,
        mut grant: RequestGrant<'a>,
    ) -> Result<(Q0Execution<'r, 'd, 'h, 'a, 'c, P>, crate::Q0Cancel<'d, 'a>)> {
        let token = self.token.as_ref().ok_or_else(denied)?;
        let permit = self.db.operation(self.key, PortPhase::Read, &grant)?;
        let capabilities = self.db.context.capabilities().effective();
        if !capabilities.supports(crate::capability::Capability::TypedQuery) {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ));
        }
        let binding = match self.db.adapter.q0_binding(&permit, token, &grant) {
            Ok(b) => b,
            Err(e) => {
                if e.disposition() == EffectDisposition::FencedUnavailable {
                    self.db.gate.fence();
                }
                return Err(e);
            }
        };
        // Even equal fingerprints of another specialization cannot authorize
        // this concrete adapter class. Refuse before registration, a physical
        // member borrow, or any output-bearing stage.
        if !binding.matches_reviewed_class(capabilities) {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ));
        }
        let registration =
            permit.register_unstarted_q0_class(binding.stamp(), binding.class(), &mut grant)?;
        if let Err(e) = registration.check_binding(&binding) {
            registration.cancel_unstarted()?;
            return Err(e);
        }
        let (attempt_grant, lineage) = match grant.split_attempt(grant.held()) {
            Ok(pair) => pair,
            Err(e) => {
                registration.cancel_unstarted()?;
                return Err(e);
            }
        };
        // Parent grant now holds no charged extent; settle explicitly before
        // handing out either capability.
        if grant.release_checked().is_err() {
            let _ = attempt_grant.release_checked();
            return Err(unavailable());
        }
        let cancel = match self.db.gate.issue_q0_cancel(&registration) {
            Ok(cancel) => cancel,
            Err(e) => {
                attempt_grant.release_checked()?;
                registration.cancel_unstarted()?;
                return Err(e);
            }
        };
        Ok((
            Q0Execution {
                read: self,
                permit,
                binding,
                registration: Some(registration),
                grant: Some(attempt_grant),
                lineage,
            },
            cancel,
        ))
    }

    /// Existing one-shot surface remains unchanged. It internally registers
    /// and executes, without exporting the cancellation right.
    pub fn query_q0<'q>(
        &self,
        request: P::Q0Request<'q>,
        grant: RequestGrant<'a>,
    ) -> Result<samueldb_resource::ChargedBuffer<'a, P::Q0Backing>>
    where
        'a: 'q,
        P: 'q,
    {
        let (ticket, _cancel) = self.prepare_q0(grant)?;
        ticket.execute(request)
    }
}

/// One unstarted, move-only, pre-registered execution right. Carries the
/// original read borrow, budget and adapter binding, not a user-supplied
/// adapter or transaction. Drop before execute proves no scan was started.
///
/// ```compile_fail
/// use samueldb_core::{Q0Execution,Q0EnginePort};
/// fn clone_execution<'r,'d,'h,'a,'c,P:Q0EnginePort<'a>>(
///     ticket: &Q0Execution<'r,'d,'h,'a,'c,P>,
/// ) {
///     let _: Q0Execution<'r,'d,'h,'a,'c,P> = ticket.clone();
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct Q0Execution<'r, 'd, 'h, 'a, 'c, P: Q0EnginePort<'a>> {
    read: &'r ReadTxn<'d, 'h, 'a, 'c, P>,
    permit: OperationPermit<'r, 'a>,
    binding: Q0Binding<'r>,
    registration: Option<crate::lifecycle::Q0Registration<'r, 'a>>,
    grant: Option<RequestGrant<'a>>,
    lineage: samueldb_resource::AttemptLineage<'a>,
}

#[cfg(feature = "q0-read-extension")]
impl<'a, P: Q0EnginePort<'a>> Q0Execution<'_, '_, '_, 'a, '_, P> {
    /// Single dispatch against the already held original read, after checking
    /// cancellation and current actual clock again. The ticket is consumed.
    pub fn execute<'q>(
        mut self,
        request: P::Q0Request<'q>,
    ) -> Result<samueldb_resource::ChargedBuffer<'a, P::Q0Backing>>
    where
        'a: 'q,
        P: 'q,
    {
        let token = self.read.token.as_ref().ok_or_else(denied)?;
        let registration = self.registration.take().ok_or_else(unavailable)?;
        let grant = self.grant.take().ok_or_else(unavailable)?;
        if let Err(e) = registration.check_binding(&self.binding) {
            grant.release_checked()?;
            registration.cancel_unstarted()?;
            return Err(e);
        }
        let mut attempt = registration.make_attempt(&self.permit, &self.binding, self.lineage);
        let staged =
            self.read
                .db
                .adapter
                .stage_q0(&self.permit, token, request, &mut attempt, grant);
        match staged {
            Ok(candidate) => registration.finish(attempt, candidate, &self.binding, |buffer| {
                self.read.db.adapter.dispose_q0(buffer)
            }),
            Err(e) => {
                if attempt.known_clean() {
                    registration.cancel_unstarted()?;
                } else {
                    drop(registration);
                    return Err(unavailable());
                }
                if e.disposition() == EffectDisposition::FencedUnavailable {
                    self.read.db.gate.fence();
                }
                Err(e)
            }
        }
    }
}
#[cfg(feature = "q0-read-extension")]
impl<'a, P: Q0EnginePort<'a>> Drop for Q0Execution<'_, '_, '_, 'a, '_, P> {
    fn drop(&mut self) {
        // Both original holds remain here only before dispatch. Known no-borrow
        // cleanup is explicit; a failed accounting release must leave the
        // registration unresolved/fenced instead of inventing clean disposal.
        if let Some(registration) = self.registration.take() {
            match self.grant.take() {
                Some(grant) => {
                    if grant.release_checked().is_ok() {
                        let _ = registration.cancel_unstarted();
                    } else {
                        drop(registration);
                    }
                }
                None => {
                    drop(registration);
                }
            }
        }
    }
}

impl<'a, P: EnginePort<'a>> Drop for ReadTxn<'_, '_, 'a, '_, P> {
    fn drop(&mut self) {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.end_owned())).is_err() {
            self.db.gate.unresolved(self.key);
        }
    }
}

impl<'d, 'h, 'a, 'c, P: EnginePort<'a>> WriteTxn<'d, 'h, 'a, 'c, P> {
    /// Issue one cancellation-only right from this original active writer.
    /// Its lifetime borrows the database, not the mutable writer wrapper, so
    /// an independent scoped caller may race the actual publication gate.
    pub fn request_cancel(&mut self) -> Result<WriterCancel<'d, 'h, 'a, 'c, P>> {
        if self.state != WriteState::Active || self.token.is_none() || self.cancellation_issued {
            return Err(denied());
        }
        self.db.check_cancel_authority(self.key)?;
        self.cancellation_issued = true;
        Ok(WriterCancel {
            db: self.db,
            key: self.key,
        })
    }

    pub fn write(
        &mut self,
        req: P::WriteRequest,
        grant: RequestGrant<'a>,
    ) -> Result<P::WriteResult> {
        if self.state != WriteState::Active {
            return Err(denied());
        }
        let token = self.token.as_mut().ok_or_else(denied)?;
        let permit = self.db.operation(self.key, PortPhase::Write, &grant)?;
        let result = self.db.adapter.write(&permit, token, req, grant);
        if result.is_ok() {
            if let Err(e) = permit.validate_current() {
                self.state = WriteState::Terminal;
                return Err(e);
            }
        }
        if let Err(e) = &result {
            if e.disposition() == EffectDisposition::FencedUnavailable {
                self.db.gate.fence();
                self.state = WriteState::Terminal;
            } else if matches!(
                e.code(),
                ErrorCode::Cancelled | ErrorCode::Deadline | ErrorCode::Expired
            ) {
                self.state = WriteState::Terminal;
            }
        }
        result
    }
    pub fn commit(&mut self, grant: RequestGrant<'a>) -> Result<P::VolatileCommit> {
        if self.state != WriteState::Active {
            return Err(denied());
        }
        let token = self.token.as_mut().ok_or_else(denied)?;
        let permit = self.db.operation(self.key, PortPhase::Commit, &grant)?;
        let result = self.db.adapter.commit(&permit, token, grant);
        self.state = WriteState::Terminal;
        if matches!(&result,Err(e) if e.disposition()==EffectDisposition::FencedUnavailable) {
            self.db.gate.fence();
        }
        result
    }
    pub fn abort(mut self) -> Result<P::VolatileAbort> {
        if self.state != WriteState::Active {
            return Err(denied());
        }
        self.db.gate.validate_cleanup(self.key)?;
        let token = self.token.take().ok_or_else(denied)?;
        self.db.cleanup_result(
            self.key,
            self.db
                .adapter
                .abort_write(&self.db.cleanup(Some(self.key)), token),
        )
    }
    /// Explicit disposal-only after commit/terminal refusal. A known commit
    /// receipt returned earlier is never replaced with a cleanup result.
    pub fn end_committed(mut self) -> Result<()> {
        if self.state != WriteState::Terminal {
            return Err(denied());
        }
        self.drain_owned()
    }
    fn drain_owned(&mut self) -> Result<()> {
        if self.token.is_some() {
            if let Err(e) = self.db.gate.validate_cleanup(self.key) {
                self.db.gate.unresolved(self.key);
                return Err(e);
            }
        }
        if let Some(token) = self.token.take() {
            let result = match self.state {
                WriteState::Active => self
                    .db
                    .adapter
                    .abort_write(&self.db.cleanup(Some(self.key)), token)
                    .map(|_| ()),
                WriteState::Terminal => self
                    .db
                    .adapter
                    .drain_write(&self.db.cleanup(Some(self.key)), token),
            };
            self.db.cleanup_result(self.key, result)
        } else {
            Ok(())
        }
    }
}
impl<'a, P: EnginePort<'a>> WriterCancel<'_, '_, 'a, '_, P> {
    /// Consumes the original right; no owner callback under a Core gate or
    /// lease guard. The real provider resolves cancellation vs publication
    /// at its one actual publication gate while the original writer is live.
    pub fn cancel(self) -> Result<CancellationObservation> {
        self.db.check_cancel_authority(self.key)?;
        let permit = CancelPermit::new(
            self.db.identity(),
            self.db.context.local(),
            &self.db.gate,
            self.key,
        );
        let result = self.db.adapter.cancel_writer(&permit, &self.db.instance);
        if matches!(&result, Err(e) if e.disposition()==EffectDisposition::FencedUnavailable) {
            self.db.gate.fence();
        }
        // Do not recheck the gate after a proved provider decision: a later
        // close/drain must not rewrite the actual observed order.
        result
    }
}

impl<'a, P: EnginePort<'a>> Drop for WriteTxn<'_, '_, 'a, '_, P> {
    fn drop(&mut self) {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.drain_owned())).is_err() {
            self.db.gate.unresolved(self.key);
        }
    }
}

#[cfg(all(test, feature = "g1-v"))]
mod tests {
    use super::*;
    use crate::{
        capability::{Capability, CapabilityRequest},
        context::{LocalContext, Namespace, SyntheticPrincipal},
        database_builder::DatabaseBuilder,
        lifecycle::{required_child_book_bytes, required_child_retained_bytes},
    };
    use samueldb_registry::{
        ActiveBinding, Descriptor, LocalScope, Registry, RegistryView, ReviewedStaticRecord, Role,
        SemanticEvidence,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    #[derive(Default)]
    struct Counters {
        opens: u64,
        begins: u64,
        reads: u64,
        writes: u64,
        published: u64,
        aborts: u64,
        drained: u64,
        read_pins: u64,
        writer: bool,
        closed: bool,
        retire_calls: u64,
        bad_genesis: bool,
        fail_end: bool,
        fail_init: bool,
    }
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Barrier,
    };
    struct Fixture(
        Mutex<Counters>,
        AtomicBool,
        Barrier,
        Barrier,
        AtomicBool,
        Barrier,
        Barrier,
        #[cfg(feature = "q0-read-extension")] std::sync::atomic::AtomicU8,
        #[cfg(feature = "q0-read-extension")] samueldb_resource::SyntheticClock,
    );
    impl Default for Fixture {
        fn default() -> Self {
            Self(
                Mutex::new(Counters::default()),
                AtomicBool::new(false),
                Barrier::new(2),
                Barrier::new(2),
                AtomicBool::new(false),
                Barrier::new(2),
                Barrier::new(2),
                #[cfg(feature = "q0-read-extension")]
                std::sync::atomic::AtomicU8::new(0),
                #[cfg(feature = "q0-read-extension")]
                samueldb_resource::SyntheticClock::new(1),
            )
        }
    }
    struct Inst(DatabaseId);
    struct Read(DatabaseId);
    struct Write {
        id: DatabaseId,
        committed: bool,
    }
    impl Fixture {
        fn state(&self) -> std::sync::MutexGuard<'_, Counters> {
            self.0.lock().unwrap()
        }
        fn permit(p: &OperationPermit<'_, '_>, id: DatabaseId, phase: PortPhase) -> Result<()> {
            if p.identity().database_id() != id || p.phase() != phase {
                return Err(denied());
            }
            p.validate_current()
        }
        fn cleanup(p: &CleanupPermit<'_, '_>, id: DatabaseId, child: bool) -> Result<()> {
            if p.identity().database_id() != id
                || p.phase() != PortPhase::Cleanup
                || child != p.admitted_child().is_some()
            {
                return Err(denied());
            }
            Ok(())
        }
    }
    impl<'a> EnginePort<'a> for Fixture {
        type ReadRequest = u64;
        type ReadResult = u64;
        type WriteRequest = u64;
        type WriteResult = u64;
        type InstanceToken = Inst;
        type ReadToken = Read;
        type WriteToken = Write;
        type VolatileCommit = u64;
        type VolatileAbort = ();
        fn initialize<'p>(
            &self,
            p: &'p OpenPermit<'p, 'a>,
            _ctx: &ValidatedOpenContext<'_, 'a, '_>,
            g: RequestGrant<'a>,
        ) -> Result<(Inst, OpeningObservation<'p, 'a>)> {
            let cleanup = p.cleanup_projection();
            assert!(cleanup.identity().same_instance(p.identity()));
            assert_eq!(cleanup.phase(), PortPhase::Cleanup);
            assert_eq!(cleanup.admitted_child(), None);
            let mut s = self.state();
            s.opens += 1;
            if s.fail_init {
                return Err(unavailable());
            }
            let wrong = s.bad_genesis;
            drop(s);
            if self.1.load(Ordering::SeqCst) {
                self.2.wait();
                self.3.wait();
            }
            g.release_checked()?;
            Ok((
                Inst(p.identity().database_id()),
                OpeningObservation::from_open_permit(
                    p,
                    u64::from(wrong),
                    0,
                    p.local().scope_revision(),
                ),
            ))
        }
        fn begin_read(
            &self,
            p: &OperationPermit<'_, 'a>,
            i: &Inst,
            _mode: ReadMode,
            g: RequestGrant<'a>,
        ) -> Result<Read> {
            Self::permit(p, i.0, PortPhase::BeginRead)?;
            let cleanup = p.cleanup_projection();
            assert!(cleanup.identity().same_instance(p.identity()));
            assert_eq!(
                cleanup.admitted_child(),
                Some((p.child_sequence(), p.generation()))
            );
            assert_eq!(cleanup.phase(), PortPhase::Cleanup);
            let observed =
                SnapshotStamp::from_operation_permit(p, 42, 7, p.local().scope_revision());
            assert_eq!(observed.database_id(), p.identity().database_id());
            assert_eq!((observed.frontier(), observed.catalog_epoch()), (42, 7));

            {
                let mut s = self.state();
                s.begins += 1;
                s.read_pins += 1;
            }
            if self.4.load(Ordering::SeqCst) {
                self.5.wait();
                self.6.wait();
            }
            g.release_checked()?;
            Ok(Read(i.0))
        }
        fn begin_write(
            &self,
            p: &OperationPermit<'_, 'a>,
            i: &Inst,
            g: RequestGrant<'a>,
        ) -> Result<Write> {
            Self::permit(p, i.0, PortPhase::BeginWrite)?;
            {
                let mut s = self.state();
                if s.writer {
                    return Err(G1vError::refusal(
                        ErrorCode::Busy,
                        OperationPhase::Admission,
                    ));
                }
                s.writer = true;
                s.begins += 1;
            }
            g.release_checked()?;
            Ok(Write {
                id: i.0,
                committed: false,
            })
        }
        fn read(
            &self,
            p: &OperationPermit<'_, 'a>,
            t: &Read,
            r: u64,
            g: RequestGrant<'a>,
        ) -> Result<u64> {
            Self::permit(p, t.0, PortPhase::Read)?;
            self.state().reads += 1;
            g.release_checked()?;
            Ok(r)
        }
        fn write(
            &self,
            p: &OperationPermit<'_, 'a>,
            t: &mut Write,
            r: u64,
            g: RequestGrant<'a>,
        ) -> Result<u64> {
            Self::permit(p, t.id, PortPhase::Write)?;
            self.state().writes += 1;
            g.release_checked()?;
            Ok(r)
        }
        fn commit(
            &self,
            p: &OperationPermit<'_, 'a>,
            t: &mut Write,
            g: RequestGrant<'a>,
        ) -> Result<u64> {
            Self::permit(p, t.id, PortPhase::Commit)?;
            g.release_checked()?;
            t.committed = true;
            let mut s = self.state();
            s.published += 1;
            Ok(s.published)
        }
        fn end_read(&self, p: &CleanupPermit<'_, 'a>, t: Read) -> Result<()> {
            Self::cleanup(p, t.0, true)?;
            let mut s = self.state();
            if s.fail_end {
                return Err(unavailable());
            }
            s.read_pins -= 1;
            s.drained += 1;
            Ok(())
        }
        fn abort_write(&self, p: &CleanupPermit<'_, 'a>, t: Write) -> Result<()> {
            Self::cleanup(p, t.id, true)?;
            if t.committed {
                return Err(unavailable());
            }
            let mut s = self.state();
            s.writer = false;
            s.aborts += 1;
            Ok(())
        }
        fn drain_write(&self, p: &CleanupPermit<'_, 'a>, t: Write) -> Result<()> {
            Self::cleanup(p, t.id, true)?;
            let mut s = self.state();
            s.writer = false;
            s.drained += 1;
            Ok(())
        }
        fn close_admission(
            &self,
            p: &CleanupPermit<'_, 'a>,
            i: &Inst,
            _: CloseDeadline,
        ) -> Result<DrainObservation> {
            Self::cleanup(p, i.0, false)?;
            self.state().closed = true;
            Ok(DrainObservation::DrainIncomplete)
        }
        fn retire_instance(
            &self,
            p: &CleanupPermit<'_, 'a>,
            i: &Inst,
            _: CloseDeadline,
        ) -> Result<DrainObservation> {
            Self::cleanup(p, i.0, false)?;
            let mut s = self.state();
            s.retire_calls += 1;
            Ok(if s.closed && s.read_pins == 0 && !s.writer {
                DrainObservation::Closed
            } else {
                DrainObservation::DrainIncomplete
            })
        }
        fn failed_begin_drain(
            &self,
            _p: &CleanupPermit<'_, 'a>,
            _i: &Inst,
        ) -> Result<DrainObservation> {
            Ok(DrainObservation::Closed)
        }
        // failed_initialize_drain deliberately defaults to Incomplete.
    }
    #[cfg(feature = "q0-read-extension")]
    impl<'a> Q0EnginePort<'a> for Fixture {
        type Q0Request<'q>
            = ()
        where
            'a: 'q,
            Self: 'q;
        type Q0Backing = Vec<u8>;

        fn q0_binding<'p>(
            &'p self,
            p: &OperationPermit<'_, 'a>,
            token: &Read,
            _g: &RequestGrant<'a>,
        ) -> Result<Q0Binding<'p>> {
            Self::permit(p, token.0, PortPhase::Read)?;
            let stamp = SnapshotStamp::from_operation_permit(p, 0, 0, p.local().scope_revision());
            let deadline = samueldb_resource::Deadlines::from_relative(1, 100, None)?;
            Ok(match self.7.load(Ordering::SeqCst) {
                0 => Q0Binding::from_owner(stamp, &self.8, deadline, 1),
                1 => Q0Binding::from_aggregate_owner(stamp, &self.8, deadline, 1),
                2 => Q0Binding::from_grouped_owner(stamp, &self.8, deadline, 1),
                3 => Q0Binding::from_ordered_owner(stamp, &self.8, deadline, 1),
                4 => Q0Binding::from_join_owner(stamp, &self.8, deadline, 1),
                #[cfg(feature = "k1-read-extension")]
                5 => Q0Binding::from_point_owner(stamp, &self.8, deadline, 1),
                _ => panic!("unrecognized synthetic test class"),
            })
        }

        fn stage_q0<'q>(
            &self,
            _permit: &OperationPermit<'_, 'a>,
            _token: &Read,
            _request: Self::Q0Request<'q>,
            _attempt: &mut crate::Q0AttemptPermit<'_, 'a>,
            _grant: RequestGrant<'a>,
        ) -> Result<crate::Q0Staged<'a, Self::Q0Backing>>
        where
            'a: 'q,
            Self: 'q,
        {
            panic!("class-only fixture must not dispatch any query")
        }

        fn dispose_q0(
            &self,
            buffer: samueldb_resource::ChargedBuffer<'a, Self::Q0Backing>,
        ) -> Result<()> {
            buffer.release_checked()
        }
    }

    fn all() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 1_000_000)
    }
    fn admit(l: &ResourceLedger, q: Quantities) -> RequestGrant<'_> {
        l.admit(Estimate::known(q)).unwrap()
    }
    fn root(l: &ResourceLedger) -> Registry<'_> {
        let n = 2;
        let b = Registry::required_book_bytes(n).unwrap();
        Registry::new(
            admit(
                l,
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, b)
                    .with(Dimension::RetainedBytes, b)
                    .with(Dimension::WorkUnits, n),
            ),
            n,
        )
        .unwrap()
    }
    fn scope() -> LocalScope {
        LocalScope::from_reviewed_label([7; 16])
    }
    fn desc() -> Descriptor {
        Descriptor::local_g1v([1; 32], [2; 32])
    }
    fn review() -> ReviewedStaticRecord {
        ReviewedStaticRecord {
            descriptor: desc(),
            scope: scope(),
            semantic_evidence: SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
        }
    }
    fn context<'h, 'a>(
        v: RegistryView<'h, 'a>,
        l: &'a ResourceLedger,
        capacity: u64,
    ) -> ValidatedOpenContext<'h, 'a, 'static> {
        let mut negotiation = admit(l, Quantities::ZERO.with(Dimension::WorkUnits, 128));
        DatabaseBuilder::validate(
            v,
            LocalContext::new(
                SyntheticPrincipal::from_host_label([3; 16]).unwrap(),
                scope(),
                Namespace::Main,
                1,
            ),
            CapabilityRequest::volatile(
                &[
                    Capability::Volatile,
                    Capability::TypedRead,
                    Capability::TypedWrite,
                ],
                &[],
            ),
            all(),
            capacity,
            &mut negotiation,
        )
        .unwrap()
    }
    fn port<'h, 'a>(
        binding: &ActiveBinding<'h, 'a, Fixture>,
        ctx: &ValidatedOpenContext<'h, 'a, '_>,
        l: &'a ResourceLedger,
    ) -> QualifiedPort<'h, 'a, Fixture> {
        binding
            .acquire(
                ctx.view(),
                ctx.capabilities().offer(),
                Role::LocalEnginePort,
                scope(),
                admit(
                    l,
                    Quantities::ZERO
                        .with(
                            Dimension::RetainedBytes,
                            Registry::required_lease_retained_bytes().unwrap(),
                        )
                        .with(Dimension::WorkUnits, 2),
                ),
            )
            .unwrap()
    }
    fn init_grant(l: &ResourceLedger, n: u64) -> RequestGrant<'_> {
        let b = required_child_book_bytes(n).unwrap();
        admit(
            l,
            Quantities::ZERO
                .with(Dimension::MemoryBytes, b)
                .with(Dimension::RetainedBytes, b)
                .with(Dimension::WorkUnits, n),
        )
    }
    fn operation_grant(l: &ResourceLedger) -> RequestGrant<'_> {
        admit(
            l,
            Quantities::ZERO
                .with(
                    Dimension::RetainedBytes,
                    required_child_retained_bytes().unwrap(),
                )
                .with(Dimension::WorkUnits, 16),
        )
    }
    #[cfg(feature = "q0-read-extension")]
    #[test]
    fn exact_q0_reviewed_class_matches_concrete_owner_binding_before_registration() {
        use samueldb_registry::{
            K1PointConformanceEvidence, Q0AggregateConformanceEvidence, Q0ConformanceEvidence,
            Q0GroupedConformanceEvidence, Q0JoinConformanceEvidence, Q0OrderedConformanceEvidence,
            ReviewedK1PointStaticRecord, ReviewedQ0AggregateStaticRecord,
            ReviewedQ0GroupedStaticRecord, ReviewedQ0JoinStaticRecord,
            ReviewedQ0OrderedStaticRecord, ReviewedQ0StaticRecord,
        };
        // Deliberately mismatch the concrete binding class while preserving
        // all four reviewed fingerprints, original adapter identity and scope.
        let class_count = if cfg!(feature = "k1-read-extension") {
            6
        } else {
            5
        };
        for review_class in 0..class_count {
            let ledger = ResourceLedger::new(all());
            let fixture = Fixture::default();
            let mut registry = root(&ledger);
            let mut owner = registry.bootstrap().unwrap();
            let semantic = review().semantic_evidence;
            let pending = match review_class {
                1 => {
                    let d = Descriptor::local_q0_aggregate_reference(
                        [1; 32], [2; 32], [3; 32], [4; 32],
                    );
                    owner
                        .prepare_q0_aggregate_static(
                            &fixture,
                            d,
                            scope(),
                            ReviewedQ0AggregateStaticRecord::new(
                                &fixture,
                                d,
                                scope(),
                                semantic,
                                Q0AggregateConformanceEvidence {
                                    operand_output_permission_separation: true,
                                    count_only_zero_operand: true,
                                    exact_drain: true,
                                    disjoint_envelope_custody: true,
                                    final_transfer: true,
                                    no_pre_release_disclosure: true,
                                },
                            ),
                        )
                        .unwrap()
                }
                0 => {
                    let d = Descriptor::local_q0_reference([1; 32], [2; 32], [3; 32], [4; 32]);
                    owner
                        .prepare_q0_static(
                            &fixture,
                            d,
                            scope(),
                            ReviewedQ0StaticRecord::new(
                                &fixture,
                                d,
                                scope(),
                                semantic,
                                Q0ConformanceEvidence {
                                    field_rights: true,
                                    exact_drain: true,
                                    final_transfer: true,
                                    no_pre_release_disclosure: true,
                                },
                            ),
                        )
                        .unwrap()
                }
                2 => {
                    let d =
                        Descriptor::local_q0_grouped_reference([1; 32], [2; 32], [3; 32], [4; 32]);
                    owner
                        .prepare_q0_grouped_static(
                            &fixture,
                            d,
                            scope(),
                            ReviewedQ0GroupedStaticRecord::new(
                                &fixture,
                                d,
                                scope(),
                                semantic,
                                Q0GroupedConformanceEvidence {
                                    grouping_operand_output_permission_separation: true,
                                    nullable_key_exact_order: true,
                                    exact_drain: true,
                                    disjoint_envelope_custody: true,
                                    final_transfer: true,
                                    no_pre_release_disclosure: true,
                                },
                            ),
                        )
                        .unwrap()
                }
                3 => {
                    let d =
                        Descriptor::local_q0_ordered_reference([1; 32], [2; 32], [3; 32], [4; 32]);
                    owner
                        .prepare_q0_ordered_static(
                            &fixture,
                            d,
                            scope(),
                            ReviewedQ0OrderedStaticRecord::new(
                                &fixture,
                                d,
                                scope(),
                                semantic,
                                Q0OrderedConformanceEvidence {
                                    ordering_operand_output_permission_separation: true,
                                    exact_stable_null_last_order: true,
                                    exact_drain: true,
                                    disjoint_envelope_custody: true,
                                    final_transfer: true,
                                    no_pre_release_disclosure: true,
                                },
                            ),
                        )
                        .unwrap()
                }
                4 => {
                    let d = Descriptor::local_q0_join_reference([1; 32], [2; 32], [3; 32], [4; 32]);
                    owner
                        .prepare_q0_join_static(
                            &fixture,
                            d,
                            scope(),
                            ReviewedQ0JoinStaticRecord::new(
                                &fixture,
                                d,
                                scope(),
                                semantic,
                                Q0JoinConformanceEvidence {
                                    distinct_role_permission_separation: true,
                                    exact_role_pass_completion: true,
                                    exact_drain: true,
                                    disjoint_envelope_custody: true,
                                    final_transfer: true,
                                    no_pre_release_disclosure: true,
                                },
                            ),
                        )
                        .unwrap()
                }
                5 => {
                    let d =
                        Descriptor::local_k1_point_reference([1; 32], [2; 32], [3; 32], [4; 32]);
                    owner
                        .prepare_k1_point_static(
                            &fixture,
                            d,
                            scope(),
                            ReviewedK1PointStaticRecord::new(
                                &fixture,
                                d,
                                scope(),
                                semantic,
                                K1PointConformanceEvidence {
                                    exact_descriptor_key_rights: true,
                                    exact_single_point_resolution: true,
                                    distinct_point_child_drain: true,
                                    disjoint_envelope_custody: true,
                                    final_transfer: true,
                                    no_pre_release_disclosure: true,
                                },
                            ),
                        )
                        .unwrap()
                }
                _ => unreachable!(),
            };
            let binding = owner.bind_approved_static(pending, 0).unwrap();
            let mut budget = admit(&ledger, Quantities::ZERO.with(Dimension::WorkUnits, 128));
            let ctx = DatabaseBuilder::validate(
                owner.view().unwrap(),
                LocalContext::new(
                    SyntheticPrincipal::from_host_label([3; 16]).unwrap(),
                    scope(),
                    Namespace::Main,
                    1,
                ),
                CapabilityRequest::volatile(&[Capability::TypedRead, Capability::TypedQuery], &[]),
                all(),
                2,
                &mut budget,
            )
            .unwrap();
            budget.release_checked().unwrap();
            let p = port(&binding, &ctx, &ledger);
            let db = open_volatile(ctx, p, init_grant(&ledger, 2)).unwrap();
            let cap = db.effective_capabilities();
            assert_eq!(cap.is_q0_projection_reference(), review_class == 0);
            assert_eq!(cap.is_q0_aggregate_reference(), review_class == 1);
            assert_eq!(cap.is_q0_grouped_reference(), review_class == 2);
            assert_eq!(cap.is_q0_ordered_reference(), review_class == 3);
            assert_eq!(cap.is_q0_join_reference(), review_class == 4);
            assert_eq!(cap.is_k1_point_reference(), review_class == 5);
            let read = db
                .begin_read(ReadMode::Snapshot, operation_grant(&ledger))
                .unwrap();
            let baseline = ledger.snapshot().unwrap().held();
            // Individually try every wrong concrete owner binding against
            // this exact actual registry review. Refuse before registration,
            // independently of zero or ample retained allowance.
            for supplied_class in (0..class_count).filter(|c| *c != review_class) {
                fixture.7.store(supplied_class, Ordering::SeqCst);
                for grant in [
                    Quantities::ZERO,
                    Quantities::ZERO.with(Dimension::RetainedBytes, 10000),
                ] {
                    assert!(
                        matches!(read.prepare_q0(admit(&ledger,grant)), Err(e) if e.code()==ErrorCode::Unsupported)
                    );
                    assert_eq!(ledger.snapshot().unwrap().held(), baseline);
                }
            }
            fixture.7.store(review_class, Ordering::SeqCst);
            let (ticket, _cancel) = read
                .prepare_q0(admit(
                    &ledger,
                    Quantities::ZERO.with(Dimension::RetainedBytes, 10000),
                ))
                .unwrap();
            drop(ticket);
            assert_eq!(ledger.snapshot().unwrap().held(), baseline);
            assert_eq!(fixture.state().reads, 0);
            read.end().unwrap();
            assert_eq!(
                db.close(CloseDeadline::Immediate).unwrap(),
                DrainObservation::Closed
            );
        }
    }

    #[test]
    fn writer_cancel_ticket_is_single_and_stale_child_cannot_reach_fallback() {
        let ledger = ResourceLedger::new(all());
        let fixture = Fixture::default();
        let mut registry = root(&ledger);
        let mut owner = registry.bootstrap().unwrap();
        let pending = owner
            .prepare_static(&fixture, desc(), scope(), review())
            .unwrap();
        let binding = owner.bind_approved_static(pending, 0).unwrap();
        let ctx = context(owner.view().unwrap(), &ledger, 2);
        let p = port(&binding, &ctx, &ledger);
        let db = open_volatile(ctx, p, init_grant(&ledger, 2)).unwrap();

        let mut writer = db.begin_write(operation_grant(&ledger)).unwrap();
        let ticket = writer.request_cancel().unwrap();
        assert_eq!(
            writer.request_cancel().err().unwrap().code(),
            ErrorCode::Denied
        );
        // This Core-only fixture deliberately lacks the actual provider hook.
        // It verifies fail-closed dispatch, not LV5 publication ordering.
        assert_eq!(ticket.cancel().unwrap_err().code(), ErrorCode::Unsupported);
        writer.abort().unwrap();

        let mut original = db.begin_write(operation_grant(&ledger)).unwrap();
        let stale = original.request_cancel().unwrap();
        original.commit(operation_grant(&ledger)).unwrap();
        assert_eq!(
            original.request_cancel().err().unwrap().code(),
            ErrorCode::Denied
        );
        original.end_committed().unwrap();
        let replacement = db.begin_write(operation_grant(&ledger)).unwrap();
        // A reused physical child slot cannot address the replacement writer.
        assert_eq!(stale.cancel().unwrap_err().code(), ErrorCode::Denied);
        replacement.abort().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
    }

    #[test]
    fn closes_admission_then_exact_child_drain_and_known_commit_disposal() {
        let l = ResourceLedger::new(all());
        let fixture = Fixture::default();
        let mut registry = root(&l);
        let mut owner = registry.bootstrap().unwrap();
        let pending = owner
            .prepare_static(&fixture, desc(), scope(), review())
            .unwrap();
        let binding = owner.bind_approved_static(pending, 0).unwrap();
        let baseline = l.snapshot().unwrap().held();
        let ctx = context(owner.view().unwrap(), &l, 2);
        let p = port(&binding, &ctx, &l);
        let db = open_volatile(ctx, p, init_grant(&l, 2)).unwrap();
        assert_eq!(db.opening_stamp().frontier(), 0);
        assert_eq!(db.opening_descriptor().unwrap().frontier(), 0);
        let read = db
            .begin_read(ReadMode::Snapshot, operation_grant(&l))
            .unwrap();
        assert_eq!(read.read(99, operation_grant(&l)).unwrap(), 99);
        let mut wr = db.begin_write(operation_grant(&l)).unwrap();
        assert_eq!(wr.write(100, operation_grant(&l)).unwrap(), 100);
        assert_eq!(wr.commit(operation_grant(&l)).unwrap(), 1);
        assert!(wr.commit(operation_grant(&l)).is_err());
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::DrainIncomplete
        );
        assert_ne!(db.lifecycle(), LifecycleState::Ready);
        assert!(db
            .begin_read(ReadMode::Snapshot, operation_grant(&l))
            .is_err());
        assert!(read.read(9, operation_grant(&l)).is_err());
        read.end().unwrap();
        wr.end_committed().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(fixture.state().published, 1);
        assert_eq!(fixture.state().aborts, 0);
        assert_eq!(fixture.state().retire_calls, 1);
        assert_eq!(owner.usage().unwrap().adopted, 0);
        drop(db);
        assert_eq!(l.snapshot().unwrap().held(), baseline);
    }
    #[test]
    fn same_label_fresh_registry_roots_cannot_exchange_pending_port() {
        let l = ResourceLedger::new(all());
        let a = Fixture::default();
        let b = Fixture::default();
        let mut ar = root(&l);
        let mut br = root(&l);
        let mut ao = ar.bootstrap().unwrap();
        let mut bo = br.bootstrap().unwrap();
        let ca = ao.prepare_static(&a, desc(), scope(), review()).unwrap();
        let ab = ao.bind_approved_static(ca, 0).unwrap();
        let cb = bo.prepare_static(&b, desc(), scope(), review()).unwrap();
        let bb = bo.bind_approved_static(cb, 0).unwrap();
        let ctxa = context(ao.view().unwrap(), &l, 1);
        let ctxb = context(bo.view().unwrap(), &l, 1);
        let pb = port(&bb, &ctxb, &l);
        assert!(open_volatile(ctxa, pb, init_grant(&l, 1)).is_err());
        assert_eq!(a.state().opens, 0);
        assert_eq!(b.state().opens, 0);
        assert_eq!(bo.usage().unwrap().pending, 0);
        let ctxa = context(ao.view().unwrap(), &l, 1);
        let pa = port(&ab, &ctxa, &l);
        let db = open_volatile(ctxa, pa, init_grant(&l, 1)).unwrap();
        let ctxb = context(bo.view().unwrap(), &l, 1);
        let pb = port(&bb, &ctxb, &l);
        let other = open_volatile(ctxb, pb, init_grant(&l, 1)).unwrap();
        assert!(!db.identity().same_instance(&other.identity()));
        let original_host_view = ao.view().unwrap();
        let foreign_host_view = bo.view().unwrap();
        let projected = db.identity().project_for_host(&original_host_view).unwrap();
        assert!(projected.same_instance(&db.identity()));
        assert!(db.identity().project_for_host(&foreign_host_view).is_err());
        let original_host =
            crate::database_id::HostRootIdentity::from_registry_view(&original_host_view);
        let foreign_host =
            crate::database_id::HostRootIdentity::from_registry_view(&foreign_host_view);
        assert!(db
            .identity()
            .project_to_host(&original_host)
            .unwrap()
            .same_instance(&db.identity()));
        assert!(db.identity().project_to_host(&foreign_host).is_err());

        db.close(CloseDeadline::Immediate).unwrap();
        other.close(CloseDeadline::Immediate).unwrap();
        drop(db);
        // Extent is host-root metadata, not a live invocation permit.
        assert_eq!(projected.sequence(), 1);
    }
    #[test]
    fn invalid_genesis_drains_original_pending_and_sequence_not_reused() {
        let l = ResourceLedger::new(all());
        let fixture = Fixture::default();
        fixture.state().bad_genesis = true;
        let mut registry = root(&l);
        let mut owner = registry.bootstrap().unwrap();
        let candidate = owner
            .prepare_static(&fixture, desc(), scope(), review())
            .unwrap();
        let binding = owner.bind_approved_static(candidate, 0).unwrap();
        let ctx = context(owner.view().unwrap(), &l, 1);
        let p = port(&binding, &ctx, &l);
        let old = p.instance_sequence();
        assert!(open_volatile(ctx, p, init_grant(&l, 1)).is_err());
        assert_eq!(owner.usage().unwrap().pending, 0);
        assert_eq!(fixture.state().retire_calls, 1);
        fixture.state().bad_genesis = false;
        fixture.state().closed = false;
        let ctx = context(owner.view().unwrap(), &l, 1);
        let p = port(&binding, &ctx, &l);
        let db = open_volatile(ctx, p, init_grant(&l, 1)).unwrap();
        assert!(db.identity().sequence() > old);
        db.close(CloseDeadline::Immediate).unwrap();
    }
    #[test]
    fn unresolved_initialize_and_failed_child_disposal_do_not_release_lease() {
        let l = ResourceLedger::new(all());
        let fixture = Fixture::default();
        let mut registry = root(&l);
        let mut owner = registry.bootstrap().unwrap();
        let c = owner
            .prepare_static(&fixture, desc(), scope(), review())
            .unwrap();
        let b = owner.bind_approved_static(c, 0).unwrap();
        let ctx = context(owner.view().unwrap(), &l, 1);
        let p = port(&b, &ctx, &l);
        let db = open_volatile(ctx, p, init_grant(&l, 1)).unwrap();
        let read = db
            .begin_read(ReadMode::Snapshot, operation_grant(&l))
            .unwrap();
        fixture.state().fail_end = true;
        assert!(read.end().is_err());
        assert_eq!(db.lifecycle(), LifecycleState::Unavailable);
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::DrainIncomplete
        );
        assert_eq!(owner.usage().unwrap().adopted, 1);
        // Independently observed owner drain of the original obligation.
        fixture.state().read_pins = 0;
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(owner.usage().unwrap().adopted, 0);
        fixture.state().fail_init = true;
        let ctx = context(owner.view().unwrap(), &l, 1);
        let p = port(&b, &ctx, &l);
        assert!(open_volatile(ctx, p, init_grant(&l, 1)).is_err());
        assert_eq!(owner.usage().unwrap().pending, 1);
    }
    #[test]
    fn foreign_grant_and_capacity_refusal_precede_adapter() {
        let l = ResourceLedger::new(all());
        let other = ResourceLedger::new(all());
        let fixture = Fixture::default();
        let mut registry = root(&l);
        let mut owner = registry.bootstrap().unwrap();
        let c = owner
            .prepare_static(&fixture, desc(), scope(), review())
            .unwrap();
        let b = owner.bind_approved_static(c, 0).unwrap();
        let ctx = context(owner.view().unwrap(), &l, 1);
        let p = port(&b, &ctx, &l);
        let db = open_volatile(ctx, p, init_grant(&l, 1)).unwrap();
        assert!(db
            .begin_read(ReadMode::Snapshot, operation_grant(&other))
            .is_err());
        let read = db
            .begin_read(ReadMode::Snapshot, operation_grant(&l))
            .unwrap();
        assert!(db
            .begin_read(ReadMode::Snapshot, operation_grant(&l))
            .is_err());
        assert_eq!(fixture.state().begins, 1);
        read.end().unwrap();
        db.close(CloseDeadline::Immediate).unwrap();
    }

    #[test]
    fn retirement_during_provisional_initialize_never_publishes_ready() {
        let l = ResourceLedger::new(all());
        let fixture = Fixture::default();
        fixture.1.store(true, Ordering::SeqCst);
        let mut registry = root(&l);
        let mut owner = registry.bootstrap().unwrap();
        let c = owner
            .prepare_static(&fixture, desc(), scope(), review())
            .unwrap();
        let binding = owner.bind_approved_static(c, 0).unwrap();
        let ctx = context(owner.view().unwrap(), &l, 1);
        let p = port(&binding, &ctx, &l);
        let grant = init_grant(&l, 1);
        std::thread::scope(|threads| {
            let worker = threads.spawn(move || open_volatile(ctx, p, grant).is_err());
            fixture.2.wait();
            assert_eq!(owner.retire(binding.generation()).unwrap(), 2);
            fixture.3.wait();
            assert!(worker.join().unwrap());
        });
        assert_eq!(fixture.state().opens, 1);
        assert_eq!(fixture.state().retire_calls, 1);
        assert_eq!(owner.usage().unwrap().pending, 0);
        assert_eq!(owner.usage().unwrap().adopted, 0);
    }
    #[test]
    fn close_during_admitted_begin_never_returns_new_child() {
        let l = ResourceLedger::new(all());
        let fixture = Fixture::default();
        fixture.4.store(true, Ordering::SeqCst);
        let mut registry = root(&l);
        let mut owner = registry.bootstrap().unwrap();
        let c = owner
            .prepare_static(&fixture, desc(), scope(), review())
            .unwrap();
        let binding = owner.bind_approved_static(c, 0).unwrap();
        let ctx = context(owner.view().unwrap(), &l, 1);
        let p = port(&binding, &ctx, &l);
        let db = open_volatile(ctx, p, init_grant(&l, 1)).unwrap();
        std::thread::scope(|threads| {
            let worker = threads.spawn(|| {
                db.begin_read(ReadMode::Snapshot, operation_grant(&l))
                    .is_err()
            });
            fixture.5.wait();
            assert_eq!(
                db.close(CloseDeadline::Immediate).unwrap(),
                DrainObservation::DrainIncomplete
            );
            fixture.6.wait();
            assert!(worker.join().unwrap());
        });
        assert_eq!(fixture.state().read_pins, 0);
        assert_eq!(fixture.state().drained, 1);
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
    }
}

#[cfg(feature = "d1c-id1")]
pub use crate::context::{
    DurableAttempt, DurableCleanupPermit, DurableOpenPermit, DurablePhase, OriginalOperation,
};
#[cfg(feature = "d1c-id1")]
use crate::{capability::DurableCapabilities, database_descriptor::DurableDescriptor};
#[cfg(feature = "d1c-id1")]
use crate::{database_builder::DurableOpenContext, database_id::DurableIdentity};

/// Immutable owner-reported opening coordinates; exact private proof retained
/// by the qualified recovery owner and rechecked against its original instance.
#[cfg(feature = "d1c-id1")]
pub struct DurableOpenObservation<'p, 'a, Q> {
    witness: &'p DurableIdentity<'p, 'a>,
    frontier: u64,
    catalog_epoch: u64,
    allocation: Q,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a, Q> DurableOpenObservation<'p, 'a, Q> {
    pub fn from_owner(
        permit: &'p DurableOpenPermit<'p, 'a>,
        frontier: u64,
        catalog_epoch: u64,
        allocation: Q,
    ) -> Self {
        Self {
            witness: permit.identity(),
            frontier,
            catalog_epoch,
            allocation,
        }
    }
    pub const fn frontier(&self) -> u64 {
        self.frontier
    }
    pub const fn catalog_epoch(&self) -> u64 {
        self.catalog_epoch
    }
    pub const fn allocation(&self) -> &Q {
        &self.allocation
    }
}

/// Typed owner dispositions. Only the injected owner may construct its own
/// typed result/receipt; Core never turns physical evidence or a refusal into one.
#[cfg(feature = "d1c-id1")]
pub enum DurableDisposition<T> {
    Completed(T),
    Refused(G1vError),
    Unresolved,
    DecidedUnpublished,
}
#[cfg(feature = "d1c-id1")]
pub enum DurableResolveResult<T> {
    Known(T),
    Unknown,
}
#[cfg(feature = "d1c-id1")]
pub struct DurableObservation<'p, 'a, T> {
    identity: &'p DurableIdentity<'p, 'a>,
    sequence: u64,
    dispatch_sequence: u64,
    phase: DurablePhase,
    disposition: DurableDisposition<T>,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a, T> DurableObservation<'p, 'a, T> {
    /// Trusted owner reports a typed disposition only for this exact borrowed
    /// child. Completed/Refused are both positive exact child drain attestations.
    /// Unresolved/DecidedUnpublished do not attest it.
    pub fn from_owner(
        permit: &'p DurableAttempt<'p, 'a>,
        disposition: DurableDisposition<T>,
    ) -> Self {
        Self {
            identity: permit.identity(),
            sequence: permit.sequence(),
            dispatch_sequence: permit.dispatch_sequence(),
            phase: permit.phase(),
            disposition,
        }
    }
}

#[cfg(feature = "d1c-id1")]
pub struct DurableDrainObservation<'p, 'a> {
    identity: &'p DurableIdentity<'p, 'a>,
    complete: bool,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> DurableDrainObservation<'p, 'a> {
    /// Trusted cleanup owner only after exact original dependent drain or
    /// independent provider fencing; no terminal disposition follows.
    pub fn from_owner(permit: &'p DurableCleanupPermit<'p, 'a>, complete: bool) -> Self {
        Self {
            identity: permit.identity(),
            complete,
        }
    }
    fn matches(&self, permit: &DurableCleanupPermit<'_, 'a>) -> bool {
        core::ptr::eq(self.identity, permit.identity())
            && self.identity.same_instance(permit.identity())
            && self.complete
    }
}
/// Native generic durable owner seam. No physical provider import, and no
/// default implementation may supply a durable receipt or allocation proof.
#[cfg(feature = "d1c-id1")]
pub trait DurableEnginePort<'a> {
    type InstanceToken;
    type RecoveryProof;
    type ReadRequest;
    type ReadResult;
    type WriteRequest;
    type WriteResult;
    type ReservationRequest;
    type ReservationResult;
    type ResolveResult;
    fn initialize<'p>(
        &self,
        permit: &'p DurableOpenPermit<'p, 'a>,
        grant: RequestGrant<'a>,
    ) -> Result<(
        Self::InstanceToken,
        DurableOpenObservation<'p, 'a, Self::RecoveryProof>,
    )>;
    /// Recovery verifier must validate proof against the same exact still
    /// fenced serving instance, not reacquire by path or copied labels.
    fn verify_recovered(
        &self,
        permit: &DurableOpenPermit<'_, 'a>,
        instance: &Self::InstanceToken,
        observation: &DurableOpenObservation<'_, 'a, Self::RecoveryProof>,
    ) -> Result<()>;
    fn read<'p>(
        &self,
        permit: &'p DurableAttempt<'p, 'a>,
        instance: &Self::InstanceToken,
        request: Self::ReadRequest,
        grant: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, Self::ReadResult>>;
    fn write<'p>(
        &self,
        permit: &'p DurableAttempt<'p, 'a>,
        instance: &Self::InstanceToken,
        request: Self::WriteRequest,
        grant: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, Self::WriteResult>>;
    fn reserve<'p>(
        &self,
        permit: &'p DurableAttempt<'p, 'a>,
        instance: &Self::InstanceToken,
        request: Self::ReservationRequest,
        grant: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, Self::ReservationResult>>;
    fn resolve<'p>(
        &self,
        permit: &'p DurableAttempt<'p, 'a>,
        instance: &Self::InstanceToken,
        grant: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, DurableResolveResult<Self::ResolveResult>>>;
    fn failed_initialize_drain<'p>(
        &self,
        permit: &'p DurableCleanupPermit<'p, 'a>,
    ) -> Result<DurableDrainObservation<'p, 'a>>;
    fn close_admission(
        &self,
        permit: &DurableCleanupPermit<'_, 'a>,
        instance: &Self::InstanceToken,
    ) -> Result<()>;
    fn retire<'p>(
        &self,
        permit: &'p DurableCleanupPermit<'p, 'a>,
        instance: &Self::InstanceToken,
    ) -> Result<DurableDrainObservation<'p, 'a>>;
}

#[cfg(feature = "d1c-id1")]
pub struct DurableDatabase<'h, 'a, P: DurableEnginePort<'a>> {
    context: DurableOpenContext<'h, 'a>,
    lease: Mutex<Option<QualifiedPort<'h, 'a, P>>>,
    identity: DurableIdentity<'h, 'a>,
    instance: P::InstanceToken,
    descriptor: DurableDescriptor,
    gate: Gate<'a>,
}

/// Local retirement result for inspection only. Never a database close,
/// durable operation outcome, publication receipt or writer admission.
#[cfg(feature = "private-staging-retirement-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrivateStagingDrain {
    OwnerDrainedClaimHeld,
    DrainIncomplete,
}

/// Exact original selected retirement attempt, not an ordinary cleanup
/// permit, operation attempt, authorization or admission capability.
///
/// ```compile_fail
/// use samueldb_core::PrivateStagingCleanupPermit;
/// fn forge<'p,'a>() -> PrivateStagingCleanupPermit<'p,'a> {
///     PrivateStagingCleanupPermit { cleanup: todo!(), original: todo!(),
///         child: todo!(), lineage: todo!(), gate: todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-retirement-fixture")]
pub struct PrivateStagingCleanupPermit<'p, 'a> {
    cleanup: DurableCleanupPermit<'p, 'a>,
    original: OriginalOperation<'p>,
    child: ChildId,
    lineage: samueldb_resource::AttemptLineage<'a>,
    gate: &'p Gate<'a>,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl<'p, 'a> PrivateStagingCleanupPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        self.cleanup.identity()
    }
    pub const fn scope(&self) -> crate::context::DurableScope {
        self.cleanup.scope()
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn child_sequence(&self) -> u64 {
        self.child.sequence
    }
    pub const fn cleanup(&self) -> &DurableCleanupPermit<'p, 'a> {
        &self.cleanup
    }
    pub fn validate_current(&self) -> Result<()> {
        self.gate.validate_private_staging_retirement(self.child)
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
}

/// Trusted selected owner's exact borrowed retirement observation. Positive
/// requires actual checked original owner retirement, not an ordinary drain
/// callback. Incomplete asserts known pre-effect refusal, not uncertainty.
#[cfg(feature = "private-staging-retirement-fixture")]
pub struct PrivateStagingDrainObservation<'p, 'a> {
    permit: &'p PrivateStagingCleanupPermit<'p, 'a>,
    complete: bool,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl<'p, 'a> PrivateStagingDrainObservation<'p, 'a> {
    pub fn from_owner(permit: &'p PrivateStagingCleanupPermit<'p, 'a>, complete: bool) -> Self {
        Self { permit, complete }
    }
}

/// Separate statically bound selected owner. Ordinary DurableEnginePort
/// retirement never qualifies this original private staging operation.
#[cfg(feature = "private-staging-retirement-fixture")]
pub trait PrivateStagingRetirementPort<'a>: DurableEnginePort<'a> {
    fn retire_private_staging<'p>(
        &self,
        permit: &'p PrivateStagingCleanupPermit<'p, 'a>,
        instance: &Self::InstanceToken,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateStagingDrainObservation<'p, 'a>>;
}

/// One actual selected owner-reported DecidedUnpublished dispatch. Original
/// complete request identity remains borrowed, and this non-cloneable
/// inspection witness borrows its actual original database. Losing it
/// cannot settle its original child or return the counted Registry claim.
///
/// ```compile_fail
/// use samueldb_core::{PrivateStagingInspection, DurableEnginePort};
/// fn forge<'d,'h,'a,'p,P: DurableEnginePort<'a>>() -> PrivateStagingInspection<'d,'h,'a,'p,P> {
///     PrivateStagingInspection { database: todo!(), original: todo!(), child: todo!() }
/// }
/// ```
/// ```compile_fail
/// use samueldb_core::{PrivateStagingInspection, DurableEnginePort, RequestGrant};
/// fn ordinary<'a,P: DurableEnginePort<'a>>(w: &PrivateStagingInspection<'_,'_,'a,'_,P>, g: &mut RequestGrant<'a>) {
///     w.retire_owner_for_inspection(g).unwrap();
/// }
/// ```
#[cfg(feature = "private-staging-retirement-fixture")]
pub struct PrivateStagingInspection<'d, 'h, 'a, 'p, P: DurableEnginePort<'a>> {
    database: &'d DurableDatabase<'h, 'a, P>,
    original: OriginalOperation<'p>,
    child: ChildId,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl<'a, 'p, P: DurableEnginePort<'a>> PrivateStagingInspection<'_, '_, 'a, 'p, P> {
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
}

#[cfg(feature = "private-staging-retirement-fixture")]
impl<'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, '_, 'a, '_, P> {
    /// Request exactly the original selected owner's checked physical cleanup.
    /// The original child and lease stay counted. A new independent cleanup
    /// attempt's exact Resource lineage is bound to this one original operation.
    /// Unknown effects permanently fence any repeat selected retirement.
    pub fn retire_owner_for_inspection(
        &self,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateStagingDrain> {
        use crate::lifecycle::PrivateRetirementOutcome;
        let db = self.database;
        if !db.same_ledger(grant)? || !grant.held().fits(db.context.ceiling) {
            return Err(denied());
        }
        let (mut owned, lineage) = grant.split_attempt(grant.held())?;
        match db.gate.begin_private_staging_retirement(self.child) {
            Ok(None) => {
                owned.release_checked()?;
                return Ok(PrivateStagingDrain::DrainIncomplete);
            }
            Ok(Some(false)) => {
                owned.release_checked()?;
                return Ok(PrivateStagingDrain::OwnerDrainedClaimHeld);
            }
            Ok(Some(true)) => {}
            Err(e) => {
                owned.release_checked()?;
                return Err(e);
            }
        }
        let permit = PrivateStagingCleanupPermit {
            cleanup: DurableCleanupPermit {
                identity: db.identity.project_same_instance(),
                scope: db.context.scope,
            },
            original: self.original,
            child: self.child,
            lineage,
            gate: &db.gate,
        };
        let result = (|| {
            let adapter = db.adapter_cleanup()?;
            permit.validate_current()?;
            if !db.gate.notified()? {
                adapter.close_admission(permit.cleanup(), &db.instance)?;
                db.gate.set_notified()?;
            }
            let drained = adapter.retire_private_staging(&permit, &db.instance, &mut owned)?;
            if !core::ptr::eq(drained.permit, &permit) {
                return Err(denied());
            }
            permit.validate_current()?;
            Ok(drained.complete)
        })();
        let settlement = owned.release_checked();
        let outcome = match (&result, &settlement) {
            (Ok(true), Ok(())) => PrivateRetirementOutcome::Drained,
            (Ok(false), Ok(())) => PrivateRetirementOutcome::KnownIncomplete,
            _ => PrivateRetirementOutcome::Unknown,
        };
        db.gate
            .end_private_staging_retirement(self.child, outcome)?;
        settlement?;
        match result {
            Ok(true) => Ok(PrivateStagingDrain::OwnerDrainedClaimHeld),
            Ok(false) => Ok(PrivateStagingDrain::DrainIncomplete),
            Err(e) => Err(e),
        }
    }
}

/// Inert one-use diagnostic review status. No new attempt, receipt, claim
/// release or writer admission can be derived from this observation.
#[cfg(feature = "private-staging-retirement-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrivateContinuationReview {
    ReviewedClaimHeld,
}

/// Private original read-only review admission, not a DurableAttempt or
/// CleanupPermit. The original unresolved operation and lease remain held.
///
/// ```compile_fail
/// use samueldb_core::PrivateContinuationReviewPermit;
/// fn forge<'p,'a>() -> PrivateContinuationReviewPermit<'p,'a> {
///     PrivateContinuationReviewPermit { identity: todo!(), original: todo!(),
///         child: todo!(), lineage: todo!(), gate: todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-retirement-fixture")]
pub struct PrivateContinuationReviewPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    child: ChildId,
    lineage: samueldb_resource::AttemptLineage<'a>,
    gate: &'p Gate<'a>,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl<'p, 'a> PrivateContinuationReviewPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn child_sequence(&self) -> u64 {
        self.child.sequence
    }
    pub fn validate_current(&self) -> Result<()> {
        self.gate.validate_private_continuation_review(self.child)
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
}

/// Exact selected static owner's observation while the independently checked
/// current target evidence is retained. No provider or operation result escapes.
#[cfg(feature = "private-staging-retirement-fixture")]
pub struct PrivateContinuationReviewObservation<'p, 'a> {
    permit: &'p PrivateContinuationReviewPermit<'p, 'a>,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl<'p, 'a> PrivateContinuationReviewObservation<'p, 'a> {
    pub fn from_owner(permit: &'p PrivateContinuationReviewPermit<'p, 'a>) -> Self {
        Self { permit }
    }
}

/// Separate typed readonly proof-owner interface. Evidence E is independently
/// reviewed by the concrete bound owner; raw caller claims never qualify by
/// Core comparison alone. The callback may not open a writer or resolve debt.
#[cfg(feature = "private-staging-retirement-fixture")]
pub trait PrivateContinuationReviewPort<'a, E>: PrivateStagingRetirementPort<'a> {
    fn review_private_continuation<'p>(
        &self,
        permit: &'p PrivateContinuationReviewPermit<'p, 'a>,
        instance: &Self::InstanceToken,
        evidence: E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateContinuationReviewObservation<'p, 'a>>;
}

#[cfg(feature = "private-staging-retirement-fixture")]
impl<'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, '_, 'a, '_, P> {
    /// One exact selected read-only review while original lease/child remain
    /// held. Positive is an inert past observation, not permission to write.
    /// Any failure after one-shot entry prevents another owner callback.
    pub fn review_private_continuation<E>(
        &self,
        evidence: E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateContinuationReview>
    where
        P: PrivateContinuationReviewPort<'a, E>,
    {
        let db = self.database;
        if !db.same_ledger(grant)? || !grant.held().fits(db.context.ceiling) {
            return Err(denied());
        }
        grant.consume_work(db.context.child_capacity)?;
        let (mut owned, lineage) = grant.split_attempt(grant.held())?;
        if let Err(e) = db.gate.begin_private_continuation_review(self.child) {
            owned.release_checked()?;
            return Err(e);
        }
        let permit = PrivateContinuationReviewPermit {
            identity: db.identity.project_same_instance(),
            original: self.original,
            child: self.child,
            lineage,
            gate: &db.gate,
        };
        let result = (|| {
            let owner = db.adapter_cleanup()?;
            permit.validate_current()?;
            let observed =
                owner.review_private_continuation(&permit, &db.instance, evidence, &mut owned)?;
            if !core::ptr::eq(observed.permit, &permit) {
                return Err(denied());
            }
            permit.validate_current()
        })();
        let settled = owned.release_checked();
        db.gate
            .end_private_continuation_review(self.child, result.is_ok() && settled.is_ok())?;
        result?;
        settled?;
        Ok(PrivateContinuationReview::ReviewedClaimHeld)
    }
}

/// Inert physical coordinates supplied by the exact typed replay owner.
/// Raw coordinates are never evidence of an original operation by themselves.
#[cfg(feature = "private-staging-retirement-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivateStageCommitCoordinates {
    pub transaction: [u8; 16],
    pub object: [u8; 16],
    pub position: u64,
    pub wal_writer: [u8; 16],
    pub wal_object: u64,
    pub wal_ordinal: u64,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl PrivateStageCommitCoordinates {
    fn valid(self) -> bool {
        self.transaction != [0; 16]
            && self.object != [0; 16]
            && self.position != 0
            && self.wal_writer != [0; 16]
            && self.wal_object != 0
            && self.wal_ordinal != 0
    }
}

/// Explicit non-positive diagnostic. Absent requires independently complete
/// coverage; incomplete cannot masquerade as absence. None clears custody.
#[cfg(feature = "private-staging-retirement-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrivateStageResolutionRefusal {
    Absent,
    Incomplete,
    Conflicting,
    Unknown,
}

/// Selected diagnostic result from one exact original private replay.
/// A known private physical decision is not ordinary Completed, a receipt,
/// an operation resolution of the original Core child, or writer authority.
///
/// ```compile_fail
/// use samueldb_core::PrivateStageResolution;
/// fn forge() -> PrivateStageResolution { PrivateStageResolution { outcome: todo!() } }
/// ```
#[cfg(feature = "private-staging-retirement-fixture")]
pub struct PrivateStageResolution {
    outcome: core::result::Result<PrivateStageCommitCoordinates, PrivateStageResolutionRefusal>,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl PrivateStageResolution {
    pub fn private_commit_coordinates(&self) -> Option<PrivateStageCommitCoordinates> {
        self.outcome.ok()
    }
    pub fn refusal(&self) -> Option<PrivateStageResolutionRefusal> {
        self.outcome.err()
    }
}

/// Exact original selected read-only resolution observation admission. No
/// ordinary operation or cleanup permit, no authority to execute or settle.
///
/// ```compile_fail
/// use samueldb_core::PrivateStageResolutionPermit;
/// fn forge<'p,'a>() -> PrivateStageResolutionPermit<'p,'a> {
///     PrivateStageResolutionPermit { identity: todo!(), original: todo!(), child: todo!(), lineage: todo!(), gate: todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-retirement-fixture")]
pub struct PrivateStageResolutionPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    child: ChildId,
    lineage: samueldb_resource::AttemptLineage<'a>,
    gate: &'p Gate<'a>,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl<'p, 'a> PrivateStageResolutionPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn child_sequence(&self) -> u64 {
        self.child.sequence
    }
    pub fn validate_current(&self) -> Result<()> {
        self.gate.validate_private_stage_resolution(self.child)
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
}

/// Exact selected owner's independent typed replay classification. Owner
/// must derive the observed original and physical coordinates from real
/// retained current proof, never only from the expected request or a plan.
#[cfg(feature = "private-staging-retirement-fixture")]
pub struct PrivateStageResolutionObservation<'p, 'a> {
    permit: &'p PrivateStageResolutionPermit<'p, 'a>,
    original: OriginalOperation<'p>,
    outcome: core::result::Result<PrivateStageCommitCoordinates, PrivateStageResolutionRefusal>,
}
#[cfg(feature = "private-staging-retirement-fixture")]
impl<'p, 'a> PrivateStageResolutionObservation<'p, 'a> {
    pub fn from_owner_commit(
        permit: &'p PrivateStageResolutionPermit<'p, 'a>,
        observed_original: OriginalOperation<'_>,
        coordinates: PrivateStageCommitCoordinates,
    ) -> Result<Self> {
        if observed_original != permit.original || !coordinates.valid() {
            return Err(denied());
        }
        Ok(Self {
            permit,
            original: permit.original,
            outcome: Ok(coordinates),
        })
    }
    pub fn from_owner_unresolved(
        permit: &'p PrivateStageResolutionPermit<'p, 'a>,
        original: OriginalOperation<'_>,
        refusal: PrivateStageResolutionRefusal,
    ) -> Result<Self> {
        if original != permit.original {
            return Err(denied());
        }
        Ok(Self {
            permit,
            original: permit.original,
            outcome: Err(refusal),
        })
    }
}

/// Distinct exact owner operation, not an ordinary resolve or proof of a
/// fresh private writer. Only the concrete static owner interprets E.
#[cfg(feature = "private-staging-retirement-fixture")]
pub trait PrivateStageResolutionPort<'a, E>: PrivateStagingRetirementPort<'a> {
    fn resolve_private_stage<'p>(
        &self,
        permit: &'p PrivateStageResolutionPermit<'p, 'a>,
        instance: &Self::InstanceToken,
        evidence: E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateStageResolutionObservation<'p, 'a>>;
}

#[cfg(feature = "private-staging-retirement-fixture")]
impl<'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, '_, 'a, '_, P> {
    /// Diagnostic observation of one exact original private terminal against
    /// independent complete current typed replay. Original operation and lease
    /// stay counted unresolved even after positive private commit evidence.
    pub fn observe_private_stage_resolution<E>(
        &self,
        evidence: E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateStageResolution>
    where
        P: PrivateStageResolutionPort<'a, E>,
    {
        let db = self.database;
        if !db.same_ledger(grant)? || !grant.held().fits(db.context.ceiling) {
            return Err(denied());
        }
        let identity_bytes = u64::try_from(self.original.kind().len())
            .map_err(|_| denied())?
            .checked_add(u64::try_from(self.original.key().len()).map_err(|_| denied())?)
            .ok_or_else(denied)?;
        grant.check_input_bytes(identity_bytes)?;
        grant.consume_work(
            identity_bytes
                .checked_add(db.context.child_capacity)
                .ok_or_else(denied)?,
        )?;
        let (mut owned, lineage) = grant.split_attempt(grant.held())?;
        if let Err(e) = db.gate.begin_private_stage_resolution(self.child) {
            owned.release_checked()?;
            return Err(e);
        }
        let permit = PrivateStageResolutionPermit {
            identity: db.identity.project_same_instance(),
            original: self.original,
            child: self.child,
            lineage,
            gate: &db.gate,
        };
        let result = (|| {
            let owner = db.adapter_cleanup()?;
            permit.validate_current()?;
            let observed =
                owner.resolve_private_stage(&permit, &db.instance, evidence, &mut owned)?;
            if !core::ptr::eq(observed.permit, &permit)
                || observed.original != self.original
                || observed
                    .outcome
                    .is_ok_and(|coordinates| !coordinates.valid())
            {
                return Err(denied());
            }
            permit.validate_current()?;
            Ok(PrivateStageResolution {
                outcome: observed.outcome,
            })
        })();
        let settled = owned.release_checked();
        db.gate.end_private_stage_resolution(
            self.child,
            if settled.is_ok() {
                result
                    .as_ref()
                    .ok()
                    .and_then(PrivateStageResolution::private_commit_coordinates)
            } else {
                None
            },
        )?;
        settled?;
        result
    }
}

/// Exact selected original, terminal and reviewed successor settlement preimage.
/// No public ordinary attempt, receipt, lease or successor writer token.
#[cfg(feature = "private-staging-settlement-fixture")]
pub struct PrivateSettlementPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    terminal: PrivateStageCommitCoordinates,
    child: ChildId,
    settlement: [u8; 16],
    successor_provider: [u8; 32],
    successor_generation: u64,
    basis: &'p [u8],
    lineage: samueldb_resource::AttemptLineage<'a>,
    gate: &'p Gate<'a>,
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl<'p, 'a> PrivateSettlementPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn terminal(&self) -> PrivateStageCommitCoordinates {
        self.terminal
    }
    pub const fn settlement_id(&self) -> [u8; 16] {
        self.settlement
    }
    pub const fn child_sequence(&self) -> u64 {
        self.child.sequence
    }
    pub const fn successor_provider(&self) -> [u8; 32] {
        self.successor_provider
    }
    pub const fn successor_generation(&self) -> u64 {
        self.successor_generation
    }
    pub const fn basis(&self) -> &[u8] {
        self.basis
    }
    pub fn validate_current(&self) -> Result<()> {
        self.gate
            .validate_private_settlement(self.child, self.settlement, self.terminal)
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
}

/// Exact private owner observation after actual original physical/logical
/// custody disposal. The selected static owner must establish all independent
/// proofs; ordinary callback success or a diagnostic replay cannot substitute.
#[cfg(feature = "private-staging-settlement-fixture")]
pub struct PrivateSettlementObservation<'p, 'a> {
    permit: &'p PrivateSettlementPermit<'p, 'a>,
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl<'p, 'a> PrivateSettlementObservation<'p, 'a> {
    pub fn from_owner(
        permit: &'p PrivateSettlementPermit<'p, 'a>,
        original: OriginalOperation<'_>,
        terminal: PrivateStageCommitCoordinates,
    ) -> Result<Self> {
        if original != permit.original || terminal != permit.terminal {
            return Err(denied());
        }
        permit.validate_current()?;
        Ok(Self { permit })
    }
}

/// Explicit selected static owner. First callback is read-only inspection of
/// genuine current physical, typed replay, exact full plan and Security basis;
/// second consumes owner dependencies exactly once after irreversible S1;
/// third repeats current independent authorization before Registry S4.
#[cfg(feature = "private-staging-settlement-fixture")]
pub trait PrivateSettlementPort<'a, E>: PrivateStagingRetirementPort<'a> {
    fn verify_private_settlement(
        &self,
        permit: &PrivateSettlementPermit<'_, 'a>,
        instance: &Self::InstanceToken,
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()>;
    fn dispose_private_dependencies<'p>(
        &self,
        permit: &'p PrivateSettlementPermit<'p, 'a>,
        instance: &Self::InstanceToken,
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateSettlementObservation<'p, 'a>>;
    fn recheck_private_settlement_authorization(
        &self,
        permit: &PrivateSettlementPermit<'_, 'a>,
        instance: &Self::InstanceToken,
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()>;
}

/// Local private claim-transfer observation, not a serving Registry port.
#[cfg(feature = "private-staging-settlement-fixture")]
#[must_use]
pub struct PrivateSettlement {
    successor: u64,
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl PrivateSettlement {
    pub const fn successor_ordinal(&self) -> u64 {
        self.successor
    }
}

#[cfg(feature = "private-staging-settlement-fixture")]
impl<'h, 'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, 'h, 'a, '_, P> {
    pub fn private_settlement_id(&self) -> [u8; 16] {
        let mut id = [0; 16];
        id[..8].copy_from_slice(&self.database.identity.incarnation().to_be_bytes());
        id[8..].copy_from_slice(&self.child.sequence.to_be_bytes());
        id
    }

    /// Deterministic local record preimage. No public wire format. The static
    /// owner separately validates the exact complete evidence basis.
    pub fn private_settlement_record<Q>(
        &self,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        terminal: PrivateStageCommitCoordinates,
        basis: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<samueldb_resource::ChargedBuffer<'a, Vec<u8>>> {
        use samueldb_resource::ChargedBuffer;
        let original = self.original;
        let kind = original.kind().as_bytes();
        let key = original.key();
        let scope = original.scope();
        let kind_len = u64::try_from(kind.len()).map_err(|_| denied())?;
        let key_len = u64::try_from(key.len()).map_err(|_| denied())?;
        let basis_len = u64::try_from(basis.len()).map_err(|_| denied())?;
        let incarnation = self.database.identity.incarnation().to_be_bytes();
        let generation = self.database.identity.generation().to_be_bytes();
        let old_provider = self.database.identity.provider();
        let new_provider = successor.descriptor().provider_qualification();
        let new_generation = successor.generation().to_be_bytes();
        let store = original.store_id().bytes();
        let tenant = scope.tenant();
        let client = scope.client();
        let scope_rev = scope.scope_revision().to_be_bytes();
        let window = original.window().to_be_bytes();
        let digest = original.digest();
        let position = terminal.position.to_be_bytes();
        let wal_object = terminal.wal_object.to_be_bytes();
        let ordinal = terminal.wal_ordinal.to_be_bytes();
        let settlement = self.private_settlement_id();
        let kind_len = kind_len.to_be_bytes();
        let key_len = key_len.to_be_bytes();
        let basis_len = basis_len.to_be_bytes();
        let parts: &[&[u8]] = &[
            &settlement,
            &incarnation,
            &generation,
            &old_provider,
            &new_provider,
            &new_generation,
            &store,
            &tenant,
            &client,
            &scope_rev,
            &window,
            &kind_len,
            kind,
            &key_len,
            key,
            &digest,
            &terminal.transaction,
            &terminal.object,
            &position,
            &terminal.wal_writer,
            &wal_object,
            &ordinal,
            &basis_len,
            basis,
        ];
        let count = parts
            .iter()
            .try_fold(0_u64, |total, bytes| {
                total.checked_add(u64::try_from(bytes.len()).ok()?)
            })
            .ok_or_else(denied)?;
        grant.check_input_bytes(count)?;
        grant.consume_work(count)?;
        let mut exact: ChargedBuffer<'a, Vec<u8>> = grant.try_retained_vector(count)?;
        for part in parts {
            for &byte in *part {
                exact.try_push(byte)?;
            }
        }
        Ok(exact)
    }

    /// Same original outcome after a lost local reply, using the exact
    /// original live Core and Registry roots and complete retained record.
    /// Never invokes owner callbacks or reconstructs a serving port.
    pub fn resolve_private_settlement(
        &self,
        settlement: [u8; 16],
        exact: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<u64> {
        if settlement != self.private_settlement_id() {
            return Err(denied());
        }
        self.database
            .with_port(|p| p.resolve_private_handoff(settlement, exact, grant))
            .and_then(|ordinal| {
                let n = u64::try_from(exact.len()).map_err(|_| denied())?;
                grant.consume_work(n)?;
                self.database
                    .gate
                    .verify_settled_record(self.child, settlement, exact)?;
                Ok(ordinal)
            })
    }

    /// S1–S4 actual local private settlement. Selection is irreversible;
    /// any failure after S1 holds the exact original owner/claim. The
    /// separately reviewed active successor is only a reserved nonserving
    /// local claim. No ordinary or private successor writer admission.
    pub fn settle_private_stage<E, Q>(
        &self,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        basis: &[u8],
        evidence: &mut E,
        successor_grant: RequestGrant<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateSettlement>
    where
        P: PrivateSettlementPort<'a, E>,
    {
        self.settle_private_stage_inner(successor, basis, evidence, successor_grant, grant)
            .map(|(result, _)| result)
    }

    /// Explicit S4 route preserving its actual move-only rooted handoff for
    /// later selected nonserving qualification. Diagnostic lost-reply lookup
    /// cannot reconstruct this capability.
    #[cfg(feature = "private-staging-successor-fixture")]
    pub fn settle_private_stage_for_successor<E, Q>(
        &self,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        basis: &[u8],
        evidence: &mut E,
        successor_grant: RequestGrant<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivatePendingSuccessor<'h, 'a>>
    where
        P: PrivateSettlementPort<'a, E>,
    {
        self.settle_private_stage_inner(successor, basis, evidence, successor_grant, grant)
            .map(|(result, handoff)| PrivatePendingSuccessor {
                ordinal: result.successor,
                handoff,
            })
    }

    fn settle_private_stage_inner<E, Q>(
        &self,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        basis: &[u8],
        evidence: &mut E,
        successor_grant: RequestGrant<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<(PrivateSettlement, samueldb_registry::PrivateHandoff<'h, 'a>)>
    where
        P: PrivateSettlementPort<'a, E>,
    {
        use samueldb_resource::PrivateDisposalEscrow;
        let db = self.database;
        if basis.is_empty()
            || !db.same_ledger(grant)?
            || !db.same_ledger(&successor_grant)?
            || !grant.held().fits(db.context.ceiling)
            || !successor_grant.held().fits(db.context.ceiling)
        {
            return Err(denied());
        }
        let (terminal, child_identity) = db.gate.private_settlement_basis(self.child)?;
        let lease_identity = db.with_port(QualifiedPort::private_lease_identity)?;
        let owner = db.adapter_cleanup()?;
        let settlement = self.private_settlement_id();
        let exact = self.private_settlement_record(successor, terminal, basis, grant)?;
        // A second retained independent exact copy is used only for local
        // comparison while the original Registry record owns the first.
        let count = u64::try_from(exact.as_slice().len()).map_err(|_| denied())?;
        grant.consume_work(count)?;
        let mut compare = grant.try_retained_vector(count)?;
        let mut original_record = grant.try_retained_vector(count)?;
        grant.consume_work(count)?;
        for &byte in exact.as_slice() {
            compare.try_push(byte)?;
            original_record.try_push(byte)?;
        }
        let mut child_escrow = PrivateDisposalEscrow::prepare(grant, child_identity)?;
        let mut lease_escrow = match PrivateDisposalEscrow::prepare(grant, lease_identity) {
            Ok(v) => v,
            Err(e) => {
                child_escrow.cancel_before_binding()?;
                return Err(e);
            }
        };
        let child_expectation = child_escrow.expectation();
        let prepared = db.with_port(|p| {
            p.prepare_private_handoff(
                successor,
                settlement,
                exact,
                successor_grant,
                lease_escrow.expectation(),
                child_expectation,
            )
        });
        let prepared = match prepared {
            Ok(v) => v,
            Err(e) => {
                child_escrow.cancel_before_binding()?;
                lease_escrow.cancel_before_binding()?;
                return Err(e);
            }
        };
        let attempt = grant.split_attempt(grant.held());
        let (mut owned, lineage) = match attempt {
            Ok(v) => v,
            Err(e) => {
                child_escrow.cancel_before_binding()?;
                lease_escrow.cancel_before_binding()?;
                return Err(e);
            }
        };
        let permit = PrivateSettlementPermit {
            identity: db.identity.project_same_instance(),
            original: self.original,
            terminal,
            child: self.child,
            settlement,
            successor_provider: successor.descriptor().provider_qualification(),
            successor_generation: successor.generation(),
            basis,
            lineage,
            gate: &db.gate,
        };
        let preflight =
            owner.verify_private_settlement(&permit, &db.instance, evidence, &mut owned);
        if let Err(e) = preflight {
            child_escrow.cancel_before_binding()?;
            lease_escrow.cancel_before_binding()?;
            owned.release_checked()?;
            return Err(e);
        }
        if let Err(e) = db.gate.reserve_private_settlement(
            self.child,
            settlement,
            terminal,
            original_record,
            child_expectation,
        ) {
            child_escrow.cancel_before_binding()?;
            lease_escrow.cancel_before_binding()?;
            owned.release_checked()?;
            return Err(e);
        }
        // All errors after this point conservatively retain original claims.
        let handoff = db.with_port(|p| p.select_private_handoff(prepared))?;
        let observed =
            owner.dispose_private_dependencies(&permit, &db.instance, evidence, &mut owned)?;
        if !core::ptr::eq(observed.permit, &permit) {
            return Err(denied());
        }
        permit.validate_current()?;
        let child = db.gate.take_private_child(self.child, settlement)?;
        if let Err(mut unresolved) = child_escrow.bind(child) {
            unresolved.retain_unresolved();
            return Err(denied());
        }
        let child_receipt = child_escrow.settle()?;
        db.gate
            .attest_private_child(self.child, settlement, &child_receipt)?;
        let lease = handoff.take_old_lease(&child_receipt)?;
        if let Err(mut unresolved) = lease_escrow.bind(lease) {
            unresolved.retain_unresolved();
            return Err(denied());
        }
        let lease_receipt = lease_escrow.settle()?;
        handoff.attest_old_lease_settled(&lease_receipt)?;
        owner.recheck_private_settlement_authorization(
            &permit,
            &db.instance,
            evidence,
            &mut owned,
        )?;
        owned.release_checked()?;
        let successor = handoff.transfer(compare.as_slice())?;
        compare.release_checked()?;
        Ok((PrivateSettlement { successor }, handoff))
    }
}

/// Actual original completed S4 handoff, opaque and move-only. Dropping it
/// leaves the nonserving pending claim counted; no diagnostic can recreate it.
/// ```compile_fail
/// fn forge<'h,'a>() -> samueldb_core::PrivatePendingSuccessor<'h,'a>{
///     samueldb_core::PrivatePendingSuccessor{ordinal:1,handoff:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-successor-fixture")]
#[must_use]
pub struct PrivatePendingSuccessor<'h, 'a> {
    ordinal: u64,
    handoff: samueldb_registry::PrivateHandoff<'h, 'a>,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl PrivatePendingSuccessor<'_, '_> {
    pub const fn successor_ordinal(&self) -> u64 {
        self.ordinal
    }
}

/// Exact fresh selected private successor admission. Not ordinary open,
/// DurableAttempt, public read/write permit, or source-scoped authorization.
/// The fresh owner must independently verify actual exclusive custody and
/// the original complete physical/replay plan before nonserving qualification.
/// ```compile_fail
/// fn forged<'p,'a>() -> samueldb_core::PrivateSuccessorPermit<'p,'a>{
///     samueldb_core::PrivateSuccessorPermit{identity:todo!(),original_identity:todo!(),original:todo!(),
///       next:todo!(),terminal:todo!(),settlement:todo!(),basis:todo!(),record:todo!(),lineage:todo!(),current:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-successor-fixture")]
pub struct PrivateSuccessorPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    original_identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    next: OriginalOperation<'p>,
    terminal: PrivateStageCommitCoordinates,
    settlement: [u8; 16],
    basis: &'p [u8],
    record: &'p [u8],
    lineage: samueldb_resource::AttemptLineage<'a>,
    current: &'p dyn Fn() -> Result<()>,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl<'p, 'a> PrivateSuccessorPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn original_identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.original_identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn next(&self) -> OriginalOperation<'p> {
        self.next
    }
    pub const fn terminal(&self) -> PrivateStageCommitCoordinates {
        self.terminal
    }
    pub const fn settlement_id(&self) -> [u8; 16] {
        self.settlement
    }
    pub const fn child_sequence(&self) -> u64 {
        1
    }
    pub const fn basis(&self) -> &[u8] {
        self.basis
    }
    pub const fn record(&self) -> &[u8] {
        self.record
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
    pub fn validate_current(&self) -> Result<()> {
        (self.current)()
    }
}

/// Exact selected static owner's actual move-only custody product. Owner
/// must retain independently rechecked physical exclusive custody, verified
/// first private plan intent and independently current execution policy.
/// No ordinary result or generic boolean can satisfy this interface.
#[cfg(feature = "private-staging-successor-fixture")]
pub struct PrivateSuccessorObservation<'p, 'a, C> {
    permit: &'p PrivateSuccessorPermit<'p, 'a>,
    custody: C,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl<'p, 'a, C> PrivateSuccessorObservation<'p, 'a, C> {
    pub fn from_owner(
        permit: &'p PrivateSuccessorPermit<'p, 'a>,
        proven_next: OriginalOperation<'_>,
        custody: C,
    ) -> Result<Self> {
        if proven_next != permit.next {
            return Err(denied());
        }
        permit.validate_current()?;
        Ok(Self { permit, custody })
    }
}

/// Separately reviewed fresh successor static owner, not the original
/// retired writer. Custody is an associated concrete move-only product;
/// no actual append or ordinary Open is authorized by this qualification.
#[cfg(feature = "private-staging-successor-fixture")]
pub trait PrivateSuccessorPort<'a, E> {
    type Custody;
    fn qualify_private_successor<'p>(
        &self,
        permit: &'p PrivateSuccessorPermit<'p, 'a>,
        evidence: E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateSuccessorObservation<'p, 'a, Self::Custody>>;
    fn recheck_private_successor(
        &self,
        permit: &PrivateSuccessorPermit<'_, 'a>,
        custody: &mut Self::Custody,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()>;
}

#[cfg(feature = "private-staging-successor-fixture")]
struct PrivateSuccessorChild<'a> {
    grant: Option<RequestGrant<'a>>,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl<'a> PrivateSuccessorChild<'a> {
    fn grant(&self) -> Result<&RequestGrant<'a>> {
        self.grant.as_ref().ok_or_else(unavailable)
    }
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    fn take(&mut self) -> Result<RequestGrant<'a>> {
        self.grant.take().ok_or_else(unavailable)
    }
}
#[cfg(feature = "private-staging-successor-fixture")]
impl Drop for PrivateSuccessorChild<'_> {
    fn drop(&mut self) {
        if let Some(grant) = self.grant.as_mut() {
            grant.retain_unresolved();
        }
    }
}

/// New distinct counted selected nonserving custody. No ordinary or private
/// writer, output, receipt or admission capability is exposed. Dropping
/// cannot infer physical disposal or clear the counted private claim.
/// ```compile_fail
/// fn write<'h,'a,C>(q: samueldb_core::QualifiedPrivateSuccessor<'h,'a,C>){
///     q.write((),todo!(),todo!()).unwrap();
/// }
/// ```
#[cfg(feature = "private-staging-successor-fixture")]
#[must_use]
pub struct QualifiedPrivateSuccessor<'h, 'a, C> {
    identity: DurableIdentity<'h, 'a>,
    _custody: C,
    _child: PrivateSuccessorChild<'a>,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    claim: samueldb_registry::PrivateQualifiedClaim<'h, 'a>,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    dispatch_state: core::cell::Cell<PrivateDispatchState>,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl<'h, 'a, C> QualifiedPrivateSuccessor<'h, 'a, C> {
    pub const fn identity(&self) -> &DurableIdentity<'h, 'a> {
        &self.identity
    }
    pub const fn child_sequence(&self) -> u64 {
        1
    }
}

#[cfg(feature = "private-staging-successor-fixture")]
impl<'h, 'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, 'h, 'a, '_, P> {
    /// Exact one-use selected qualification of the actual pending S4 claim.
    /// Requires same original root and retained record, actual new owner
    /// active binding, distinct fresh operation and resource lineage.
    /// Failure before selection keeps pending token; any failure afterward
    /// retains the exact new counted private child and Registry quarantine.
    #[allow(clippy::too_many_arguments)]
    pub fn qualify_private_successor<E, Q>(
        &self,
        pending: &mut Option<PrivatePendingSuccessor<'h, 'a>>,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        terminal: PrivateStageCommitCoordinates,
        next: OriginalOperation<'_>,
        basis: &[u8],
        record: &[u8],
        evidence: E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<QualifiedPrivateSuccessor<'h, 'a, Q::Custody>>
    where
        Q: PrivateSuccessorPort<'a, E>,
    {
        use samueldb_resource::{Dimension, Quantities};
        let db = self.database;
        let proposed = pending.as_ref().ok_or_else(denied)?;
        if next.store_id() != self.original.store_id()
            || next.scope() != self.original.scope()
            || (next.window() == self.original.window()
                && next.kind() == self.original.kind()
                && next.key() == self.original.key())
            || proposed.ordinal == db.identity.incarnation()
            || !grant.held().fits(db.context.ceiling)
        {
            return Err(denied());
        }
        db.with_port(|p| p.preflight_private_successor(&proposed.handoff, successor, grant))?;
        let expected = self.private_settlement_record(successor, terminal, basis, grant)?;
        if expected.as_slice() != record {
            return Err(denied());
        }
        let bytes = u64::try_from(record.len()).map_err(|_| denied())?;
        grant.consume_work(bytes)?;
        db.gate
            .verify_settled_record(self.child, self.private_settlement_id(), record)?;
        expected.release_checked()?;
        #[cfg(feature = "private-staging-dispatch-fixture")]
        let qualified_operation = private_dispatch_operation_record(next, grant)?;
        let (mut owned, lineage) = grant.split_attempt(grant.held())?;
        let child = owned.split(Quantities::ZERO.with(
            Dimension::RetainedBytes,
            crate::lifecycle::required_child_retained_bytes()?,
        ))?;
        let selection = db.with_port(|p| {
            p.select_private_successor(
                &proposed.handoff,
                successor,
                self.private_settlement_id(),
                record,
                &child,
                lineage,
                &mut owned,
            )
        });
        let selection = match selection {
            Ok(v) => v,
            Err(e) => {
                child.release_checked()?;
                owned.release_checked()?;
                return Err(e);
            }
        };
        let child = PrivateSuccessorChild { grant: Some(child) };
        let selected = pending.take().ok_or_else(unavailable)?;
        let identity = DurableIdentity::new(
            crate::database_id::InstanceIdentity::new(
                &db.context.view,
                DatabaseId::from_lease_sequence(selected.ordinal),
                db.identity.scope(),
            ),
            self.original.store_id(),
            successor.descriptor().provider_qualification(),
            successor.generation(),
        );
        let owner = selection.adapter_for_qualification()?;
        let current = || selection.validate_current();
        let permit = PrivateSuccessorPermit {
            identity: identity.project_same_instance(),
            original_identity: db.identity.project_same_instance(),
            original: self.original,
            next,
            terminal,
            settlement: self.private_settlement_id(),
            basis,
            record,
            lineage,
            current: &current,
        };
        let observed = owner.qualify_private_successor(&permit, evidence, &mut owned)?;
        if !core::ptr::eq(observed.permit, &permit) {
            return Err(denied());
        }
        let mut custody = observed.custody;
        permit.validate_current()?;
        owner.recheck_private_successor(&permit, &mut custody, &mut owned)?;
        permit.validate_current()?;
        owned.release_checked()?;
        #[cfg(not(feature = "private-staging-dispatch-fixture"))]
        selection.qualify_nonserving(child.grant()?)?;
        #[cfg(feature = "private-staging-dispatch-fixture")]
        let claim =
            selection.qualify_nonserving_for_dispatch(child.grant()?, qualified_operation)?;
        Ok(QualifiedPrivateSuccessor {
            identity,
            _custody: custody,
            _child: child,
            #[cfg(feature = "private-staging-dispatch-fixture")]
            claim,
            #[cfg(feature = "private-staging-dispatch-fixture")]
            dispatch_state: core::cell::Cell::new(PrivateDispatchState::Prepared),
        })
    }
}

#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrivateDispatchPhase {
    Prepared,
    DispatchPending,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum PrivateDispatchState {
    Prepared,
    Pending,
    Committed(PrivateDispatchCommitCoordinates),
    NoSubmission,
    Unresolved,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowRecoveryPending(PrivateDispatchCommitCoordinates),
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowRecovered(PrivateDispatchCommitCoordinates),
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowRetirementPending(PrivateDispatchCommitCoordinates),
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowRetired(PrivateDispatchCommitCoordinates),
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowPostStageUnresolved(PrivateDispatchCommitCoordinates),
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    PlanDispositionPending(PrivateDispatchCommitCoordinates),
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    PlanDispositionHeld(PrivateDispatchCommitCoordinates, u64, u64),
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    PlanDispositionUnresolved(PrivateDispatchCommitCoordinates),
    #[cfg(feature = "private-staging-next-owner-fixture")]
    NextOwnerSelected(PrivateDispatchCommitCoordinates),
}

/// Exact selected first private row mutation coordinates. Row batches may
/// contain effects on multiple objects; no arbitrary allocation ObjectID is
/// chosen. Full exact typed request/effect roster verification belongs to
/// actual independent Transaction replay.
#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivateDispatchCommitCoordinates {
    pub transaction: [u8; 16],
    pub position: u64,
    pub wal_writer: [u8; 16],
    pub wal_object: u64,
    pub wal_ordinal: u64,
    pub effect_count: u64,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl PrivateDispatchCommitCoordinates {
    fn follows(self, prior: PrivateStageCommitCoordinates) -> bool {
        self.transaction != [0; 16]
            && self.transaction != prior.transaction
            && self.effect_count > 0
            && prior.position.checked_add(1) == Some(self.position)
            && self.wal_writer == prior.wal_writer
            && self.wal_object == prior.wal_object
            && prior
                .wal_ordinal
                .checked_add(self.effect_count)
                .and_then(|v| v.checked_add(2))
                == Some(self.wal_ordinal)
    }
}

/// Canonical in-memory comparison preimage of exact selected first operation.
/// No wire format or ordinary retry identity is created.
#[cfg(feature = "private-staging-dispatch-fixture")]
fn private_dispatch_operation_record<'a>(
    next: OriginalOperation<'_>,
    grant: &mut RequestGrant<'a>,
) -> Result<samueldb_resource::ChargedBuffer<'a, Vec<u8>>> {
    let kind = next.kind().as_bytes();
    let key = next.key();
    let kind_len = u64::try_from(kind.len())
        .map_err(|_| denied())?
        .to_be_bytes();
    let key_len = u64::try_from(key.len())
        .map_err(|_| denied())?
        .to_be_bytes();
    let store = next.store_id().bytes();
    let tenant = next.scope().tenant();
    let client = next.scope().client();
    let revision = next.scope().scope_revision().to_be_bytes();
    let window = next.window().to_be_bytes();
    let digest = next.digest();
    let parts: &[&[u8]] = &[
        &store, &tenant, &client, &revision, &window, &kind_len, kind, &key_len, key, &digest,
    ];
    let count = parts
        .iter()
        .try_fold(0u64, |sum, v| sum.checked_add(u64::try_from(v.len()).ok()?))
        .ok_or_else(denied)?;
    grant.check_input_bytes(count)?;
    grant.consume_work(count)?;
    let mut bytes = grant.try_retained_vector(count)?;
    for part in parts {
        for &byte in *part {
            bytes.try_push(byte)?;
        }
    }
    Ok(bytes)
}

/// Exact independently qualified original private continuation attempt.
/// New runtime identity and fresh dispatch lineage remain distinct from
/// retained original physical pair and immutable exact S4/next preimages.
/// This is never ordinary DurableAttempt, public writer or receipt.
/// ```compile_fail
/// fn forge<'p,'a>() -> samueldb_core::PrivateDispatchPermit<'p,'a> {
///     samueldb_core::PrivateDispatchPermit{identity:todo!(),original_identity:todo!(),
///       original:todo!(),next:todo!(),terminal:todo!(),settlement:todo!(),basis:todo!(),
///       record:todo!(),lineage:todo!(),state:todo!(),claim:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct PrivateDispatchPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    original_identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    next: OriginalOperation<'p>,
    terminal: PrivateStageCommitCoordinates,
    settlement: [u8; 16],
    basis: &'p [u8],
    record: &'p [u8],
    lineage: samueldb_resource::AttemptLineage<'a>,
    state: &'p core::cell::Cell<PrivateDispatchState>,
    claim: &'p samueldb_registry::PrivateQualifiedClaim<'p, 'a>,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'p, 'a> PrivateDispatchPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn original_identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.original_identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn next(&self) -> OriginalOperation<'p> {
        self.next
    }
    pub const fn terminal(&self) -> PrivateStageCommitCoordinates {
        self.terminal
    }
    pub const fn settlement_id(&self) -> [u8; 16] {
        self.settlement
    }
    pub const fn basis(&self) -> &[u8] {
        self.basis
    }
    pub const fn record(&self) -> &[u8] {
        self.record
    }
    pub const fn child_sequence(&self) -> u64 {
        1
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
    pub fn phase(&self) -> PrivateDispatchPhase {
        if self.state.get() == PrivateDispatchState::Prepared {
            PrivateDispatchPhase::Prepared
        } else {
            PrivateDispatchPhase::DispatchPending
        }
    }
    pub fn validate_current(&self) -> Result<()> {
        match self.state.get() {
            PrivateDispatchState::Prepared => self.claim.validate_prepared(),
            PrivateDispatchState::Pending => self.claim.validate_dispatch_pending(),
            _ => Err(denied()),
        }
    }
}

#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum PrivateDispatchDisposition {
    Committed(PrivateDispatchCommitCoordinates),
    NoSubmission,
}

/// Exact statically reviewed actual owner observation for selected pending
/// attempt. Positive commit requires actual same-file append and separate
/// barrier, complete independent typed replay and current separate policy;
/// no caller-provided boolean or ordinary Completed is accepted.
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct PrivateDispatchObservation<'p, 'a> {
    permit: &'p PrivateDispatchPermit<'p, 'a>,
    outcome: PrivateDispatchDisposition,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'p, 'a> PrivateDispatchObservation<'p, 'a> {
    pub fn from_owner_commit(
        permit: &'p PrivateDispatchPermit<'p, 'a>,
        observed_next: OriginalOperation<'_>,
        coordinates: PrivateDispatchCommitCoordinates,
    ) -> Result<Self> {
        if permit.phase() != PrivateDispatchPhase::DispatchPending
            || observed_next != permit.next
            || !coordinates.follows(permit.terminal)
        {
            return Err(denied());
        }
        permit.validate_current()?;
        Ok(Self {
            permit,
            outcome: PrivateDispatchDisposition::Committed(coordinates),
        })
    }
    pub fn from_owner_no_submission(
        permit: &'p PrivateDispatchPermit<'p, 'a>,
        observed_next: OriginalOperation<'_>,
    ) -> Result<Self> {
        if permit.phase() != PrivateDispatchPhase::DispatchPending || observed_next != permit.next {
            return Err(denied());
        }
        permit.validate_current()?;
        Ok(Self {
            permit,
            outcome: PrivateDispatchDisposition::NoSubmission,
        })
    }
}

/// Independently reviewed same static successor owner. Preparation may
/// acquire provider-only writable custody under held lock but must not
/// append. Actual submit receives the exact selected pending permit and
/// separately current dispatch authorization; unknown is an error, not an
/// ordinary result. Custody remains owned by the original private instance.
#[cfg(feature = "private-staging-dispatch-fixture")]
pub trait PrivateDispatchPort<'a, C, E> {
    fn prepare_private_dispatch(
        &self,
        permit: &PrivateDispatchPermit<'_, 'a>,
        custody: &mut C,
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()>;
    fn submit_private_dispatch<'p>(
        &self,
        permit: &'p PrivateDispatchPermit<'p, 'a>,
        custody: &mut C,
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateDispatchObservation<'p, 'a>>;
}

/// Inert local known private physical/typed result, not a public receipt,
/// ordinary Completed, Model serving install, or further stage admission.
#[cfg(feature = "private-staging-dispatch-fixture")]
#[must_use]
pub struct PrivateDispatchResult {
    outcome: PrivateDispatchDisposition,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl PrivateDispatchResult {
    pub fn private_commit_coordinates(&self) -> Option<PrivateDispatchCommitCoordinates> {
        match self.outcome {
            PrivateDispatchDisposition::Committed(c) => Some(c),
            _ => None,
        }
    }
    pub fn no_submission(&self) -> bool {
        self.outcome == PrivateDispatchDisposition::NoSubmission
    }
}

#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'h, 'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, 'h, 'a, '_, P> {
    /// One actual selected first private dispatch of the same exact planned
    /// operation from genuine qualified private custody. Verify exact
    /// original and successor context, actual static owner and current policy
    /// before selection and effect. Any possible effect/unknown retains
    /// original child/claim/custody and never admits another operation.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_private_successor<C, E, Q>(
        &self,
        qualified: &mut QualifiedPrivateSuccessor<'h, 'a, C>,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        terminal: PrivateStageCommitCoordinates,
        next: OriginalOperation<'_>,
        basis: &[u8],
        record: &[u8],
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateDispatchResult>
    where
        Q: PrivateDispatchPort<'a, C, E>,
    {
        use samueldb_registry::PrivateClaimDisposition;
        let db = self.database;
        if qualified.dispatch_state.get() != PrivateDispatchState::Prepared
            || next.store_id() != self.original.store_id()
            || next.scope() != self.original.scope()
            || qualified.identity.store_id() != self.original.store_id()
            || qualified.identity.scope() != db.identity.scope()
            || qualified.identity.generation() != successor.generation()
            || qualified.identity.provider() != successor.descriptor().provider_qualification()
            || qualified
                .identity
                .instance()
                .project_for_host(&db.context.view)
                .is_err()
            || !grant.held().fits(db.context.ceiling)
        {
            return Err(denied());
        }
        let owner = qualified
            .claim
            .preflight_owner(successor, qualified._child.grant()?, grant)?;
        // Both retained original Core and Registry records must match all
        // immutable original/next operation inputs before owner preparation.
        let expected = self.private_settlement_record(successor, terminal, basis, grant)?;
        if expected.as_slice() != record {
            return Err(denied());
        }
        let count = u64::try_from(record.len()).map_err(|_| denied())?;
        grant.consume_work(count)?;
        db.gate
            .verify_settled_record(self.child, self.private_settlement_id(), record)?;
        expected.release_checked()?;
        let operation = private_dispatch_operation_record(next, grant)?;
        qualified
            .claim
            .compare_prepared(record, operation.as_slice(), grant)?;
        let (mut owned, lineage) = grant.split_attempt(grant.held())?;
        let permit = PrivateDispatchPermit {
            identity: qualified.identity.project_same_instance(),
            original_identity: db.identity.project_same_instance(),
            original: self.original,
            next,
            terminal,
            settlement: self.private_settlement_id(),
            basis,
            record,
            lineage,
            state: &qualified.dispatch_state,
            claim: &qualified.claim,
        };
        let prepared =
            owner.prepare_private_dispatch(&permit, &mut qualified._custody, evidence, &mut owned);
        if let Err(e) = prepared {
            qualified
                .dispatch_state
                .set(PrivateDispatchState::Unresolved);
            // Retain before any fallible Registry observation: preparation
            // has no submission, but physical owner custody may be unknown.
            owned.retain_unresolved();
            qualified.claim.fence_preparation()?;
            return Err(e);
        }
        if let Err(e) = qualified.claim.select_dispatch(
            record,
            operation.as_slice(),
            qualified._child.grant()?,
            lineage,
            &mut owned,
        ) {
            qualified
                .dispatch_state
                .set(PrivateDispatchState::Unresolved);
            owned.retain_unresolved();
            let _ = qualified.claim.fence_preparation();
            return Err(e);
        }
        qualified.dispatch_state.set(PrivateDispatchState::Pending);
        let result = (|| {
            permit.validate_current()?;
            let observed = owner.submit_private_dispatch(
                &permit,
                &mut qualified._custody,
                evidence,
                &mut owned,
            )?;
            if !core::ptr::eq(observed.permit, &permit)
                || !qualified.claim.matches_dispatch_attempt(&owned)?
            {
                return Err(denied());
            }
            permit.validate_current()?;
            Ok(observed.outcome)
        })();
        let result = match result {
            Ok(outcome) => {
                let settled = owned
                    .release_checked()
                    .and_then(|()| operation.release_checked());
                if let Err(e) = settled {
                    qualified
                        .dispatch_state
                        .set(PrivateDispatchState::Unresolved);
                    qualified
                        .claim
                        .finish_dispatch(PrivateClaimDisposition::Unresolved)?;
                    return Err(e);
                }
                let disposition = match outcome {
                    PrivateDispatchDisposition::Committed(_) => PrivateClaimDisposition::Committed,
                    PrivateDispatchDisposition::NoSubmission => {
                        PrivateClaimDisposition::NoSubmission
                    }
                };
                if let Err(e) = qualified.claim.finish_dispatch(disposition) {
                    qualified
                        .dispatch_state
                        .set(PrivateDispatchState::Unresolved);
                    return Err(e);
                }
                qualified.dispatch_state.set(match outcome {
                    PrivateDispatchDisposition::Committed(coordinates) => {
                        PrivateDispatchState::Committed(coordinates)
                    }
                    PrivateDispatchDisposition::NoSubmission => PrivateDispatchState::NoSubmission,
                });
                outcome
            }
            Err(e) => {
                owned.retain_unresolved();
                qualified
                    .dispatch_state
                    .set(PrivateDispatchState::Unresolved);
                qualified
                    .claim
                    .finish_dispatch(PrivateClaimDisposition::Unresolved)?;
                return Err(e);
            }
        };
        Ok(PrivateDispatchResult { outcome: result })
    }
}

/// Separate selected post-row logical recovery and actual original-owner
/// retirement phases. Neither an ordinary attempt nor another dispatch.
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrivatePostStagePhase {
    Recovery,
    Retirement,
}

/// Genuine exact original known committed row, rooted actual fresh selected
/// owner and complete retained S4/row operation record; fresh separate Resource
/// lineage for current poststage proof. No ordinary attempt or writer mint.
/// ```compile_fail
/// fn forge<'p,'a>()->samueldb_core::PrivatePostStagePermit<'p,'a>{
///   samueldb_core::PrivatePostStagePermit{identity:todo!(),original_identity:todo!(),original:todo!(),
///     next:todo!(),terminal:todo!(),prior_terminal:todo!(),settlement:todo!(),basis:todo!(),
///     record:todo!(),lineage:todo!(),phase:todo!(),claim:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct PrivatePostStagePermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    original_identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    next: OriginalOperation<'p>,
    terminal: PrivateDispatchCommitCoordinates,
    prior_terminal: PrivateStageCommitCoordinates,
    settlement: [u8; 16],
    basis: &'p [u8],
    record: &'p [u8],
    lineage: samueldb_resource::AttemptLineage<'a>,
    phase: PrivatePostStagePhase,
    claim: &'p samueldb_registry::PrivateQualifiedClaim<'p, 'a>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub type PrivateRowRecoveryPermit<'p, 'a> = PrivatePostStagePermit<'p, 'a>;
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub type PrivateRowRetirementPermit<'p, 'a> = PrivatePostStagePermit<'p, 'a>;
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'p, 'a> PrivatePostStagePermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn original_identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.original_identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn next(&self) -> OriginalOperation<'p> {
        self.next
    }
    pub const fn terminal(&self) -> PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn prior_terminal(&self) -> PrivateStageCommitCoordinates {
        self.prior_terminal
    }
    pub const fn settlement_id(&self) -> [u8; 16] {
        self.settlement
    }
    pub const fn basis(&self) -> &[u8] {
        self.basis
    }
    pub const fn record(&self) -> &[u8] {
        self.record
    }
    pub const fn phase(&self) -> PrivatePostStagePhase {
        self.phase
    }
    pub const fn child_sequence(&self) -> u64 {
        1
    }
    pub const fn lineage(&self) -> samueldb_resource::AttemptLineage<'a> {
        self.lineage
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
    pub fn validate_current(&self) -> Result<()> {
        self.claim.validate_post_stage(match self.phase {
            PrivatePostStagePhase::Recovery => samueldb_registry::PrivateRowPhase::Recovery,
            PrivatePostStagePhase::Retirement => samueldb_registry::PrivateRowPhase::Retirement,
        })
    }
}

/// Actual independent complete recovered logical owner product. Static
/// owner must derive exact row operation and terminal from actual retained
/// confirmed Native postimage and typed replay, not the requested operation.
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct PrivateRowRecoveryObservation<'p, 'a, R> {
    permit: &'p PrivatePostStagePermit<'p, 'a>,
    recovered: R,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'p, 'a, R> PrivateRowRecoveryObservation<'p, 'a, R> {
    pub fn from_owner(
        permit: &'p PrivatePostStagePermit<'p, 'a>,
        observed_row: OriginalOperation<'_>,
        coords: PrivateDispatchCommitCoordinates,
        recovered: R,
    ) -> Result<Self> {
        if permit.phase() != PrivatePostStagePhase::Recovery
            || observed_row != permit.next
            || coords != permit.terminal
        {
            return Err(denied());
        }
        permit.validate_current()?;
        Ok(Self { permit, recovered })
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub trait PrivateRowRecoveryPort<'a, C, E> {
    type RecoveredCustody;
    fn recover_private_row<'p>(
        &self,
        permit: &'p PrivatePostStagePermit<'p, 'a>,
        custody: &mut C,
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateRowRecoveryObservation<'p, 'a, Self::RecoveredCustody>>;
    fn recheck_recovered_private_row(
        &self,
        permit: &PrivatePostStagePermit<'_, 'a>,
        custody: &mut C,
        recovered: &mut Self::RecoveredCustody,
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()>;
}

/// Exact selected checked recovered physical and logical original owner
/// disposition. Neither prior create retirement nor generic bool attests
/// the new row owner. Result only for the actual original Retirement permit.
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct PrivateRowRetirementObservation<'p, 'a> {
    permit: &'p PrivatePostStagePermit<'p, 'a>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'p, 'a> PrivateRowRetirementObservation<'p, 'a> {
    pub fn from_owner(
        permit: &'p PrivatePostStagePermit<'p, 'a>,
        observed_row: OriginalOperation<'_>,
        coords: PrivateDispatchCommitCoordinates,
    ) -> Result<Self> {
        if permit.phase() != PrivatePostStagePhase::Retirement
            || observed_row != permit.next
            || coords != permit.terminal
        {
            return Err(denied());
        }
        permit.validate_current()?;
        Ok(Self { permit })
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub trait PrivateRowRetirementPort<'a, C, R, E> {
    fn retire_private_row<'p>(
        &self,
        permit: &'p PrivatePostStagePermit<'p, 'a>,
        custody: &mut Option<C>,
        recovered: &mut Option<R>,
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateRowRetirementObservation<'p, 'a>>;
}

/// Retain actual physical and recovered logical ownership together, including
/// failure after actual recovery product creation. No public read, dispatch,
/// release, next-stage or ordinary serving state.
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[must_use]
pub struct RecoveredPrivateSuccessor<'h, 'a, C, R> {
    identity: DurableIdentity<'h, 'a>,
    custody: Option<C>,
    recovered: Option<R>,
    child: PrivateSuccessorChild<'a>,
    claim: samueldb_registry::PrivateQualifiedClaim<'h, 'a>,
    state: core::cell::Cell<PrivateDispatchState>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'h, 'a, C, R> RecoveredPrivateSuccessor<'h, 'a, C, R> {
    pub const fn identity(&self) -> &DurableIdentity<'h, 'a> {
        &self.identity
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[must_use]
pub struct PrivateRowRecoveryResult {
    terminal: PrivateDispatchCommitCoordinates,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl PrivateRowRecoveryResult {
    pub const fn private_commit_coordinates(&self) -> PrivateDispatchCommitCoordinates {
        self.terminal
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[must_use]
pub struct PrivateRowRetirementResult {
    terminal: PrivateDispatchCommitCoordinates,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl PrivateRowRetirementResult {
    pub const fn private_commit_coordinates(&self) -> PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn claim_held(&self) -> bool {
        true
    }
}

#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'h, 'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, 'h, 'a, '_, P> {
    /// Exact actual known row recovery into an independently recovered
    /// private Catalog/Model owner; no public/ordinary admission or reappend.
    /// Retain any produced logical owner alongside physical custody even
    /// after failed recheck/accounting, without a positive recovery result.
    #[allow(clippy::too_many_arguments)]
    pub fn recover_private_row<C, E, Q>(
        &self,
        qualified: &mut Option<QualifiedPrivateSuccessor<'h, 'a, C>>,
        recovered_owner: &mut Option<RecoveredPrivateSuccessor<'h, 'a, C, Q::RecoveredCustody>>,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        prior_terminal: PrivateStageCommitCoordinates,
        row: OriginalOperation<'_>,
        basis: &[u8],
        record: &[u8],
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateRowRecoveryResult>
    where
        Q: PrivateRowRecoveryPort<'a, C, E>,
    {
        use samueldb_registry::PrivateRowPhase;
        if recovered_owner.is_some() {
            return Err(denied());
        }
        let db = self.database;
        let mut retained = None;
        let (terminal, result) = {
            let q = qualified.as_mut().ok_or_else(denied)?;
            let PrivateDispatchState::Committed(terminal) = q.dispatch_state.get() else {
                return Err(denied());
            };
            if !terminal.follows(prior_terminal)
                || row.store_id() != self.original.store_id()
                || row.scope() != self.original.scope()
                || !grant.held().fits(db.context.ceiling)
                || q.identity.store_id() != self.original.store_id()
                || q.identity
                    .instance()
                    .project_for_host(&db.context.view)
                    .is_err()
                || q.identity.scope() != db.identity.scope()
            {
                return Err(denied());
            }
            let owner = q.claim.preflight_post_owner(
                successor,
                q._child.grant()?,
                PrivateRowPhase::Recovery,
                grant,
            )?;
            let expected =
                self.private_settlement_record(successor, prior_terminal, basis, grant)?;
            let comparison = (|| {
                if expected.as_slice() != record {
                    return Err(denied());
                }
                grant.consume_work(u64::try_from(record.len()).map_err(|_| denied())?)?;
                db.gate
                    .verify_settled_record(self.child, self.private_settlement_id(), record)
            })();
            expected.release_checked()?;
            comparison?;
            let operation = private_dispatch_operation_record(row, grant)?;
            let (mut owned, lineage) = match grant.split_attempt(grant.held()) {
                Ok(v) => v,
                Err(e) => {
                    operation.release_checked()?;
                    return Err(e);
                }
            };
            if let Err(e) = q.claim.begin_post_stage(
                PrivateRowPhase::Recovery,
                record,
                operation.as_slice(),
                q._child.grant()?,
                lineage,
                None,
                &mut owned,
            ) {
                owned.release_checked()?;
                operation.release_checked()?;
                return Err(e);
            }
            q.dispatch_state
                .set(PrivateDispatchState::RowRecoveryPending(terminal));
            let permit = PrivatePostStagePermit {
                identity: q.identity.project_same_instance(),
                original_identity: db.identity.project_same_instance(),
                original: self.original,
                next: row,
                terminal,
                prior_terminal,
                settlement: self.private_settlement_id(),
                basis,
                record,
                lineage,
                phase: PrivatePostStagePhase::Recovery,
                claim: &q.claim,
            };
            let result = (|| {
                permit.validate_current()?;
                let observed =
                    owner.recover_private_row(&permit, &mut q._custody, evidence, &mut owned)?;
                let matches = core::ptr::eq(observed.permit, &permit);
                retained = Some(observed.recovered);
                if !matches {
                    return Err(denied());
                }
                owner.recheck_recovered_private_row(
                    &permit,
                    &mut q._custody,
                    retained.as_mut().ok_or_else(denied)?,
                    evidence,
                    &mut owned,
                )?;
                if !q
                    .claim
                    .matches_post_attempt(PrivateRowPhase::Recovery, &owned)?
                {
                    return Err(denied());
                }
                permit.validate_current()
            })();
            let result = match result {
                Ok(()) => {
                    let settled = owned
                        .release_checked()
                        .and_then(|()| operation.release_checked());
                    match settled {
                        Ok(()) => q.claim.finish_row_recovery(true),
                        Err(e) => {
                            let _ = q.claim.finish_row_recovery(false);
                            Err(e)
                        }
                    }
                }
                Err(e) => {
                    owned.retain_unresolved();
                    let _ = q.claim.finish_row_recovery(false);
                    Err(e)
                }
            };
            q.dispatch_state.set(if result.is_ok() {
                PrivateDispatchState::RowRecovered(terminal)
            } else {
                PrivateDispatchState::RowPostStageUnresolved(terminal)
            });
            (terminal, result)
        };
        if let Some(recovered) = retained {
            let q = qualified.take().ok_or_else(unavailable)?;
            *recovered_owner = Some(RecoveredPrivateSuccessor {
                identity: q.identity,
                custody: Some(q._custody),
                recovered: Some(recovered),
                child: q._child,
                claim: q.claim,
                state: q.dispatch_state,
            });
        }
        result?;
        Ok(PrivateRowRecoveryResult { terminal })
    }

    /// Once-only actual original row owner retirement and exact fresh child
    /// plus lease disposal. The old create escrow cannot substitute. StoreID
    /// remains counted nonserving; no next unplanned claim/ordinary admission.
    #[allow(clippy::too_many_arguments)]
    pub fn retire_private_row<C, R, E, Q>(
        &self,
        recovered: &mut RecoveredPrivateSuccessor<'h, 'a, C, R>,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        prior_terminal: PrivateStageCommitCoordinates,
        row: OriginalOperation<'_>,
        basis: &[u8],
        record: &[u8],
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateRowRetirementResult>
    where
        Q: PrivateRowRetirementPort<'a, C, R, E>,
    {
        use samueldb_registry::PrivateRowPhase;
        use samueldb_resource::PrivateDisposalEscrow;
        let db = self.database;
        let PrivateDispatchState::RowRecovered(terminal) = recovered.state.get() else {
            return Err(denied());
        };
        if recovered.custody.is_none()
            || recovered.recovered.is_none()
            || !terminal.follows(prior_terminal)
            || row.store_id() != self.original.store_id()
            || row.scope() != self.original.scope()
            || !grant.held().fits(db.context.ceiling)
            || recovered
                .identity
                .instance()
                .project_for_host(&db.context.view)
                .is_err()
            || recovered.identity.store_id() != self.original.store_id()
        {
            return Err(denied());
        }
        let owner = recovered.claim.preflight_post_owner(
            successor,
            recovered.child.grant()?,
            PrivateRowPhase::Retirement,
            grant,
        )?;
        let expected = self.private_settlement_record(successor, prior_terminal, basis, grant)?;
        let comparison = (|| {
            if expected.as_slice() != record {
                return Err(denied());
            }
            grant.consume_work(u64::try_from(record.len()).map_err(|_| denied())?)?;
            db.gate
                .verify_settled_record(self.child, self.private_settlement_id(), record)
        })();
        expected.release_checked()?;
        comparison?;
        let child_identity = recovered.child.grant()?.private_disposal_identity();
        let lease_identity = recovered.claim.row_lease_identity()?;
        let operation = private_dispatch_operation_record(row, grant)?;
        let mut child_escrow = match PrivateDisposalEscrow::prepare(grant, child_identity) {
            Ok(v) => v,
            Err(e) => {
                operation.release_checked()?;
                return Err(e);
            }
        };
        let mut lease_escrow = match PrivateDisposalEscrow::prepare(grant, lease_identity) {
            Ok(v) => v,
            Err(e) => {
                child_escrow.cancel_before_binding()?;
                operation.release_checked()?;
                return Err(e);
            }
        };
        let (mut owned, lineage) = match grant.split_attempt(grant.held()) {
            Ok(v) => v,
            Err(e) => {
                child_escrow.cancel_before_binding()?;
                lease_escrow.cancel_before_binding()?;
                operation.release_checked()?;
                return Err(e);
            }
        };
        if let Err(e) = recovered.claim.begin_post_stage(
            PrivateRowPhase::Retirement,
            record,
            operation.as_slice(),
            recovered.child.grant()?,
            lineage,
            Some((child_escrow.expectation(), lease_escrow.expectation())),
            &mut owned,
        ) {
            child_escrow.cancel_before_binding()?;
            lease_escrow.cancel_before_binding()?;
            owned.release_checked()?;
            operation.release_checked()?;
            return Err(e);
        }
        recovered
            .state
            .set(PrivateDispatchState::RowRetirementPending(terminal));
        let permit = PrivatePostStagePermit {
            identity: recovered.identity.project_same_instance(),
            original_identity: db.identity.project_same_instance(),
            original: self.original,
            next: row,
            terminal,
            prior_terminal,
            settlement: self.private_settlement_id(),
            basis,
            record,
            lineage,
            phase: PrivatePostStagePhase::Retirement,
            claim: &recovered.claim,
        };
        let actual = (|| {
            permit.validate_current()?;
            let observed = owner.retire_private_row(
                &permit,
                &mut recovered.custody,
                &mut recovered.recovered,
                evidence,
                &mut owned,
            )?;
            if !core::ptr::eq(observed.permit, &permit)
                || recovered.custody.is_some()
                || recovered.recovered.is_some()
                || !recovered
                    .claim
                    .matches_post_attempt(PrivateRowPhase::Retirement, &owned)?
            {
                return Err(denied());
            }
            permit.validate_current()
        })();
        if let Err(e) = actual {
            owned.retain_unresolved();
            recovered
                .state
                .set(PrivateDispatchState::RowPostStageUnresolved(terminal));
            let _ = recovered.claim.fence_row_retirement();
            return Err(e);
        }
        if let Err(e) = owned
            .release_checked()
            .and_then(|()| operation.release_checked())
        {
            recovered
                .state
                .set(PrivateDispatchState::RowPostStageUnresolved(terminal));
            let _ = recovered.claim.fence_row_retirement();
            return Err(e);
        }
        let settled = (|| {
            let child = recovered.child.take()?;
            if let Err(mut held) = child_escrow.bind(child) {
                held.retain_unresolved();
                return Err(denied());
            }
            let child_receipt = child_escrow.settle()?;
            let lease = recovered.claim.take_retired_row_lease(&child_receipt)?;
            if let Err(mut held) = lease_escrow.bind(lease) {
                held.retain_unresolved();
                return Err(denied());
            }
            let lease_receipt = lease_escrow.settle()?;
            recovered.claim.attest_retired_row_lease(&lease_receipt)
        })();
        recovered.state.set(if settled.is_ok() {
            PrivateDispatchState::RowRetired(terminal)
        } else {
            PrivateDispatchState::RowPostStageUnresolved(terminal)
        });
        if settled.is_err() {
            let _ = recovered.claim.fence_row_retirement();
        }
        settled?;
        Ok(PrivateRowRetirementResult { terminal })
    }
}

/// Genuine selected current review after known exact checked row retirement,
/// distinct from recovery, retirement, writer admission and publication.
/// ```compile_fail
/// fn forge<'p,'a>()->samueldb_core::PrivatePlanDispositionPermit<'p,'a>{
///  samueldb_core::PrivatePlanDispositionPermit{identity:todo!(),original_identity:todo!(),original:todo!(),next:todo!(),terminal:todo!(),prior_terminal:todo!(),settlement:todo!(),basis:todo!(),record:todo!(),lineage:todo!(),claim:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub struct PrivatePlanDispositionPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    original_identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    next: OriginalOperation<'p>,
    terminal: PrivateDispatchCommitCoordinates,
    prior_terminal: PrivateStageCommitCoordinates,
    settlement: [u8; 16],
    basis: &'p [u8],
    record: &'p [u8],
    lineage: samueldb_resource::AttemptLineage<'a>,
    claim: &'p samueldb_registry::PrivateQualifiedClaim<'p, 'a>,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'p, 'a> PrivatePlanDispositionPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn original_identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.original_identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn next(&self) -> OriginalOperation<'p> {
        self.next
    }
    pub const fn terminal(&self) -> PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn prior_terminal(&self) -> PrivateStageCommitCoordinates {
        self.prior_terminal
    }
    pub const fn settlement_id(&self) -> [u8; 16] {
        self.settlement
    }
    pub const fn basis(&self) -> &[u8] {
        self.basis
    }
    pub const fn record(&self) -> &[u8] {
        self.record
    }
    pub const fn child_sequence(&self) -> u64 {
        1
    }
    pub const fn lineage(&self) -> samueldb_resource::AttemptLineage<'a> {
        self.lineage
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(grant)
    }
    pub fn validate_current(&self) -> Result<()> {
        self.claim.validate_plan_disposition()
    }
}

#[cfg(feature = "private-staging-plan-disposition-fixture")]
#[must_use]
pub struct PrivatePlanDispositionObservation<'p, 'a> {
    permit: &'p PrivatePlanDispositionPermit<'p, 'a>,
    committed: u64,
    total: u64,
    next_record: Option<samueldb_resource::ChargedBuffer<'a, Vec<u8>>>,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'p, 'a> PrivatePlanDispositionObservation<'p, 'a> {
    pub fn from_owner(
        p: &'p PrivatePlanDispositionPermit<'p, 'a>,
        observed_row: OriginalOperation<'_>,
        coords: PrivateDispatchCommitCoordinates,
        committed: u64,
        total: u64,
        next: Option<OriginalOperation<'_>>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if observed_row != p.next
            || coords != p.terminal
            || committed != 1
            || committed > total
            || (committed == total) != next.is_none()
            || !p.same_ledger(g)
        {
            return Err(denied());
        }
        if let Some(next) = next {
            if next.store_id() != p.next.store_id()
                || next.scope() != p.next.scope()
                || [p.next, p.original].iter().any(|old| {
                    next.window() == old.window()
                        && next.kind() == old.kind()
                        && next.key() == old.key()
                })
            {
                return Err(denied());
            }
        }
        p.validate_current()?;
        let next_record = next
            .map(|o| private_dispatch_operation_record(o, g))
            .transpose()?;
        Ok(Self {
            permit: p,
            committed,
            total,
            next_record,
        })
    }
    pub const fn committed_count(&self) -> u64 {
        self.committed
    }
    pub const fn total_count(&self) -> u64 {
        self.total
    }
    pub fn next_operation_record(&self) -> Option<&[u8]> {
        self.next_record.as_ref().map(|v| v.as_slice())
    }
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub trait PrivatePlanDispositionPort<'a, E> {
    fn review_private_plan<'p>(
        &self,
        p: &'p PrivatePlanDispositionPermit<'p, 'a>,
        e: &mut E,
        g: &mut RequestGrant<'a>,
    ) -> Result<PrivatePlanDispositionObservation<'p, 'a>>;
    fn recheck_private_plan(
        &self,
        p: &PrivatePlanDispositionPermit<'_, 'a>,
        observed: &PrivatePlanDispositionObservation<'_, 'a>,
        e: &mut E,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>;
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
#[must_use]
pub struct PrivatePlanDispositionResult {
    committed: u64,
    total: u64,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl PrivatePlanDispositionResult {
    pub const fn committed_count(&self) -> u64 {
        self.committed
    }
    pub const fn total_count(&self) -> u64 {
        self.total
    }
    pub const fn complete(&self) -> bool {
        self.committed == self.total
    }
    pub const fn claim_held(&self) -> bool {
        true
    }
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'h, 'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, 'h, 'a, '_, P> {
    #[allow(clippy::too_many_arguments)]
    pub fn review_private_plan<C, R, E, Q>(
        &self,
        retired: &mut RecoveredPrivateSuccessor<'h, 'a, C, R>,
        successor: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        prior_terminal: PrivateStageCommitCoordinates,
        row: OriginalOperation<'_>,
        basis: &[u8],
        record: &[u8],
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivatePlanDispositionResult>
    where
        Q: PrivatePlanDispositionPort<'a, E>,
    {
        let db = self.database;
        let PrivateDispatchState::RowRetired(terminal) = retired.state.get() else {
            return Err(denied());
        };
        if retired.custody.is_some()
            || retired.recovered.is_some()
            || retired.child.grant().is_ok()
            || !terminal.follows(prior_terminal)
            || row.store_id() != self.original.store_id()
            || row.scope() != self.original.scope()
            || !grant.held().fits(db.context.ceiling)
            || retired
                .identity
                .instance()
                .project_for_host(&db.context.view)
                .is_err()
            || retired.identity.store_id() != self.original.store_id()
        {
            return Err(denied());
        }
        let owner = retired.claim.preflight_plan_owner(successor, grant)?;
        let expected = self.private_settlement_record(successor, prior_terminal, basis, grant)?;
        let checked = (|| {
            if expected.as_slice() != record {
                return Err(denied());
            }
            grant.consume_work(u64::try_from(record.len()).map_err(|_| denied())?)?;
            db.gate
                .verify_settled_record(self.child, self.private_settlement_id(), record)
        })();
        expected.release_checked()?;
        checked?;
        let operation = private_dispatch_operation_record(row, grant)?;
        let (mut owned, lineage) = match grant.split_attempt(grant.held()) {
            Ok(v) => v,
            Err(e) => {
                operation.release_checked()?;
                return Err(e);
            }
        };
        if let Err(e) =
            retired
                .claim
                .begin_plan_disposition(record, operation.as_slice(), lineage, &mut owned)
        {
            owned.release_checked()?;
            operation.release_checked()?;
            return Err(e);
        }
        retired
            .state
            .set(PrivateDispatchState::PlanDispositionPending(terminal));
        let p = PrivatePlanDispositionPermit {
            identity: retired.identity.project_same_instance(),
            original_identity: db.identity.project_same_instance(),
            original: self.original,
            next: row,
            terminal,
            prior_terminal,
            settlement: self.private_settlement_id(),
            basis,
            record,
            lineage,
            claim: &retired.claim,
        };
        let mut observed = None;
        let checked = (|| {
            p.validate_current()?;
            let o = owner.review_private_plan(&p, evidence, &mut owned)?;
            let matches = core::ptr::eq(o.permit, &p);
            observed = Some(o);
            if !matches {
                return Err(denied());
            }
            owner.recheck_private_plan(
                &p,
                observed.as_ref().ok_or_else(denied)?,
                evidence,
                &mut owned,
            )?;
            if !retired.claim.matches_plan_attempt(&owned)? {
                return Err(denied());
            }
            p.validate_current()
        })();
        if let Err(e) = checked {
            if let Some(mut o) = observed {
                if let Some(mut v) = o.next_record.take() {
                    v.retain_unresolved();
                }
            }
            owned.retain_unresolved();
            retired
                .state
                .set(PrivateDispatchState::PlanDispositionUnresolved(terminal));
            let _ = retired.claim.fence_plan_disposition();
            return Err(e);
        }
        let Some(mut o) = observed else {
            owned.retain_unresolved();
            retired
                .state
                .set(PrivateDispatchState::PlanDispositionUnresolved(terminal));
            let _ = retired.claim.fence_plan_disposition();
            return Err(denied());
        };
        let finalized = owned
            .release_checked()
            .and_then(|()| operation.release_checked())
            .and_then(|()| {
                retired
                    .claim
                    .finish_plan_disposition(o.committed, o.total, &mut o.next_record)
            });
        if let Err(e) = finalized {
            if let Some(mut v) = o.next_record.take() {
                v.retain_unresolved();
            }
            retired
                .state
                .set(PrivateDispatchState::PlanDispositionUnresolved(terminal));
            let _ = retired.claim.fence_plan_disposition();
            return Err(e);
        }
        retired.state.set(PrivateDispatchState::PlanDispositionHeld(
            terminal,
            o.committed,
            o.total,
        ));
        Ok(PrivatePlanDispositionResult {
            committed: o.committed,
            total: o.total,
        })
    }
}

/// Genuine exact fresh separately selected owner after prior row retirement
/// and complete immutable remaining-plan disposition. This is not a writer,
/// ordinary open, new dispatch, or public outcome.
/// ```compile_fail
/// fn forge<'p,'a>()->samueldb_core::PrivateNextOwnerPermit<'p,'a>{
/// samueldb_core::PrivateNextOwnerPermit{identity:todo!(),predecessor_identity:todo!(),original_identity:todo!(),original:todo!(),previous:todo!(),next:todo!(),terminal:todo!(),prior_terminal:todo!(),settlement:todo!(),basis:todo!(),record:todo!(),next_record:todo!(),committed:1,total:2,lineage:todo!(),claim:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-next-owner-fixture")]
pub struct PrivateNextOwnerPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    predecessor_identity: DurableIdentity<'p, 'a>,
    original_identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    previous: OriginalOperation<'p>,
    next: OriginalOperation<'p>,
    terminal: PrivateDispatchCommitCoordinates,
    prior_terminal: PrivateStageCommitCoordinates,
    settlement: [u8; 16],
    basis: &'p [u8],
    record: &'p [u8],
    next_record: &'p [u8],
    committed: u64,
    total: u64,
    lineage: samueldb_resource::AttemptLineage<'a>,
    claim: &'p samueldb_registry::PrivateNextOwnerClaim<'p, 'a>,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'p, 'a> PrivateNextOwnerPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn predecessor_identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.predecessor_identity
    }
    pub const fn original_identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.original_identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn previous(&self) -> OriginalOperation<'p> {
        self.previous
    }
    pub const fn next(&self) -> OriginalOperation<'p> {
        self.next
    }
    pub const fn terminal(&self) -> PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn prior_terminal(&self) -> PrivateStageCommitCoordinates {
        self.prior_terminal
    }
    pub const fn settlement_id(&self) -> [u8; 16] {
        self.settlement
    }
    pub const fn basis(&self) -> &[u8] {
        self.basis
    }
    pub const fn record(&self) -> &[u8] {
        self.record
    }
    pub const fn next_record(&self) -> &[u8] {
        self.next_record
    }
    pub const fn committed_count(&self) -> u64 {
        self.committed
    }
    pub const fn total_count(&self) -> u64 {
        self.total
    }
    pub const fn child_sequence(&self) -> u64 {
        1
    }
    pub const fn lineage(&self) -> samueldb_resource::AttemptLineage<'a> {
        self.lineage
    }
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(g)
    }
    pub fn validate_current(&self) -> Result<()> {
        self.claim.validate_current()
    }
}
#[cfg(feature = "private-staging-next-owner-fixture")]
pub struct PrivateNextOwnerObservation<'p, 'a, C> {
    permit: &'p PrivateNextOwnerPermit<'p, 'a>,
    custody: C,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'p, 'a, C> PrivateNextOwnerObservation<'p, 'a, C> {
    pub fn from_owner(
        p: &'p PrivateNextOwnerPermit<'p, 'a>,
        observed_next: OriginalOperation<'_>,
        custody: &mut Option<C>,
    ) -> Result<Self> {
        if observed_next != p.next {
            return Err(denied());
        }
        p.validate_current()?;
        Ok(Self {
            permit: p,
            custody: custody.take().ok_or_else(denied)?,
        })
    }
}
#[cfg(feature = "private-staging-next-owner-fixture")]
pub trait PrivateNextOwnerPort<'a, E> {
    type Custody;
    fn qualify_next_private_owner<'p>(
        &self,
        p: &'p PrivateNextOwnerPermit<'p, 'a>,
        e: &mut E,
        g: &mut RequestGrant<'a>,
    ) -> Result<PrivateNextOwnerObservation<'p, 'a, Self::Custody>>;
    fn recheck_next_private_owner(
        &self,
        p: &PrivateNextOwnerPermit<'_, 'a>,
        custody: &mut Self::Custody,
        e: &mut E,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>;
}
/// Holds fresh selected nonserving lease and child and any real returned
/// custody, even on final recheck failure. Drop is never checked drain.
#[cfg(feature = "private-staging-next-owner-fixture")]
#[must_use]
pub struct QualifiedNextPrivateOwner<'h, 'a, C> {
    identity: DurableIdentity<'h, 'a>,
    claim: samueldb_registry::PrivateNextOwnerClaim<'h, 'a>,
    custody: Option<C>,
    child: PrivateSuccessorChild<'a>,
    qualified: bool,
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    dispatch: core::cell::Cell<PrivateNextDispatchState>,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'h, 'a, C> QualifiedNextPrivateOwner<'h, 'a, C> {
    pub const fn identity(&self) -> &DurableIdentity<'h, 'a> {
        &self.identity
    }
    pub const fn qualified(&self) -> bool {
        self.qualified
    }
    pub const fn child_sequence(&self) -> u64 {
        1
    }
}
#[cfg(feature = "private-staging-next-owner-fixture")]
#[must_use]
pub struct PrivateNextOwnerResult {
    ordinal: u64,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl PrivateNextOwnerResult {
    pub const fn successor_ordinal(&self) -> u64 {
        self.ordinal
    }
    pub const fn claim_held(&self) -> bool {
        true
    }
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'h, 'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, 'h, 'a, '_, P> {
    /// Atomic same-slot fresh private owner transfer from exact known
    /// remaining-plan claim, no ordinary-free window or reused old lease.
    /// Refusal before selection leaves old claim unchanged; after selection
    /// unknown remains fresh counted claim and child, never retried.
    #[allow(clippy::too_many_arguments)]
    pub fn qualify_next_private_owner<C, R, E, Q, B>(
        &self,
        retired: &mut RecoveredPrivateSuccessor<'h, 'a, C, R>,
        output: &mut Option<QualifiedNextPrivateOwner<'h, 'a, Q::Custody>>,
        prior: &samueldb_registry::ActiveBinding<'h, 'a, B>,
        fresh: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        prior_terminal: PrivateStageCommitCoordinates,
        previous: OriginalOperation<'_>,
        next: OriginalOperation<'_>,
        basis: &[u8],
        record: &[u8],
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateNextOwnerResult>
    where
        Q: PrivateNextOwnerPort<'a, E>,
    {
        use samueldb_resource::{Dimension, Quantities};
        let db = self.database;
        let PrivateDispatchState::PlanDispositionHeld(terminal, committed, total) =
            retired.state.get()
        else {
            return Err(denied());
        };
        if output.is_some()
            || committed != 1
            || total <= committed
            || retired.custody.is_some()
            || retired.recovered.is_some()
            || retired.child.grant().is_ok()
            || !terminal.follows(prior_terminal)
            || previous.store_id() != self.original.store_id()
            || previous.scope() != self.original.scope()
            || next.store_id() != previous.store_id()
            || next.scope() != previous.scope()
            || [previous, self.original].iter().any(|old| {
                next.window() == old.window()
                    && next.kind() == old.kind()
                    && next.key() == old.key()
            })
            || !grant.held().fits(db.context.ceiling)
            || retired
                .identity
                .instance()
                .project_for_host(&db.context.view)
                .is_err()
            || retired.identity.store_id() != self.original.store_id()
            || retired.identity.generation() != prior.generation()
            || retired.identity.provider() != prior.descriptor().provider_qualification()
        {
            return Err(denied());
        }
        let (owner, actual_committed, actual_total) =
            retired.claim.preflight_next_owner(prior, fresh, grant)?;
        if (actual_committed, actual_total) != (committed, total) {
            return Err(denied());
        }
        let expected = self.private_settlement_record(prior, prior_terminal, basis, grant)?;
        let checked = (|| {
            if expected.as_slice() != record {
                return Err(denied());
            }
            grant.consume_work(u64::try_from(record.len()).map_err(|_| denied())?)?;
            db.gate
                .verify_settled_record(self.child, self.private_settlement_id(), record)
        })();
        expected.release_checked()?;
        checked?;
        let previous_record = private_dispatch_operation_record(previous, grant)?;
        let next_record = match private_dispatch_operation_record(next, grant) {
            Ok(v) => v,
            Err(e) => {
                previous_record.release_checked()?;
                return Err(e);
            }
        };
        let (mut owned, lineage) = match grant.split_attempt(grant.held()) {
            Ok(v) => v,
            Err(e) => {
                previous_record.release_checked()?;
                next_record.release_checked()?;
                return Err(e);
            }
        };
        let child_size = crate::lifecycle::required_child_retained_bytes();
        let lease_size = samueldb_registry::Registry::required_lease_retained_bytes();
        let child = match child_size
            .and_then(|n| owned.split(Quantities::ZERO.with(Dimension::RetainedBytes, n)))
        {
            Ok(v) => v,
            Err(e) => {
                owned.release_checked()?;
                previous_record.release_checked()?;
                next_record.release_checked()?;
                return Err(e);
            }
        };
        let mut lease = match lease_size
            .and_then(|n| owned.split(Quantities::ZERO.with(Dimension::RetainedBytes, n)))
        {
            Ok(v) => Some(v),
            Err(e) => {
                child.release_checked()?;
                owned.release_checked()?;
                previous_record.release_checked()?;
                next_record.release_checked()?;
                return Err(e);
            }
        };
        let claim = match retired.claim.select_next_owner(
            prior,
            fresh,
            record,
            previous_record.as_slice(),
            next_record.as_slice(),
            &mut lease,
            &child,
            lineage,
            &mut owned,
        ) {
            Ok(v) => v,
            Err(e) => {
                if let Some(lease) = lease {
                    lease.release_checked()?;
                }
                child.release_checked()?;
                owned.release_checked()?;
                previous_record.release_checked()?;
                next_record.release_checked()?;
                return Err(e);
            }
        };
        let ordinal = claim.ordinal();
        retired
            .state
            .set(PrivateDispatchState::NextOwnerSelected(terminal));
        let identity = DurableIdentity::new(
            crate::database_id::InstanceIdentity::new(
                &db.context.view,
                DatabaseId::from_lease_sequence(ordinal),
                db.identity.scope(),
            ),
            self.original.store_id(),
            fresh.descriptor().provider_qualification(),
            fresh.generation(),
        );
        *output = Some(QualifiedNextPrivateOwner {
            identity,
            claim,
            custody: None,
            child: PrivateSuccessorChild { grant: Some(child) },
            qualified: false,
            #[cfg(feature = "private-staging-next-dispatch-fixture")]
            dispatch: core::cell::Cell::new(PrivateNextDispatchState::Ready),
        });
        let fresh_owner = output.as_mut().ok_or_else(unavailable)?;
        let p = PrivateNextOwnerPermit {
            identity: fresh_owner.identity.project_same_instance(),
            predecessor_identity: retired.identity.project_same_instance(),
            original_identity: db.identity.project_same_instance(),
            original: self.original,
            previous,
            next,
            terminal,
            prior_terminal,
            settlement: self.private_settlement_id(),
            basis,
            record,
            next_record: next_record.as_slice(),
            committed,
            total,
            lineage,
            claim: &fresh_owner.claim,
        };
        let checked = (|| {
            p.validate_current()?;
            let observed = owner.qualify_next_private_owner(&p, evidence, &mut owned)?;
            let matches = core::ptr::eq(observed.permit, &p);
            fresh_owner.custody = Some(observed.custody);
            if !matches {
                return Err(denied());
            }
            owner.recheck_next_private_owner(
                &p,
                fresh_owner.custody.as_mut().ok_or_else(denied)?,
                evidence,
                &mut owned,
            )?;
            if !fresh_owner.claim.matches_attempt(&owned)? {
                return Err(denied());
            }
            p.validate_current()
        })();
        if let Err(e) = checked {
            owned.retain_unresolved();
            let _ = fresh_owner.claim.fence_unresolved();
            return Err(e);
        }
        let finalized = owned
            .release_checked()
            .and_then(|()| previous_record.release_checked())
            .and_then(|()| next_record.release_checked())
            .and_then(|()| {
                fresh_owner
                    .claim
                    .finish_qualified(fresh_owner.child.grant()?)
            });
        if let Err(e) = finalized {
            let _ = fresh_owner.claim.fence_unresolved();
            return Err(e);
        }
        fresh_owner.qualified = true;
        Ok(PrivateNextOwnerResult { ordinal })
    }
}

#[cfg(feature = "private-staging-next-dispatch-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum PrivateNextDispatchState {
    Ready,
    Prepared,
    Pending,
    Committed(PrivateDispatchCommitCoordinates),
    NoSubmission,
    Unresolved,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrivateNextDispatchPhase {
    Prepared,
    DispatchPending,
}
/// Distinct one-use selected dispatch for the actual qualified fresh next
/// owner. Prior original create and first row terminal remain exact. This is
/// not an ordinary DurableAttempt or public authorization.
/// ```compile_fail
/// fn forge<'p,'a>() -> samueldb_core::PrivateNextDispatchPermit<'p,'a>{
/// samueldb_core::PrivateNextDispatchPermit{identity:todo!(),predecessor_identity:todo!(),original_identity:todo!(),original:todo!(),previous:todo!(),next:todo!(),terminal:todo!(),prior_terminal:todo!(),settlement:todo!(),basis:todo!(),record:todo!(),next_record:todo!(),committed:1,total:2,lineage:todo!(),claim:todo!(),state:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub struct PrivateNextDispatchPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    predecessor_identity: DurableIdentity<'p, 'a>,
    original_identity: DurableIdentity<'p, 'a>,
    original: OriginalOperation<'p>,
    previous: OriginalOperation<'p>,
    next: OriginalOperation<'p>,
    terminal: PrivateDispatchCommitCoordinates,
    prior_terminal: PrivateStageCommitCoordinates,
    settlement: [u8; 16],
    basis: &'p [u8],
    record: &'p [u8],
    next_record: &'p [u8],
    committed: u64,
    total: u64,
    lineage: samueldb_resource::AttemptLineage<'a>,
    claim: &'p samueldb_registry::PrivateNextOwnerClaim<'p, 'a>,
    state: &'p core::cell::Cell<PrivateNextDispatchState>,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'p, 'a> PrivateNextDispatchPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn predecessor_identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.predecessor_identity
    }
    pub const fn original_identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.original_identity
    }
    pub const fn original(&self) -> OriginalOperation<'p> {
        self.original
    }
    pub const fn previous(&self) -> OriginalOperation<'p> {
        self.previous
    }
    pub const fn next(&self) -> OriginalOperation<'p> {
        self.next
    }
    pub const fn terminal(&self) -> PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn prior_terminal(&self) -> PrivateStageCommitCoordinates {
        self.prior_terminal
    }
    pub const fn settlement_id(&self) -> [u8; 16] {
        self.settlement
    }
    pub const fn basis(&self) -> &[u8] {
        self.basis
    }
    pub const fn record(&self) -> &[u8] {
        self.record
    }
    pub const fn next_record(&self) -> &[u8] {
        self.next_record
    }
    pub const fn committed_count(&self) -> u64 {
        self.committed
    }
    pub const fn total_count(&self) -> u64 {
        self.total
    }
    pub const fn child_sequence(&self) -> u64 {
        1
    }
    pub const fn lineage(&self) -> samueldb_resource::AttemptLineage<'a> {
        self.lineage
    }
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.lineage.matches_grant(g)
    }
    pub fn phase(&self) -> PrivateNextDispatchPhase {
        if self.state.get() == PrivateNextDispatchState::Prepared {
            PrivateNextDispatchPhase::Prepared
        } else {
            PrivateNextDispatchPhase::DispatchPending
        }
    }
    pub fn validate_current(&self) -> Result<()> {
        match self.state.get() {
            PrivateNextDispatchState::Prepared => self.claim.validate_next_dispatch(false),
            PrivateNextDispatchState::Pending => self.claim.validate_next_dispatch(true),
            _ => Err(denied()),
        }
    }
}

#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl PrivateDispatchCommitCoordinates {
    fn follows_previous_row(self, previous: Self, create: PrivateStageCommitCoordinates) -> bool {
        previous.follows(create)
            && self.transaction != [0; 16]
            && self.transaction != previous.transaction
            && self.transaction != create.transaction
            && self.effect_count > 0
            && previous.position.checked_add(1) == Some(self.position)
            && self.wal_writer == previous.wal_writer
            && self.wal_object == previous.wal_object
            && previous
                .wal_ordinal
                .checked_add(self.effect_count)
                .and_then(|v| v.checked_add(2))
                == Some(self.wal_ordinal)
    }
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub struct PrivateNextDispatchObservation<'p, 'a> {
    permit: &'p PrivateNextDispatchPermit<'p, 'a>,
    outcome: PrivateDispatchDisposition,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'p, 'a> PrivateNextDispatchObservation<'p, 'a> {
    pub fn from_owner_commit(
        p: &'p PrivateNextDispatchPermit<'p, 'a>,
        observed: OriginalOperation<'_>,
        coords: PrivateDispatchCommitCoordinates,
    ) -> Result<Self> {
        if p.phase() != PrivateNextDispatchPhase::DispatchPending
            || observed != p.next
            || !coords.follows_previous_row(p.terminal, p.prior_terminal)
        {
            return Err(denied());
        }
        p.validate_current()?;
        Ok(Self {
            permit: p,
            outcome: PrivateDispatchDisposition::Committed(coords),
        })
    }
    pub fn from_owner_no_submission(
        p: &'p PrivateNextDispatchPermit<'p, 'a>,
        observed: OriginalOperation<'_>,
    ) -> Result<Self> {
        if p.phase() != PrivateNextDispatchPhase::DispatchPending || observed != p.next {
            return Err(denied());
        }
        p.validate_current()?;
        Ok(Self {
            permit: p,
            outcome: PrivateDispatchDisposition::NoSubmission,
        })
    }
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub trait PrivateNextDispatchPort<'a, C, E> {
    fn prepare_next_dispatch(
        &self,
        p: &PrivateNextDispatchPermit<'_, 'a>,
        custody: &mut C,
        e: &mut E,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>;
    fn submit_next_dispatch<'p>(
        &self,
        p: &'p PrivateNextDispatchPermit<'p, 'a>,
        custody: &mut C,
        e: &mut E,
        g: &mut RequestGrant<'a>,
    ) -> Result<PrivateNextDispatchObservation<'p, 'a>>;
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
#[must_use]
pub struct PrivateNextDispatchResult {
    outcome: PrivateDispatchDisposition,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl PrivateNextDispatchResult {
    pub const fn private_commit_coordinates(&self) -> Option<PrivateDispatchCommitCoordinates> {
        match self.outcome {
            PrivateDispatchDisposition::Committed(c) => Some(c),
            PrivateDispatchDisposition::NoSubmission => None,
        }
    }
    pub const fn known_no_submission(&self) -> bool {
        matches!(self.outcome, PrivateDispatchDisposition::NoSubmission)
    }
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'h, 'a, P: PrivateStagingRetirementPort<'a>> PrivateStagingInspection<'_, 'h, 'a, '_, P> {
    /// Exact second private row dispatch on the genuine newly qualified owner.
    /// A newly selected attempt and separate current rights are required.
    /// Known private commit is not logical Model ownership/public receipt.
    /// Any possible effect or unknown preserves actual fresh custody and debt.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_next_private_owner<C, R, D, E, Q, B>(
        &self,
        qualified: &mut QualifiedNextPrivateOwner<'h, 'a, D>,
        retired: &RecoveredPrivateSuccessor<'h, 'a, C, R>,
        prior: &samueldb_registry::ActiveBinding<'h, 'a, B>,
        fresh: &samueldb_registry::ActiveBinding<'h, 'a, Q>,
        prior_terminal: PrivateStageCommitCoordinates,
        previous: OriginalOperation<'_>,
        next: OriginalOperation<'_>,
        basis: &[u8],
        record: &[u8],
        evidence: &mut E,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateNextDispatchResult>
    where
        Q: PrivateNextDispatchPort<'a, D, E>,
    {
        use samueldb_registry::PrivateClaimDisposition;
        let db = self.database;
        let PrivateDispatchState::NextOwnerSelected(terminal) = retired.state.get() else {
            return Err(denied());
        };
        if !qualified.qualified
            || qualified.dispatch.get() != PrivateNextDispatchState::Ready
            || qualified.custody.is_none()
            || !terminal.follows(prior_terminal)
            || previous.store_id() != self.original.store_id()
            || previous.scope() != self.original.scope()
            || next.store_id() != previous.store_id()
            || next.scope() != previous.scope()
            || [previous, self.original].iter().any(|old| {
                next.window() == old.window()
                    && next.kind() == old.kind()
                    && next.key() == old.key()
            })
            || !grant.held().fits(db.context.ceiling)
            || retired
                .identity
                .instance()
                .project_for_host(&db.context.view)
                .is_err()
            || qualified
                .identity
                .instance()
                .project_for_host(&db.context.view)
                .is_err()
            || retired.identity.store_id() != self.original.store_id()
            || qualified.identity.store_id() != self.original.store_id()
            || retired.identity.generation() != prior.generation()
            || retired.identity.provider() != prior.descriptor().provider_qualification()
            || qualified.identity.generation() != fresh.generation()
            || qualified.identity.provider() != fresh.descriptor().provider_qualification()
            || qualified.identity.incarnation() <= retired.identity.incarnation()
            || !qualified
                .claim
                .matches_predecessor_ordinal(retired.identity.incarnation())
            || qualified.claim.ordinal() != qualified.identity.incarnation()
        {
            return Err(denied());
        }
        let child = qualified.child.grant()?;
        let expected = self.private_settlement_record(prior, prior_terminal, basis, grant)?;
        let checked = (|| {
            if expected.as_slice() != record {
                return Err(denied());
            }
            grant.consume_work(u64::try_from(record.len()).map_err(|_| denied())?)?;
            db.gate
                .verify_settled_record(self.child, self.private_settlement_id(), record)
        })();
        expected.release_checked()?;
        checked?;
        let previous_record = private_dispatch_operation_record(previous, grant)?;
        let next_record = match private_dispatch_operation_record(next, grant) {
            Ok(v) => v,
            Err(e) => {
                previous_record.release_checked()?;
                return Err(e);
            }
        };
        let preflight = qualified.claim.preflight_next_dispatch(
            prior,
            fresh,
            record,
            previous_record.as_slice(),
            next_record.as_slice(),
            child,
            grant,
        );
        let (owner, committed, total) = match preflight {
            Ok(v) => v,
            Err(e) => {
                previous_record.release_checked()?;
                next_record.release_checked()?;
                return Err(e);
            }
        };
        let (mut owned, lineage) = match grant.split_attempt(grant.held()) {
            Ok(v) => v,
            Err(e) => {
                previous_record.release_checked()?;
                next_record.release_checked()?;
                return Err(e);
            }
        };
        if let Err(e) = qualified.claim.select_next_dispatch(
            prior,
            fresh,
            record,
            previous_record.as_slice(),
            next_record.as_slice(),
            child,
            lineage,
            &mut owned,
        ) {
            owned.release_checked()?;
            previous_record.release_checked()?;
            next_record.release_checked()?;
            return Err(e);
        }
        qualified.dispatch.set(PrivateNextDispatchState::Prepared);
        let p = PrivateNextDispatchPermit {
            identity: qualified.identity.project_same_instance(),
            predecessor_identity: retired.identity.project_same_instance(),
            original_identity: db.identity.project_same_instance(),
            original: self.original,
            previous,
            next,
            terminal,
            prior_terminal,
            settlement: self.private_settlement_id(),
            basis,
            record,
            next_record: next_record.as_slice(),
            committed,
            total,
            lineage,
            claim: &qualified.claim,
            state: &qualified.dispatch,
        };
        let checked = (|| {
            p.validate_current()?;
            owner.prepare_next_dispatch(
                &p,
                qualified.custody.as_mut().ok_or_else(denied)?,
                evidence,
                &mut owned,
            )?;
            if !qualified
                .claim
                .matches_next_dispatch_attempt(false, &owned)?
            {
                return Err(denied());
            }
            p.validate_current()?;
            qualified.claim.begin_next_effect(&owned)?;
            qualified.dispatch.set(PrivateNextDispatchState::Pending);
            p.validate_current()?;
            let observed = owner.submit_next_dispatch(
                &p,
                qualified.custody.as_mut().ok_or_else(denied)?,
                evidence,
                &mut owned,
            )?;
            if !core::ptr::eq(observed.permit, &p)
                || !qualified
                    .claim
                    .matches_next_dispatch_attempt(true, &owned)?
            {
                return Err(denied());
            }
            p.validate_current()?;
            Ok(observed.outcome)
        })();
        let outcome = match checked {
            Ok(v) => v,
            Err(e) => {
                owned.retain_unresolved();
                qualified.dispatch.set(PrivateNextDispatchState::Unresolved);
                let _ = qualified.claim.fence_next_dispatch();
                return Err(e);
            }
        };
        let disposition = match outcome {
            PrivateDispatchDisposition::Committed(_) => PrivateClaimDisposition::Committed,
            PrivateDispatchDisposition::NoSubmission => PrivateClaimDisposition::NoSubmission,
        };
        let finalized = owned
            .release_checked()
            .and_then(|()| previous_record.release_checked())
            .and_then(|()| next_record.release_checked())
            .and_then(|()| qualified.claim.finish_next_dispatch(disposition));
        if let Err(e) = finalized {
            qualified.dispatch.set(PrivateNextDispatchState::Unresolved);
            let _ = qualified.claim.fence_next_dispatch();
            return Err(e);
        }
        qualified.dispatch.set(match outcome {
            PrivateDispatchDisposition::Committed(c) => PrivateNextDispatchState::Committed(c),
            PrivateDispatchDisposition::NoSubmission => PrivateNextDispatchState::NoSubmission,
        });
        Ok(PrivateNextDispatchResult { outcome })
    }
}

/// Pending → Adopted only after exact opening observation and same live
/// instance recovery proof verification. Failure without drain retains lease.
#[cfg(feature = "d1c-id1")]
pub fn open_durable<'h, 'a, P: DurableEnginePort<'a>>(
    context: DurableOpenContext<'h, 'a>,
    mut port: QualifiedPort<'h, 'a, P>,
    mut grant: RequestGrant<'a>,
) -> Result<DurableDatabase<'h, 'a, P>> {
    let validated = (|| {
        if port.descriptor() != context.descriptor
            || port.generation() != context.offer.generation()
            || port.scope() != context.offer.scope()
            || !grant.held().fits(context.ceiling)
            || !port.same_ledger(&grant)?
        {
            return Err(denied());
        }
        port.validate_pending_for_initialize(&context.view)?;
        // Claim the same logical StoreID in this exact local Registry root
        // before any provider initialization. Independent durable authority
        // and external writer exclusion remain the provider's responsibility.
        port.claim_durable_store(&context.view, context.store.bytes(), &mut grant)?;
        let adapter = port.adapter_for_owner_cleanup()?;
        let gate = Gate::new(&mut grant, context.child_capacity)?;
        let (attempt_grant, lineage) = grant.split_attempt(grant.held())?;
        Ok((adapter, gate, attempt_grant, lineage))
    })();
    let (adapter, gate, attempt_grant, lineage) = match validated {
        Ok(v) => v,
        Err(e) => return Err(fail_before_initialize(&mut port, e)),
    };
    let identity = || {
        DurableIdentity::new(
            InstanceIdentity::new(
                &context.view,
                DatabaseId::from_lease_sequence(port.instance_sequence()),
                port.scope(),
            ),
            context.store,
            context.descriptor.provider_qualification(),
            port.generation(),
        )
    };
    let instance_identity = identity();
    let permit = DurableOpenPermit {
        identity: instance_identity.project_same_instance(),
        scope: context.scope,
        lineage,
    };
    let cleanup = DurableCleanupPermit {
        identity: instance_identity.project_same_instance(),
        scope: context.scope,
    };
    let (instance, observation) = match adapter.initialize(&permit, attempt_grant) {
        Ok(v) => v,
        Err(e) => {
            if adapter
                .failed_initialize_drain(&cleanup)
                .is_ok_and(|d| d.matches(&cleanup))
            {
                return Err(fail_before_initialize(&mut port, e));
            }
            return Err(unavailable());
        }
    };
    let frontier = observation.frontier;
    let catalog_epoch = observation.catalog_epoch;
    let confirmed = (|| {
        if !core::ptr::eq(observation.witness, permit.identity())
            || !observation.witness.same_instance(&instance_identity)
            || catalog_epoch > frontier
        {
            return Err(denied());
        }
        adapter.verify_recovered(&permit, &instance, &observation)?;
        port.adopt_pending(&context.view)
    })();
    if let Err(e) = confirmed {
        if adapter.close_admission(&cleanup, &instance).is_ok()
            && adapter
                .retire(&cleanup, &instance)
                .is_ok_and(|d| d.matches(&cleanup))
        {
            drop(instance);
            return Err(fail_before_initialize(&mut port, e));
        }
        return Err(unavailable());
    }
    if let Err(e) = grant.release_checked() {
        if adapter.close_admission(&cleanup, &instance).is_ok()
            && adapter
                .retire(&cleanup, &instance)
                .is_ok_and(|d| d.matches(&cleanup))
        {
            drop(instance);
            return match port.release_after_owner_drain().and_then(|l| l.settle()) {
                Ok(()) => Err(e),
                Err(_) => Err(unavailable()),
            };
        }
        return Err(unavailable());
    }
    let descriptor = DurableDescriptor {
        store: context.store,
        capabilities: DurableCapabilities::qualified(context.version),
        frontier: Some(frontier),
        catalog_epoch: Some(catalog_epoch),
        allocation_proof_available: true,
    };
    Ok(DurableDatabase {
        identity: instance_identity,
        context,
        lease: Mutex::new(Some(port)),
        instance,
        descriptor,
        gate,
    })
}

#[cfg(feature = "d1c-id1")]
impl<'h, 'a, P: DurableEnginePort<'a>> DurableDatabase<'h, 'a, P> {
    fn with_port<T>(&self, f: impl FnOnce(&QualifiedPort<'h, 'a, P>) -> Result<T>) -> Result<T> {
        let lease = self.lease.lock().map_err(|_| unavailable())?;
        f(lease.as_ref().ok_or_else(unavailable)?)
    }
    fn adapter_live(&self) -> Result<&'h P> {
        self.with_port(QualifiedPort::adapter_after_live_validation)
    }
    fn adapter_cleanup(&self) -> Result<&'h P> {
        self.with_port(QualifiedPort::adapter_for_owner_cleanup)
    }
    fn same_ledger(&self, grant: &RequestGrant<'a>) -> Result<bool> {
        self.with_port(|p| p.same_ledger(grant))
    }

    /// Selected diagnostic fixture only. Actual original adopted D1C lease
    /// and Core counted child; never a production historical source claim.
    #[cfg(feature = "d1c-historical-release-fixture")]
    pub fn historical_fixture_registration<'p>(
        &'p self,
        point: crate::lifecycle::HistoryFixturePoint<'p>,
        grant: RequestGrant<'a>,
    ) -> Result<(
        crate::lifecycle::HistoricalFixtureRegistration<'p, 'a>,
        RequestGrant<'a>,
    )> {
        self.gate.ready()?;
        if !self.same_ledger(&grant)? || !grant.held().fits(self.context.ceiling) {
            return Err(denied());
        }
        self.adapter_live()?;
        self.gate.register_history_fixture(
            self.identity.project_same_instance(),
            self.context.scope,
            point,
            grant,
        )
    }
    /// Explicit detached B1 checkpoint-only selected fixture. No H1 extent,
    /// no ordinary historical authorization, no writer or receipt.
    #[cfg(feature = "d1c-historical-release-fixture")]
    pub fn historical_fixture_b1_registration<'p>(
        &'p self,
        point: crate::lifecycle::HistoryFixtureB1Point<'p>,
        grant: RequestGrant<'a>,
    ) -> Result<(
        crate::lifecycle::HistoricalFixtureRegistration<'p, 'a>,
        RequestGrant<'a>,
    )> {
        self.gate.ready()?;
        if !self.same_ledger(&grant)? || !grant.held().fits(self.context.ceiling) {
            return Err(denied());
        }
        self.adapter_live()?;
        self.gate.register_history_b1_fixture(
            self.identity.project_same_instance(),
            self.context.scope,
            point,
            grant,
        )
    }
    /// Fixture-only two independent exact point roles under a single original
    /// Core gate. Query owns typed comparison; no ordinary data is returned.
    #[cfg(feature = "d1c-historical-release-fixture")]
    pub fn historical_fixture_comparison<'p>(
        &'p self,
        left_point: crate::lifecycle::HistoryFixturePoint<'p>,
        right_point: crate::lifecycle::HistoryFixturePoint<'p>,
        mut left_grant: RequestGrant<'a>,
        right_grant: RequestGrant<'a>,
    ) -> Result<crate::lifecycle::HistoryFixtureComparisonAdmission<'p, 'a>> {
        let left_bytes = u64::try_from(left_point.key.len())
            .map_err(|_| denied())?
            .checked_add(
                u64::try_from(left_point.projection.len())
                    .map_err(|_| denied())?
                    .checked_mul(16)
                    .ok_or_else(denied)?,
            )
            .ok_or_else(denied)?;
        let right_bytes = u64::try_from(right_point.key.len())
            .map_err(|_| denied())?
            .checked_add(
                u64::try_from(right_point.projection.len())
                    .map_err(|_| denied())?
                    .checked_mul(16)
                    .ok_or_else(denied)?,
            )
            .ok_or_else(denied)?;
        left_grant.check_input_bytes(left_bytes)?;
        right_grant.check_input_bytes(right_bytes)?;
        left_grant.consume_work(left_bytes.checked_add(right_bytes).ok_or_else(denied)?)?;
        if left_point.store != right_point.store
            || left_point.source_digest != right_point.source_digest
            || left_point.extent_digest != right_point.extent_digest
            || left_point.base_frontier != right_point.base_frontier
            || left_point.object != right_point.object
            || left_point.commit >= right_point.commit
            || left_point.key != right_point.key
            || left_point.projection != right_point.projection
        {
            return Err(denied());
        }
        let left = self.historical_fixture_registration(left_point, left_grant)?;
        let right = match self.historical_fixture_registration(right_point, right_grant) {
            Ok(right) => right,
            Err(error) => {
                left.0.settle(left.1)?;
                return Err(error);
            }
        };
        match self.gate.bind_history_comparison(&left.0, &right.0) {
            Ok(pair) => Ok((pair, left, right)),
            Err(error) => {
                let l = left.0.settle(left.1);
                let r = right.0.settle(right.1);
                l.and(r)?;
                Err(error)
            }
        }
    }
    pub const fn identity(&self) -> &DurableIdentity<'h, 'a> {
        &self.identity
    }
    pub fn lifecycle(&self) -> LifecycleState {
        self.gate.state()
    }
    pub fn opening_descriptor(&self) -> DurableDescriptor {
        if self.gate.state() == LifecycleState::Ready && self.adapter_live().is_ok() {
            self.descriptor
        } else {
            DurableDescriptor {
                capabilities: DurableCapabilities::declared(self.context.version),
                allocation_proof_available: false,
                ..self.descriptor
            }
        }
    }
    fn run<'p, T>(
        &'p self,
        phase: DurablePhase,
        original: Option<OriginalOperation<'p>>,
        mut grant: RequestGrant<'a>,
        #[cfg(feature = "private-staging-retirement-fixture")] private_staging: bool,
        dispatch: impl for<'o> FnOnce(
            &'o DurableAttempt<'o, 'a>,
            &P,
            &P::InstanceToken,
            RequestGrant<'a>,
        ) -> Result<DurableObservation<'o, 'a, T>>,
    ) -> Result<DurableDisposition<T>> {
        self.gate.ready()?;
        if !self.same_ledger(&grant)? || !grant.held().fits(self.context.ceiling) {
            return Err(denied());
        }
        if let Some(original) = original {
            let original_scope = original.scope();
            if self.identity.store_id() != original.store_id()
                || self.context.scope.tenant() != original_scope.tenant()
                || self.context.scope.client() != original_scope.client()
                || (phase != DurablePhase::Resolve && self.context.scope != original_scope)
            {
                return Err(denied());
            }
            let work = u64::try_from(original.kind().len())
                .map_err(|_| denied())?
                .checked_add(u64::try_from(original.key().len()).map_err(|_| denied())?)
                .ok_or_else(denied)?;
            grant.check_input_bytes(work)?;
            grant.consume_work(work)?;
        } else if matches!(phase, DurablePhase::Reserve | DurablePhase::Resolve) {
            return Err(denied());
        }
        #[cfg(feature = "private-staging-retirement-fixture")]
        if private_staging {
            grant.consume_work(self.context.child_capacity)?;
        }
        let adapter = self.adapter_live()?;
        let live = || self.adapter_live().map(|_| ());
        let child = self.gate.reserve_child(&mut grant)?;
        let (owned, lineage) = match grant.split_attempt(grant.held()) {
            Ok(v) => v,
            Err(e) => {
                self.gate.finish_child(child)?;
                return Err(e);
            }
        };
        if let Err(e) = self.gate.activate(child) {
            self.gate.finish_child(child)?;
            return Err(e);
        }
        let permit = DurableAttempt {
            identity: self.identity.project_same_instance(),
            scope: self.context.scope,
            original,
            phase,
            dispatch_sequence: 1,
            gate: &self.gate,
            child,
            lineage,
            live: &live,
        };
        if let Err(e) = permit.validate_current() {
            self.gate.finish_child(child)?;
            return Err(e);
        }
        #[cfg(feature = "private-staging-retirement-fixture")]
        if private_staging {
            if let Err(e) = self.gate.arm_private_staging(child) {
                self.gate.finish_child(child)?;
                owned.release_checked()?;
                grant.release_checked()?;
                return Err(e);
            }
        }
        let observation = dispatch(&permit, adapter, &self.instance, owned);
        if grant.release_checked().is_err() {
            self.gate.unresolved(child);
            return Err(unavailable());
        }
        match observation {
            Ok(o)
                if core::ptr::eq(o.identity, permit.identity())
                    && o.sequence == child.sequence
                    && o.dispatch_sequence == permit.dispatch_sequence()
                    && o.phase == phase =>
            {
                match o.disposition {
                    DurableDisposition::Completed(v) => {
                        if permit.validate_current().is_err() {
                            drop(v);
                            if matches!(phase, DurablePhase::Write | DurablePhase::Reserve) {
                                self.gate.unresolved(child);
                                return Ok(DurableDisposition::DecidedUnpublished);
                            }
                            self.gate.finish_child(child)?;
                            self.gate.fence();
                            return Err(unavailable());
                        }
                        self.gate.finish_child(child)?;
                        Ok(DurableDisposition::Completed(v))
                    }
                    DurableDisposition::Refused(e) => {
                        // A diagnostic with unknown effect or new-transaction
                        // advice cannot be an exact pre-submission refusal.
                        if e.disposition() != EffectDisposition::NoNewPublication
                            || e.retry_advice() != samueldb_error::RetryAdvice::Never
                        {
                            self.gate.unresolved(child);
                            return Ok(DurableDisposition::Unresolved);
                        }
                        self.gate.finish_child(child)?;
                        Ok(DurableDisposition::Refused(e))
                    }
                    DurableDisposition::Unresolved => {
                        self.gate.unresolved(child);
                        Ok(DurableDisposition::Unresolved)
                    }
                    DurableDisposition::DecidedUnpublished => {
                        #[cfg(feature = "private-staging-retirement-fixture")]
                        if private_staging {
                            self.gate.private_staging_decided(child)?;
                            return Ok(DurableDisposition::DecidedUnpublished);
                        }
                        self.gate.unresolved(child);
                        Ok(DurableDisposition::DecidedUnpublished)
                    }
                }
            }
            _ => {
                self.gate.unresolved(child);
                Ok(DurableDisposition::Unresolved)
            }
        }
    }
    pub fn read(
        &mut self,
        request: P::ReadRequest,
        grant: RequestGrant<'a>,
    ) -> Result<DurableDisposition<P::ReadResult>> {
        self.run(
            DurablePhase::Read,
            None,
            grant,
            #[cfg(feature = "private-staging-retirement-fixture")]
            false,
            |p, a, i, g| a.read(p, i, request, g),
        )
    }
    pub fn write(
        &mut self,
        request: P::WriteRequest,
        original: Option<OriginalOperation<'_>>,
        grant: RequestGrant<'a>,
    ) -> Result<DurableDisposition<P::WriteResult>> {
        self.run(
            DurablePhase::Write,
            original,
            grant,
            #[cfg(feature = "private-staging-retirement-fixture")]
            false,
            |p, a, i, g| a.write(p, i, request, g),
        )
    }
    pub fn reserve(
        &mut self,
        request: P::ReservationRequest,
        original: OriginalOperation<'_>,
        grant: RequestGrant<'a>,
    ) -> Result<DurableDisposition<P::ReservationResult>> {
        self.run(
            DurablePhase::Reserve,
            Some(original),
            grant,
            #[cfg(feature = "private-staging-retirement-fixture")]
            false,
            |p, a, i, g| a.reserve(p, i, request, g),
        )
    }
    pub fn resolve(
        &mut self,
        original: OriginalOperation<'_>,
        grant: RequestGrant<'a>,
    ) -> Result<DurableDisposition<DurableResolveResult<P::ResolveResult>>> {
        self.run(
            DurablePhase::Resolve,
            Some(original),
            grant,
            #[cfg(feature = "private-staging-retirement-fixture")]
            false,
            |p, a, i, g| a.resolve(p, i, g),
        )
    }

    /// Explicit local staging inspection path. An exact owner-reported
    /// DecidedUnpublished is necessary, not sufficient for importing rows.
    /// The original counted lease and child remain unresolved even if the
    /// actual provider later drains its writer. No ordinary result escapes.
    #[cfg(feature = "private-staging-retirement-fixture")]
    pub fn write_private_staging_fixture<'d, 'p>(
        &'d mut self,
        request: P::WriteRequest,
        original: OriginalOperation<'p>,
        grant: RequestGrant<'a>,
    ) -> Result<PrivateStagingInspection<'d, 'h, 'a, 'p, P>> {
        let observation = self.run(
            DurablePhase::Write,
            Some(original),
            grant,
            true,
            |p, a, i, g| a.write(p, i, request, g),
        );
        match observation {
            Ok(DurableDisposition::DecidedUnpublished) => {
                let child = self.gate.private_staging_child()?;
                #[cfg(feature = "private-staging-settlement-fixture")]
                self.with_port(|p| p.mark_private_staging_original(child.sequence))?;
                Ok(PrivateStagingInspection {
                    database: self,
                    original,
                    child,
                })
            }
            Ok(other) => {
                drop(other);
                self.gate.fence();
                Err(unavailable())
            }
            Err(e) => Err(e),
        }
    }

    pub fn close(&self) -> Result<DrainObservation> {
        self.close_internal(
            #[cfg(feature = "relocation-authority-fixture")]
            None,
        )
    }

    /// Selected local old-source retirement only. This permanently excludes
    /// this StoreID within the original Registry root; it neither proves the
    /// supplied inert physical cut nor grants target or external authority.
    #[cfg(feature = "relocation-authority-fixture")]
    pub fn close_for_relocation_fixture(
        &self,
        original: &DurableIdentity<'_, 'a>,
        transition: &samueldb_registry::relocation::RelocationTransition,
    ) -> Result<DrainObservation> {
        use samueldb_registry::relocation::RelocationPhase;
        let (RelocationPhase::FrozenSource(plan), RelocationPhase::NoWriter(next)) =
            (transition.expected().phase(), transition.next().phase())
        else {
            return Err(denied());
        };
        if !self.identity.same_instance(original)
            || plan != next
            || plan.store.0 != self.identity.store_id().bytes()
            || plan.source.provider != self.identity.provider()
            || self.gate.state() == LifecycleState::Closed
        {
            return Err(denied());
        }
        self.with_port(|port| port.preflight_local_source(transition))?;
        self.close_internal(Some(transition))
    }

    fn close_internal(
        &self,
        #[cfg(feature = "relocation-authority-fixture")] relocation: Option<
            &samueldb_registry::relocation::RelocationTransition,
        >,
    ) -> Result<DrainObservation> {
        if self.gate.state() == LifecycleState::Closed {
            #[cfg(feature = "relocation-authority-fixture")]
            if relocation.is_some() {
                return Err(denied());
            }
            return Ok(DrainObservation::Closed);
        }
        if !self.gate.begin_close()? {
            return Ok(DrainObservation::DrainIncomplete);
        }
        let permit = DurableCleanupPermit {
            identity: self.identity.project_same_instance(),
            scope: self.context.scope,
        };
        let result = (|| {
            #[cfg(feature = "relocation-authority-fixture")]
            let frozen = self.with_port(|port| {
                if let Some(transition) = relocation {
                    port.freeze_local_source(transition)?;
                }
                port.local_source_frozen()
            })?;
            let adapter = self.adapter_cleanup()?;
            if !self.gate.notified()? {
                adapter.close_admission(&permit, &self.instance)?;
                self.gate.set_notified()?;
            }
            #[cfg(feature = "relocation-authority-fixture")]
            if frozen && self.gate.has_any_children()? {
                // Physical retirement alone cannot resolve original unknown
                // effects in this selected transfer; retain every obligation.
                return Ok(false);
            }
            if self.gate.active_children()? {
                return Ok(false);
            }
            let drained = adapter.retire(&permit, &self.instance)?;
            if !drained.matches(&permit) {
                return Ok(false);
            }
            self.gate.release_resolved_children()?;
            let mut port = self
                .lease
                .lock()
                .map_err(|_| unavailable())?
                .take()
                .ok_or_else(unavailable)?;
            let released = match port.release_after_owner_drain() {
                Ok(l) => l,
                Err(e) => {
                    *self.lease.lock().map_err(|_| unavailable())? = Some(port);
                    return Err(e);
                }
            };
            released.settle()?;
            Ok(true)
        })();
        self.gate.end_close(matches!(result, Ok(true)));
        match result {
            Ok(true) => Ok(DrainObservation::Closed),
            Ok(false) => Ok(DrainObservation::DrainIncomplete),
            Err(e) => Err(e),
        }
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod durable_tests {

    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    #[test]
    fn selected_second_row_terminal_is_distinct_and_exact() {
        let create = PrivateStageCommitCoordinates {
            transaction: [1; 16],
            object: 2u128.to_be_bytes(),
            position: 1,
            wal_writer: [8; 16],
            wal_object: 17,
            wal_ordinal: 3,
        };
        let prior = PrivateDispatchCommitCoordinates {
            transaction: [2; 16],
            position: 2,
            wal_writer: [8; 16],
            wal_object: 17,
            wal_ordinal: 6,
            effect_count: 1,
        };
        let next = PrivateDispatchCommitCoordinates {
            transaction: [3; 16],
            position: 3,
            wal_writer: [8; 16],
            wal_object: 17,
            wal_ordinal: 9,
            effect_count: 1,
        };
        assert!(next.follows_previous_row(prior, create));
        for invalid in [
            PrivateDispatchCommitCoordinates {
                transaction: create.transaction,
                ..next
            },
            PrivateDispatchCommitCoordinates {
                transaction: prior.transaction,
                ..next
            },
            PrivateDispatchCommitCoordinates {
                position: 2,
                ..next
            },
            PrivateDispatchCommitCoordinates {
                wal_writer: [9; 16],
                ..next
            },
            PrivateDispatchCommitCoordinates {
                wal_object: 18,
                ..next
            },
            PrivateDispatchCommitCoordinates {
                wal_ordinal: 8,
                ..next
            },
            PrivateDispatchCommitCoordinates {
                effect_count: 0,
                ..next
            },
        ] {
            assert!(!invalid.follows_previous_row(prior, create));
        }
    }
    #[cfg(feature = "private-staging-dispatch-fixture")]
    #[test]
    fn selected_private_row_terminal_requires_exact_checked_position_pair_and_effect_count() {
        let prior = PrivateStageCommitCoordinates {
            transaction: [1; 16],
            object: [2; 16],
            position: 4,
            wal_writer: [3; 16],
            wal_object: 7,
            wal_ordinal: 20,
        };
        let correct = PrivateDispatchCommitCoordinates {
            transaction: [9; 16],
            position: 5,
            wal_writer: [3; 16],
            wal_object: 7,
            wal_ordinal: 24,
            effect_count: 2,
        };
        assert!(correct.follows(prior));
        assert!(!PrivateDispatchCommitCoordinates {
            transaction: prior.transaction,
            ..correct
        }
        .follows(prior));
        assert!(!PrivateDispatchCommitCoordinates {
            position: 4,
            ..correct
        }
        .follows(prior));
        assert!(!PrivateDispatchCommitCoordinates {
            wal_writer: [4; 16],
            ..correct
        }
        .follows(prior));
        assert!(!PrivateDispatchCommitCoordinates {
            wal_object: 8,
            ..correct
        }
        .follows(prior));
        assert!(!PrivateDispatchCommitCoordinates {
            wal_ordinal: 23,
            ..correct
        }
        .follows(prior));
        assert!(!PrivateDispatchCommitCoordinates {
            effect_count: 0,
            ..correct
        }
        .follows(prior));
        assert!(!PrivateDispatchCommitCoordinates {
            effect_count: u64::MAX,
            ..correct
        }
        .follows(prior));
        assert!(!correct.follows(PrivateStageCommitCoordinates {
            position: u64::MAX,
            ..prior
        }));
        assert!(!correct.follows(PrivateStageCommitCoordinates {
            wal_ordinal: u64::MAX,
            ..prior
        }));
    }

    use super::*;
    use crate::{
        context::DurableScope, database_builder::DurableOpenRequest, database_id::StoreId,
        version::DurableVersion,
    };
    use core::cell::Cell;
    use samueldb_registry::{
        D1cConformanceEvidence, Descriptor, LocalScope, Registry, ReviewedD1cStaticRecord, Role,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    struct Owner {
        initialized: Cell<u64>,
        ready: Cell<bool>,
        drain: Cell<bool>,
        reserve_unresolved: Cell<bool>,
        resolves: Cell<u64>,
        session_fault: Cell<u8>,
        commits: Cell<u64>,
        writer_active: Cell<bool>,
    }
    impl<'a> DurableEnginePort<'a> for Owner {
        type InstanceToken = u64;
        type RecoveryProof = u64;
        type ReadRequest = ();
        type ReadResult = ();
        type WriteRequest = ();
        type WriteResult = ();
        type ReservationRequest = ();
        type ReservationResult = ();
        type ResolveResult = ();
        fn initialize<'p>(
            &self,
            p: &'p DurableOpenPermit<'p, 'a>,
            g: RequestGrant<'a>,
        ) -> Result<(u64, DurableOpenObservation<'p, 'a, u64>)> {
            self.initialized.set(self.initialized.get() + 1);
            assert!(p.same_ledger(&g));
            g.release_checked()?;
            Ok((
                p.identity().incarnation(),
                DurableOpenObservation::from_owner(p, 4, 3, p.identity().incarnation()),
            ))
        }
        fn verify_recovered(
            &self,
            p: &DurableOpenPermit<'_, '_>,
            i: &u64,
            o: &DurableOpenObservation<'_, '_, u64>,
        ) -> Result<()> {
            if !self.ready.get() || *i != p.identity().incarnation() || o.allocation() != i {
                return Err(denied());
            }
            Ok(())
        }
        fn read<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            i: &u64,
            _: (),
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, ()>> {
            p.validate_current()?;
            assert_eq!(p.identity().incarnation(), *i);
            assert!(p.same_ledger(&g));
            g.release_checked()?;
            Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Completed(()),
            ))
        }
        fn write<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            i: &u64,
            r: (),
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, ()>> {
            #[cfg(feature = "private-staging-retirement-fixture")]
            if matches!(self.session_fault.get(), 8..=19) {
                p.validate_current()?;
                assert_eq!(p.identity().incarnation(), *i);
                assert!(p.original().is_some());
                g.release_checked()?;
                let mut observation = DurableObservation::from_owner(
                    p,
                    if self.session_fault.get() == 9 {
                        DurableDisposition::Unresolved
                    } else {
                        DurableDisposition::DecidedUnpublished
                    },
                );
                if self.session_fault.get() == 10 {
                    observation.dispatch_sequence += 1;
                }
                return Ok(observation);
            }
            if self.reserve_unresolved.get() {
                p.validate_current()?;
                assert_eq!(p.identity().incarnation(), *i);
                g.release_checked()?;
                return Ok(DurableObservation::from_owner(
                    p,
                    DurableDisposition::Refused(unavailable()),
                ));
            }
            self.read(p, i, r, g)
        }
        fn reserve<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            i: &u64,
            _: (),
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, ()>> {
            p.validate_current()?;
            assert_eq!(p.identity().incarnation(), *i);
            assert!(p.same_ledger(&g));
            g.release_checked()?;
            Ok(DurableObservation::from_owner(
                p,
                if self.reserve_unresolved.get() {
                    DurableDisposition::Unresolved
                } else {
                    DurableDisposition::Completed(())
                },
            ))
        }
        fn resolve<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            i: &u64,
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, DurableResolveResult<()>>> {
            p.validate_current()?;
            assert_eq!(p.identity().incarnation(), *i);
            assert!(p.same_ledger(&g));
            assert!(p.original().is_some());
            g.release_checked()?;
            self.resolves.set(self.resolves.get() + 1);
            Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Completed(DurableResolveResult::Unknown),
            ))
        }
        fn failed_initialize_drain<'p>(
            &self,
            p: &'p DurableCleanupPermit<'p, 'a>,
        ) -> Result<DurableDrainObservation<'p, 'a>> {
            Ok(DurableDrainObservation::from_owner(p, self.drain.get()))
        }
        fn close_admission(&self, p: &DurableCleanupPermit<'_, '_>, i: &u64) -> Result<()> {
            assert_eq!(p.identity().incarnation(), *i);
            Ok(())
        }
        fn retire<'p>(
            &self,
            p: &'p DurableCleanupPermit<'p, 'a>,
            i: &u64,
        ) -> Result<DurableDrainObservation<'p, 'a>> {
            assert_eq!(p.identity().incarnation(), *i);
            if self.drain.get() {
                self.writer_active.set(false);
            }
            Ok(DurableDrainObservation::from_owner(p, self.drain.get()))
        }
    }
    #[cfg(feature = "private-staging-retirement-fixture")]
    impl<'a> PrivateStagingRetirementPort<'a> for Owner {
        fn retire_private_staging<'p>(
            &self,
            p: &'p PrivateStagingCleanupPermit<'p, 'a>,
            i: &u64,
            g: &mut RequestGrant<'a>,
        ) -> Result<PrivateStagingDrainObservation<'p, 'a>> {
            p.validate_current()?;
            assert_eq!(p.identity().incarnation(), *i);
            assert!(p.same_ledger(g));
            assert_eq!(p.original().key(), b"exact");
            self.resolves.set(self.resolves.get() + 1);
            if self.session_fault.get() == 11 {
                return Err(unavailable());
            }
            if self.drain.get() {
                self.writer_active.set(false);
            }
            Ok(PrivateStagingDrainObservation::from_owner(
                p,
                self.drain.get(),
            ))
        }
    }
    #[cfg(feature = "private-staging-retirement-fixture")]
    impl<'a> PrivateContinuationReviewPort<'a, bool> for Owner {
        fn review_private_continuation<'p>(
            &self,
            p: &'p PrivateContinuationReviewPermit<'p, 'a>,
            i: &u64,
            evidence: bool,
            g: &mut RequestGrant<'a>,
        ) -> Result<PrivateContinuationReviewObservation<'p, 'a>> {
            p.validate_current()?;
            assert_eq!(p.identity().incarnation(), *i);
            assert_eq!(p.original().key(), b"exact");
            assert!(p.same_ledger(g));
            assert!(!self.writer_active.get());
            self.commits.set(self.commits.get() + 1);
            if !evidence {
                return Err(denied());
            }
            Ok(PrivateContinuationReviewObservation::from_owner(p))
        }
    }
    #[cfg(feature = "private-staging-retirement-fixture")]
    impl<'a> PrivateStageResolutionPort<'a, u8> for Owner {
        fn resolve_private_stage<'p>(
            &self,
            p: &'p PrivateStageResolutionPermit<'p, 'a>,
            i: &u64,
            evidence: u8,
            g: &mut RequestGrant<'a>,
        ) -> Result<PrivateStageResolutionObservation<'p, 'a>> {
            p.validate_current()?;
            assert_eq!(p.identity().incarnation(), *i);
            assert_eq!(p.original().key(), b"exact");
            assert!(p.same_ledger(g));
            assert!(!self.writer_active.get());
            self.resolves.set(self.resolves.get() + 1);
            let refusal = match evidence {
                13 => Some(PrivateStageResolutionRefusal::Absent),
                14 => Some(PrivateStageResolutionRefusal::Incomplete),
                15 => Some(PrivateStageResolutionRefusal::Conflicting),
                16 => Some(PrivateStageResolutionRefusal::Unknown),
                _ => None,
            };
            if let Some(kind) = refusal {
                return PrivateStageResolutionObservation::from_owner_unresolved(
                    p,
                    p.original(),
                    kind,
                );
            }
            let original = if evidence == 17 {
                OriginalOperation::new(
                    p.original().store_id(),
                    p.original().scope(),
                    p.original().window(),
                    p.original().kind(),
                    b"wrong",
                    p.original().digest(),
                )?
            } else {
                p.original()
            };
            PrivateStageResolutionObservation::from_owner_commit(
                p,
                original,
                PrivateStageCommitCoordinates {
                    transaction: [1; 16],
                    object: [2; 16],
                    position: if evidence == 18 { 0 } else { 1 },
                    wal_writer: [3; 16],
                    wal_object: 17,
                    wal_ordinal: if evidence == 19 { 0 } else { 3 },
                },
            )
        }
    }
    struct SessionToken {
        incarnation: u64,
        child: u64,
        dispatch: Cell<u64>,
        stages: u64,
    }
    impl SessionToken {
        fn new(p: &DurableAttempt<'_, '_>) -> Self {
            Self {
                incarnation: p.identity().incarnation(),
                child: p.sequence(),
                dispatch: Cell::new(p.dispatch_sequence()),
                stages: 0,
            }
        }
        fn checked(&self, p: &DurableAttempt<'_, '_>) -> Result<()> {
            p.validate_current()?;
            if self.incarnation != p.identity().incarnation()
                || self.child != p.sequence()
                || self.dispatch.get() >= p.dispatch_sequence()
            {
                return Err(denied());
            }
            self.dispatch.set(p.dispatch_sequence());
            Ok(())
        }
        fn cleanup(&self, p: &DurableChildCleanupPermit<'_, '_>) -> Result<()> {
            p.validate_cleanup()?;
            if self.incarnation != p.identity().incarnation() || self.child != p.sequence() {
                return Err(denied());
            }
            Ok(())
        }
    }
    impl<'a> DurableSessionPort<'a> for Owner {
        type ReadToken = SessionToken;
        type WriteToken = SessionToken;
        type StageResult = u64;
        type CommitResult = (u64, u64);
        type AbortResult = u64;
        fn begin_read_session<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            i: &u64,
            _: ReadMode,
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, SessionToken>> {
            p.validate_current()?;
            assert_eq!(p.phase(), DurablePhase::BeginRead);
            assert_eq!(*i, p.identity().incarnation());
            assert!(p.same_ledger(&g));
            g.release_checked()?;
            Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Completed(SessionToken::new(p)),
            ))
        }
        fn read_session<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            _: &u64,
            t: &SessionToken,
            _: (),
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, ()>> {
            t.checked(p)?;
            assert_eq!(p.phase(), DurablePhase::Read);
            assert!(p.same_ledger(&g));
            g.release_checked()?;
            let mut o = DurableObservation::from_owner(p, DurableDisposition::Completed(()));
            if self.session_fault.get() == 1 {
                o.dispatch_sequence -= 1;
            }
            Ok(o)
        }
        fn end_read_session<'p>(
            &self,
            p: &'p DurableChildCleanupPermit<'p, 'a>,
            _: &u64,
            t: SessionToken,
        ) -> Result<DurableChildDrainObservation<'p, 'a>> {
            t.cleanup(p)?;
            Ok(DurableChildDrainObservation::from_owner(
                p,
                self.drain.get(),
            ))
        }
        fn begin_write_session<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            i: &u64,
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, SessionToken>> {
            p.validate_current()?;
            assert_eq!(p.phase(), DurablePhase::BeginWrite);
            assert!(p.original().is_some());
            assert_eq!(*i, p.identity().incarnation());
            assert!(p.same_ledger(&g));
            g.release_checked()?;
            if self.writer_active.replace(true) {
                return Ok(DurableObservation::from_owner(
                    p,
                    DurableDisposition::Refused(G1vError::refusal(
                        ErrorCode::Busy,
                        OperationPhase::Admission,
                    )),
                ));
            }
            Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Completed(SessionToken::new(p)),
            ))
        }
        fn stage_session<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            _: &u64,
            t: &mut SessionToken,
            _: (),
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, u64>> {
            t.checked(p)?;
            assert_eq!(p.phase(), DurablePhase::Stage);
            assert!(p.original().is_some());
            assert!(p.same_ledger(&g));
            g.release_checked()?;
            t.stages += 1;
            Ok(DurableObservation::from_owner(
                p,
                if self.session_fault.get() == 2 {
                    DurableDisposition::Unresolved
                } else {
                    DurableDisposition::Completed(t.stages)
                },
            ))
        }
        fn commit_session<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            _: &u64,
            t: SessionToken,
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, (u64, u64)>> {
            t.checked(p)?;
            assert_eq!(p.phase(), DurablePhase::Commit);
            assert!(p.original().is_some());
            assert!(p.same_ledger(&g));
            g.release_checked()?;
            self.commits.set(self.commits.get() + 1);
            if self.session_fault.get() != 3 {
                self.writer_active.set(false);
            }
            Ok(DurableObservation::from_owner(
                p,
                if self.session_fault.get() == 3 {
                    DurableDisposition::DecidedUnpublished
                } else {
                    DurableDisposition::Completed((t.child, t.stages))
                },
            ))
        }
        fn abort_session<'p>(
            &self,
            p: &'p DurableChildCleanupPermit<'p, 'a>,
            _: &u64,
            t: SessionToken,
        ) -> Result<DurableAbortObservation<'p, 'a, u64>> {
            t.cleanup(p)?;
            assert!(p.original().is_some());
            if self.drain.get() {
                self.writer_active.set(false);
            }
            Ok(DurableAbortObservation::from_owner(
                p,
                self.drain.get(),
                DurableDisposition::Completed(t.child),
            ))
        }
    }
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::WorkUnits, n)
            .with(Dimension::InputBytes, n)
    }
    fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
        l.admit(Estimate::known(budget(10000))).unwrap()
    }
    fn registry_grant(l: &ResourceLedger, capacity: u64) -> RequestGrant<'_> {
        #[cfg(feature = "private-staging-row-recovery-fixture")]
        {
            // The selected record retains additional independent row-child
            // and row-lease escrow expectations. Charge exact measured
            // book memory; ordinary and earlier profile envelopes unchanged.
            let book = Registry::required_book_bytes(capacity).unwrap();
            l.admit(Estimate::known(
                budget(10000).with(Dimension::MemoryBytes, book.max(10000)),
            ))
            .unwrap()
        }
        #[cfg(not(feature = "private-staging-row-recovery-fixture"))]
        {
            let _ = capacity;
            grant(l)
        }
    }

    #[test]
    fn pending_mode3_open_original_resolve_and_counted_cleanup() {
        let ledger = ResourceLedger::new(budget(1_000_000));
        let mut registry = Registry::new(registry_grant(&ledger, 4), 4).unwrap();
        let mut authority = registry.bootstrap().unwrap();
        let owner = Owner {
            initialized: Cell::new(0),
            ready: Cell::new(false),
            drain: Cell::new(true),
            reserve_unresolved: Cell::new(true),
            resolves: Cell::new(0),
            session_fault: Cell::new(0),
            commits: Cell::new(0),
            writer_active: Cell::new(false),
        };
        let d = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
        let local = LocalScope::from_reviewed_label([1; 16]);
        let facts = D1cConformanceEvidence {
            provider_qualification: [4; 32],
            exact_identity: true,
            fenced_writer: true,
            recovery: true,
            durable_barrier: true,
            exact_cleanup: true,
        };
        let record = ReviewedD1cStaticRecord::new(&owner, d, local, facts);
        let approved = authority
            .prepare_d1c_static(&owner, d, local, record)
            .unwrap();
        let binding = authority.bind_approved_static(approved, 0).unwrap();
        let store = StoreId::new([8; 16]).unwrap();
        let scope = DurableScope::new([1; 16], [2; 16], 1).unwrap();
        let request = DurableOpenRequest {
            descriptor: d,
            expected_store: store,
            scope,
            local_scope: local,
            version: DurableVersion::mode3(),
            ceiling: budget(10000),
            child_capacity: 2,
        };
        let mut g = grant(&ledger);
        assert!(DurableOpenContext::validate(
            authority.view().unwrap(),
            DurableOpenRequest {
                version: DurableVersion {
                    mode: 2,
                    ..request.version
                },
                ..request
            },
            &mut g
        )
        .is_err());
        let ctx = DurableOpenContext::validate(authority.view().unwrap(), request, &mut g).unwrap();
        let p = binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        assert!(open_durable(ctx, p, g).is_err());
        assert_eq!(authority.usage().unwrap().pending, 0);
        owner.ready.set(true);
        let mut g = grant(&ledger);
        let ctx = DurableOpenContext::validate(authority.view().unwrap(), request, &mut g).unwrap();
        let p = binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        let mut db = open_durable(ctx, p, g).unwrap();
        assert_eq!(db.opening_descriptor().frontier, Some(4));
        let duplicate = || {
            let mut g = grant(&ledger);
            let ctx =
                DurableOpenContext::validate(authority.view().unwrap(), request, &mut g).unwrap();
            let p = binding
                .acquire(
                    ctx.view(),
                    ctx.offer(),
                    Role::LocalDurableEnginePort,
                    local,
                    grant(&ledger),
                )
                .unwrap();
            open_durable(ctx, p, g)
        };
        let before = owner.initialized.get();
        assert!(duplicate().is_err());
        assert_eq!(owner.initialized.get(), before);
        assert_eq!(
            (
                authority.usage().unwrap().pending,
                authority.usage().unwrap().adopted
            ),
            (0, 1)
        );
        let original =
            OriginalOperation::new(store, scope, 1, "d1c.create", b"exact", [3; 32]).unwrap();
        let old = db.identity().incarnation();
        assert!(matches!(
            db.reserve((), original, grant(&ledger)).unwrap(),
            DurableDisposition::Unresolved
        ));
        assert!(db.write((), Some(original), grant(&ledger)).is_err());
        owner.drain.set(false);
        assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
        assert_eq!(authority.usage().unwrap().adopted, 1);
        assert!(duplicate().is_err());
        assert_eq!(owner.initialized.get(), before);
        assert!(!db.opening_descriptor().capabilities.effective());
        owner.drain.set(true);
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        assert_eq!(authority.usage().unwrap().adopted, 0);
        let mut g = grant(&ledger);
        let ctx = DurableOpenContext::validate(authority.view().unwrap(), request, &mut g).unwrap();
        let p = binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        let mut next = open_durable(ctx, p, g).unwrap();
        assert_ne!(next.identity().incarnation(), old);
        assert!(db.write((), Some(original), grant(&ledger)).is_err());
        assert!(db.begin_write(original, grant(&ledger)).is_err());
        assert!(db.resolve(original, grant(&ledger)).is_err());
        assert!(!owner.writer_active.get());
        let foreign = OriginalOperation::new(
            StoreId::new([7; 16]).unwrap(),
            scope,
            1,
            "d1c.create",
            b"exact",
            [3; 32],
        )
        .unwrap();
        assert!(next.resolve(foreign, grant(&ledger)).is_err());
        assert_eq!(owner.resolves.get(), 0);
        assert!(matches!(
            next.resolve(original, grant(&ledger)).unwrap(),
            DurableDisposition::Completed(DurableResolveResult::Unknown)
        ));
        assert_eq!(owner.resolves.get(), 1);
        assert!(matches!(
            next.write((), Some(original), grant(&ledger)).unwrap(),
            DurableDisposition::Unresolved
        ));
        assert!(next.read((), grant(&ledger)).is_err());
        assert_eq!(next.close().unwrap(), DrainObservation::Closed);
    }
    #[cfg(feature = "private-staging-retirement-fixture")]
    #[test]
    fn selected_private_staging_owner_drain_retains_original_child_and_claim() {
        for fault in [8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 0] {
            let ledger = ResourceLedger::new(budget(1_000_000));
            let foreign_ledger = ResourceLedger::new(budget(1_000_000));
            let mut registry = Registry::new(registry_grant(&ledger, 4), 4).unwrap();
            let mut authority = registry.bootstrap().unwrap();
            let owner = Owner {
                initialized: Cell::new(0),
                ready: Cell::new(true),
                drain: Cell::new(false),
                reserve_unresolved: Cell::new(false),
                resolves: Cell::new(0),
                session_fault: Cell::new(fault),
                commits: Cell::new(0),
                writer_active: Cell::new(true),
            };
            let d = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
            let local = LocalScope::from_reviewed_label([1; 16]);
            let record = ReviewedD1cStaticRecord::new(
                &owner,
                d,
                local,
                D1cConformanceEvidence {
                    provider_qualification: [4; 32],
                    exact_identity: true,
                    fenced_writer: true,
                    recovery: true,
                    durable_barrier: true,
                    exact_cleanup: true,
                },
            );
            let approved = authority
                .prepare_d1c_static(&owner, d, local, record)
                .unwrap();
            let binding = authority.bind_approved_static(approved, 0).unwrap();
            let store = StoreId::new([8; 16]).unwrap();
            let scope = DurableScope::new([1; 16], [2; 16], 1).unwrap();
            let request = DurableOpenRequest {
                descriptor: d,
                expected_store: store,
                scope,
                local_scope: local,
                version: DurableVersion::mode3(),
                ceiling: budget(10000),
                child_capacity: 2,
            };
            let open = || {
                let mut g = grant(&ledger);
                let ctx = DurableOpenContext::validate(authority.view().unwrap(), request, &mut g)
                    .unwrap();
                let p = binding
                    .acquire(
                        ctx.view(),
                        ctx.offer(),
                        Role::LocalDurableEnginePort,
                        local,
                        grant(&ledger),
                    )
                    .unwrap();
                open_durable(ctx, p, g)
            };
            let mut db = open().unwrap();
            let operation =
                OriginalOperation::new(store, scope, 1, "d1c.create", b"exact", [3; 32]).unwrap();
            let foreign = OriginalOperation::new(
                StoreId::new([7; 16]).unwrap(),
                scope,
                1,
                "d1c.create",
                b"exact",
                [3; 32],
            )
            .unwrap();
            assert!(db
                .write_private_staging_fixture((), foreign, grant(&ledger))
                .is_err());
            assert_eq!(db.lifecycle(), LifecycleState::Ready);
            {
                let result = db.write_private_staging_fixture((), operation, grant(&ledger));
                if !matches!(fault, 0 | 9 | 10) {
                    let witness = result.unwrap();
                    assert!(witness.original() == operation);
                    let mut foreign_grant = grant(&foreign_ledger);
                    assert!(witness
                        .retire_owner_for_inspection(&mut foreign_grant)
                        .is_err());
                    foreign_grant.release_checked().unwrap();
                    assert_eq!(owner.resolves.get(), 0);
                    let resolve_private = |evidence| {
                        let mut g = grant(&ledger);
                        let result = witness.observe_private_stage_resolution(evidence, &mut g);
                        g.release_checked().unwrap();
                        result
                    };
                    assert!(resolve_private(8).is_err());
                    assert_eq!(owner.resolves.get(), 0);
                    let review = |evidence| {
                        let mut g = grant(&ledger);
                        let result = witness.review_private_continuation(evidence, &mut g);
                        g.release_checked().unwrap();
                        result
                    };
                    // A current review cannot precede the actual selected
                    // original provider's positive drain.
                    assert!(review(true).is_err());
                    assert_eq!(owner.commits.get(), 0);
                    let cleanup = || {
                        let mut g = grant(&ledger);
                        let result = witness.retire_owner_for_inspection(&mut g);
                        g.release_checked().unwrap();
                        result
                    };
                    if fault == 11 {
                        // The selected callback reports an uncertain failure;
                        // neither a later apparent recovery nor repeated
                        // cleanup may call it again.
                        assert!(cleanup().is_err());
                        assert_eq!(owner.resolves.get(), 1);
                        owner.session_fault.set(8);
                        owner.drain.set(true);
                        assert!(cleanup().is_err());
                        assert_eq!(owner.resolves.get(), 1);
                        assert!(review(true).is_err());
                        assert_eq!(owner.commits.get(), 0);
                        assert!(resolve_private(8).is_err());
                        assert_eq!(owner.resolves.get(), 1);
                    } else {
                        assert_eq!(cleanup().unwrap(), PrivateStagingDrain::DrainIncomplete);
                        assert!(owner.writer_active.get());
                        assert!(open().is_err());
                        owner.drain.set(true);
                        assert_eq!(
                            cleanup().unwrap(),
                            PrivateStagingDrain::OwnerDrainedClaimHeld
                        );
                        assert_eq!(
                            cleanup().unwrap(),
                            PrivateStagingDrain::OwnerDrainedClaimHeld
                        );
                        assert_eq!(owner.resolves.get(), 2);
                        assert!(!owner.writer_active.get());
                        let mut foreign_grant = grant(&foreign_ledger);
                        assert!(witness
                            .review_private_continuation(true, &mut foreign_grant)
                            .is_err());
                        foreign_grant.release_checked().unwrap();
                        assert_eq!(owner.commits.get(), 0);
                        if fault == 12 {
                            assert!(review(false).is_err());
                        } else {
                            assert_eq!(
                                review(true).unwrap(),
                                PrivateContinuationReview::ReviewedClaimHeld
                            );
                        }
                        // Both the verified and uncertain review states are
                        // terminal diagnostics. No retry or output authority.
                        assert_eq!(owner.commits.get(), 1);
                        assert!(review(true).is_err());
                        assert_eq!(owner.commits.get(), 1);
                        if fault == 12 {
                            assert!(resolve_private(8).is_err());
                            assert_eq!(owner.resolves.get(), 2);
                        } else {
                            let mut foreign_grant = grant(&foreign_ledger);
                            assert!(witness
                                .observe_private_stage_resolution(8, &mut foreign_grant)
                                .is_err());
                            foreign_grant.release_checked().unwrap();
                            assert_eq!(owner.resolves.get(), 2);
                            let outcome = resolve_private(fault);
                            match fault {
                                8 => {
                                    let v = outcome.unwrap();
                                    assert_eq!(v.private_commit_coordinates().unwrap().position, 1);
                                    assert!(v.refusal().is_none());
                                }
                                13..=16 => {
                                    let v = outcome.unwrap();
                                    assert!(v.private_commit_coordinates().is_none());
                                    assert_eq!(
                                        v.refusal(),
                                        Some(match fault {
                                            13 => PrivateStageResolutionRefusal::Absent,
                                            14 => PrivateStageResolutionRefusal::Incomplete,
                                            15 => PrivateStageResolutionRefusal::Conflicting,
                                            _ => PrivateStageResolutionRefusal::Unknown,
                                        })
                                    );
                                }
                                _ => assert!(outcome.is_err()),
                            }
                            assert_eq!(owner.resolves.get(), 3);
                            assert!(resolve_private(8).is_err());
                            assert_eq!(owner.resolves.get(), 3);
                        }
                    }
                } else {
                    assert!(result.is_err());
                    owner.drain.set(true);
                }
            }
            assert_eq!(db.lifecycle(), LifecycleState::Unavailable);
            assert!(!db.opening_descriptor().capabilities.effective());
            assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
            assert_eq!(authority.usage().unwrap().adopted, 1);
            assert!(db.write((), Some(operation), grant(&ledger)).is_err());
            assert!(db.resolve(operation, grant(&ledger)).is_err());
            assert!(open().is_err());
            assert_eq!(owner.initialized.get(), 1);
            // Dropping the only inspection handle or original database does
            // not return the original Registry claim.
            drop(db);
            if fault == 0 {
                // Unexpected completed result has no outstanding child debt,
                // but the selected Registry claim still prevents admission.
                assert!(open().is_err());
            } else {
                // Losing unresolved resource custody additionally fences the
                // original Resource ledger itself.
                assert!(ledger.admit(Estimate::known(budget(10000))).is_err());
            }
            assert_eq!(authority.usage().unwrap().adopted, 1);
            assert_eq!(owner.initialized.get(), 1);
            if matches!(fault, 0 | 9 | 10 | 11) {
                assert!(owner.writer_active.get());
            }
        }
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn selected_old_source_retirement_keeps_counted_local_exclusion() {
        use samueldb_registry::relocation::*;
        for unknown in [false, true] {
            let ledger = ResourceLedger::new(budget(1_000_000));
            let mut registry = Registry::new(registry_grant(&ledger, 4), 4).unwrap();
            let mut authority = registry.bootstrap().unwrap();
            let owner = Owner {
                initialized: Cell::new(0),
                ready: Cell::new(true),
                drain: Cell::new(false),
                reserve_unresolved: Cell::new(unknown),
                resolves: Cell::new(0),
                session_fault: Cell::new(0),
                commits: Cell::new(0),
                writer_active: Cell::new(true),
            };
            let d = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
            let local = LocalScope::from_reviewed_label([1; 16]);
            let record = ReviewedD1cStaticRecord::new(
                &owner,
                d,
                local,
                D1cConformanceEvidence {
                    provider_qualification: [4; 32],
                    exact_identity: true,
                    fenced_writer: true,
                    recovery: true,
                    durable_barrier: true,
                    exact_cleanup: true,
                },
            );
            let approved = authority
                .prepare_d1c_static(&owner, d, local, record)
                .unwrap();
            let binding = authority.bind_approved_static(approved, 0).unwrap();
            let store = StoreId::new([8; 16]).unwrap();
            let scope = DurableScope::new([1; 16], [2; 16], 1).unwrap();
            let request = DurableOpenRequest {
                descriptor: d,
                expected_store: store,
                scope,
                local_scope: local,
                version: DurableVersion::mode3(),
                ceiling: budget(10000),
                child_capacity: 2,
            };
            let open = || {
                let mut g = grant(&ledger);
                let ctx = DurableOpenContext::validate(authority.view().unwrap(), request, &mut g)
                    .unwrap();
                let p = binding
                    .acquire(
                        ctx.view(),
                        ctx.offer(),
                        Role::LocalDurableEnginePort,
                        local,
                        grant(&ledger),
                    )
                    .unwrap();
                open_durable(ctx, p, g)
            };
            let mut db = open().unwrap();
            let source = Endpoint {
                root: Root([10; 32]),
                writer: Writer([2; 16]),
                provider: [4; 32],
            };
            let target = Endpoint {
                root: Root([11; 32]),
                writer: Writer([3; 16]),
                provider: [4; 32],
            };
            let make = |store: Store, operation: Operation| {
                let mut g = grant(&ledger);
                let cut = Cut {
                    manifest_generation: 11,
                    manifest_digest: [7; 32],
                    frontier: 4,
                    catalog_epoch: 3,
                    policy_epoch: 1,
                    logical_state: [8; 32],
                    outcomes: [9; 32],
                    allocation_high_water: 63,
                    coverage_writer: source.writer,
                    coverage_object: 10,
                    coverage_ordinal: 19,
                    sealed_tail: [10; 32],
                };
                let plan = RelocationPlan {
                    store,
                    operation,
                    request_digest: [12; 32],
                    source,
                    target,
                    cut,
                };
                let initial = RelocationRecord::source_assigned(store, 21, source).unwrap();
                let basis = Basis {
                    store,
                    operation,
                    request_digest: plan.request_digest,
                    predecessor_generation: 21,
                };
                let freeze = RelocationTransition::prepare(
                    initial,
                    RelocationStep::Freeze {
                        plan,
                        frozen: FrozenAdmission { basis, source },
                        drain: ResolvedDrain {
                            basis,
                            source,
                            exact_outcomes: cut.outcomes,
                        },
                        recapture: Recapture { basis, source, cut },
                    },
                    &mut g,
                )
                .unwrap();
                let exclude = RelocationTransition::prepare(
                    *freeze.next(),
                    RelocationStep::Exclude(Exclusion {
                        basis: Basis {
                            predecessor_generation: 22,
                            ..basis
                        },
                        excluded: source,
                        frozen_cut: cut,
                    }),
                    &mut g,
                )
                .unwrap();
                g.release_checked().unwrap();
                exclude
            };
            let exact = make(Store([8; 16]), Operation([11; 16]));
            let wrong_store = make(Store([7; 16]), Operation([11; 16]));
            let wrong_op = make(Store([8; 16]), Operation([12; 16]));
            assert!(db
                .close_for_relocation_fixture(db.identity(), &wrong_store)
                .is_err());
            assert_eq!(db.lifecycle(), LifecycleState::Ready);
            if unknown {
                let operation =
                    OriginalOperation::new(store, scope, 1, "d1c.create", b"exact", [3; 32])
                        .unwrap();
                assert!(matches!(
                    db.reserve((), operation, grant(&ledger)).unwrap(),
                    DurableDisposition::Unresolved
                ));
            }
            assert_eq!(
                db.close_for_relocation_fixture(db.identity(), &exact)
                    .unwrap(),
                DrainObservation::DrainIncomplete
            );
            assert!(db
                .close_for_relocation_fixture(db.identity(), &wrong_op)
                .is_err());
            assert!(db.read((), grant(&ledger)).is_err());
            assert!(open().is_err());
            assert_eq!(owner.initialized.get(), 1);
            owner.drain.set(true);
            // Ordinary cleanup cannot bypass the already selected exclusion.
            let terminal = db.close().unwrap();
            assert_eq!(
                terminal,
                if unknown {
                    DrainObservation::DrainIncomplete
                } else {
                    DrainObservation::Closed
                }
            );
            assert_eq!(authority.usage().unwrap().adopted, u64::from(unknown));
            assert_eq!(owner.writer_active.get(), unknown);
            assert!(open().is_err());
            assert_eq!(owner.initialized.get(), 1);
        }
    }
    // Actual Core owner and adopted Registry lease; the adapter is the
    // existing synthetic D1C owner, not a qualified historical provider.
    #[cfg(feature = "d1c-historical-release-fixture")]
    #[test]
    fn historical_fixture_bound_to_actual_core_host_and_lease() {
        use crate::lifecycle::historical_release_fixture::host_bound_probe;
        fn probe<'a>(
            database: &DurableDatabase<'_, 'a, Owner>,
            original: &DurableIdentity<'_, 'a>,
            host: &samueldb_registry::RegistryView<'_, 'a>,
            grant: &mut RequestGrant<'a>,
        ) -> Result<()> {
            database.gate.ready()?;
            database.with_port(|lease| {
                // The exact lease comes from this database's private original
                // ownership field, never from caller-provided coordinates.
                if lease.instance_sequence() != database.identity.incarnation()
                    || lease.generation() != database.identity.generation()
                    || lease.scope() != database.identity.scope()
                    || lease.descriptor().provider_qualification() != database.identity.provider()
                    || !lease.same_ledger(grant)?
                {
                    return Err(denied());
                }
                lease.adapter_after_live_validation()?;
                Ok(())
            })?;
            host_bound_probe(original, database.identity(), host, grant)
        }

        let ledger = ResourceLedger::new(budget(1_000_000));
        let foreign_ledger = ResourceLedger::new(budget(1_000_000));
        let mut registry = Registry::new(registry_grant(&ledger, 4), 4).unwrap();
        let mut foreign_registry = Registry::new(registry_grant(&ledger, 4), 4).unwrap();
        let mut authority = registry.bootstrap().unwrap();
        let mut foreign_authority = foreign_registry.bootstrap().unwrap();
        let before_binding_view = authority.view().unwrap();
        let owner = Owner {
            initialized: Cell::new(0),
            ready: Cell::new(true),
            drain: Cell::new(true),
            reserve_unresolved: Cell::new(false),
            resolves: Cell::new(0),
            session_fault: Cell::new(0),
            commits: Cell::new(0),
            writer_active: Cell::new(false),
        };
        let d = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
        let local = LocalScope::from_reviewed_label([1; 16]);
        let facts = D1cConformanceEvidence {
            provider_qualification: [4; 32],
            exact_identity: true,
            fenced_writer: true,
            recovery: true,
            durable_barrier: true,
            exact_cleanup: true,
        };
        let approved = authority
            .prepare_d1c_static(
                &owner,
                d,
                local,
                ReviewedD1cStaticRecord::new(&owner, d, local, facts),
            )
            .unwrap();
        let binding = authority.bind_approved_static(approved, 0).unwrap();
        let foreign_approved = foreign_authority
            .prepare_d1c_static(
                &owner,
                d,
                local,
                ReviewedD1cStaticRecord::new(&owner, d, local, facts),
            )
            .unwrap();
        let foreign_binding = foreign_authority
            .bind_approved_static(foreign_approved, 0)
            .unwrap();
        let request = DurableOpenRequest {
            descriptor: d,
            expected_store: StoreId::new([8; 16]).unwrap(),
            scope: DurableScope::new([1; 16], [2; 16], 1).unwrap(),
            local_scope: local,
            version: DurableVersion::mode3(),
            ceiling: budget(10000),
            child_capacity: 2,
        };
        let mut g = grant(&ledger);
        let ctx = DurableOpenContext::validate(authority.view().unwrap(), request, &mut g).unwrap();
        let lease = binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        let db = open_durable(ctx, lease, g).unwrap();
        let mut foreign_grant = grant(&ledger);
        let ctx = DurableOpenContext::validate(
            foreign_authority.view().unwrap(),
            request,
            &mut foreign_grant,
        )
        .unwrap();
        let lease = foreign_binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        let other = open_durable(ctx, lease, foreign_grant).unwrap();
        assert_eq!(db.identity.incarnation(), other.identity.incarnation());
        assert_eq!(db.identity.store_id(), other.identity.store_id());
        let mut g = grant(&ledger);
        let view = authority.view().unwrap();
        let foreign_view = foreign_authority.view().unwrap();
        assert!(probe(&db, other.identity(), &view, &mut g).is_err());
        assert!(probe(&db, db.identity(), &foreign_view, &mut g).is_err());
        assert!(probe(&db, db.identity(), &before_binding_view, &mut g).is_err());
        let mut wrong = grant(&foreign_ledger);
        assert!(probe(&db, db.identity(), &view, &mut wrong).is_err());
        wrong.release_checked().unwrap();
        probe(&db, db.identity(), &view, &mut g).unwrap();
        use crate::{HistoryFixtureDisposition, HistoryFixturePoint};
        let point = HistoryFixturePoint {
            store: db.identity().store_id().bytes(),
            source_digest: [4; 32],
            extent_digest: [5; 32],
            base_frontier: 0,
            commit: 4,
            catalog_epoch: 3,
            object: [2; 16],
            key: b"fixture-key",
            projection: &[[3; 16]],
        };
        // Explicit checkpoint-only B1 is not a sentinel accepted by H1.
        let b1 = crate::HistoryFixtureB1Point {
            store: point.store,
            source_digest: point.source_digest,
            commit: point.commit,
            catalog_epoch: point.catalog_epoch,
            object: point.object,
            key: point.key,
            projection: point.projection,
        };
        let normalized = HistoryFixturePoint {
            extent_digest: [0; 32],
            base_frontier: point.commit,
            ..point
        };
        assert!(db
            .historical_fixture_registration(normalized, grant(&ledger))
            .is_err());
        assert!(db
            .historical_fixture_b1_registration(
                crate::HistoryFixtureB1Point { commit: 0, ..b1 },
                grant(&ledger)
            )
            .is_err());
        {
            let (b, bg) = db
                .historical_fixture_b1_registration(b1, grant(&ledger))
                .unwrap();
            let (h, hg) = db
                .historical_fixture_registration(point, grant(&ledger))
                .unwrap();
            assert_eq!(b.point_kind(), crate::HistoryFixturePointKind::B1);
            assert_eq!(h.point_kind(), crate::HistoryFixturePointKind::H1);
            assert!(db.gate.bind_history_comparison(&b, &h).is_err());
            let (policy, source) = b.slots().unwrap();
            let attempt = b.attempt(&bg).unwrap();
            assert_eq!(attempt.point_kind(), crate::HistoryFixturePointKind::B1);
            assert_eq!(source.point_kind(), crate::HistoryFixturePointKind::B1);
            assert_eq!(policy.point_kind(), crate::HistoryFixturePointKind::B1);
            assert_eq!(*attempt.point(), normalized);
            b.settle(bg).unwrap();
            h.settle(hg).unwrap();
        }
        for event in 0..4 {
            let (reg, mut owned) = db
                .historical_fixture_registration(point, grant(&ledger))
                .unwrap();
            let (policy, source) = reg.slots().unwrap();
            assert!(reg.slots().is_err());
            let attempt = reg.attempt(&owned).unwrap();
            assert!(reg.attempt(&owned).is_err());
            assert!(attempt.matches_policy_slot(&policy));
            assert!(attempt.matches_source_slot(&source));
            // Retain one non-source synthetic control; remaining scenarios
            // explicitly complete owner-local work before preparing.
            if event != 0 {
                let work = source.begin_local_work(&attempt, &owned).unwrap();
                assert!(source.begin_local_work(&attempt, &owned).is_err());
                work.finish_local(&mut owned).unwrap();
                assert!(source.begin_local_work(&attempt, &owned).is_err());
            }
            let cancel = attempt.cancellation();
            let mut candidate = owned.try_retained_vector::<u8>(1).unwrap();
            candidate.try_push(7).unwrap();
            let prepared = attempt.prepare_diagnostic(candidate, &owned).unwrap();
            let barrier = std::sync::Barrier::new(2);
            if event == 3 {
                assert_eq!(
                    prepared.finish(&mut owned).unwrap(),
                    HistoryFixtureDisposition::TransferredDiagnostic
                );
                policy.revoke().unwrap();
                source.invalidate().unwrap();
                cancel.cancel().unwrap();
            } else {
                std::thread::scope(|s| {
                    s.spawn(|| {
                        match event {
                            0 => policy.revoke().unwrap(),
                            1 => source.invalidate().unwrap(),
                            _ => cancel.cancel().unwrap(),
                        }
                        barrier.wait();
                    });
                    barrier.wait();
                    assert_eq!(
                        prepared.finish(&mut owned).unwrap(),
                        HistoryFixtureDisposition::Refused
                    );
                });
            }
            reg.settle(owned).unwrap();
        }
        // Pending local source work cannot be transformed into readiness
        // by cancellation, nor can it release a candidate.
        {
            let (reg, mut owned) = db
                .historical_fixture_registration(point, grant(&ledger))
                .unwrap();
            let (_policy, source) = reg.slots().unwrap();
            let attempt = reg.attempt(&owned).unwrap();
            let work = source.begin_local_work(&attempt, &owned).unwrap();
            let mut candidate = owned.try_retained_vector::<u8>(1).unwrap();
            candidate.try_push(7).unwrap();
            assert!(attempt.prepare_diagnostic(candidate, &owned).is_err());
            // The owner can settle a genuinely known local refusal. It
            // cannot infer disposal from the refused preparation.
            work.finish_local(&mut owned).unwrap();
            reg.settle(owned).unwrap();
        }
        // Known owner-local cleanup after a revocation is possible without
        // turning revocation into authority or into a completion proof.
        {
            let (reg, mut owned) = db
                .historical_fixture_registration(point, grant(&ledger))
                .unwrap();
            let (policy, source) = reg.slots().unwrap();
            let attempt = reg.attempt(&owned).unwrap();
            let work = source.begin_local_work(&attempt, &owned).unwrap();
            policy.revoke().unwrap();
            assert!(attempt.validate_current(&owned).is_err());
            work.finish_local(&mut owned).unwrap();
            assert!(attempt.validate_current(&owned).is_err());
            reg.settle(owned).unwrap();
        }
        // The diagnostic gate tracks separately enrolled provider accounting,
        // but this synthetic Core test does not claim Native FD closure.
        {
            let (reg, mut owned) = db
                .historical_fixture_registration(point, grant(&ledger))
                .unwrap();
            let (policy, source) = reg.slots().unwrap();
            let attempt = reg.attempt(&owned).unwrap();
            let (provider, charge) = source.begin_provider_work(&attempt, &mut owned).unwrap();
            assert!(source.begin_provider_work(&attempt, &mut owned).is_err());
            let local = source.begin_local_work(&attempt, &owned).unwrap();
            local.finish_local(&mut owned).unwrap();
            let mut candidate = owned.try_retained_vector::<u8>(1).unwrap();
            candidate.try_push(7).unwrap();
            let prepared = attempt.prepare_diagnostic(candidate, &owned).unwrap();
            source.recheck_prepared(&prepared, &owned).unwrap();
            policy.recheck_prepared(&prepared, &owned).unwrap();
            // Resource-only diagnostic settlement; concrete Native proof is
            // separately required in the composed provider fixture.
            provider
                .finish_local(charge.finish_local().unwrap(), &mut owned)
                .unwrap();
            assert_eq!(
                prepared.finish(&mut owned).unwrap(),
                HistoryFixtureDisposition::TransferredDiagnostic
            );
            reg.settle(owned).unwrap();
        }
        // The separate retained-source diagnostic obligation stays counted
        // across original shared-gate disposition. This synthetic local
        // control proves only Core/Resource accounting, not physical retention.
        for event in 0..8 {
            let (reg, mut owned) = db
                .historical_fixture_registration(point, grant(&ledger))
                .unwrap();
            let (policy, source) = reg.slots().unwrap();
            let attempt = reg.attempt(&owned).unwrap();
            let (provider, provider_charge) =
                source.begin_provider_work(&attempt, &mut owned).unwrap();
            let (retention, retention_charge) =
                source.begin_retention_work(&attempt, &mut owned).unwrap();
            assert!(source.begin_retention_work(&attempt, &mut owned).is_err());
            let local = source.begin_local_work(&attempt, &owned).unwrap();
            local.finish_local(&mut owned).unwrap();
            provider
                .finish_local(provider_charge.finish_local().unwrap(), &mut owned)
                .unwrap();
            let cancel = attempt.cancellation();
            let mut candidate = owned.try_retained_vector::<u8>(1).unwrap();
            candidate.try_push(7).unwrap();
            let prepared = attempt.prepare_diagnostic(candidate, &owned).unwrap();
            source.recheck_prepared(&prepared, &owned).unwrap();
            policy.recheck_prepared(&prepared, &owned).unwrap();
            if event >= 4 {
                if event == 7 {
                    let terminal = prepared
                        .finish_disclosure_retained(
                            &retention,
                            &retention_charge,
                            &mut owned,
                            &policy,
                        )
                        .unwrap();
                    assert!(terminal.matches(&policy));
                    policy.revoke().unwrap();
                    assert!(terminal.matches(&policy));
                } else {
                    match event {
                        4 => policy.revoke().unwrap(),
                        5 => source.invalidate().unwrap(),
                        _ => cancel.cancel().unwrap(),
                    }
                    assert!(prepared
                        .finish_disclosure_retained(
                            &retention,
                            &retention_charge,
                            &mut owned,
                            &policy
                        )
                        .is_err());
                }
            } else if event == 3 {
                assert_eq!(
                    prepared
                        .finish_retained(&retention, &retention_charge, &mut owned)
                        .unwrap(),
                    HistoryFixtureDisposition::TransferredDiagnostic
                );
                policy.revoke().unwrap();
                source.invalidate().unwrap();
            } else {
                let barrier = std::sync::Barrier::new(2);
                std::thread::scope(|s| {
                    s.spawn(|| {
                        match event {
                            0 => policy.revoke().unwrap(),
                            1 => source.invalidate().unwrap(),
                            _ => cancel.cancel().unwrap(),
                        }
                        barrier.wait();
                    });
                    barrier.wait();
                    assert_eq!(
                        prepared
                            .finish_retained(&retention, &retention_charge, &mut owned)
                            .unwrap(),
                        HistoryFixtureDisposition::Refused
                    );
                });
            }
            // Both outcomes keep the original counted retention until its
            // distinct one-shot postterminal release is settled.
            let mut permit = retention.postterminal_release(&owned).unwrap();
            permit.validate_charge(&retention_charge, &owned).unwrap();
            permit
                .finish_local(retention_charge.finish_local().unwrap(), &mut owned)
                .unwrap();
            reg.settle(owned).unwrap();
        }
        // Two exact ordered point roles under the same actual adopted Core
        // instance use one original final gate. This is diagnostic custody
        // only; a real typed comparison is Query's independent owner.
        use crate::HistoryFixtureComparisonSide;
        let later = HistoryFixturePoint { commit: 5, ..point };
        assert!(db
            .historical_fixture_comparison(later, point, grant(&ledger), grant(&ledger))
            .is_err());
        assert!(db
            .historical_fixture_comparison(
                point,
                HistoryFixturePoint {
                    key: b"other",
                    ..later
                },
                grant(&ledger),
                grant(&ledger)
            )
            .is_err());
        assert!(db
            .historical_fixture_comparison(
                point,
                HistoryFixturePoint {
                    extent_digest: [6; 32],
                    ..later
                },
                grant(&ledger),
                grant(&ledger)
            )
            .is_err());
        let mut stale_disclosure = None;
        for event in 0..8 {
            let (pair, (left, mut lg), (right, mut rg)) = db
                .historical_fixture_comparison(point, later, grant(&ledger), grant(&ledger))
                .unwrap();
            let disclosure = if event >= 4 {
                let slot = pair.disclosure_slot().unwrap();
                assert!(pair.disclosure_slot().is_err());
                Some(slot)
            } else {
                None
            };
            let (lp, ls) = left.slots().unwrap();
            let (rp, rs) = right.slots().unwrap();
            let la = left.attempt(&lg).unwrap();
            let ra = right.attempt(&rg).unwrap();
            if let Some(slot) = &disclosure {
                slot.validate_current().unwrap();
                assert!(slot.matches_attempts(&la, &ra));
                assert!(!slot.matches_attempts(&ra, &la));
                if let Some(old) = &stale_disclosure {
                    let old: &crate::HistoryFixtureComparisonSlot<'_, '_> = old;
                    assert!(!old.matches_attempts(&la, &ra));
                    assert!(old.validate_current().is_err());
                }
            } else {
                assert!(pair.disclosure_slot().is_err());
            }
            assert!(!la.matches_source_slot(&rs));
            assert!(!ra.matches_policy_slot(&lp));
            let (lv, lvc) = ls.begin_provider_work(&la, &mut lg).unwrap();
            let (rv, rvc) = rs.begin_provider_work(&ra, &mut rg).unwrap();
            let (lr, lrc) = ls.begin_retention_work(&la, &mut lg).unwrap();
            let (rr, rrc) = rs.begin_retention_work(&ra, &mut rg).unwrap();
            let ll = ls.begin_local_work(&la, &lg).unwrap();
            let rl = rs.begin_local_work(&ra, &rg).unwrap();
            ll.finish_local(&mut lg).unwrap();
            rl.finish_local(&mut rg).unwrap();
            lv.finish_local(lvc.finish_local().unwrap(), &mut lg)
                .unwrap();
            rv.finish_local(rvc.finish_local().unwrap(), &mut rg)
                .unwrap();
            let cancel = ra.cancellation();
            let mut lc = lg.try_retained_vector::<u8>(1).unwrap();
            lc.try_push(1).unwrap();
            let mut rc = rg.try_retained_vector::<u8>(1).unwrap();
            rc.try_push(2).unwrap();
            let left_prepared = la.prepare_diagnostic(lc, &lg).unwrap();
            let right_prepared = ra.prepare_diagnostic(rc, &rg).unwrap();
            lp.recheck_prepared(&left_prepared, &lg).unwrap();
            rp.recheck_prepared(&right_prepared, &rg).unwrap();
            ls.recheck_prepared(&left_prepared, &lg).unwrap();
            rs.recheck_prepared(&right_prepared, &rg).unwrap();
            if let Some(slot) = &disclosure {
                slot.recheck_prepared_pair(&left_prepared, &right_prepared, &lg, &rg)
                    .unwrap();
                assert!(slot
                    .recheck_prepared_pair(&left_prepared, &right_prepared, &rg, &lg)
                    .is_err());
            }
            let lside = HistoryFixtureComparisonSide::new(left_prepared, &lr, &lrc, &mut lg);
            let rside = HistoryFixtureComparisonSide::new(right_prepared, &rr, &rrc, &mut rg);
            if let Some(slot) = &disclosure {
                if event == 7 {
                    let terminal = pair.finish_disclosure(lside, rside, slot).unwrap();
                    assert!(terminal.matches(slot));
                    assert!(!terminal.matches(stale_disclosure.as_ref().unwrap()));
                    slot.revoke().unwrap();
                    assert!(terminal.matches(slot)); // transfer-first terminal provenance
                    assert!(slot.validate_current().is_err());
                } else {
                    match event {
                        4 => slot.revoke().unwrap(),
                        5 => cancel.cancel().unwrap(),
                        _ => ls.invalidate().unwrap(),
                    }
                    assert!(pair.finish_disclosure(lside, rside, slot).is_err());
                }
            } else if event == 3 {
                assert_eq!(
                    pair.finish(lside, rside).unwrap(),
                    HistoryFixtureDisposition::TransferredDiagnostic
                );
                rp.revoke().unwrap();
                ls.invalidate().unwrap();
            } else {
                let barrier = std::sync::Barrier::new(2);
                std::thread::scope(|s| {
                    s.spawn(|| {
                        match event {
                            0 => rp.revoke().unwrap(),
                            1 => ls.invalidate().unwrap(),
                            _ => cancel.cancel().unwrap(),
                        }
                        barrier.wait();
                    });
                    barrier.wait();
                    assert_eq!(
                        pair.finish(lside, rside).unwrap(),
                        HistoryFixtureDisposition::Refused
                    );
                });
            }
            let mut lpermit = lr.postterminal_release(&lg).unwrap();
            let mut rpermit = rr.postterminal_release(&rg).unwrap();
            lpermit.validate_charge(&lrc, &lg).unwrap();
            rpermit.validate_charge(&rrc, &rg).unwrap();
            lpermit
                .finish_local(lrc.finish_local().unwrap(), &mut lg)
                .unwrap();
            rpermit
                .finish_local(rrc.finish_local().unwrap(), &mut rg)
                .unwrap();
            left.settle(lg).unwrap();
            right.settle(rg).unwrap();
            if disclosure.is_some() {
                stale_disclosure = disclosure;
            }
        }
        // Explicitly known paired refusal when one original source denied
        // before preparation. Both independent retained obligations still
        // require terminal release; no comparison result is produced.
        use crate::HistoryFixtureComparisonRefusalSide;
        {
            let (pair, (left, mut lg), (right, mut rg)) = db
                .historical_fixture_comparison(point, later, grant(&ledger), grant(&ledger))
                .unwrap();
            let (_lp, ls) = left.slots().unwrap();
            let (rp, rs) = right.slots().unwrap();
            let la = left.attempt(&lg).unwrap();
            let ra = right.attempt(&rg).unwrap();
            let (lv, lvc) = ls.begin_provider_work(&la, &mut lg).unwrap();
            let (rv, rvc) = rs.begin_provider_work(&ra, &mut rg).unwrap();
            let (lr, lrc) = ls.begin_retention_work(&la, &mut lg).unwrap();
            let (rr, rrc) = rs.begin_retention_work(&ra, &mut rg).unwrap();
            ls.begin_local_work(&la, &lg)
                .unwrap()
                .finish_local(&mut lg)
                .unwrap();
            rs.begin_local_work(&ra, &rg)
                .unwrap()
                .finish_local(&mut rg)
                .unwrap();
            lv.finish_local(lvc.finish_local().unwrap(), &mut lg)
                .unwrap();
            rv.finish_local(rvc.finish_local().unwrap(), &mut rg)
                .unwrap();
            let mut lc = lg.try_retained_vector::<u8>(1).unwrap();
            lc.try_push(1).unwrap();
            let mut rc = rg.try_retained_vector::<u8>(1).unwrap();
            rc.try_push(2).unwrap();
            let lp = la.prepare_diagnostic(lc, &lg).unwrap();
            rp.revoke().unwrap();
            assert!(ra.prepare_diagnostic(rc, &rg).is_err());
            assert_eq!(
                pair.refuse_known(
                    HistoryFixtureComparisonRefusalSide::prepared(
                        HistoryFixtureComparisonSide::new(lp, &lr, &lrc, &mut lg)
                    ),
                    HistoryFixtureComparisonRefusalSide::unprepared(
                        &right,
                        Some((&rr, &rrc)),
                        &mut rg
                    ),
                )
                .unwrap(),
                HistoryFixtureDisposition::Refused
            );
            let mut lpermit = lr.postterminal_release(&lg).unwrap();
            let mut rpermit = rr.postterminal_release(&rg).unwrap();
            lpermit.validate_charge(&lrc, &lg).unwrap();
            rpermit.validate_charge(&rrc, &rg).unwrap();
            lpermit
                .finish_local(lrc.finish_local().unwrap(), &mut lg)
                .unwrap();
            rpermit
                .finish_local(rrc.finish_local().unwrap(), &mut rg)
                .unwrap();
            left.settle(lg).unwrap();
            right.settle(rg).unwrap();
        }
        // Pair refusal before either owner starts is also known.
        {
            let (pair, (left, mut lg), (right, mut rg)) = db
                .historical_fixture_comparison(point, later, grant(&ledger), grant(&ledger))
                .unwrap();
            assert_eq!(
                pair.refuse_known(
                    HistoryFixtureComparisonRefusalSide::unprepared(&left, None, &mut lg),
                    HistoryFixtureComparisonRefusalSide::unprepared(&right, None, &mut rg),
                )
                .unwrap(),
                HistoryFixtureDisposition::Refused
            );
            left.settle(lg).unwrap();
            right.settle(rg).unwrap();
        }
        // Same raw point labels on two original DB instances are not the same
        // counted fixture registration.
        {
            let (reg, owned) = db
                .historical_fixture_registration(point, grant(&ledger))
                .unwrap();
            let (foreign_reg, foreign_owned) = other
                .historical_fixture_registration(point, grant(&ledger))
                .unwrap();
            let (policy, source) = reg.slots().unwrap();
            let (foreign_policy, foreign_source) = foreign_reg.slots().unwrap();
            assert!(reg.attempt(&foreign_owned).is_err());
            let attempt = reg.attempt(&owned).unwrap();
            assert!(!attempt.matches_policy_slot(&foreign_policy));
            assert!(!attempt.matches_source_slot(&foreign_source));
            assert!(attempt.matches_policy_slot(&policy));
            assert!(attempt.matches_source_slot(&source));
            let foreign_attempt = foreign_reg.attempt(&foreign_owned).unwrap();
            assert!(source
                .begin_local_work(&foreign_attempt, &foreign_owned)
                .is_err());
            assert!(source.begin_local_work(&attempt, &foreign_owned).is_err());
            assert!(foreign_source.begin_local_work(&attempt, &owned).is_err());
            // Foreign slot cannot bless another original staged candidate.
            let mut owned = owned;
            let mut candidate = owned.try_retained_vector::<u8>(1).unwrap();
            candidate.try_push(9).unwrap();
            let prepared = attempt.prepare_diagnostic(candidate, &owned).unwrap();
            assert!(foreign_source.recheck_prepared(&prepared, &owned).is_err());
            assert!(foreign_policy.recheck_prepared(&prepared, &owned).is_err());
            assert!(source.recheck_prepared(&prepared, &foreign_owned).is_err());
            source.recheck_prepared(&prepared, &owned).unwrap();
            assert_eq!(
                prepared.finish(&mut owned).unwrap(),
                HistoryFixtureDisposition::TransferredDiagnostic
            );
            reg.settle(owned).unwrap();
            foreign_reg.settle(foreign_owned).unwrap();
        }
        // Actual existing Core close shares the exact final transfer gate:
        // the counted fixture child keeps the original lease alive.
        let (reg, mut owned) = db
            .historical_fixture_registration(point, grant(&ledger))
            .unwrap();
        let (_policy, source) = reg.slots().unwrap();
        let attempt = reg.attempt(&owned).unwrap();
        let (provider, provider_charge) = source.begin_provider_work(&attempt, &mut owned).unwrap();
        let (retention, retention_charge) =
            source.begin_retention_work(&attempt, &mut owned).unwrap();
        provider
            .finish_local(provider_charge.finish_local().unwrap(), &mut owned)
            .unwrap();
        let mut candidate = owned.try_retained_vector::<u8>(1).unwrap();
        candidate.try_push(7).unwrap();
        let prepared = attempt.prepare_diagnostic(candidate, &owned).unwrap();
        assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
        assert_eq!(
            prepared
                .finish_retained(&retention, &retention_charge, &mut owned)
                .unwrap(),
            HistoryFixtureDisposition::Refused
        );
        assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
        let mut permit = retention.postterminal_release(&owned).unwrap();
        permit.validate_charge(&retention_charge, &owned).unwrap();
        permit
            .finish_local(retention_charge.finish_local().unwrap(), &mut owned)
            .unwrap();
        reg.settle(owned).unwrap();
        // Preserve exact original inert identity (not an active grant) while
        // closing the original and creating a new non-reusable lease.
        let old_identity = db.identity.project_same_instance();
        assert_eq!(other.close().unwrap(), DrainObservation::Closed);
        // Borrow old identity from independently retained same-root observation
        // by projecting its actual coordinates onto the original host view.
        let old = DurableIdentity::new(
            old_identity.instance().project_for_host(&view).unwrap(),
            old_identity.store_id(),
            old_identity.provider(),
            old_identity.generation(),
        );
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        assert!(probe(&db, &old, &view, &mut g).is_err());
        let mut next_g = grant(&ledger);
        let ctx =
            DurableOpenContext::validate(authority.view().unwrap(), request, &mut next_g).unwrap();
        let lease = binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        let next = open_durable(ctx, lease, next_g).unwrap();
        assert_ne!(next.identity.incarnation(), old.incarnation());
        assert!(probe(&next, &old, &view, &mut g).is_err());
        probe(&next, next.identity(), &view, &mut g).unwrap();
        // Real durable owner close competes with a paired staged result.
        // Both retention obligations must drain before the original lease.
        {
            let (pair, (left, mut lg), (right, mut rg)) = next
                .historical_fixture_comparison(point, later, grant(&ledger), grant(&ledger))
                .unwrap();
            let slot = pair.disclosure_slot().unwrap();
            let (_lp, ls) = left.slots().unwrap();
            let (_rp, rs) = right.slots().unwrap();
            let la = left.attempt(&lg).unwrap();
            let ra = right.attempt(&rg).unwrap();
            let (lv, lvc) = ls.begin_provider_work(&la, &mut lg).unwrap();
            let (rv, rvc) = rs.begin_provider_work(&ra, &mut rg).unwrap();
            let (lr, lrc) = ls.begin_retention_work(&la, &mut lg).unwrap();
            let (rr, rrc) = rs.begin_retention_work(&ra, &mut rg).unwrap();
            ls.begin_local_work(&la, &lg)
                .unwrap()
                .finish_local(&mut lg)
                .unwrap();
            rs.begin_local_work(&ra, &rg)
                .unwrap()
                .finish_local(&mut rg)
                .unwrap();
            lv.finish_local(lvc.finish_local().unwrap(), &mut lg)
                .unwrap();
            rv.finish_local(rvc.finish_local().unwrap(), &mut rg)
                .unwrap();
            let mut lc = lg.try_retained_vector::<u8>(1).unwrap();
            lc.try_push(1).unwrap();
            let mut rc = rg.try_retained_vector::<u8>(1).unwrap();
            rc.try_push(2).unwrap();
            let lp = la.prepare_diagnostic(lc, &lg).unwrap();
            let rp = ra.prepare_diagnostic(rc, &rg).unwrap();
            assert_eq!(next.close().unwrap(), DrainObservation::DrainIncomplete);
            assert!(pair
                .finish_disclosure(
                    HistoryFixtureComparisonSide::new(lp, &lr, &lrc, &mut lg),
                    HistoryFixtureComparisonSide::new(rp, &rr, &rrc, &mut rg),
                    &slot
                )
                .is_err());
            let mut lpermit = lr.postterminal_release(&lg).unwrap();
            lpermit.validate_charge(&lrc, &lg).unwrap();
            lpermit
                .finish_local(lrc.finish_local().unwrap(), &mut lg)
                .unwrap();
            left.settle(lg).unwrap();
            assert_eq!(next.close().unwrap(), DrainObservation::DrainIncomplete);
            let mut rpermit = rr.postterminal_release(&rg).unwrap();
            rpermit.validate_charge(&rrc, &rg).unwrap();
            rpermit
                .finish_local(rrc.finish_local().unwrap(), &mut rg)
                .unwrap();
            right.settle(rg).unwrap();
        }
        assert_eq!(next.close().unwrap(), DrainObservation::Closed);
        g.release_checked().unwrap();
        drop(next);
        drop(db);
        drop(other);
        assert_eq!(authority.usage().unwrap().adopted, 0);
        assert_eq!(foreign_authority.usage().unwrap().adopted, 0);
        drop(registry);
        drop(foreign_registry);
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn actual_consuming_durable_sessions_and_exact_original_debt() {
        let foreign_ledger = ResourceLedger::new(budget(10000));
        let ledger = ResourceLedger::new(budget(1_000_000));
        let mut registry = Registry::new(registry_grant(&ledger, 4), 4).unwrap();
        let mut authority = registry.bootstrap().unwrap();
        let owner = Owner {
            initialized: Cell::new(0),
            ready: Cell::new(true),
            drain: Cell::new(true),
            reserve_unresolved: Cell::new(false),
            resolves: Cell::new(0),
            session_fault: Cell::new(0),
            commits: Cell::new(0),
            writer_active: Cell::new(false),
        };
        let d = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
        let local = LocalScope::from_reviewed_label([1; 16]);
        let facts = D1cConformanceEvidence {
            provider_qualification: [4; 32],
            exact_identity: true,
            fenced_writer: true,
            recovery: true,
            durable_barrier: true,
            exact_cleanup: true,
        };
        let record = ReviewedD1cStaticRecord::new(&owner, d, local, facts);
        let approved = authority
            .prepare_d1c_static(&owner, d, local, record)
            .unwrap();
        let binding = authority.bind_approved_static(approved, 0).unwrap();
        let store = StoreId::new([8; 16]).unwrap();
        let scope = DurableScope::new([1; 16], [2; 16], 1).unwrap();
        let request = DurableOpenRequest {
            descriptor: d,
            expected_store: store,
            scope,
            local_scope: local,
            version: DurableVersion::mode3(),
            ceiling: budget(10000),
            child_capacity: 2,
        };
        let original =
            OriginalOperation::new(store, scope, 1, "d1c.write", b"exact", [3; 32]).unwrap();
        let open = || {
            let mut g = grant(&ledger);
            let ctx =
                DurableOpenContext::validate(authority.view().unwrap(), request, &mut g).unwrap();
            let p = binding
                .acquire(
                    ctx.view(),
                    ctx.offer(),
                    Role::LocalDurableEnginePort,
                    local,
                    grant(&ledger),
                )
                .unwrap();
            open_durable(ctx, p, g).unwrap()
        };
        let db = open();
        // Same original read token, distinct monotonic dispatch and positive end.
        let DurableDisposition::Completed(mut r) =
            db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap()
        else {
            panic!("begin read")
        };
        assert!(r.read((), grant(&foreign_ledger)).is_err());
        assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert!(matches!(
            r.read((), grant(&ledger)).unwrap(),
            DurableDisposition::Completed(())
        ));
        assert!(matches!(
            r.read((), grant(&ledger)).unwrap(),
            DurableDisposition::Completed(())
        ));
        r.end().unwrap();
        let foreign = OriginalOperation::new(
            StoreId::new([9; 16]).unwrap(),
            scope,
            1,
            "d1c.write",
            b"exact",
            [3; 32],
        )
        .unwrap();
        assert!(db.begin_write(foreign, grant(&ledger)).is_err());
        let stale_scope = DurableScope::new([1; 16], [2; 16], 2).unwrap();
        let stale =
            OriginalOperation::new(store, stale_scope, 1, "d1c.write", b"exact", [3; 32]).unwrap();
        assert!(db.begin_write(stale, grant(&ledger)).is_err());

        let DurableDisposition::Completed(mut w) =
            db.begin_write(original, grant(&ledger)).unwrap()
        else {
            panic!("begin writer")
        };
        assert!(matches!(
            w.stage((), grant(&ledger)).unwrap(),
            DurableStageDisposition::Staged(1)
        ));
        assert!(matches!(
            w.stage((), grant(&ledger)).unwrap(),
            DurableStageDisposition::Staged(2)
        ));
        assert!(
            matches!(db.begin_write(original,grant(&ledger)).unwrap(),DurableDisposition::Refused(e) if e.code()==ErrorCode::Busy)
        );
        let DurableDisposition::Completed(mut overlapping) =
            db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        assert!(matches!(
            overlapping.read((), grant(&ledger)).unwrap(),
            DurableDisposition::Completed(())
        ));
        assert_eq!(owner.commits.get(), 0);
        assert!(matches!(
            w.commit(grant(&ledger)).unwrap(),
            DurableDisposition::Completed((_, 2))
        ));
        assert!(w.commit(grant(&ledger)).is_err());
        assert!(w.stage((), grant(&ledger)).is_err());
        drop(w);
        assert!(matches!(
            overlapping.read((), grant(&ledger)).unwrap(),
            DurableDisposition::Completed(())
        ));
        overlapping.end().unwrap();
        assert_eq!(owner.commits.get(), 1);
        let DurableDisposition::Completed(mut w) =
            db.begin_write(original, grant(&ledger)).unwrap()
        else {
            panic!("begin writer")
        };
        assert!(matches!(
            w.abort().unwrap(),
            DurableDisposition::Completed(_)
        ));
        assert!(w.abort().is_err());
        drop(w);
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        assert_eq!(authority.usage().unwrap().adopted, 0);

        // Two simultaneous reads: test-only token swap simulates wrong owner
        // token; real caller cannot access token. Refuse and retain exact debt.
        let db = open();
        let DurableDisposition::Completed(mut r1) =
            db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        let DurableDisposition::Completed(mut r2) =
            db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        assert!(db.begin_read(ReadMode::Snapshot, grant(&ledger)).is_err());

        let p1 = db.child_cleanup(r1.child, None);
        let p2 = db.child_cleanup(r2.child, None);
        let drain = DurableChildDrainObservation::from_owner(&p1, true);
        assert!(!drain.matches(&p2));
        core::mem::swap(&mut r1.token, &mut r2.token);
        assert!(matches!(
            r1.read((), grant(&ledger)).unwrap(),
            DurableDisposition::Unresolved
        ));
        assert!(r2.read((), grant(&ledger)).is_err());
        drop(r1);
        drop(r2);
        owner.drain.set(false);
        assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
        assert_eq!(authority.usage().unwrap().adopted, 1);
        owner.drain.set(true);
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);

        // Stale/replayed dispatch observation cannot publish even with same child.
        let mut db = open();
        let DurableDisposition::Completed(mut r) =
            db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        owner.session_fault.set(1);
        assert!(matches!(
            r.read((), grant(&ledger)).unwrap(),
            DurableDisposition::Unresolved
        ));
        drop(r);
        owner.session_fault.set(0);
        assert!(db.read((), grant(&ledger)).is_err());
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);

        // Unknown stage followed by cleanup cannot expose terminal success.
        let db = open();
        let DurableDisposition::Completed(mut w) =
            db.begin_write(original, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        owner.session_fault.set(2);
        assert!(matches!(
            w.stage((), grant(&ledger)).unwrap(),
            DurableStageDisposition::Unresolved
        ));
        assert!(w.commit(grant(&ledger)).is_err());
        assert!(matches!(
            w.abort().unwrap(),
            DurableDisposition::DecidedUnpublished
        ));
        drop(w);
        owner.session_fault.set(0);
        assert_eq!(owner.commits.get(), 1);
        owner.drain.set(false);
        assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
        owner.drain.set(true);
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        let mut db = open();
        assert!(matches!(
            db.resolve(original, grant(&ledger)).unwrap(),
            DurableDisposition::Completed(DurableResolveResult::Unknown)
        ));
        let DurableDisposition::Completed(mut w) =
            db.begin_write(original, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        owner.drain.set(false);
        assert!(matches!(w.abort().unwrap(), DurableDisposition::Unresolved));
        drop(w);
        assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
        owner.drain.set(true);
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        assert_eq!(authority.usage().unwrap().adopted, 0);
        // Actual close admission can run while the exact child is live, and
        // waits for its independently verified cleanup rather than removing it.
        let db = open();
        let DurableDisposition::Completed(mut r) =
            db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
        assert!(r.read((), grant(&ledger)).is_err());
        assert!(db.begin_read(ReadMode::Snapshot, grant(&ledger)).is_err());
        r.end().unwrap();
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        let db = open();
        let DurableDisposition::Completed(mut w) =
            db.begin_write(original, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        assert_eq!(db.close().unwrap(), DrainObservation::DrainIncomplete);
        assert!(w.commit(grant(&ledger)).is_err());
        assert!(matches!(
            w.abort().unwrap(),
            DurableDisposition::DecidedUnpublished
        ));
        drop(w);
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        let db = open();
        let DurableDisposition::Completed(mut w) =
            db.begin_write(original, grant(&ledger)).unwrap()
        else {
            panic!()
        };
        owner.session_fault.set(3);
        assert!(matches!(
            w.commit(grant(&ledger)).unwrap(),
            DurableDisposition::DecidedUnpublished
        ));
        assert!(w.commit(grant(&ledger)).is_err());
        drop(w);
        owner.session_fault.set(0);
        assert_eq!(db.close().unwrap(), DrainObservation::Closed);
        assert_eq!(authority.usage().unwrap().adopted, 0);
    }
}

/// Exact original child cleanup. A root-close permit or another child cannot
/// be substituted. No new effect or operation admission follows.
#[cfg(feature = "d1c-id1")]
pub struct DurableChildCleanupPermit<'p, 'a> {
    identity: DurableIdentity<'p, 'a>,
    scope: crate::context::DurableScope,
    original: Option<OriginalOperation<'p>>,
    gate: &'p Gate<'a>,
    child: ChildId,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> DurableChildCleanupPermit<'p, 'a> {
    pub const fn identity(&self) -> &DurableIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn scope(&self) -> crate::context::DurableScope {
        self.scope
    }
    pub const fn original(&self) -> Option<OriginalOperation<'p>> {
        self.original
    }
    pub const fn sequence(&self) -> u64 {
        self.child.sequence
    }
    pub fn validate_cleanup(&self) -> Result<()> {
        self.gate.validate_cleanup(self.child)
    }
}

/// Exact positive original child drain; cannot attest a different child or
/// upgrade drain into a durable receipt.
#[cfg(feature = "d1c-id1")]
pub struct DurableChildDrainObservation<'p, 'a> {
    permit: &'p DurableChildCleanupPermit<'p, 'a>,
    complete: bool,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> DurableChildDrainObservation<'p, 'a> {
    pub fn from_owner(permit: &'p DurableChildCleanupPermit<'p, 'a>, complete: bool) -> Self {
        Self { permit, complete }
    }
    fn matches(&self, p: &DurableChildCleanupPermit<'_, 'a>) -> bool {
        core::ptr::eq(self.permit, p) && self.permit.child == p.child && self.complete
    }
}

/// Owner's original durable abort observation, independently paired with
/// actual child drain. No terminal result can be derived from drain alone.
#[cfg(feature = "d1c-id1")]
pub struct DurableAbortObservation<'p, 'a, T> {
    drain: DurableChildDrainObservation<'p, 'a>,
    disposition: DurableDisposition<T>,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a, T> DurableAbortObservation<'p, 'a, T> {
    pub fn from_owner(
        permit: &'p DurableChildCleanupPermit<'p, 'a>,
        complete: bool,
        disposition: DurableDisposition<T>,
    ) -> Self {
        Self {
            drain: DurableChildDrainObservation::from_owner(permit, complete),
            disposition,
        }
    }
}

/// Consuming session extension of the existing static D1C owner contract.
/// Existing one-call operations remain owner-qualified one-call semantics;
/// stage here is not a second commit path. Each operation must check the
/// exact parent token, current permit and its fresh dispatch before effects.
#[cfg(feature = "d1c-id1")]
pub trait DurableSessionPort<'a>: DurableEnginePort<'a> {
    type ReadToken;
    type WriteToken;
    type StageResult;
    type CommitResult;
    type AbortResult;
    fn begin_read_session<'p>(
        &self,
        p: &'p DurableAttempt<'p, 'a>,
        i: &Self::InstanceToken,
        mode: ReadMode,
        g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, Self::ReadToken>>;
    fn read_session<'p>(
        &self,
        p: &'p DurableAttempt<'p, 'a>,
        i: &Self::InstanceToken,
        token: &Self::ReadToken,
        request: Self::ReadRequest,
        g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, Self::ReadResult>>;
    fn end_read_session<'p>(
        &self,
        p: &'p DurableChildCleanupPermit<'p, 'a>,
        i: &Self::InstanceToken,
        token: Self::ReadToken,
    ) -> Result<DurableChildDrainObservation<'p, 'a>>;
    fn begin_write_session<'p>(
        &self,
        p: &'p DurableAttempt<'p, 'a>,
        i: &Self::InstanceToken,
        g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, Self::WriteToken>>;
    fn stage_session<'p>(
        &self,
        p: &'p DurableAttempt<'p, 'a>,
        i: &Self::InstanceToken,
        token: &mut Self::WriteToken,
        request: Self::WriteRequest,
        g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, Self::StageResult>>;
    /// Consumed original token: Completed/Refused must attest complete
    /// original child cleanup. The owner retains any unresolved obligations.
    fn commit_session<'p>(
        &self,
        p: &'p DurableAttempt<'p, 'a>,
        i: &Self::InstanceToken,
        token: Self::WriteToken,
        g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'p, 'a, Self::CommitResult>>;
    fn abort_session<'p>(
        &self,
        p: &'p DurableChildCleanupPermit<'p, 'a>,
        i: &Self::InstanceToken,
        token: Self::WriteToken,
    ) -> Result<DurableAbortObservation<'p, 'a, Self::AbortResult>>;
}

#[cfg(feature = "d1c-id1")]
pub enum DurableStageDisposition<T> {
    Staged(T),
    Refused(G1vError),
    Unresolved,
}

/// Core owns the exact counted parent and never exposes the raw read token.
/// Dropping without a verified end marks debt, not automatic success.
/// ```compile_fail
/// fn duplicate<'d,'h,'a,P:samueldb_core::DurableSessionPort<'a>>(t:&samueldb_core::DurableReadTxn<'d,'h,'a,P>) { let _ = t.token; }
/// ```
#[cfg(feature = "d1c-id1")]
#[must_use]
pub struct DurableReadTxn<'d, 'h, 'a, P: DurableSessionPort<'a>> {
    db: &'d DurableDatabase<'h, 'a, P>,
    child: ChildId,
    dispatch_sequence: u64,
    token: Option<P::ReadToken>,
}
/// Core-owned unique writer wrapper. Stage cannot return a terminal receipt.
/// ```compile_fail
/// fn duplicate<'d,'h,'a,P:samueldb_core::DurableSessionPort<'a>>(t:&samueldb_core::DurableWriteTxn<'d,'h,'a,P>) { let _ = t.token; }
/// ```
#[cfg(feature = "d1c-id1")]
#[must_use]
pub struct DurableWriteTxn<'d, 'h, 'a, P: DurableSessionPort<'a>> {
    db: &'d DurableDatabase<'h, 'a, P>,
    child: ChildId,
    original: OriginalOperation<'d>,
    dispatch_sequence: u64,
    token: Option<P::WriteToken>,
}

#[cfg(feature = "d1c-id1")]
impl<'h, 'a, P: DurableSessionPort<'a>> DurableDatabase<'h, 'a, P> {
    fn validate_session_grant(
        &self,
        original: Option<OriginalOperation<'_>>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.gate.ready()?;
        if !self.same_ledger(grant)? || !grant.held().fits(self.context.ceiling) {
            return Err(denied());
        }
        if let Some(o) = original {
            if o.store_id() != self.identity.store_id() || o.scope() != self.context.scope {
                return Err(denied());
            }
            let work = u64::try_from(o.kind().len())
                .map_err(|_| denied())?
                .checked_add(u64::try_from(o.key().len()).map_err(|_| denied())?)
                .ok_or_else(denied)?;
            grant.check_input_bytes(work)?;
            grant.consume_work(work)?;
        }
        self.adapter_live()?;
        Ok(())
    }
    fn new_session(&self, grant: &mut RequestGrant<'a>) -> Result<ChildId> {
        let child = self.gate.reserve_child(grant)?;
        if let Err(e) = self.gate.activate(child) {
            self.gate.finish_child(child)?;
            return Err(e);
        }
        Ok(child)
    }
    fn child_cleanup<'d>(
        &'d self,
        child: ChildId,
        original: Option<OriginalOperation<'d>>,
    ) -> DurableChildCleanupPermit<'d, 'a> {
        DurableChildCleanupPermit {
            identity: self.identity.project_same_instance(),
            scope: self.context.scope,
            original,
            gate: &self.gate,
            child,
        }
    }
    fn session_dispatch<T>(
        &self,
        child: ChildId,
        sequence: u64,
        phase: DurablePhase,
        original: Option<OriginalOperation<'_>>,
        grant: RequestGrant<'a>,
        dispatch: impl for<'p> FnOnce(
            &'p DurableAttempt<'p, 'a>,
            &P,
            &P::InstanceToken,
            RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, T>>,
    ) -> Result<DurableDisposition<T>> {
        // All predispatch refusals leave child/token intact. The caller decides
        // whether it owns a still-unopened begin or an existing live session.
        self.gate.validate_operation(child)?;
        let adapter = self.adapter_live()?;
        let mut grant = grant;
        let (owned, lineage) = grant.split_attempt(grant.held())?;
        grant.release_checked()?;
        let live = || self.adapter_live().map(|_| ());
        let permit = DurableAttempt {
            identity: self.identity.project_same_instance(),
            scope: self.context.scope,
            original,
            phase,
            dispatch_sequence: sequence,
            gate: &self.gate,
            child,
            lineage,
            live: &live,
        };
        permit.validate_current()?;
        let result = dispatch(&permit, adapter, &self.instance, owned);
        match result {
            Ok(o)
                if core::ptr::eq(o.identity, permit.identity())
                    && o.sequence == child.sequence
                    && o.dispatch_sequence == sequence
                    && o.phase == phase =>
            {
                match o.disposition {
                    DurableDisposition::Completed(v) => {
                        if permit.validate_current().is_err() {
                            drop(v);
                            self.gate.unresolved(child);
                            return Ok(if phase == DurablePhase::Commit {
                                DurableDisposition::DecidedUnpublished
                            } else {
                                DurableDisposition::Unresolved
                            });
                        }
                        Ok(DurableDisposition::Completed(v))
                    }
                    DurableDisposition::Refused(e)
                        if e.disposition() == EffectDisposition::NoNewPublication
                            && e.retry_advice() == samueldb_error::RetryAdvice::Never
                            && permit.validate_current().is_ok() =>
                    {
                        Ok(DurableDisposition::Refused(e))
                    }
                    DurableDisposition::DecidedUnpublished => {
                        self.gate.unresolved(child);
                        Ok(if phase == DurablePhase::Commit {
                            DurableDisposition::DecidedUnpublished
                        } else {
                            DurableDisposition::Unresolved
                        })
                    }
                    _ => {
                        self.gate.unresolved(child);
                        Ok(DurableDisposition::Unresolved)
                    }
                }
            }
            _ => {
                self.gate.unresolved(child);
                Ok(DurableDisposition::Unresolved)
            }
        }
    }
    pub fn begin_read(
        &self,
        mode: ReadMode,
        mut grant: RequestGrant<'a>,
    ) -> Result<DurableDisposition<DurableReadTxn<'_, 'h, 'a, P>>> {
        self.validate_session_grant(None, &mut grant)?;
        let child = self.new_session(&mut grant)?;
        match self.session_dispatch(
            child,
            1,
            DurablePhase::BeginRead,
            None,
            grant,
            |p, a, i, g| a.begin_read_session(p, i, mode, g),
        ) {
            Ok(DurableDisposition::Completed(token)) => {
                Ok(DurableDisposition::Completed(DurableReadTxn {
                    db: self,
                    child,
                    dispatch_sequence: 1,
                    token: Some(token),
                }))
            }
            Ok(DurableDisposition::Refused(e)) => {
                self.gate.finish_child(child)?;
                Ok(DurableDisposition::Refused(e))
            }
            Ok(DurableDisposition::Unresolved | DurableDisposition::DecidedUnpublished) => {
                Ok(DurableDisposition::Unresolved)
            }
            Err(e) => {
                self.gate.finish_child(child)?;
                Err(e)
            }
        }
    }
    pub fn begin_write<'d>(
        &'d self,
        original: OriginalOperation<'d>,
        mut grant: RequestGrant<'a>,
    ) -> Result<DurableDisposition<DurableWriteTxn<'d, 'h, 'a, P>>> {
        self.validate_session_grant(Some(original), &mut grant)?;
        let child = self.new_session(&mut grant)?;
        match self.session_dispatch(
            child,
            1,
            DurablePhase::BeginWrite,
            Some(original),
            grant,
            |p, a, i, g| a.begin_write_session(p, i, g),
        ) {
            Ok(DurableDisposition::Completed(token)) => {
                Ok(DurableDisposition::Completed(DurableWriteTxn {
                    db: self,
                    child,
                    original,
                    dispatch_sequence: 1,
                    token: Some(token),
                }))
            }
            Ok(DurableDisposition::Refused(e)) => {
                self.gate.finish_child(child)?;
                Ok(DurableDisposition::Refused(e))
            }
            Ok(DurableDisposition::Unresolved | DurableDisposition::DecidedUnpublished) => {
                Ok(DurableDisposition::Unresolved)
            }
            Err(e) => {
                self.gate.finish_child(child)?;
                Err(e)
            }
        }
    }
}

#[cfg(feature = "d1c-id1")]
impl<'a, P: DurableSessionPort<'a>> DurableReadTxn<'_, '_, 'a, P> {
    pub fn read(
        &mut self,
        request: P::ReadRequest,
        mut grant: RequestGrant<'a>,
    ) -> Result<DurableDisposition<P::ReadResult>> {
        let token = self.token.as_ref().ok_or_else(denied)?;
        self.db.validate_session_grant(None, &mut grant)?;
        let next = self.dispatch_sequence.checked_add(1).ok_or_else(denied)?;
        self.dispatch_sequence = next;
        self.db.session_dispatch(
            self.child,
            next,
            DurablePhase::Read,
            None,
            grant,
            |p, a, i, g| a.read_session(p, i, token, request, g),
        )
    }
    pub fn end(mut self) -> Result<()> {
        let token = self.token.take().ok_or_else(denied)?;
        let p = self.db.child_cleanup(self.child, None);
        let result = (|| {
            p.validate_cleanup()?;
            let a = self.db.adapter_cleanup()?;
            let result = a.end_read_session(&p, &self.db.instance, token)?;
            if !result.matches(&p) {
                return Err(unavailable());
            }
            self.db.gate.finish_child(self.child)
        })();
        if result.is_err() {
            self.db.gate.unresolved(self.child);
        }
        result
    }
}
#[cfg(feature = "d1c-id1")]
impl<'a, P: DurableSessionPort<'a>> Drop for DurableReadTxn<'_, '_, 'a, P> {
    fn drop(&mut self) {
        if self.token.is_some() {
            self.db.gate.unresolved(self.child);
        }
    }
}

#[cfg(feature = "d1c-id1")]
impl<'a, P: DurableSessionPort<'a>> DurableWriteTxn<'_, '_, 'a, P> {
    pub fn stage(
        &mut self,
        request: P::WriteRequest,
        mut grant: RequestGrant<'a>,
    ) -> Result<DurableStageDisposition<P::StageResult>> {
        let token = self.token.as_mut().ok_or_else(denied)?;
        self.db
            .validate_session_grant(Some(self.original), &mut grant)?;
        let next = self.dispatch_sequence.checked_add(1).ok_or_else(denied)?;
        self.dispatch_sequence = next;
        let result = self.db.session_dispatch(
            self.child,
            next,
            DurablePhase::Stage,
            Some(self.original),
            grant,
            |p, a, i, g| a.stage_session(p, i, token, request, g),
        )?;
        Ok(match result {
            DurableDisposition::Completed(v) => DurableStageDisposition::Staged(v),
            DurableDisposition::Refused(e) => DurableStageDisposition::Refused(e),
            _ => DurableStageDisposition::Unresolved,
        })
    }
    /// Terminalizes the original token only after all predispatch checks pass.
    /// If preflight refuses, it is still available for explicit abort.
    pub fn commit(
        &mut self,
        mut grant: RequestGrant<'a>,
    ) -> Result<DurableDisposition<P::CommitResult>> {
        if self.token.is_none() {
            return Err(denied());
        }
        self.db
            .validate_session_grant(Some(self.original), &mut grant)?;
        let next = self.dispatch_sequence.checked_add(1).ok_or_else(denied)?;
        self.dispatch_sequence = next;
        let token = &mut self.token;
        let result = self.db.session_dispatch(
            self.child,
            next,
            DurablePhase::Commit,
            Some(self.original),
            grant,
            |p, a, i, g| a.commit_session(p, i, token.take().ok_or_else(denied)?, g),
        )?;
        if matches!(
            &result,
            DurableDisposition::Completed(_) | DurableDisposition::Refused(_)
        ) && self.db.gate.finish_durable_current(self.child).is_err()
        {
            self.db.gate.unresolved(self.child);
            return Ok(if matches!(result, DurableDisposition::Completed(_)) {
                DurableDisposition::DecidedUnpublished
            } else {
                DurableDisposition::Unresolved
            });
        }
        Ok(result)
    }
    /// Explicit original owner abort is separate from drain, including after
    /// new admission is fenced. Only completed original-owner disposition
    /// with exact child drain can leave this boundary.
    pub fn abort(&mut self) -> Result<DurableDisposition<P::AbortResult>> {
        let token = self.token.take().ok_or_else(denied)?;
        let p = self.db.child_cleanup(self.child, Some(self.original));
        let result = (|| {
            p.validate_cleanup()?;
            let a = self.db.adapter_cleanup()?;
            let o = a.abort_session(&p, &self.db.instance, token)?;
            if !o.drain.matches(&p) {
                return Err(unavailable());
            }
            // Cleanup permission is not release permission. If the original
            // serving lease/scope is no longer current, keep the exact debt
            // for a separately authorized later Resolve instead of exposing
            // a durable terminal result through this cleanup route.
            if self.db.gate.ready().is_err() || self.db.adapter_live().is_err() {
                self.db.gate.unresolved(self.child);
                return Ok(match o.disposition {
                    DurableDisposition::Completed(_) | DurableDisposition::DecidedUnpublished => {
                        DurableDisposition::DecidedUnpublished
                    }
                    _ => DurableDisposition::Unresolved,
                });
            }
            match o.disposition {
                DurableDisposition::Completed(v) => {
                    if self.db.gate.finish_durable_current(self.child).is_err() {
                        self.db.gate.unresolved(self.child);
                        return Ok(DurableDisposition::DecidedUnpublished);
                    }
                    Ok(DurableDisposition::Completed(v))
                }
                DurableDisposition::Refused(e)
                    if e.disposition() == EffectDisposition::NoNewPublication
                        && e.retry_advice() == samueldb_error::RetryAdvice::Never =>
                {
                    self.db.gate.finish_durable_current(self.child)?;
                    Ok(DurableDisposition::Refused(e))
                }
                DurableDisposition::DecidedUnpublished => {
                    self.db.gate.unresolved(self.child);
                    Ok(DurableDisposition::DecidedUnpublished)
                }
                _ => {
                    self.db.gate.unresolved(self.child);
                    Ok(DurableDisposition::Unresolved)
                }
            }
        })();
        match result {
            Ok(o) => Ok(o),
            Err(_) => {
                self.db.gate.unresolved(self.child);
                Ok(DurableDisposition::Unresolved)
            }
        }
    }
}
#[cfg(feature = "d1c-id1")]
impl<'a, P: DurableSessionPort<'a>> Drop for DurableWriteTxn<'_, '_, 'a, P> {
    fn drop(&mut self) {
        if self.token.is_some() {
            self.db.gate.unresolved(self.child);
        }
    }
}
