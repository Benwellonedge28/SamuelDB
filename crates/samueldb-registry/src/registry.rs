//! # Ownership
//! Fresh trusted-host root, static active generation and counted original Pending/Adopted records.
//! # Does not own
//! Provider qualification evidence or execution, user authorization, lifecycle Ready or commitment.
//! # Concurrency
//! One native gate orders bind, retirement, acquisition, adoption and release. Fixed precharged
//! reusable slots; no allocation, provider callback or resource disposal under the gate.
//! # Resource safety
//! A lease carries the original owner grant. Root loss with unresolved records fences that ledger.

use crate::provider::{BindingKey, ReleasedLease};
#[cfg(feature = "g1-v")]
use crate::registration::ReviewedSpecializedAssembly;
#[cfg(feature = "d1c-id1")]
use crate::{compatibility::compare_d1c, ReviewedD1cStaticRecord};
#[cfg(feature = "g1-v")]
use crate::{
    compatibility::{compare_exact, compare_q0_fields},
    ReviewedK1PointStaticRecord, ReviewedQ0AggregateStaticRecord, ReviewedQ0GroupedStaticRecord,
    ReviewedQ0JoinStaticRecord, ReviewedQ0OrderedStaticRecord, ReviewedQ0StaticRecord,
    ReviewedStaticRecord,
};
use crate::{
    refusal, unavailable, ActiveBinding, ApprovedStaticBinding, Compatibility, Descriptor,
    LocalScope, Offer, QualifiedPort, Role,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{checked_host_len, ChargedBuffer, Dimension, RequestGrant};
use std::sync::{Mutex, MutexGuard};

fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LeaseState {
    Pending,
    Adopted,
    #[cfg(feature = "relocation-fixture")]
    Excluded,
    #[cfg(feature = "private-staging-settlement-fixture")]
    PendingPrivateSuccessor,
}
struct LeaseRecord<'a> {
    id: u64,
    key: BindingKey,
    phase: LeaseState,
    #[cfg(feature = "d1c-id1")]
    store: Option<[u8; 16]>,
    #[cfg(feature = "relocation-fixture")]
    exclusion: Option<relocation::RelocationRecord>,
    #[cfg(feature = "private-staging-settlement-fixture")]
    handoff: Option<PrivateHandoffRecord<'a>>,
    #[cfg(feature = "private-staging-settlement-fixture")]
    private_original: Option<u64>,
    #[cfg(any(
        feature = "relocation-fixture",
        feature = "private-staging-settlement-fixture"
    ))]
    grant: Option<RequestGrant<'a>>,
    #[cfg(not(any(
        feature = "relocation-fixture",
        feature = "private-staging-settlement-fixture"
    )))]
    grant: RequestGrant<'a>,
}
struct State<'a> {
    bootstrap_issued: bool,
    generation: u64,
    active: Option<BindingKey>,
    next_lease: u64,
    pending: u64,
    adopted: u64,
    book: ChargedBuffer<'a, Vec<Option<LeaseRecord<'a>>>>,
}

pub struct Registry<'a> {
    capacity: u64,
    state: Mutex<State<'a>>,
}

/// Exact live root borrow plus inert view of one generation. Not a grant.
pub struct RegistryView<'r, 'a> {
    pub(crate) root: &'r Registry<'a>,
    pub(crate) generation: u64,
    pub(crate) active: Option<BindingKey>,
}
impl<'r, 'a> RegistryView<'r, 'a> {
    /// Preserve this exact borrowed owner root and inert observation. This is
    /// neither a new binding nor evidence that its generation remains current.
    pub const fn project_same_root(&self) -> Self {
        Self {
            root: self.root,
            generation: self.generation,
            active: self.active,
        }
    }
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    /// Inert identity check on original root borrows; not a live grant.
    pub fn same_root(&self, other: &RegistryView<'_, 'a>) -> bool {
        core::ptr::eq(self.root, other.root)
    }
}

/// Non-Clone, private owner capability. Created once through exclusive host root access.
pub struct BootstrapAuthority<'r, 'a> {
    root: &'r Registry<'a>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegistryUsage {
    pub generation: u64,
    pub active: bool,
    pub pending: u64,
    pub adopted: u64,
}

impl<'a> Registry<'a> {
    pub fn required_book_bytes(capacity: u64) -> Result<u64> {
        let slot = u64::try_from(core::mem::size_of::<Option<LeaseRecord<'a>>>())
            .map_err(|_| overflow())?;
        capacity.checked_mul(slot).ok_or_else(overflow)
    }
    pub fn required_lease_retained_bytes() -> Result<u64> {
        u64::try_from(core::mem::size_of::<LeaseRecord<'a>>()).map_err(|_| overflow())
    }

    /// Trusted host allocates a fresh isolated registry before exposing any view.
    /// Operational book capacity is supplied by the host; no fixed semantic cap.
    pub fn new(mut book_grant: RequestGrant<'a>, capacity: u64) -> Result<Self> {
        // Fill logical slots before any synchronization or provider operation.
        book_grant.consume_work(capacity)?;
        let n = checked_host_len(capacity)?;
        let mut book = book_grant.try_vector::<Option<LeaseRecord<'a>>>(capacity)?;
        for _ in 0..n {
            book.try_push_owned(None).map_err(|_| exhausted())?;
        }
        Ok(Self {
            capacity,
            state: Mutex::new(State {
                bootstrap_issued: false,
                generation: 0,
                active: None,
                next_lease: 0,
                pending: 0,
                adopted: 0,
                book,
            }),
        })
    }

    pub fn bootstrap(&mut self) -> Result<BootstrapAuthority<'_, 'a>> {
        let state = self.state.get_mut().map_err(|_| unavailable())?;
        if state.bootstrap_issued {
            return Err(refusal(ErrorCode::Denied));
        }
        state.bootstrap_issued = true;
        Ok(BootstrapAuthority { root: self })
    }

    fn lock(&self) -> Result<MutexGuard<'_, State<'a>>> {
        self.state.lock().map_err(|_| unavailable())
    }

    pub fn view(&self) -> Result<RegistryView<'_, 'a>> {
        let s = self.lock()?;
        Ok(RegistryView {
            root: self,
            generation: s.generation,
            active: s.active,
        })
    }

    pub fn usage(&self) -> Result<RegistryUsage> {
        let s = self.lock()?;
        Ok(RegistryUsage {
            generation: s.generation,
            active: s.active.is_some(),
            pending: s.pending,
            adopted: s.adopted,
        })
    }

    fn matching_view(&self, view: &RegistryView<'_, 'a>, key: BindingKey) -> Result<()> {
        if !core::ptr::eq(self, view.root) {
            return Err(refusal(ErrorCode::Denied));
        }
        if view.generation != key.generation || view.active != Some(key) {
            return Err(refusal(ErrorCode::Unavailable));
        }
        Ok(())
    }

    pub(crate) fn acquire<'h, P>(
        &'h self,
        binding: &ActiveBinding<'h, 'a, P>,
        view: &RegistryView<'_, 'a>,
        offer: Offer,
        role: Role,
        scope: LocalScope,
        mut grant: RequestGrant<'a>,
    ) -> Result<QualifiedPort<'h, 'a, P>> {
        if !core::ptr::eq(self, binding.root) || scope != binding.key.scope {
            return Err(refusal(ErrorCode::Denied));
        }
        self.matching_view(view, binding.key)?;
        if offer.scope != scope {
            return Err(refusal(ErrorCode::Denied));
        }
        if offer.generation != binding.key.generation || offer.descriptor != binding.key.descriptor
        {
            return Err(refusal(ErrorCode::Unavailable));
        }
        if role != binding.key.descriptor.role() {
            return Err(refusal(ErrorCode::Unsupported));
        }
        // Refuse a foreign ledger before charging it. Read-only comparison,
        // then drop the guard before actual reservation accounting.
        {
            let s = self.lock()?;
            if !s.book.same_ledger(&grant) {
                return Err(refusal(ErrorCode::Denied));
            }
        }
        // Capacity decisions concern only an already verified original owner
        // ledger. A foreign zero-byte grant is still a scope refusal, not a
        // resource oracle whose result depends on the supplied amount.
        if grant.held().get(Dimension::RetainedBytes) < Self::required_lease_retained_bytes()? {
            return Err(exhausted());
        }
        // Precharge conservative slot search work before insertion gate.
        grant.consume_work(self.capacity)?;
        let (id, slot) = {
            let mut s = self.lock()?;
            // Pure identity observation; no resource callback/lock.
            if !s.book.same_ledger(&grant) {
                return Err(refusal(ErrorCode::Denied));
            }
            if s.active != Some(binding.key) || s.generation != binding.key.generation {
                return Err(refusal(ErrorCode::Unavailable));
            }
            let next = s.next_lease.checked_add(1).ok_or_else(overflow)?;
            let pending = s.pending.checked_add(1).ok_or_else(overflow)?;
            let slot = s
                .book
                .as_slice()
                .iter()
                .position(Option::is_none)
                .ok_or_else(exhausted)?;
            // Known vacant preallocated slot: no replacement/destruction or heap growth.
            s.book.as_mut_slice()[slot] = Some(LeaseRecord {
                id: next,
                key: binding.key,
                phase: LeaseState::Pending,
                #[cfg(feature = "d1c-id1")]
                store: None,
                #[cfg(feature = "relocation-fixture")]
                exclusion: None,
                #[cfg(feature = "private-staging-settlement-fixture")]
                handoff: None,
                #[cfg(feature = "private-staging-settlement-fixture")]
                private_original: None,
                #[cfg(any(
                    feature = "relocation-fixture",
                    feature = "private-staging-settlement-fixture"
                ))]
                grant: Some(grant),
                #[cfg(not(any(
                    feature = "relocation-fixture",
                    feature = "private-staging-settlement-fixture"
                )))]
                grant,
            });
            s.next_lease = next;
            s.pending = pending;
            (next, slot)
        };
        Ok(QualifiedPort {
            root: self,
            adapter: binding.adapter,
            key: binding.key,
            lease_id: id,
            slot,
            released: false,
        })
    }

    fn matching_record<'s, P>(
        &self,
        s: &'s State<'a>,
        token: &QualifiedPort<'_, 'a, P>,
    ) -> Result<&'s LeaseRecord<'a>> {
        if token.released || !core::ptr::eq(self, token.root) {
            return Err(refusal(ErrorCode::Denied));
        }
        let record = s
            .book
            .as_slice()
            .get(token.slot)
            .and_then(Option::as_ref)
            .ok_or_else(|| refusal(ErrorCode::Denied))?;
        if record.id != token.lease_id || record.key != token.key {
            return Err(refusal(ErrorCode::Denied));
        }
        Ok(record)
    }

    pub(crate) fn validate_pending<P>(
        &self,
        token: &QualifiedPort<'_, 'a, P>,
        view: &RegistryView<'_, 'a>,
    ) -> Result<()> {
        self.matching_view(view, token.key)?;
        let s = self.lock()?;
        let record = self.matching_record(&s, token)?;
        if record.phase != LeaseState::Pending || s.active != Some(token.key) {
            return Err(refusal(ErrorCode::Unavailable));
        }
        Ok(())
    }

    /// Local admission exclusion only, not a durable writer grant or external
    /// StoreID transfer. Claim is counted with the original pending lease and
    /// survives retirement and unresolved owner cleanup.
    #[cfg(feature = "d1c-id1")]
    pub(crate) fn claim_durable_store<P>(
        &self,
        token: &QualifiedPort<'_, 'a, P>,
        view: &RegistryView<'_, 'a>,
        store: [u8; 16],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.matching_view(view, token.key)?;
        if store == [0; 16] || token.key.descriptor.role() != Role::LocalDurableEnginePort {
            return Err(refusal(ErrorCode::Denied));
        }
        {
            let s = self.lock()?;
            let record = self.matching_record(&s, token)?;
            if !s.book.same_ledger(grant)
                || record.phase != LeaseState::Pending
                || record.store.is_some()
                || s.active != Some(token.key)
            {
                return Err(refusal(ErrorCode::Denied));
            }
        }
        // Charge the bounded full book scan before the one exclusion gate.
        grant.consume_work(self.capacity)?;
        let mut s = self.lock()?;
        let record = self.matching_record(&s, token)?;
        if record.phase != LeaseState::Pending
            || record.store.is_some()
            || s.active != Some(token.key)
            || !s.book.same_ledger(grant)
        {
            return Err(refusal(ErrorCode::Denied));
        }
        // Scope and generation do not partition a StoreID within this root.
        // Pending, adopted, retired and unresolved records all exclude reuse.
        if s.book
            .as_slice()
            .iter()
            .flatten()
            .any(|r| r.store == Some(store))
        {
            return Err(unavailable());
        }
        s.book.as_mut_slice()[token.slot]
            .as_mut()
            .ok_or_else(unavailable)?
            .store = Some(store);
        Ok(())
    }

    pub(crate) fn adopt_pending<P>(
        &self,
        token: &mut QualifiedPort<'_, 'a, P>,
        view: &RegistryView<'_, 'a>,
    ) -> Result<()> {
        self.matching_view(view, token.key)?;
        let mut s = self.lock()?;
        let record = self.matching_record(&s, token)?;
        if record.phase != LeaseState::Pending || s.active != Some(token.key) {
            return Err(refusal(ErrorCode::Unavailable));
        }
        // D1C local adoption is never permitted without the original
        // counted StoreID claim. G1-V adoption remains unchanged.
        #[cfg(feature = "d1c-id1")]
        if record.store.is_none() {
            return Err(refusal(ErrorCode::Denied));
        }
        let pending = s.pending.checked_sub(1).ok_or_else(unavailable)?;
        let adopted = s.adopted.checked_add(1).ok_or_else(overflow)?;
        let record = s
            .book
            .as_mut_slice()
            .get_mut(token.slot)
            .and_then(Option::as_mut)
            .ok_or_else(unavailable)?;
        record.phase = LeaseState::Adopted;
        s.pending = pending;
        s.adopted = adopted;
        Ok(())
    }

    /// Match original lease even after retirement; no provider callback under gate.
    pub(crate) fn is_pending<P>(&self, token: &QualifiedPort<'_, 'a, P>) -> Result<bool> {
        let s = self.lock()?;
        Ok(self.matching_record(&s, token)?.phase == LeaseState::Pending)
    }

    pub(crate) fn validate_cleanup_port<P>(&self, token: &QualifiedPort<'_, 'a, P>) -> Result<()> {
        let s = self.lock()?;
        let _record = self.matching_record(&s, token)?;
        #[cfg(feature = "private-staging-settlement-fixture")]
        if _record.handoff.is_some() {
            return Err(unavailable());
        }
        Ok(())
    }

    pub(crate) fn same_lease_ledger<P>(
        &self,
        token: &QualifiedPort<'_, 'a, P>,
        grant: &RequestGrant<'a>,
    ) -> Result<bool> {
        let s = self.lock()?;
        self.matching_record(&s, token)?;
        Ok(s.book.same_ledger(grant))
    }

    pub(crate) fn validate_live_port<P>(&self, token: &QualifiedPort<'_, 'a, P>) -> Result<()> {
        let s = self.lock()?;
        let record = self.matching_record(&s, token)?;
        if record.phase == LeaseState::Pending && s.active != Some(token.key) {
            return Err(refusal(ErrorCode::Unavailable));
        }
        #[cfg(feature = "relocation-fixture")]
        if record.exclusion.is_some() || record.phase == LeaseState::Excluded {
            return Err(unavailable());
        }
        #[cfg(feature = "private-staging-settlement-fixture")]
        if record.private_original.is_some()
            || record.handoff.is_some()
            || record.phase == LeaseState::PendingPrivateSuccessor
        {
            return Err(unavailable());
        }
        // Adopted generation remains pinned to this exact adapter after retirement.
        Ok(())
    }

    /// The original adopted local claim is fenced irreversibly in this root.
    /// This record is inert; physical exclusion and journal authority are separate.
    #[cfg(feature = "relocation-fixture")]
    fn validate_local_source<P>(
        &self,
        state: &State<'a>,
        token: &QualifiedPort<'_, 'a, P>,
        transition: &relocation::RelocationTransition,
    ) -> Result<relocation::RelocationRecord> {
        use relocation::RelocationPhase;
        let expected = *transition.expected();
        let (RelocationPhase::FrozenSource(plan), RelocationPhase::NoWriter(next)) =
            (expected.phase(), transition.next().phase())
        else {
            return Err(refusal(ErrorCode::Denied));
        };
        if plan != next || plan.source.provider != token.descriptor().provider_qualification() {
            return Err(refusal(ErrorCode::Denied));
        }
        let record = self.matching_record(state, token)?;
        #[cfg(feature = "private-staging-settlement-fixture")]
        if record.private_original.is_some() || record.handoff.is_some() {
            return Err(unavailable());
        }
        if record.phase != LeaseState::Adopted
            || record.store != Some(plan.store.0)
            || record
                .exclusion
                .is_some_and(|existing| existing != expected)
        {
            return Err(refusal(ErrorCode::Denied));
        }
        Ok(expected)
    }

    #[cfg(feature = "relocation-fixture")]
    pub(crate) fn preflight_local_source<P>(
        &self,
        token: &QualifiedPort<'_, 'a, P>,
        transition: &relocation::RelocationTransition,
    ) -> Result<()> {
        let s = self.lock()?;
        self.validate_local_source(&s, token, transition)
            .map(|_| ())
    }

    #[cfg(feature = "relocation-fixture")]
    pub(crate) fn freeze_local_source<P>(
        &self,
        token: &QualifiedPort<'_, 'a, P>,
        transition: &relocation::RelocationTransition,
    ) -> Result<()> {
        let mut s = self.lock()?;
        let expected = self.validate_local_source(&s, token, transition)?;
        s.book.as_mut_slice()[token.slot]
            .as_mut()
            .ok_or_else(unavailable)?
            .exclusion = Some(expected);
        Ok(())
    }

    #[cfg(feature = "relocation-fixture")]
    pub(crate) fn local_source_frozen<P>(&self, token: &QualifiedPort<'_, 'a, P>) -> Result<bool> {
        let s = self.lock()?;
        Ok(self.matching_record(&s, token)?.exclusion.is_some())
    }

    pub(crate) fn release<P>(
        &self,
        token: &mut QualifiedPort<'_, 'a, P>,
    ) -> Result<ReleasedLease<'a>> {
        let grant = {
            let mut s = self.lock()?;
            let record = self.matching_record(&s, token)?;
            #[cfg(feature = "private-staging-settlement-fixture")]
            if record.private_original.is_some() || record.handoff.is_some() {
                return Err(unavailable());
            }
            let (pending, adopted) = match record.phase {
                LeaseState::Pending => {
                    (s.pending.checked_sub(1).ok_or_else(unavailable)?, s.adopted)
                }
                LeaseState::Adopted => {
                    (s.pending, s.adopted.checked_sub(1).ok_or_else(unavailable)?)
                }
                #[cfg(feature = "relocation-fixture")]
                LeaseState::Excluded => return Err(unavailable()),
                #[cfg(feature = "private-staging-settlement-fixture")]
                LeaseState::PendingPrivateSuccessor => return Err(unavailable()),
            };
            #[cfg(feature = "relocation-fixture")]
            let excluded = record.exclusion.is_some();
            let slot = s
                .book
                .as_mut_slice()
                .get_mut(token.slot)
                .ok_or_else(unavailable)?;
            #[cfg(feature = "relocation-fixture")]
            let grant = {
                let record = slot.as_mut().ok_or_else(unavailable)?;
                let grant = record.grant.take().ok_or_else(unavailable)?;
                if excluded {
                    record.phase = LeaseState::Excluded;
                } else {
                    *slot = None;
                }
                grant
            };
            #[cfg(all(
                not(feature = "relocation-fixture"),
                feature = "private-staging-settlement-fixture"
            ))]
            let grant = slot
                .take()
                .ok_or_else(unavailable)?
                .grant
                .ok_or_else(unavailable)?;
            #[cfg(not(any(
                feature = "relocation-fixture",
                feature = "private-staging-settlement-fixture"
            )))]
            let grant = slot.take().ok_or_else(unavailable)?.grant;
            s.pending = pending;
            s.adopted = adopted;
            grant
        };
        token.released = true;
        // Move exact original ticket outside gate. A selected excluded slot
        // retains its already charged book capacity but no unsettled grant.
        Ok(ReleasedLease { grant })
    }
}

#[cfg(feature = "private-staging-settlement-fixture")]
use samueldb_resource::{
    PrivateDisposalExpectation, PrivateDisposalIdentity, PrivateDisposalReceipt,
};

#[cfg(feature = "private-staging-settlement-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum PrivateHandoffState {
    Reserved,
    LeaseDisposal,
    LeaseSettled,
    Transferred,
    #[cfg(feature = "private-staging-successor-fixture")]
    QualificationPending,
    #[cfg(feature = "private-staging-successor-fixture")]
    QualifiedPrivateCustody,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    DispatchPending,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    PrivateNextCommitted,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    PrivateNoSubmission,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    PrivateDispatchUnresolved,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowRecoveryPending,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowRecovered,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowRetirementPending,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowLeaseDisposalPending,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowRetiredClaimHeld,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    RowPostStageUnresolved,
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    PlanDispositionPending,
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    PlanCompleteHeld(u64),
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    PlanRemainingHeld(u64, u64),
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    PlanDispositionUnresolved,
}

#[cfg(feature = "private-staging-settlement-fixture")]
struct PrivateHandoffRecord<'a> {
    old_id: u64,
    old_key: BindingKey,
    successor_id: u64,
    successor_key: BindingKey,
    settlement: [u8; 16],
    basis: ChargedBuffer<'a, Vec<u8>>,
    successor_grant: Option<RequestGrant<'a>>,
    disposal: PrivateDisposalExpectation<'a>,
    child_disposal: PrivateDisposalExpectation<'a>,
    state: PrivateHandoffState,
    #[cfg(feature = "private-staging-successor-fixture")]
    qualification_child: Option<PrivateDisposalIdentity<'a>>,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    qualified_operation: Option<ChargedBuffer<'a, Vec<u8>>>,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    dispatch_lineage: Option<samueldb_resource::AttemptLineage<'a>>,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    recovery_lineage: Option<samueldb_resource::AttemptLineage<'a>>,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    retirement_lineage: Option<samueldb_resource::AttemptLineage<'a>>,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    row_child_disposal: Option<PrivateDisposalExpectation<'a>>,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    row_lease_disposal: Option<PrivateDisposalExpectation<'a>>,
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    disposition_lineage: Option<samueldb_resource::AttemptLineage<'a>>,
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    next_operation: Option<ChargedBuffer<'a, Vec<u8>>>,
    #[cfg(feature = "private-staging-next-owner-fixture")]
    next_owner: Option<NextPrivateOwnerRecord<'a>>,
}

#[cfg(feature = "private-staging-settlement-fixture")]
impl PrivateHandoffRecord<'_> {
    fn transferred(&self) -> bool {
        if self.state == PrivateHandoffState::Transferred {
            return true;
        }
        #[cfg(feature = "private-staging-successor-fixture")]
        if matches!(
            self.state,
            PrivateHandoffState::QualificationPending
                | PrivateHandoffState::QualifiedPrivateCustody
        ) {
            return true;
        }
        #[cfg(feature = "private-staging-dispatch-fixture")]
        if matches!(
            self.state,
            PrivateHandoffState::DispatchPending
                | PrivateHandoffState::PrivateNextCommitted
                | PrivateHandoffState::PrivateNoSubmission
                | PrivateHandoffState::PrivateDispatchUnresolved
        ) {
            return true;
        }
        #[cfg(feature = "private-staging-row-recovery-fixture")]
        if matches!(
            self.state,
            PrivateHandoffState::RowRecoveryPending
                | PrivateHandoffState::RowRecovered
                | PrivateHandoffState::RowRetirementPending
                | PrivateHandoffState::RowLeaseDisposalPending
                | PrivateHandoffState::RowRetiredClaimHeld
                | PrivateHandoffState::RowPostStageUnresolved
        ) {
            return true;
        }
        #[cfg(feature = "private-staging-plan-disposition-fixture")]
        if matches!(
            self.state,
            PrivateHandoffState::PlanDispositionPending
                | PrivateHandoffState::PlanCompleteHeld(_)
                | PrivateHandoffState::PlanRemainingHeld(_, _)
                | PrivateHandoffState::PlanDispositionUnresolved
        ) {
            return true;
        }
        false
    }
}

/// Only trusted Core prepares this local nonserving reservation. No ordinary
/// QualifiedPort is produced by a private handoff.
#[cfg(feature = "private-staging-settlement-fixture")]
pub struct PrivateHandoffReservation<'r, 'a> {
    root: &'r Registry<'a>,
    old_id: u64,
    old_key: BindingKey,
    slot: usize,
    successor_key: BindingKey,
    settlement: [u8; 16],
    basis: ChargedBuffer<'a, Vec<u8>>,
    successor_grant: RequestGrant<'a>,
    disposal: PrivateDisposalExpectation<'a>,
    child_disposal: PrivateDisposalExpectation<'a>,
}

/// Exact original rooted local operation. No public adoption, lease or
/// dispatch methods. This object is also the same-original readback witness.
#[cfg(feature = "private-staging-settlement-fixture")]
pub struct PrivateHandoff<'r, 'a> {
    root: &'r Registry<'a>,
    slot: usize,
    old_id: u64,
    successor_id: u64,
    settlement: [u8; 16],
}

#[cfg(feature = "private-staging-settlement-fixture")]
impl<'a> Registry<'a> {
    pub(crate) fn mark_private_staging_original<P>(
        &self,
        token: &QualifiedPort<'_, 'a, P>,
        child: u64,
    ) -> Result<()> {
        let mut s = self.lock()?;
        let r = self.matching_record(&s, token)?;
        if child == 0
            || r.phase != LeaseState::Adopted
            || r.store.is_none()
            || r.handoff.is_some()
            || r.private_original.is_some()
        {
            return Err(unavailable());
        }
        #[cfg(feature = "relocation-fixture")]
        if r.exclusion.is_some() {
            return Err(unavailable());
        }
        s.book.as_mut_slice()[token.slot]
            .as_mut()
            .ok_or_else(unavailable)?
            .private_original = Some(child);
        Ok(())
    }

    pub(crate) fn private_lease_identity<P>(
        &self,
        token: &QualifiedPort<'_, 'a, P>,
    ) -> Result<PrivateDisposalIdentity<'a>> {
        let s = self.lock()?;
        let r = self.matching_record(&s, token)?;
        if r.phase != LeaseState::Adopted || r.store.is_none() || r.handoff.is_some() {
            return Err(unavailable());
        }
        #[cfg(feature = "relocation-fixture")]
        if r.exclusion.is_some() {
            return Err(unavailable());
        }
        Ok(r.grant
            .as_ref()
            .ok_or_else(unavailable)?
            .private_disposal_identity())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare_private_handoff<'r, P, Q>(
        &'r self,
        token: &QualifiedPort<'_, 'a, P>,
        successor: &ActiveBinding<'r, 'a, Q>,
        settlement: [u8; 16],
        basis: ChargedBuffer<'a, Vec<u8>>,
        successor_grant: RequestGrant<'a>,
        disposal: PrivateDisposalExpectation<'a>,
        child_disposal: PrivateDisposalExpectation<'a>,
    ) -> Result<PrivateHandoffReservation<'r, 'a>> {
        let state = self.lock()?;
        let record = self.matching_record(&state, token)?;
        if !core::ptr::eq(self, successor.root)
            || successor.key.scope != token.key.scope
            || successor.key.generation <= token.key.generation
            || successor.key.descriptor.role() != Role::LocalDurableEnginePort
            || state.active != Some(successor.key)
            || record.phase != LeaseState::Adopted
            || record.store.is_none()
            || record.handoff.is_some()
            || settlement[..8] != token.lease_id.to_be_bytes()
            || !record
                .private_original
                .is_some_and(|child| settlement[8..] == child.to_be_bytes())
            || basis.as_slice().is_empty()
            || !state.book.same_ledger(&successor_grant)
            || !basis.same_ledger(&successor_grant)
            || !disposal.matches_original(
                &record
                    .grant
                    .as_ref()
                    .ok_or_else(unavailable)?
                    .private_disposal_identity(),
            )
            || successor_grant.held().get(Dimension::RetainedBytes)
                < Self::required_lease_retained_bytes()?
            || state.next_lease == u64::MAX
            || state.pending == u64::MAX
        {
            return Err(unavailable());
        }
        #[cfg(feature = "relocation-fixture")]
        if record.exclusion.is_some() {
            return Err(unavailable());
        }
        Ok(PrivateHandoffReservation {
            root: self,
            old_id: token.lease_id,
            old_key: token.key,
            slot: token.slot,
            successor_key: successor.key,
            settlement,
            basis,
            successor_grant,
            disposal,
            child_disposal,
        })
    }

    pub(crate) fn select_private_handoff<'r, P>(
        &'r self,
        token: &QualifiedPort<'_, 'a, P>,
        preparation: PrivateHandoffReservation<'r, 'a>,
    ) -> Result<PrivateHandoff<'r, 'a>> {
        let mut s = self.lock()?;
        let record = self.matching_record(&s, token)?;
        if !core::ptr::eq(self, preparation.root)
            || preparation.old_id != record.id
            || preparation.old_key != record.key
            || preparation.slot != token.slot
            || !record
                .private_original
                .is_some_and(|child| preparation.settlement[8..] == child.to_be_bytes())
            || record.phase != LeaseState::Adopted
            || record.handoff.is_some()
            || s.active != Some(preparation.successor_key)
            || !preparation.disposal.matches_original(
                &record
                    .grant
                    .as_ref()
                    .ok_or_else(unavailable)?
                    .private_disposal_identity(),
            )
        {
            return Err(unavailable());
        }
        #[cfg(feature = "relocation-fixture")]
        if record.exclusion.is_some() {
            return Err(unavailable());
        }
        let next = s.next_lease.checked_add(1).ok_or_else(overflow)?;
        let record = s.book.as_mut_slice()[token.slot]
            .as_mut()
            .ok_or_else(unavailable)?;
        record.handoff = Some(PrivateHandoffRecord {
            old_id: preparation.old_id,
            old_key: preparation.old_key,
            successor_id: next,
            successor_key: preparation.successor_key,
            settlement: preparation.settlement,
            basis: preparation.basis,
            successor_grant: Some(preparation.successor_grant),
            disposal: preparation.disposal,
            child_disposal: preparation.child_disposal,
            state: PrivateHandoffState::Reserved,
            #[cfg(feature = "private-staging-successor-fixture")]
            qualification_child: None,
            #[cfg(feature = "private-staging-dispatch-fixture")]
            qualified_operation: None,
            #[cfg(feature = "private-staging-dispatch-fixture")]
            dispatch_lineage: None,
            #[cfg(feature = "private-staging-row-recovery-fixture")]
            recovery_lineage: None,
            #[cfg(feature = "private-staging-row-recovery-fixture")]
            retirement_lineage: None,
            #[cfg(feature = "private-staging-row-recovery-fixture")]
            row_child_disposal: None,
            #[cfg(feature = "private-staging-row-recovery-fixture")]
            row_lease_disposal: None,
            #[cfg(feature = "private-staging-plan-disposition-fixture")]
            disposition_lineage: None,
            #[cfg(feature = "private-staging-plan-disposition-fixture")]
            next_operation: None,
            #[cfg(feature = "private-staging-next-owner-fixture")]
            next_owner: None,
        });
        s.next_lease = next;
        Ok(PrivateHandoff {
            root: self,
            slot: token.slot,
            old_id: preparation.old_id,
            successor_id: next,
            settlement: preparation.settlement,
        })
    }
    pub(crate) fn resolve_private_handoff<P>(
        &self,
        token: &QualifiedPort<'_, 'a, P>,
        settlement: [u8; 16],
        basis: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<u64> {
        if token.released || !core::ptr::eq(self, token.root) {
            return Err(unavailable());
        }
        let n = u64::try_from(basis.len()).map_err(|_| overflow())?;
        {
            let s = self.lock()?;
            if !s.book.same_ledger(grant) {
                return Err(unavailable());
            }
        }
        grant.check_input_bytes(n)?;
        grant.consume_work(n)?;
        let s = self.lock()?;
        let r = s
            .book
            .as_slice()
            .get(token.slot)
            .and_then(Option::as_ref)
            .ok_or_else(unavailable)?;
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        if h.old_id != token.lease_id
            || h.old_key != token.key
            || !h.transferred()
            || h.settlement != settlement
            || h.basis.as_slice() != basis
            || r.id != h.successor_id
            || r.key != h.successor_key
            || r.phase != LeaseState::PendingPrivateSuccessor
            || r.grant.is_none()
        {
            return Err(unavailable());
        }
        Ok(h.successor_id)
    }
}

#[cfg(feature = "private-staging-settlement-fixture")]
impl<'a> PrivateHandoff<'_, 'a> {
    fn record<'s>(&self, s: &'s mut State<'a>) -> Result<&'s mut LeaseRecord<'a>> {
        let r = s
            .book
            .as_mut_slice()
            .get_mut(self.slot)
            .and_then(Option::as_mut)
            .ok_or_else(unavailable)?;
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        if h.old_id != self.old_id
            || h.successor_id != self.successor_id
            || h.settlement != self.settlement
        {
            return Err(unavailable());
        }
        Ok(r)
    }

    /// Core must first prove actual private child and all provider debts
    /// settled. One exact original lease is moved out; no ordinary release.
    pub fn take_old_lease(
        &self,
        child_receipt: &PrivateDisposalReceipt<'a>,
    ) -> Result<RequestGrant<'a>> {
        let mut s = self.root.lock()?;
        let r = self.record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::Reserved
            || !h.child_disposal.matches_receipt(child_receipt)
            || r.id != h.old_id
            || r.key != h.old_key
            || r.phase != LeaseState::Adopted
        {
            return Err(unavailable());
        }
        let grant = r.grant.take().ok_or_else(unavailable)?;
        h.state = PrivateHandoffState::LeaseDisposal;
        Ok(grant)
    }

    pub fn attest_old_lease_settled(&self, receipt: &PrivateDisposalReceipt<'a>) -> Result<()> {
        let mut s = self.root.lock()?;
        let r = self.record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::LeaseDisposal
            || r.grant.is_some()
            || !h.disposal.matches_receipt(receipt)
        {
            return Err(unavailable());
        }
        h.state = PrivateHandoffState::LeaseSettled;
        Ok(())
    }

    /// Single local Registry claim transfer, exact old record retained as
    /// immutable provenance. No vacancy and no serving successor token.
    pub fn transfer(&self, basis: &[u8]) -> Result<u64> {
        let mut s = self.root.lock()?;
        let active = s.active;
        let pending = s.pending.checked_add(1).ok_or_else(overflow)?;
        let adopted = s.adopted.checked_sub(1).ok_or_else(unavailable)?;
        let r = self.record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::LeaseSettled
            || r.id != h.old_id
            || r.key != h.old_key
            || r.phase != LeaseState::Adopted
            || r.grant.is_some()
            || h.basis.as_slice() != basis
            || active != Some(h.successor_key)
        {
            return Err(unavailable());
        }
        let new_grant = h.successor_grant.take().ok_or_else(unavailable)?;
        r.id = h.successor_id;
        r.key = h.successor_key;
        r.phase = LeaseState::PendingPrivateSuccessor;
        r.grant = Some(new_grant);
        h.state = PrivateHandoffState::Transferred;
        s.pending = pending;
        s.adopted = adopted;
        Ok(self.successor_id)
    }
}

/// One-use private qualification selection from an actual exact completed S4
/// handoff. It cannot be constructed from diagnostic ordinal/record bytes.
/// No ordinary live adapter, adoption, release or writer token.
#[cfg(feature = "private-staging-successor-fixture")]
pub struct PrivateSuccessorSelection<'r, 'a, Q> {
    root: &'r Registry<'a>,
    adapter: &'r Q,
    key: BindingKey,
    slot: usize,
    old_id: u64,
    successor_id: u64,
    settlement: [u8; 16],
    child: PrivateDisposalIdentity<'a>,
}

#[cfg(feature = "private-staging-successor-fixture")]
impl<'a> Registry<'a> {
    pub(crate) fn preflight_private_successor<P, Q>(
        &self,
        original: &QualifiedPort<'_, 'a, P>,
        handoff: &PrivateHandoff<'_, 'a>,
        successor: &ActiveBinding<'_, 'a, Q>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        if original.released
            || !core::ptr::eq(self, original.root)
            || !core::ptr::eq(self, handoff.root)
            || !core::ptr::eq(self, successor.root)
            || original.slot != handoff.slot
            || original.lease_id != handoff.old_id
            || core::ptr::from_ref(original.adapter).cast::<()>()
                == core::ptr::from_ref(successor.adapter).cast::<()>()
        {
            return Err(unavailable());
        }
        let mut s = self.lock()?;
        if s.active != Some(successor.key) || !s.book.same_ledger(grant) {
            return Err(unavailable());
        }
        let r = handoff.record(&mut s)?;
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::Transferred
            || h.qualification_child.is_some()
            || h.old_key != original.key
            || r.id != handoff.successor_id
            || r.key != successor.key
            || h.successor_key != successor.key
            || r.phase != LeaseState::PendingPrivateSuccessor
            || r.grant.is_none()
        {
            return Err(unavailable());
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn select_private_successor<'r, P, Q>(
        &'r self,
        original: &QualifiedPort<'_, 'a, P>,
        handoff: &PrivateHandoff<'r, 'a>,
        successor: &ActiveBinding<'r, 'a, Q>,
        settlement: [u8; 16],
        exact: &[u8],
        child: &RequestGrant<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateSuccessorSelection<'r, 'a, Q>> {
        self.preflight_private_successor(original, handoff, successor, grant)?;
        if !lineage.matches_root_grant(grant)
            || !lineage.matches_grant(child)
            || lineage.matches_root_grant(child)
            || original.released
            || !core::ptr::eq(self, original.root)
            || !core::ptr::eq(self, handoff.root)
            || !core::ptr::eq(self, successor.root)
            || original.slot != handoff.slot
            || original.lease_id != handoff.old_id
            || settlement != handoff.settlement
        {
            return Err(unavailable());
        }
        let length = u64::try_from(exact.len()).map_err(|_| overflow())?;
        {
            let s = self.lock()?;
            if !s.book.same_ledger(grant) || !s.book.same_ledger(child) {
                return Err(unavailable());
            }
        }
        grant.check_input_bytes(length)?;
        grant.consume_work(length)?;
        let child_id = child.private_disposal_identity();
        let mut s = self.lock()?;
        if s.active != Some(successor.key) {
            return Err(unavailable());
        }
        let r = handoff.record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::Transferred
            || h.qualification_child.is_some()
            || h.old_key != original.key
            || r.id != handoff.successor_id
            || r.key != successor.key
            || h.successor_key != successor.key
            || r.phase != LeaseState::PendingPrivateSuccessor
            || h.basis.as_slice() != exact
            || r.grant
                .as_ref()
                .is_none_or(|lease| child_id.matches_grant(lease))
            || h.disposal.matches_original(&child_id)
            || h.child_disposal.matches_original(&child_id)
            || child.held().get(Dimension::RetainedBytes) == 0
        {
            return Err(unavailable());
        }
        h.qualification_child = Some(child_id);
        h.state = PrivateHandoffState::QualificationPending;
        Ok(PrivateSuccessorSelection {
            root: self,
            adapter: successor.adapter,
            key: successor.key,
            slot: handoff.slot,
            old_id: handoff.old_id,
            successor_id: handoff.successor_id,
            settlement,
            child: child_id,
        })
    }
}

#[cfg(feature = "private-staging-successor-fixture")]
impl<'r, 'a, Q> PrivateSuccessorSelection<'r, 'a, Q> {
    fn record<'s>(&self, s: &'s mut State<'a>) -> Result<&'s mut PrivateHandoffRecord<'a>> {
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let r = s
            .book
            .as_mut_slice()
            .get_mut(self.slot)
            .and_then(Option::as_mut)
            .ok_or_else(unavailable)?;
        if r.id != self.successor_id
            || r.key != self.key
            || r.phase != LeaseState::PendingPrivateSuccessor
            || r.grant.is_none()
        {
            return Err(unavailable());
        }
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.old_id != self.old_id
            || h.successor_id != self.successor_id
            || h.settlement != self.settlement
            || h.successor_key != self.key
            || h.qualification_child != Some(self.child)
            || h.state != PrivateHandoffState::QualificationPending
        {
            return Err(unavailable());
        }
        Ok(h)
    }
    /// Only for the independently reviewed static private qualification
    /// callback. This is not a QualifiedPort or ordinary DurableOpenPermit.
    pub fn adapter_for_qualification(&self) -> Result<&'r Q> {
        self.validate_current()?;
        Ok(self.adapter)
    }
    pub fn validate_current(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        self.record(&mut s).map(|_| ())
    }
    /// Nonserving custody only. Exact fresh resource child still held by
    /// Core and actual qualified owner's typed custody verified outside gate.
    pub fn qualify_nonserving(self, child: &RequestGrant<'a>) -> Result<()> {
        if !self.child.matches_grant(child) {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        self.record(&mut s)?.state = PrivateHandoffState::QualifiedPrivateCustody;
        Ok(())
    }
    /// Preserve a move-only genuine qualified private claim for the separately
    /// selected dispatch cell. No ordinary serving token is created.
    #[cfg(feature = "private-staging-dispatch-fixture")]
    pub fn qualify_nonserving_for_dispatch(
        self,
        child: &RequestGrant<'a>,
        operation: ChargedBuffer<'a, Vec<u8>>,
    ) -> Result<PrivateQualifiedClaim<'r, 'a>> {
        if !self.child.matches_grant(child)
            || !operation.same_ledger(child)
            || operation.as_slice().is_empty()
        {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        let h = self.record(&mut s)?;
        if h.qualified_operation.is_some() {
            return Err(unavailable());
        }
        h.qualified_operation = Some(operation);
        h.state = PrivateHandoffState::QualifiedPrivateCustody;
        Ok(PrivateQualifiedClaim {
            root: self.root,
            key: self.key,
            slot: self.slot,
            old_id: self.old_id,
            successor_id: self.successor_id,
            settlement: self.settlement,
            child: self.child,
        })
    }
}

/// Actual exact move-only qualified private claim. It is never reconstructed
/// from diagnostic ordinal bytes, a normal ActiveBinding, or S4 readback.
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct PrivateQualifiedClaim<'r, 'a> {
    root: &'r Registry<'a>,
    key: BindingKey,
    slot: usize,
    old_id: u64,
    successor_id: u64,
    settlement: [u8; 16],
    child: PrivateDisposalIdentity<'a>,
}
/// Selected local private disposition, never ordinary Completed or receipt.
#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum PrivateClaimDisposition {
    Committed,
    NoSubmission,
    Unresolved,
}

#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'r, 'a> PrivateQualifiedClaim<'r, 'a> {
    fn record<'s>(&self, s: &'s mut State<'a>) -> Result<&'s mut PrivateHandoffRecord<'a>> {
        let r = s
            .book
            .as_mut_slice()
            .get_mut(self.slot)
            .and_then(Option::as_mut)
            .ok_or_else(unavailable)?;
        if r.id != self.successor_id
            || r.key != self.key
            || r.phase != LeaseState::PendingPrivateSuccessor
            || r.grant.is_none()
        {
            return Err(unavailable());
        }
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.old_id != self.old_id
            || h.successor_id != self.successor_id
            || h.successor_key != self.key
            || h.settlement != self.settlement
            || h.qualification_child != Some(self.child)
            || h.qualified_operation.is_none()
        {
            return Err(unavailable());
        }
        Ok(h)
    }

    pub fn preflight_owner<Q>(
        &self,
        binding: &ActiveBinding<'r, 'a, Q>,
        child: &RequestGrant<'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<&'r Q> {
        if !core::ptr::eq(self.root, binding.root)
            || binding.key != self.key
            || !self.child.matches_grant(child)
        {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) || !s.book.same_ledger(grant) {
            return Err(unavailable());
        }
        let h = self.record(&mut s)?;
        if h.state != PrivateHandoffState::QualifiedPrivateCustody || h.dispatch_lineage.is_some() {
            return Err(unavailable());
        }
        Ok(binding.adapter)
    }

    pub fn compare_prepared(
        &self,
        exact: &[u8],
        operation: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let size = u64::try_from(exact.len())
            .map_err(|_| overflow())?
            .checked_add(u64::try_from(operation.len()).map_err(|_| overflow())?)
            .ok_or_else(overflow)?;
        {
            let s = self.root.lock()?;
            if !s.book.same_ledger(grant) {
                return Err(unavailable());
            }
        }
        grant.check_input_bytes(size)?;
        grant.consume_work(size)?;
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let h = self.record(&mut s)?;
        if h.state != PrivateHandoffState::QualifiedPrivateCustody
            || h.dispatch_lineage.is_some()
            || h.basis.as_slice() != exact
            || !h
                .qualified_operation
                .as_ref()
                .is_some_and(|r| r.as_slice() == operation)
        {
            return Err(unavailable());
        }
        Ok(())
    }
    /// One irreversible selected dispatch gate, before any possible WAL byte.
    /// The operation bytes and fresh exact attempt are retained under original
    /// rooted claim. No callback or accounting action under Registry gate.
    pub fn select_dispatch(
        &self,
        exact: &[u8],
        operation: &[u8],
        child: &RequestGrant<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.compare_prepared(exact, operation, grant)?;
        let size = u64::try_from(exact.len())
            .map_err(|_| overflow())?
            .checked_add(u64::try_from(operation.len()).map_err(|_| overflow())?)
            .ok_or_else(overflow)?;
        grant.consume_work(size)?;
        if !self.child.matches_grant(child)
            || !lineage.matches_root_grant(grant)
            || lineage.matches_grant(child)
        {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let h = self.record(&mut s)?;
        if h.state != PrivateHandoffState::QualifiedPrivateCustody
            || h.dispatch_lineage.is_some()
            || h.basis.as_slice() != exact
            || !h
                .qualified_operation
                .as_ref()
                .is_some_and(|r| r.as_slice() == operation)
        {
            return Err(unavailable());
        }
        h.dispatch_lineage = Some(lineage);
        h.state = PrivateHandoffState::DispatchPending;
        Ok(())
    }
    pub fn validate_prepared(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key)
            || self.record(&mut s)?.state != PrivateHandoffState::QualifiedPrivateCustody
        {
            return Err(unavailable());
        }
        Ok(())
    }
    pub fn validate_dispatch_pending(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key)
            || self.record(&mut s)?.state != PrivateHandoffState::DispatchPending
        {
            return Err(unavailable());
        }
        Ok(())
    }
    pub fn matches_dispatch_attempt(&self, grant: &RequestGrant<'a>) -> Result<bool> {
        let mut s = self.root.lock()?;
        let h = self.record(&mut s)?;
        if h.state != PrivateHandoffState::DispatchPending {
            return Err(unavailable());
        }
        Ok(h.dispatch_lineage
            .is_some_and(|v| v.matches_root_grant(grant)))
    }
    /// The independent static Core owner may record private disposition only
    /// after exact owner result and checked attempt accounting. Current active
    /// binding is required for positive commit; retirement never creates Ready.
    pub fn finish_dispatch(&self, outcome: PrivateClaimDisposition) -> Result<()> {
        let mut s = self.root.lock()?;
        let active = s.active;
        let h = self.record(&mut s)?;
        if h.state != PrivateHandoffState::DispatchPending {
            return Err(unavailable());
        }
        h.state = match outcome {
            PrivateClaimDisposition::Committed if active == Some(self.key) => {
                PrivateHandoffState::PrivateNextCommitted
            }
            PrivateClaimDisposition::NoSubmission => PrivateHandoffState::PrivateNoSubmission,
            _ => PrivateHandoffState::PrivateDispatchUnresolved,
        };
        if outcome == PrivateClaimDisposition::Committed && active != Some(self.key) {
            return Err(unavailable());
        }
        Ok(())
    }
    /// Known pre-submit refusal or owner preparation uncertainty: keep claim
    /// nonserving and prohibit repeat qualification or alternate dispatch.
    pub fn fence_preparation(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        let h = self.record(&mut s)?;
        if h.state != PrivateHandoffState::QualifiedPrivateCustody {
            return Err(unavailable());
        }
        h.state = PrivateHandoffState::PrivateDispatchUnresolved;
        Ok(())
    }
}

/// Selected local post-row phase: actual logical recovery is distinct from
/// checked original owner retirement; neither admits a new private writer.
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum PrivateRowPhase {
    Recovery,
    Retirement,
}

#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'r, 'a> PrivateQualifiedClaim<'r, 'a> {
    fn post_record<'s>(&self, s: &'s mut State<'a>) -> Result<&'s mut LeaseRecord<'a>> {
        let r = s
            .book
            .as_mut_slice()
            .get_mut(self.slot)
            .and_then(Option::as_mut)
            .ok_or_else(unavailable)?;
        if r.id != self.successor_id
            || r.key != self.key
            || r.phase != LeaseState::PendingPrivateSuccessor
        {
            return Err(unavailable());
        }
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        if h.old_id != self.old_id
            || h.successor_id != self.successor_id
            || h.successor_key != self.key
            || h.settlement != self.settlement
            || h.qualification_child != Some(self.child)
            || h.qualified_operation.is_none()
        {
            return Err(unavailable());
        }
        Ok(r)
    }
    fn post_expected(phase: PrivateRowPhase) -> PrivateHandoffState {
        match phase {
            PrivateRowPhase::Recovery => PrivateHandoffState::PrivateNextCommitted,
            PrivateRowPhase::Retirement => PrivateHandoffState::RowRecovered,
        }
    }
    fn post_pending(phase: PrivateRowPhase) -> PrivateHandoffState {
        match phase {
            PrivateRowPhase::Recovery => PrivateHandoffState::RowRecoveryPending,
            PrivateRowPhase::Retirement => PrivateHandoffState::RowRetirementPending,
        }
    }
    pub fn preflight_post_owner<Q>(
        &self,
        binding: &ActiveBinding<'r, 'a, Q>,
        child: &RequestGrant<'a>,
        phase: PrivateRowPhase,
        grant: &RequestGrant<'a>,
    ) -> Result<&'r Q> {
        if !core::ptr::eq(self.root, binding.root)
            || binding.key != self.key
            || !self.child.matches_grant(child)
        {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) || !s.book.same_ledger(grant) {
            return Err(unavailable());
        }
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        if r.grant.is_none() || h.state != Self::post_expected(phase) {
            return Err(unavailable());
        }
        Ok(binding.adapter)
    }
    /// Original row owner and lease identity, not the earlier create owner.
    pub fn row_lease_identity(&self) -> Result<PrivateDisposalIdentity<'a>> {
        let mut s = self.root.lock()?;
        let r = self.post_record(&mut s)?;
        if r.handoff.as_ref().ok_or_else(unavailable)?.state != PrivateHandoffState::RowRecovered {
            return Err(unavailable());
        }
        Ok(r.grant
            .as_ref()
            .ok_or_else(unavailable)?
            .private_disposal_identity())
    }
    #[allow(clippy::too_many_arguments)]
    pub fn begin_post_stage(
        &self,
        phase: PrivateRowPhase,
        exact: &[u8],
        operation: &[u8],
        child: &RequestGrant<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        disposal: Option<(
            PrivateDisposalExpectation<'a>,
            PrivateDisposalExpectation<'a>,
        )>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.child.matches_grant(child)
            || !lineage.matches_root_grant(grant)
            || lineage.matches_grant(child)
        {
            return Err(unavailable());
        }
        if (phase == PrivateRowPhase::Recovery) != disposal.is_none() {
            return Err(unavailable());
        }
        let n = u64::try_from(exact.len())
            .map_err(|_| overflow())?
            .checked_add(u64::try_from(operation.len()).map_err(|_| overflow())?)
            .ok_or_else(overflow)?;
        {
            let s = self.root.lock()?;
            if !s.book.same_ledger(grant) {
                return Err(unavailable());
            }
        }
        grant.check_input_bytes(n)?;
        grant.consume_work(n)?;
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let r = self.post_record(&mut s)?;
        let lease = r.grant.as_ref().ok_or_else(unavailable)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.state != Self::post_expected(phase)
            || h.basis.as_slice() != exact
            || !h
                .qualified_operation
                .as_ref()
                .is_some_and(|r| r.as_slice() == operation)
            || h.dispatch_lineage
                .is_none_or(|prior| prior.matches_grant(grant))
            || h.retirement_lineage.is_some()
            || h.row_child_disposal.is_some()
            || h.row_lease_disposal.is_some()
        {
            return Err(unavailable());
        }
        match phase {
            PrivateRowPhase::Recovery => {
                if h.recovery_lineage.is_some() {
                    return Err(unavailable());
                }
                h.recovery_lineage = Some(lineage);
            }
            PrivateRowPhase::Retirement => {
                if h.recovery_lineage
                    .is_none_or(|prior| prior.matches_grant(grant))
                {
                    return Err(unavailable());
                }
                let (child_disposal, lease_disposal) = disposal.ok_or_else(unavailable)?;
                if !child_disposal.matches_original(&self.child)
                    || !lease_disposal.matches_original(&lease.private_disposal_identity())
                {
                    return Err(unavailable());
                }
                h.row_child_disposal = Some(child_disposal);
                h.row_lease_disposal = Some(lease_disposal);
                h.retirement_lineage = Some(lineage);
            }
        }
        h.state = Self::post_pending(phase);
        Ok(())
    }
    pub fn validate_post_stage(&self, phase: PrivateRowPhase) -> Result<()> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let r = self.post_record(&mut s)?;
        if r.grant.is_none()
            || r.handoff.as_ref().ok_or_else(unavailable)?.state != Self::post_pending(phase)
        {
            return Err(unavailable());
        }
        Ok(())
    }
    pub fn matches_post_attempt(
        &self,
        phase: PrivateRowPhase,
        grant: &RequestGrant<'a>,
    ) -> Result<bool> {
        let mut s = self.root.lock()?;
        let h = self
            .post_record(&mut s)?
            .handoff
            .as_ref()
            .ok_or_else(unavailable)?;
        if h.state != Self::post_pending(phase) {
            return Err(unavailable());
        }
        let lineage = match phase {
            PrivateRowPhase::Recovery => h.recovery_lineage,
            PrivateRowPhase::Retirement => h.retirement_lineage,
        };
        Ok(lineage.is_some_and(|v| v.matches_root_grant(grant)))
    }
    pub fn finish_row_recovery(&self, recovered: bool) -> Result<()> {
        let mut s = self.root.lock()?;
        let active = s.active;
        let h = self
            .post_record(&mut s)?
            .handoff
            .as_mut()
            .ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::RowRecoveryPending {
            return Err(unavailable());
        }
        h.state = if recovered && active == Some(self.key) {
            PrivateHandoffState::RowRecovered
        } else {
            PrivateHandoffState::RowPostStageUnresolved
        };
        if recovered && active != Some(self.key) {
            return Err(unavailable());
        }
        Ok(())
    }
    pub fn fence_row_retirement(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        let h = self
            .post_record(&mut s)?
            .handoff
            .as_mut()
            .ok_or_else(unavailable)?;
        if !matches!(
            h.state,
            PrivateHandoffState::RowRetirementPending
                | PrivateHandoffState::RowLeaseDisposalPending
        ) {
            return Err(unavailable());
        }
        h.state = PrivateHandoffState::RowPostStageUnresolved;
        Ok(())
    }
    /// Exact fresh row-child checked disposal receipt before the original
    /// row lease moves outside the gate. Never use the earlier create escrow.
    pub fn take_retired_row_lease(
        &self,
        receipt: &PrivateDisposalReceipt<'a>,
    ) -> Result<RequestGrant<'a>> {
        let mut s = self.root.lock()?;
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::RowRetirementPending
            || !h
                .row_child_disposal
                .is_some_and(|v| v.matches_receipt(receipt))
        {
            return Err(unavailable());
        }
        let grant = r.grant.take().ok_or_else(unavailable)?;
        h.state = PrivateHandoffState::RowLeaseDisposalPending;
        Ok(grant)
    }
    /// Checked row owner disposition retains the exact original StoreID
    /// claim (nonserving quarantine) in the same precharged book slot. No
    /// ordinary vacancy or unplanned successor can follow this boundary.
    pub fn attest_retired_row_lease(&self, receipt: &PrivateDisposalReceipt<'a>) -> Result<()> {
        let mut s = self.root.lock()?;
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::RowLeaseDisposalPending
            || r.grant.is_some()
            || !h
                .row_lease_disposal
                .is_some_and(|v| v.matches_receipt(receipt))
        {
            return Err(unavailable());
        }
        h.state = PrivateHandoffState::RowRetiredClaimHeld;
        Ok(())
    }
}

#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'r, 'a> PrivateQualifiedClaim<'r, 'a> {
    pub fn preflight_plan_owner<Q>(
        &self,
        binding: &ActiveBinding<'r, 'a, Q>,
        grant: &RequestGrant<'a>,
    ) -> Result<&'r Q> {
        if !core::ptr::eq(self.root, binding.root) || binding.key != self.key {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) || !s.book.same_ledger(grant) {
            return Err(unavailable());
        }
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        if r.grant.is_some()
            || h.state != PrivateHandoffState::RowRetiredClaimHeld
            || h.disposition_lineage.is_some()
            || h.next_operation.is_some()
        {
            return Err(unavailable());
        }
        Ok(binding.adapter)
    }
    pub fn begin_plan_disposition(
        &self,
        exact: &[u8],
        operation: &[u8],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !lineage.matches_root_grant(g) || self.child.matches_grant(g) {
            return Err(unavailable());
        }
        let n = u64::try_from(exact.len())
            .map_err(|_| overflow())?
            .checked_add(u64::try_from(operation.len()).map_err(|_| overflow())?)
            .ok_or_else(overflow)?;
        g.check_input_bytes(n)?;
        g.consume_work(n)?;
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) || !s.book.same_ledger(g) {
            return Err(unavailable());
        }
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if r.grant.is_some()
            || h.state != PrivateHandoffState::RowRetiredClaimHeld
            || h.basis.as_slice() != exact
            || h.qualified_operation
                .as_ref()
                .is_none_or(|v| v.as_slice() != operation)
            || h.disposition_lineage.is_some()
            || h.next_operation.is_some()
            || h.dispatch_lineage.is_none_or(|v| v.matches_grant(g))
            || h.recovery_lineage.is_none_or(|v| v.matches_grant(g))
            || h.retirement_lineage.is_none_or(|v| v.matches_grant(g))
        {
            return Err(unavailable());
        }
        h.disposition_lineage = Some(lineage);
        h.state = PrivateHandoffState::PlanDispositionPending;
        Ok(())
    }
    pub fn validate_plan_disposition(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        if r.grant.is_some()
            || h.state != PrivateHandoffState::PlanDispositionPending
            || h.disposition_lineage.is_none()
        {
            return Err(unavailable());
        }
        Ok(())
    }
    pub fn matches_plan_attempt(&self, g: &RequestGrant<'a>) -> Result<bool> {
        self.validate_plan_disposition()?;
        let mut s = self.root.lock()?;
        let h = self
            .post_record(&mut s)?
            .handoff
            .as_ref()
            .ok_or_else(unavailable)?;
        Ok(h.state == PrivateHandoffState::PlanDispositionPending
            && h.disposition_lineage
                .is_some_and(|v| v.matches_root_grant(g)))
    }
    pub fn finish_plan_disposition(
        &self,
        committed: u64,
        total: u64,
        next: &mut Option<ChargedBuffer<'a, Vec<u8>>>,
    ) -> Result<()> {
        if committed != 1 || committed > total || (committed == total) != next.is_none() {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if r.grant.is_some()
            || h.state != PrivateHandoffState::PlanDispositionPending
            || h.next_operation.is_some()
            || h.disposition_lineage.is_none()
            || next.as_ref().is_some_and(|v| {
                v.as_slice().is_empty()
                    || !h.disposition_lineage.is_some_and(|l| l.matches_buffer(v))
                    || h.qualified_operation
                        .as_ref()
                        .is_some_and(|prior| prior.as_slice() == v.as_slice())
            })
        {
            return Err(unavailable());
        }
        h.next_operation = next.take();
        h.state = if committed == total {
            PrivateHandoffState::PlanCompleteHeld(total)
        } else {
            PrivateHandoffState::PlanRemainingHeld(committed, total)
        };
        Ok(())
    }
    pub fn fence_plan_disposition(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        let h = self
            .post_record(&mut s)?
            .handoff
            .as_mut()
            .ok_or_else(unavailable)?;
        if h.state != PrivateHandoffState::PlanDispositionPending {
            return Err(unavailable());
        }
        h.state = PrivateHandoffState::PlanDispositionUnresolved;
        Ok(())
    }
}

/// Selected nonserving fresh owner state, distinct from prior row claim and
/// private dispatch. No ordinary adapter/port is minted.
#[cfg(feature = "private-staging-next-owner-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum NextPrivateOwnerState {
    Pending,
    Qualified,
    Unresolved,
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    DispatchPrepared,
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    DispatchPending,
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    PrivateCommitted,
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    PrivateNoSubmission,
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    PrivateDispatchUnresolved,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
struct NextPrivateOwnerRecord<'a> {
    lease_id: u64,
    key: BindingKey,
    child: PrivateDisposalIdentity<'a>,
    lease: PrivateDisposalIdentity<'a>,
    lineage: samueldb_resource::AttemptLineage<'a>,
    state: NextPrivateOwnerState,
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    dispatch_lineage: Option<samueldb_resource::AttemptLineage<'a>>,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
#[must_use]
pub struct PrivateNextOwnerClaim<'r, 'a> {
    root: &'r Registry<'a>,
    slot: usize,
    prior_id: u64,
    prior_key: BindingKey,
    settlement: [u8; 16],
    lease_id: u64,
    key: BindingKey,
    child: PrivateDisposalIdentity<'a>,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'r, 'a> PrivateQualifiedClaim<'r, 'a> {
    pub fn preflight_next_owner<P, Q>(
        &self,
        prior: &ActiveBinding<'r, 'a, P>,
        fresh: &ActiveBinding<'r, 'a, Q>,
        grant: &RequestGrant<'a>,
    ) -> Result<(&'r Q, u64, u64)> {
        if !core::ptr::eq(self.root, prior.root)
            || !core::ptr::eq(self.root, fresh.root)
            || prior.key != self.key
            || fresh.key.generation <= prior.key.generation
            || fresh.key.scope != prior.key.scope
            || core::ptr::from_ref(prior.adapter).cast::<()>()
                == core::ptr::from_ref(fresh.adapter).cast::<()>()
        {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        if s.active != Some(fresh.key) || !s.book.same_ledger(grant) {
            return Err(unavailable());
        }
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        let PrivateHandoffState::PlanRemainingHeld(committed, total) = h.state else {
            return Err(unavailable());
        };
        if r.grant.is_some()
            || committed != 1
            || total <= committed
            || h.next_owner.is_some()
            || h.next_operation.is_none()
        {
            return Err(unavailable());
        }
        Ok((fresh.adapter, committed, total))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn select_next_owner<P, Q>(
        &self,
        prior: &ActiveBinding<'r, 'a, P>,
        fresh: &ActiveBinding<'r, 'a, Q>,
        exact: &[u8],
        previous: &[u8],
        next: &[u8],
        lease: &mut Option<RequestGrant<'a>>,
        child: &RequestGrant<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<PrivateNextOwnerClaim<'r, 'a>> {
        self.preflight_next_owner(prior, fresh, g)?;
        let lease_view = lease.as_ref().ok_or_else(unavailable)?;
        let child_id = child.private_disposal_identity();
        let lease_id = lease_view.private_disposal_identity();
        if !lineage.matches_root_grant(g)
            || !lineage.matches_grant(child)
            || lineage.matches_root_grant(child)
            || !lineage.matches_grant(lease_view)
            || lineage.matches_root_grant(lease_view)
            || child_id.matches_grant(lease_view)
            || self.child.matches_grant(child)
            || self.child.matches_grant(lease_view)
            || child.held().get(Dimension::RetainedBytes) == 0
            || lease_view.held().get(Dimension::RetainedBytes)
                < Registry::required_lease_retained_bytes()?
        {
            return Err(unavailable());
        }
        let n = u64::try_from(exact.len())
            .map_err(|_| overflow())?
            .checked_add(u64::try_from(previous.len()).map_err(|_| overflow())?)
            .and_then(|v| v.checked_add(u64::try_from(next.len()).ok()?))
            .ok_or_else(overflow)?;
        g.check_input_bytes(n)?;
        g.consume_work(n)?;
        let mut s = self.root.lock()?;
        if s.active != Some(fresh.key)
            || !s.book.same_ledger(g)
            || !s.book.same_ledger(child)
            || !s.book.same_ledger(lease_view)
        {
            return Err(unavailable());
        }
        let new_id = s.next_lease.checked_add(1).ok_or_else(overflow)?;
        let r = self.post_record(&mut s)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if r.grant.is_some()
            || !matches!(h.state,PrivateHandoffState::PlanRemainingHeld(1,total) if total>1)
            || h.next_owner.is_some()
            || h.basis.as_slice() != exact
            || h.qualified_operation
                .as_ref()
                .is_none_or(|v| v.as_slice() != previous)
            || h.next_operation
                .as_ref()
                .is_none_or(|v| v.as_slice() != next)
            || h.disposition_lineage.is_none_or(|v| v.matches_grant(g))
            || h.dispatch_lineage.is_none_or(|v| v.matches_grant(g))
            || h.recovery_lineage.is_none_or(|v| v.matches_grant(g))
            || h.retirement_lineage.is_none_or(|v| v.matches_grant(g))
        {
            return Err(unavailable());
        }
        let new_lease = lease.take().ok_or_else(unavailable)?;
        // One gate, same slot/StoreID/PendingPrivateSuccessor, no vacancy.
        h.next_owner = Some(NextPrivateOwnerRecord {
            lease_id: new_id,
            key: fresh.key,
            child: child_id,
            lease: lease_id,
            lineage,
            state: NextPrivateOwnerState::Pending,
            #[cfg(feature = "private-staging-next-dispatch-fixture")]
            dispatch_lineage: None,
        });
        r.id = new_id;
        r.key = fresh.key;
        r.grant = Some(new_lease);
        s.next_lease = new_id;
        Ok(PrivateNextOwnerClaim {
            root: self.root,
            slot: self.slot,
            prior_id: self.successor_id,
            prior_key: self.key,
            settlement: self.settlement,
            lease_id: new_id,
            key: fresh.key,
            child: child_id,
        })
    }
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'r, 'a> PrivateNextOwnerClaim<'r, 'a> {
    pub const fn ordinal(&self) -> u64 {
        self.lease_id
    }
    fn record<'s>(&self, s: &'s mut State<'a>) -> Result<&'s mut NextPrivateOwnerRecord<'a>> {
        let r = s
            .book
            .as_mut_slice()
            .get_mut(self.slot)
            .and_then(Option::as_mut)
            .ok_or_else(unavailable)?;
        if r.id != self.lease_id
            || r.key != self.key
            || r.phase != LeaseState::PendingPrivateSuccessor
        {
            return Err(unavailable());
        }
        let lease = r.grant.as_ref().ok_or_else(unavailable)?;
        let h = r.handoff.as_mut().ok_or_else(unavailable)?;
        if h.successor_id != self.prior_id
            || h.successor_key != self.prior_key
            || h.settlement != self.settlement
            || !matches!(h.state,PrivateHandoffState::PlanRemainingHeld(1,total) if total>1)
            || h.next_operation.is_none()
        {
            return Err(unavailable());
        }
        let n = h.next_owner.as_mut().ok_or_else(unavailable)?;
        if n.lease_id != self.lease_id
            || n.key != self.key
            || n.child != self.child
            || !n.lease.matches_grant(lease)
        {
            return Err(unavailable());
        }
        Ok(n)
    }
    pub fn validate_current(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key)
            || self.record(&mut s)?.state != NextPrivateOwnerState::Pending
        {
            return Err(unavailable());
        }
        Ok(())
    }
    pub fn matches_attempt(&self, g: &RequestGrant<'a>) -> Result<bool> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let n = self.record(&mut s)?;
        Ok(n.state == NextPrivateOwnerState::Pending && n.lineage.matches_root_grant(g))
    }
    pub fn finish_qualified(&self, child: &RequestGrant<'a>) -> Result<()> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) || !self.child.matches_grant(child) {
            return Err(unavailable());
        }
        let n = self.record(&mut s)?;
        if n.state != NextPrivateOwnerState::Pending {
            return Err(unavailable());
        }
        n.state = NextPrivateOwnerState::Qualified;
        Ok(())
    }
    pub fn fence_unresolved(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        let n = self.record(&mut s)?;
        if n.state != NextPrivateOwnerState::Pending {
            return Err(unavailable());
        }
        n.state = NextPrivateOwnerState::Unresolved;
        Ok(())
    }
}

#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'r, 'a> PrivateNextOwnerClaim<'r, 'a> {
    pub const fn matches_predecessor_ordinal(&self, ordinal: u64) -> bool {
        self.prior_id == ordinal
    }

    // Exact retained first-row and newly qualified next operation record. No
    // caller supplied identity/hash or old binding may substitute.
    #[allow(clippy::too_many_arguments)]
    pub fn preflight_next_dispatch<P, Q>(
        &self,
        prior: &ActiveBinding<'r, 'a, P>,
        fresh: &ActiveBinding<'r, 'a, Q>,
        exact: &[u8],
        previous: &[u8],
        next: &[u8],
        child: &RequestGrant<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<(&'r Q, u64, u64)> {
        if !core::ptr::eq(self.root, prior.root)
            || !core::ptr::eq(self.root, fresh.root)
            || prior.key != self.prior_key
            || fresh.key != self.key
            || !self.child.matches_grant(child)
        {
            return Err(unavailable());
        }
        let len = u64::try_from(exact.len())
            .map_err(|_| overflow())?
            .checked_add(u64::try_from(previous.len()).map_err(|_| overflow())?)
            .and_then(|v| v.checked_add(u64::try_from(next.len()).ok()?))
            .ok_or_else(overflow)?;
        g.check_input_bytes(len)?;
        g.consume_work(len)?;
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) || !s.book.same_ledger(g) || !s.book.same_ledger(child) {
            return Err(unavailable());
        }
        let n = self.record(&mut s)?;
        if n.state != NextPrivateOwnerState::Qualified || n.dispatch_lineage.is_some() {
            return Err(unavailable());
        }
        let r = s
            .book
            .as_slice()
            .get(self.slot)
            .and_then(Option::as_ref)
            .ok_or_else(unavailable)?;
        let h = r.handoff.as_ref().ok_or_else(unavailable)?;
        let PrivateHandoffState::PlanRemainingHeld(committed, total) = h.state else {
            return Err(unavailable());
        };
        if committed != 1
            || total <= committed
            || h.basis.as_slice() != exact
            || h.qualified_operation
                .as_ref()
                .is_none_or(|v| v.as_slice() != previous)
            || h.next_operation
                .as_ref()
                .is_none_or(|v| v.as_slice() != next)
        {
            return Err(unavailable());
        }
        Ok((fresh.adapter, committed, total))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn select_next_dispatch<P, Q>(
        &self,
        prior: &ActiveBinding<'r, 'a, P>,
        fresh: &ActiveBinding<'r, 'a, Q>,
        exact: &[u8],
        previous: &[u8],
        next: &[u8],
        child: &RequestGrant<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.preflight_next_dispatch(prior, fresh, exact, previous, next, child, g)?;
        if !lineage.matches_root_grant(g) || lineage.matches_grant(child) {
            return Err(unavailable());
        }
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let n = self.record(&mut s)?;
        if n.state != NextPrivateOwnerState::Qualified
            || n.dispatch_lineage.is_some()
            || n.lineage.matches_grant(g)
        {
            return Err(unavailable());
        }
        n.dispatch_lineage = Some(lineage);
        n.state = NextPrivateOwnerState::DispatchPrepared;
        Ok(())
    }
    pub fn validate_next_dispatch(&self, pending: bool) -> Result<()> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let n = self.record(&mut s)?;
        let stage = if pending {
            NextPrivateOwnerState::DispatchPending
        } else {
            NextPrivateOwnerState::DispatchPrepared
        };
        if n.state != stage || n.dispatch_lineage.is_none() {
            return Err(unavailable());
        }
        Ok(())
    }
    pub fn matches_next_dispatch_attempt(
        &self,
        pending: bool,
        g: &RequestGrant<'a>,
    ) -> Result<bool> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let n = self.record(&mut s)?;
        let stage = if pending {
            NextPrivateOwnerState::DispatchPending
        } else {
            NextPrivateOwnerState::DispatchPrepared
        };
        Ok(n.state == stage && n.dispatch_lineage.is_some_and(|v| v.matches_root_grant(g)))
    }
    pub fn begin_next_effect(&self, g: &RequestGrant<'a>) -> Result<()> {
        let mut s = self.root.lock()?;
        if s.active != Some(self.key) {
            return Err(unavailable());
        }
        let n = self.record(&mut s)?;
        if n.state != NextPrivateOwnerState::DispatchPrepared
            || n.dispatch_lineage.is_none_or(|v| !v.matches_root_grant(g))
        {
            return Err(unavailable());
        }
        n.state = NextPrivateOwnerState::DispatchPending;
        Ok(())
    }
    pub fn finish_next_dispatch(&self, disposition: PrivateClaimDisposition) -> Result<()> {
        let mut s = self.root.lock()?;
        let active = s.active;
        let n = self.record(&mut s)?;
        if n.state != NextPrivateOwnerState::DispatchPending {
            return Err(unavailable());
        }
        n.state = match disposition {
            PrivateClaimDisposition::Committed if active == Some(self.key) => {
                NextPrivateOwnerState::PrivateCommitted
            }
            PrivateClaimDisposition::NoSubmission if active == Some(self.key) => {
                NextPrivateOwnerState::PrivateNoSubmission
            }
            _ => NextPrivateOwnerState::PrivateDispatchUnresolved,
        };
        if disposition != PrivateClaimDisposition::Unresolved && active != Some(self.key) {
            return Err(unavailable());
        }
        Ok(())
    }
    pub fn fence_next_dispatch(&self) -> Result<()> {
        let mut s = self.root.lock()?;
        let n = self.record(&mut s)?;
        if !matches!(
            n.state,
            NextPrivateOwnerState::DispatchPrepared | NextPrivateOwnerState::DispatchPending
        ) {
            return Err(unavailable());
        }
        n.state = NextPrivateOwnerState::PrivateDispatchUnresolved;
        Ok(())
    }
}
impl Drop for Registry<'_> {
    fn drop(&mut self) {
        // Host destroys root with unresolved records: no provider drain proof.
        // Never refund these leases. Fence original ledger; no successful close
        // or reuse is inferred. Exclusive state access, no registry gate held.
        let state = self
            .state
            .get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for record in state.book.as_mut_slice().iter_mut().flatten() {
            #[cfg(feature = "private-staging-settlement-fixture")]
            if let Some(handoff) = record.handoff.as_mut() {
                handoff.basis.retain_unresolved();
                #[cfg(feature = "private-staging-dispatch-fixture")]
                if let Some(operation) = handoff.qualified_operation.as_mut() {
                    operation.retain_unresolved();
                }

                #[cfg(feature = "private-staging-plan-disposition-fixture")]
                if let Some(next) = handoff.next_operation.as_mut() {
                    next.retain_unresolved();
                }
                if let Some(grant) = handoff.successor_grant.as_mut() {
                    grant.retain_unresolved();
                }
            }
            #[cfg(any(
                feature = "relocation-fixture",
                feature = "private-staging-settlement-fixture"
            ))]
            if let Some(grant) = record.grant.as_mut() {
                grant.retain_unresolved();
            }
            #[cfg(not(any(
                feature = "relocation-fixture",
                feature = "private-staging-settlement-fixture"
            )))]
            record.grant.retain_unresolved();
        }
    }
}

impl<'r, 'a> BootstrapAuthority<'r, 'a> {
    /// Inert owner accounting observation; never an admission or a receipt.
    pub fn usage(&self) -> Result<RegistryUsage> {
        self.root.usage()
    }

    pub fn view(&self) -> Result<RegistryView<'r, 'a>> {
        self.root.view()
    }

    #[cfg(feature = "g1-v")]
    pub fn prepare_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedStaticRecord,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        if scope != reviewed.scope {
            return Err(refusal(ErrorCode::Denied));
        }
        // A baseline static review can never qualify a specialized candidate,
        // even when both inert descriptors happen to match.
        if offered.specialization().is_some() || reviewed.descriptor.specialization().is_some() {
            return Err(refusal(ErrorCode::Unsupported));
        }
        match compare_exact(reviewed.descriptor, offered, reviewed.semantic_evidence) {
            Compatibility::Compatible => Ok(ApprovedStaticBinding {
                root: self.root,
                adapter,
                descriptor: offered,
                scope,
            }),
            Compatibility::Incompatible | Compatibility::Unsupported => {
                Err(refusal(ErrorCode::Unsupported))
            }
        }
    }

    /// Separate preparation of the exact statically assembled Q0 reference
    /// executor, provider and clock identity. Only a trusted bootstrap owner
    /// can perform approval; opaque reviewed input is tied to the original
    /// adapter borrow, descriptor, scope and complete specialized facts.
    #[cfg(feature = "g1-v")]
    pub fn prepare_q0_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedQ0StaticRecord<'_, P>,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        self.prepare_specialized_static(
            adapter,
            offered,
            scope,
            reviewed.assembly,
            offered.complete_q0_review_identity() && reviewed.q0.complete(),
        )
    }

    /// Separate trusted review of an exact static aggregate adapter. The
    /// aggregate specialization and complete independent facts are mandatory;
    /// ordinary static and Q0 projection reviews never qualify this path.
    #[cfg(feature = "g1-v")]
    pub fn prepare_q0_aggregate_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedQ0AggregateStaticRecord<'_, P>,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        self.prepare_specialized_static(
            adapter,
            offered,
            scope,
            reviewed.assembly,
            offered.complete_q0_aggregate_review_identity() && reviewed.aggregate.complete(),
        )
    }

    /// Exact grouped review uses the same trusted bootstrap path, but only its
    /// independent descriptor class, reviewed input type and complete facts.
    #[cfg(feature = "g1-v")]
    pub fn prepare_q0_grouped_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedQ0GroupedStaticRecord<'_, P>,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        self.prepare_specialized_static(
            adapter,
            offered,
            scope,
            reviewed.assembly,
            offered.complete_q0_grouped_review_identity() && reviewed.grouped.complete(),
        )
    }

    /// Exact ordered review uses the same trusted bootstrap path, but only its
    /// independent descriptor class, reviewed input type and complete facts.
    #[cfg(feature = "g1-v")]
    pub fn prepare_q0_ordered_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedQ0OrderedStaticRecord<'_, P>,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        self.prepare_specialized_static(
            adapter,
            offered,
            scope,
            reviewed.assembly,
            offered.complete_q0_ordered_review_identity() && reviewed.ordered.complete(),
        )
    }

    /// Separate join preparation through existing original adapter check
    /// and shared opaque ApprovedStaticBinding mint, not a second lifecycle.
    #[cfg(feature = "g1-v")]
    pub fn prepare_q0_join_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedQ0JoinStaticRecord<'_, P>,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        self.prepare_specialized_static(
            adapter,
            offered,
            scope,
            reviewed.assembly,
            offered.complete_q0_join_review_identity() && reviewed.join.complete(),
        )
    }

    /// Separate point preparation through existing original adapter check
    /// and shared opaque ApprovedStaticBinding mint, not a second lifecycle.
    #[cfg(feature = "g1-v")]
    pub fn prepare_k1_point_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedK1PointStaticRecord<'_, P>,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        self.prepare_specialized_static(
            adapter,
            offered,
            scope,
            reviewed.assembly,
            offered.complete_k1_point_review_identity() && reviewed.point.complete(),
        )
    }

    #[cfg(feature = "g1-v")]
    fn prepare_specialized_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedSpecializedAssembly<'_, P>,
        specialized_complete: bool,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        // Zero-sized references can share an address with distinct logical
        // values; they cannot establish the exact original live assembly.
        if scope != reviewed.scope
            || core::mem::size_of::<P>() == 0
            || !core::ptr::eq(adapter, reviewed.adapter)
        {
            return Err(refusal(ErrorCode::Denied));
        }
        if !specialized_complete
            || compare_q0_fields(reviewed.descriptor, offered, reviewed.semantic_evidence)
                != Compatibility::Compatible
        {
            return Err(refusal(ErrorCode::Unsupported));
        }
        Ok(ApprovedStaticBinding {
            root: self.root,
            adapter,
            descriptor: offered,
            scope,
        })
    }

    /// Independent exact mode3 static host review. A nonzero qualification
    /// reference labels the admitted provider; it is never physical evidence.
    #[cfg(feature = "d1c-id1")]
    pub fn prepare_d1c_static<'h, P>(
        &self,
        adapter: &'h P,
        offered: Descriptor,
        scope: LocalScope,
        reviewed: ReviewedD1cStaticRecord<'_, P>,
    ) -> Result<ApprovedStaticBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        if scope != reviewed.scope
            || core::mem::size_of::<P>() == 0
            || !core::ptr::eq(adapter, reviewed.adapter)
        {
            return Err(refusal(ErrorCode::Denied));
        }
        if compare_d1c(
            reviewed.descriptor,
            offered,
            reviewed.evidence.provider_qualification,
            reviewed.evidence.complete(),
        ) != Compatibility::Compatible
        {
            return Err(refusal(ErrorCode::Unsupported));
        }
        let reviewed_predecessor = self.root.lock()?.generation;
        Ok(ApprovedStaticBinding {
            root: self.root,
            adapter,
            descriptor: offered,
            scope,
            reviewed_predecessor,
        })
    }

    pub fn bind_approved_static<'h, P>(
        &mut self,
        approved: ApprovedStaticBinding<'h, 'a, P>,
        expected_generation: u64,
    ) -> Result<ActiveBinding<'h, 'a, P>>
    where
        'r: 'h,
    {
        if !core::ptr::eq(self.root, approved.root) {
            return Err(refusal(ErrorCode::Denied));
        }
        #[cfg(feature = "d1c-id1")]
        if expected_generation != approved.reviewed_predecessor {
            return Err(refusal(ErrorCode::Unavailable));
        }
        let mut s = self.root.lock()?;
        if s.generation != expected_generation || s.active.is_some() {
            return Err(refusal(ErrorCode::Unavailable));
        }
        let generation = s.generation.checked_add(1).ok_or_else(overflow)?;
        let key = BindingKey {
            generation,
            descriptor: approved.descriptor,
            scope: approved.scope,
        };
        s.generation = generation;
        s.active = Some(key);
        Ok(ActiveBinding {
            root: self.root,
            adapter: approved.adapter,
            key,
        })
    }

    pub fn retire(&mut self, expected_generation: u64) -> Result<u64> {
        let mut s = self.root.lock()?;
        if s.generation != expected_generation || s.active.is_none() {
            return Err(refusal(ErrorCode::Unavailable));
        }
        // Retirement must fence even the last possible active generation.
        // MAX with no active binding is terminal: checked_add in bind refuses
        // any replacement. Existing records remain counted for exact drain.
        let generation = if s.generation == u64::MAX {
            u64::MAX
        } else {
            s.generation.checked_add(1).ok_or_else(overflow)?
        };
        s.generation = generation;
        s.active = None;
        Ok(generation)
    }
}

#[cfg(all(test, feature = "g1-v"))]
mod tests {
    use super::*;
    use crate::{
        Q0ConformanceEvidence, Request, RequestedProfile, SemanticEvidence, StaticSpecialization,
    };
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};

    fn ledger() -> ResourceLedger {
        ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 1_000_000)
                .with(Dimension::RetainedBytes, 1_000_000)
                .with(Dimension::WorkUnits, 1_000_000),
        )
    }
    fn root(l: &ResourceLedger, capacity: u64) -> Registry<'_> {
        let bytes = Registry::required_book_bytes(capacity).unwrap();
        let grant = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::WorkUnits, capacity),
            ))
            .unwrap();
        Registry::new(grant, capacity).unwrap()
    }
    fn lease(l: &ResourceLedger, capacity: u64) -> RequestGrant<'_> {
        l.admit(Estimate::known(
            Quantities::ZERO
                .with(
                    Dimension::RetainedBytes,
                    Registry::required_lease_retained_bytes().unwrap(),
                )
                .with(Dimension::WorkUnits, capacity),
        ))
        .unwrap()
    }
    fn desc(id: u8) -> Descriptor {
        Descriptor::local_g1v([id; 32], [9; 32])
    }
    fn scope() -> LocalScope {
        LocalScope::from_reviewed_label([3; 16])
    }
    fn review(d: Descriptor) -> ReviewedStaticRecord {
        ReviewedStaticRecord {
            descriptor: d,
            scope: scope(),
            semantic_evidence: SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
        }
    }
    fn request() -> Request {
        Request {
            profile: RequestedProfile::G1V,
            role: Role::LocalEnginePort,
            scope: scope(),
        }
    }
    #[derive(Debug)]
    struct AdapterLabel(u8);

    fn q0_descriptor() -> Descriptor {
        Descriptor::local_q0_reference([1; 32], [9; 32], [2; 32], [3; 32])
    }

    fn q0_facts() -> Q0ConformanceEvidence {
        Q0ConformanceEvidence {
            field_rights: true,
            exact_drain: true,
            final_transfer: true,
            no_pre_release_disclosure: true,
        }
    }

    fn q0_review(
        adapter: &AdapterLabel,
        d: Descriptor,
    ) -> ReviewedQ0StaticRecord<'_, AdapterLabel> {
        ReviewedQ0StaticRecord::new(adapter, d, scope(), review(d).semantic_evidence, q0_facts())
    }

    #[test]
    fn q0_review_refuses_ordinary_missing_foreign_and_mismatched_assembly() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let foreign = AdapterLabel(17); // equal content, distinct borrowed assembly
        let baseline = l.snapshot().unwrap();
        let usage = owner.usage().unwrap();
        let d = q0_descriptor();
        assert!(
            matches!(d.specialization(),Some(StaticSpecialization::Q0Reference{executor,provider_clock}) if executor==[2;32]&&provider_clock==[3;32])
        );
        assert_eq!(desc(1).specialization(), None);
        assert_eq!(
            compare_exact(d, d, review(d).semantic_evidence),
            Compatibility::Unsupported
        );
        assert!(
            matches!(owner.prepare_static(&adapter,d,scope(),review(d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,scope(),q0_review(&foreign,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,LocalScope::from_reviewed_label([8;16]),q0_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        let unit = ();
        let zero =
            ReviewedQ0StaticRecord::new(&unit, d, scope(), review(d).semantic_evidence, q0_facts());
        assert!(
            matches!(owner.prepare_q0_static(&unit,d,scope(),zero),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,scope(),q0_review(&adapter,desc(1))),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,desc(1),scope(),q0_review(&adapter,desc(1))),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        for changed in [
            Descriptor::local_q0_reference([4; 32], [9; 32], [2; 32], [3; 32]),
            Descriptor::local_q0_reference([1; 32], [4; 32], [2; 32], [3; 32]),
            Descriptor::local_q0_reference([1; 32], [9; 32], [4; 32], [3; 32]),
            Descriptor::local_q0_reference([1; 32], [9; 32], [2; 32], [4; 32]),
        ] {
            assert!(
                matches!(owner.prepare_q0_static(&adapter,changed,scope(),q0_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for empty in [
            Descriptor::local_q0_reference([0; 32], [9; 32], [2; 32], [3; 32]),
            Descriptor::local_q0_reference([1; 32], [0; 32], [2; 32], [3; 32]),
            Descriptor::local_q0_reference([1; 32], [9; 32], [0; 32], [3; 32]),
            Descriptor::local_q0_reference([1; 32], [9; 32], [2; 32], [0; 32]),
        ] {
            assert!(
                matches!(owner.prepare_q0_static(&adapter,empty,scope(),q0_review(&adapter,empty)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for facts in [
            Q0ConformanceEvidence {
                field_rights: false,
                ..q0_facts()
            },
            Q0ConformanceEvidence {
                exact_drain: false,
                ..q0_facts()
            },
            Q0ConformanceEvidence {
                final_transfer: false,
                ..q0_facts()
            },
            Q0ConformanceEvidence {
                no_pre_release_disclosure: false,
                ..q0_facts()
            },
        ] {
            let incomplete = ReviewedQ0StaticRecord::new(
                &adapter,
                d,
                scope(),
                review(d).semantic_evidence,
                facts,
            );
            assert!(
                matches!(owner.prepare_q0_static(&adapter,d,scope(),incomplete),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        let missing_baseline = ReviewedQ0StaticRecord::new(
            &adapter,
            d,
            scope(),
            SemanticEvidence {
                read_semantics: false,
                ..review(d).semantic_evidence
            },
            q0_facts(),
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,scope(),missing_baseline),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert_eq!(owner.usage().unwrap(), usage);
        assert_eq!(l.snapshot().unwrap(), baseline);
    }

    fn aggregate_descriptor() -> Descriptor {
        Descriptor::local_q0_aggregate_reference([1; 32], [9; 32], [2; 32], [3; 32])
    }

    fn aggregate_facts() -> crate::Q0AggregateConformanceEvidence {
        crate::Q0AggregateConformanceEvidence {
            operand_output_permission_separation: true,
            count_only_zero_operand: true,
            exact_drain: true,
            disjoint_envelope_custody: true,
            final_transfer: true,
            no_pre_release_disclosure: true,
        }
    }

    fn aggregate_review(
        adapter: &AdapterLabel,
        d: Descriptor,
    ) -> ReviewedQ0AggregateStaticRecord<'_, AdapterLabel> {
        ReviewedQ0AggregateStaticRecord::new(
            adapter,
            d,
            scope(),
            review(d).semantic_evidence,
            aggregate_facts(),
        )
    }

    #[test]
    fn aggregate_review_refuses_cross_specialization_and_incomplete_exact_evidence() {
        use crate::Q0AggregateConformanceEvidence as Facts;
        let l = ledger();
        let mut registry = root(&l, 1);
        let owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let foreign = AdapterLabel(17);
        let before = l.snapshot().unwrap();
        let usage = owner.usage().unwrap();
        let d = aggregate_descriptor();
        let ordinary = q0_descriptor();
        assert_eq!(
            d.specialization(),
            Some(StaticSpecialization::Q0AggregateReference {
                executor: [2; 32],
                provider_clock: [3; 32],
            })
        );
        assert_ne!(ordinary, d); // equal fingerprints do not equate distinct types
        assert_eq!(
            compare_exact(d, d, review(d).semantic_evidence),
            Compatibility::Unsupported
        );
        assert!(
            matches!(owner.prepare_static(&adapter,d,scope(),review(d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,scope(),q0_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        for incorrect in [ordinary, desc(1)] {
            assert!(
                matches!(owner.prepare_q0_aggregate_static(&adapter,incorrect,scope(),aggregate_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            assert!(
                matches!(owner.prepare_q0_aggregate_static(&adapter,d,scope(),aggregate_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert!(
            matches!(owner.prepare_q0_aggregate_static(&adapter,d,scope(),aggregate_review(&foreign,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_aggregate_static(&adapter,d,LocalScope::from_reviewed_label([8;16]),aggregate_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        let zero = ();
        assert!(
            matches!(owner.prepare_q0_aggregate_static(&zero,d,scope(),ReviewedQ0AggregateStaticRecord::new(&zero,d,scope(),review(d).semantic_evidence,aggregate_facts())),Err(e) if e.code()==ErrorCode::Denied)
        );
        for field in 0..4 {
            let mut f = [[1; 32], [9; 32], [2; 32], [3; 32]];
            f[field] = [0; 32];
            let empty = Descriptor::local_q0_aggregate_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_q0_aggregate_static(&adapter,empty,scope(),aggregate_review(&adapter,empty)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            f[field] = [7; 32];
            let changed = Descriptor::local_q0_aggregate_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_q0_aggregate_static(&adapter,changed,scope(),aggregate_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for f in [
            Facts {
                operand_output_permission_separation: false,
                ..aggregate_facts()
            },
            Facts {
                count_only_zero_operand: false,
                ..aggregate_facts()
            },
            Facts {
                exact_drain: false,
                ..aggregate_facts()
            },
            Facts {
                disjoint_envelope_custody: false,
                ..aggregate_facts()
            },
            Facts {
                final_transfer: false,
                ..aggregate_facts()
            },
            Facts {
                no_pre_release_disclosure: false,
                ..aggregate_facts()
            },
        ] {
            let r = ReviewedQ0AggregateStaticRecord::new(
                &adapter,
                d,
                scope(),
                review(d).semantic_evidence,
                f,
            );
            assert!(
                matches!(owner.prepare_q0_aggregate_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for semantic in [
            SemanticEvidence {
                read_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                write_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                key_order_semantics: false,
                ..review(d).semantic_evidence
            },
        ] {
            let r = ReviewedQ0AggregateStaticRecord::new(
                &adapter,
                d,
                scope(),
                semantic,
                aggregate_facts(),
            );
            assert!(
                matches!(owner.prepare_q0_aggregate_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert_eq!(owner.usage().unwrap(), usage);
        assert_eq!(l.snapshot().unwrap(), before);
    }

    #[test]
    fn aggregate_review_uses_same_exact_counted_lease_adoption_and_retirement() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut foreign = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let mut foreign_owner = foreign.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let d = aggregate_descriptor();
        let approved = owner
            .prepare_q0_aggregate_static(&adapter, d, scope(), aggregate_review(&adapter, d))
            .unwrap();
        assert!(
            matches!(foreign_owner.bind_approved_static(approved,0),Err(e) if e.code()==ErrorCode::Denied)
        );
        let approved = owner
            .prepare_q0_aggregate_static(&adapter, d, scope(), aggregate_review(&adapter, d))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        let before = l.snapshot().unwrap().held();
        let mut port = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 2))
            .unwrap();
        assert_eq!(port.descriptor(), d);
        port.adopt_pending(&view).unwrap();
        owner.retire(binding.generation()).unwrap();
        assert!(owner.view().unwrap().negotiate(request()).is_err());
        assert!(core::ptr::eq(
            port.adapter_after_live_validation().unwrap(),
            &adapter
        ));
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&l,2)),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        port.release_after_owner_drain().unwrap().settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), before);
    }

    fn grouped_descriptor() -> Descriptor {
        Descriptor::local_q0_grouped_reference([1; 32], [9; 32], [2; 32], [3; 32])
    }

    fn grouped_facts() -> crate::Q0GroupedConformanceEvidence {
        crate::Q0GroupedConformanceEvidence {
            grouping_operand_output_permission_separation: true,
            nullable_key_exact_order: true,
            exact_drain: true,
            disjoint_envelope_custody: true,
            final_transfer: true,
            no_pre_release_disclosure: true,
        }
    }

    fn grouped_review(
        adapter: &AdapterLabel,
        d: Descriptor,
    ) -> ReviewedQ0GroupedStaticRecord<'_, AdapterLabel> {
        ReviewedQ0GroupedStaticRecord::new(
            adapter,
            d,
            scope(),
            review(d).semantic_evidence,
            grouped_facts(),
        )
    }

    #[test]
    fn grouped_review_refuses_cross_specialization_and_incomplete_exact_evidence() {
        use crate::Q0GroupedConformanceEvidence as Facts;
        let l = ledger();
        let mut registry = root(&l, 1);
        let owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let foreign = AdapterLabel(17);
        let before = l.snapshot().unwrap();
        let usage = owner.usage().unwrap();
        let d = grouped_descriptor();
        let ordinary = q0_descriptor();
        assert_eq!(
            d.specialization(),
            Some(StaticSpecialization::Q0GroupedReference {
                executor: [2; 32],
                provider_clock: [3; 32],
            })
        );
        assert_ne!(ordinary, d); // equal fingerprints do not equate distinct types
        assert_eq!(
            compare_exact(d, d, review(d).semantic_evidence),
            Compatibility::Unsupported
        );
        assert!(
            matches!(owner.prepare_static(&adapter,d,scope(),review(d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,scope(),q0_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        for incorrect in [
            ordinary,
            desc(1),
            aggregate_descriptor(),
            ordered_descriptor(),
        ] {
            assert!(
                matches!(owner.prepare_q0_grouped_static(&adapter,incorrect,scope(),grouped_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            assert!(
                matches!(owner.prepare_q0_grouped_static(&adapter,d,scope(),grouped_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert!(
            matches!(owner.prepare_q0_grouped_static(&adapter,d,scope(),grouped_review(&foreign,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_grouped_static(&adapter,d,LocalScope::from_reviewed_label([8;16]),grouped_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_aggregate_static(&adapter,d,scope(),aggregate_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_ordered_static(&adapter,d,scope(),ordered_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        let zero = ();
        assert!(
            matches!(owner.prepare_q0_grouped_static(&zero,d,scope(),ReviewedQ0GroupedStaticRecord::new(&zero,d,scope(),review(d).semantic_evidence,grouped_facts())),Err(e) if e.code()==ErrorCode::Denied)
        );
        for field in 0..4 {
            let mut f = [[1; 32], [9; 32], [2; 32], [3; 32]];
            f[field] = [0; 32];
            let empty = Descriptor::local_q0_grouped_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_q0_grouped_static(&adapter,empty,scope(),grouped_review(&adapter,empty)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            f[field] = [7; 32];
            let changed = Descriptor::local_q0_grouped_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_q0_grouped_static(&adapter,changed,scope(),grouped_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for f in [
            Facts {
                grouping_operand_output_permission_separation: false,
                ..grouped_facts()
            },
            Facts {
                nullable_key_exact_order: false,
                ..grouped_facts()
            },
            Facts {
                exact_drain: false,
                ..grouped_facts()
            },
            Facts {
                disjoint_envelope_custody: false,
                ..grouped_facts()
            },
            Facts {
                final_transfer: false,
                ..grouped_facts()
            },
            Facts {
                no_pre_release_disclosure: false,
                ..grouped_facts()
            },
        ] {
            let r = ReviewedQ0GroupedStaticRecord::new(
                &adapter,
                d,
                scope(),
                review(d).semantic_evidence,
                f,
            );
            assert!(
                matches!(owner.prepare_q0_grouped_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for semantic in [
            SemanticEvidence {
                read_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                write_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                key_order_semantics: false,
                ..review(d).semantic_evidence
            },
        ] {
            let r =
                ReviewedQ0GroupedStaticRecord::new(&adapter, d, scope(), semantic, grouped_facts());
            assert!(
                matches!(owner.prepare_q0_grouped_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert_eq!(owner.usage().unwrap(), usage);
        assert_eq!(l.snapshot().unwrap(), before);
    }

    #[test]
    fn grouped_review_uses_same_exact_counted_lease_adoption_and_retirement() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut foreign = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let mut foreign_owner = foreign.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let d = grouped_descriptor();
        let approved = owner
            .prepare_q0_grouped_static(&adapter, d, scope(), grouped_review(&adapter, d))
            .unwrap();
        assert!(
            matches!(foreign_owner.bind_approved_static(approved,0),Err(e) if e.code()==ErrorCode::Denied)
        );
        let approved = owner
            .prepare_q0_grouped_static(&adapter, d, scope(), grouped_review(&adapter, d))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        let before = l.snapshot().unwrap().held();
        let mut port = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 2))
            .unwrap();
        assert_eq!(port.descriptor(), d);
        port.adopt_pending(&view).unwrap();
        owner.retire(binding.generation()).unwrap();
        assert!(owner.view().unwrap().negotiate(request()).is_err());
        assert!(core::ptr::eq(
            port.adapter_after_live_validation().unwrap(),
            &adapter
        ));
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&l,2)),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        port.release_after_owner_drain().unwrap().settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), before);
    }

    fn join_descriptor() -> Descriptor {
        Descriptor::local_q0_join_reference([1; 32], [9; 32], [2; 32], [3; 32])
    }

    fn join_facts() -> crate::Q0JoinConformanceEvidence {
        crate::Q0JoinConformanceEvidence {
            distinct_role_permission_separation: true,
            exact_role_pass_completion: true,
            exact_drain: true,
            disjoint_envelope_custody: true,
            final_transfer: true,
            no_pre_release_disclosure: true,
        }
    }

    fn join_review(
        adapter: &AdapterLabel,
        d: Descriptor,
    ) -> ReviewedQ0JoinStaticRecord<'_, AdapterLabel> {
        ReviewedQ0JoinStaticRecord::new(
            adapter,
            d,
            scope(),
            review(d).semantic_evidence,
            join_facts(),
        )
    }

    #[test]
    fn join_review_refuses_cross_specialization_and_incomplete_exact_evidence() {
        use crate::Q0JoinConformanceEvidence as Facts;
        let l = ledger();
        let mut registry = root(&l, 1);
        let owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let foreign = AdapterLabel(17);
        let before = l.snapshot().unwrap();
        let usage = owner.usage().unwrap();
        let d = join_descriptor();
        let ordinary = q0_descriptor();
        assert_eq!(
            d.specialization(),
            Some(StaticSpecialization::Q0JoinReference {
                executor: [2; 32],
                provider_clock: [3; 32],
            })
        );
        assert_ne!(ordinary, d); // equal fingerprints do not equate distinct types
        assert_eq!(
            compare_exact(d, d, review(d).semantic_evidence),
            Compatibility::Unsupported
        );
        assert!(
            matches!(owner.prepare_static(&adapter,d,scope(),review(d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,scope(),q0_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        for incorrect in [
            ordinary,
            desc(1),
            aggregate_descriptor(),
            ordered_descriptor(),
        ] {
            assert!(
                matches!(owner.prepare_q0_join_static(&adapter,incorrect,scope(),join_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            assert!(
                matches!(owner.prepare_q0_join_static(&adapter,d,scope(),join_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert!(
            matches!(owner.prepare_q0_join_static(&adapter,d,scope(),join_review(&foreign,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_join_static(&adapter,d,LocalScope::from_reviewed_label([8;16]),join_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_aggregate_static(&adapter,d,scope(),aggregate_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_ordered_static(&adapter,d,scope(),ordered_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_grouped_static(&adapter,d,scope(),grouped_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_k1_point_static(&adapter,d,scope(),point_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        let zero = ();
        assert!(
            matches!(owner.prepare_q0_join_static(&zero,d,scope(),ReviewedQ0JoinStaticRecord::new(&zero,d,scope(),review(d).semantic_evidence,join_facts())),Err(e) if e.code()==ErrorCode::Denied)
        );
        for field in 0..4 {
            let mut f = [[1; 32], [9; 32], [2; 32], [3; 32]];
            f[field] = [0; 32];
            let empty = Descriptor::local_q0_join_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_q0_join_static(&adapter,empty,scope(),join_review(&adapter,empty)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            f[field] = [7; 32];
            let changed = Descriptor::local_q0_join_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_q0_join_static(&adapter,changed,scope(),join_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for f in [
            Facts {
                distinct_role_permission_separation: false,
                ..join_facts()
            },
            Facts {
                exact_role_pass_completion: false,
                ..join_facts()
            },
            Facts {
                exact_drain: false,
                ..join_facts()
            },
            Facts {
                disjoint_envelope_custody: false,
                ..join_facts()
            },
            Facts {
                final_transfer: false,
                ..join_facts()
            },
            Facts {
                no_pre_release_disclosure: false,
                ..join_facts()
            },
        ] {
            let r = ReviewedQ0JoinStaticRecord::new(
                &adapter,
                d,
                scope(),
                review(d).semantic_evidence,
                f,
            );
            assert!(
                matches!(owner.prepare_q0_join_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for semantic in [
            SemanticEvidence {
                read_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                write_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                key_order_semantics: false,
                ..review(d).semantic_evidence
            },
        ] {
            let r = ReviewedQ0JoinStaticRecord::new(&adapter, d, scope(), semantic, join_facts());
            assert!(
                matches!(owner.prepare_q0_join_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert_eq!(owner.usage().unwrap(), usage);
        assert_eq!(l.snapshot().unwrap(), before);
    }

    #[test]
    fn join_review_uses_same_exact_counted_lease_adoption_and_retirement() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut foreign = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let mut foreign_owner = foreign.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let d = join_descriptor();
        let approved = owner
            .prepare_q0_join_static(&adapter, d, scope(), join_review(&adapter, d))
            .unwrap();
        assert!(
            matches!(foreign_owner.bind_approved_static(approved,0),Err(e) if e.code()==ErrorCode::Denied)
        );
        let approved = owner
            .prepare_q0_join_static(&adapter, d, scope(), join_review(&adapter, d))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        let before = l.snapshot().unwrap().held();
        let mut port = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 2))
            .unwrap();
        assert_eq!(port.descriptor(), d);
        port.adopt_pending(&view).unwrap();
        owner.retire(binding.generation()).unwrap();
        assert!(owner.view().unwrap().negotiate(request()).is_err());
        assert!(core::ptr::eq(
            port.adapter_after_live_validation().unwrap(),
            &adapter
        ));
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&l,2)),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        port.release_after_owner_drain().unwrap().settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), before);
    }

    fn point_descriptor() -> Descriptor {
        Descriptor::local_k1_point_reference([1; 32], [9; 32], [2; 32], [3; 32])
    }

    fn point_facts() -> crate::K1PointConformanceEvidence {
        crate::K1PointConformanceEvidence {
            exact_descriptor_key_rights: true,
            exact_single_point_resolution: true,
            distinct_point_child_drain: true,
            disjoint_envelope_custody: true,
            final_transfer: true,
            no_pre_release_disclosure: true,
        }
    }

    fn point_review(
        adapter: &AdapterLabel,
        d: Descriptor,
    ) -> ReviewedK1PointStaticRecord<'_, AdapterLabel> {
        ReviewedK1PointStaticRecord::new(
            adapter,
            d,
            scope(),
            review(d).semantic_evidence,
            point_facts(),
        )
    }

    #[test]
    fn point_review_refuses_cross_specialization_and_incomplete_exact_evidence() {
        use crate::K1PointConformanceEvidence as Facts;
        let l = ledger();
        let mut registry = root(&l, 1);
        let owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let foreign = AdapterLabel(17);
        let before = l.snapshot().unwrap();
        let usage = owner.usage().unwrap();
        let d = point_descriptor();
        let ordinary = q0_descriptor();
        assert_eq!(
            d.specialization(),
            Some(StaticSpecialization::K1PointReference {
                executor: [2; 32],
                provider_clock: [3; 32],
            })
        );
        assert_ne!(ordinary, d); // equal fingerprints do not equate distinct types
        assert_eq!(
            compare_exact(d, d, review(d).semantic_evidence),
            Compatibility::Unsupported
        );
        assert!(
            matches!(owner.prepare_static(&adapter,d,scope(),review(d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,scope(),q0_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        for incorrect in [
            ordinary,
            desc(1),
            aggregate_descriptor(),
            ordered_descriptor(),
        ] {
            assert!(
                matches!(owner.prepare_k1_point_static(&adapter,incorrect,scope(),point_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            assert!(
                matches!(owner.prepare_k1_point_static(&adapter,d,scope(),point_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert!(
            matches!(owner.prepare_k1_point_static(&adapter,d,scope(),point_review(&foreign,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_k1_point_static(&adapter,d,LocalScope::from_reviewed_label([8;16]),point_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_aggregate_static(&adapter,d,scope(),aggregate_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_ordered_static(&adapter,d,scope(),ordered_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_grouped_static(&adapter,d,scope(),grouped_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_join_static(&adapter,d,scope(),join_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        let zero = ();
        assert!(
            matches!(owner.prepare_k1_point_static(&zero,d,scope(),ReviewedK1PointStaticRecord::new(&zero,d,scope(),review(d).semantic_evidence,point_facts())),Err(e) if e.code()==ErrorCode::Denied)
        );
        for field in 0..4 {
            let mut f = [[1; 32], [9; 32], [2; 32], [3; 32]];
            f[field] = [0; 32];
            let empty = Descriptor::local_k1_point_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_k1_point_static(&adapter,empty,scope(),point_review(&adapter,empty)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            f[field] = [7; 32];
            let changed = Descriptor::local_k1_point_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_k1_point_static(&adapter,changed,scope(),point_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for f in [
            Facts {
                exact_descriptor_key_rights: false,
                ..point_facts()
            },
            Facts {
                exact_single_point_resolution: false,
                ..point_facts()
            },
            Facts {
                distinct_point_child_drain: false,
                ..point_facts()
            },
            Facts {
                disjoint_envelope_custody: false,
                ..point_facts()
            },
            Facts {
                final_transfer: false,
                ..point_facts()
            },
            Facts {
                no_pre_release_disclosure: false,
                ..point_facts()
            },
        ] {
            let r = ReviewedK1PointStaticRecord::new(
                &adapter,
                d,
                scope(),
                review(d).semantic_evidence,
                f,
            );
            assert!(
                matches!(owner.prepare_k1_point_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for semantic in [
            SemanticEvidence {
                read_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                write_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                key_order_semantics: false,
                ..review(d).semantic_evidence
            },
        ] {
            let r = ReviewedK1PointStaticRecord::new(&adapter, d, scope(), semantic, point_facts());
            assert!(
                matches!(owner.prepare_k1_point_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert_eq!(owner.usage().unwrap(), usage);
        assert_eq!(l.snapshot().unwrap(), before);
    }

    #[test]
    fn point_review_uses_same_exact_counted_lease_adoption_and_retirement() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut foreign = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let mut foreign_owner = foreign.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let d = point_descriptor();
        let approved = owner
            .prepare_k1_point_static(&adapter, d, scope(), point_review(&adapter, d))
            .unwrap();
        assert!(
            matches!(foreign_owner.bind_approved_static(approved,0),Err(e) if e.code()==ErrorCode::Denied)
        );
        let approved = owner
            .prepare_k1_point_static(&adapter, d, scope(), point_review(&adapter, d))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        let before = l.snapshot().unwrap().held();
        let mut port = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 2))
            .unwrap();
        assert_eq!(port.descriptor(), d);
        port.adopt_pending(&view).unwrap();
        owner.retire(binding.generation()).unwrap();
        assert!(owner.view().unwrap().negotiate(request()).is_err());
        assert!(core::ptr::eq(
            port.adapter_after_live_validation().unwrap(),
            &adapter
        ));
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&l,2)),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        port.release_after_owner_drain().unwrap().settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), before);
    }

    fn ordered_descriptor() -> Descriptor {
        Descriptor::local_q0_ordered_reference([1; 32], [9; 32], [2; 32], [3; 32])
    }

    fn ordered_facts() -> crate::Q0OrderedConformanceEvidence {
        crate::Q0OrderedConformanceEvidence {
            ordering_operand_output_permission_separation: true,
            exact_stable_null_last_order: true,
            exact_drain: true,
            disjoint_envelope_custody: true,
            final_transfer: true,
            no_pre_release_disclosure: true,
        }
    }

    fn ordered_review(
        adapter: &AdapterLabel,
        d: Descriptor,
    ) -> ReviewedQ0OrderedStaticRecord<'_, AdapterLabel> {
        ReviewedQ0OrderedStaticRecord::new(
            adapter,
            d,
            scope(),
            review(d).semantic_evidence,
            ordered_facts(),
        )
    }

    #[test]
    fn ordered_review_refuses_cross_specialization_and_incomplete_exact_evidence() {
        use crate::Q0OrderedConformanceEvidence as Facts;
        let l = ledger();
        let mut registry = root(&l, 1);
        let owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let foreign = AdapterLabel(17);
        let before = l.snapshot().unwrap();
        let usage = owner.usage().unwrap();
        let d = ordered_descriptor();
        let ordinary = q0_descriptor();
        assert_eq!(
            d.specialization(),
            Some(StaticSpecialization::Q0OrderedReference {
                executor: [2; 32],
                provider_clock: [3; 32],
            })
        );
        assert_ne!(ordinary, d); // equal fingerprints do not equate distinct types
        assert_eq!(
            compare_exact(d, d, review(d).semantic_evidence),
            Compatibility::Unsupported
        );
        assert!(
            matches!(owner.prepare_static(&adapter,d,scope(),review(d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_static(&adapter,d,scope(),q0_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        for incorrect in [
            ordinary,
            desc(1),
            aggregate_descriptor(),
            grouped_descriptor(),
        ] {
            assert!(
                matches!(owner.prepare_q0_ordered_static(&adapter,incorrect,scope(),ordered_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            assert!(
                matches!(owner.prepare_q0_ordered_static(&adapter,d,scope(),ordered_review(&adapter,incorrect)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert!(
            matches!(owner.prepare_q0_ordered_static(&adapter,d,scope(),ordered_review(&foreign,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_ordered_static(&adapter,d,LocalScope::from_reviewed_label([8;16]),ordered_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(owner.prepare_q0_aggregate_static(&adapter,d,scope(),aggregate_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        assert!(
            matches!(owner.prepare_q0_grouped_static(&adapter,d,scope(),grouped_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        let zero = ();
        assert!(
            matches!(owner.prepare_q0_ordered_static(&zero,d,scope(),ReviewedQ0OrderedStaticRecord::new(&zero,d,scope(),review(d).semantic_evidence,ordered_facts())),Err(e) if e.code()==ErrorCode::Denied)
        );
        for field in 0..4 {
            let mut f = [[1; 32], [9; 32], [2; 32], [3; 32]];
            f[field] = [0; 32];
            let empty = Descriptor::local_q0_ordered_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_q0_ordered_static(&adapter,empty,scope(),ordered_review(&adapter,empty)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
            f[field] = [7; 32];
            let changed = Descriptor::local_q0_ordered_reference(f[0], f[1], f[2], f[3]);
            assert!(
                matches!(owner.prepare_q0_ordered_static(&adapter,changed,scope(),ordered_review(&adapter,d)),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for f in [
            Facts {
                ordering_operand_output_permission_separation: false,
                ..ordered_facts()
            },
            Facts {
                exact_stable_null_last_order: false,
                ..ordered_facts()
            },
            Facts {
                exact_drain: false,
                ..ordered_facts()
            },
            Facts {
                disjoint_envelope_custody: false,
                ..ordered_facts()
            },
            Facts {
                final_transfer: false,
                ..ordered_facts()
            },
            Facts {
                no_pre_release_disclosure: false,
                ..ordered_facts()
            },
        ] {
            let r = ReviewedQ0OrderedStaticRecord::new(
                &adapter,
                d,
                scope(),
                review(d).semantic_evidence,
                f,
            );
            assert!(
                matches!(owner.prepare_q0_ordered_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        for semantic in [
            SemanticEvidence {
                read_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                write_semantics: false,
                ..review(d).semantic_evidence
            },
            SemanticEvidence {
                key_order_semantics: false,
                ..review(d).semantic_evidence
            },
        ] {
            let r =
                ReviewedQ0OrderedStaticRecord::new(&adapter, d, scope(), semantic, ordered_facts());
            assert!(
                matches!(owner.prepare_q0_ordered_static(&adapter,d,scope(),r),Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
        assert_eq!(owner.usage().unwrap(), usage);
        assert_eq!(l.snapshot().unwrap(), before);
    }

    #[test]
    fn ordered_review_uses_same_exact_counted_lease_adoption_and_retirement() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut foreign = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let mut foreign_owner = foreign.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let d = ordered_descriptor();
        let approved = owner
            .prepare_q0_ordered_static(&adapter, d, scope(), ordered_review(&adapter, d))
            .unwrap();
        assert!(
            matches!(foreign_owner.bind_approved_static(approved,0),Err(e) if e.code()==ErrorCode::Denied)
        );
        let approved = owner
            .prepare_q0_ordered_static(&adapter, d, scope(), ordered_review(&adapter, d))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        let before = l.snapshot().unwrap().held();
        let mut port = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 2))
            .unwrap();
        assert_eq!(port.descriptor(), d);
        port.adopt_pending(&view).unwrap();
        owner.retire(binding.generation()).unwrap();
        assert!(owner.view().unwrap().negotiate(request()).is_err());
        assert!(core::ptr::eq(
            port.adapter_after_live_validation().unwrap(),
            &adapter
        ));
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&l,2)),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        port.release_after_owner_drain().unwrap().settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), before);
    }

    #[test]
    fn q0_review_original_adoption_and_retirement_keep_exact_lease() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut other = root(&l, 2);
        let mut owner = registry.bootstrap().unwrap();
        let mut other_owner = other.bootstrap().unwrap();
        let adapter = AdapterLabel(17);
        let d = q0_descriptor();
        let baseline = l.snapshot().unwrap().held();
        let approved = owner
            .prepare_q0_static(&adapter, d, scope(), q0_review(&adapter, d))
            .unwrap();
        assert!(
            matches!(other_owner.bind_approved_static(approved,0),Err(e) if e.code()==ErrorCode::Denied)
        );
        let approved = owner
            .prepare_q0_static(&adapter, d, scope(), q0_review(&adapter, d))
            .unwrap();
        assert!(
            matches!(owner.bind_approved_static(approved,1),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        let binding = owner
            .bind_approved_static(
                owner
                    .prepare_q0_static(&adapter, d, scope(), q0_review(&adapter, d))
                    .unwrap(),
                0,
            )
            .unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        assert_eq!(offer.descriptor(), d);
        let mut adopted = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 2))
            .unwrap();
        assert_eq!(adopted.descriptor(), d);
        adopted.adopt_pending(&view).unwrap();
        let mut pending = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 2))
            .unwrap();
        owner.retire(binding.generation()).unwrap();
        assert!(owner.view().unwrap().negotiate(request()).is_err());
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&l,2)),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        assert!(matches!(pending.adopt_pending(&view),Err(e) if e.code()==ErrorCode::Unavailable));
        assert!(core::ptr::eq(
            adopted.adapter_after_live_validation().unwrap(),
            &adapter
        ));
        assert!(core::ptr::eq(
            pending.adapter_for_owner_cleanup().unwrap(),
            &adapter
        ));
        assert_eq!(
            (
                owner.usage().unwrap().pending,
                owner.usage().unwrap().adopted
            ),
            (1, 1)
        );
        adopted
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        pending
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
    }

    #[test]
    fn core_cleanup_seam_preserves_original_root_ordinal_and_ledger() {
        let l = ledger();
        let foreign = ledger();
        let mut registry = root(&l, 2);
        let other = root(&l, 2);
        let mut owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(42);
        let d = desc(1);
        let candidate = owner
            .prepare_static(&adapter, d, scope(), review(d))
            .unwrap();
        let binding = owner.bind_approved_static(candidate, 0).unwrap();
        let v = owner.view().unwrap();
        assert!(v.same_root(&owner.view().unwrap()));
        assert!(!v.same_root(&other.view().unwrap()));
        let offer = v.negotiate(request()).unwrap();
        let mut p = binding
            .acquire(&v, offer, Role::LocalEnginePort, scope(), lease(&l, 2))
            .unwrap();
        assert_eq!(p.instance_sequence(), 1);
        assert_eq!(p.scope(), scope());
        assert!(p.same_ledger(&lease(&l, 2)).unwrap());
        assert!(!p.same_ledger(&lease(&foreign, 2)).unwrap());
        owner.retire(binding.generation()).unwrap();
        assert!(p.adapter_after_live_validation().is_err());
        assert!(core::ptr::eq(
            p.adapter_for_owner_cleanup().unwrap(),
            &adapter
        ));
        p.release_after_owner_drain().unwrap().settle().unwrap();
        assert!(p.adapter_for_owner_cleanup().is_err());
        let candidate = owner
            .prepare_static(&adapter, d, scope(), review(d))
            .unwrap();
        let binding = owner.bind_approved_static(candidate, 2).unwrap();
        let v = owner.view().unwrap();
        let mut p = binding
            .acquire(
                &v,
                v.negotiate(request()).unwrap(),
                Role::LocalEnginePort,
                scope(),
                lease(&l, 2),
            )
            .unwrap();
        assert_eq!(p.instance_sequence(), 2);
        p.release_after_owner_drain().unwrap().settle().unwrap();
    }

    #[test]
    fn static_metadata_not_authority_or_fallback() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(7);
        let mismatch = owner.prepare_static(&adapter, desc(1), scope(), review(desc(2)));
        assert!(matches!(mismatch,Err(e) if e.code()==ErrorCode::Unsupported));
        let mut r = review(desc(1));
        r.semantic_evidence.key_order_semantics = false;
        assert!(owner.prepare_static(&adapter, desc(1), scope(), r).is_err());
        assert!(!owner.root.usage().unwrap().active);
        let candidate = owner
            .prepare_static(&adapter, desc(1), scope(), review(desc(1)))
            .unwrap();
        assert!(!owner.root.usage().unwrap().active);
        let binding = owner.bind_approved_static(candidate, 0).unwrap();
        assert_eq!(binding.generation(), 1);
        let view = owner.view().unwrap();
        assert!(view
            .negotiate(Request {
                profile: RequestedProfile::Durable,
                ..request()
            })
            .is_err());
        assert!(view
            .negotiate(Request {
                profile: RequestedProfile::Network,
                ..request()
            })
            .is_err());
        assert!(view
            .negotiate(Request {
                profile: RequestedProfile::Protected,
                ..request()
            })
            .is_err());
        assert_eq!(owner.root.usage().unwrap().pending, 0);
    }
    #[test]
    fn foreign_equal_label_root_and_foreign_ledger_refuse() {
        let l = ledger();
        let foreign_ledger = ledger();
        let (mut a, mut b) = (root(&l, 2), root(&l, 2));
        let (mut ra, mut rb) = (a.bootstrap().unwrap(), b.bootstrap().unwrap());
        let adapter = AdapterLabel(1);
        let ca = ra
            .prepare_static(&adapter, desc(1), scope(), review(desc(1)))
            .unwrap();
        assert!(matches!(rb.bind_approved_static(ca,0),Err(e) if e.code()==ErrorCode::Denied));
        let ca = ra
            .prepare_static(&adapter, desc(1), scope(), review(desc(1)))
            .unwrap();
        let cb = rb
            .prepare_static(&adapter, desc(1), scope(), review(desc(1)))
            .unwrap();
        let ba = ra.bind_approved_static(ca, 0).unwrap();
        let _bb = rb.bind_approved_static(cb, 0).unwrap();
        let va = ra.view().unwrap();
        let vb = rb.view().unwrap();
        let offer = vb.negotiate(request()).unwrap();
        assert!(
            matches!(ba.acquire(&vb,offer,Role::LocalEnginePort,scope(),lease(&l,2)),Err(e) if e.code()==ErrorCode::Denied)
        );
        let before = foreign_ledger.snapshot().unwrap().consumed();
        assert!(
            matches!(ba.acquire(&va,va.negotiate(request()).unwrap(),Role::LocalEnginePort,scope(),lease(&foreign_ledger,2)),
            Err(e) if e.code()==ErrorCode::Denied)
        );
        assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign_ledger.snapshot().unwrap().consumed(), before);
    }
    #[test]
    fn foreign_undergrant_denied_before_capacity_or_work() {
        let l = ledger();
        let foreign = ledger();
        let mut registry = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(4);
        let d = desc(1);
        let candidate = owner
            .prepare_static(&adapter, d, scope(), review(d))
            .unwrap();
        let binding = owner.bind_approved_static(candidate, 0).unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        let original = l.snapshot().unwrap();
        let foreign_before = foreign.snapshot().unwrap();
        let before = owner.usage().unwrap();
        let empty = foreign.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),empty),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&foreign,1)),Err(e) if e.code()==ErrorCode::Denied)
        );
        assert_eq!(foreign.snapshot().unwrap(), foreign_before);
        let empty = l.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),empty),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        assert_eq!(l.snapshot().unwrap(), original);
        assert_eq!(owner.usage().unwrap(), before);
        let mut eligible = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 1))
            .unwrap();
        assert_eq!(eligible.instance_sequence(), 1);
        eligible
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
    }

    #[test]
    fn pre_reserved_candidate_cannot_insert_after_retirement() {
        let l = ledger();
        let mut registry = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(4);
        let d = desc(1);
        let binding = owner
            .bind_approved_static(
                owner
                    .prepare_static(&adapter, d, scope(), review(d))
                    .unwrap(),
                0,
            )
            .unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        let held_before = l.snapshot().unwrap().held();
        // Hold the exact candidate grant before retirement, but no pending
        // record exists. This is the documented retire-before-insertion schedule.
        let held_candidate = lease(&l, 1);
        assert_eq!(owner.usage().unwrap().pending, 0);
        owner.retire(1).unwrap();
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),held_candidate),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        assert_eq!(l.snapshot().unwrap().held(), held_before);
        let retired = owner.usage().unwrap();
        assert_eq!((retired.pending, retired.adopted), (0, 0));
        assert!(!retired.active);
        let replacement = owner
            .bind_approved_static(
                owner
                    .prepare_static(&adapter, d, scope(), review(d))
                    .unwrap(),
                2,
            )
            .unwrap();
        let current = owner.view().unwrap();
        let mut p = replacement
            .acquire(
                &current,
                current.negotiate(request()).unwrap(),
                Role::LocalEnginePort,
                scope(),
                lease(&l, 1),
            )
            .unwrap();
        assert_eq!(p.instance_sequence(), 1);
        p.release_after_owner_drain().unwrap().settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), held_before);
    }

    #[test]
    fn pending_retirement_wins_and_original_ticket_returns() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut owner = registry.bootstrap().unwrap();
        let adapter = AdapterLabel(7);
        let record = owner
            .prepare_static(&adapter, desc(1), scope(), review(desc(1)))
            .unwrap();
        let binding = owner.bind_approved_static(record, 0).unwrap();
        let view = owner.view().unwrap();
        let baseline = l.snapshot().unwrap().held();
        let mut p = binding
            .acquire(
                &view,
                view.negotiate(request()).unwrap(),
                Role::LocalEnginePort,
                scope(),
                lease(&l, 2),
            )
            .unwrap();
        assert_eq!(owner.root.usage().unwrap().pending, 1);
        assert!(p.validate_pending_for_initialize(&view).is_ok());
        assert_eq!(owner.retire(1).unwrap(), 2);
        assert!(p.adopt_pending(&view).is_err());
        assert!(p.adapter_after_live_validation().is_err());
        assert_eq!(owner.root.usage().unwrap().pending, 1);
        let returned = p.release_after_owner_drain().unwrap();
        assert_eq!(owner.root.usage().unwrap().pending, 0);
        returned.settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        assert!(p.release_after_owner_drain().is_err());
    }
    #[test]
    fn adoption_wins_and_retirement_preserves_exact_adapter() {
        let l = ledger();
        let mut registry = root(&l, 2);
        let mut owner = registry.bootstrap().unwrap();
        let a = AdapterLabel(7);
        let b = AdapterLabel(8);
        let candidate = owner
            .prepare_static(&a, desc(1), scope(), review(desc(1)))
            .unwrap();
        let binding = owner.bind_approved_static(candidate, 0).unwrap();
        let view = owner.view().unwrap();
        let baseline = l.snapshot().unwrap().held();
        let mut p = binding
            .acquire(
                &view,
                view.negotiate(request()).unwrap(),
                Role::LocalEnginePort,
                scope(),
                lease(&l, 2),
            )
            .unwrap();
        p.validate_pending_for_initialize(&view).unwrap();
        p.adopt_pending(&view).unwrap();
        assert!(p.adopt_pending(&view).is_err());
        assert_eq!(owner.root.usage().unwrap().adopted, 1);
        owner.retire(1).unwrap();
        let candidate = owner
            .prepare_static(&b, desc(2), scope(), review(desc(2)))
            .unwrap();
        let _replacement = owner.bind_approved_static(candidate, 2).unwrap();
        // The old scoped lease keeps the original concrete reference.
        assert!(core::ptr::eq(
            p.adapter_after_live_validation().unwrap(),
            &a
        ));
        assert_eq!(p.adapter_after_live_validation().unwrap().0, 7);
        assert!(binding
            .acquire(
                &view,
                view.negotiate(request()).unwrap(),
                Role::LocalEnginePort,
                scope(),
                lease(&l, 2)
            )
            .is_err());
        p.release_after_owner_drain().unwrap().settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
    }
    #[test]
    fn book_full_and_counter_exhaustion_leave_exact_accounting() {
        let l = ledger();
        let mut registry = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let a = AdapterLabel(1);
        let candidate = owner
            .prepare_static(&a, desc(1), scope(), review(desc(1)))
            .unwrap();
        let binding = owner.bind_approved_static(candidate, 0).unwrap();
        let view = owner.view().unwrap();
        let offer = view.negotiate(request()).unwrap();
        let mut p = binding
            .acquire(&view, offer, Role::LocalEnginePort, scope(), lease(&l, 1))
            .unwrap();
        let held = l.snapshot().unwrap().held();
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&l,1)),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        assert_eq!(owner.root.usage().unwrap().pending, 1);
        assert_eq!(l.snapshot().unwrap().held(), held);
        p.release_after_owner_drain().unwrap().settle().unwrap();
        owner.root.lock().unwrap().next_lease = u64::MAX;
        let held = l.snapshot().unwrap().held();
        assert!(
            matches!(binding.acquire(&view,offer,Role::LocalEnginePort,scope(),lease(&l,1)),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        assert_eq!(owner.root.usage().unwrap().pending, 0);
        assert_eq!(l.snapshot().unwrap().held(), held);
    }
    #[test]
    fn terminal_retirement_fences_new_and_pending_but_preserves_adopted_cleanup() {
        let l = ledger();
        let mut registry = root(&l, 3);
        let mut owner = registry.bootstrap().unwrap();
        // Accelerate the private owner counter; obtain all binding, view,
        // offer and lease evidence through the real public owner operations.
        owner.root.lock().unwrap().generation = u64::MAX - 1;
        let adapter = AdapterLabel(4);
        let replacement = AdapterLabel(5);
        let d = desc(1);
        let binding = owner
            .bind_approved_static(
                owner
                    .prepare_static(&adapter, d, scope(), review(d))
                    .unwrap(),
                u64::MAX - 1,
            )
            .unwrap();
        assert_eq!(binding.generation(), u64::MAX);
        let old = owner.view().unwrap();
        let offer = old.negotiate(request()).unwrap();
        let baseline = l.snapshot().unwrap().held();
        let mut adopted = binding
            .acquire(&old, offer, Role::LocalEnginePort, scope(), lease(&l, 3))
            .unwrap();
        assert_eq!(adopted.instance_sequence(), 1);
        adopted.adopt_pending(&old).unwrap();
        let mut pending = binding
            .acquire(&old, offer, Role::LocalEnginePort, scope(), lease(&l, 3))
            .unwrap();
        assert_eq!(pending.instance_sequence(), 2);
        pending.validate_pending_for_initialize(&old).unwrap();
        let pre_reserved = lease(&l, 3);
        let held_with_two_leases = {
            let mut held = l.snapshot().unwrap().held();
            // Only RetainedBytes from this unused reservation must be returned;
            // the rejected attempt may consume its own conservative search work.
            held = held.with(
                Dimension::RetainedBytes,
                held.get(Dimension::RetainedBytes)
                    - Registry::required_lease_retained_bytes().unwrap(),
            );
            held
        };
        let before = owner.usage().unwrap();
        assert!(matches!(owner.retire(u64::MAX - 1), Err(e) if e.code() == ErrorCode::Unavailable));
        assert_eq!(owner.usage().unwrap(), before);
        assert_eq!(owner.retire(u64::MAX).unwrap(), u64::MAX);
        let terminal = RegistryUsage {
            generation: u64::MAX,
            active: false,
            pending: 1,
            adopted: 1,
        };
        assert_eq!(owner.usage().unwrap(), terminal);
        let current = owner.view().unwrap();
        assert_eq!(current.generation(), old.generation());
        assert!(current.negotiate(request()).is_err());
        // A cached old view can still describe its inert offer, but neither
        // that view nor the new inactive view can authorize insertion.
        let cached = old.negotiate(request()).unwrap();
        assert_eq!(cached.generation(), offer.generation());
        assert_eq!(cached.descriptor(), offer.descriptor());
        assert_eq!(cached.scope(), offer.scope());
        assert!(
            matches!(binding.acquire(&old, offer, Role::LocalEnginePort, scope(), pre_reserved),
                         Err(e) if e.code() == ErrorCode::Unavailable)
        );
        assert!(
            matches!(binding.acquire(&current, offer, Role::LocalEnginePort, scope(), lease(&l, 3)),
                         Err(e) if e.code() == ErrorCode::Unavailable)
        );
        assert_eq!(owner.usage().unwrap(), terminal);
        assert_eq!(owner.root.lock().unwrap().next_lease, 2);
        assert_eq!(
            l.snapshot().unwrap().held().get(Dimension::RetainedBytes),
            held_with_two_leases.get(Dimension::RetainedBytes)
        );
        assert!(
            matches!(pending.validate_pending_for_initialize(&old), Err(e) if e.code() == ErrorCode::Unavailable)
        );
        assert!(
            matches!(pending.adopt_pending(&old), Err(e) if e.code() == ErrorCode::Unavailable)
        );
        assert!(
            matches!(pending.adapter_after_live_validation(), Err(e) if e.code() == ErrorCode::Unavailable)
        );
        assert!(pending.is_pending().unwrap());
        assert!(!adopted.is_pending().unwrap());
        assert!(core::ptr::eq(
            adopted.adapter_after_live_validation().unwrap(),
            &adapter
        ));
        assert!(core::ptr::eq(
            pending.adapter_for_owner_cleanup().unwrap(),
            &adapter
        ));
        assert!(core::ptr::eq(
            adopted.adapter_for_owner_cleanup().unwrap(),
            &adapter
        ));
        let candidate = owner
            .prepare_static(&replacement, desc(2), scope(), review(desc(2)))
            .unwrap();
        assert!(
            matches!(owner.bind_approved_static(candidate, u64::MAX), Err(e) if e.code() == ErrorCode::ResourceExhausted)
        );
        assert!(matches!(owner.retire(u64::MAX), Err(e) if e.code() == ErrorCode::Unavailable));
        assert_eq!(owner.usage().unwrap(), terminal);
        pending
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        assert!(pending.release_after_owner_drain().is_err());
        assert!(pending.adapter_for_owner_cleanup().is_err());
        assert_eq!(owner.usage().unwrap().pending, 0);
        assert_eq!(owner.usage().unwrap().adopted, 1);
        assert!(core::ptr::eq(
            adopted.adapter_after_live_validation().unwrap(),
            &adapter
        ));
        adopted
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        assert!(adopted.release_after_owner_drain().is_err());
        assert!(adopted.adapter_for_owner_cleanup().is_err());
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        assert_eq!(
            owner.usage().unwrap(),
            RegistryUsage {
                generation: u64::MAX,
                active: false,
                pending: 0,
                adopted: 0
            }
        );
        let candidate = owner
            .prepare_static(&replacement, desc(2), scope(), review(desc(2)))
            .unwrap();
        assert!(
            matches!(owner.bind_approved_static(candidate, u64::MAX), Err(e) if e.code() == ErrorCode::ResourceExhausted)
        );
        assert_eq!(owner.root.lock().unwrap().next_lease, 2);
    }

    #[test]
    fn lost_token_remains_counted_and_root_loss_fences_ledger() {
        let l = ledger();
        {
            let mut registry = root(&l, 1);
            let mut owner = registry.bootstrap().unwrap();
            let a = AdapterLabel(1);
            let candidate = owner
                .prepare_static(&a, desc(1), scope(), review(desc(1)))
                .unwrap();
            let binding = owner.bind_approved_static(candidate, 0).unwrap();
            let view = owner.view().unwrap();
            let p = binding
                .acquire(
                    &view,
                    view.negotiate(request()).unwrap(),
                    Role::LocalEnginePort,
                    scope(),
                    lease(&l, 1),
                )
                .unwrap();
            let held = l.snapshot().unwrap().held();
            drop(p);
            assert_eq!(owner.root.usage().unwrap().pending, 1);
            assert_eq!(l.snapshot().unwrap().held(), held);
        }
        assert_eq!(l.snapshot().unwrap_err().code(), ErrorCode::Unavailable);
    }
    #[test]
    fn concurrent_retirement_and_adoption_linearize_once() {
        let l = ledger();
        let mut registry = root(&l, 1);
        let mut owner = registry.bootstrap().unwrap();
        let a = AdapterLabel(9);
        let candidate = owner
            .prepare_static(&a, desc(1), scope(), review(desc(1)))
            .unwrap();
        let binding = owner.bind_approved_static(candidate, 0).unwrap();
        let view = owner.view().unwrap();
        let baseline = l.snapshot().unwrap().held();
        let p = binding
            .acquire(
                &view,
                view.negotiate(request()).unwrap(),
                Role::LocalEnginePort,
                scope(),
                lease(&l, 1),
            )
            .unwrap();
        let barrier = std::sync::Barrier::new(2);
        let (mut p, result) = std::thread::scope(|threads| {
            let other = &barrier;
            let worker = threads.spawn(move || {
                let mut token = p;
                other.wait();
                let result = token.adopt_pending(&view);
                (token, result)
            });
            barrier.wait();
            owner.retire(1).unwrap();
            worker.join().unwrap()
        });
        let usage = owner.root.usage().unwrap();
        match result {
            Ok(()) => {
                assert_eq!((usage.pending, usage.adopted), (0, 1));
                assert_eq!(p.adapter_after_live_validation().unwrap().0, 9);
            }
            Err(_) => {
                assert_eq!((usage.pending, usage.adopted), (1, 0));
                assert!(p.adapter_after_live_validation().is_err());
            }
        }
        p.release_after_owner_drain().unwrap().settle().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
    }

    #[test]
    fn owner_bootstrap_never_reminted() {
        let l = ledger();
        let mut registry = root(&l, 0);
        {
            let _owner = registry.bootstrap().unwrap();
        }
        assert!(matches!(registry.bootstrap(),Err(e) if e.code()==ErrorCode::Denied));
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod d1c_tests {
    use super::*;
    use crate::{D1cConformanceEvidence, Request, RequestedProfile};
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};

    fn ledger() -> ResourceLedger {
        ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 1_000_000)
                .with(Dimension::RetainedBytes, 1_000_000)
                .with(Dimension::WorkUnits, 1_000_000)
                .with(Dimension::InputBytes, 1_000_000),
        )
    }
    fn root(l: &ResourceLedger, capacity: u64) -> Registry<'_> {
        let grant = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(
                        Dimension::MemoryBytes,
                        Registry::required_book_bytes(capacity).unwrap(),
                    )
                    .with(Dimension::WorkUnits, capacity),
            ))
            .unwrap();
        Registry::new(grant, capacity).unwrap()
    }
    fn grant(l: &ResourceLedger, capacity: u64) -> RequestGrant<'_> {
        l.admit(Estimate::known(
            Quantities::ZERO
                .with(
                    Dimension::RetainedBytes,
                    Registry::required_lease_retained_bytes().unwrap(),
                )
                .with(Dimension::WorkUnits, capacity),
        ))
        .unwrap()
    }
    fn scope() -> LocalScope {
        LocalScope::from_reviewed_label([1; 16])
    }
    fn desc() -> Descriptor {
        Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32])
    }
    fn facts() -> D1cConformanceEvidence {
        D1cConformanceEvidence {
            provider_qualification: [4; 32],
            exact_identity: true,
            fenced_writer: true,
            recovery: true,
            durable_barrier: true,
            exact_cleanup: true,
        }
    }
    fn review(p: &u8) -> ReviewedD1cStaticRecord<'_, u8> {
        ReviewedD1cStaticRecord::new(p, desc(), scope(), facts())
    }
    fn request() -> Request {
        Request {
            profile: RequestedProfile::D1cId1,
            role: Role::LocalDurableEnginePort,
            scope: scope(),
        }
    }

    #[cfg(feature = "private-staging-settlement-fixture")]
    #[test]
    fn private_handoff_preserves_claim_and_requires_original_child_receipt() {
        use samueldb_resource::PrivateDisposalEscrow;
        let l = ledger();
        #[cfg(feature = "private-staging-successor-fixture")]
        let foreign = ledger();
        let mut r = root(&l, 3);
        let mut owner = r.bootstrap().unwrap();
        let a = 17u8;
        let b = 19u8;
        let approved = owner
            .prepare_d1c_static(&a, desc(), scope(), review(&a))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let old_view = owner.view().unwrap();
        let mut original = binding
            .acquire(
                &old_view,
                old_view.negotiate(request()).unwrap(),
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 3),
            )
            .unwrap();
        let mut claim = grant(&l, 30);
        original
            .claim_durable_store(&old_view, [8; 16], &mut claim)
            .unwrap();
        original.adopt_pending(&old_view).unwrap();
        original.mark_private_staging_original(7).unwrap();
        assert!(original.adapter_after_live_validation().is_err());
        assert!(original.release_after_owner_drain().is_err());
        owner.retire(binding.generation()).unwrap();
        let approved = owner
            .prepare_d1c_static(&b, desc(), scope(), review(&b))
            .unwrap();
        let next = owner
            .bind_approved_static(approved, owner.usage().unwrap().generation)
            .unwrap();
        let v = owner.view().unwrap();
        let mut precharge = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 10000)
                    .with(Dimension::RetainedBytes, 10000)
                    .with(Dimension::WorkUnits, 10000),
            ))
            .unwrap();
        let child = grant(&l, 3);
        let mut child_escrow =
            PrivateDisposalEscrow::prepare(&mut precharge, child.private_disposal_identity())
                .unwrap();
        let mut lease_escrow = PrivateDisposalEscrow::prepare(
            &mut precharge,
            original.private_lease_identity().unwrap(),
        )
        .unwrap();
        let sibling = grant(&l, 3);
        let mut sibling_escrow =
            PrivateDisposalEscrow::prepare(&mut precharge, sibling.private_disposal_identity())
                .unwrap();
        assert!(sibling_escrow.bind(sibling).is_ok());
        let wrong = sibling_escrow.settle().unwrap();
        let mut id = [0; 16];
        id[..8].copy_from_slice(&original.instance_sequence().to_be_bytes());
        id[8..].copy_from_slice(&7u64.to_be_bytes());
        let mut basis = precharge.try_retained_vector(4).unwrap();
        for byte in b"plan" {
            basis.try_push(*byte).unwrap();
        }
        let prepared = original
            .prepare_private_handoff(
                &next,
                id,
                basis,
                grant(&l, 3),
                lease_escrow.expectation(),
                child_escrow.expectation(),
            )
            .unwrap();
        let handoff = original.select_private_handoff(prepared).unwrap();
        assert!(handoff.take_old_lease(&wrong).is_err());
        assert!(handoff.transfer(b"plan").is_err());
        assert_eq!(owner.usage().unwrap().adopted, 1);
        let mut ordinary = next
            .acquire(
                &v,
                v.negotiate(request()).unwrap(),
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 3),
            )
            .unwrap();
        assert!(ordinary
            .claim_durable_store(&v, [8; 16], &mut claim)
            .is_err());
        assert!(child_escrow.bind(child).is_ok());
        let receipt = child_escrow.settle().unwrap();
        let old_lease = handoff.take_old_lease(&receipt).unwrap();
        assert!(handoff.take_old_lease(&receipt).is_err());
        assert!(lease_escrow.bind(old_lease).is_ok());
        assert!(handoff.attest_old_lease_settled(&wrong).is_err());
        let receipt = lease_escrow.settle().unwrap();
        handoff.attest_old_lease_settled(&receipt).unwrap();
        assert!(handoff.transfer(b"wrong").is_err());
        let successor = handoff.transfer(b"plan").unwrap();
        assert!(successor > original.instance_sequence());
        assert_eq!(
            (
                owner.usage().unwrap().pending,
                owner.usage().unwrap().adopted
            ),
            (2, 0)
        );
        assert!(handoff.transfer(b"plan").is_err());
        assert!(ordinary
            .claim_durable_store(&v, [8; 16], &mut claim)
            .is_err());
        assert!(original.release_after_owner_drain().is_err());
        let mut resolve = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::InputBytes, 20)
                    .with(Dimension::WorkUnits, 20),
            ))
            .unwrap();
        assert!(original
            .resolve_private_handoff([9; 16], b"plan", &mut resolve)
            .is_err());
        assert!(original
            .resolve_private_handoff(id, b"wrong", &mut resolve)
            .is_err());
        assert_eq!(
            original
                .resolve_private_handoff(id, b"plan", &mut resolve)
                .unwrap(),
            successor
        );
        #[cfg(feature = "private-staging-successor-fixture")]
        {
            let foreign_grant = grant(&foreign, 3);
            assert!(original
                .preflight_private_successor(&handoff, &next, &foreign_grant)
                .is_err());
            let mut attempt_parent = l
                .admit(Estimate::known(
                    Quantities::ZERO
                        .with(Dimension::InputBytes, 100)
                        .with(Dimension::WorkUnits, 100)
                        .with(Dimension::RetainedBytes, 1000)
                        .with(Dimension::MemoryBytes, 1000),
                ))
                .unwrap();
            let (mut attempt, lineage) =
                attempt_parent.split_attempt(attempt_parent.held()).unwrap();
            #[allow(unused_mut)]
            let mut successor_child = attempt
                .split(Quantities::ZERO.with(Dimension::RetainedBytes, 64))
                .unwrap();
            let unrelated = grant(&l, 3);
            assert!(original
                .select_private_successor(
                    &handoff,
                    &next,
                    id,
                    b"plan",
                    &unrelated,
                    lineage,
                    &mut attempt
                )
                .is_err());
            assert!(original
                .select_private_successor(
                    &handoff,
                    &next,
                    id,
                    b"wrong",
                    &successor_child,
                    lineage,
                    &mut attempt
                )
                .is_err());
            let selection = original
                .select_private_successor(
                    &handoff,
                    &next,
                    id,
                    b"plan",
                    &successor_child,
                    lineage,
                    &mut attempt,
                )
                .unwrap();
            assert_eq!(*selection.adapter_for_qualification().unwrap(), 19);
            assert!(original
                .select_private_successor(
                    &handoff,
                    &next,
                    id,
                    b"plan",
                    &successor_child,
                    lineage,
                    &mut attempt
                )
                .is_err());
            assert!(ordinary
                .claim_durable_store(&v, [8; 16], &mut claim)
                .is_err());
            #[cfg(not(feature = "private-staging-dispatch-fixture"))]
            selection.qualify_nonserving(&successor_child).unwrap();
            #[cfg(feature = "private-staging-dispatch-fixture")]
            {
                let mut operation = attempt.try_retained_vector(4).unwrap();
                for &b in b"next" {
                    operation.try_push(b).unwrap();
                }
                let qualified = selection
                    .qualify_nonserving_for_dispatch(&successor_child, operation)
                    .unwrap();
                let mut dispatch_parent = l
                    .admit(Estimate::known(
                        Quantities::ZERO
                            .with(Dimension::InputBytes, 100)
                            .with(Dimension::WorkUnits, 200),
                    ))
                    .unwrap();
                let (mut dispatch, dispatch_lineage) = dispatch_parent
                    .split_attempt(dispatch_parent.held())
                    .unwrap();
                assert_eq!(
                    *qualified
                        .preflight_owner(&next, &successor_child, &dispatch)
                        .unwrap(),
                    19
                );
                assert!(qualified
                    .finish_dispatch(PrivateClaimDisposition::Committed)
                    .is_err());
                assert!(qualified
                    .compare_prepared(b"wrong", b"next", &mut dispatch)
                    .is_err());
                assert!(qualified
                    .compare_prepared(b"plan", b"other", &mut dispatch)
                    .is_err());
                assert!(qualified
                    .select_dispatch(b"plan", b"next", &successor_child, lineage, &mut dispatch)
                    .is_err());
                qualified.validate_prepared().unwrap();
                assert!(qualified
                    .select_dispatch(
                        b"plan",
                        b"next",
                        &unrelated,
                        dispatch_lineage,
                        &mut dispatch
                    )
                    .is_err());
                qualified
                    .select_dispatch(
                        b"plan",
                        b"next",
                        &successor_child,
                        dispatch_lineage,
                        &mut dispatch,
                    )
                    .unwrap();
                assert!(qualified.validate_prepared().is_err());
                qualified.validate_dispatch_pending().unwrap();
                assert!(!qualified.matches_dispatch_attempt(&attempt).unwrap());
                assert!(qualified.matches_dispatch_attempt(&dispatch).unwrap());
                assert!(qualified
                    .select_dispatch(
                        b"plan",
                        b"next",
                        &successor_child,
                        dispatch_lineage,
                        &mut dispatch
                    )
                    .is_err());
                assert!(ordinary
                    .claim_durable_store(&v, [8; 16], &mut claim)
                    .is_err());
                // Structural Registry control only: no actual physical
                // commit is claimed by this lower-level unit test.
                #[cfg(not(feature = "private-staging-row-recovery-fixture"))]
                qualified
                    .finish_dispatch(PrivateClaimDisposition::Unresolved)
                    .unwrap();
                #[cfg(feature = "private-staging-row-recovery-fixture")]
                qualified
                    .finish_dispatch(PrivateClaimDisposition::Committed)
                    .unwrap();
                assert!(qualified.validate_dispatch_pending().is_err());
                assert!(qualified
                    .finish_dispatch(PrivateClaimDisposition::Committed)
                    .is_err());
                assert!(qualified
                    .select_dispatch(
                        b"plan",
                        b"next",
                        &successor_child,
                        dispatch_lineage,
                        &mut dispatch
                    )
                    .is_err());
                assert_eq!(
                    original
                        .resolve_private_handoff(id, b"plan", &mut dispatch)
                        .unwrap(),
                    successor
                );
                assert!(ordinary
                    .claim_durable_store(&v, [8; 16], &mut claim)
                    .is_err());
                #[cfg(feature = "private-staging-row-recovery-fixture")]
                {
                    let bound = Quantities::ZERO
                        .with(Dimension::InputBytes, 1000)
                        .with(Dimension::WorkUnits, 1000)
                        .with(Dimension::RetainedBytes, 10000)
                        .with(Dimension::MemoryBytes, 10000);
                    let mut recovery_parent = l.admit(Estimate::known(bound)).unwrap();
                    let (mut recovery, recovery_lineage) = recovery_parent
                        .split_attempt(recovery_parent.held())
                        .unwrap();
                    assert_eq!(
                        *qualified
                            .preflight_post_owner(
                                &next,
                                &successor_child,
                                PrivateRowPhase::Recovery,
                                &recovery
                            )
                            .unwrap(),
                        19
                    );
                    assert!(qualified
                        .begin_post_stage(
                            PrivateRowPhase::Recovery,
                            b"plan",
                            b"wrong",
                            &successor_child,
                            recovery_lineage,
                            None,
                            &mut recovery
                        )
                        .is_err());
                    assert!(qualified
                        .begin_post_stage(
                            PrivateRowPhase::Recovery,
                            b"plan",
                            b"next",
                            &successor_child,
                            dispatch_lineage,
                            None,
                            &mut dispatch
                        )
                        .is_err());
                    qualified
                        .begin_post_stage(
                            PrivateRowPhase::Recovery,
                            b"plan",
                            b"next",
                            &successor_child,
                            recovery_lineage,
                            None,
                            &mut recovery,
                        )
                        .unwrap();
                    assert!(qualified
                        .begin_post_stage(
                            PrivateRowPhase::Recovery,
                            b"plan",
                            b"next",
                            &successor_child,
                            recovery_lineage,
                            None,
                            &mut recovery
                        )
                        .is_err());
                    qualified
                        .validate_post_stage(PrivateRowPhase::Recovery)
                        .unwrap();
                    assert!(qualified
                        .validate_post_stage(PrivateRowPhase::Retirement)
                        .is_err());
                    assert!(!qualified
                        .matches_post_attempt(PrivateRowPhase::Recovery, &dispatch)
                        .unwrap());
                    assert!(qualified
                        .matches_post_attempt(PrivateRowPhase::Recovery, &recovery)
                        .unwrap());
                    qualified.finish_row_recovery(true).unwrap();
                    let mut retirement_parent = l.admit(Estimate::known(bound)).unwrap();
                    let mut row_child_escrow = PrivateDisposalEscrow::prepare(
                        &mut retirement_parent,
                        successor_child.private_disposal_identity(),
                    )
                    .unwrap();
                    let mut row_lease_escrow = PrivateDisposalEscrow::prepare(
                        &mut retirement_parent,
                        qualified.row_lease_identity().unwrap(),
                    )
                    .unwrap();
                    let (mut retirement, retirement_lineage) = retirement_parent
                        .split_attempt(retirement_parent.held())
                        .unwrap();
                    qualified
                        .begin_post_stage(
                            PrivateRowPhase::Retirement,
                            b"plan",
                            b"next",
                            &successor_child,
                            retirement_lineage,
                            Some((
                                row_child_escrow.expectation(),
                                row_lease_escrow.expectation(),
                            )),
                            &mut retirement,
                        )
                        .unwrap();
                    assert!(qualified.take_retired_row_lease(&wrong).is_err());
                    assert!(row_child_escrow.bind(successor_child).is_ok());
                    let row_child_receipt = row_child_escrow.settle().unwrap();
                    let row_lease = qualified
                        .take_retired_row_lease(&row_child_receipt)
                        .unwrap();
                    assert!(qualified
                        .take_retired_row_lease(&row_child_receipt)
                        .is_err());
                    assert!(qualified.attest_retired_row_lease(&wrong).is_err());
                    assert!(row_lease_escrow.bind(row_lease).is_ok());
                    let row_lease_receipt = row_lease_escrow.settle().unwrap();
                    qualified
                        .attest_retired_row_lease(&row_lease_receipt)
                        .unwrap();
                    assert!(qualified
                        .attest_retired_row_lease(&row_lease_receipt)
                        .is_err());
                    assert!(qualified
                        .validate_post_stage(PrivateRowPhase::Retirement)
                        .is_err());
                    assert!(original
                        .resolve_private_handoff(id, b"plan", &mut dispatch)
                        .is_err());
                    assert_eq!(
                        (
                            owner.usage().unwrap().pending,
                            owner.usage().unwrap().adopted
                        ),
                        (2, 0)
                    );
                    assert!(ordinary
                        .claim_durable_store(&v, [8; 16], &mut claim)
                        .is_err());
                    recovery.release_checked().unwrap();
                    retirement.release_checked().unwrap();
                }
                dispatch.release_checked().unwrap();
            }
            #[cfg(not(feature = "private-staging-row-recovery-fixture"))]
            {
                assert!(original
                    .select_private_successor(
                        &handoff,
                        &next,
                        id,
                        b"plan",
                        &successor_child,
                        lineage,
                        &mut attempt
                    )
                    .is_err());
                assert_eq!(
                    original
                        .resolve_private_handoff(id, b"plan", &mut attempt)
                        .unwrap(),
                    successor
                );
                assert_eq!(
                    (
                        owner.usage().unwrap().pending,
                        owner.usage().unwrap().adopted
                    ),
                    (2, 0)
                );
                assert!(ordinary
                    .claim_durable_store(&v, [8; 16], &mut claim)
                    .is_err());
                // Losing the actual private child has no ordinary cleanup or
                // inferred release; the selected claim remains nonserving.
                successor_child.retain_unresolved();
            }
        }
        ordinary
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
    }

    #[test]
    fn local_store_claim_excludes_pending_adopted_and_retired_originals() {
        let l = ledger();
        let foreign = ledger();
        let mut r = root(&l, 3);
        let mut owner = r.bootstrap().unwrap();
        let a = 17u8;
        let approved = owner
            .prepare_d1c_static(&a, desc(), scope(), review(&a))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let v = owner.view().unwrap();
        let offer = v.negotiate(request()).unwrap();
        let acquire = || {
            binding
                .acquire(
                    &v,
                    offer,
                    Role::LocalDurableEnginePort,
                    scope(),
                    grant(&l, 3),
                )
                .unwrap()
        };
        let mut p = acquire();
        let mut q = acquire();
        let mut first = grant(&l, 30);
        let mut second = grant(&l, 30);
        let mut wrong = grant(&foreign, 30);
        assert!(p.claim_durable_store(&v, [8; 16], &mut wrong).is_err());
        assert!(p.claim_durable_store(&v, [0; 16], &mut first).is_err());
        p.claim_durable_store(&v, [8; 16], &mut first).unwrap();
        assert!(p.claim_durable_store(&v, [9; 16], &mut first).is_err());
        assert!(q.claim_durable_store(&v, [8; 16], &mut second).is_err());
        p.adopt_pending(&v).unwrap();
        assert!(q.claim_durable_store(&v, [8; 16], &mut second).is_err());
        // Distinct logical stores are not made mutually exclusive.
        q.claim_durable_store(&v, [9; 16], &mut second).unwrap();
        q.release_after_owner_drain().unwrap().settle().unwrap();
        let old = p.instance_sequence();
        owner.retire(binding.generation()).unwrap();
        let b = 19u8;
        let approved = owner
            .prepare_d1c_static(&b, desc(), scope(), review(&b))
            .unwrap();
        let next = owner
            .bind_approved_static(approved, owner.usage().unwrap().generation)
            .unwrap();
        let current = owner.view().unwrap();
        let mut later = next
            .acquire(
                &current,
                current.negotiate(request()).unwrap(),
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 3),
            )
            .unwrap();
        assert!(later.instance_sequence() > old);
        assert!(later.claim_durable_store(&v, [8; 16], &mut second).is_err());
        assert!(later
            .claim_durable_store(&current, [8; 16], &mut second)
            .is_err());
        // Retirement alone did not remove original counted claim.
        assert_eq!(owner.usage().unwrap().adopted, 1);
        p.release_after_owner_drain().unwrap().settle().unwrap();
        assert!(p.claim_durable_store(&v, [8; 16], &mut first).is_err());
        later
            .claim_durable_store(&current, [8; 16], &mut second)
            .unwrap();
        later.adopt_pending(&current).unwrap();
        later.release_after_owner_drain().unwrap().settle().unwrap();
        let mut race_a = next
            .acquire(
                &current,
                current.negotiate(request()).unwrap(),
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 3),
            )
            .unwrap();
        let mut race_b = next
            .acquire(
                &current,
                current.negotiate(request()).unwrap(),
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 3),
            )
            .unwrap();
        let start = std::sync::Barrier::new(2);
        let (a_won, b_won) = std::thread::scope(|s| {
            let t = s.spawn(|| {
                start.wait();
                race_a
                    .claim_durable_store(&current, [10; 16], &mut first)
                    .is_ok()
            });
            start.wait();
            let b = race_b
                .claim_durable_store(&current, [10; 16], &mut second)
                .is_ok();
            (t.join().unwrap(), b)
        });
        assert_ne!(a_won, b_won);
        race_a
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        race_b
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        first.release_checked().unwrap();
        second.release_checked().unwrap();
        wrong.release_checked().unwrap();
        assert_eq!(
            (
                owner.usage().unwrap().pending,
                owner.usage().unwrap().adopted
            ),
            (0, 0)
        );
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn exact_adapter_independent_facts_scope_and_predecessor() {
        let l = ledger();
        let mut r = root(&l, 2);
        let mut owner = r.bootstrap().unwrap();
        let a = 17u8;
        let b = 17u8;
        let usage = owner.usage().unwrap();
        assert!(owner
            .prepare_d1c_static(&b, desc(), scope(), review(&a))
            .is_err());
        assert!(owner
            .prepare_d1c_static(
                &a,
                desc(),
                LocalScope::from_reviewed_label([9; 16]),
                review(&a)
            )
            .is_err());
        assert!(owner
            .prepare_d1c_static(
                &a,
                Descriptor::local_d1c_id1([2; 32], [8; 32], [4; 32]),
                scope(),
                review(&a)
            )
            .is_err());
        for i in 0..6 {
            let mut e = facts();
            match i {
                0 => e.exact_identity = false,
                1 => e.fenced_writer = false,
                2 => e.recovery = false,
                3 => e.durable_barrier = false,
                4 => e.exact_cleanup = false,
                _ => e.provider_qualification = [9; 32],
            }
            let review = ReviewedD1cStaticRecord::new(&a, desc(), scope(), e);
            assert!(owner
                .prepare_d1c_static(&a, desc(), scope(), review)
                .is_err());
        }
        let zero = Descriptor::local_d1c_id1([0; 32], [3; 32], [4; 32]);
        assert!(owner
            .prepare_d1c_static(
                &a,
                zero,
                scope(),
                ReviewedD1cStaticRecord::new(&a, zero, scope(), facts())
            )
            .is_err());
        let z = ();
        assert!(owner
            .prepare_d1c_static(
                &z,
                desc(),
                scope(),
                ReviewedD1cStaticRecord::new(&z, desc(), scope(), facts())
            )
            .is_err());
        assert_eq!(owner.usage().unwrap(), usage);
        let stale = owner
            .prepare_d1c_static(&a, desc(), scope(), review(&a))
            .unwrap();
        let approved = owner
            .prepare_d1c_static(&a, desc(), scope(), review(&a))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let v = owner.view().unwrap();
        let offer = v.negotiate(request()).unwrap();
        for profile in [
            RequestedProfile::G1V,
            RequestedProfile::Durable,
            RequestedProfile::Network,
            RequestedProfile::Protected,
        ] {
            assert!(v
                .negotiate(Request {
                    profile,
                    ..request()
                })
                .is_err());
        }
        assert!(v
            .negotiate(Request {
                role: Role::LocalEnginePort,
                ..request()
            })
            .is_err());
        let mut lease = binding
            .acquire(
                &v,
                offer,
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 2),
            )
            .unwrap();
        lease.release_after_owner_drain().unwrap().settle().unwrap();
        owner.retire(binding.generation()).unwrap();
        assert!(owner
            .bind_approved_static(stale, owner.usage().unwrap().generation)
            .is_err());
    }

    #[test]
    fn retirement_cancellation_counts_original_obligation_and_reuse_refuses() {
        let l = ledger();
        let foreign = ledger();
        let mut r = root(&l, 2);
        let foreign_root = root(&foreign, 2);
        let mut owner = r.bootstrap().unwrap();
        let a = 17u8;
        let approved = owner
            .prepare_d1c_static(&a, desc(), scope(), review(&a))
            .unwrap();
        let binding = owner.bind_approved_static(approved, 0).unwrap();
        let v = owner.view().unwrap();
        let offer = v.negotiate(request()).unwrap();
        let baseline = l.snapshot().unwrap().held();
        assert!(binding
            .acquire(
                &foreign_root.view().unwrap(),
                offer,
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 2)
            )
            .is_err());
        assert!(binding
            .acquire(
                &v,
                offer,
                Role::LocalDurableEnginePort,
                scope(),
                grant(&foreign, 2)
            )
            .is_err());
        assert!(binding
            .acquire(
                &v,
                offer,
                Role::LocalDurableEnginePort,
                LocalScope::from_reviewed_label([9; 16]),
                grant(&l, 2)
            )
            .is_err());
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        let mut pending = binding
            .acquire(
                &v,
                offer,
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 2),
            )
            .unwrap();
        let mut adopted = binding
            .acquire(
                &v,
                offer,
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 2),
            )
            .unwrap();
        assert!(pending
            .validate_pending_for_initialize(&foreign_root.view().unwrap())
            .is_err());
        assert!(pending.is_pending().unwrap());
        adopted.validate_pending_for_initialize(&v).unwrap();
        assert!(matches!(adopted.adopt_pending(&v), Err(e) if e.code() == ErrorCode::Denied));
        assert!(adopted.is_pending().unwrap());
        let mut claim = grant(&l, 2);
        adopted
            .claim_durable_store(&v, [8; 16], &mut claim)
            .unwrap();
        claim.release_checked().unwrap();
        adopted.adopt_pending(&v).unwrap();
        assert!(adopted.adopt_pending(&v).is_err());
        let before = owner.usage().unwrap();
        assert_eq!((before.pending, before.adopted), (1, 1));
        assert!(core::ptr::eq(
            adopted.adapter_after_live_validation().unwrap(),
            &a
        ));
        let pending_id = pending.instance_sequence();
        let adopted_id = adopted.instance_sequence();
        assert_ne!(pending_id, adopted_id);
        owner.retire(binding.generation()).unwrap();
        assert!(pending.adopt_pending(&v).is_err());
        assert!(pending.adapter_after_live_validation().is_err());
        assert!(core::ptr::eq(
            pending.adapter_for_owner_cleanup().unwrap(),
            &a
        ));
        assert!(core::ptr::eq(
            adopted.adapter_after_live_validation().unwrap(),
            &a
        ));
        assert_eq!(
            (
                owner.usage().unwrap().pending,
                owner.usage().unwrap().adopted
            ),
            (1, 1)
        );
        // Cancelled provisional initialization leaves the original obligation
        // pending until its fixture owner attests drain, not inferred on retirement.
        pending
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        assert!(pending.release_after_owner_drain().is_err());
        adopted
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        assert!(adopted.release_after_owner_drain().is_err());
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        let b = 17u8;
        let new = owner
            .prepare_d1c_static(&b, desc(), scope(), review(&b))
            .unwrap();
        let new_binding = owner
            .bind_approved_static(new, owner.usage().unwrap().generation)
            .unwrap();
        let v2 = owner.view().unwrap();
        assert!(new_binding
            .acquire(
                &v2,
                offer,
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 2)
            )
            .is_err());
        let offer2 = v2.negotiate(request()).unwrap();
        let mut new_lease = new_binding
            .acquire(
                &v2,
                offer2,
                Role::LocalDurableEnginePort,
                scope(),
                grant(&l, 2),
            )
            .unwrap();
        assert!(new_lease.instance_sequence() > adopted_id);
        assert!(core::ptr::eq(
            new_lease.adapter_for_owner_cleanup().unwrap(),
            &b
        ));
        new_lease
            .release_after_owner_drain()
            .unwrap()
            .settle()
            .unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
    }
}

// Default-off structural reference for the proposed external same-StoreID
// transfer owner (Doc79 R250/R251). Only inert records and proposed bytes.
// No I/O, provider, writer token, persistent authority identifier or activation.
#[cfg(all(feature = "d1c-id1", any(test, feature = "relocation-fixture")))]
pub mod relocation {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Store(pub [u8; 16]);
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Operation(pub [u8; 16]);
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Root(pub [u8; 32]);
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Writer(pub [u8; 16]);
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Endpoint {
        pub root: Root,
        pub writer: Writer,
        pub provider: [u8; 32],
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Cut {
        pub manifest_generation: u64,
        pub manifest_digest: [u8; 32],
        pub frontier: u64,
        pub catalog_epoch: u64,
        pub policy_epoch: u64,
        pub logical_state: [u8; 32],
        pub outcomes: [u8; 32],
        pub allocation_high_water: u128,
        pub coverage_writer: Writer,
        pub coverage_object: u64,
        pub coverage_ordinal: u64,
        pub sealed_tail: [u8; 32],
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct RelocationPlan {
        pub store: Store,
        pub operation: Operation,
        pub request_digest: [u8; 32],
        pub source: Endpoint,
        pub target: Endpoint,
        // Exact intended final recapture, not an earlier historical snapshot.
        pub cut: Cut,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Layout {
        // Exact source image preserved while the next target manifest anchors
        // the new, header-only active WAL. Nothing mints actual file identity.
        pub source_cut: Cut,
        pub successor_generation: u64,
        pub parent_digest: [u8; 32],
        pub successor_digest: [u8; 32],
        pub active_writer: Writer,
        pub active_object: u64,
        pub active_predecessor: [u8; 32],
        pub active_ordinal: u64,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum RelocationPhase {
        SourceAssigned(Endpoint),
        FrozenSource(RelocationPlan),
        NoWriter(RelocationPlan),
        TargetPrepared(RelocationPlan, Layout),
        TargetAssigned(RelocationPlan, Layout),
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct RelocationRecord {
        store: Store,
        generation: u64,
        phase: RelocationPhase,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Basis {
        pub store: Store,
        pub operation: Operation,
        pub request_digest: [u8; 32],
        pub predecessor_generation: u64,
    }
    // Each handoff fact is a distinct candidate shape. They are NOT proof
    // of actual provider action, and intentionally cannot be used by open.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct FrozenAdmission {
        pub basis: Basis,
        pub source: Endpoint,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct ResolvedDrain {
        pub basis: Basis,
        pub source: Endpoint,
        pub exact_outcomes: [u8; 32],
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Recapture {
        pub basis: Basis,
        pub source: Endpoint,
        pub cut: Cut,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Exclusion {
        pub basis: Basis,
        pub excluded: Endpoint,
        pub frozen_cut: Cut,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct PreparedTarget {
        pub basis: Basis,
        pub target: Endpoint,
        pub layout: Layout,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Assignment {
        pub basis: Basis,
        pub target: Endpoint,
        pub verified_layout: Layout,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    // Only fixed test records on the stack: preserving all independent
    // exact fields by value avoids introducing an uncharged heap allocation.
    #[allow(clippy::large_enum_variant)]
    pub enum RelocationStep {
        Freeze {
            plan: RelocationPlan,
            frozen: FrozenAdmission,
            drain: ResolvedDrain,
            recapture: Recapture,
        },
        Exclude(Exclusion),
        Prepare(PreparedTarget),
        Assign(Assignment),
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Refusal {
        Invalid,
        Conflict,
        Overflow,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum RelocationComparison {
        Candidate(RelocationRecord),
        AlreadyObserved(RelocationRecord),
    }

    fn valid_endpoint(e: Endpoint) -> bool {
        e.root.0 != [0; 32] && e.writer.0 != [0; 16] && e.provider != [0; 32]
    }
    fn valid_cut(c: Cut) -> bool {
        c.manifest_generation != 0
            && c.manifest_digest != [0; 32]
            && c.catalog_epoch <= c.frontier
            && c.logical_state != [0; 32]
            && c.outcomes != [0; 32]
            && c.coverage_writer.0 != [0; 16]
            && c.coverage_object != 0
            && c.sealed_tail != [0; 32]
    }
    fn valid_plan(p: RelocationPlan) -> bool {
        p.store.0 != [0; 16]
            && p.operation.0 != [0; 16]
            && p.request_digest != [0; 32]
            && valid_endpoint(p.source)
            && valid_endpoint(p.target)
            && p.source.provider == p.target.provider
            && p.source.root != p.target.root
            && p.source.writer != p.target.writer
            && valid_cut(p.cut)
    }
    fn basis(record: RelocationRecord, plan: RelocationPlan) -> Basis {
        Basis {
            store: record.store,
            operation: plan.operation,
            request_digest: plan.request_digest,
            predecessor_generation: record.generation,
        }
    }
    fn layout_matches(plan: RelocationPlan, layout: Layout) -> Result<(), Refusal> {
        let successor = plan
            .cut
            .manifest_generation
            .checked_add(1)
            .ok_or(Refusal::Overflow)?;
        if layout.source_cut != plan.cut
            || layout.successor_generation != successor
            || layout.parent_digest != plan.cut.manifest_digest
            || layout.successor_digest == [0; 32]
            || layout.successor_digest == plan.cut.manifest_digest
            || layout.active_writer != plan.target.writer
            || layout.active_object == 0
            || layout.active_predecessor != plan.cut.sealed_tail
            || layout.active_ordinal != 0
        {
            return Err(Refusal::Invalid);
        }
        Ok(())
    }
    fn valid_record(record: RelocationRecord) -> Result<(), Refusal> {
        if record.store.0 == [0; 16] || record.generation == 0 {
            return Err(Refusal::Invalid);
        }
        // Even the expected predecessor must be a coherent record shape;
        // private fixture constructors are not trusted external decoding.
        match record.phase {
            RelocationPhase::SourceAssigned(source) if !valid_endpoint(source) => {
                return Err(Refusal::Invalid)
            }
            RelocationPhase::FrozenSource(plan) | RelocationPhase::NoWriter(plan)
                if !valid_plan(plan) || plan.store != record.store =>
            {
                return Err(Refusal::Invalid)
            }
            RelocationPhase::TargetPrepared(plan, layout)
            | RelocationPhase::TargetAssigned(plan, layout) => {
                if !valid_plan(plan) || plan.store != record.store {
                    return Err(Refusal::Invalid);
                }
                layout_matches(plan, layout)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn candidate(
        expected: RelocationRecord,
        step: RelocationStep,
    ) -> Result<RelocationRecord, Refusal> {
        valid_record(expected)?;
        // Every record mutation in this reference reserves a higher monotonic
        // generation. No checked arithmetic after the candidate is built.
        let generation = expected
            .generation
            .checked_add(1)
            .ok_or(Refusal::Overflow)?;
        let phase = match (expected.phase, step) {
            (
                RelocationPhase::SourceAssigned(source),
                RelocationStep::Freeze {
                    plan,
                    frozen,
                    drain,
                    recapture,
                },
            ) => {
                if !valid_plan(plan)
                    || expected.store != plan.store
                    || source != plan.source
                    || frozen.basis != basis(expected, plan)
                    || frozen.source != source
                    || drain.basis != basis(expected, plan)
                    || drain.source != source
                    || drain.exact_outcomes != plan.cut.outcomes
                    || recapture.basis != basis(expected, plan)
                    || recapture.source != source
                    || recapture.cut != plan.cut
                {
                    return Err(Refusal::Invalid);
                }
                RelocationPhase::FrozenSource(plan)
            }
            (RelocationPhase::FrozenSource(plan), RelocationStep::Exclude(exclusion)) => {
                if exclusion.basis != basis(expected, plan)
                    || exclusion.excluded != plan.source
                    || exclusion.frozen_cut != plan.cut
                {
                    return Err(Refusal::Invalid);
                }
                RelocationPhase::NoWriter(plan)
            }
            (RelocationPhase::NoWriter(plan), RelocationStep::Prepare(target)) => {
                if target.basis != basis(expected, plan) || target.target != plan.target {
                    return Err(Refusal::Invalid);
                }
                layout_matches(plan, target.layout)?;
                RelocationPhase::TargetPrepared(plan, target.layout)
            }
            (RelocationPhase::TargetPrepared(plan, layout), RelocationStep::Assign(assignment)) => {
                if assignment.basis != basis(expected, plan)
                    || assignment.target != plan.target
                    || assignment.verified_layout != layout
                {
                    return Err(Refusal::Invalid);
                }
                layout_matches(plan, layout)?;
                RelocationPhase::TargetAssigned(plan, layout)
            }
            // A terminal target never becomes a rollback to the excluded source.
            // Another transfer needs separately authorized original operation;
            // no implicit transition, retry or new StoreID import is modeled.
            _ => return Err(Refusal::Invalid),
        };
        Ok(RelocationRecord {
            store: expected.store,
            generation,
            phase,
        })
    }

    // Readback comparison only. Current == proposed may explain a lost reply
    // at this exact phase; it doesn't attest durability or historical outcome.
    // A later unrelated record cannot be retried; the external owner must
    // consult its independent original-operation journal or stay fenced.
    #[cfg(test)]
    fn compare(
        current: RelocationRecord,
        expected: RelocationRecord,
        step: RelocationStep,
    ) -> Result<RelocationComparison, Refusal> {
        let proposed = candidate(expected, step)?;
        if current == expected {
            Ok(RelocationComparison::Candidate(proposed))
        } else if current == proposed {
            Ok(RelocationComparison::AlreadyObserved(proposed))
        } else {
            Err(Refusal::Conflict)
        }
    }

    use samueldb_error::{ErrorCode, G1vError, OperationPhase};
    use samueldb_resource::{ChargedBuffer, RequestGrant};
    type Checked<T> = samueldb_error::Result<T>;

    const RECORD_MAGIC: &[u8; 8] = b"SDBRLR01";
    const INTENT_MAGIC: &[u8; 8] = b"SDBRLI01";
    const RECORD_HEADER: usize = 8 + 1 + 16 + 8;
    const ENDPOINT_LEN: usize = 32 + 16 + 32;
    const CUT_LEN: usize = 8 + 32 + 8 * 3 + 32 * 2 + 16 + 16 + 8 * 2 + 32;
    const PLAN_LEN: usize = 16 + 16 + 32 + 2 * ENDPOINT_LEN + CUT_LEN;
    const LAYOUT_LEN: usize = CUT_LEN + 8 + 32 * 2 + 16 + 8 + 32 + 8;
    const MAX_RECORD_LEN: usize = RECORD_HEADER + PLAN_LEN + LAYOUT_LEN;

    fn error(e: Refusal) -> G1vError {
        match e {
            Refusal::Invalid => {
                G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
            }
            Refusal::Conflict => G1vError::refusal(ErrorCode::Denied, OperationPhase::Admission),
            Refusal::Overflow => G1vError::checked_bound_overflow(OperationPhase::Validation),
        }
    }
    fn invalid() -> G1vError {
        error(Refusal::Invalid)
    }
    fn wire_len(n: usize) -> Checked<u64> {
        u64::try_from(n).map_err(|_| error(Refusal::Overflow))
    }
    fn wire_put(out: &mut ChargedBuffer<'_, Vec<u8>>, bytes: &[u8]) -> Checked<()> {
        for byte in bytes {
            out.try_push(*byte)?;
        }
        Ok(())
    }
    fn put_u64(out: &mut ChargedBuffer<'_, Vec<u8>>, n: u64) -> Checked<()> {
        wire_put(out, &n.to_le_bytes())
    }
    fn put_endpoint(out: &mut ChargedBuffer<'_, Vec<u8>>, e: Endpoint) -> Checked<()> {
        wire_put(out, &e.root.0)?;
        wire_put(out, &e.writer.0)?;
        wire_put(out, &e.provider)
    }
    fn put_cut(out: &mut ChargedBuffer<'_, Vec<u8>>, c: Cut) -> Checked<()> {
        put_u64(out, c.manifest_generation)?;
        wire_put(out, &c.manifest_digest)?;
        put_u64(out, c.frontier)?;
        put_u64(out, c.catalog_epoch)?;
        put_u64(out, c.policy_epoch)?;
        wire_put(out, &c.logical_state)?;
        wire_put(out, &c.outcomes)?;
        wire_put(out, &c.allocation_high_water.to_be_bytes())?;
        wire_put(out, &c.coverage_writer.0)?;
        put_u64(out, c.coverage_object)?;
        put_u64(out, c.coverage_ordinal)?;
        wire_put(out, &c.sealed_tail)
    }
    fn put_plan(out: &mut ChargedBuffer<'_, Vec<u8>>, p: RelocationPlan) -> Checked<()> {
        wire_put(out, &p.store.0)?;
        wire_put(out, &p.operation.0)?;
        wire_put(out, &p.request_digest)?;
        put_endpoint(out, p.source)?;
        put_endpoint(out, p.target)?;
        put_cut(out, p.cut)
    }
    fn put_layout(out: &mut ChargedBuffer<'_, Vec<u8>>, l: Layout) -> Checked<()> {
        put_cut(out, l.source_cut)?;
        put_u64(out, l.successor_generation)?;
        wire_put(out, &l.parent_digest)?;
        wire_put(out, &l.successor_digest)?;
        wire_put(out, &l.active_writer.0)?;
        put_u64(out, l.active_object)?;
        wire_put(out, &l.active_predecessor)?;
        put_u64(out, l.active_ordinal)
    }
    struct Reader<'b> {
        remaining: &'b [u8],
    }
    impl<'b> Reader<'b> {
        fn take(&mut self, n: usize) -> Checked<&'b [u8]> {
            let (a, b) = self.remaining.split_at_checked(n).ok_or_else(invalid)?;
            self.remaining = b;
            Ok(a)
        }
        fn array<const N: usize>(&mut self) -> Checked<[u8; N]> {
            self.take(N)?.try_into().map_err(|_| invalid())
        }
        fn u64(&mut self) -> Checked<u64> {
            Ok(u64::from_le_bytes(self.array()?))
        }
        fn endpoint(&mut self) -> Checked<Endpoint> {
            Ok(Endpoint {
                root: Root(self.array()?),
                writer: Writer(self.array()?),
                provider: self.array()?,
            })
        }
        fn cut(&mut self) -> Checked<Cut> {
            Ok(Cut {
                manifest_generation: self.u64()?,
                manifest_digest: self.array()?,
                frontier: self.u64()?,
                catalog_epoch: self.u64()?,
                policy_epoch: self.u64()?,
                logical_state: self.array()?,
                outcomes: self.array()?,
                allocation_high_water: u128::from_be_bytes(self.array()?),
                coverage_writer: Writer(self.array()?),
                coverage_object: self.u64()?,
                coverage_ordinal: self.u64()?,
                sealed_tail: self.array()?,
            })
        }
        fn plan(&mut self) -> Checked<RelocationPlan> {
            Ok(RelocationPlan {
                store: Store(self.array()?),
                operation: Operation(self.array()?),
                request_digest: self.array()?,
                source: self.endpoint()?,
                target: self.endpoint()?,
                cut: self.cut()?,
            })
        }
        fn layout(&mut self) -> Checked<Layout> {
            Ok(Layout {
                source_cut: self.cut()?,
                successor_generation: self.u64()?,
                parent_digest: self.array()?,
                successor_digest: self.array()?,
                active_writer: Writer(self.array()?),
                active_object: self.u64()?,
                active_predecessor: self.array()?,
                active_ordinal: self.u64()?,
            })
        }
    }
    impl RelocationRecord {
        /// Construct an inert initial record shape only. No writer grant.
        pub fn source_assigned(store: Store, generation: u64, source: Endpoint) -> Checked<Self> {
            let record = Self {
                store,
                generation,
                phase: RelocationPhase::SourceAssigned(source),
            };
            valid_record(record).map_err(error)?;
            Ok(record)
        }
        pub const fn store(&self) -> Store {
            self.store
        }
        pub const fn generation(&self) -> u64 {
            self.generation
        }
        pub const fn phase(&self) -> RelocationPhase {
            self.phase
        }
        pub const fn operation(&self) -> Option<Operation> {
            match self.phase {
                RelocationPhase::SourceAssigned(_) => None,
                RelocationPhase::FrozenSource(p)
                | RelocationPhase::NoWriter(p)
                | RelocationPhase::TargetPrepared(p, _)
                | RelocationPhase::TargetAssigned(p, _) => Some(p.operation),
            }
        }
        /// Structural candidate only; FrozenSource/NoWriter/TargetPrepared
        /// never return a candidate writer. Actual provider lock is independent.
        pub const fn assigned_endpoint(&self) -> Option<Endpoint> {
            match self.phase {
                RelocationPhase::SourceAssigned(e) => Some(e),
                RelocationPhase::TargetAssigned(p, _) => Some(p.target),
                _ => None,
            }
        }
        pub const fn encoded_len(&self) -> usize {
            RECORD_HEADER
                + match self.phase {
                    RelocationPhase::SourceAssigned(_) => ENDPOINT_LEN,
                    RelocationPhase::FrozenSource(_) | RelocationPhase::NoWriter(_) => PLAN_LEN,
                    RelocationPhase::TargetPrepared(_, _)
                    | RelocationPhase::TargetAssigned(_, _) => PLAN_LEN + LAYOUT_LEN,
                }
        }
        fn put(&self, out: &mut ChargedBuffer<'_, Vec<u8>>) -> Checked<()> {
            wire_put(out, RECORD_MAGIC)?;
            let tag = match self.phase {
                RelocationPhase::SourceAssigned(_) => 1,
                RelocationPhase::FrozenSource(_) => 2,
                RelocationPhase::NoWriter(_) => 3,
                RelocationPhase::TargetPrepared(_, _) => 4,
                RelocationPhase::TargetAssigned(_, _) => 5,
            };
            out.try_push(tag)?;
            wire_put(out, &self.store.0)?;
            put_u64(out, self.generation)?;
            match self.phase {
                RelocationPhase::SourceAssigned(e) => put_endpoint(out, e),
                RelocationPhase::FrozenSource(p) | RelocationPhase::NoWriter(p) => put_plan(out, p),
                RelocationPhase::TargetPrepared(p, l) | RelocationPhase::TargetAssigned(p, l) => {
                    put_plan(out, p)?;
                    put_layout(out, l)
                }
            }
        }
        fn read_exact(bytes: &[u8]) -> Checked<Self> {
            let mut r = Reader { remaining: bytes };
            if r.take(8)? != RECORD_MAGIC {
                return Err(invalid());
            }
            let tag = r.array::<1>()?[0];
            let store = Store(r.array()?);
            let generation = r.u64()?;
            let phase = match tag {
                1 => RelocationPhase::SourceAssigned(r.endpoint()?),
                2 => RelocationPhase::FrozenSource(r.plan()?),
                3 => RelocationPhase::NoWriter(r.plan()?),
                4 => RelocationPhase::TargetPrepared(r.plan()?, r.layout()?),
                5 => RelocationPhase::TargetAssigned(r.plan()?, r.layout()?),
                _ => return Err(invalid()),
            };
            let record = Self {
                store,
                generation,
                phase,
            };
            if !r.remaining.is_empty() || bytes.len() != record.encoded_len() {
                return Err(invalid());
            }
            valid_record(record).map_err(error)?;
            Ok(record)
        }
        pub fn decode(bytes: &[u8], g: &mut RequestGrant<'_>) -> Checked<Self> {
            let n = wire_len(bytes.len())?;
            g.check_input_bytes(n)?;
            g.consume_work(n)?;
            Self::read_exact(bytes)
        }
        pub fn encode<'a>(&self, g: &mut RequestGrant<'a>) -> Checked<ChargedBuffer<'a, Vec<u8>>> {
            valid_record(*self).map_err(error)?;
            let n = wire_len(self.encoded_len())?;
            g.consume_work(n)?;
            let mut out = g.try_retained_vector(n)?;
            if let Err(e) = self.put(&mut out) {
                out.release_checked()?;
                return Err(e);
            }
            if out.as_slice().len() != self.encoded_len() {
                out.release_checked()?;
                return Err(invalid());
            }
            Ok(out)
        }
    }

    /// One exact internal transition candidate, not an external CAS token,
    /// physical writer grant or evidence of current policy/owner action.
    /// It cannot be reconstructed from an intent wire record.
    /// ```compile_fail
    /// use samueldb_registry::relocation::RelocationTransition;
    /// fn forge() -> RelocationTransition {
    ///     RelocationTransition { expected: todo!(), next: todo!() }
    /// }
    /// ```
    pub struct RelocationTransition {
        expected: RelocationRecord,
        next: RelocationRecord,
    }
    impl RelocationTransition {
        pub fn prepare(
            expected: RelocationRecord,
            step: RelocationStep,
            g: &mut RequestGrant<'_>,
        ) -> Checked<Self> {
            // Bounded fixed record shapes; charge full comparison extent before
            // structural inspection. No heap or provider callback.
            g.consume_work(wire_len(MAX_RECORD_LEN * 4)?)?;
            let next = candidate(expected, step).map_err(error)?;
            Ok(Self { expected, next })
        }
        pub const fn expected(&self) -> &RelocationRecord {
            &self.expected
        }
        pub const fn next(&self) -> &RelocationRecord {
            &self.next
        }
        pub fn compare_current(
            &self,
            current: &RelocationRecord,
            g: &mut RequestGrant<'_>,
        ) -> Checked<RelocationComparison> {
            g.consume_work(wire_len(MAX_RECORD_LEN * 2)?)?;
            compare_records(*current, self.expected, self.next).map_err(error)
        }
        pub fn encode_intent<'a>(
            &self,
            g: &mut RequestGrant<'a>,
        ) -> Checked<ChargedBuffer<'a, Vec<u8>>> {
            let size = 16usize
                .checked_add(self.expected.encoded_len())
                .and_then(|n| n.checked_add(self.next.encoded_len()))
                .ok_or_else(|| error(Refusal::Overflow))?;
            g.consume_work(wire_len(size)?)?;
            let mut out = g.try_retained_vector(wire_len(size)?)?;
            let written = (|| {
                wire_put(&mut out, INTENT_MAGIC)?;
                wire_put(
                    &mut out,
                    &u32::try_from(self.expected.encoded_len())
                        .map_err(|_| error(Refusal::Overflow))?
                        .to_le_bytes(),
                )?;
                wire_put(
                    &mut out,
                    &u32::try_from(self.next.encoded_len())
                        .map_err(|_| error(Refusal::Overflow))?
                        .to_le_bytes(),
                )?;
                self.expected.put(&mut out)?;
                self.next.put(&mut out)
            })();
            if let Err(e) = written {
                out.release_checked()?;
                return Err(e);
            }
            if out.as_slice().len() != size {
                out.release_checked()?;
                return Err(invalid());
            }
            Ok(out)
        }
    }

    fn compare_records(
        current: RelocationRecord,
        expected: RelocationRecord,
        next: RelocationRecord,
    ) -> Result<RelocationComparison, Refusal> {
        if current == expected {
            Ok(RelocationComparison::Candidate(next))
        } else if current == next {
            Ok(RelocationComparison::AlreadyObserved(next))
        } else {
            Err(Refusal::Conflict)
        }
    }
    /// Readback-only intent shape. Even identical canonical bytes cannot
    /// recreate the typed original candidate or establish durable CAS success.
    pub struct RecordedIntent {
        expected: RelocationRecord,
        next: RelocationRecord,
    }
    impl RecordedIntent {
        pub fn decode(bytes: &[u8], g: &mut RequestGrant<'_>) -> Checked<Self> {
            let n = wire_len(bytes.len())?;
            g.check_input_bytes(n)?;
            g.consume_work(n)?;
            let mut r = Reader { remaining: bytes };
            if r.take(8)? != INTENT_MAGIC {
                return Err(invalid());
            }
            let a = usize::try_from(u32::from_le_bytes(r.array()?))
                .map_err(|_| error(Refusal::Overflow))?;
            let b = usize::try_from(u32::from_le_bytes(r.array()?))
                .map_err(|_| error(Refusal::Overflow))?;
            let expected = RelocationRecord::read_exact(r.take(a)?)?;
            let next = RelocationRecord::read_exact(r.take(b)?)?;
            if !r.remaining.is_empty() {
                return Err(invalid());
            }
            // Check only legal structural successor coordinates, never recreate
            // phase facts or a positive provider/authority observation.
            if expected.store != next.store
                || expected
                    .generation
                    .checked_add(1)
                    .ok_or_else(|| error(Refusal::Overflow))?
                    != next.generation
            {
                return Err(invalid());
            }
            let legal = match (expected.phase, next.phase) {
                (RelocationPhase::SourceAssigned(e), RelocationPhase::FrozenSource(p)) => {
                    e == p.source
                }
                (RelocationPhase::FrozenSource(a), RelocationPhase::NoWriter(b)) => a == b,
                (RelocationPhase::NoWriter(a), RelocationPhase::TargetPrepared(b, _)) => a == b,
                (RelocationPhase::TargetPrepared(a, x), RelocationPhase::TargetAssigned(b, y)) => {
                    a == b && x == y
                }
                _ => false,
            };
            if !legal {
                return Err(invalid());
            }
            Ok(Self { expected, next })
        }
        pub const fn expected(&self) -> &RelocationRecord {
            &self.expected
        }
        pub const fn next(&self) -> &RelocationRecord {
            &self.next
        }
        /// Exact readback comparison only. No candidate creation from a wire intent.
        pub fn observes_exact_next(
            &self,
            current: &RelocationRecord,
            g: &mut RequestGrant<'_>,
        ) -> Checked<()> {
            g.consume_work(wire_len(MAX_RECORD_LEN)?)?;
            if current == &self.next {
                Ok(())
            } else {
                Err(error(Refusal::Conflict))
            }
        }
    }

    #[cfg(test)]
    fn initial() -> (RelocationRecord, RelocationPlan) {
        let source = Endpoint {
            root: Root([1; 32]),
            writer: Writer([2; 16]),
            provider: [3; 32],
        };
        let target = Endpoint {
            root: Root([4; 32]),
            writer: Writer([5; 16]),
            provider: [3; 32],
        };
        let store = Store([6; 16]);
        let cut = Cut {
            manifest_generation: 11,
            manifest_digest: [7; 32],
            frontier: 31,
            catalog_epoch: 18,
            policy_epoch: 9,
            logical_state: [8; 32],
            outcomes: [9; 32],
            allocation_high_water: 63,
            coverage_writer: source.writer,
            coverage_object: 10,
            coverage_ordinal: 19,
            sealed_tail: [10; 32],
        };
        (
            RelocationRecord {
                store,
                generation: 21,
                phase: RelocationPhase::SourceAssigned(source),
            },
            RelocationPlan {
                store,
                operation: Operation([11; 16]),
                request_digest: [12; 32],
                source,
                target,
                cut,
            },
        )
    }
    #[cfg(test)]
    fn freeze(r: RelocationRecord, p: RelocationPlan) -> RelocationStep {
        RelocationStep::Freeze {
            plan: p,
            frozen: FrozenAdmission {
                basis: basis(r, p),
                source: p.source,
            },
            drain: ResolvedDrain {
                basis: basis(r, p),
                source: p.source,
                exact_outcomes: p.cut.outcomes,
            },
            recapture: Recapture {
                basis: basis(r, p),
                source: p.source,
                cut: p.cut,
            },
        }
    }
    #[cfg(test)]
    fn exclude(r: RelocationRecord, p: RelocationPlan) -> RelocationStep {
        RelocationStep::Exclude(Exclusion {
            basis: basis(r, p),
            excluded: p.source,
            frozen_cut: p.cut,
        })
    }
    #[cfg(test)]
    fn prepare(r: RelocationRecord, p: RelocationPlan) -> RelocationStep {
        RelocationStep::Prepare(PreparedTarget {
            basis: basis(r, p),
            target: p.target,
            layout: Layout {
                source_cut: p.cut,
                successor_generation: p.cut.manifest_generation.checked_add(1).unwrap(),
                parent_digest: p.cut.manifest_digest,
                successor_digest: [13; 32],
                active_writer: p.target.writer,
                active_object: 1,
                active_predecessor: p.cut.sealed_tail,
                active_ordinal: 0,
            },
        })
    }
    #[cfg(test)]
    fn assign(r: RelocationRecord, p: RelocationPlan) -> RelocationStep {
        let RelocationPhase::TargetPrepared(_, layout) = r.phase else {
            panic!("fixture phase")
        };
        RelocationStep::Assign(Assignment {
            basis: basis(r, p),
            target: p.target,
            verified_layout: layout,
        })
    }

    #[test]
    fn canonical_wire_transition_and_original_readback() {
        use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
        let budget = Quantities::ZERO
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::MemoryBytes, 30000)
            .with(Dimension::RetainedBytes, 30000)
            .with(Dimension::WorkUnits, 20000000);
        let ledger = ResourceLedger::new(budget);
        let mut grant = ledger.admit(Estimate::known(budget)).unwrap();
        let (mut record, plan) = initial();
        assert_eq!(
            record,
            RelocationRecord::source_assigned(plan.store, 21, plan.source).unwrap()
        );
        assert_eq!(record.store(), plan.store);
        assert_eq!(record.generation(), 21);
        assert_eq!(record.assigned_endpoint(), Some(plan.source));
        assert_eq!(record.operation(), None);
        let mut initial_bytes = Vec::new();
        initial_bytes.extend_from_slice(b"SDBRLR01");
        initial_bytes.push(1);
        initial_bytes.extend_from_slice(&[6; 16]);
        initial_bytes.extend_from_slice(&21u64.to_le_bytes());
        initial_bytes.extend_from_slice(&[1; 32]);
        initial_bytes.extend_from_slice(&[2; 16]);
        initial_bytes.extend_from_slice(&[3; 32]);
        for (i, step_fn) in [freeze, exclude, prepare, assign].into_iter().enumerate() {
            let old = record.encode(&mut grant).unwrap();
            if i == 0 {
                assert_eq!(old.as_slice(), initial_bytes);
            }
            assert_eq!(old.as_slice().len(), record.encoded_len());
            assert_eq!(
                RelocationRecord::decode(old.as_slice(), &mut grant).unwrap(),
                record
            );
            assert!(RelocationRecord::decode(
                &old.as_slice()[..old.as_slice().len() - 1],
                &mut grant
            )
            .is_err());
            let transition =
                RelocationTransition::prepare(record, step_fn(record, plan), &mut grant).unwrap();
            assert_eq!(transition.expected(), &record);
            let next = *transition.next();
            assert_eq!(next.operation(), Some(plan.operation));
            assert_eq!(next.generation(), record.generation() + 1);
            if i < 3 {
                assert_eq!(next.assigned_endpoint(), None);
            } else {
                assert_eq!(next.assigned_endpoint(), Some(plan.target));
            }
            let new = next.encode(&mut grant).unwrap();
            assert_eq!(new.as_slice().len(), [465, 465, 809, 809][i]);
            assert_eq!(new.as_slice()[8], u8::try_from(i + 2).unwrap());
            // Independent field position: header33 + plan prefix224 +
            // cut allocation prefix128, H is network-order u128.
            assert_eq!(&new.as_slice()[385..401], &63u128.to_be_bytes());
            for n in 0..new.as_slice().len() {
                assert!(RelocationRecord::decode(&new.as_slice()[..n], &mut grant).is_err());
            }
            assert_eq!(
                RelocationRecord::decode(new.as_slice(), &mut grant).unwrap(),
                next
            );
            let wire = transition.encode_intent(&mut grant).unwrap();
            assert_eq!(&wire.as_slice()[..8], b"SDBRLI01");
            let alen = u32::from_le_bytes(wire.as_slice()[8..12].try_into().unwrap()) as usize;
            let blen = u32::from_le_bytes(wire.as_slice()[12..16].try_into().unwrap()) as usize;
            assert_eq!(alen, old.as_slice().len());
            assert_eq!(blen, new.as_slice().len());
            assert_eq!(&wire.as_slice()[16..16 + alen], old.as_slice());
            assert_eq!(&wire.as_slice()[16 + alen..], new.as_slice());
            let intent = RecordedIntent::decode(wire.as_slice(), &mut grant).unwrap();
            assert_eq!(intent.expected(), &record);
            assert_eq!(intent.next(), &next);
            assert!(intent.observes_exact_next(&record, &mut grant).is_err());
            intent.observes_exact_next(&next, &mut grant).unwrap();
            assert_eq!(
                transition.compare_current(&record, &mut grant).unwrap(),
                RelocationComparison::Candidate(next)
            );
            assert_eq!(
                transition.compare_current(&next, &mut grant).unwrap(),
                RelocationComparison::AlreadyObserved(next)
            );
            let mut malformed = wire.as_slice().to_vec();
            malformed[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
            assert!(RecordedIntent::decode(&malformed, &mut grant).is_err());
            assert!(RecordedIntent::decode(
                &wire.as_slice()[..wire.as_slice().len() - 1],
                &mut grant
            )
            .is_err());
            malformed = wire.as_slice().to_vec();
            malformed.push(0);
            assert!(RecordedIntent::decode(&malformed, &mut grant).is_err());
            for n in 0..wire.as_slice().len() {
                assert!(RecordedIntent::decode(&wire.as_slice()[..n], &mut grant).is_err());
            }
            if i > 0 {
                // Still a structurally valid next record with foreign original
                // operation digest; the intent pair must reject it.
                malformed = wire.as_slice().to_vec();
                malformed[16 + alen + 33 + 16 + 16] ^= 1;
                assert!(RecordedIntent::decode(&malformed, &mut grant).is_err());
            }
            let mut malformed_record = new.as_slice().to_vec();
            malformed_record[8] = 0xff;
            assert!(RelocationRecord::decode(&malformed_record, &mut grant).is_err());
            malformed_record = new.as_slice().to_vec();
            malformed_record.push(0);
            assert!(RelocationRecord::decode(&malformed_record, &mut grant).is_err());
            wire.release_checked().unwrap();
            new.release_checked().unwrap();
            old.release_checked().unwrap();
            record = next;
        }
        assert!(matches!(
            record.phase(),
            RelocationPhase::TargetAssigned(_, _)
        ));
        grant.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn exact_transfer_shape_and_immediate_lost_reply_comparison() {
        let (mut record, plan) = initial();
        for step_fn in [freeze, exclude, prepare, assign] {
            let step = step_fn(record, plan);
            let RelocationComparison::Candidate(next) = compare(record, record, step).unwrap()
            else {
                panic!("new proposal")
            };
            assert_eq!(next.generation, record.generation + 1);
            assert_eq!(next.store, plan.store);
            assert_eq!(
                compare(next, record, step),
                Ok(RelocationComparison::AlreadyObserved(next))
            );
            // Exact full predecessor CAS comparison, not generation alone.
            let unrelated = RelocationRecord {
                store: Store([100; 16]),
                ..record
            };
            assert_eq!(compare(unrelated, record, step), Err(Refusal::Conflict));
            record = next;
        }
        assert!(matches!(record.phase,RelocationPhase::TargetAssigned(p,_) if p==plan));
        assert_eq!(
            candidate(record, freeze(record, plan)),
            Err(Refusal::Invalid)
        );
        // A prior lost reply after subsequent progress requires authoritative
        // operation-journal resolution, not retrying an old transition.
        let (old, _) = initial();
        assert_eq!(
            compare(record, old, freeze(old, plan)),
            Err(Refusal::Conflict)
        );
    }

    #[test]
    fn wrong_basis_cut_or_phase_never_proposes() {
        let (source, plan) = initial();
        for wrong in [
            RelocationPlan {
                store: Store([90; 16]),
                ..plan
            },
            RelocationPlan {
                operation: Operation([0; 16]),
                ..plan
            },
            RelocationPlan {
                target: Endpoint {
                    root: plan.source.root,
                    ..plan.target
                },
                ..plan
            },
            RelocationPlan {
                target: Endpoint {
                    writer: plan.source.writer,
                    ..plan.target
                },
                ..plan
            },
            RelocationPlan {
                target: Endpoint {
                    provider: [91; 32],
                    ..plan.target
                },
                ..plan
            },
            RelocationPlan {
                source: Endpoint {
                    writer: Writer([92; 16]),
                    ..plan.source
                },
                ..plan
            },
        ] {
            assert_eq!(
                candidate(source, freeze(source, wrong)),
                Err(Refusal::Invalid)
            );
        }
        let RelocationStep::Freeze {
            frozen,
            drain,
            recapture,
            ..
        } = freeze(source, plan)
        else {
            unreachable!()
        };
        assert_eq!(
            candidate(
                source,
                RelocationStep::Freeze {
                    plan,
                    frozen,
                    drain: ResolvedDrain {
                        exact_outcomes: [99; 32],
                        ..drain
                    },
                    recapture
                }
            ),
            Err(Refusal::Invalid)
        );
        assert_eq!(
            candidate(
                source,
                RelocationStep::Freeze {
                    plan,
                    frozen: FrozenAdmission {
                        basis: Basis {
                            predecessor_generation: 20,
                            ..frozen.basis
                        },
                        ..frozen
                    },
                    drain,
                    recapture
                }
            ),
            Err(Refusal::Invalid)
        );
        // Same frontier, different allocation high-water / outcome / tail:
        // recapture mismatch must not silently select the earlier image.
        for cut in [
            Cut {
                allocation_high_water: 64,
                ..plan.cut
            },
            Cut {
                outcomes: [88; 32],
                ..plan.cut
            },
            Cut {
                coverage_ordinal: 20,
                ..plan.cut
            },
            Cut {
                policy_epoch: 10,
                ..plan.cut
            },
            Cut {
                sealed_tail: [89; 32],
                ..plan.cut
            },
        ] {
            assert_eq!(
                candidate(
                    source,
                    RelocationStep::Freeze {
                        plan,
                        frozen,
                        drain,
                        recapture: Recapture { cut, ..recapture }
                    }
                ),
                Err(Refusal::Invalid)
            );
        }
        assert_eq!(
            candidate(source, exclude(source, plan)),
            Err(Refusal::Invalid)
        );
        let malformed = RelocationRecord {
            phase: RelocationPhase::FrozenSource(RelocationPlan {
                store: Store([99; 16]),
                ..plan
            }),
            ..source
        };
        assert_eq!(
            candidate(malformed, exclude(malformed, plan)),
            Err(Refusal::Invalid)
        );
        let frozen_record = candidate(source, freeze(source, plan)).unwrap();
        assert_eq!(
            candidate(frozen_record, prepare(frozen_record, plan)),
            Err(Refusal::Invalid)
        );
        let RelocationStep::Exclude(exclusion) = exclude(frozen_record, plan) else {
            unreachable!()
        };
        assert_eq!(
            candidate(
                frozen_record,
                RelocationStep::Exclude(Exclusion {
                    excluded: plan.target,
                    ..exclusion
                })
            ),
            Err(Refusal::Invalid)
        );
        assert_eq!(
            candidate(
                frozen_record,
                RelocationStep::Exclude(Exclusion {
                    basis: Basis {
                        operation: Operation([98; 16]),
                        ..exclusion.basis
                    },
                    ..exclusion
                })
            ),
            Err(Refusal::Invalid)
        );
        let none = candidate(frozen_record, exclude(frozen_record, plan)).unwrap();
        let RelocationStep::Prepare(prepared) = prepare(none, plan) else {
            unreachable!()
        };
        for layout in [
            Layout {
                parent_digest: [98; 32],
                ..prepared.layout
            },
            Layout {
                active_writer: plan.source.writer,
                ..prepared.layout
            },
            Layout {
                active_ordinal: 1,
                ..prepared.layout
            },
            Layout {
                successor_generation: plan.cut.manifest_generation,
                ..prepared.layout
            },
            Layout {
                source_cut: Cut {
                    frontier: 32,
                    ..plan.cut
                },
                ..prepared.layout
            },
        ] {
            assert_eq!(
                candidate(
                    none,
                    RelocationStep::Prepare(PreparedTarget { layout, ..prepared })
                ),
                Err(Refusal::Invalid)
            );
        }
        let pending = candidate(none, prepare(none, plan)).unwrap();
        let RelocationStep::Assign(assignment) = assign(pending, plan) else {
            unreachable!()
        };
        assert_eq!(
            candidate(
                pending,
                RelocationStep::Assign(Assignment {
                    target: plan.source,
                    ..assignment
                })
            ),
            Err(Refusal::Invalid)
        );
        assert_eq!(
            candidate(
                pending,
                RelocationStep::Assign(Assignment {
                    verified_layout: Layout {
                        successor_digest: [99; 32],
                        ..assignment.verified_layout
                    },
                    ..assignment
                })
            ),
            Err(Refusal::Invalid)
        );
        assert_eq!(
            candidate(
                RelocationRecord {
                    generation: u64::MAX,
                    ..source
                },
                freeze(
                    RelocationRecord {
                        generation: u64::MAX,
                        ..source
                    },
                    plan
                )
            ),
            Err(Refusal::Overflow)
        );
        let exhausted_plan = RelocationPlan {
            cut: Cut {
                manifest_generation: u64::MAX,
                ..plan.cut
            },
            ..plan
        };
        let exhausted = RelocationRecord {
            phase: RelocationPhase::NoWriter(exhausted_plan),
            ..none
        };
        assert_eq!(
            candidate(
                exhausted,
                RelocationStep::Prepare(PreparedTarget {
                    basis: basis(exhausted, exhausted_plan),
                    target: plan.target,
                    layout: prepared.layout
                })
            ),
            Err(Refusal::Overflow)
        );
    }
}
