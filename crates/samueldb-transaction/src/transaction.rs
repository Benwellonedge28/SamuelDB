//! Concrete reusable G1-V typed EnginePort over an independently selected
//! physical provider. No native/durable fallback, no public raw provider API.
#[cfg(feature = "g1-v")]
use crate::{
    commit::{CommitInputs, CommittedVolatile},
    manager::{AdapterBudget, Live, Manager, State},
    rollback::AbortedVolatile,
    state::Stage,
    transaction_id::{TxnCursor, TxnIdentity},
};
#[cfg(feature = "g1-v")]
use samueldb_catalog::{CatalogAllocator, CreateBasis};
#[cfg(feature = "g1-v")]
use samueldb_core::{
    context::{CancelPermit, CleanupPermit, OpenPermit, OperationPermit},
    database_id::{HostRootIdentity, InstanceIdentity},
    CancellationObservation, CloseDeadline, DrainObservation, EnginePort, OpeningObservation,
    ReadMode, SnapshotStamp, ValidatedOpenContext,
};
#[cfg(feature = "g1-v")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "g1-v")]
use samueldb_model::{G1vReadRequest, G1vReadResult, G1vWriteRequest, G1vWriteResult, TypeContext};
#[cfg(feature = "g1-v")]
use samueldb_resource::RequestGrant;
#[cfg(feature = "g1-v")]
use samueldb_security::{Action, LocalPolicy, LocalPrincipal};
#[cfg(feature = "g1-v")]
use samueldb_storage_api::{BoundG1vEncoder, InstalledRootEvidence, VolatileStorePort};

#[cfg(feature = "g1-v")]
pub struct VolatileAdapter<'h, 'a, S: VolatileStorePort<'a>> {
    store: S,
    host: HostRootIdentity<'h, 'a>,
    policy: LocalPolicy<'h>,
    encoder: BoundG1vEncoder<'h>,
    budget: AdapterBudget,
    manager: Manager<'h, 'a>,
}
/// Provider token is never publicly extractable.
#[cfg(feature = "g1-v")]
pub struct InstanceToken<'h, 'a, S: VolatileStorePort<'a>> {
    identity: InstanceIdentity<'h, 'a>,
    inner: S::Instance,
}
#[cfg(feature = "g1-v")]
pub struct ReaderToken<'h, 'a, S: VolatileStorePort<'a>> {
    identity: TxnIdentity<'h, 'a>,
    stamp: SnapshotStamp,
    pin: S::ReadPin,
}
#[cfg(feature = "g1-v")]
pub struct WriterToken<'h, 'a, S: VolatileStorePort<'a>> {
    identity: TxnIdentity<'h, 'a>,
    stamp: SnapshotStamp,
    writer: S::Writer,
    stage: Stage<'h, 'a>,
    terminal: bool,
}
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>> VolatileAdapter<'h, 'a, S> {
    pub const fn new(
        store: S,
        host: HostRootIdentity<'h, 'a>,
        policy: LocalPolicy<'h>,
        encoder: BoundG1vEncoder<'h>,
        budget: AdapterBudget,
    ) -> Self {
        Self {
            store,
            host,
            policy,
            encoder,
            budget,
            manager: Manager::new(),
        }
    }
    fn initialization_candidate(
        &self,
        p: &OpenPermit<'_, 'a>,
        ctx: &ValidatedOpenContext<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Live<'h, 'a>> {
        crate::durability::require_volatile(ctx.capabilities().effective())?;
        let identity = p.identity().project_to_host(&self.host)?;
        let principal = LocalPrincipal::bind_open_for_host(p, ctx, &self.host, self.policy, g)?;
        let context = TypeContext::from_effective(ctx.capabilities().effective())?;
        let (allocator, root) = CatalogAllocator::open_for_host(p, &identity, context, g)?;
        let mut catalogs = g.try_retained_vector(self.budget.catalog_capacity)?;
        catalogs
            .try_push_owned(root)
            .map_err(|_| crate::exhausted())?;
        Ok(Live {
            identity,
            fenced: false,
            principal,
            allocator,
            catalogs,
        })
    }
    fn verify_stamp(&self, p: &OperationPermit<'_, 'a>, stamp: SnapshotStamp) -> Result<()> {
        if stamp.database_id() != p.identity().database_id()
            || stamp.scope_revision() != p.local().scope_revision()
        {
            return Err(crate::unavailable());
        }
        Ok(())
    }
    fn authorize_begin(
        &self,
        p: &OperationPermit<'_, 'a>,
        i: &InstanceToken<'h, 'a, S>,
        action: Action,
    ) -> Result<TxnIdentity<'h, 'a>> {
        if !i.identity.same_instance(p.identity()) {
            return Err(crate::denied());
        }
        let s = self.manager.read()?;
        let l = s.live()?;
        l.require_live()?;
        if !l.identity.same_instance(p.identity()) {
            return Err(crate::denied());
        }
        l.principal
            .authorize_namespace(p, action)?
            .check_namespace(action)?;
        TxnIdentity::admit(p, &self.host)
    }
    fn verify_cleanup(
        &self,
        p: &CleanupPermit<'_, 'a>,
        i: &InstanceToken<'h, 'a, S>,
    ) -> Result<()> {
        if !i.identity.same_instance(p.identity()) {
            return Err(crate::denied());
        }
        let s = self.manager.read()?;
        let l = s.live()?;
        if !l.principal.matches_cleanup(p) {
            return Err(crate::denied());
        }
        Ok(())
    }
    fn create(
        &self,
        p: &OperationPermit<'_, 'a>,
        w: &mut WriterToken<'h, 'a, S>,
        spec: samueldb_model::OwnedCreationSpec<'a>,
        expected_epoch: u64,
        action: Action,
        g: &mut RequestGrant<'a>,
    ) -> Result<G1vWriteResult<'h, 'a, TxnCursor<'h, 'a>>> {
        // Scope/operation authority first; then validate the exact provider
        // writer and its original lifetime before any catalog allocation.
        // Never call the provider while holding the metadata guard.
        {
            let s = self.manager.read()?;
            let l = s.live()?;
            l.require_live()?;
            l.principal
                .authorize_namespace(p, action)?
                .check_namespace(action)?;
        }
        self.store.writer_base_pin(p, &w.writer)?;
        let prepared = {
            let mut s = self.manager.write()?;
            let l = s.live_mut()?;
            l.require_live()?;
            l.principal
                .authorize_namespace(p, action)?
                .check_namespace(action)?;
            if !matches!(
                (action, spec.kind()),
                (Action::CreateKV, samueldb_model::ModelKind::Kv)
                    | (Action::CreateRelation, samueldb_model::ModelKind::Relation)
            ) {
                return Err(crate::invalid());
            }
            if !w.stage.can_create() {
                return Err(G1vError::refusal(
                    ErrorCode::Constraint,
                    OperationPhase::Validation,
                ));
            }
            let index = l.catalog_index(w.stamp, g)?;
            let root = l
                .catalogs
                .as_slice()
                .get(index)
                .ok_or_else(crate::unavailable)?;
            let basis = CreateBasis {
                expected_epoch,
                current_frontier: w.stamp.frontier(),
                stage_empty: true,
            };
            spec.with_borrowed(g, |spec, g| {
                l.allocator.prepare_create(root, p, basis, spec, g)
            })?
        };
        // Metadata preparation can consume time. Recheck real provider
        // lifetime and original identity before acknowledging the stage.
        // Failed private preparation retains burned identities by contract,
        // but releases its own charged descriptor before returning refusal.
        if let Err(e) = self
            .store
            .writer_base_pin(p, &w.writer)
            .and_then(|_| p.validate_current())
        {
            prepared
                .release_checked()
                .map_err(|_| crate::unavailable())?;
            return Err(e);
        }
        let staged = w.stage.stage_create(prepared)?;
        Ok(G1vWriteResult::Staged(staged))
    }
}
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>> EnginePort<'a> for VolatileAdapter<'h, 'a, S> {
    type ReadRequest = G1vReadRequest<'h, 'a, TxnCursor<'h, 'a>>;
    type ReadResult = G1vReadResult<'h, 'a, TxnCursor<'h, 'a>>;
    type WriteRequest = G1vWriteRequest<'h, 'a, TxnCursor<'h, 'a>>;
    type WriteResult = G1vWriteResult<'h, 'a, TxnCursor<'h, 'a>>;
    type InstanceToken = InstanceToken<'h, 'a, S>;
    type ReadToken = ReaderToken<'h, 'a, S>;
    type WriteToken = WriterToken<'h, 'a, S>;
    type VolatileCommit = CommittedVolatile;
    type VolatileAbort = AbortedVolatile;

    fn initialize<'p>(
        &self,
        p: &'p OpenPermit<'p, 'a>,
        ctx: &ValidatedOpenContext<'_, 'a, '_>,
        mut grant: RequestGrant<'a>,
    ) -> Result<(Self::InstanceToken, OpeningObservation<'p, 'a>)> {
        let mut candidate = self.initialization_candidate(p, ctx, &mut grant)?;
        let backing = match grant.split(self.budget.provider_open) {
            Ok(backing) => backing,
            Err(e) => {
                candidate.release_checked()?;
                grant.release_checked()?;
                return Err(e);
            }
        };
        if grant.release_checked().is_err() {
            let _ = candidate.release_checked();
            let _ = backing.release_checked();
            return Err(crate::unavailable());
        }
        let admitted = match self.manager.write() {
            Ok(mut s) if matches!(*s, State::Empty) => {
                *s = State::Initializing;
                Ok(())
            }
            Ok(_) => Err(G1vError::refusal(
                ErrorCode::Busy,
                OperationPhase::Admission,
            )),
            Err(e) => Err(e),
        };
        if let Err(e) = admitted {
            let metadata = candidate.release_checked();
            let backing = backing.release_checked();
            metadata.and(backing).map_err(|_| crate::unavailable())?;
            return Err(e);
        }
        let (inner, observation) = match self.store.initialize(p, backing) {
            Ok(x) => x,
            Err(e) => {
                if let Ok(mut s) = self.manager.write() {
                    *s = State::Fenced;
                }
                candidate.release_checked()?;
                return Err(e);
            }
        };
        let identity = candidate.identity.project_same_instance();
        let mut s = match self.manager.write() {
            Ok(s) => s,
            Err(e) => {
                // Actual provider initialization may already own backing. The
                // original lease and exact private owner charges stay fenced.
                candidate.retain_unresolved();
                return Err(e);
            }
        };
        *s = State::Live(candidate);
        Ok((InstanceToken { identity, inner }, observation))
    }
    fn begin_read(
        &self,
        p: &OperationPermit<'_, 'a>,
        i: &Self::InstanceToken,
        mode: ReadMode,
        mut g: RequestGrant<'a>,
    ) -> Result<Self::ReadToken> {
        let identity = self.authorize_begin(p, i, Action::BeginRead)?;
        if !identity.instance().same_instance(&i.identity) {
            return Err(crate::denied());
        }
        crate::durability::require_snapshot(mode)?;
        let backing = g.split(self.budget.provider_begin)?;
        g.release_checked()?;
        let (pin, stamp) = self.store.pin(p, &i.inner, backing)?;
        if let Err(e) = self.verify_stamp(p, stamp) {
            self.store.release_pin(&p.cleanup_projection(), pin)?;
            return Err(e);
        }
        Ok(ReaderToken {
            identity,
            stamp,
            pin,
        })
    }
    fn begin_write(
        &self,
        p: &OperationPermit<'_, 'a>,
        i: &Self::InstanceToken,
        mut g: RequestGrant<'a>,
    ) -> Result<Self::WriteToken> {
        let identity = self.authorize_begin(p, i, Action::BeginWrite)?;
        let backing = g.split(self.budget.provider_begin)?;
        g.release_checked()?;
        let (writer, stamp) = self.store.admit_writer(p, &i.inner, backing)?;
        if let Err(e) = self.verify_stamp(p, stamp) {
            self.store.release_writer(&p.cleanup_projection(), writer)?;
            return Err(e);
        }
        Ok(WriterToken {
            identity,
            stamp,
            writer,
            stage: Stage::new(),
            terminal: false,
        })
    }
    fn read(
        &self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        req: Self::ReadRequest,
        mut g: RequestGrant<'a>,
    ) -> Result<Self::ReadResult> {
        r.identity.check_operation(p)?;
        let s = self.manager.read()?;
        let l = s.live()?;
        let root = l.catalog(r.stamp, &mut g)?;
        let result = crate::isolation::read(
            &self.store,
            p,
            &l.principal,
            root,
            &r.pin,
            r.stamp,
            &r.identity,
            req,
            self.budget.member_read,
            self.budget.page_limit,
            &mut g,
        );
        drop(s);
        // All authorized outcomes, including catalog-only absence and an
        // empty range, must cross the original live pin's output gate.
        // Do not inspect provider lifetime on a denied/unvalidated request.
        let result = result.and_then(|candidate| {
            self.store.validate_read_pin(p, &r.pin)?;
            p.validate_current()?;
            Ok(candidate)
        });
        // A final refusal drops buffered candidates before settlement. A
        // damaged ledger cannot masquerade as a proved ordinary refusal.
        g.release_checked().map_err(|_| crate::unavailable())?;
        result
    }
    fn write(
        &self,
        p: &OperationPermit<'_, 'a>,
        w: &mut Self::WriteToken,
        req: Self::WriteRequest,
        mut g: RequestGrant<'a>,
    ) -> Result<Self::WriteResult> {
        w.identity.check_operation(p)?;
        if w.terminal {
            return Err(crate::denied());
        }
        match req {
            G1vWriteRequest::CreateKV {
                spec,
                expected_epoch,
            } => self.create(p, w, spec, expected_epoch, Action::CreateKV, &mut g),
            G1vWriteRequest::CreateRelation {
                spec,
                expected_epoch,
            } => self.create(p, w, spec, expected_epoch, Action::CreateRelation, &mut g),
            req => {
                let s = self.manager.read()?;
                let l = s.live()?;
                let root = l.catalog(w.stamp, &mut g)?;
                match req {
                    G1vWriteRequest::Get { .. } | G1vWriteRequest::Scan { .. } => {
                        let result = crate::isolation::writer_read(
                            &self.store,
                            p,
                            &l.principal,
                            root,
                            &w.writer,
                            w.stamp,
                            &w.identity,
                            &w.stage,
                            req,
                            self.budget.member_read,
                            self.budget.page_limit,
                            &mut g,
                        );
                        drop(s);
                        // The exact originating writer/base pin is checked
                        // even when read-your-write needed no member borrow.
                        let result = result.and_then(|candidate| {
                            self.store.writer_base_pin(p, &w.writer)?;
                            p.validate_current()?;
                            Ok(candidate)
                        });
                        g.release_checked().map_err(|_| crate::unavailable())?;
                        result
                    }
                    req => crate::isolation::stage_data(
                        &self.store,
                        p,
                        &l.principal,
                        root,
                        &w.writer,
                        w.stamp,
                        &mut w.stage,
                        req,
                        self.budget.member_read,
                        &mut g,
                    ),
                }
            }
        }
    }
    fn commit(
        &self,
        p: &OperationPermit<'_, 'a>,
        w: &mut Self::WriteToken,
        mut g: RequestGrant<'a>,
    ) -> Result<Self::VolatileCommit> {
        w.identity.check_operation(p)?;
        if w.terminal {
            return Err(crate::denied());
        }
        w.terminal = true;
        let (payload, successor) = {
            let s = self.manager.read()?;
            let l = s.live()?;
            l.principal
                .authorize_namespace(p, Action::CommitWrite)?
                .check_namespace(Action::CommitWrite)?;
            if w.stage.is_empty() {
                return Err(G1vError::refusal(
                    ErrorCode::Constraint,
                    OperationPhase::Validation,
                ));
            }
            let root = l.catalog(w.stamp, &mut g)?;
            let frontier = w
                .stamp
                .frontier()
                .checked_add(1)
                .ok_or_else(crate::exhausted)?;
            let epoch = w
                .stage
                .ddl()
                .map_or(w.stamp.catalog_epoch(), |ddl| ddl.successor_epoch());
            if w.stage.ddl().is_some() && l.catalogs.as_slice().len() == l.catalogs.capacity() {
                return Err(crate::exhausted());
            }
            let successor = SnapshotStamp::from_operation_permit(
                p,
                frontier,
                epoch,
                p.local().scope_revision(),
            );
            let payload = crate::commit::prepare_payload(
                CommitInputs {
                    store: &self.store,
                    permit: p,
                    writer: &w.writer,
                    base: w.stamp,
                    stage: &w.stage,
                    catalog: root,
                    principal: &l.principal,
                    encoder: &self.encoder,
                    member_budget: self.budget.member_read,
                },
                &mut g,
            )?;
            (payload, successor)
        };
        let backing = g.split(self.budget.provider_prepare)?;
        let candidate = if let Some(ddl) = w.stage.take_ddl() {
            let s = self.manager.read()?;
            let l = s.live()?;
            let root = l.catalog(w.stamp, &mut g)?;
            Some(ddl.into_unpublished_root(p, root, w.stamp.frontier())?)
        } else {
            None
        };
        let prepared = match self
            .store
            .prepare(p, &mut w.writer, w.stamp, payload, backing)
        {
            Ok(prepared) => prepared,
            Err(e) => {
                if let Some(candidate) = candidate {
                    candidate.release_checked()?;
                }
                return Err(e);
            }
        };
        // Insert metadata before the physical publication; no reader can select
        // the candidate epoch using an actual provider pin until install.
        if let Some(candidate) = candidate {
            // No allocation or destruction under the metadata write guard.
            let insertion = match self.manager.write() {
                Ok(mut s) => match s.live_mut() {
                    Ok(l) => l.catalogs.try_push_owned(candidate),
                    Err(_) => Err(candidate),
                },
                Err(_) => Err(candidate),
            };
            if let Err(candidate) = insertion {
                let cleanup =
                    self.store
                        .discard_prepared(&p.cleanup_projection(), &w.writer, prepared);
                let metadata = candidate.release_checked();
                cleanup.and(metadata).map_err(|_| crate::unavailable())?;
                return Err(crate::unavailable());
            }
        }
        let installed = match self.store.publish(p, &mut w.writer, prepared) {
            Ok(installed) => installed,
            Err(e) => {
                if successor.catalog_epoch() != w.stamp.catalog_epoch() {
                    let removed = {
                        let mut s = self.manager.write()?;
                        let l = s.live_mut()?;
                        let index = l
                            .catalogs
                            .as_slice()
                            .iter()
                            .position(|r| r.epoch() == successor.catalog_epoch())
                            .ok_or_else(crate::unavailable)?;
                        l.catalogs
                            .swap_remove_owned(index)
                            .ok_or_else(crate::unavailable)?
                    };
                    removed.release_checked()?;
                }
                return Err(e);
            }
        };
        let receipt = crate::commit::CommittedVolatile::from_installed(&installed);
        // No fallible projection after known install. Inconsistent provider evidence
        // or remaining accounting failure fences later work, never rewrites success.
        let account_failed = g.release_checked().is_err();
        let mismatched = installed.stamp() != successor;
        if mismatched || account_failed {
            if let Ok(mut s) = self.manager.write() {
                if let Ok(l) = s.live_mut() {
                    l.fenced = true;
                }
            }
        }
        // Physical install with inconsistent owner evidence is not a qualified
        // logical result. Preserve the candidate and fence rather than abort.
        if mismatched {
            Err(crate::unavailable())
        } else {
            Ok(receipt)
        }
    }
    fn cancel_writer(
        &self,
        p: &CancelPermit<'_, 'a>,
        i: &Self::InstanceToken,
    ) -> Result<CancellationObservation> {
        // Only Core can issue the exact originating child cancellation permit.
        // The immutable host policy was bound to the retained LocalPrincipal
        // during initialization; no new action or payload grant follows.
        if !i.identity.same_instance(p.identity()) || self.policy.context() != p.local() {
            return Err(crate::denied());
        }
        p.validate_current()?;
        {
            let s = self.manager.read()?;
            let l = s.live()?;
            l.require_live()?;
            if !l.identity.same_instance(p.identity()) {
                return Err(crate::denied());
            }
        }
        // No metadata/Core gate is held across the owner call. The actual
        // provider resolves the private writer child and linearizes its
        // cancellation with publish; Transaction does not guess a winner.
        // In particular, PublicationAlreadyWon neither discards a successor
        // nor rewrites an already installed logical volatile receipt.
        self.store.cancel_writer(p, &i.inner)
    }
    fn end_read(&self, p: &CleanupPermit<'_, 'a>, r: Self::ReadToken) -> Result<()> {
        r.identity.check_cleanup(p)?;
        self.store
            .release_pin(p, r.pin)
            .map_err(|_| crate::unavailable())
    }
    fn abort_write(
        &self,
        p: &CleanupPermit<'_, 'a>,
        w: Self::WriteToken,
    ) -> Result<Self::VolatileAbort> {
        w.identity.check_cleanup(p)?;
        if w.terminal {
            return Err(crate::denied());
        }
        let stage = w.stage.release_checked();
        let owner = crate::rollback::abort_unpublished(&self.store, p, w.writer, None);
        match (stage, owner) {
            (Ok(()), Ok(receipt)) => Ok(receipt),
            _ => Err(crate::unavailable()),
        }
    }
    fn drain_write(&self, p: &CleanupPermit<'_, 'a>, w: Self::WriteToken) -> Result<()> {
        w.identity.check_cleanup(p)?;
        // Core can also terminalize a write after cancellation, expiry or a
        // final release fence. Disposal never implies an abort or install.
        let stage = w.stage.release_checked();
        let owner = crate::rollback::release_writer(&self.store, p, w.writer);
        stage.and(owner).map_err(|_| crate::unavailable())
    }
    fn failed_begin_drain(
        &self,
        p: &CleanupPermit<'_, 'a>,
        i: &Self::InstanceToken,
    ) -> Result<DrainObservation> {
        self.verify_cleanup(p, i)?;
        self.store.failed_begin_drain(p, &i.inner)
    }
    fn failed_initialize_drain(&self, p: &CleanupPermit<'_, 'a>) -> Result<DrainObservation> {
        {
            let s = self.manager.read()?;
            if matches!(*s, State::Empty) {
                return Ok(DrainObservation::Closed);
            }
        }
        self.store.failed_initialize_drain(p)
    }
    fn close_admission(
        &self,
        p: &CleanupPermit<'_, 'a>,
        i: &Self::InstanceToken,
        deadline: CloseDeadline,
    ) -> Result<DrainObservation> {
        self.verify_cleanup(p, i)?;
        self.store.close_admission(p, &i.inner, deadline)
    }
    fn retire_instance(
        &self,
        p: &CleanupPermit<'_, 'a>,
        i: &Self::InstanceToken,
        deadline: CloseDeadline,
    ) -> Result<DrainObservation> {
        self.verify_cleanup(p, i)?;
        let result = self.store.retire_instance(p, &i.inner, deadline)?;
        if result != DrainObservation::Closed {
            return Ok(result);
        }
        let live = {
            let mut s = self.manager.write()?;
            match core::mem::replace(&mut *s, State::Retired) {
                State::Live(l) => l,
                _ => return Err(crate::unavailable()),
            }
        };
        live.release_checked()?;
        Ok(DrainObservation::Closed)
    }
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
use samueldb_core::{
    Q0AttemptPermit, Q0Binding, Q0EnginePort, Q0Staged, SyntheticQ0ReleaseObserver,
};
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
use samueldb_model::{ObjectRef, RecordLayout, Value};
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
use samueldb_resource::{ChargedBuffer, Quantities};

/// Complete output tuple retained under one attempt-specific resource lineage.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub type Q0Row<'a> = ChargedBuffer<'a, Vec<Value<'a>>>;

/// Checked destruction of a privately assembled output tuple and every
/// scalar charge it owns; any accounting refusal survives subsequent cleanup.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub fn release_q0_row(mut row: Q0Row<'_>) -> Result<()> {
    let mut state = Ok(());
    while let Some(i) = row.as_slice().len().checked_sub(1) {
        let value = row.swap_remove_owned(i).ok_or_else(crate::unavailable)?;
        state = state.and(value.release_checked());
    }
    state.and(row.release_checked())
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub fn release_q0_rows(mut rows: ChargedBuffer<'_, Vec<Q0Row<'_>>>) -> Result<()> {
    let mut state = Ok(());
    while let Some(i) = rows.as_slice().len().checked_sub(1) {
        let row = rows.swap_remove_owned(i).ok_or_else(crate::unavailable)?;
        state = state.and(release_q0_row(row));
    }
    state.and(rows.release_checked())
}
/// Lending role-restricted row fields, never a full decoded source record.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0ScanRow<'r, 'a> {
    predicate: ChargedBuffer<'a, Vec<&'r Value<'a>>>,
    projection: ChargedBuffer<'a, Vec<&'r Value<'a>>>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'r, 'a> Q0ScanRow<'r, 'a> {
    pub(crate) fn new(
        predicate: ChargedBuffer<'a, Vec<&'r Value<'a>>>,
        projection: ChargedBuffer<'a, Vec<&'r Value<'a>>>,
    ) -> Self {
        Self {
            predicate,
            projection,
        }
    }
    pub fn predicate(&self) -> &[&Value<'a>] {
        self.predicate.as_slice()
    }
    pub fn projection(&self) -> &[&Value<'a>] {
        self.projection.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.predicate
            .release_checked()
            .and(self.projection.release_checked())
    }
}
/// Scanner's only public-to-reviewed-evaluator seam. Transaction retains
/// physical ownership, drain obligation, ordered field roles and original pin.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0Scanner<'a> {
    /// Check original owner attempt at cooperative evaluator boundaries.
    /// Never creates cancellation authority, acquires or disposes a borrow.
    fn checkpoint(&self) -> Result<()>;
    fn row_bound(&self) -> u64;
    fn next(&mut self, g: &mut RequestGrant<'a>) -> Result<Option<Q0ScanRow<'_, 'a>>>;
}

/// Role-separated ORDER1 row lending; the rank loan is never an output
/// projection right. No source row, cursor or provider handle is exposed.
/// ```compile_fail
/// use samueldb_transaction::Q0OrderScanRow;
/// let forged = Q0OrderScanRow::new(todo!(),todo!(),todo!());
/// ```
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0OrderScanRow<'r, 'a> {
    predicate: ChargedBuffer<'a, Vec<&'r Value<'a>>>,
    projection: ChargedBuffer<'a, Vec<&'r Value<'a>>>,
    ranking: &'r Value<'a>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'r, 'a> Q0OrderScanRow<'r, 'a> {
    pub(crate) fn new(
        predicate: ChargedBuffer<'a, Vec<&'r Value<'a>>>,
        projection: ChargedBuffer<'a, Vec<&'r Value<'a>>>,
        ranking: &'r Value<'a>,
    ) -> Self {
        Self {
            predicate,
            projection,
            ranking,
        }
    }
    pub fn predicate(&self) -> &[&Value<'a>] {
        self.predicate.as_slice()
    }
    pub fn projection(&self) -> &[&Value<'a>] {
        self.projection.as_slice()
    }
    pub fn ranking(&self) -> &Value<'a> {
        self.ranking
    }
    pub fn release_checked(self) -> Result<()> {
        self.predicate
            .release_checked()
            .and(self.projection.release_checked())
    }
}
/// Static ORDER1 scan seam. Only the Transaction owner opens or drains it.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0OrderScanner<'a> {
    fn checkpoint(&self) -> Result<()>;
    fn row_bound(&self) -> u64;
    fn next(&mut self, g: &mut RequestGrant<'a>) -> Result<Option<Q0OrderScanRow<'_, 'a>>>;
}
/// Check-only current original owner view during post-drain computation.
/// It has no source, result, cursor or attempt authority and cannot seal.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0OrderCheckpoint {
    fn checkpoint(&self) -> Result<()>;
}
/// Separately reviewed exact ORDER1 evaluator. Prepare reserves its charged
/// fixed staging capacity before physical member admission. Stage consumes
/// that state and settles it on refusal. Materialize consumes only a stage
/// passed after actual original EOF plus confirmed drain and settles it on
/// every outcome. Neither operation can publish a result.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0OrderEvaluator<'h, 'a> {
    type Request<'q>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    type Stage;
    fn object<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v ObjectRef<'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn ranking<'q>(&self, req: &Self::Request<'q>) -> [u8; 16]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn projection<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v [[u8; 16]]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn predicate_fields<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn validate<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn prepare_stage<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Stage>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn stage<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        stage: Self::Stage,
        scan: &mut dyn Q0OrderScanner<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Stage>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn dispose_stage(&self, stage: Self::Stage) -> Result<()>;
    fn materialize<'q>(
        &self,
        req: &Self::Request<'q>,
        stage: Self::Stage,
        checkpoint: &dyn Q0OrderCheckpoint,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
}
/// Aggregate-only lending output. No source row, projection grant, raw
/// cursor or physical count; empty COUNT(*) operand set allocates no
/// field vector.
/// ```compile_fail
/// use samueldb_transaction::Q0AggregateScanRow;
/// let forged = Q0AggregateScanRow::new(None);
/// ```
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0AggregateScanRow<'r, 'a> {
    operands: Option<ChargedBuffer<'a, Vec<&'r Value<'a>>>>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'r, 'a> Q0AggregateScanRow<'r, 'a> {
    pub(crate) fn new(operands: Option<ChargedBuffer<'a, Vec<&'r Value<'a>>>>) -> Self {
        Self { operands }
    }
    pub fn operands(&self) -> &[&Value<'a>] {
        self.operands.as_ref().map_or(&[], |b| b.as_slice())
    }
    pub fn release_checked(self) -> Result<()> {
        self.operands.map_or(Ok(()), |b| b.release_checked())
    }
}
/// Disjoint static aggregate lending interface. Explicitly excludes
/// row_bound: only independently decoded, authorized rows can contribute.
/// ```compile_fail
/// use samueldb_transaction::Q0AggregateScanner;
/// fn physical_count<'a>(scanner: &dyn Q0AggregateScanner<'a>) -> u64 {
///     scanner.row_bound()
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0AggregateScanner<'a> {
    fn checkpoint(&self) -> Result<()>;
    fn next(&mut self, g: &mut RequestGrant<'a>) -> Result<Option<Q0AggregateScanRow<'_, 'a>>>;
}
/// Reviewed static Aggregate evaluator. Request and output backing differ
/// from ordinary Q0; no caller-supplied closure or scanner can select this
/// owner. Core separately checks actual aggregate static registration.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0AggregateEvaluator<'h, 'a> {
    type Request<'q>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    type AggregateBacking;
    fn object<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v ObjectRef<'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn operand_fields<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn validate<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn execute<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        scan: &mut dyn Q0AggregateScanner<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Self::AggregateBacking>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn validate_aggregate<'q>(
        &self,
        req: &Self::Request<'q>,
        candidate: &ChargedBuffer<'a, Self::AggregateBacking>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn dispose_aggregate(&self, candidate: ChargedBuffer<'a, Self::AggregateBacking>)
        -> Result<()>;
}

/// Group-only lending row; the key's separate GroupingKey authorization
/// never implies AggregateOperand or ordinary Projection authorization.
/// No physical count, raw row or independent result grant.
/// ```compile_fail
/// use samueldb_transaction::Q0GroupedScanRow;
/// use samueldb_model::Value;
/// let forged = Q0GroupedScanRow::new(&Value::Null,None);
/// ```
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0GroupedScanRow<'r, 'a> {
    key: &'r Value<'a>,
    operands: Option<ChargedBuffer<'a, Vec<&'r Value<'a>>>>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'r, 'a> Q0GroupedScanRow<'r, 'a> {
    pub(crate) fn new(
        key: &'r Value<'a>,
        operands: Option<ChargedBuffer<'a, Vec<&'r Value<'a>>>>,
    ) -> Self {
        Self { key, operands }
    }
    pub fn key(&self) -> &Value<'a> {
        self.key
    }
    pub fn operands(&self) -> &[&Value<'a>] {
        self.operands.as_ref().map_or(&[], |b| b.as_slice())
    }
    pub fn release_checked(self) -> Result<()> {
        self.operands.map_or(Ok(()), |b| b.release_checked())
    }
}
/// Grouped evaluation uses only genuine decoded row occurrence access.
/// ```compile_fail
/// use samueldb_transaction::Q0GroupedScanner;
/// fn physical_count<'a>(scanner:&dyn Q0GroupedScanner<'a>)->u64 {
///     scanner.row_bound()
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0GroupedScanner<'a> {
    fn checkpoint(&self) -> Result<()>;
    fn next(&mut self, g: &mut RequestGrant<'a>) -> Result<Option<Q0GroupedScanRow<'_, 'a>>>;
}
/// Fixed reviewed grouped evaluator. prepare constructs the measured fixed
/// table and exact reducer binding before a physical scan may begin. Its
/// move-only prepared state is consumed once or checked-disposed on refusal.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0GroupedEvaluator<'h, 'a> {
    type Request<'q>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    type Prepared;
    type GroupedBacking;
    fn object<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v ObjectRef<'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn group_key<'q>(&self, req: &Self::Request<'q>) -> [u8; 16]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn operand_fields<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn prepare<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Prepared>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn dispose_prepared(&self, prepared: Self::Prepared) -> Result<()>;
    #[allow(clippy::too_many_arguments)] // exact prepared state, owner layout, lineage and grant stay explicit
    fn execute<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        prepared: Self::Prepared,
        scan: &mut dyn Q0GroupedScanner<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Self::GroupedBacking>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn validate_grouped<'q>(
        &self,
        req: &Self::Request<'q>,
        candidate: &ChargedBuffer<'a, Self::GroupedBacking>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn dispose_grouped(&self, candidate: ChargedBuffer<'a, Self::GroupedBacking>) -> Result<()>;
}

/// Owned, role-restricted frozen join row. No provider token, physical
/// count, primary key or unqualified field can escape through this seam.
/// ```compile_fail
/// use samueldb_transaction::Q0JoinScanRow;
/// let forged = Q0JoinScanRow::new(todo!(),todo!(),todo!(),todo!());
/// ```
#[cfg(feature = "join-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0JoinScanRow<'a> {
    equality: Value<'a>,
    residual: Q0Row<'a>,
    predicate: Q0Row<'a>,
    projection: Q0Row<'a>,
}
#[cfg(feature = "join-read-extension")]
#[cfg(feature = "g1-v")]
impl<'a> Q0JoinScanRow<'a> {
    pub(crate) fn new(
        equality: Value<'a>,
        residual: Q0Row<'a>,
        predicate: Q0Row<'a>,
        projection: Q0Row<'a>,
    ) -> Self {
        Self {
            equality,
            residual,
            predicate,
            projection,
        }
    }
    pub fn equality(&self) -> &Value<'a> {
        &self.equality
    }
    pub fn residual(&self) -> &[Value<'a>] {
        self.residual.as_slice()
    }
    pub fn predicate(&self) -> &[Value<'a>] {
        self.predicate.as_slice()
    }
    pub fn projection(&self) -> &[Value<'a>] {
        self.projection.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.equality
            .release_checked()
            .and(release_q0_row(self.residual))
            .and(release_q0_row(self.predicate))
            .and(release_q0_row(self.projection))
    }
}

/// One owner-local nested replay protocol. Right None means exact EOF and
/// actual checked drain of its current replay, not an empty physical page.
/// A completed outer ordinal must be explicitly settled before next_left.
/// ```compile_fail
/// use samueldb_transaction::Q0JoinScanner;
/// fn physical_count<'a>(scan:&dyn Q0JoinScanner<'a>)->u64 { scan.row_bound() }
/// ```
#[cfg(feature = "join-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0JoinScanner<'a> {
    fn checkpoint(&self) -> Result<()>;
    fn next_left(&mut self, g: &mut RequestGrant<'a>) -> Result<Option<Q0JoinScanRow<'a>>>;
    fn next_right(&mut self, g: &mut RequestGrant<'a>) -> Result<Option<Q0JoinScanRow<'a>>>;
    fn finish_outer(&mut self, g: &mut RequestGrant<'a>) -> Result<()>;
}

#[cfg(feature = "join-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0JoinEvaluator<'h, 'a> {
    type Request<'q>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    type Resolved;
    type JoinBacking;
    fn objects<'v, 'q>(
        &self,
        req: &'v Self::Request<'q>,
    ) -> (&'v ObjectRef<'h, 'a>, &'v ObjectRef<'h, 'a>)
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn expected_relations<'q>(&self, req: &Self::Request<'q>) -> ([u8; 16], [u8; 16])
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn left_join<'q>(&self, req: &Self::Request<'q>) -> bool
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn preflight_request<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn resolve<'q>(
        &self,
        req: &Self::Request<'q>,
        left: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
        right: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Resolved>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn fields<'v>(
        &self,
        resolved: &'v Self::Resolved,
        role: samueldb_security::JoinRole,
    ) -> samueldb_security::Q0JoinFieldRequest<'v>;
    fn validate<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        left: &RecordLayout<'_, 'a, '_>,
        right: &RecordLayout<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn execute<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        scan: &mut dyn Q0JoinScanner<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Self::JoinBacking>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn validate_join<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        candidate: &ChargedBuffer<'a, Self::JoinBacking>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn release_resolved(&self, resolved: Self::Resolved) -> Result<()>;
    fn dispose_join(&self, candidate: ChargedBuffer<'a, Self::JoinBacking>) -> Result<()>;
}

/// Static evaluator interface for the reviewed registered adapter. Declaring
/// this trait alone does not qualify an implementation or provide a scanner.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub trait Q0Evaluator<'h, 'a> {
    type Request<'q>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn object<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v ObjectRef<'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    /// Syntax and charge-owner check on the request before descriptor access.
    fn preflight_request<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    /// Optional independent stable-reference selector, never parsed text
    /// or live authorization. Native typed Q0 retains its existing route.
    fn expected_relation<'q>(&self, req: &Self::Request<'q>) -> Option<[u8; 16]>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    /// Inert operation-local binding, derived only after the original pinned
    /// object use is authorized. No descriptor may escape, and this carries
    /// no scan or release authority.
    type Resolved;
    fn resolve<'q>(
        &self,
        req: &Self::Request<'q>,
        descriptor: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Resolved>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn release_resolved(&self, resolved: Self::Resolved) -> Result<()>;
    fn projection<'v, 'q>(
        &self,
        req: &'v Self::Request<'q>,
        resolved: &'v Self::Resolved,
    ) -> &'v [[u8; 16]]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn predicate_fields<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: Option<&Self::Resolved>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    /// Complete typed preflight against the owner-authorized pinned layout.
    /// Runs before marking or acquiring any physical member borrow.
    fn validate<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        layout: &RecordLayout<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn execute<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        layout: &RecordLayout<'_, 'a, '_>,
        scan: &mut dyn Q0Scanner<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
}
/// Optional immutable static evaluator binding. Baseline operations delegate
/// unchanged; Core registration qualifies this exact wrapper instance.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0Adapter<'h, 'a, S: VolatileStorePort<'a>, E: Q0Evaluator<'h, 'a>> {
    base: VolatileAdapter<'h, 'a, S>,
    evaluator: E,
    observer: Option<&'h SyntheticQ0ReleaseObserver>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0Evaluator<'h, 'a>> Q0Adapter<'h, 'a, S, E> {
    pub const fn new(base: VolatileAdapter<'h, 'a, S>, evaluator: E) -> Self {
        Self {
            base,
            evaluator,
            observer: None,
        }
    }
    /// Explicit static synthetic testing hook, never a caller-provided
    /// per-query clock or release callback.
    pub fn with_synthetic_observer(
        mut self,
        observer: &'h SyntheticQ0ReleaseObserver,
    ) -> Result<Self> {
        if self.observer.is_some() {
            return Err(crate::denied());
        }
        observer.claim_binding()?;
        self.observer = Some(observer);
        Ok(self)
    }
}
// Both wrappers inherit the same existing native G1-V EnginePort functions.
// Only the startup specialization check differs, before provider access.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
macro_rules! impl_q0_base {
    ($adapter:ident,$evaluator:ident,$class:ident) => {
        impl<'h, 'a, S: VolatileStorePort<'a>, E: $evaluator<'h, 'a>> EnginePort<'a>
            for $adapter<'h, 'a, S, E>
        {
            type ReadRequest = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::ReadRequest;
            type ReadResult = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::ReadResult;
            type WriteRequest = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::WriteRequest;
            type WriteResult = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::WriteResult;
            type InstanceToken = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::InstanceToken;
            type ReadToken = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::ReadToken;
            type WriteToken = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::WriteToken;
            type VolatileCommit = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::VolatileCommit;
            type VolatileAbort = <VolatileAdapter<'h, 'a, S> as EnginePort<'a>>::VolatileAbort;
            fn initialize<'p>(
                &self,
                p: &'p OpenPermit<'p, 'a>,
                ctx: &ValidatedOpenContext<'_, 'a, '_>,
                g: RequestGrant<'a>,
            ) -> Result<(Self::InstanceToken, OpeningObservation<'p, 'a>)> {
                if ctx
                    .capabilities()
                    .supports(samueldb_core::capability::Capability::TypedQuery)
                    && !ctx.capabilities().effective().$class()
                {
                    g.release_checked()?;
                    return Err(crate::denied());
                }
                self.base.initialize(p, ctx, g)
            }
            fn begin_read(
                &self,
                p: &OperationPermit<'_, 'a>,
                i: &Self::InstanceToken,
                m: ReadMode,
                g: RequestGrant<'a>,
            ) -> Result<Self::ReadToken> {
                self.base.begin_read(p, i, m, g)
            }
            fn begin_write(
                &self,
                p: &OperationPermit<'_, 'a>,
                i: &Self::InstanceToken,
                g: RequestGrant<'a>,
            ) -> Result<Self::WriteToken> {
                self.base.begin_write(p, i, g)
            }
            fn read(
                &self,
                p: &OperationPermit<'_, 'a>,
                r: &Self::ReadToken,
                req: Self::ReadRequest,
                g: RequestGrant<'a>,
            ) -> Result<Self::ReadResult> {
                self.base.read(p, r, req, g)
            }
            fn write(
                &self,
                p: &OperationPermit<'_, 'a>,
                w: &mut Self::WriteToken,
                req: Self::WriteRequest,
                g: RequestGrant<'a>,
            ) -> Result<Self::WriteResult> {
                self.base.write(p, w, req, g)
            }
            fn commit(
                &self,
                p: &OperationPermit<'_, 'a>,
                w: &mut Self::WriteToken,
                g: RequestGrant<'a>,
            ) -> Result<Self::VolatileCommit> {
                self.base.commit(p, w, g)
            }
            fn end_read(&self, p: &CleanupPermit<'_, 'a>, r: Self::ReadToken) -> Result<()> {
                self.base.end_read(p, r)
            }
            fn abort_write(
                &self,
                p: &CleanupPermit<'_, 'a>,
                w: Self::WriteToken,
            ) -> Result<Self::VolatileAbort> {
                self.base.abort_write(p, w)
            }
            fn drain_write(&self, p: &CleanupPermit<'_, 'a>, w: Self::WriteToken) -> Result<()> {
                self.base.drain_write(p, w)
            }
            fn close_admission(
                &self,
                p: &CleanupPermit<'_, 'a>,
                i: &Self::InstanceToken,
                d: CloseDeadline,
            ) -> Result<DrainObservation> {
                self.base.close_admission(p, i, d)
            }
            fn retire_instance(
                &self,
                p: &CleanupPermit<'_, 'a>,
                i: &Self::InstanceToken,
                d: CloseDeadline,
            ) -> Result<DrainObservation> {
                self.base.retire_instance(p, i, d)
            }
            fn cancel_writer(
                &self,
                p: &CancelPermit<'_, 'a>,
                i: &Self::InstanceToken,
            ) -> Result<CancellationObservation> {
                self.base.cancel_writer(p, i)
            }
            fn failed_initialize_drain(
                &self,
                p: &CleanupPermit<'_, 'a>,
            ) -> Result<DrainObservation> {
                self.base.failed_initialize_drain(p)
            }
            fn failed_begin_drain(
                &self,
                p: &CleanupPermit<'_, 'a>,
                i: &Self::InstanceToken,
            ) -> Result<DrainObservation> {
                self.base.failed_begin_drain(p, i)
            }
        }
    };
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl_q0_base!(Q0Adapter, Q0Evaluator, is_q0_projection_reference);
/// Independently registered aggregate static adapter. No ordinary projection
/// result backing or alternate physical provider is selected.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0AggregateAdapter<'h, 'a, S: VolatileStorePort<'a>, E: Q0AggregateEvaluator<'h, 'a>> {
    base: VolatileAdapter<'h, 'a, S>,
    evaluator: E,
    observer: Option<&'h SyntheticQ0ReleaseObserver>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0AggregateEvaluator<'h, 'a>>
    Q0AggregateAdapter<'h, 'a, S, E>
{
    pub const fn new(base: VolatileAdapter<'h, 'a, S>, evaluator: E) -> Self {
        Self {
            base,
            evaluator,
            observer: None,
        }
    }
    pub fn with_synthetic_observer(
        mut self,
        observer: &'h SyntheticQ0ReleaseObserver,
    ) -> Result<Self> {
        if self.observer.is_some() {
            return Err(crate::denied());
        }
        observer.claim_binding()?;
        self.observer = Some(observer);
        Ok(self)
    }
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl_q0_base!(
    Q0AggregateAdapter,
    Q0AggregateEvaluator,
    is_q0_aggregate_reference
);

/// Separate statically reviewed ORDER1 wrapper; never selects another
/// evaluator, provider or physical operation at runtime.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0OrderAdapter<'h, 'a, S: VolatileStorePort<'a>, E: Q0OrderEvaluator<'h, 'a>> {
    base: VolatileAdapter<'h, 'a, S>,
    evaluator: E,
    observer: Option<&'h SyntheticQ0ReleaseObserver>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0OrderEvaluator<'h, 'a>> Q0OrderAdapter<'h, 'a, S, E> {
    pub const fn new(base: VolatileAdapter<'h, 'a, S>, evaluator: E) -> Self {
        Self {
            base,
            evaluator,
            observer: None,
        }
    }
    pub fn with_synthetic_observer(
        mut self,
        observer: &'h SyntheticQ0ReleaseObserver,
    ) -> Result<Self> {
        if self.observer.is_some() {
            return Err(crate::denied());
        }
        observer.claim_binding()?;
        self.observer = Some(observer);
        Ok(self)
    }
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl_q0_base!(Q0OrderAdapter, Q0OrderEvaluator, is_q0_ordered_reference);

/// Separate reviewed GROUP0 adapter sharing the native EnginePort and the
/// exact inherited Q0 read/cancel/release lifecycle.
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0GroupedAdapter<'h, 'a, S: VolatileStorePort<'a>, E: Q0GroupedEvaluator<'h, 'a>> {
    base: VolatileAdapter<'h, 'a, S>,
    evaluator: E,
    observer: Option<&'h SyntheticQ0ReleaseObserver>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0GroupedEvaluator<'h, 'a>>
    Q0GroupedAdapter<'h, 'a, S, E>
{
    pub const fn new(base: VolatileAdapter<'h, 'a, S>, evaluator: E) -> Self {
        Self {
            base,
            evaluator,
            observer: None,
        }
    }
    pub fn with_synthetic_observer(
        mut self,
        observer: &'h SyntheticQ0ReleaseObserver,
    ) -> Result<Self> {
        if self.observer.is_some() {
            return Err(crate::denied());
        }
        observer.claim_binding()?;
        self.observer = Some(observer);
        Ok(self)
    }
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl_q0_base!(
    Q0GroupedAdapter,
    Q0GroupedEvaluator,
    is_q0_grouped_reference
);

#[cfg(feature = "join-read-extension")]
#[cfg(feature = "g1-v")]
pub struct Q0JoinAdapter<'h, 'a, S: VolatileStorePort<'a>, E: Q0JoinEvaluator<'h, 'a>> {
    base: VolatileAdapter<'h, 'a, S>,
    evaluator: E,
    observer: Option<&'h SyntheticQ0ReleaseObserver>,
}
#[cfg(feature = "join-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0JoinEvaluator<'h, 'a>> Q0JoinAdapter<'h, 'a, S, E> {
    pub const fn new(base: VolatileAdapter<'h, 'a, S>, evaluator: E) -> Self {
        Self {
            base,
            evaluator,
            observer: None,
        }
    }
    pub fn with_synthetic_observer(
        mut self,
        observer: &'h SyntheticQ0ReleaseObserver,
    ) -> Result<Self> {
        if self.observer.is_some() {
            return Err(crate::denied());
        }
        observer.claim_binding()?;
        self.observer = Some(observer);
        Ok(self)
    }
}
#[cfg(feature = "join-read-extension")]
#[cfg(feature = "g1-v")]
impl_q0_base!(Q0JoinAdapter, Q0JoinEvaluator, is_q0_join_reference);

#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy)]
#[cfg(feature = "g1-v")]
enum Q0BindingRole {
    Projection,
    Aggregate,
    Grouped,
    Ordered,
    #[cfg(feature = "join-read-extension")]
    Join,
    #[cfg(feature = "k1-read-extension")]
    Point,
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
fn q0_binding_shared<'r, 'h, 'a, S: VolatileStorePort<'a>>(
    base: &'r VolatileAdapter<'h, 'a, S>,
    observer: Option<&'r SyntheticQ0ReleaseObserver>,
    p: &OperationPermit<'_, 'a>,
    r: &ReaderToken<'h, 'a, S>,
    g: &RequestGrant<'a>,
    role: Q0BindingRole,
) -> Result<Q0Binding<'r>> {
    r.identity.check_operation(p)?;
    let (clock, deadlines, tick) = base.store.q0_clock_binding(p, &r.pin, g.held())?;
    let binding = match role {
        Q0BindingRole::Projection => Q0Binding::from_owner(r.stamp, clock, deadlines, tick),
        Q0BindingRole::Aggregate => {
            Q0Binding::from_aggregate_owner(r.stamp, clock, deadlines, tick)
        }
        Q0BindingRole::Grouped => Q0Binding::from_grouped_owner(r.stamp, clock, deadlines, tick),
        Q0BindingRole::Ordered => Q0Binding::from_ordered_owner(r.stamp, clock, deadlines, tick),
        #[cfg(feature = "join-read-extension")]
        Q0BindingRole::Join => Q0Binding::from_join_owner(r.stamp, clock, deadlines, tick),
        #[cfg(feature = "k1-read-extension")]
        Q0BindingRole::Point => Q0Binding::from_point_owner(r.stamp, clock, deadlines, tick),
    };
    Ok(match observer {
        Some(observer) => binding.with_synthetic_observer(observer),
        None => binding,
    })
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
fn check_q0_attempt<'a, S: VolatileStorePort<'a>>(
    p: &OperationPermit<'_, 'a>,
    r: &ReaderToken<'_, 'a, S>,
    attempt: &Q0AttemptPermit<'_, 'a>,
    g: &RequestGrant<'a>,
) -> Result<()> {
    r.identity.check_operation(p)?;
    attempt.validate_current(p)?;
    if attempt.stamp() != r.stamp || !attempt.lineage().matches_grant(g) {
        return Err(crate::denied());
    }
    Ok(())
}
/// One physical scan/EOF/drain/clock and retained-candidate check shared by
/// both static request semantics. Only internal trusted adapters supply
/// evaluator functions; no caller ever receives this owner or release gate.
#[cfg(feature = "q0-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
fn scan_q0_shared<'h, 'a, S: VolatileStorePort<'a>, B>(
    base: &VolatileAdapter<'h, 'a, S>,
    p: &OperationPermit<'_, 'a>,
    r: &ReaderToken<'h, 'a, S>,
    d: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
    auth: crate::isolation::q0_inventory::InventoryAuthorization<'_, '_, 'a>,
    attempt: &mut Q0AttemptPermit<'_, 'a>,
    g: &mut RequestGrant<'a>,
    execute: impl FnOnce(
        &mut crate::isolation::q0_inventory::RelationScanner<'_, '_, 'h, 'a, S>,
        samueldb_resource::AttemptLineage<'a>,
        &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, B>>,
    validate_output: impl FnOnce(
        &ChargedBuffer<'a, B>,
        &Q0AttemptPermit<'_, 'a>,
        &mut RequestGrant<'a>,
    ) -> Result<()>,
    dispose: impl Fn(ChargedBuffer<'a, B>) -> Result<()>,
) -> Result<ChargedBuffer<'a, B>> {
    let stage = scan_q0_stage(
        base,
        p,
        r,
        d,
        auth,
        attempt,
        g,
        |_, _| Ok(()),
        |(), scanner, lineage, g| execute(scanner, lineage, g),
        |()| Ok(()),
        &dispose,
    )?;
    finish_q0_materialization(
        p,
        attempt,
        g,
        stage,
        &dispose,
        |buffer, _, _, _| Ok(buffer),
        validate_output,
        &dispose,
    )
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
struct OrderCheckpoint<'r, 'p, 'q, 'a> {
    operation: &'r OperationPermit<'p, 'a>,
    attempt: &'r Q0AttemptPermit<'q, 'a>,
}
#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl Q0OrderCheckpoint for OrderCheckpoint<'_, '_, '_, '_> {
    fn checkpoint(&self) -> Result<()> {
        self.attempt.validate_current(self.operation)
    }
}

#[cfg(feature = "q0-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
fn scan_q0_stage<'h, 'a, S: VolatileStorePort<'a>, P, T>(
    base: &VolatileAdapter<'h, 'a, S>,
    p: &OperationPermit<'_, 'a>,
    r: &ReaderToken<'h, 'a, S>,
    d: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
    auth: crate::isolation::q0_inventory::InventoryAuthorization<'_, '_, 'a>,
    attempt: &mut Q0AttemptPermit<'_, 'a>,
    g: &mut RequestGrant<'a>,
    prepare: impl FnOnce(samueldb_resource::AttemptLineage<'a>, &mut RequestGrant<'a>) -> Result<P>,
    execute: impl FnOnce(
        P,
        &mut crate::isolation::q0_inventory::RelationScanner<'_, '_, 'h, 'a, S>,
        samueldb_resource::AttemptLineage<'a>,
        &mut RequestGrant<'a>,
    ) -> Result<T>,
    dispose_prepared: impl FnOnce(P) -> Result<()>,
    dispose_stage: impl Fn(T) -> Result<()>,
) -> Result<T> {
    attempt.validate_current(p)?;
    let lineage = attempt.lineage();
    // ORDER1's original fixed capacity is prepared before even attempting the
    // physical source open. Existing projection/aggregate use unit here.
    let prepared = prepare(lineage, g)?;
    if let Err(e) = attempt
        .validate_current(p)
        .and_then(|()| attempt.mark_scan_started())
    {
        dispose_prepared(prepared)?;
        return Err(e);
    }
    // Limit the scanner's owner borrow and field loans to this lexical scope.
    // No scanner or descriptor escapes into post-drain materialization.
    let scanned = match crate::isolation::q0_inventory::PrivateRelationInventory::open(
        &base.store,
        p,
        &r.pin,
        d,
        auth,
        attempt,
        r.stamp,
        base.budget.member_read,
        g,
    ) {
        Ok(inventory) => {
            let mut scanner = crate::isolation::q0_inventory::RelationScanner::new(
                inventory,
                base.budget.page_limit,
            );
            let result = execute(prepared, &mut scanner, lineage, g);
            match scanner.close() {
                Ok(complete) => Ok((result, complete)),
                Err(error) => {
                    let error = match result {
                        Ok(stage) => dispose_stage(stage).err().unwrap_or(error),
                        Err(_) => error,
                    };
                    Err(crate::isolation::q0_inventory::OpenFailure {
                        error,
                        clean: false,
                    })
                }
            }
        }
        Err(failure) => {
            let error = dispose_prepared(prepared).err().unwrap_or(failure.error);
            Err(crate::isolation::q0_inventory::OpenFailure {
                error,
                clean: failure.clean,
            })
        }
    };
    let (result, complete) = match scanned {
        Ok(v) => v,
        Err(failure) => {
            if failure.clean {
                attempt.mark_drained()?;
            }
            return Err(failure.error);
        }
    };
    let stage = match result {
        Ok(stage) if complete => stage,
        Ok(stage) => {
            let drained = attempt.mark_drained();
            dispose_stage(stage)?;
            drained?;
            return Err(crate::unavailable());
        }
        Err(e) => {
            attempt.mark_drained()?;
            return Err(e);
        }
    };
    if let Err(e) = attempt.validate_current(p) {
        let drained = attempt.mark_drained();
        dispose_stage(stage)?;
        drained?;
        return Err(e);
    }
    // Actual monotonic floor after complete EOF and physical drain; no
    // inferred completeness from the private stage count.
    let tick = match base.store.q0_clock_binding(p, &r.pin, Quantities::ZERO) {
        Ok((_, _, tick)) => tick,
        Err(e) => {
            let drained = attempt.mark_drained();
            dispose_stage(stage)?;
            drained?;
            return Err(e);
        }
    };
    if let Err(e) = attempt
        .mark_drained_at(tick)
        .and_then(|()| attempt.validate_current(p))
    {
        dispose_stage(stage)?;
        return Err(e);
    }
    Ok(stage)
}

#[cfg(feature = "join-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
fn scan_q0_join<'h, 'a, S: VolatileStorePort<'a>, B>(
    base: &VolatileAdapter<'h, 'a, S>,
    p: &OperationPermit<'_, 'a>,
    r: &ReaderToken<'h, 'a, S>,
    left: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
    right: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
    left_auth: &samueldb_security::AuthorizedQ0JoinAttemptFields<'_, '_, 'a>,
    right_auth: &samueldb_security::AuthorizedQ0JoinAttemptFields<'_, '_, 'a>,
    attempt: &mut Q0AttemptPermit<'_, 'a>,
    g: &mut RequestGrant<'a>,
    execute: impl FnOnce(
        &mut dyn Q0JoinScanner<'a>,
        samueldb_resource::AttemptLineage<'a>,
        &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, B>>,
    validate_output: impl FnOnce(
        &ChargedBuffer<'a, B>,
        &Q0AttemptPermit<'_, 'a>,
        &mut RequestGrant<'a>,
    ) -> Result<()>,
    dispose: impl Fn(ChargedBuffer<'a, B>) -> Result<()>,
) -> Result<ChargedBuffer<'a, B>> {
    use crate::isolation::q0_inventory::{
        InventoryAuthorization, JoinScanner, PrivateRelationInventory, RelationScanner,
    };
    attempt.validate_current(p)?;
    let lineage = attempt.lineage();
    attempt.mark_scan_started()?;
    let scanned = match PrivateRelationInventory::open(
        &base.store,
        p,
        &r.pin,
        left,
        InventoryAuthorization::Join(left_auth),
        attempt,
        r.stamp,
        base.budget.member_read,
        g,
    ) {
        Ok(inventory) => {
            let left = RelationScanner::new(inventory, base.budget.page_limit);
            let mut join = JoinScanner::new(left, right, right_auth, base.budget.member_read);
            let candidate = execute(&mut join, lineage, g);
            match join.close() {
                Ok(complete) => Ok((candidate, complete)),
                Err(e) => {
                    if let Ok(candidate) = candidate {
                        dispose(candidate)?;
                    }
                    Err((e, false))
                }
            }
        }
        Err(f) => Err((f.error, f.clean)),
    };
    let (candidate, complete) = match scanned {
        Ok(v) => v,
        Err((e, clean)) => {
            if clean {
                attempt.mark_drained()?;
            }
            return Err(e);
        }
    };
    // Both borrowed children have actually been settled; confirm the exact
    // original pin has no unresolved provider member obligation before
    // recording cleanup, even after a refused right-open.
    let no_members = base.store.q0_no_members(p, &r.pin);
    match no_members {
        Ok(true) => (),
        Ok(false) => {
            if let Ok(candidate) = candidate {
                dispose(candidate)?;
            }
            return Err(crate::unavailable());
        }
        Err(e) => {
            if let Ok(candidate) = candidate {
                dispose(candidate)?;
            }
            return Err(e);
        }
    }
    let buffer = match candidate {
        Ok(buffer) if complete => buffer,
        Ok(buffer) => {
            let drained = attempt.mark_drained();
            dispose(buffer)?;
            drained?;
            return Err(crate::unavailable());
        }
        Err(e) => {
            attempt.mark_drained()?;
            return Err(e);
        }
    };
    let tick = match attempt.validate_current(p).and_then(|()| {
        base.store
            .q0_clock_binding(p, &r.pin, Quantities::ZERO)
            .map(|(_, _, tick)| tick)
    }) {
        Ok(tick) => tick,
        Err(e) => {
            let drained = attempt.mark_drained();
            dispose(buffer)?;
            drained?;
            return Err(e);
        }
    };
    if let Err(e) = attempt
        .mark_drained_at(tick)
        .and_then(|()| attempt.validate_current(p))
    {
        dispose(buffer)?;
        return Err(e);
    }
    finish_q0_materialization(
        p,
        attempt,
        g,
        buffer,
        &dispose,
        |buffer, _, _, _| Ok(buffer),
        validate_output,
        &dispose,
    )
}

/// Only reachable with the stage returned by the shared, fully-drained
/// source helper. Recheck current original owner before consuming the stage.
/// ORDER1 calls this outside its pinned metadata guard, so a newer writer
/// may publish independently without replacing any staged original row.
#[cfg(feature = "q0-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
fn finish_q0_materialization<'a, T, B>(
    p: &OperationPermit<'_, 'a>,
    attempt: &Q0AttemptPermit<'_, 'a>,
    g: &mut RequestGrant<'a>,
    stage: T,
    dispose_stage: impl Fn(T) -> Result<()>,
    materialize: impl FnOnce(
        T,
        &dyn Q0OrderCheckpoint,
        samueldb_resource::AttemptLineage<'a>,
        &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, B>>,
    validate_output: impl FnOnce(
        &ChargedBuffer<'a, B>,
        &Q0AttemptPermit<'_, 'a>,
        &mut RequestGrant<'a>,
    ) -> Result<()>,
    dispose: impl Fn(ChargedBuffer<'a, B>) -> Result<()>,
) -> Result<ChargedBuffer<'a, B>> {
    let lineage = attempt.lineage();
    if let Err(e) = attempt.validate_current(p) {
        dispose_stage(stage)?;
        return Err(e);
    }
    let check = OrderCheckpoint {
        operation: p,
        attempt,
    };
    let buffer = materialize(stage, &check, lineage, g)?;
    let validate = (|| {
        attempt.validate_current(p)?;
        if !lineage.matches_buffer(&buffer) {
            return Err(crate::denied());
        }
        validate_output(&buffer, attempt, g)?;
        attempt.validate_current(p)
    })();
    if let Err(e) = validate {
        dispose(buffer)?;
        return Err(e);
    }
    Ok(buffer)
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
fn seal_q0_shared<'a, B>(
    attempt: &mut Q0AttemptPermit<'_, 'a>,
    grant: RequestGrant<'a>,
    candidate: Result<ChargedBuffer<'a, B>>,
    dispose: impl Fn(ChargedBuffer<'a, B>) -> Result<()>,
) -> Result<Q0Staged<'a, B>> {
    // One original operation grant and one typed candidate. Descendants
    // remain independently charged until caller disposal or refusal.
    if let Err(e) = grant.release_checked() {
        if let Ok(buffer) = candidate {
            dispose(buffer)?;
        }
        return Err(e);
    }
    match attempt.seal(candidate?) {
        Ok(staged) => Ok(staged),
        Err((e, buffer)) => {
            dispose(buffer)?;
            Err(e)
        }
    }
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0Evaluator<'h, 'a>> Q0EnginePort<'a>
    for Q0Adapter<'h, 'a, S, E>
{
    type Q0Request<'q>
        = E::Request<'q>
    where
        'a: 'q,
        Self: 'q;
    type Q0Backing = Vec<Q0Row<'a>>;
    fn q0_binding<'p>(
        &'p self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        g: &RequestGrant<'a>,
    ) -> Result<Q0Binding<'p>> {
        q0_binding_shared(
            &self.base,
            self.observer,
            p,
            r,
            g,
            Q0BindingRole::Projection,
        )
    }
    fn stage_q0<'q>(
        &self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        request: Self::Q0Request<'q>,
        attempt: &mut Q0AttemptPermit<'_, 'a>,
        mut grant: RequestGrant<'a>,
    ) -> Result<Q0Staged<'a, Self::Q0Backing>>
    where
        'a: 'q,
        Self: 'q,
    {
        let candidate = (|| {
            check_q0_attempt(p, r, attempt, &grant)?;
            self.evaluator.preflight_request(&request, &mut grant)?;
            let expected = self.evaluator.expected_relation(&request);
            // Preserve original typed-Q0 structural role inventory and
            // refusal order before any object access.
            let mut native_pred = if expected.is_none() {
                Some(
                    self.evaluator
                        .predicate_fields(&request, None, &mut grant)?,
                )
            } else {
                None
            };
            let object = self.evaluator.object(&request);
            let s = self.base.manager.read()?;
            let l = s.live()?;
            let root = l.catalog(r.stamp, &mut grant)?;
            let candidate = crate::isolation::with_q0_selected_relation(
                p,
                &l.principal,
                root,
                r.stamp.catalog_epoch(),
                object,
                expected,
                &mut grant,
                |observed, g| {
                    let (d, _) = observed.ok_or_else(crate::denied)?;
                    let layout = d.relation().ok_or_else(crate::denied)?.layout();
                    let resolved = self.evaluator.resolve(&request, d, g)?;
                    let candidate = (|| {
                        let pred = match native_pred.take() {
                            Some(pred) => pred,
                            None => {
                                self.evaluator
                                    .predicate_fields(&request, Some(&resolved), g)?
                            }
                        };
                        let candidate = (|| {
                            let projection = self.evaluator.projection(&request, &resolved);
                            let bytes = d.view().name_bytes();
                            g.consume_work(
                                u64::try_from(bytes.len()).map_err(|_| crate::exhausted())?,
                            )?;
                            let name =
                                core::str::from_utf8(bytes).map_err(|_| crate::unavailable())?;
                            let fields = samueldb_security::Q0FieldRequest {
                                projection,
                                predicate: pred.as_slice(),
                            };
                            let view = samueldb_security::Q0OwnerView {
                                owner: d.view().instance_identity(),
                                name,
                                stamp: r.stamp,
                                layout,
                            };
                            let auth = l
                                .principal
                                .authorize_q0_attempt_fields(p, attempt, view, fields, g)?;
                            // Security roles and exact owner descriptor are already
                            // qualified. Complete typed validation must succeed before
                            // member-count inspection or any physical source access.
                            self.evaluator.validate(&request, &resolved, layout, g)?;
                            scan_q0_shared(
                                &self.base,
                                p,
                                r,
                                d,
                                crate::isolation::q0_inventory::InventoryAuthorization::Projection(
                                    &auth,
                                ),
                                attempt,
                                g,
                                |scan, _lineage, g| {
                                    self.evaluator.execute(&request, &resolved, layout, scan, g)
                                },
                                |buffer, attempt, g| {
                                    let lineage = attempt.lineage();
                                    for row in buffer.as_slice() {
                                        attempt.validate_current(p)?;
                                        g.consume_work(1)?;
                                        if row.as_slice().len() != projection.len()
                                            || !lineage.matches_buffer(row)
                                        {
                                            return Err(crate::denied());
                                        }
                                        for value in row.as_slice() {
                                            attempt.validate_current(p)?;
                                            g.consume_work(1)?;
                                            if !value.matches_attempt(lineage) {
                                                return Err(crate::denied());
                                            }
                                        }
                                    }
                                    Ok(())
                                },
                                release_q0_rows,
                            )
                        })();
                        match pred.release_checked() {
                            Ok(()) => candidate,
                            Err(e) => {
                                if let Ok(buffer) = candidate {
                                    release_q0_rows(buffer)?;
                                }
                                Err(e)
                            }
                        }
                    })();
                    match self.evaluator.release_resolved(resolved) {
                        Ok(()) => candidate,
                        Err(e) => {
                            if let Ok(buffer) = candidate {
                                release_q0_rows(buffer)?;
                            }
                            Err(e)
                        }
                    }
                },
            );
            drop(s);
            let cleanup = match native_pred {
                Some(pred) => pred.release_checked(),
                None => Ok(()),
            };
            match (candidate, cleanup) {
                (Ok(v), Ok(())) => Ok(v),
                (Err(e), Ok(())) => Err(e),
                (Ok(v), Err(e)) => {
                    release_q0_rows(v)?;
                    Err(e)
                }
                (_, Err(e)) => Err(e),
            }
        })();
        seal_q0_shared(attempt, grant, candidate, release_q0_rows)
    }
    fn dispose_q0(&self, candidate: ChargedBuffer<'a, Self::Q0Backing>) -> Result<()> {
        release_q0_rows(candidate)
    }
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0AggregateEvaluator<'h, 'a>> Q0EnginePort<'a>
    for Q0AggregateAdapter<'h, 'a, S, E>
{
    type Q0Request<'q>
        = E::Request<'q>
    where
        'a: 'q,
        Self: 'q;
    type Q0Backing = E::AggregateBacking;
    fn q0_binding<'p>(
        &'p self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        g: &RequestGrant<'a>,
    ) -> Result<Q0Binding<'p>> {
        q0_binding_shared(&self.base, self.observer, p, r, g, Q0BindingRole::Aggregate)
    }
    fn stage_q0<'q>(
        &self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        request: Self::Q0Request<'q>,
        attempt: &mut Q0AttemptPermit<'_, 'a>,
        mut grant: RequestGrant<'a>,
    ) -> Result<Q0Staged<'a, Self::Q0Backing>>
    where
        'a: 'q,
        Self: 'q,
    {
        let candidate = (|| {
            check_q0_attempt(p, r, attempt, &grant)?;
            // Complete unique inert aggregate-operand inventory, including
            // empty COUNT(*) requests. No projection/predicate grant inferred.
            let operands = self.evaluator.operand_fields(&request, &mut grant)?;
            let candidate = (|| {
                if !attempt.lineage().matches_buffer(&operands) {
                    return Err(crate::denied());
                }
                let object = self.evaluator.object(&request);
                let s = self.base.manager.read()?;
                let l = s.live()?;
                let root = l.catalog(r.stamp, &mut grant)?;
                crate::isolation::with_q0_aggregate_object(
                    p,
                    &l.principal,
                    root,
                    r.stamp.catalog_epoch(),
                    object,
                    &mut grant,
                    |d, g| {
                        let layout = d.relation().ok_or_else(crate::denied)?.layout();
                        let bytes = d.view().name_bytes();
                        g.consume_work(
                            u64::try_from(bytes.len()).map_err(|_| crate::exhausted())?,
                        )?;
                        let name = core::str::from_utf8(bytes).map_err(|_| crate::unavailable())?;
                        let view = samueldb_security::Q0OwnerView {
                            owner: d.view().instance_identity(),
                            name,
                            stamp: r.stamp,
                            layout,
                        };
                        let fields = samueldb_security::Q0AggregateFieldRequest {
                            operands: operands.as_slice(),
                        };
                        let auth = l
                            .principal
                            .authorize_q0_aggregate_attempt_fields(p, attempt, view, fields, g)?;
                        self.evaluator
                            .validate(&request, layout, operands.as_slice(), g)?;
                        scan_q0_shared(
                            &self.base,
                            p,
                            r,
                            d,
                            crate::isolation::q0_inventory::InventoryAuthorization::Aggregate(
                                &auth,
                            ),
                            attempt,
                            g,
                            |scan, lineage, g| {
                                self.evaluator.execute(
                                    &request,
                                    layout,
                                    operands.as_slice(),
                                    scan,
                                    lineage,
                                    g,
                                )
                            },
                            |buffer, attempt, g| {
                                self.evaluator.validate_aggregate(
                                    &request,
                                    buffer,
                                    attempt.lineage(),
                                    g,
                                )
                            },
                            |buffer| self.evaluator.dispose_aggregate(buffer),
                        )
                    },
                )
            })();
            match (candidate, operands.release_checked()) {
                (Ok(b), Ok(())) => Ok(b),
                (Err(e), Ok(())) => Err(e),
                (Ok(b), Err(e)) => {
                    self.evaluator.dispose_aggregate(b)?;
                    Err(e)
                }
                (_, Err(e)) => Err(e),
            }
        })();
        seal_q0_shared(attempt, grant, candidate, |buffer| {
            self.evaluator.dispose_aggregate(buffer)
        })
    }
    fn dispose_q0(&self, candidate: ChargedBuffer<'a, Self::Q0Backing>) -> Result<()> {
        self.evaluator.dispose_aggregate(candidate)
    }
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0OrderEvaluator<'h, 'a>> Q0EnginePort<'a>
    for Q0OrderAdapter<'h, 'a, S, E>
{
    type Q0Request<'q>
        = E::Request<'q>
    where
        'a: 'q,
        Self: 'q;
    type Q0Backing = Vec<Q0Row<'a>>;
    fn q0_binding<'p>(
        &'p self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        g: &RequestGrant<'a>,
    ) -> Result<Q0Binding<'p>> {
        q0_binding_shared(&self.base, self.observer, p, r, g, Q0BindingRole::Ordered)
    }
    fn stage_q0<'q>(
        &self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        request: Self::Q0Request<'q>,
        attempt: &mut Q0AttemptPermit<'_, 'a>,
        mut grant: RequestGrant<'a>,
    ) -> Result<Q0Staged<'a, Self::Q0Backing>>
    where
        'a: 'q,
        Self: 'q,
    {
        let candidate = (|| {
            check_q0_attempt(p, r, attempt, &grant)?;
            // All inert role IDs inventoried before checking the private
            // descriptor and before opening any physical source member.
            let pred = self.evaluator.predicate_fields(&request, &mut grant)?;
            let staged = (|| {
                if !attempt.lineage().matches_buffer(&pred) {
                    return Err(crate::denied());
                }
                let object = self.evaluator.object(&request);
                let projection = self.evaluator.projection(&request);
                let ranking_key = self.evaluator.ranking(&request);
                let s = self.base.manager.read()?;
                let live = s.live()?;
                let root = live.catalog(r.stamp, &mut grant)?;
                crate::isolation::with_q0_order_object(
                    p,
                    &live.principal,
                    root,
                    r.stamp.catalog_epoch(),
                    object,
                    &mut grant,
                    |d, g| {
                        let layout = d.relation().ok_or_else(crate::denied)?.layout();
                        let bytes = d.view().name_bytes();
                        g.consume_work(
                            u64::try_from(bytes.len()).map_err(|_| crate::exhausted())?,
                        )?;
                        let name = core::str::from_utf8(bytes).map_err(|_| crate::unavailable())?;
                        let view = samueldb_security::Q0OwnerView {
                            owner: d.view().instance_identity(),
                            name,
                            stamp: r.stamp,
                            layout,
                        };
                        let fields = samueldb_security::Q0OrderFieldRequest {
                            projection,
                            predicate: pred.as_slice(),
                            ranking_key,
                        };
                        let auth = live
                            .principal
                            .authorize_q0_order_attempt_fields(p, attempt, view, fields, g)?;
                        self.evaluator.validate(&request, layout, g)?;
                        scan_q0_stage(
                            &self.base,
                            p,
                            r,
                            d,
                            crate::isolation::q0_inventory::InventoryAuthorization::Ordered(&auth),
                            attempt,
                            g,
                            |lineage, g| self.evaluator.prepare_stage(&request, layout, lineage, g),
                            |stage, scan, lineage, g| {
                                self.evaluator
                                    .stage(&request, layout, stage, scan, lineage, g)
                            },
                            |stage| self.evaluator.dispose_stage(stage),
                            |stage| self.evaluator.dispose_stage(stage),
                        )
                    },
                )
            })();
            let stage = match (staged, pred.release_checked()) {
                (Ok(stage), Ok(())) => stage,
                (Err(e), Ok(())) => return Err(e),
                (Ok(stage), Err(e)) => {
                    self.evaluator.dispose_stage(stage)?;
                    return Err(e);
                }
                (_, Err(e)) => return Err(e),
            };
            // The closure above ended both the descriptor borrow and metadata
            // read guard. The exact original Read pin and Core gate still
            // exist, but sorting needs no access to either descriptor or scan.
            let projection = self.evaluator.projection(&request);
            finish_q0_materialization(
                p,
                attempt,
                &mut grant,
                stage,
                |stage| self.evaluator.dispose_stage(stage),
                |stage, check, lineage, g| {
                    self.evaluator
                        .materialize(&request, stage, check, lineage, g)
                },
                |buffer, attempt, g| {
                    let lineage = attempt.lineage();
                    for row in buffer.as_slice() {
                        attempt.validate_current(p)?;
                        g.consume_work(1)?;
                        if row.as_slice().len() != projection.len() || !lineage.matches_buffer(row)
                        {
                            return Err(crate::denied());
                        }
                        for value in row.as_slice() {
                            attempt.validate_current(p)?;
                            g.consume_work(1)?;
                            if !value.matches_attempt(lineage) {
                                return Err(crate::denied());
                            }
                        }
                    }
                    Ok(())
                },
                release_q0_rows,
            )
        })();
        seal_q0_shared(attempt, grant, candidate, release_q0_rows)
    }
    fn dispose_q0(&self, candidate: ChargedBuffer<'a, Self::Q0Backing>) -> Result<()> {
        release_q0_rows(candidate)
    }
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0GroupedEvaluator<'h, 'a>> Q0EnginePort<'a>
    for Q0GroupedAdapter<'h, 'a, S, E>
{
    type Q0Request<'q>
        = E::Request<'q>
    where
        'a: 'q,
        Self: 'q;
    type Q0Backing = E::GroupedBacking;
    fn q0_binding<'p>(
        &'p self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        g: &RequestGrant<'a>,
    ) -> Result<Q0Binding<'p>> {
        q0_binding_shared(&self.base, self.observer, p, r, g, Q0BindingRole::Grouped)
    }
    fn stage_q0<'q>(
        &self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        request: Self::Q0Request<'q>,
        attempt: &mut Q0AttemptPermit<'_, 'a>,
        mut grant: RequestGrant<'a>,
    ) -> Result<Q0Staged<'a, Self::Q0Backing>>
    where
        'a: 'q,
        Self: 'q,
    {
        let candidate = (|| {
            check_q0_attempt(p, r, attempt, &grant)?;
            let operands = self.evaluator.operand_fields(&request, &mut grant)?;
            let candidate = (|| {
                if !attempt.lineage().matches_buffer(&operands) {
                    return Err(crate::denied());
                }
                let object = self.evaluator.object(&request);
                let key = self.evaluator.group_key(&request);
                let s = self.base.manager.read()?;
                let l = s.live()?;
                let root = l.catalog(r.stamp, &mut grant)?;
                crate::isolation::with_q0_grouped_object(
                    p,
                    &l.principal,
                    root,
                    r.stamp.catalog_epoch(),
                    object,
                    &mut grant,
                    |d, g| {
                        let layout = d.relation().ok_or_else(crate::denied)?.layout();
                        let bytes = d.view().name_bytes();
                        g.consume_work(
                            u64::try_from(bytes.len()).map_err(|_| crate::exhausted())?,
                        )?;
                        let name = core::str::from_utf8(bytes).map_err(|_| crate::unavailable())?;
                        let view = samueldb_security::Q0OwnerView {
                            owner: d.view().instance_identity(),
                            name,
                            stamp: r.stamp,
                            layout,
                        };
                        let fields = samueldb_security::Q0GroupedFieldRequest {
                            group_key: key,
                            operands: operands.as_slice(),
                        };
                        let auth = l
                            .principal
                            .authorize_q0_grouped_attempt_fields(p, attempt, view, fields, g)?;
                        // Exact role preapproval before typed validation and
                        // allocation of the fixed checked group table.
                        let mut prepared = Some(self.evaluator.prepare(
                            &request,
                            layout,
                            operands.as_slice(),
                            attempt.lineage(),
                            g,
                        )?);
                        let result = scan_q0_shared(
                            &self.base,
                            p,
                            r,
                            d,
                            crate::isolation::q0_inventory::InventoryAuthorization::Grouped(&auth),
                            attempt,
                            g,
                            |scan, lineage, g| {
                                self.evaluator.execute(
                                    &request,
                                    layout,
                                    operands.as_slice(),
                                    prepared.take().ok_or_else(crate::unavailable)?,
                                    scan,
                                    lineage,
                                    g,
                                )
                            },
                            |buffer, attempt, g| {
                                self.evaluator.validate_grouped(
                                    &request,
                                    buffer,
                                    attempt.lineage(),
                                    g,
                                )
                            },
                            |buffer| self.evaluator.dispose_grouped(buffer),
                        );
                        // A refused clock/scan open must dispose the exact
                        // precharged table even if evaluator never ran.
                        if let Some(prepared) = prepared {
                            let cleanup = self.evaluator.dispose_prepared(prepared);
                            // Completion without consuming this exact state
                            // cannot prove the grouped result. Never allow
                            // a future helper shortcut to bypass dispatch.
                            return match result {
                                Ok(buffer) => {
                                    self.evaluator.dispose_grouped(buffer)?;
                                    cleanup?;
                                    Err(crate::unavailable())
                                }
                                Err(e) => cleanup.and(Err(e)),
                            };
                        }
                        result
                    },
                )
            })();
            match (candidate, operands.release_checked()) {
                (Ok(b), Ok(())) => Ok(b),
                (Err(e), Ok(())) => Err(e),
                (Ok(b), Err(e)) => {
                    self.evaluator.dispose_grouped(b)?;
                    Err(e)
                }
                (_, Err(e)) => Err(e),
            }
        })();
        seal_q0_shared(attempt, grant, candidate, |buffer| {
            self.evaluator.dispose_grouped(buffer)
        })
    }
    fn dispose_q0(&self, candidate: ChargedBuffer<'a, Self::Q0Backing>) -> Result<()> {
        self.evaluator.dispose_grouped(candidate)
    }
}

#[cfg(feature = "join-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: Q0JoinEvaluator<'h, 'a>> Q0EnginePort<'a>
    for Q0JoinAdapter<'h, 'a, S, E>
{
    type Q0Request<'q>
        = E::Request<'q>
    where
        'a: 'q,
        Self: 'q;
    type Q0Backing = E::JoinBacking;
    fn q0_binding<'p>(
        &'p self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        g: &RequestGrant<'a>,
    ) -> Result<Q0Binding<'p>> {
        q0_binding_shared(&self.base, self.observer, p, r, g, Q0BindingRole::Join)
    }
    fn stage_q0<'q>(
        &self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        request: Self::Q0Request<'q>,
        attempt: &mut Q0AttemptPermit<'_, 'a>,
        mut grant: RequestGrant<'a>,
    ) -> Result<Q0Staged<'a, Self::Q0Backing>>
    where
        'a: 'q,
        Self: 'q,
    {
        use samueldb_security::JoinRole;
        let candidate = (|| {
            check_q0_attempt(p, r, attempt, &grant)?;
            self.evaluator.preflight_request(&request, &mut grant)?;
            let (lobj, robj) = self.evaluator.objects(&request);
            let (lid, rid) = self.evaluator.expected_relations(&request);
            let left_join = self.evaluator.left_join(&request);
            let state = self.base.manager.read()?;
            let live = state.live()?;
            // Both exact stable relation roles must independently pass the
            // same permit before either descriptor is accessed.
            live.principal.precheck_q0_join_reference(
                p,
                lid,
                JoinRole::Left,
                left_join,
                &mut grant,
            )?;
            live.principal.precheck_q0_join_reference(
                p,
                rid,
                JoinRole::Right,
                left_join,
                &mut grant,
            )?;
            let root = live.catalog(r.stamp, &mut grant)?;
            crate::isolation::with_q0_join_relation(
                p,
                &live.principal,
                root,
                r.stamp.catalog_epoch(),
                lobj,
                lid,
                JoinRole::Left,
                left_join,
                &mut grant,
                |left, g| {
                    crate::isolation::with_q0_join_relation(
                        p,
                        &live.principal,
                        root,
                        r.stamp.catalog_epoch(),
                        robj,
                        rid,
                        JoinRole::Right,
                        left_join,
                        g,
                        |right, g| {
                            let ll = left.relation().ok_or_else(crate::denied)?.layout();
                            let rl = right.relation().ok_or_else(crate::denied)?.layout();
                            let resolved = self.evaluator.resolve(&request, left, right, g)?;
                            let candidate = (|| {
                                let lf = self.evaluator.fields(&resolved, JoinRole::Left);
                                let rf = self.evaluator.fields(&resolved, JoinRole::Right);
                                if lf.role != JoinRole::Left
                                    || rf.role != JoinRole::Right
                                    || lf.left_join != left_join
                                    || rf.left_join != left_join
                                {
                                    return Err(crate::denied());
                                }
                                let lname = core::str::from_utf8(left.view().name_bytes())
                                    .map_err(|_| crate::unavailable())?;
                                let rname = core::str::from_utf8(right.view().name_bytes())
                                    .map_err(|_| crate::unavailable())?;
                                g.consume_work(
                                    u64::try_from(lname.len()).map_err(|_| crate::exhausted())?,
                                )?;
                                g.consume_work(
                                    u64::try_from(rname.len()).map_err(|_| crate::exhausted())?,
                                )?;
                                let lv = samueldb_security::Q0OwnerView {
                                    owner: left.view().instance_identity(),
                                    name: lname,
                                    stamp: r.stamp,
                                    layout: ll,
                                };
                                let rv = samueldb_security::Q0OwnerView {
                                    owner: right.view().instance_identity(),
                                    name: rname,
                                    stamp: r.stamp,
                                    layout: rl,
                                };
                                let la = live
                                    .principal
                                    .authorize_q0_join_attempt_fields(p, attempt, lv, lf, g)?;
                                let ra = live
                                    .principal
                                    .authorize_q0_join_attempt_fields(p, attempt, rv, rf, g)?;
                                // Both roles authorized before any typed values,
                                // operand semantics, physical count or provider scan.
                                self.evaluator.validate(&request, &resolved, ll, rl, g)?;
                                scan_q0_join(
                                    &self.base,
                                    p,
                                    r,
                                    left,
                                    right,
                                    &la,
                                    &ra,
                                    attempt,
                                    g,
                                    |scanner, lineage, g| {
                                        self.evaluator
                                            .execute(&request, &resolved, scanner, lineage, g)
                                    },
                                    |buffer, attempt, g| {
                                        self.evaluator.validate_join(
                                            &request,
                                            &resolved,
                                            buffer,
                                            attempt.lineage(),
                                            g,
                                        )
                                    },
                                    |buffer| self.evaluator.dispose_join(buffer),
                                )
                            })();
                            match self.evaluator.release_resolved(resolved) {
                                Ok(()) => candidate,
                                Err(e) => {
                                    if let Ok(buffer) = candidate {
                                        self.evaluator.dispose_join(buffer)?;
                                    }
                                    Err(e)
                                }
                            }
                        },
                    )
                },
            )
        })();
        seal_q0_shared(attempt, grant, candidate, |buffer| {
            self.evaluator.dispose_join(buffer)
        })
    }
    fn dispose_q0(&self, candidate: ChargedBuffer<'a, Self::Q0Backing>) -> Result<()> {
        self.evaluator.dispose_join(candidate)
    }
}

#[cfg(all(test, feature = "q0-read-extension"))]
#[cfg(feature = "g1-v")]
mod q0_custody_tests {
    use super::*;
    use samueldb_model::CheckedText;
    use samueldb_resource::{Dimension, Estimate, ResourceLedger};

    fn quantities(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::BufferedRows, n)
            .with(Dimension::WorkUnits, n)
            .with(Dimension::InputBytes, n)
    }

    #[test]
    fn q0_disposal_releases_nested_scalar_and_exact_original_row_tickets() {
        let ledger = ResourceLedger::new(quantities(100_000));
        let prior = ledger.snapshot().unwrap().held();
        let mut request = ledger.admit(Estimate::known(quantities(40_000))).unwrap();
        let (mut attempt, lineage) = request.split_attempt(quantities(20_000)).unwrap();
        let mut rows = attempt.try_retained_rows::<Q0Row<'_>>(2).unwrap();
        for text in ["exact", ""] {
            let mut row = attempt.try_retained_vector(2).unwrap();
            row.try_push_owned(Value::Text(
                CheckedText::from_str(text, &mut attempt).unwrap(),
            ))
            .unwrap();
            row.try_push_owned(Value::Null).unwrap();
            assert!(lineage.matches_buffer(&row));
            assert!(row
                .as_slice()
                .iter()
                .all(|value| value.matches_attempt(lineage)));
            rows.try_push_owned(row).map_err(|_| ()).unwrap();
        }
        attempt.release_checked().unwrap();
        request.release_checked().unwrap();
        assert_ne!(ledger.snapshot().unwrap().held(), prior);
        release_q0_rows(rows).unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), prior);
    }

    #[cfg(feature = "join-read-extension")]
    #[test]
    fn join_frozen_row_refunds_all_four_distinct_role_charges() {
        let ledger = ResourceLedger::new(quantities(100_000));
        let prior = ledger.snapshot().unwrap().held();
        let mut request = ledger.admit(Estimate::known(quantities(40_000))).unwrap();
        let (mut attempt, lineage) = request.split_attempt(quantities(20_000)).unwrap();
        let equality = Value::Text(CheckedText::from_str("eq", &mut attempt).unwrap());
        let mut new_role = |text: &str| {
            let mut role = attempt.try_retained_vector(1).unwrap();
            role.try_push_owned(Value::Text(
                CheckedText::from_str(text, &mut attempt).unwrap(),
            ))
            .unwrap();
            assert!(lineage.matches_buffer(&role));
            role
        };
        let residual = new_role("on");
        let predicate = new_role("where");
        let projection = new_role("output");
        let row = Q0JoinScanRow::new(equality, residual, predicate, projection);
        assert!(row.equality().matches_attempt(lineage));
        assert!(row.residual()[0].matches_attempt(lineage));
        assert!(row.predicate()[0].matches_attempt(lineage));
        assert!(row.projection()[0].matches_attempt(lineage));
        attempt.release_checked().unwrap();
        request.release_checked().unwrap();
        assert_ne!(ledger.snapshot().unwrap().held(), prior);
        row.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), prior);
    }

    #[test]
    fn q0_nested_foreign_scalar_is_distinct_even_inside_exact_row_ticket() {
        let ledger = ResourceLedger::new(quantities(100_000));
        let prior = ledger.snapshot().unwrap().held();
        let mut request = ledger.admit(Estimate::known(quantities(40_000))).unwrap();
        let (mut attempt, lineage) = request.split_attempt(quantities(20_000)).unwrap();
        let mut row = attempt.try_retained_vector(1).unwrap();
        let value = Value::Text(CheckedText::from_str("other", &mut request).unwrap());
        assert!(value.same_ledger(&attempt));
        assert!(!value.matches_attempt(lineage));
        row.try_push_owned(value).unwrap();
        assert!(lineage.matches_buffer(&row));
        assert!(!row.as_slice()[0].matches_attempt(lineage));
        attempt.release_checked().unwrap();
        request.release_checked().unwrap();
        release_q0_row(row).unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), prior);
    }
}

/// One selected inert point request, bound to an owner-lent KV descriptor.
/// The evaluator owns text/key validation only, never a provider or release.
#[cfg(feature = "k1-read-extension")]
#[cfg(feature = "g1-v")]
pub trait K1Evaluator<'h, 'a> {
    type Request<'q>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn expected_kv_id<'q>(&self, req: &Self::Request<'q>) -> [u8; 16]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn preflight<'q>(&self, req: &Self::Request<'q>, g: &mut RequestGrant<'a>) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn bind_key<'q>(
        &self,
        req: &Self::Request<'q>,
        descriptor: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
        handle: &samueldb_model::ObjectHandle<'h, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Value<'a>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
}

/// The original native result enum is retained as one charged positional
/// envelope. Exactly one Found/NotFound item; a Page is never a point result.
#[cfg(feature = "k1-read-extension")]
#[cfg(feature = "g1-v")]
pub type K1PointBacking<'h, 'a> = Vec<G1vReadResult<'h, 'a, TxnCursor<'h, 'a>>>;

#[cfg(feature = "k1-read-extension")]
#[cfg(feature = "g1-v")]
pub fn release_k1_point(mut point: ChargedBuffer<'_, K1PointBacking<'_, '_>>) -> Result<()> {
    let mut state = Ok(());
    while let Some(i) = point.as_slice().len().checked_sub(1) {
        let result = point.swap_remove_owned(i).ok_or_else(crate::unavailable)?;
        state = state.and(match result {
            G1vReadResult::Found(entry) => crate::isolation::release_k1_entry(entry),
            G1vReadResult::NotFound => Ok(()),
            G1vReadResult::Page(page) => {
                drop(page);
                Err(crate::denied())
            }
        });
    }
    state.and(point.release_checked())
}

#[cfg(feature = "k1-read-extension")]
#[cfg(feature = "g1-v")]
pub struct K1Adapter<'h, 'a, S: VolatileStorePort<'a>, E: K1Evaluator<'h, 'a>> {
    base: VolatileAdapter<'h, 'a, S>,
    evaluator: E,
    observer: Option<&'h SyntheticQ0ReleaseObserver>,
}
#[cfg(feature = "k1-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: K1Evaluator<'h, 'a>> K1Adapter<'h, 'a, S, E> {
    pub const fn new(base: VolatileAdapter<'h, 'a, S>, evaluator: E) -> Self {
        Self {
            base,
            evaluator,
            observer: None,
        }
    }
    pub fn with_synthetic_observer(
        mut self,
        observer: &'h SyntheticQ0ReleaseObserver,
    ) -> Result<Self> {
        if self.observer.is_some() {
            return Err(crate::denied());
        }
        observer.claim_binding()?;
        self.observer = Some(observer);
        Ok(self)
    }
}
#[cfg(feature = "k1-read-extension")]
#[cfg(feature = "g1-v")]
impl_q0_base!(K1Adapter, K1Evaluator, is_k1_point_reference);

#[cfg(feature = "k1-read-extension")]
#[cfg(feature = "g1-v")]
impl<'h, 'a, S: VolatileStorePort<'a>, E: K1Evaluator<'h, 'a>> Q0EnginePort<'a>
    for K1Adapter<'h, 'a, S, E>
{
    type Q0Request<'q>
        = E::Request<'q>
    where
        'a: 'q,
        Self: 'q;
    type Q0Backing = K1PointBacking<'h, 'a>;
    fn q0_binding<'p>(
        &'p self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        g: &RequestGrant<'a>,
    ) -> Result<Q0Binding<'p>> {
        q0_binding_shared(&self.base, self.observer, p, r, g, Q0BindingRole::Point)
    }
    fn stage_q0<'q>(
        &self,
        p: &OperationPermit<'_, 'a>,
        r: &Self::ReadToken,
        request: Self::Q0Request<'q>,
        attempt: &mut Q0AttemptPermit<'_, 'a>,
        mut grant: RequestGrant<'a>,
    ) -> Result<Q0Staged<'a, Self::Q0Backing>>
    where
        'a: 'q,
        Self: 'q,
    {
        use samueldb_core::PointResolution;
        let candidate = (|| {
            check_q0_attempt(p, r, attempt, &grant)?;
            if !attempt.is_k1_point_reference() {
                return Err(crate::denied());
            }
            self.evaluator.preflight(&request, &mut grant)?;
            let expected = self.evaluator.expected_kv_id(&request);
            let state = self.base.manager.read()?;
            let live = state.live()?;
            let root = live.catalog(r.stamp, &mut grant)?;
            let result = crate::isolation::with_k1_selected(
                p,
                &live.principal,
                root,
                r.stamp.catalog_epoch(),
                expected,
                &mut grant,
                |desc, handle, g| {
                    let bytes = desc.view().name_bytes();
                    g.consume_work(u64::try_from(bytes.len()).map_err(|_| crate::exhausted())?)?;
                    let name = core::str::from_utf8(bytes).map_err(|_| crate::unavailable())?;
                    let proof = live.principal.authorize_k1_point(
                        p,
                        attempt,
                        desc.view().instance_identity(),
                        name,
                        desc.view().id().bytes(),
                        r.stamp,
                        g,
                    )?;
                    let key = self.evaluator.bind_key(&request, desc, handle, g)?;
                    let point_result = (|| {
                        desc.validate_key(&key, g)?;
                        if !key.matches_attempt(attempt.lineage()) {
                            return Err(crate::denied());
                        }
                        // Before the exact native point starts, admit one typed
                        // positional result envelope under the original attempt.
                        let mut output = g.try_retained_vector(1)?;
                        if let Err(e) = attempt.mark_point_started() {
                            output.release_checked()?;
                            return Err(e);
                        }
                        let observed = crate::isolation::k1_native_get(
                            &self.base.store,
                            p,
                            &r.pin,
                            r.stamp,
                            desc,
                            &key,
                            &proof,
                            attempt,
                            self.base.budget.member_read,
                            g,
                        );
                        match observed {
                            Ok(item) => {
                                // Exact membership borrow ended; do not use a
                                // result, lack of result, or error as drain proof.
                                let resolution = if item.is_some() {
                                    PointResolution::Found
                                } else {
                                    PointResolution::NotFound
                                };
                                let item = match item {
                                    Some(e) => G1vReadResult::Found(e),
                                    None => G1vReadResult::NotFound,
                                };
                                if let Err(item) = output.try_push_owned(item) {
                                    if let G1vReadResult::Found(entry) = item {
                                        crate::isolation::release_k1_entry(entry)?;
                                    }
                                    output.release_checked()?;
                                    return Err(crate::exhausted());
                                }
                                let finish = (|| {
                                    if !self.base.store.q0_no_members(p, &r.pin)? {
                                        return Err(crate::unavailable());
                                    }
                                    proof.check_current_attempt(
                                        p,
                                        attempt,
                                        desc.view().instance_identity(),
                                        name,
                                        desc.view().id().bytes(),
                                        r.stamp,
                                        g,
                                    )?;
                                    self.base.store.validate_read_pin(p, &r.pin)?;
                                    let (_, _, tick) = self.base.store.q0_clock_binding(
                                        p,
                                        &r.pin,
                                        Quantities::ZERO,
                                    )?;
                                    let resolved =
                                        attempt.attest_point_resolved(resolution, &output)?;
                                    let drained =
                                        attempt.attest_point_child_drained(&resolved, tick)?;
                                    Ok((resolved, drained))
                                })();
                                match finish {
                                    Ok((resolved, drained)) => Ok((output, resolved, drained)),
                                    Err(e) => {
                                        let clean = self.base.store.q0_no_members(p, &r.pin);
                                        release_k1_point(output)?;
                                        if matches!(clean, Ok(true)) {
                                            attempt.mark_point_failed_drained()?;
                                        }
                                        Err(e)
                                    }
                                }
                            }
                            Err(e) => {
                                let clean = self.base.store.q0_no_members(p, &r.pin);
                                output.release_checked()?;
                                if matches!(clean, Ok(true)) {
                                    attempt.mark_point_failed_drained()?;
                                }
                                Err(e)
                            }
                        }
                    })();
                    match (point_result, key.release_checked()) {
                        (Ok(v), Ok(())) => Ok(v),
                        (Err(e), Ok(())) => Err(e),
                        (Ok((v, _, _)), Err(e)) => {
                            release_k1_point(v)?;
                            Err(e)
                        }
                        (_, Err(e)) => Err(e),
                    }
                },
            );
            drop(state);
            result
        })();
        if let Err(e) = grant.release_checked() {
            if let Ok((output, _, _)) = candidate {
                release_k1_point(output)?;
            }
            return Err(e);
        }
        let (output, resolved, drained) = candidate?;
        match attempt.seal_point(resolved, drained, output) {
            Ok(staged) => Ok(staged),
            Err((e, output)) => {
                release_k1_point(output)?;
                Err(e)
            }
        }
    }
    fn dispose_q0(&self, candidate: ChargedBuffer<'a, Self::Q0Backing>) -> Result<()> {
        release_k1_point(candidate)
    }
}

/// Logical-only design boundary; real serving must still obtain independent
/// provider-fence and recovery handoff authorization. No D1C EnginePort is
/// constructed by this file from unqualified replay input.
#[cfg(feature = "d1c-id1")]
pub(crate) fn validate_selected_create(
    binding: crate::retry::ReplayBinding<'_>,
) -> samueldb_error::Result<()> {
    binding.key.validate()?;
    crate::transaction_id::ReplayTxId::checked(binding.tx)?;
    if u128::from_be_bytes(binding.object) < 2 {
        return Err(crate::replay_corrupt());
    }
    Ok(())
}

/// Private, typed, owner-qualified create descriptor preflight, isolated from
/// possible reservation submission. No stable ObjectID or logical result is
/// returned. The complete inventory is still independently owned by recovery
/// and coherent root adoption and cannot be inferred from candidate replay.
#[cfg(feature = "d1c-id1")]
pub struct DurableCreateStage<'h, 'a> {
    prepared: samueldb_catalog::DurablePreparedCreate<'h, 'a>,
    canonical_descriptor: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurableCreateStage<'h, 'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        state: &crate::ReplayState<'a>,
        catalog: &samueldb_catalog::DurableCatalogScope<'h, 'a>,
        principal: &samueldb_security::DurablePrincipal<'h, 'a, '_>,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        creation: &samueldb_catalog::CreationSpec<'_>,
        basis: samueldb_catalog::DurableCreateBasis<'_>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<Self> {
        let checkpoint = || {
            if cancel.load(core::sync::atomic::Ordering::Acquire) {
                Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled))
            } else {
                Ok(())
            }
        };
        checkpoint()?;
        let action = match creation {
            samueldb_catalog::CreationSpec::Relation { .. } => {
                samueldb_security::DurableAction::CreateRelation
            }
            samueldb_catalog::CreationSpec::Kv { .. } => samueldb_security::DurableAction::CreateKV,
        };
        // Authorize before examining candidate history or names.
        let authorized = principal.authorize(attempt, action, g)?;
        let original = attempt.original().ok_or_else(crate::replay_denied)?;
        let replay_key = crate::ReplayKey {
            store: original.store_id().bytes(),
            tenant: original.scope().tenant(),
            client: original.scope().client(),
            window: original.window(),
            kind: original.kind(),
            key: original.key(),
        };
        let candidate_id = state.plan_next(replay_key, g)?.bytes();
        if basis.expected_epoch != state.catalog_epoch()
            || basis.current_epoch != state.catalog_epoch()
            || basis.current_frontier != state.frontier()
            || basis.allocation_h != state.high_water()
        {
            return Err(crate::replay_denied());
        }
        let basis_epoch = basis.current_epoch;
        let prepared = catalog.prepare_id1_create(attempt, creation, basis, g)?;
        if prepared.candidate_id() != candidate_id {
            prepared.release_checked()?;
            return Err(crate::replay_corrupt());
        }
        let bytes = (|| {
            let view = prepared.descriptor_projection(attempt, g)?;
            let name =
                core::str::from_utf8(view.name_bytes()).map_err(|_| crate::replay_corrupt())?;
            use samueldb_storage_api::{
                encode_d1c_create_request, encode_d1c_descriptor, D1cDescriptorShape, D1cField,
            };
            let encoded = match view.shape() {
                samueldb_catalog::DurablePreparedShape::Kv { key, value } => encode_d1c_descriptor(
                    view.epoch(),
                    name,
                    D1cDescriptorShape::Kv {
                        key_type: u64::from(key.code()),
                        value_type: u64::from(value.code()),
                    },
                    g,
                    cancel,
                )?,
                samueldb_catalog::DurablePreparedShape::Relation(fields) => {
                    let n = u64::try_from(fields.as_slice().len())
                        .map_err(|_| crate::replay_exhausted())?;
                    let mut projected = g.try_retained_vector(n)?;
                    let result = (|| {
                        for field in fields.as_slice() {
                            checkpoint()?;
                            let spec = field.spec();
                            let name = core::str::from_utf8(field.name_bytes())
                                .map_err(|_| crate::replay_corrupt())?;
                            projected
                                .try_push_owned(D1cField {
                                    id: spec.field_id(),
                                    name,
                                    type_code: u64::from(spec.declared().code()),
                                    nullable: spec.nullable(),
                                })
                                .map_err(|_| crate::replay_exhausted())?;
                        }
                        encode_d1c_descriptor(
                            view.epoch(),
                            name,
                            D1cDescriptorShape::Relation {
                                primary: view.primary_field().ok_or_else(crate::replay_corrupt)?,
                                fields: projected.as_slice(),
                            },
                            g,
                            cancel,
                        )
                    })();
                    projected.release_checked()?;
                    result?
                }
            };
            let result = (|| {
                let request = encode_d1c_create_request(
                    original.store_id().bytes(),
                    original.scope().tenant(),
                    basis_epoch,
                    view.candidate_id(),
                    encoded.as_slice(),
                    g,
                    cancel,
                )?;
                let digest = samueldb_wal::request_digest(request.as_slice(), g, cancel);
                request.release_checked()?;
                if digest? != original.digest() {
                    return Err(crate::replay_denied());
                }
                authorized.revalidate(attempt, g)?;
                checkpoint()
            })();
            if let Err(e) = result {
                encoded.release_checked()?;
                return Err(e);
            }
            Ok(encoded)
        })();
        let canonical_descriptor = match bytes {
            Ok(b) => b,
            Err(e) => {
                prepared.release_checked()?;
                return Err(e);
            }
        };
        Ok(Self {
            prepared,
            canonical_descriptor,
        })
    }
    /// The typed Catalog owns the descriptor. This candidate exposes only a
    /// borrowed immutable view for its owner codec, never stable ID issuance.
    pub fn descriptor(&self) -> &samueldb_catalog::DurablePreparedCreate<'h, 'a> {
        &self.prepared
    }
    pub fn canonical_descriptor(&self) -> &[u8] {
        self.canonical_descriptor.as_slice()
    }
    /// Encode the reserved-target mutation, without submission or ID issuance.
    /// The same originating attempt and charged descriptor remain mandatory.
    pub fn encode_catalog_mutation(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        tx: [u8; 16],
        ordinal: u64,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<samueldb_resource::ChargedBuffer<'a, Vec<u8>>> {
        self.prepared
            .revalidate_original(attempt, g)
            .or_else(|_| self.prepared.revalidate_for_original(attempt, g))?;
        if !self.canonical_descriptor.same_ledger(g) {
            return Err(crate::replay_denied());
        }
        crate::transaction_id::ReplayTxId::checked(tx)?;
        let key =
            samueldb_storage_api::encode_cv1_atom(7, &self.prepared.candidate_id(), g, cancel)?;
        let result = samueldb_wal::encode_mutation(
            &samueldb_wal::Mutation {
                tx,
                object: 1u128.to_be_bytes(),
                kind: 1,
                key: key.as_slice(),
                old_position: None,
                value_kind: 1,
                value: self.canonical_descriptor(),
            },
            ordinal,
            g,
            cancel,
        );
        key.release_checked()?;
        let frame = result?;
        if let Err(e) = self
            .prepared
            .revalidate_original(attempt, g)
            .or_else(|_| self.prepared.revalidate_for_original(attempt, g))
        {
            frame.release_checked()?;
            return Err(e);
        }
        Ok(frame)
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.prepared
            .release_checked()
            .and(self.canonical_descriptor.release_checked())
    }
}

/// Original physical intent; no raw tuple conveys a provider grant.
#[cfg(feature = "d1c-id1")]
pub struct LocalWalTarget<'p, 'a> {
    pub attempt: &'p samueldb_core::context::DurableAttempt<'p, 'a>,
    pub config: &'p samueldb_storage_api::DurableConfig,
    pub review: &'p samueldb_storage_api::MediaReview,
    pub physical_id: [u8; 16],
    pub sequence: u64,
    pub context: samueldb_wal::WalContext,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> LocalWalTarget<'p, 'a> {
    fn checked_binding(
        &self,
        offset: usize,
        end: usize,
        g: &samueldb_resource::RequestGrant<'a>,
    ) -> samueldb_error::Result<samueldb_storage_api::PhysicalBinding<'p, 'a>> {
        let offset = u64::try_from(offset).map_err(|_| crate::replay_exhausted())?;
        let end = u64::try_from(end).map_err(|_| crate::replay_exhausted())?;
        let extent = samueldb_storage_api::ObjectExtent::checked(
            self.physical_id,
            offset,
            end.checked_sub(offset).ok_or_else(crate::replay_corrupt)?,
        )?;
        samueldb_storage_api::PhysicalBinding::check(
            self.attempt,
            self.config,
            self.review,
            extent,
            self.sequence,
            g,
        )
    }
}
/// Scoped private owner result; never a Core commit receipt.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalCreateProgress {
    NoSubmission,
    ReservedPrivate,
    InstalledPrivate,
    Uncertain,
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
struct LocalReservation {
    #[cfg(feature = "private-staging-retirement-fixture")]
    child_sequence: u64,
    tx: [u8; 16],
    ordinal: u64,
    context: samueldb_wal::WalContext,
    physical_id: [u8; 16],
    sequence: u64,
    media: samueldb_storage_api::MediaTuple,
    prefix_digest: [u8; 32],
    prefix_len: usize,
}
/// Exact original logical dependency disposal marker; only produced by
/// successful selected concrete Native consumption plus checked disposal of
/// the actual original private Catalog/replay custody. Not a public receipt.
#[cfg(feature = "private-staging-settlement-fixture")]
pub struct PrivateOriginalLogicalDrain<'h, 'a> {
    pub(crate) identity: samueldb_core::database_id::InstanceIdentity<'h, 'a>,
    pub(crate) store: samueldb_core::database_id::StoreId,
    pub(crate) scope: samueldb_core::context::DurableScope,
    pub(crate) provider: [u8; 32],
    pub(crate) generation: u64,
    pub(crate) child: u64,
    pub(crate) window: u64,
    pub(crate) key: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
    pub(crate) digest: [u8; 32],
    pub(crate) terminal: samueldb_core::PrivateStageCommitCoordinates,
    pub(crate) coordinates: (u64, u64, u128),
    pub(crate) context: samueldb_wal::WalContext,
    pub(crate) prefix_digest: [u8; 32],
    pub(crate) prefix_len: usize,
    pub(crate) prefix: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
}

/// One actual native-fixture create-only coordinator. It owns the exact
/// provider/instance/object across all dispatches (no raw label substitution).
/// The root remains private and cannot create public DB readiness or receipts.
/// Starts only from checked fresh genesis; successive creates preserve one
/// fully verified active prefix and coherent private history. Allocation holes,
/// row writes, rotation and recovery adoption are held.
#[cfg(feature = "d1c-id1")]
pub struct LocalCreateCoordinator<'h, 'a, P: samueldb_storage_api::DurableStorePort<'a>> {
    stage: Option<DurableCreateStage<'h, 'a>>,
    replay: crate::ReplayState<'a>,
    catalog: samueldb_catalog::DurableCatalogCandidate<'h, 'a>,
    port: P,
    instance: P::Instance,
    object: P::ReachableObject,
    reservation: Option<LocalReservation>,
    committed: Option<LocalReservation>,
    coordinates: (u64, u64, u128),
    uncertain: bool,
    installed: bool,
}
#[cfg(feature = "d1c-id1")]
fn joined_bytes<'a>(
    parts: &[&[u8]],
    g: &mut samueldb_resource::RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<samueldb_resource::ChargedBuffer<'a, Vec<u8>>> {
    let total = parts.iter().try_fold(0u64, |sum, p| {
        sum.checked_add(u64::try_from(p.len()).map_err(|_| crate::replay_exhausted())?)
            .ok_or_else(crate::replay_exhausted)
    })?;
    g.check_input_bytes(total)?;
    g.consume_work(total)?;
    let mut bytes = g.try_retained_vector(total)?;
    for p in parts {
        for chunk in p.chunks(64) {
            if cancel.load(core::sync::atomic::Ordering::Acquire) {
                bytes.release_checked()?;
                return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
            }
            for &v in chunk {
                if let Err(e) = bytes.try_push(v) {
                    bytes.release_checked()?;
                    return Err(e);
                }
            }
        }
    }
    Ok(bytes)
}
#[cfg(feature = "d1c-id1")]
fn bound_create<'p>(
    original: samueldb_core::context::OriginalOperation<'p>,
    tx: [u8; 16],
    object: [u8; 16],
) -> crate::ReplayBinding<'p> {
    crate::ReplayBinding {
        key: crate::ReplayKey {
            store: original.store_id().bytes(),
            tenant: original.scope().tenant(),
            client: original.scope().client(),
            window: original.window(),
            kind: original.kind(),
            key: original.key(),
        },
        tx,
        object,
        digest: original.digest(),
    }
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a, P: samueldb_storage_api::DurableStorePort<'a>> LocalCreateCoordinator<'h, 'a, P> {
    pub fn new(
        stage: DurableCreateStage<'h, 'a>,
        replay: crate::ReplayState<'a>,
        catalog: samueldb_catalog::DurableCatalogCandidate<'h, 'a>,
        port: P,
        instance: P::Instance,
        object: P::ReachableObject,
    ) -> samueldb_error::Result<Self> {
        let prior = (
            stage.prepared.prior_frontier(),
            stage.prepared.prior_epoch(),
            stage.prepared.prior_h(),
        );
        if prior != (0, 0, 1)
            || catalog.coordinates() != prior
            || (
                replay.frontier(),
                replay.catalog_epoch(),
                replay.high_water(),
            ) != prior
            || !replay.is_closed_genesis()
        {
            stage
                .release_checked()
                .and(replay.release_checked())
                .and(catalog.release_checked())?;
            return Err(crate::replay_denied());
        }
        Ok(Self {
            stage: Some(stage),
            replay,
            catalog,
            port,
            instance,
            object,
            reservation: None,
            committed: None,
            coordinates: prior,
            uncertain: false,
            installed: false,
        })
    }
    pub fn object(&self) -> &P::ReachableObject {
        &self.object
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.coordinates
    }
    pub fn reserved_prefix_len(&self) -> Option<usize> {
        if self.uncertain {
            None
        } else {
            self.reservation.map(|r| r.prefix_len)
        }
    }
    /// Exact full last committed WAL prefix length, not a read permission.
    pub fn committed_prefix_len(&self) -> Option<usize> {
        if self.uncertain {
            None
        } else {
            self.committed.map(|r| r.prefix_len)
        }
    }
    /// Stage another distinct original against the complete retained Catalog
    /// inventory; no caller-provided completeness assertion or physical write.
    #[allow(clippy::too_many_arguments)]
    pub fn stage_next(
        &mut self,
        catalog_scope: &samueldb_catalog::DurableCatalogScope<'h, 'a>,
        principal: &samueldb_security::DurablePrincipal<'h, 'a, '_>,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        creation: &samueldb_catalog::CreationSpec<'_>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        if self.uncertain
            || !self.installed
            || self.committed.is_none()
            || self.reservation.is_some()
            || self.stage.is_some()
            || !self.replay.complete_candidate()
            || self.catalog.coordinates() != self.coordinates
            || (
                self.replay.frontier(),
                self.replay.catalog_epoch(),
                self.replay.high_water(),
            ) != self.coordinates
        {
            return Err(crate::replay_denied());
        }
        let action = match creation {
            samueldb_catalog::CreationSpec::Relation { .. } => {
                samueldb_security::DurableAction::CreateRelation
            }
            samueldb_catalog::CreationSpec::Kv { .. } => samueldb_security::DurableAction::CreateKV,
        };
        let auth = principal.authorize(attempt, action, g)?;
        let (frontier, epoch, h) = self.coordinates;
        self.catalog.validate_append_capacity(attempt, g)?;
        let names = self.catalog.committed_names(attempt, g)?;
        let basis = samueldb_catalog::DurableCreateBasis {
            expected_epoch: epoch,
            current_epoch: epoch,
            current_frontier: frontier,
            allocation_h: h,
            stage_empty: true,
            committed: names.as_slice(),
            complete_inventory: true,
        };
        let result = DurableCreateStage::prepare(
            &self.replay,
            catalog_scope,
            principal,
            attempt,
            creation,
            basis,
            g,
            cancel,
        );
        if let Err(e) = names.release_checked() {
            if let Ok(stage) = result {
                stage.release_checked()?;
            }
            return Err(e);
        }
        let stage = result?;
        if let Err(e) = auth.revalidate(attempt, g) {
            stage.release_checked()?;
            return Err(e);
        }
        self.stage = Some(stage);
        Ok(())
    }
    /// Only successful independent physical+private install exposes this inert
    /// historical candidate. Neither a native proof nor a serving permission.
    pub fn catalog_candidate(&self) -> Option<&samueldb_catalog::DurableCatalogCandidate<'h, 'a>> {
        if self.installed && !self.uncertain {
            Some(&self.catalog)
        } else {
            None
        }
    }
    fn mark_uncertain(&mut self) {
        self.uncertain = true;
        self.replay.retain_unresolved();
        if let Some(stage) = self.stage.as_mut() {
            stage.prepared.retain_unresolved();
            stage.canonical_descriptor.retain_unresolved();
        }
        self.catalog.retain_unresolved();
    }
    #[allow(clippy::too_many_arguments)]
    pub fn reserve(
        &mut self,
        principal: &samueldb_security::DurablePrincipal<'h, 'a, '_>,
        target: LocalWalTarget<'_, 'a>,
        tx: [u8; 16],
        prefix: &[u8],
        fence: &mut P::Fence,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<LocalCreateProgress> {
        use crate::retry::{ReservationCandidateProgress, ReservationLocation};
        use samueldb_core::context::DurablePhase;
        use samueldb_wal::{OperationKey, PreparedWalWrite, Reservation};
        if self.uncertain
            || self.reservation.is_some()
            || self.catalog.coordinates() != self.coordinates
            || (
                self.replay.frontier(),
                self.replay.catalog_epoch(),
                self.replay.high_water(),
            ) != self.coordinates
            || target.context.previous_commit != 0
            || target.context.preceding_sealed_digest != [0; 32]
            || target.attempt.phase() != DurablePhase::Reserve
        {
            return Err(crate::replay_denied());
        }
        let previous = self.committed;
        let prior = self.coordinates;
        let next_h = prior.2.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        let ordinal = match previous {
            None if prior == (0, 0, 1) && prefix.len() == 64 && self.replay.is_closed_genesis() => {
                0
            }
            Some(last)
                if self.installed
                    && prefix.len() == last.prefix_len
                    && target.context == last.context
                    && target.physical_id == last.physical_id
                    && target.sequence > last.sequence =>
            {
                let scan = samueldb_wal::scan_segment(prefix, target.context, g, cancel)?;
                let valid = scan.complete()
                    && !scan.sealed()
                    && !scan.has_open_batch()
                    && scan.last_commit() == prior.0
                    && scan.observed_digest() == last.prefix_digest
                    && scan
                        .records()
                        .last()
                        .is_some_and(|r| r.ordinal() == last.ordinal);
                scan.release_checked()?;
                if !valid {
                    return Err(crate::replay_denied());
                }
                last.ordinal
                    .checked_add(1)
                    .ok_or_else(crate::replay_exhausted)?
            }
            _ => return Err(crate::replay_denied()),
        };
        let stage = self.stage.as_ref().ok_or_else(crate::replay_denied)?;
        if (
            stage.prepared.prior_frontier(),
            stage.prepared.prior_epoch(),
            stage.prepared.prior_h(),
        ) != prior
            || stage.prepared.candidate_id() != next_h.to_be_bytes()
        {
            return Err(crate::replay_denied());
        }
        stage.prepared.revalidate_for_original(target.attempt, g)?;
        self.catalog.validate_append_capacity(target.attempt, g)?;
        let authorization =
            principal.authorize(target.attempt, samueldb_security::DurableAction::Reserve, g)?;
        let original = target.attempt.original().ok_or_else(crate::replay_denied)?;
        let replay_binding = bound_create(original, tx, stage.prepared.candidate_id());
        let key = OperationKey {
            tenant: replay_binding.key.tenant,
            client: replay_binding.key.client,
            kind: replay_binding.key.kind,
            key: replay_binding.key.key,
        };
        let frame = samueldb_wal::encode_reservation(
            &Reservation {
                store: replay_binding.key.store,
                tx,
                object: replay_binding.object,
                window: replay_binding.key.window,
                key,
                digest: replay_binding.digest,
            },
            ordinal,
            g,
            cancel,
        )?;
        let result = joined_bytes(&[prefix, frame.as_slice()], g, cancel);
        frame.release_checked()?;
        let bytes = result?;
        let mut retained = None;
        let progress = (|| {
            let physical = target.checked_binding(prefix.len(), bytes.as_slice().len(), g)?;
            if previous.is_some_and(|last| physical.media() != last.media) {
                return Err(crate::replay_denied());
            }
            if previous.is_none() {
                self.port
                    .check_clean_genesis(&self.instance, &self.object, fence, &physical, g)?;
            }
            let scan = samueldb_wal::scan_segment(bytes.as_slice(), target.context, g, cancel)?;
            let prepared = (|| {
                let loc = ReservationLocation {
                    writer: target.context.writer,
                    object: target.context.object,
                    ordinal,
                };
                authorization.revalidate(target.attempt, g)?;
                let plan = self
                    .replay
                    .prepare_reservation_candidate(replay_binding, loc, g)?;
                let physical_write =
                    match PreparedWalWrite::prepare_reservation(&physical, &scan, g, cancel) {
                        Ok(w) => w,
                        Err(e) => {
                            plan.discard_before_submission()?;
                            return Err(e);
                        }
                    };
                let observation = match physical_write.append(
                    &self.port,
                    &self.instance,
                    &self.object,
                    fence,
                    g,
                    cancel,
                ) {
                    Ok(o) => o,
                    Err(e) => {
                        plan.discard_before_submission()?;
                        return Err(e);
                    }
                };
                if observation.written_prefix_verified() {
                    retained = Some(LocalReservation {
                        #[cfg(feature = "private-staging-retirement-fixture")]
                        child_sequence: target.attempt.sequence(),
                        tx,
                        ordinal,
                        context: target.context,
                        physical_id: target.physical_id,
                        sequence: target.sequence,
                        media: physical.media(),
                        prefix_digest: scan.observed_digest(),
                        prefix_len: bytes.as_slice().len(),
                    });
                }
                plan.reconcile(&observation, g)
            })();
            let release = scan.release_checked();
            match (prepared, release) {
                (Ok(p), Ok(())) => Ok(p),
                (Err(e), _) | (_, Err(e)) => Err(e),
            }
        })();
        let release = bytes.release_checked();
        match (progress, release) {
            (Ok(ReservationCandidateProgress::NoSubmission), Ok(())) => {
                Ok(LocalCreateProgress::NoSubmission)
            }
            (Ok(ReservationCandidateProgress::ExactBarrierCandidate), Ok(()))
                if retained.is_some() =>
            {
                self.reservation = retained;
                self.coordinates = (prior.0, prior.1, next_h);
                Ok(LocalCreateProgress::ReservedPrivate)
            }
            (Err(e), Ok(()))
                if !self.replay.is_blocked() && self.replay.high_water() == prior.2 =>
            {
                Err(e)
            }
            _ => {
                self.mark_uncertain();
                Ok(LocalCreateProgress::Uncertain)
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn commit(
        &mut self,
        principal: &samueldb_security::DurablePrincipal<'h, 'a, '_>,
        target: LocalWalTarget<'_, 'a>,
        prefix: &[u8],
        fence: &mut P::Fence,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<LocalCreateProgress> {
        use crate::retry::TerminalCandidateProgress;
        use samueldb_core::context::DurablePhase;
        use samueldb_wal::{Begin, Commit, OperationKey, PreparedWalWrite, WalLocator};
        let r = self.reservation.ok_or_else(crate::replay_denied)?;
        if self.uncertain
            || (
                self.replay.frontier(),
                self.replay.catalog_epoch(),
                self.replay.high_water(),
            ) != self.coordinates
            || prefix.len() != r.prefix_len
            || target.context != r.context
            || target.physical_id != r.physical_id
            || target.sequence <= r.sequence
            || !matches!(
                target.attempt.phase(),
                DurablePhase::Commit | DurablePhase::Write
            )
        {
            return Err(crate::replay_denied());
        }
        let stage = self.stage.as_ref().ok_or_else(crate::replay_denied)?;
        let prior = (
            stage.prepared.prior_frontier(),
            stage.prepared.prior_epoch(),
            stage.prepared.prior_h(),
        );
        let expected_h = prior.2.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        let next_f = prior.0.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        let next_e = prior.1.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        let first = r
            .ordinal
            .checked_add(1)
            .ok_or_else(crate::replay_exhausted)?;
        let mutation_ordinal = first.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        let terminal_ordinal = mutation_ordinal
            .checked_add(1)
            .ok_or_else(crate::replay_exhausted)?;
        if self.coordinates != (prior.0, prior.1, expected_h)
            || self.catalog.coordinates() != prior
            || stage.prepared.candidate_id() != expected_h.to_be_bytes()
        {
            return Err(crate::replay_denied());
        }
        stage.prepared.revalidate_for_original(target.attempt, g)?;
        self.catalog.validate_append_capacity(target.attempt, g)?;
        let authorization =
            principal.authorize(target.attempt, samueldb_security::DurableAction::Commit, g)?;
        let original = target.attempt.original().ok_or_else(crate::replay_denied)?;
        let replay_binding = bound_create(original, r.tx, stage.prepared.candidate_id());
        let scan = samueldb_wal::scan_segment(prefix, target.context, g, cancel)?;
        let same = scan.complete()
            && !scan.sealed()
            && !scan.has_open_batch()
            && scan.last_commit() == prior.0
            && scan
                .records()
                .last()
                .is_some_and(|rec| rec.ordinal() == r.ordinal)
            && scan.observed_digest() == r.prefix_digest;
        scan.release_checked()?;
        if !same {
            return Err(crate::replay_denied());
        }
        let key = OperationKey {
            tenant: replay_binding.key.tenant,
            client: replay_binding.key.client,
            kind: replay_binding.key.kind,
            key: replay_binding.key.key,
        };
        let begin = samueldb_wal::encode_begin(
            &Begin {
                tx: r.tx,
                snapshot: prior.0,
                catalog_epoch: prior.1,
                policy_epoch: 0,
                window: replay_binding.key.window,
                digest: replay_binding.digest,
                key: Some(key),
            },
            first,
            g,
            cancel,
        )?;
        let result = (|| {
            let mutation =
                stage.encode_catalog_mutation(target.attempt, r.tx, mutation_ordinal, g, cancel)?;
            let encoded = (|| {
                let header: &[u8; 64] = prefix
                    .get(..64)
                    .ok_or_else(crate::replay_corrupt)?
                    .try_into()
                    .map_err(|_| crate::replay_corrupt())?;
                let batch_digest = samueldb_wal::batch_digest(
                    header,
                    &[begin.as_slice(), mutation.as_slice()],
                    first,
                    g,
                    cancel,
                )?;
                let terminal = samueldb_wal::encode_commit(
                    &Commit {
                        tx: r.tx,
                        position: next_f,
                        first,
                        last: mutation_ordinal,
                        count: 2,
                        digest: replay_binding.digest,
                        batch_digest,
                    },
                    terminal_ordinal,
                    g,
                    cancel,
                )?;
                let joined = joined_bytes(
                    &[
                        prefix,
                        begin.as_slice(),
                        mutation.as_slice(),
                        terminal.as_slice(),
                    ],
                    g,
                    cancel,
                );
                terminal.release_checked()?;
                joined
            })();
            mutation.release_checked()?;
            encoded
        })();
        begin.release_checked()?;
        let bytes = result?;
        let physical = match target.checked_binding(prefix.len(), bytes.as_slice().len(), g) {
            Ok(b) if b.media() == r.media => b,
            Ok(_) => {
                bytes.release_checked()?;
                return Err(crate::replay_denied());
            }
            Err(e) => {
                bytes.release_checked()?;
                return Err(e);
            }
        };
        let scan = match samueldb_wal::scan_segment(bytes.as_slice(), target.context, g, cancel) {
            Ok(s) => s,
            Err(e) => {
                bytes.release_checked()?;
                return Err(e);
            }
        };
        let DurableCreateStage {
            prepared,
            canonical_descriptor,
        } = self.stage.take().ok_or_else(crate::replay_denied)?;
        let mut retained = Some(prepared);
        let mut positive = false;
        let progress = (|| {
            let plan = self.replay.prepare_terminal_candidate(
                replay_binding,
                &scan,
                first,
                Some(canonical_descriptor.as_slice()),
                g,
                cancel,
            )?;
            let physical_write = PreparedWalWrite::prepare_create_batch(
                &physical,
                &scan,
                first,
                WalLocator {
                    object: r.context.object,
                    ordinal: r.ordinal,
                },
                canonical_descriptor.as_slice(),
                g,
                cancel,
            )?;
            let append = match self.catalog.prepare_append(
                retained.take().ok_or_else(crate::replay_denied)?,
                target.attempt,
                g,
            ) {
                Ok(a) => a,
                Err((e, p)) => {
                    retained = Some(p);
                    return Err(e);
                }
            };
            if let Err(e) = authorization.revalidate(target.attempt, g) {
                retained = Some(append.into_prepared());
                return Err(e);
            }
            let observation = match physical_write.append(
                &self.port,
                &self.instance,
                &self.object,
                fence,
                g,
                cancel,
            ) {
                Ok(o) => o,
                Err(e) => {
                    retained = Some(append.into_prepared());
                    return Err(e);
                }
            };
            let verified = observation.written_prefix_verified();
            let outcome = plan.reconcile(&observation, g);
            if matches!(
                outcome,
                Ok(TerminalCandidateProgress::ExactBarrierAwaitingApply)
            ) && verified
            {
                match append.install_private() {
                    Ok(()) => positive = true,
                    Err(p) => retained = Some(p),
                }
            } else {
                retained = Some(append.into_prepared());
            }
            outcome
        })();
        let descriptor_release = if let Some(prepared) = retained {
            self.stage = Some(DurableCreateStage {
                prepared,
                canonical_descriptor,
            });
            Ok(())
        } else {
            canonical_descriptor.release_checked()
        };
        let committed = LocalReservation {
            #[cfg(feature = "private-staging-retirement-fixture")]
            child_sequence: target.attempt.sequence(),
            tx: r.tx,
            ordinal: terminal_ordinal,
            context: r.context,
            physical_id: r.physical_id,
            sequence: target.sequence,
            media: physical.media(),
            prefix_digest: scan.observed_digest(),
            prefix_len: bytes.as_slice().len(),
        };
        let scan_release = scan.release_checked();
        let bytes_release = bytes.release_checked();
        match (
            progress,
            scan_release,
            bytes_release.and(descriptor_release),
        ) {
            (Ok(TerminalCandidateProgress::NoSubmission), Ok(()), Ok(())) => {
                Ok(LocalCreateProgress::NoSubmission)
            }
            (Ok(TerminalCandidateProgress::ExactBarrierAwaitingApply), Ok(()), Ok(()))
                if positive =>
            {
                self.coordinates = (next_f, next_e, expected_h);
                self.committed = Some(committed);
                self.reservation = None;
                self.installed = true;
                Ok(LocalCreateProgress::InstalledPrivate)
            }
            (Err(e), Ok(()), Ok(()))
                if !self.replay.is_blocked() && self.replay.frontier() == prior.0 =>
            {
                Err(e)
            }
            _ => {
                self.mark_uncertain();
                Ok(LocalCreateProgress::Uncertain)
            }
        }
    }

    /// A selected cleanup-only owner consumes the exact native append handle
    /// only after verifying retained complete private create custody. Refusal
    /// before consumption leaves the slot intact. Failure after consumption
    /// retains unresolved logical charges, never a terminal receipt.
    #[cfg(feature = "private-staging-retirement-fixture")]
    pub fn retire_for_inspection<T>(
        slot: &mut Option<Self>,
        permit: &samueldb_core::PrivateStagingCleanupPermit<'_, 'a>,
        exact: &[u8],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
        consume: impl FnOnce(
            P::ReachableObject,
            &mut samueldb_resource::RequestGrant<'a>,
        ) -> samueldb_error::Result<T>,
    ) -> samueldb_error::Result<T> {
        use core::sync::atomic::Ordering;
        use samueldb_wal::Record;
        let before = slot.as_ref().ok_or_else(crate::replay_denied)?;
        permit.validate_current()?;
        let prior = before.committed.ok_or_else(crate::replay_denied)?;
        if !permit.same_ledger(g)
            || before.uncertain
            || !before.installed
            || before.stage.is_some()
            || before.reservation.is_some()
            || !before.replay.complete_candidate()
            || before.catalog.coordinates() != before.coordinates
            || (
                before.replay.frontier(),
                before.replay.catalog_epoch(),
                before.replay.high_water(),
            ) != before.coordinates
            || prior.child_sequence != permit.child_sequence()
            || exact.len() != prior.prefix_len
            || prior.context.store != permit.identity().store_id().bytes()
        {
            return Err(crate::replay_denied());
        }
        let original = permit.original();
        before
            .catalog
            .validate_retirement_owner(permit.cleanup(), original, g)?;
        let replay = before
            .replay
            .entries()
            .last()
            .ok_or_else(crate::replay_denied)?;
        let binding = replay.binding();
        let expected = bound_create(original, prior.tx, binding.object);
        g.consume_work(
            u64::try_from(original.key().len())
                .map_err(|_| crate::replay_exhausted())?
                .checked_add(1)
                .ok_or_else(crate::replay_exhausted)?,
        )?;
        if binding.key != expected.key
            || binding.tx != expected.tx
            || binding.digest != expected.digest
            || !matches!(replay.terminal(), Some(crate::TerminalCandidate::Committed{position, location}) if position == before.coordinates.0 && location.writer == prior.context.writer && location.object == prior.context.object && location.ordinal == prior.ordinal)
        {
            return Err(crate::replay_denied());
        }
        let scan = samueldb_wal::scan_segment(exact, prior.context, g, c)?;
        let valid = scan.complete() && !scan.sealed() && !scan.has_open_batch()
            && scan.observed_digest() == prior.prefix_digest
            && scan.last_commit() == before.coordinates.0
            && scan.records().last().is_some_and(|r| r.ordinal() == prior.ordinal && matches!(r.record(), Record::Commit(t) if t.tx == prior.tx && t.digest == original.digest()));
        scan.release_checked()?;
        if !valid {
            return Err(crate::replay_denied());
        }
        if c.load(Ordering::Acquire) {
            return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
        }
        permit.validate_current()?;
        let Self {
            mut replay,
            mut catalog,
            object,
            ..
        } = slot.take().ok_or_else(crate::replay_denied)?;
        match consume(object, g) {
            Ok(proof) => {
                let released = replay.release_checked().and(catalog.release_checked());
                released?;
                Ok(proof)
            }
            Err(e) => {
                replay.retain_unresolved();
                catalog.retain_unresolved();
                Err(e)
            }
        }
    }

    /// Selected actual original retirement plus an exact private logical
    /// disposal marker. No marker is constructed retroactively from replay.
    /// On pre-effect refusal the original slot is preserved; post-effect
    /// unknown retains original marker backing as unresolved.
    #[cfg(feature = "private-staging-settlement-fixture")]
    pub fn retire_for_inspection_with_disposition<T>(
        slot: &mut Option<Self>,
        permit: &samueldb_core::PrivateStagingCleanupPermit<'_, 'a>,
        exact: &[u8],
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
        consume: impl FnOnce(
            P::ReachableObject,
            &mut samueldb_resource::RequestGrant<'a>,
        ) -> samueldb_error::Result<T>,
    ) -> samueldb_error::Result<(T, PrivateOriginalLogicalDrain<'h, 'a>)> {
        permit.validate_current()?;
        if !permit.same_ledger(g) {
            return Err(crate::replay_denied());
        }
        let old = slot.as_ref().ok_or_else(crate::replay_denied)?;
        let prior = old.committed.ok_or_else(crate::replay_denied)?;
        let original = permit.original();
        let identity = old
            .catalog
            .retirement_identity(permit.cleanup(), original, g)?;
        let last = old
            .replay
            .entries()
            .last()
            .ok_or_else(crate::replay_denied)?;
        let terminal = samueldb_core::PrivateStageCommitCoordinates {
            transaction: prior.tx,
            object: last.binding().object,
            position: old.coordinates.0,
            wal_writer: prior.context.writer,
            wal_object: prior.context.object,
            wal_ordinal: prior.ordinal,
        };
        let coordinates = old.coordinates;
        let key = joined_bytes(&[original.key()], g, c)?;
        let prefix = match joined_bytes(&[exact], g, c) {
            Ok(v) => v,
            Err(e) => {
                key.release_checked()?;
                return Err(e);
            }
        };
        match Self::retire_for_inspection(slot, permit, exact, g, c, consume) {
            Ok(proof) => Ok((
                proof,
                PrivateOriginalLogicalDrain {
                    identity,
                    store: original.store_id(),
                    scope: original.scope(),
                    provider: permit.identity().provider(),
                    generation: permit.identity().generation(),
                    child: permit.child_sequence(),
                    window: original.window(),
                    key,
                    digest: original.digest(),
                    terminal,
                    coordinates,
                    context: prior.context,
                    prefix_digest: prior.prefix_digest,
                    prefix_len: prior.prefix_len,
                    prefix,
                },
            )),
            Err(e) => {
                if slot.is_some() {
                    key.release_checked().and(prefix.release_checked())?;
                } else {
                    let mut key = key;
                    let mut prefix = prefix;
                    key.retain_unresolved();
                    prefix.retain_unresolved();
                }
                Err(e)
            }
        }
    }

    /// Consume the verified closed create-only coordinator into a fixed
    /// catalog row lane. No recovered or externally published authority.
    pub fn into_rows(
        self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        row_capacity: u64,
        outcome_capacity: u64,
        g: &mut samueldb_resource::RequestGrant<'a>,
    ) -> samueldb_error::Result<LocalRowCoordinator<'h, 'a, P>> {
        if self.uncertain
            || !self.installed
            || self.reservation.is_some()
            || self.stage.is_some()
            || self.committed.is_none()
            || !self.replay.complete_candidate()
            || self.catalog.coordinates() != self.coordinates
        {
            self.release_checked()?;
            return Err(crate::replay_denied());
        }
        let committed = self.committed.ok_or_else(crate::replay_denied)?;
        let (f, e, h) = self.coordinates;
        self.catalog.validate_private(attempt, g)?;
        let ledger = crate::RowOutcomeLedger::from_candidate(
            committed.context.store,
            f,
            e,
            h,
            Some(crate::ReservationLocation {
                writer: committed.context.writer,
                object: committed.context.object,
                ordinal: committed.ordinal,
            }),
            outcome_capacity,
            g,
        )?;
        let Self {
            catalog,
            replay,
            port,
            instance,
            object,
            ..
        } = self;
        let model = match samueldb_model::DurableModelHistory::empty_private(
            catalog,
            attempt,
            row_capacity,
            g,
        ) {
            Ok(m) => m,
            Err((e, cat)) => {
                cat.release_checked()
                    .and(replay.release_checked())
                    .and(ledger.release_checked())?;
                return Err(e);
            }
        };
        Ok(LocalRowCoordinator {
            creates: replay,
            model,
            ledger,
            port,
            instance,
            object,
            committed,
            uncertain: false,
        })
    }
    pub fn release_checked(mut self) -> samueldb_error::Result<()> {
        if self.uncertain || self.reservation.is_some() {
            self.mark_uncertain();
            return Err(samueldb_error::G1vError::unavailable_fence(
                samueldb_error::OperationPhase::Cleanup,
            ));
        }
        let s = self
            .stage
            .take()
            .map_or(Ok(()), DurableCreateStage::release_checked);
        s.and(self.replay.release_checked())
            .and(self.catalog.release_checked())
    }
}

/// Transient, fully charged typed values for one final row effect. The
/// immutable canonical request remains the independent physical truth.
#[cfg(feature = "d1c-id1")]
struct LocalDecodedRow<'a> {
    object: [u8; 16],
    old: Option<u64>,
    key: samueldb_model::Value<'a>,
    value: Option<samueldb_model::DurablePrivateRow<'a>>,
}
#[cfg(feature = "d1c-id1")]
fn release_local_values<'a>(
    mut values: samueldb_resource::ChargedBuffer<'a, Vec<samueldb_model::Value<'a>>>,
) -> samueldb_error::Result<()> {
    let mut result = Ok(());
    while let Some(value) = values.swap_remove_owned(0) {
        result = result.and(value.release_checked());
    }
    result.and(values.release_checked())
}
#[cfg(feature = "d1c-id1")]
impl<'a> LocalDecodedRow<'a> {
    fn release_checked(self) -> samueldb_error::Result<()> {
        let result = self.key.release_checked();
        result.and(match self.value {
            Some(samueldb_model::DurablePrivateRow::Kv(v)) => v.release_checked(),
            Some(samueldb_model::DurablePrivateRow::Relation(v)) => release_local_values(v),
            None => Ok(()),
        })
    }
    fn mutation(&self) -> samueldb_model::DurableRowMutation<'_, 'a> {
        samueldb_model::DurableRowMutation {
            object: self.object,
            key: &self.key,
            expected_old: self.old,
            input: match &self.value {
                Some(samueldb_model::DurablePrivateRow::Kv(v)) => {
                    Some(samueldb_model::DurableRowInput::Kv(v))
                }
                Some(samueldb_model::DurablePrivateRow::Relation(v)) => {
                    Some(samueldb_model::DurableRowInput::Relation(v.as_slice()))
                }
                None => None,
            },
        }
    }
}
#[cfg(feature = "d1c-id1")]
fn release_local_rows<'a>(
    mut rows: samueldb_resource::ChargedBuffer<'a, Vec<LocalDecodedRow<'a>>>,
) -> samueldb_error::Result<()> {
    let mut result = Ok(());
    while let Some(row) = rows.swap_remove_owned(0) {
        result = result.and(row.release_checked());
    }
    result.and(rows.release_checked())
}
/// Validate the supplied canonical descriptor against the exact retained
/// owner before decoding values; relation identities include all fields and
/// the primary role, not merely the positional value domains.
#[cfg(feature = "d1c-id1")]
fn check_local_row_descriptor(
    owner: &samueldb_catalog::DurableHistoricalCandidate<'_, '_, '_>,
    descriptor: &samueldb_storage_api::D1cDescriptorView<'_>,
    g: &mut samueldb_resource::RequestGrant<'_>,
    cancel: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<()> {
    use samueldb_catalog::DurablePreparedShape;
    use samueldb_storage_api::D1cDecodedShape;
    if owner.candidate_epoch() != descriptor.epoch() {
        return Err(crate::replay_denied());
    }
    match (owner.shape(), descriptor.shape()) {
        (
            DurablePreparedShape::Kv { key, value },
            D1cDecodedShape::Kv {
                key_type,
                value_type,
            },
        ) if u64::from(key.code()) == key_type && u64::from(value.code()) == value_type => Ok(()),
        (
            DurablePreparedShape::Relation(owner_fields),
            D1cDecodedShape::Relation {
                primary,
                mut fields,
            },
        ) => {
            let mut saw_primary = false;
            for owner_field in owner_fields.as_slice() {
                let field = fields.next(g, cancel)?.ok_or_else(crate::replay_denied)?;
                let spec = owner_field.spec();
                g.consume_work(
                    u64::try_from(field.name.len()).map_err(|_| crate::replay_exhausted())?,
                )?;
                if spec.field_id() != field.id
                    || owner_field.name_bytes() != field.name.as_bytes()
                    || u64::from(spec.declared().code()) != field.type_code
                    || spec.nullable() != field.nullable
                    || spec.primary() != (field.id == primary)
                {
                    return Err(crate::replay_denied());
                }
                if spec.primary() {
                    if saw_primary {
                        return Err(crate::replay_corrupt());
                    }
                    saw_primary = true;
                }
            }
            fields.finish()?;
            if !saw_primary {
                return Err(crate::replay_corrupt());
            }
            Ok(())
        }
        _ => Err(crate::replay_denied()),
    }
}
#[cfg(feature = "d1c-id1")]
fn decode_local_row<'a>(
    descriptor: &samueldb_storage_api::D1cDescriptorView<'_>,
    mutation: samueldb_storage_api::D1cRowMutation<'_>,
    g: &mut samueldb_resource::RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<LocalDecodedRow<'a>> {
    use samueldb_model::DurablePrivateRow;
    use samueldb_storage_api::{
        decode_d1c_key, decode_d1c_kv_value, decode_d1c_row, D1cDecodedShape, D1cRowEffect,
    };
    let key = decode_d1c_key(descriptor, mutation.key, g, cancel)?;
    let value = (|| {
        match (mutation.effect, descriptor.shape()) {
            (D1cRowEffect::Delete, _) => Ok(None),
            (D1cRowEffect::Put(v), D1cDecodedShape::Kv { .. }) => Ok(Some(DurablePrivateRow::Kv(
                decode_d1c_kv_value(descriptor, v, g, cancel)?,
            ))),
            (D1cRowEffect::Put(v), D1cDecodedShape::Relation { .. }) => {
                let decoded = decode_d1c_row(descriptor, mutation.key, v, g, cancel)?;
                let count =
                    u64::try_from(decoded.fields().len()).map_err(|_| crate::replay_exhausted());
                let mut values = match count.and_then(|n| g.try_retained_vector(n)) {
                    Ok(values) => values,
                    Err(e) => {
                        decoded.release_checked()?;
                        return Err(e);
                    }
                };
                let mut fields = decoded.into_fields();
                // Move in reverse, then reverse the exact charged slice once.
                // The decoder already validated stable field IDs/ordering.
                let transfer = (|| {
                    while !fields.as_slice().is_empty() {
                        if cancel.load(core::sync::atomic::Ordering::Acquire) {
                            return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
                        }
                        // One charged move and a later reverse per cell.
                        g.consume_work(2)?;
                        let field = fields
                            .swap_remove_owned(fields.as_slice().len() - 1)
                            .ok_or_else(crate::replay_corrupt)?;
                        let (_, value) = field.into_parts();
                        if let Err(value) = values.try_push_owned(value) {
                            value.release_checked()?;
                            return Err(crate::replay_exhausted());
                        }
                    }
                    Ok(())
                })();
                if let Err(e) = transfer {
                    let mut cleanup = release_local_values(values);
                    while let Some(field) = fields.swap_remove_owned(0) {
                        cleanup = cleanup.and(field.into_parts().1.release_checked());
                    }
                    cleanup.and(fields.release_checked())?;
                    return Err(e);
                }
                if let Err(e) = fields.release_checked() {
                    release_local_values(values)?;
                    return Err(e);
                }
                values.as_mut_slice().reverse();
                Ok(Some(DurablePrivateRow::Relation(values)))
            }
        }
    })();
    match value {
        Ok(value) => Ok(LocalDecodedRow {
            object: mutation.object_id,
            old: mutation.old_position,
            key,
            value,
        }),
        Err(e) => {
            key.release_checked()?;
            Err(e)
        }
    }
}

/// Exact owner-private point result at the current confirmed cut. It is
/// neither a public query result nor evidence of public serving authority.
/// Only the live coordinator constructs it after current scoped authorization
/// and native prefix checks, and the receiver must settle its charged copy.
/// ```compile_fail
/// use samueldb_transaction::LocalPointResult;
/// let _ = LocalPointResult { frontier: 0, found: None };
/// ```
#[cfg(feature = "d1c-id1")]
#[must_use = "Owner-private typed point results require explicit checked disposal"]
pub struct LocalPointResult<'a> {
    frontier: u64,
    found: Option<(u64, samueldb_model::DurablePrivateRow<'a>)>,
}
#[cfg(feature = "d1c-id1")]
impl<'a> LocalPointResult<'a> {
    pub fn frontier(&self) -> u64 {
        self.frontier
    }
    pub fn position(&self) -> Option<u64> {
        self.found.as_ref().map(|(position, _)| *position)
    }
    pub fn row(&self) -> Option<&samueldb_model::DurablePrivateRow<'a>> {
        self.found.as_ref().map(|(_, row)| row)
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        match self.found {
            Some((_, samueldb_model::DurablePrivateRow::Kv(value))) => value.release_checked(),
            Some((_, samueldb_model::DurablePrivateRow::Relation(values))) => {
                release_local_values(values)
            }
            None => Ok(()),
        }
    }
}
#[cfg(feature = "d1c-id1")]
fn local_read_checkpoint(cancel: &core::sync::atomic::AtomicBool) -> samueldb_error::Result<()> {
    if cancel.load(core::sync::atomic::Ordering::Acquire) {
        Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled))
    } else {
        Ok(())
    }
}
/// Copy one immutable typed owner row into a new charged result; the original
/// history backing is never transferred or mutated. If cancelled or malformed,
/// explicitly settle every copied nested scalar and its envelope.
#[cfg(feature = "d1c-id1")]
fn copy_local_owner_row<'a>(
    row: &samueldb_model::DurablePrivateRow<'a>,
    g: &mut samueldb_resource::RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<samueldb_model::DurablePrivateRow<'a>> {
    use samueldb_model::DurablePrivateRow;
    local_read_checkpoint(cancel)?;
    match row {
        DurablePrivateRow::Kv(value) => {
            if !value.same_ledger(g) {
                return Err(crate::replay_denied());
            }
            let copy = value.copy_charged(g)?;
            if let Err(e) = local_read_checkpoint(cancel) {
                copy.release_checked()?;
                return Err(e);
            }
            Ok(DurablePrivateRow::Kv(copy))
        }
        DurablePrivateRow::Relation(values) => {
            if !values.same_ledger(g) {
                return Err(crate::replay_denied());
            }
            let len =
                u64::try_from(values.as_slice().len()).map_err(|_| crate::replay_exhausted())?;
            let mut copy = g.try_retained_vector(len)?;
            let loaded = (|| {
                for value in values.as_slice() {
                    local_read_checkpoint(cancel)?;
                    if !value.same_ledger(g) {
                        return Err(crate::replay_denied());
                    }
                    let value = value.copy_charged(g)?;
                    if let Err(value) = copy.try_push_owned(value) {
                        value.release_checked()?;
                        return Err(crate::replay_exhausted());
                    }
                }
                local_read_checkpoint(cancel)
            })();
            if let Err(e) = loaded {
                release_local_values(copy)?;
                return Err(e);
            }
            Ok(DurablePrivateRow::Relation(copy))
        }
    }
}

/// One owner-private live row at its original visible committed position.
#[cfg(feature = "d1c-id1")]
pub struct LocalScanRow<'a> {
    key: samueldb_model::Value<'a>,
    position: u64,
    row: samueldb_model::DurablePrivateRow<'a>,
}
#[cfg(feature = "d1c-id1")]
impl<'a> LocalScanRow<'a> {
    pub fn key(&self) -> &samueldb_model::Value<'a> {
        &self.key
    }
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn row(&self) -> &samueldb_model::DurablePrivateRow<'a> {
        &self.row
    }
    fn release_checked(self) -> samueldb_error::Result<()> {
        self.key.release_checked().and(match self.row {
            samueldb_model::DurablePrivateRow::Kv(v) => v.release_checked(),
            samueldb_model::DurablePrivateRow::Relation(v) => release_local_values(v),
        })
    }
}
/// One exact owner-private first page at the current confirmed cut. A
/// has-more flag proves truncation only; it cannot authorize a continuation.
/// No public cursor, pin, serving result, or raw row construction.
/// ```compile_fail
/// use samueldb_transaction::LocalScanResult;
/// let _ = LocalScanResult { frontier: 0, rows: unreachable!(), has_more: false };
/// ```
#[cfg(feature = "d1c-id1")]
#[must_use = "Owner-private scan pages require explicit checked disposal"]
pub struct LocalScanResult<'a> {
    frontier: u64,
    rows: samueldb_resource::ChargedBuffer<'a, Vec<LocalScanRow<'a>>>,
    has_more: bool,
}
#[cfg(feature = "d1c-id1")]
impl<'a> LocalScanResult<'a> {
    pub fn frontier(&self) -> u64 {
        self.frontier
    }
    pub fn rows(&self) -> &[LocalScanRow<'a>] {
        self.rows.as_slice()
    }
    pub fn has_more(&self) -> bool {
        self.has_more
    }
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        release_local_scan_rows(self.rows)
    }
}
#[cfg(feature = "d1c-id1")]
fn release_local_scan_rows<'a>(
    mut rows: samueldb_resource::ChargedBuffer<'a, Vec<LocalScanRow<'a>>>,
) -> samueldb_error::Result<()> {
    let mut result = Ok(());
    while let Some(row) = rows.swap_remove_owned(0) {
        result = result.and(row.release_checked());
    }
    result.and(rows.release_checked())
}
/// Copy each Model-verified live member in exact declared-key order into a
/// prepaid private result. The borrowed Model range remains exact owner
/// custody until its explicit disposition, even on late failure/cancellation.
#[cfg(feature = "d1c-id1")]
fn copy_local_range<'a>(
    range: samueldb_model::DurablePrivateRange<'_, 'a>,
    frontier: u64,
    page_size: u64,
    g: &mut samueldb_resource::RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<LocalScanResult<'a>> {
    let count = u64::try_from(range.rows().len()).map_err(|_| crate::replay_exhausted());
    let mut rows = match count.and_then(|count| {
        if page_size == 0 || count > page_size || (range.has_more() && count != page_size) {
            return Err(crate::replay_corrupt());
        }
        g.try_retained_vector(count)
    }) {
        Ok(rows) => rows,
        Err(e) => {
            range.release_checked()?;
            return Err(e);
        }
    };
    let has_more = range.has_more();
    let copied = (|| {
        for version in range.rows() {
            local_read_checkpoint(cancel)?;
            if version.position() == 0
                || version.position() > frontier
                || !version.key().same_ledger(g)
            {
                return Err(crate::replay_corrupt());
            }
            let value = version.row().ok_or_else(crate::replay_corrupt)?;
            let key = version.key().copy_charged(g)?;
            let row = match copy_local_owner_row(value, g, cancel) {
                Ok(row) => row,
                Err(e) => {
                    key.release_checked()?;
                    return Err(e);
                }
            };
            if let Err(row) = rows.try_push_owned(LocalScanRow {
                key,
                position: version.position(),
                row,
            }) {
                row.release_checked()?;
                return Err(crate::replay_exhausted());
            }
        }
        local_read_checkpoint(cancel)
    })();
    let disposal = range.release_checked();
    if let Err(e) = copied.and(disposal) {
        release_local_scan_rows(rows)?;
        return Err(e);
    }
    Ok(LocalScanResult {
        frontier,
        rows,
        has_more,
    })
}

/// Native owner retained from the verified closed create-only lane. Current
/// scope is a nonempty atomic batch of final typed KV/relation row effects; no catalog changes,
/// public receipt, re-opened write adoption, row abort submit or readiness.
#[cfg(feature = "d1c-id1")]
pub struct LocalRowCoordinator<'h, 'a, P: samueldb_storage_api::DurableStorePort<'a>> {
    creates: crate::ReplayState<'a>,
    model: samueldb_model::DurableModelHistory<'h, 'a>,
    ledger: crate::RowOutcomeLedger<'a>,
    port: P,
    instance: P::Instance,
    object: P::ReachableObject,
    committed: LocalReservation,
    uncertain: bool,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a, P: samueldb_storage_api::DurableStorePort<'a>> LocalRowCoordinator<'h, 'a, P> {
    pub fn object(&self) -> &P::ReachableObject {
        &self.object
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.ledger.coordinates()
    }
    pub fn committed_prefix_len(&self) -> Option<usize> {
        (!self.uncertain).then_some(self.committed.prefix_len)
    }
    pub fn model_candidate(&self) -> Option<&samueldb_model::DurableModelHistory<'h, 'a>> {
        (!self.uncertain).then_some(&self.model)
    }
    pub fn outcome_candidate(&self) -> Option<&crate::RowOutcomeLedger<'a>> {
        (!self.uncertain).then_some(&self.ledger)
    }
    /// Exact earlier create outcomes retain their original coordinates; the
    /// current global F is owned by the distinct row ledger during this lane.
    pub fn create_outcome_candidate(&self) -> Option<&crate::ReplayState<'a>> {
        (!self.uncertain).then_some(&self.creates)
    }
    fn private_read_frontier(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<u64> {
        let (frontier, epoch, h) = self.ledger.coordinates();
        local_read_checkpoint(cancel)?;
        if self.uncertain
            || self.ledger.is_blocked()
            || self.model.candidate_frontier() != frontier
            || self.model.catalog().coordinates().1 != epoch
            || self.model.catalog().coordinates().2 != h
            || !matches!(attempt.phase(), samueldb_core::context::DurablePhase::Read)
            || attempt.original().is_some()
            || !attempt.same_ledger(g)
        {
            return Err(crate::replay_denied());
        }
        Ok(frontier)
    }
    /// Actual provider prefix proof is independent of the logical Model and
    /// reuses the exact last committed native coordinate, never caller facts.
    fn verify_private_read_prefix(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        frontier: u64,
        confirmed_prefix: &[u8],
        fence: &P::Fence,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<()> {
        local_read_checkpoint(cancel)?;
        let prior = self.committed;
        if confirmed_prefix.len() != prior.prefix_len {
            return Err(crate::replay_denied());
        }
        let scan = samueldb_wal::scan_segment(confirmed_prefix, prior.context, g, cancel)?;
        let exact = scan.complete()
            && !scan.sealed()
            && !scan.has_open_batch()
            && scan.observed_digest() == prior.prefix_digest
            && scan.last_commit() == frontier
            && scan
                .records()
                .last()
                .is_some_and(|r| r.ordinal() == prior.ordinal);
        scan.release_checked()?;
        if !exact {
            return Err(crate::replay_denied());
        }
        self.port.check_confirmed_read_prefix(
            &self.instance,
            &self.object,
            fence,
            attempt,
            prior.context.writer,
            prior.context.object,
            prior.sequence,
            confirmed_prefix,
            g,
        )?;
        local_read_checkpoint(cancel)
    }
    /// Current-cut owner-private D1C point GET. No historic selector, no
    /// public receipt/result gate and no recovered read/write adoption.
    /// Native and Model checks are independently current and exact.
    #[allow(clippy::too_many_arguments)]
    pub fn get_private(
        &self,
        principal: &samueldb_security::DurablePrincipal<'h, 'a, '_>,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        object_id: [u8; 16],
        descriptor: &samueldb_storage_api::D1cDescriptorView<'_>,
        key_bytes: &[u8],
        confirmed_prefix: &[u8],
        fence: &P::Fence,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<LocalPointResult<'a>> {
        use samueldb_security::DurableAction;
        let frontier = self.private_read_frontier(attempt, g, cancel)?;
        // Pre-authorize requested name before any target lookup, key decode
        // or disclosure of current confirmed prefix status.
        let authorization =
            principal.authorize_lookup(attempt, DurableAction::Get, descriptor.name(), g)?;
        let owner = self
            .model
            .catalog()
            .candidate_at_with_cancel(
                attempt,
                self.model.catalog().coordinates().0,
                object_id,
                g,
                cancel,
            )?
            .ok_or_else(crate::replay_denied)?;
        owner.validate_private(attempt, g)?;
        let actual_name =
            core::str::from_utf8(owner.name_bytes()).map_err(|_| crate::replay_corrupt())?;
        authorization.check_object(attempt, actual_name, owner.candidate_id(), g)?;
        check_local_row_descriptor(&owner, descriptor, g, cancel)?;
        let verify_prefix = |g: &mut samueldb_resource::RequestGrant<'a>| {
            self.verify_private_read_prefix(attempt, frontier, confirmed_prefix, fence, g, cancel)
        };
        verify_prefix(g)?;
        authorization.revalidate(attempt, g)?;
        let key = samueldb_storage_api::decode_d1c_key(descriptor, key_bytes, g, cancel)?;
        let found = (|| {
            let visible = self
                .model
                .candidate_at_with_cancel(attempt, frontier, object_id, &key, g, cancel)?;
            match visible {
                Some(version) => match version.row() {
                    Some(row) => {
                        if version.position() == 0 || version.position() > frontier {
                            return Err(crate::replay_corrupt());
                        }
                        Ok(Some((
                            version.position(),
                            copy_local_owner_row(row, g, cancel)?,
                        )))
                    }
                    None => Ok(None), // Exact authorized tombstone means absent, never a fabricated Null value.
                },
                None => Ok(None),
            }
        })();
        let key_disposal = key.release_checked();
        let result = match found {
            Ok(found) => {
                let result = LocalPointResult { frontier, found };
                if let Err(e) = key_disposal {
                    result.release_checked()?;
                    return Err(e);
                }
                result
            }
            Err(e) => {
                key_disposal?;
                return Err(e);
            }
        };
        // No candidate becomes visible to the caller after revocation,
        // cancellation or an independently changed native prefix.
        if let Err(e) = authorization
            .revalidate(attempt, g)
            .and_then(|_| verify_prefix(g))
            .and_then(|_| authorization.revalidate(attempt, g))
            .and_then(|_| local_read_checkpoint(cancel))
        {
            result.release_checked()?;
            return Err(e);
        }
        Ok(result)
    }
    /// Current-cut owner-private first Scan page under independent Scan
    /// permission. No opaque continuation authority has been qualified.
    /// Bounds are complete typed key atoms, lower inclusive and upper exclusive.
    #[allow(clippy::too_many_arguments)]
    pub fn scan_private(
        &self,
        principal: &samueldb_security::DurablePrincipal<'h, 'a, '_>,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        object_id: [u8; 16],
        descriptor: &samueldb_storage_api::D1cDescriptorView<'_>,
        lower: Option<&[u8]>,
        upper: Option<&[u8]>,
        page_size: u64,
        confirmed_prefix: &[u8],
        fence: &P::Fence,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<LocalScanResult<'a>> {
        use samueldb_security::DurableAction;
        let frontier = self.private_read_frontier(attempt, g, cancel)?;
        // Separate Scan right, not implied by point Get or Commit.
        let authorization =
            principal.authorize_lookup(attempt, DurableAction::Scan, descriptor.name(), g)?;
        let owner = self
            .model
            .catalog()
            .candidate_at_with_cancel(
                attempt,
                self.model.catalog().coordinates().0,
                object_id,
                g,
                cancel,
            )?
            .ok_or_else(crate::replay_denied)?;
        owner.validate_private(attempt, g)?;
        let actual_name =
            core::str::from_utf8(owner.name_bytes()).map_err(|_| crate::replay_corrupt())?;
        authorization.check_object(attempt, actual_name, owner.candidate_id(), g)?;
        check_local_row_descriptor(&owner, descriptor, g, cancel)?;
        let verify_prefix = |g: &mut samueldb_resource::RequestGrant<'a>| {
            self.verify_private_read_prefix(attempt, frontier, confirmed_prefix, fence, g, cancel)
        };
        verify_prefix(g)?;
        authorization.revalidate(attempt, g)?;
        let lo = lower
            .map(|bytes| samueldb_storage_api::decode_d1c_key(descriptor, bytes, g, cancel))
            .transpose()?;
        let hi = match upper
            .map(|bytes| samueldb_storage_api::decode_d1c_key(descriptor, bytes, g, cancel))
            .transpose()
        {
            Ok(hi) => hi,
            Err(e) => {
                lo.map_or(Ok(()), |key| key.release_checked())?;
                return Err(e);
            }
        };
        let selection = (|| {
            // No unauthenticated raw after bound: only first page at current F.
            let range = self.model.range_private(
                attempt,
                frontier,
                object_id,
                lo.as_ref(),
                hi.as_ref(),
                None,
                page_size,
                g,
                cancel,
            )?;
            copy_local_range(range, frontier, page_size, g, cancel)
        })();
        let bounds = lo
            .map_or(Ok(()), |key| key.release_checked())
            .and(hi.map_or(Ok(()), |key| key.release_checked()));
        let result = match selection {
            Ok(result) => {
                if let Err(e) = bounds {
                    result.release_checked()?;
                    return Err(e);
                }
                result
            }
            Err(e) => {
                bounds?;
                return Err(e);
            }
        };
        if let Err(e) = authorization
            .revalidate(attempt, g)
            .and_then(|_| verify_prefix(g))
            .and_then(|_| authorization.revalidate(attempt, g))
            .and_then(|_| local_read_checkpoint(cancel))
        {
            result.release_checked()?;
            return Err(e);
        }
        Ok(result)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn commit_row(
        &mut self,
        principal: &samueldb_security::DurablePrincipal<'h, 'a, '_>,
        target: LocalWalTarget<'_, 'a>,
        tx: [u8; 16],
        request: &[u8],
        descriptors: &[samueldb_storage_api::D1cObjectDescriptor<'_>],
        candidate: &[u8],
        fence: &mut P::Fence,
        g: &mut samueldb_resource::RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> samueldb_error::Result<LocalCreateProgress> {
        use crate::TerminalCandidateProgress;
        use samueldb_core::context::DurablePhase;
        use samueldb_security::DurableAction;
        use samueldb_storage_api::{decode_d1c_write_request, D1cRowEffect};
        let prior = self.committed;
        let (frontier, epoch, h) = self.ledger.coordinates();
        if self.uncertain
            || self.model.candidate_frontier() != frontier
            || target.context != prior.context
            || target.physical_id != prior.physical_id
            || target.sequence <= prior.sequence
            || !matches!(target.attempt.phase(), DurablePhase::Write)
        {
            return Err(crate::replay_denied());
        }
        let commit_auth = principal.authorize(target.attempt, DurableAction::Commit, g)?;
        let original = target.attempt.original().ok_or_else(crate::replay_denied)?;
        let binding = crate::RowReplayBinding {
            key: crate::ReplayKey {
                store: original.store_id().bytes(),
                tenant: original.scope().tenant(),
                client: original.scope().client(),
                window: original.window(),
                kind: original.kind(),
                key: original.key(),
            },
            tx,
            digest: original.digest(),
        };
        // Require exact original bytes/digest before looking up private state.
        let decoded = decode_d1c_write_request(request, descriptors, g, cancel)?;
        if decoded.store() != binding.key.store
            || decoded.tenant() != binding.key.tenant
            || decoded.epoch() != epoch
            || decoded.digest(g, cancel)? != binding.digest
            || binding.key.kind != "d1c.write"
        {
            return Err(crate::replay_denied());
        }
        // Count exact verified final effects; only the resource grant limits
        // backing. The physical order is the canonical request order.
        let mut count = 0u64;
        let mut mutations = decoded.mutations();
        while mutations.next(g, cancel)?.is_some() {
            count = count.checked_add(1).ok_or_else(crate::replay_exhausted)?;
        }
        mutations.finish()?;
        if count == 0 {
            return Err(crate::replay_denied());
        }
        let mut typed = g.try_retained_vector(count)?;
        let mut authorizations = match g.try_retained_vector(count) {
            Ok(v) => v,
            Err(e) => {
                typed.release_checked()?;
                return Err(e);
            }
        };
        let loaded = (|| {
            let mut cursor = decoded.mutations();
            while let Some(mutation) = cursor.next(g, cancel)? {
                // The request decoder validates exactly one matching
                // descriptor; account for this explicit owner selection.
                let mut descriptor = None;
                for d in descriptors {
                    g.consume_work(1)?;
                    if d.object_id == mutation.object_id {
                        descriptor = Some(d.descriptor);
                        break;
                    }
                }
                let descriptor = descriptor.ok_or_else(crate::replay_denied)?;
                let action = match mutation.effect {
                    D1cRowEffect::Put(_) => DurableAction::Put,
                    D1cRowEffect::Delete => DurableAction::Delete,
                };
                let authorization =
                    principal.authorize_lookup(target.attempt, action, descriptor.name(), g)?;
                let owner = self
                    .model
                    .catalog()
                    .candidate_at(
                        target.attempt,
                        self.model.catalog().coordinates().0,
                        mutation.object_id,
                        g,
                    )?
                    .ok_or_else(crate::replay_denied)?;
                owner.validate_private(target.attempt, g)?;
                let actual_name = core::str::from_utf8(owner.name_bytes())
                    .map_err(|_| crate::replay_corrupt())?;
                authorization.check_object(target.attempt, actual_name, owner.candidate_id(), g)?;
                check_local_row_descriptor(&owner, descriptor, g, cancel)?;
                let row = decode_local_row(descriptor, mutation, g, cancel)?;
                if let Err(row) = typed.try_push_owned(row) {
                    row.release_checked()?;
                    return Err(crate::replay_exhausted());
                }
                authorizations
                    .try_push_owned(authorization)
                    .map_err(|_| crate::replay_exhausted())?;
            }
            cursor.finish()?;
            Ok(())
        })();
        if let Err(e) = loaded {
            release_local_rows(typed).and(authorizations.release_checked())?;
            return Err(e);
        }
        // The exact request's authorized owner identities are verified before
        // exposing even private prefix validation. If geometry or candidate
        // parsing refuses, settle all transient row and authorization backing.
        let checked_scan = (|| {
            let prefix = candidate
                .get(..prior.prefix_len)
                .ok_or_else(crate::replay_denied)?;
            let prefix_scan = samueldb_wal::scan_segment(prefix, target.context, g, cancel)?;
            let exact = prefix_scan.complete()
                && !prefix_scan.sealed()
                && !prefix_scan.has_open_batch()
                && prefix_scan.observed_digest() == prior.prefix_digest
                && prefix_scan.last_commit() == frontier
                && prefix_scan
                    .records()
                    .last()
                    .is_some_and(|r| r.ordinal() == prior.ordinal);
            prefix_scan.release_checked()?;
            if !exact {
                return Err(crate::replay_denied());
            }
            let physical = target.checked_binding(prior.prefix_len, candidate.len(), g)?;
            if physical.media() != prior.media {
                return Err(crate::replay_denied());
            }
            let first = prior
                .ordinal
                .checked_add(1)
                .ok_or_else(crate::replay_exhausted)?;
            let scan = samueldb_wal::scan_segment(candidate, target.context, g, cancel)?;
            let terminal = match scan.records().last() {
                Some(record) => record.ordinal(),
                None => {
                    scan.release_checked()?;
                    return Err(crate::replay_corrupt());
                }
            };
            Ok((physical, scan, first, terminal))
        })();
        let (physical, scan, first, terminal) = match checked_scan {
            Ok(v) => v,
            Err(e) => {
                release_local_rows(typed).and(authorizations.release_checked())?;
                return Err(e);
            }
        };
        let result = (|| {
            // Finish every logical/authorization preflight before creating a
            // physical write token. Its retained original custody cannot be
            // abandoned on an ordinary stale/no-op/scope refusal.
            let mut refs = match g.try_retained_vector(count) {
                Ok(v) => v,
                Err(e) => {
                    release_local_rows(typed).and(authorizations.release_checked())?;
                    return Err(e);
                }
            };
            for row in typed.as_slice() {
                if refs.try_push_owned(row.mutation()).is_err() {
                    refs.release_checked()
                        .and(release_local_rows(typed))
                        .and(authorizations.release_checked())?;
                    return Err(crate::replay_exhausted());
                }
            }
            let prepared = self
                .model
                .prepare_batch(target.attempt, frontier, refs.as_slice(), g);
            let release = refs.release_checked().and(release_local_rows(typed));
            let append = match prepared {
                Ok(a) => {
                    if let Err(e) = release {
                        a.discard_before_submission()
                            .and(authorizations.release_checked())?;
                        return Err(e);
                    }
                    a
                }
                Err(e) => {
                    release.and(authorizations.release_checked())?;
                    return Err(e);
                }
            };
            let outcome = match self.ledger.prepare_scanned_terminal(
                binding,
                &scan,
                first,
                Some(request),
                descriptors,
                g,
                cancel,
            ) {
                Ok(o) => o,
                Err(e) => {
                    append
                        .discard_before_submission()
                        .and(authorizations.release_checked())?;
                    return Err(e);
                }
            };
            let revalidate = |g: &mut samueldb_resource::RequestGrant<'a>| {
                commit_auth.revalidate(target.attempt, g)?;
                for authorization in authorizations.as_slice() {
                    g.consume_work(1)?;
                    authorization.revalidate(target.attempt, g)?;
                }
                Ok(())
            };
            if let Err(e) = revalidate(g) {
                outcome
                    .discard_before_submission()
                    .and(append.discard_before_submission())
                    .and(authorizations.release_checked())?;
                return Err(e);
            }
            let write = match samueldb_wal::PreparedWalWrite::prepare_row_batch(
                &physical, &scan, first, request, g, cancel,
            ) {
                Ok(write) => write,
                Err(e) => {
                    outcome
                        .discard_before_submission()
                        .and(append.discard_before_submission())
                        .and(authorizations.release_checked())?;
                    return Err(e);
                }
            };
            // Revalidate the original policy after the expensive physical
            // candidate preparation as well, immediately before submission.
            let final_auth = revalidate(g).and(authorizations.release_checked());
            if let Err(e) = final_auth {
                write
                    .discard_before_submission()
                    .and(outcome.discard_before_submission())
                    .and(append.discard_before_submission())?;
                return Err(e);
            }
            let observed =
                match write.append(&self.port, &self.instance, &self.object, fence, g, cancel) {
                    Ok(o) => o,
                    // WAL's append Err exclusively means no possible provider
                    // submit. All post-submit errors return a checked Unknown.
                    Err(e) => {
                        outcome
                            .discard_before_submission()
                            .and(append.discard_before_submission())?;
                        return Err(e);
                    }
                };
            match outcome.reconcile(&observed, g) {
                Ok(TerminalCandidateProgress::NoSubmission) => {
                    append.discard_before_submission()?;
                    Ok(LocalCreateProgress::NoSubmission)
                }
                Ok(TerminalCandidateProgress::ExactBarrierAwaitingApply) => {
                    match append.try_install_private(g) {
                        Ok(d) => match d.release_checked() {
                            Ok(()) => Ok(LocalCreateProgress::InstalledPrivate),
                            Err(e) => {
                                self.uncertain = true;
                                let _ = self.port.fence_original_uncertain(
                                    &self.instance,
                                    &self.object,
                                    fence,
                                    &physical,
                                    g,
                                );
                                Err(e)
                            }
                        },
                        Err((e, append)) => {
                            append.retain_unresolved();
                            self.uncertain = true;
                            let _ = self.port.fence_original_uncertain(
                                &self.instance,
                                &self.object,
                                fence,
                                &physical,
                                g,
                            );
                            Err(e)
                        }
                    }
                }
                _ => {
                    append.retain_unresolved();
                    self.uncertain = true;
                    let _ = self.port.fence_original_uncertain(
                        &self.instance,
                        &self.object,
                        fence,
                        &physical,
                        g,
                    );
                    Ok(LocalCreateProgress::Uncertain)
                }
            }
        })();
        let digest = scan.observed_digest();
        let settled = scan.release_checked();
        if settled.is_err() && matches!(result, Ok(LocalCreateProgress::InstalledPrivate)) {
            self.uncertain = true;
            let _ = self.port.fence_original_uncertain(
                &self.instance,
                &self.object,
                fence,
                &physical,
                g,
            );
        }
        if self.uncertain {
            self.model.retain_unresolved();
            self.ledger.retain_unresolved();
            self.creates.retain_unresolved();
            return Ok(LocalCreateProgress::Uncertain);
        }
        settled?;
        if matches!(result, Ok(LocalCreateProgress::InstalledPrivate)) {
            if self.ledger.coordinates()
                != (
                    frontier
                        .checked_add(1)
                        .ok_or_else(crate::replay_exhausted)?,
                    epoch,
                    h,
                )
                || self.model.candidate_frontier() != self.ledger.coordinates().0
            {
                self.uncertain = true;
                self.model.retain_unresolved();
                self.ledger.retain_unresolved();
                self.creates.retain_unresolved();
                let _ = self.port.fence_original_uncertain(
                    &self.instance,
                    &self.object,
                    fence,
                    &physical,
                    g,
                );
                return Ok(LocalCreateProgress::Uncertain);
            }
            self.committed = LocalReservation {
                tx,
                ordinal: terminal,
                sequence: target.sequence,
                prefix_digest: digest,
                prefix_len: candidate.len(),
                ..prior
            };
        }
        result
    }
    pub fn release_checked(mut self) -> samueldb_error::Result<()> {
        if self.uncertain {
            self.model.retain_unresolved();
            self.ledger.retain_unresolved();
            self.creates.retain_unresolved();
            return Err(samueldb_error::G1vError::unavailable_fence(
                samueldb_error::OperationPhase::Cleanup,
            ));
        }
        self.model
            .release_checked()
            .and(self.ledger.release_checked())
            .and(self.creates.release_checked())
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod local_row_decode_tests {
    use super::*;
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_storage_api::{
        decode_d1c_descriptor, encode_cv1_sequence, encode_d1c_descriptor, D1cDescriptorShape,
        D1cField, D1cRowEffect, D1cRowMutation,
    };
    #[test]
    fn relation_decode_retains_ordered_exact_cells_and_settles() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 200_000)
            .with(Dimension::RetainedBytes, 200_000)
            .with(Dimension::InputBytes, 200_000)
            .with(Dimension::OutputBytes, 200_000)
            .with(Dimension::WorkUnits, 1_000_000)
            .with(Dimension::NestingDepth, 8);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let fields = [
            D1cField {
                id: 1u128.to_be_bytes(),
                name: "id",
                type_code: 1,
                nullable: false,
            },
            D1cField {
                id: 2u128.to_be_bytes(),
                name: "value",
                type_code: 2,
                nullable: true,
            },
            D1cField {
                id: 3u128.to_be_bytes(),
                name: "info",
                type_code: 4,
                nullable: true,
            },
        ];
        let bytes = encode_d1c_descriptor(
            1,
            "relation",
            D1cDescriptorShape::Relation {
                primary: fields[0].id,
                fields: &fields,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let descriptor = decode_d1c_descriptor(bytes.as_slice(), &mut g, &c).unwrap();
        let key = [3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1];
        let decimal = [4, 8, 3, 2, 1, 123, 3, 2, 2, 1];
        let text = [6, 2, 0xc3, 0xa9];
        let row = encode_cv1_sequence(&[&key, &decimal, &text], &mut g, &c).unwrap();
        let effect = D1cRowMutation {
            object_id: 2u128.to_be_bytes(),
            key: &key,
            old_position: None,
            effect: D1cRowEffect::Put(row.as_slice()),
        };
        let candidate = decode_local_row(&descriptor, effect, &mut g, &c).unwrap();
        let mutation = candidate.mutation();
        assert_eq!(mutation.object, effect.object_id);
        assert!(matches!(mutation.key, samueldb_model::Value::Integer(_)));
        let Some(samueldb_model::DurableRowInput::Relation(values)) = mutation.input else {
            panic!("relation expected");
        };
        assert!(matches!(
            values,
            [
                samueldb_model::Value::Integer(_),
                samueldb_model::Value::Decimal(_),
                samueldb_model::Value::Text(_)
            ]
        ));
        candidate.release_checked().unwrap();
        let deleted = decode_local_row(
            &descriptor,
            D1cRowMutation {
                effect: D1cRowEffect::Delete,
                old_position: Some(1),
                ..effect
            },
            &mut g,
            &c,
        )
        .unwrap();
        assert!(deleted.mutation().input.is_none());
        deleted.release_checked().unwrap();
        let wrong = encode_cv1_sequence(&[&key, &text, &decimal], &mut g, &c).unwrap();
        assert!(decode_local_row(
            &descriptor,
            D1cRowMutation {
                effect: D1cRowEffect::Put(wrong.as_slice()),
                ..effect
            },
            &mut g,
            &c
        )
        .is_err());
        c.store(true, Ordering::Release);
        assert!(decode_local_row(&descriptor, effect, &mut g, &c).is_err());
        wrong.release_checked().unwrap();
        row.release_checked().unwrap();
        bytes.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn private_point_copy_preserves_exact_owner_cells_and_distinct_absence() {
        use samueldb_model::{DurablePrivateRow, Value};
        use samueldb_storage_api::{encode_d1c_row, D1cTypedField};
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 200_000)
            .with(Dimension::RetainedBytes, 200_000)
            .with(Dimension::InputBytes, 200_000)
            .with(Dimension::OutputBytes, 200_000)
            .with(Dimension::WorkUnits, 1_000_000)
            .with(Dimension::NestingDepth, 8);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let ids = [
            1u128.to_be_bytes(),
            2u128.to_be_bytes(),
            3u128.to_be_bytes(),
        ];
        let fields = [
            D1cField {
                id: ids[0],
                name: "id",
                type_code: 1,
                nullable: false,
            },
            D1cField {
                id: ids[1],
                name: "decimal",
                type_code: 2,
                nullable: true,
            },
            D1cField {
                id: ids[2],
                name: "nullable",
                type_code: 4,
                nullable: true,
            },
        ];
        let bytes = encode_d1c_descriptor(
            1,
            "row",
            D1cDescriptorShape::Relation {
                primary: ids[0],
                fields: &fields,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let descriptor = decode_d1c_descriptor(bytes.as_slice(), &mut g, &c).unwrap();
        let key = [3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1];
        let decimal = [4, 8, 3, 2, 1, 123, 3, 2, 2, 1];
        let row = encode_cv1_sequence(&[&key, &decimal, &[0, 0]], &mut g, &c).unwrap();
        let source = decode_local_row(
            &descriptor,
            D1cRowMutation {
                object_id: 2u128.to_be_bytes(),
                key: &key,
                old_position: None,
                effect: D1cRowEffect::Put(row.as_slice()),
            },
            &mut g,
            &c,
        )
        .unwrap();
        let original = source.value.as_ref().unwrap();
        let copy = copy_local_owner_row(original, &mut g, &c).unwrap();
        let result = LocalPointResult {
            frontier: 7,
            found: Some((5, copy)),
        };
        assert_eq!(result.frontier(), 7);
        assert_eq!(result.position(), Some(5));
        let Some(DurablePrivateRow::Relation(values)) = result.row() else {
            panic!("found relation");
        };
        let values = values.as_slice();
        assert!(matches!(
            values,
            [Value::Integer(_), Value::Decimal(_), Value::Null]
        ));
        let restored = encode_d1c_row(
            &descriptor,
            &values[0],
            &[
                D1cTypedField {
                    id: ids[0],
                    value: &values[0],
                },
                D1cTypedField {
                    id: ids[1],
                    value: &values[1],
                },
                D1cTypedField {
                    id: ids[2],
                    value: &values[2],
                },
            ],
            &mut g,
            &c,
        )
        .unwrap();
        assert_eq!(restored.as_slice(), row.as_slice());
        restored.release_checked().unwrap();
        result.release_checked().unwrap();
        // Disposing a private result cannot consume the retained owner row.
        assert!(
            matches!(source.value.as_ref(),Some(DurablePrivateRow::Relation(v)) if v.as_slice().len()==3)
        );
        let foreign = ResourceLedger::new(q);
        let mut other = foreign.admit(Estimate::known(q)).unwrap();
        assert!(copy_local_owner_row(original, &mut other, &c).is_err());
        other.release_checked().unwrap();
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
        c.store(true, Ordering::Release);
        assert!(copy_local_owner_row(original, &mut g, &c).is_err());
        let absent = LocalPointResult {
            frontier: 7,
            found: None,
        };
        assert_eq!(absent.frontier(), 7);
        assert_eq!(absent.position(), None);
        assert!(absent.row().is_none());
        absent.release_checked().unwrap();
        source.release_checked().unwrap();
        row.release_checked().unwrap();
        bytes.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
