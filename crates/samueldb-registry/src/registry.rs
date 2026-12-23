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
}
struct LeaseRecord<'a> {
    id: u64,
    key: BindingKey,
    phase: LeaseState,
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

    pub(crate) fn adopt_pending<P>(
        &self,
        token: &mut QualifiedPort<'_, 'a, P>,
        view: &RegistryView<'_, 'a>,
    ) -> Result<()> {
        self.matching_view(view, token.key)?;
        let mut s = self.lock()?;
        if self.matching_record(&s, token)?.phase != LeaseState::Pending
            || s.active != Some(token.key)
        {
            return Err(refusal(ErrorCode::Unavailable));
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
        self.matching_record(&s, token)?;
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
        // Adopted generation remains pinned to this exact adapter after retirement.
        Ok(())
    }

    pub(crate) fn release<P>(
        &self,
        token: &mut QualifiedPort<'_, 'a, P>,
    ) -> Result<ReleasedLease<'a>> {
        let record = {
            let mut s = self.lock()?;
            let phase = self.matching_record(&s, token)?.phase;
            let (pending, adopted) = match phase {
                LeaseState::Pending => {
                    (s.pending.checked_sub(1).ok_or_else(unavailable)?, s.adopted)
                }
                LeaseState::Adopted => {
                    (s.pending, s.adopted.checked_sub(1).ok_or_else(unavailable)?)
                }
            };
            let record = s
                .book
                .as_mut_slice()
                .get_mut(token.slot)
                .and_then(Option::take)
                .ok_or_else(unavailable)?;
            s.pending = pending;
            s.adopted = adopted;
            record
        };
        token.released = true;
        // Move exact original ticket outside gate. Only its owner can settle it;
        // no successful accounting release is inferred from removal of record.
        Ok(ReleasedLease {
            grant: record.grant,
        })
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
                .with(Dimension::WorkUnits, 1_000_000),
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
