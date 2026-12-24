//! # Ownership
//! Non-copyable borrowed ledger reservations and charged vector backing.
//! # Invariants
//! Parent-to-child split transfers existing charge. Work remains consumed.
//! Reserve before allocation, verify actual capacity, drop backing before refund.
//! # Does not own
//! Storage root install, external resource custody or a final clock adapter.
//! # Safety
//! No mutable Vec exposure, no infallible charge-bearing clone.

use crate::{checked_host_len, exhausted, overflow, Dimension, Quantities, ResourceLedger};
use core::mem::size_of;
use samueldb_error::Result;

/// A grant is a non-copyable capability, not an ordinary descriptor.
/// ```compile_fail
/// use samueldb_resource::{ResourceLedger, Quantities, Estimate};
/// let ledger = ResourceLedger::new(Quantities::ZERO);
/// let grant = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
/// let duplicate = grant.clone();
/// ```
pub struct RequestGrant<'a> {
    ledger: &'a ResourceLedger,
    id: u64,
    held: Quantities,
    release_on_drop: bool,
    attempt_root: Option<u64>,
}

impl<'a> RequestGrant<'a> {
    pub(crate) const fn new(ledger: &'a ResourceLedger, id: u64, held: Quantities) -> Self {
        Self {
            ledger,
            id,
            held,
            release_on_drop: true,
            attempt_root: None,
        }
    }
    pub const fn held(&self) -> Quantities {
        self.held
    }

    /// Reject a raw input extent beyond this already admitted input envelope,
    /// before inspecting its contents. This does not mint an operation permit.
    pub fn check_input_bytes(&self, length: u64) -> Result<()> {
        if length > self.held.get(Dimension::InputBytes) {
            return Err(exhausted());
        }
        Ok(())
    }

    pub fn split(&mut self, bound: Quantities) -> Result<RequestGrant<'a>> {
        let remaining = self.held.checked_sub(bound)?;
        let id = self.ledger.next_split_id()?;
        self.held = remaining;
        let mut child = Self::new(self.ledger, id, bound);
        child.attempt_root = self.attempt_root;
        Ok(child)
    }

    /// Transfer the specified bound to a fresh, non-reusable attempt root.
    /// Existing attempt grants cannot be re-rooted or relabelled. The marker
    /// authenticates lineage only, not a result, authorization or a release.
    pub fn split_attempt(
        &mut self,
        bound: Quantities,
    ) -> Result<(RequestGrant<'a>, AttemptLineage<'a>)> {
        if self.attempt_root.is_some() {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        let mut child = self.split(bound)?;
        child.attempt_root = Some(child.id);
        let marker = AttemptLineage {
            ledger: child.ledger,
            root: child.id,
        };
        Ok((child, marker))
    }

    pub fn consume_work(&mut self, amount: u64) -> Result<()> {
        let next = self
            .held
            .checked_sub(Quantities::ZERO.with(Dimension::WorkUnits, amount))?;
        self.ledger.consume_work(amount)?;
        self.held = next;
        Ok(())
    }

    /// Explicit settlement of an owned, already-drained reservation. A failed
    /// accounting observation retains the charge and never attests cleanup.
    pub fn release_checked(mut self) -> Result<()> {
        if !self.release_on_drop {
            return Err(crate::unavailable());
        }
        let result = self.ledger.release_checked(self.id, self.held);
        self.release_on_drop = false;
        result
    }

    /// The holder cannot prove destruction of the original dependency. Fence
    /// this ledger and retain the exact logical charge rather than refunding it.
    /// This is terminal for the local ledger, not a success or retry capability.
    pub fn retain_unresolved(&mut self) {
        self.ledger.fence_unresolved();
        self.release_on_drop = false;
    }

    /// Split the exact checked memory and retained-capacity bounds from this
    /// already admitted grant. No other ledger or quota is created.
    pub fn try_retained_vector<T>(&mut self, length: u64) -> Result<ChargedBuffer<'a, Vec<T>>> {
        let element = u64::try_from(size_of::<T>()).map_err(|_| exhausted())?;
        if element == 0 {
            return Err(exhausted());
        }
        let bytes = length.checked_mul(element).ok_or_else(overflow)?;
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, bytes);
        // try_vector validates actual capacity against the exact memory bound,
        // which is equal to this retained bound.
        self.split(bound)?.try_vector(length)
    }

    /// Reserve exact retained row slots and their outer vector memory together.
    /// Nested row/value tickets remain with their original owners.
    pub fn try_retained_rows<T>(&mut self, length: u64) -> Result<ChargedBuffer<'a, Vec<T>>> {
        let element = u64::try_from(size_of::<T>()).map_err(|_| exhausted())?;
        if element == 0 {
            return Err(exhausted());
        }
        let bytes = length.checked_mul(element).ok_or_else(overflow)?;
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, bytes)
            .with(Dimension::BufferedRows, length);
        self.split(bound)?.try_vector(length)
    }

    /// Checked native vector allocation. The grant is moved to the result, never
    /// cloned. On failure backing is destroyed before the grant is refunded.
    pub fn try_vector<T>(mut self, length: u64) -> Result<ChargedBuffer<'a, Vec<T>>> {
        self.ledger.allocation_allowed()?;
        let element = u64::try_from(size_of::<T>()).map_err(|_| exhausted())?;
        if element == 0 {
            return Err(exhausted());
        }
        let bytes = length.checked_mul(element).ok_or_else(overflow)?;
        let admitted = self.held.get(Dimension::MemoryBytes);
        if bytes > admitted {
            return Err(exhausted());
        }
        let length = checked_host_len(length)?;
        let mut backing = Vec::new();
        backing.try_reserve_exact(length).map_err(|_| exhausted())?;
        let actual = u64::try_from(backing.capacity())
            .map_err(|_| exhausted())?
            .checked_mul(element)
            .ok_or_else(overflow)?;
        if actual > admitted {
            // Preserve original hold and separately record observed private excess.
            // If accounting cannot record it, fence and retain the logical charge.
            let observed = self.ledger.record_excess(self.id, admitted, actual);
            drop(backing);
            if observed.is_err() {
                self.release_on_drop = false;
                return Err(crate::unavailable());
            }
            return Err(exhausted());
        }
        Ok(ChargedBuffer {
            backing,
            ticket: RetainedTicket { grant: self },
            actual_bytes: actual,
        })
    }
}

impl Drop for RequestGrant<'_> {
    fn drop(&mut self) {
        if self.release_on_drop {
            let _ = self.ledger.release_checked(self.id, self.held);
        }
    }
}

/// Opaque comparison value for the exact charge lineage of one admitted attempt.
/// Independently admitted grants on even the same ledger cannot match it.
/// Matching is a read-only pointer/id comparison; it never locks the ledger.
#[derive(Clone, Copy)]
pub struct AttemptLineage<'a> {
    ledger: &'a ResourceLedger,
    root: u64,
}
impl<'a> AttemptLineage<'a> {
    pub fn matches_grant(self, grant: &RequestGrant<'a>) -> bool {
        core::ptr::eq(self.ledger, grant.ledger) && grant.attempt_root == Some(self.root)
    }

    /// Exact original attempt-root grant identity, not any descendant.
    /// This does not attest that separately retained descendants have drained.
    pub fn matches_root_grant(self, grant: &RequestGrant<'a>) -> bool {
        self.matches_grant(grant) && grant.id == self.root
    }

    pub fn matches_buffer<T>(self, buffer: &ChargedBuffer<'a, T>) -> bool {
        self.matches_grant(&buffer.ticket.grant)
    }
}

/// Inert identity of one particular retained backing's unique ticket.
/// This observation cannot release, move, replenish or manufacture a ticket.
/// Distinguishes siblings within the same admitted attempt lineage.
#[derive(Clone, Copy)]
pub struct BufferCustody<'a> {
    ledger: &'a ResourceLedger,
    reservation: u64,
}
impl<'a> BufferCustody<'a> {
    pub fn matches<T>(self, buffer: &ChargedBuffer<'a, T>) -> bool {
        let grant = &buffer.ticket.grant;
        core::ptr::eq(self.ledger, grant.ledger) && self.reservation == grant.id
    }
}

/// Exact reservation kept by a backing owner. Only the resource custody path
/// can create it. It has no public release method and cannot be copied.
pub struct RetainedTicket<'a> {
    grant: RequestGrant<'a>,
}

impl RetainedTicket<'_> {
    pub const fn held(&self) -> Quantities {
        self.grant.held()
    }
}

/// The backing is declared before the ticket to dispose backing before refund.
pub struct ChargedBuffer<'a, T> {
    backing: T,
    ticket: RetainedTicket<'a>,
    actual_bytes: u64,
}

impl<'a, T> ChargedBuffer<'a, T> {
    /// Observe exact original ticket identity without duplicating custody.
    pub fn custody(&self) -> BufferCustody<'a> {
        let grant = &self.ticket.grant;
        BufferCustody {
            ledger: grant.ledger,
            reservation: grant.id,
        }
    }
}

impl<'a, T> ChargedBuffer<'a, Vec<T>> {
    /// Preserve the outer logical ownership charge when loss of its original
    /// owner prevents proving release. Nested owner records must be fenced too.
    pub fn retain_unresolved(&mut self) {
        self.ticket.grant.retain_unresolved();
    }
    /// Explicitly settle this envelope after all nested owner records have
    /// been moved out and independently drained. This reports only the outer
    /// buffer's actual accounting result; it cannot attest a nested owner.
    pub fn release_checked(self) -> Result<()> {
        let Self {
            backing,
            ticket,
            actual_bytes: _,
        } = self;
        drop(backing);
        ticket.grant.release_checked()
    }

    pub fn as_slice(&self) -> &[T] {
        self.backing.as_slice()
    }
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self.backing.as_mut_slice()
    }
    pub fn capacity(&self) -> usize {
        self.backing.capacity()
    }
    pub const fn actual_bytes(&self) -> u64 {
        self.actual_bytes
    }
    pub const fn held(&self) -> Quantities {
        self.ticket.held()
    }
    /// Return the exact record on capacity refusal, so its owner can dispose it
    /// outside its gate. Nested values retain their own charges; this envelope
    /// accounts only for its outer initialized vector backing and ticket.
    pub fn try_push_owned(&mut self, value: T) -> core::result::Result<(), T> {
        if self.backing.len() == self.backing.capacity() {
            return Err(value);
        }
        self.backing.push(value);
        Ok(())
    }

    /// Move all initialized records into already charged private destination
    /// backing. On any refusal both vectors retain their exact original values.
    /// No allocation, destructor or callback occurs during the proven move.
    pub fn move_all_into(
        &mut self,
        destination: &mut Self,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.same_ledger(grant) || !destination.same_ledger(grant) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        let remaining = destination
            .backing
            .capacity()
            .checked_sub(destination.backing.len())
            .ok_or_else(overflow)?;
        if self.backing.len() > remaining {
            return Err(exhausted());
        }
        let work = u64::try_from(self.backing.len()).map_err(|_| overflow())?;
        grant.consume_work(work)?;
        // Vec::append has sufficient actual capacity, checked above, so it
        // transfers initialized records without requesting allocator growth.
        destination.backing.append(&mut self.backing);
        Ok(())
    }
    /// Move an existing record out without running its destructor in this gate.
    pub fn swap_remove_owned(&mut self, index: usize) -> Option<T> {
        if index >= self.backing.len() {
            None
        } else {
            Some(self.backing.swap_remove(index))
        }
    }

    /// Same original resource ledger, by private live reference identity.
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        core::ptr::eq(self.ticket.grant.ledger, grant.ledger)
    }
}

impl<T: Copy> ChargedBuffer<'_, Vec<T>> {
    /// Shrink the logical initialized span without changing the owned capacity or charge.
    pub fn truncate(&mut self, length: usize) {
        self.backing.truncate(length);
    }

    pub fn try_push(&mut self, value: T) -> Result<()> {
        if self.backing.len() == self.backing.capacity() {
            return Err(exhausted());
        }
        self.backing.push(value);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Estimate;
    #[test]
    fn move_all_preflight_preserves_both_buffers_on_refusal() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 64)
            .with(Dimension::RetainedBytes, 64)
            .with(Dimension::WorkUnits, 10);
        let owner = ResourceLedger::new(bounds);
        let foreign_owner = ResourceLedger::new(bounds);
        let mut g = owner.admit(Estimate::known(bounds)).unwrap();
        let mut old = g.try_retained_vector::<u32>(2).unwrap();
        old.try_push(7).unwrap();
        old.try_push(9).unwrap();
        let mut small = g.try_retained_vector::<u32>(2).unwrap();
        small.try_push(11).unwrap();
        assert!(old.move_all_into(&mut small, &mut g).is_err());
        assert_eq!(old.as_slice(), &[7, 9]);
        assert_eq!(small.as_slice(), &[11]);
        let mut big = g.try_retained_vector::<u32>(3).unwrap();
        big.try_push(11).unwrap();
        let mut foreign = foreign_owner.admit(Estimate::known(bounds)).unwrap();
        assert!(old.move_all_into(&mut big, &mut foreign).is_err());
        assert_eq!(old.as_slice(), &[7, 9]);
        assert_eq!(big.as_slice(), &[11]);
        let mut no_work = owner.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert!(old.move_all_into(&mut big, &mut no_work).is_err());
        assert_eq!(old.as_slice(), &[7, 9]);
        assert_eq!(big.as_slice(), &[11]);
        old.move_all_into(&mut big, &mut g).unwrap();
        assert!(old.as_slice().is_empty());
        assert_eq!(big.as_slice(), &[11, 7, 9]);
    }
    #[test]
    fn owned_record_moves_without_drop_on_capacity_refusal() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        struct Record<'a>(&'a AtomicUsize);
        impl Drop for Record<'_> {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let drops = AtomicUsize::new(0);
        let bytes = core::mem::size_of::<Record<'_>>() as u64;
        let q = Quantities::ZERO.with(Dimension::MemoryBytes, bytes);
        let ledger = ResourceLedger::new(q);
        let mut b = ledger
            .admit(Estimate::known(q))
            .unwrap()
            .try_vector::<Record<'_>>(1)
            .unwrap();
        assert!(b.try_push_owned(Record(&drops)).is_ok());
        let rejected = match b.try_push_owned(Record(&drops)) {
            Err(r) => r,
            Ok(()) => panic!("capacity grew"),
        };
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        let first = b.swap_remove_owned(0).unwrap();
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        assert_eq!(ledger.snapshot().unwrap().held(), q);
        drop(rejected);
        drop(first);
        assert_eq!(drops.load(Ordering::SeqCst), 2);
        drop(b);
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn explicit_settlement_and_unresolved_fence_are_distinct() {
        let q = Quantities::ZERO.with(Dimension::MemoryBytes, 16);
        let ledger = ResourceLedger::new(q);
        let g = ledger.admit(Estimate::known(q)).unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        g.retain_unresolved();
        assert!(g.release_checked().is_err());
        assert!(ledger.admit(Estimate::known(Quantities::ZERO)).is_err());
    }
    #[test]
    fn capacity_refusal_and_refund() {
        let amount = Quantities::ZERO.with(Dimension::MemoryBytes, 16);
        let owner = ResourceLedger::new(amount);
        assert!(owner
            .admit(Estimate::known(amount))
            .unwrap()
            .try_vector::<u32>(5)
            .is_err());
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        let mut b = owner
            .admit(Estimate::known(amount))
            .unwrap()
            .try_vector::<u32>(4)
            .unwrap();
        assert_eq!(b.actual_bytes(), 16);
        for i in 0..4 {
            b.try_push(i).unwrap();
        }
        assert!(b.try_push(4).is_err());
        assert_eq!(b.as_slice(), &[0, 1, 2, 3]);
        assert_eq!(owner.snapshot().unwrap().held(), amount);
        drop(b);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn raw_input_extent_refuses_before_inspection() {
        let q = Quantities::ZERO.with(Dimension::InputBytes, 3);
        let owner = ResourceLedger::new(q);
        let g = owner.admit(Estimate::known(q)).unwrap();
        assert!(g.check_input_bytes(3).is_ok());
        assert!(g.check_input_bytes(4).is_err());
        assert_eq!(g.held(), q);
        assert_eq!(owner.snapshot().unwrap().held(), q);
    }

    #[test]
    fn explicit_outer_buffer_settlement_releases_exact_charge() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let b = g.try_retained_vector::<u32>(2).unwrap();
        b.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn row_vector_charges_row_slots_and_exact_retained_backing() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8)
            .with(Dimension::BufferedRows, 2);
        let owner = ResourceLedger::new(q);
        let mut insufficient = owner
            .admit(Estimate::known(q.with(Dimension::BufferedRows, 1)))
            .unwrap();
        assert!(insufficient.try_retained_rows::<u32>(2).is_err());
        assert_eq!(insufficient.held().get(Dimension::BufferedRows), 1);
        drop(insufficient);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let b = grant.try_retained_rows::<u32>(2).unwrap();
        assert_eq!(b.held(), q);
        assert_eq!(grant.held(), Quantities::ZERO);
        drop(grant);
        assert_eq!(owner.snapshot().unwrap().held(), q);
        drop(b);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn retained_vector_checks_both_dimensions_and_preserves_exact_custody() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 16)
            .with(Dimension::RetainedBytes, 16);
        let owner = ResourceLedger::new(q);
        let mut insufficient = owner
            .admit(Estimate::known(q.with(Dimension::RetainedBytes, 15)))
            .unwrap();
        assert!(insufficient.try_retained_vector::<u32>(4).is_err());
        assert_eq!(insufficient.held(), q.with(Dimension::RetainedBytes, 15));
        drop(insufficient);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let mut b = grant.try_retained_vector::<u32>(4).unwrap();
        assert_eq!(grant.held(), Quantities::ZERO);
        assert_eq!(b.held(), q);
        b.try_push(7).unwrap();
        drop(grant);
        assert_eq!(owner.snapshot().unwrap().held(), q);
        drop(b);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn truncate_preserves_exact_backing_charge() {
        let q = Quantities::ZERO.with(Dimension::MemoryBytes, 16);
        let owner = ResourceLedger::new(q);
        let mut b = owner
            .admit(Estimate::known(q))
            .unwrap()
            .try_vector::<u32>(4)
            .unwrap();
        for i in 0..4 {
            b.try_push(i).unwrap();
        }
        b.truncate(2);
        assert_eq!(b.as_slice(), &[0, 1]);
        assert_eq!(b.capacity(), 4);
        assert_eq!(b.actual_bytes(), 16);
        assert_eq!(owner.snapshot().unwrap().held(), q);
        drop(b);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn private_excess_fixture_settles_original_only() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10)
            .with(Dimension::WorkUnits, 4);
        let mut owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        g.consume_work(2).unwrap();
        owner.record_excess(g.id, 10, 13).unwrap();
        assert_eq!(
            owner.snapshot().unwrap().held().get(Dimension::MemoryBytes),
            10
        );
        assert!(owner.admit(Estimate::known(Quantities::ZERO)).is_err());
        // Synthetic observation is disposed here; real try_vector frees backing first.
        drop(g);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(
            owner
                .snapshot()
                .unwrap()
                .consumed()
                .get(Dimension::WorkUnits),
            2
        );
        let evidence = owner.take_private_excess().unwrap().unwrap();
        assert_eq!(evidence.admitted_bytes(), 10);
        assert_eq!(evidence.measured_bytes(), 13);
        assert!(evidence.disposed());
        assert!(owner.take_private_excess().unwrap().is_none());
    }

    #[test]
    fn split_has_distinct_owner_identity_and_no_extra_charge() {
        let q = Quantities::ZERO.with(Dimension::MemoryBytes, 4);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let child = g.split(q).unwrap();
        assert_ne!(g.id, child.id);
        assert_eq!(owner.snapshot().unwrap().held(), q);
        drop(g);
        assert_eq!(owner.snapshot().unwrap().held(), q);
        drop(child);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn retained_child_outlives_parent_and_one_byte_over_capacity_refuses() {
        use samueldb_error::ErrorCode;

        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 16)
            .with(Dimension::RetainedBytes, 16)
            .with(Dimension::WorkUnits, 4);
        let ledger = ResourceLedger::new(bound);
        let mut parent = ledger.admit(Estimate::known(bound)).unwrap();
        parent.consume_work(2).unwrap();
        let mut child = parent.try_retained_vector::<u8>(9).unwrap();
        for value in 0..9u8 {
            child.try_push(value).unwrap();
        }
        parent.release_checked().unwrap();
        let before = ledger.snapshot().unwrap();
        let held = Quantities::ZERO
            .with(Dimension::MemoryBytes, 9)
            .with(Dimension::RetainedBytes, 9);
        assert_eq!(before.held(), held);
        assert_eq!(before.consumed().get(Dimension::WorkUnits), 2);

        let too_large = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8);
        assert!(matches!(
            ledger.admit(Estimate::known(too_large)),
            Err(e) if e.code() == ErrorCode::ResourceExhausted
        ));
        // Refused new admission changes neither old bytes nor ledger custody.
        assert_eq!(ledger.snapshot().unwrap(), before);
        assert_eq!(child.as_slice(), &[0, 1, 2, 3, 4, 5, 6, 7, 8]);

        let exact_remaining = too_large
            .with(Dimension::MemoryBytes, 7)
            .with(Dimension::RetainedBytes, 7);
        let second = ledger.admit(Estimate::known(exact_remaining)).unwrap();
        assert_eq!(
            ledger
                .snapshot()
                .unwrap()
                .held()
                .get(Dimension::MemoryBytes),
            16
        );
        second.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap(), before);

        child.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(ledger.snapshot().unwrap().consumed(), before.consumed());
        let all_bytes = bound.with(Dimension::WorkUnits, 2);
        ledger
            .admit(Estimate::known(all_bytes))
            .unwrap()
            .release_checked()
            .unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(test)]
mod attempt_tests {
    use super::*;
    use crate::Estimate;

    #[test]
    fn original_attempt_root_is_not_a_descendant() {
        let bound = Quantities::ZERO.with(Dimension::RetainedBytes, 16);
        let ledger = ResourceLedger::new(bound);
        let mut parent = ledger.admit(Estimate::known(bound)).unwrap();
        let (mut root, lineage) = parent.split_attempt(bound).unwrap();
        let descendant = root.split(Quantities::ZERO).unwrap();
        assert!(lineage.matches_grant(&descendant));
        assert!(!lineage.matches_root_grant(&descendant));
        assert!(lineage.matches_root_grant(&root));
        assert!(!lineage.matches_root_grant(&parent));
        descendant.release_checked().unwrap();
        root.release_checked().unwrap();
        parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn unique_attempt_lineage_survives_descendants_but_not_siblings() {
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 128)
            .with(Dimension::RetainedBytes, 128);
        let ledger = ResourceLedger::new(bound);
        let foreign = ResourceLedger::new(bound);
        let mut grant = ledger.admit(Estimate::known(bound)).unwrap();
        let mut foreign_grant = foreign.admit(Estimate::known(bound)).unwrap();
        let half = Quantities::ZERO
            .with(Dimension::MemoryBytes, 64)
            .with(Dimension::RetainedBytes, 64);
        let (mut first, marker) = grant.split_attempt(half).unwrap();
        let (second, other_marker) = grant.split_attempt(half).unwrap();
        let (foreign_child, _) = foreign_grant.split_attempt(half).unwrap();
        assert!(marker.matches_grant(&first));
        assert!(!marker.matches_grant(&grant));
        assert!(!marker.matches_grant(&second));
        assert!(!marker.matches_grant(&foreign_child));
        assert!(!other_marker.matches_grant(&first));
        assert!(first.split_attempt(Quantities::ZERO).is_err());
        let vector = first.try_retained_vector::<u64>(2).unwrap();
        let sibling = first.try_retained_vector::<u64>(2).unwrap();
        assert!(marker.matches_buffer(&sibling));
        assert!(vector.custody().matches(&vector));
        assert!(!vector.custody().matches(&sibling));
        assert!(marker.matches_buffer(&vector));
        assert!(!other_marker.matches_buffer(&vector));
        drop((first, second, vector, sibling, grant));
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

/// Before possible standalone reservation submission, hold both complete
/// independent owner-estimated obligations. This is not an operation permit.
#[cfg(feature = "d1c-id1")]
pub struct PreparedDurableReservation<'a> {
    transient: RequestGrant<'a>,
    retained: RequestGrant<'a>,
}

/// Prospective evidence custody after possible submission. Dropping without
/// explicit owner-confirmed retirement retains the obligation and fences this
/// Resource ledger; no automatic pruning, spill, or ID-reuse inference.
#[cfg(feature = "d1c-id1")]
pub struct DurableEvidenceHold<'a> {
    grant: Option<RequestGrant<'a>>,
}

#[cfg(feature = "d1c-id1")]
impl<'a> PreparedDurableReservation<'a> {
    pub(crate) fn new(transient: RequestGrant<'a>, retained: RequestGrant<'a>) -> Self {
        Self {
            transient,
            retained,
        }
    }
    pub fn transient_mut(&mut self) -> &mut RequestGrant<'a> {
        &mut self.transient
    }
    pub fn retained(&self) -> Quantities {
        self.retained.held()
    }

    /// Only the owner can establish that no provider submission has occurred.
    /// This API must only be used while the candidate remains unsubmitted.
    pub fn cancel_before_submission(self) -> Result<()> {
        let Self {
            transient,
            retained,
        } = self;
        transient.release_checked().and(retained.release_checked())
    }

    /// Must precede any possible provider submission, including one that
    /// subsequently returns an ambiguous response. Evidence is thereafter
    /// independently held until its verified store lifetime retirement.
    pub fn begin_submission(self) -> (RequestGrant<'a>, DurableEvidenceHold<'a>) {
        (
            self.transient,
            DurableEvidenceHold {
                grant: Some(self.retained),
            },
        )
    }
}

#[cfg(feature = "d1c-id1")]
impl DurableEvidenceHold<'_> {
    pub fn held(&self) -> Quantities {
        self.grant
            .as_ref()
            .map_or(Quantities::ZERO, RequestGrant::held)
    }

    /// An actual retirement observation belongs to Storage, never Resource.
    /// False/unknown refuses and retains custody; true only releases the
    /// exact hold. This cannot revoke an allocation burn or terminal fact.
    pub fn retire_after_owner_confirmed_store_close(
        mut self,
        confirmed_drained: bool,
    ) -> Result<()> {
        if !confirmed_drained {
            return Err(crate::unavailable());
        }
        self.grant
            .take()
            .ok_or_else(crate::unavailable)?
            .release_checked()
    }
}

#[cfg(feature = "d1c-id1")]
impl Drop for DurableEvidenceHold<'_> {
    fn drop(&mut self) {
        if let Some(grant) = self.grant.as_mut() {
            grant.retain_unresolved();
        }
    }
}

// Selected diagnostic only. Exact Resource obligation settlement does not
// attest OS descriptor closure, physical source drain, or production authority.
#[cfg(feature = "historical-diagnostic-drain-fixture")]
#[must_use]
pub struct DiagnosticDrainCharge<'a> {
    grant: Option<RequestGrant<'a>>,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub struct DiagnosticDrainExpectation<'a> {
    ledger: &'a ResourceLedger,
    id: u64,
}
/// Move-only exact accounting result, not a provider drain proof.
/// ```compile_fail
/// fn forge<'a>() -> samueldb_resource::DiagnosticDrainSettled<'a> {
///     samueldb_resource::DiagnosticDrainSettled { ledger: todo!(), id: 1 }
/// }
/// ```
#[cfg(feature = "historical-diagnostic-drain-fixture")]
#[must_use]
pub struct DiagnosticDrainSettled<'a> {
    ledger: &'a ResourceLedger,
    id: u64,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'a> RequestGrant<'a> {
    /// Split one actual retained diagnostic accounting obligation from the
    /// original attempt lineage. No physical or source ownership is minted.
    pub fn diagnostic_drain_charge(
        &mut self,
    ) -> Result<(DiagnosticDrainCharge<'a>, DiagnosticDrainExpectation<'a>)> {
        if self.attempt_root.is_none() {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        let retained = u64::try_from(core::mem::size_of::<DiagnosticDrainCharge<'a>>())
            .map_err(|_| overflow())?;
        let grant = self.split(Quantities::ZERO.with(Dimension::RetainedBytes, retained))?;
        let expectation = DiagnosticDrainExpectation {
            ledger: grant.ledger,
            id: grant.id,
        };
        Ok((DiagnosticDrainCharge { grant: Some(grant) }, expectation))
    }
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'a> DiagnosticDrainCharge<'a> {
    /// Same exact original attempt lineage, not a charge-completion proof.
    pub fn matches_attempt(&self, grant: &RequestGrant<'a>) -> bool {
        self.grant.as_ref().is_some_and(|owner| {
            core::ptr::eq(owner.ledger, grant.ledger)
                && owner.attempt_root.is_some()
                && owner.attempt_root == grant.attempt_root
        })
    }

    /// Trusted fixture owner calls only after its own checked local cleanup.
    /// This observes Resource accounting only, even if invoked directly by
    /// an untrusted caller. It cannot attest physical provider drain.
    pub fn finish_local(mut self) -> Result<DiagnosticDrainSettled<'a>> {
        let mut grant = self.grant.take().ok_or_else(crate::unavailable)?;
        if grant.consume_work(0).is_err() {
            grant.retain_unresolved();
            return Err(crate::unavailable());
        }
        let result = DiagnosticDrainSettled {
            ledger: grant.ledger,
            id: grant.id,
        };
        grant.release_checked()?;
        Ok(result)
    }
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl Drop for DiagnosticDrainCharge<'_> {
    fn drop(&mut self) {
        if let Some(grant) = &mut self.grant {
            grant.retain_unresolved();
        }
    }
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'a> DiagnosticDrainExpectation<'a> {
    /// Exact still-owned accounting obligation, not merely the same attempt.
    /// Does not attest physical retention, source validity or release.
    pub fn matches_charge(&self, charge: &DiagnosticDrainCharge<'a>) -> bool {
        charge
            .grant
            .as_ref()
            .is_some_and(|g| core::ptr::eq(self.ledger, g.ledger) && self.id == g.id)
    }

    pub fn matches(&self, settled: &DiagnosticDrainSettled<'a>) -> bool {
        core::ptr::eq(self.ledger, settled.ledger) && self.id == settled.id
    }
}

#[cfg(all(test, feature = "historical-diagnostic-drain-fixture"))]
mod diagnostic_drain_tests {
    use super::*;
    use crate::Estimate;
    #[test]
    fn exact_charge_settlement_is_not_sibling_or_prior_marker() {
        let bound = Quantities::ZERO.with(Dimension::RetainedBytes, 4096);
        let ledger = ResourceLedger::new(bound);
        let foreign = ResourceLedger::new(bound);
        let mut parent = ledger.admit(Estimate::known(bound)).unwrap();
        let mut other_parent = foreign.admit(Estimate::known(bound)).unwrap();
        assert!(parent.diagnostic_drain_charge().is_err());
        let (mut root, _) = parent.split_attempt(bound).unwrap();
        let (mut other_root, _) = other_parent.split_attempt(bound).unwrap();
        let (prior, prior_expected) = root.diagnostic_drain_charge().unwrap();
        let prior_marker = prior.finish_local().unwrap();
        assert!(prior_expected.matches(&prior_marker));
        let (charge, expected) = root.diagnostic_drain_charge().unwrap();
        let (sibling, sibling_expected) = root.diagnostic_drain_charge().unwrap();
        let (foreign_charge, foreign_expected) = other_root.diagnostic_drain_charge().unwrap();
        assert!(charge.matches_attempt(&root));
        assert!(!charge.matches_attempt(&other_root));
        assert!(expected.matches_charge(&charge));
        assert!(!expected.matches_charge(&sibling));
        assert!(!expected.matches_charge(&foreign_charge));
        let sibling_marker = sibling.finish_local().unwrap();
        let foreign_marker = foreign_charge.finish_local().unwrap();
        assert!(!expected.matches(&prior_marker));
        assert!(!expected.matches(&sibling_marker));
        assert!(!expected.matches(&foreign_marker));
        assert!(sibling_expected.matches(&sibling_marker));
        assert!(foreign_expected.matches(&foreign_marker));
        assert!(expected.matches(&charge.finish_local().unwrap()));
        root.release_checked().unwrap();
        other_root.release_checked().unwrap();
        parent.release_checked().unwrap();
        other_parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn lost_diagnostic_charge_fences_without_settlement() {
        let bound = Quantities::ZERO.with(Dimension::RetainedBytes, 4096);
        let ledger = ResourceLedger::new(bound);
        let mut parent = ledger.admit(Estimate::known(bound)).unwrap();
        let (mut root, _) = parent.split_attempt(bound).unwrap();
        let (charge, _) = root.diagnostic_drain_charge().unwrap();
        drop(charge);
        assert!(ledger.snapshot().is_err());
        assert!(root.diagnostic_drain_charge().is_err());
        root.retain_unresolved();
    }
}

/// Exact original Resource reservation identity plus observed held quantities.
/// This comparison label has no settlement or owner-admission capability.
#[cfg(feature = "private-disposal-fixture")]
#[derive(Clone, Copy)]
pub struct PrivateDisposalIdentity<'a> {
    ledger: &'a ResourceLedger,
    id: u64,
    attempt_root: Option<u64>,
    held: Quantities,
}
#[cfg(feature = "private-disposal-fixture")]
impl PartialEq for PrivateDisposalIdentity<'_> {
    fn eq(&self, other: &Self) -> bool {
        core::ptr::eq(self.ledger, other.ledger)
            && self.id == other.id
            && self.attempt_root == other.attempt_root
            && self.held == other.held
    }
}
#[cfg(feature = "private-disposal-fixture")]
impl Eq for PrivateDisposalIdentity<'_> {}

/// Exact original and precharged unique escrow marker, retained outside
/// the owner gate. This comparison token is not an accounting result.
#[cfg(feature = "private-disposal-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PrivateDisposalExpectation<'a> {
    original: PrivateDisposalIdentity<'a>,
    marker: u64,
}

/// Move-only checked Resource result. Does not attest provider drain,
/// private operation terminal, owner identity, or successor admission.
/// ```compile_fail
/// fn forge<'a>() -> samueldb_resource::PrivateDisposalReceipt<'a> {
///     samueldb_resource::PrivateDisposalReceipt { expectation: todo!() }
/// }
/// ```
#[cfg(feature = "private-disposal-fixture")]
#[must_use]
pub struct PrivateDisposalReceipt<'a> {
    expectation: PrivateDisposalExpectation<'a>,
}

/// Selected disposal escrow. Precharge before any owner gate selection,
/// bind the exact moved original once outside the gate, and settle only
/// after its actual owner proves all dependent work physically drained.
/// No public release/refund path from a bound or unresolved escrow.
#[cfg(feature = "private-disposal-fixture")]
#[must_use]
pub struct PrivateDisposalEscrow<'a> {
    expectation: PrivateDisposalExpectation<'a>,
    marker: Option<RequestGrant<'a>>,
    original: Option<RequestGrant<'a>>,
}
#[cfg(feature = "private-disposal-fixture")]
impl<'a> RequestGrant<'a> {
    /// Lock-free read-only identity observation; never another reservation.
    pub fn private_disposal_identity(&self) -> PrivateDisposalIdentity<'a> {
        PrivateDisposalIdentity {
            ledger: self.ledger,
            id: self.id,
            attempt_root: self.attempt_root,
            held: self.held,
        }
    }
}
#[cfg(feature = "private-disposal-fixture")]
impl<'a> PrivateDisposalIdentity<'a> {
    pub fn matches_grant(self, g: &RequestGrant<'a>) -> bool {
        g.release_on_drop && self == g.private_disposal_identity()
    }
    pub fn matches_receipt(self, receipt: &PrivateDisposalReceipt<'a>) -> bool {
        self == receipt.expectation.original
    }
}
#[cfg(feature = "private-disposal-fixture")]
impl<'a> PrivateDisposalExpectation<'a> {
    /// Check the complete exact original reservation identity before the
    /// owner gate selects this escrow. This comparison never settles it.
    pub fn matches_original(self, identity: &PrivateDisposalIdentity<'a>) -> bool {
        self.original == *identity
    }
    pub fn matches_receipt(self, receipt: &PrivateDisposalReceipt<'a>) -> bool {
        self == receipt.expectation
    }
}
#[cfg(feature = "private-disposal-fixture")]
impl<'a> PrivateDisposalEscrow<'a> {
    /// Measured conservative bound for inline escrow and eventual receipt,
    /// separately precharged from an independent same-ledger grant.
    pub fn reservation_bound() -> Result<Quantities> {
        let bytes = size_of::<Self>()
            .checked_add(size_of::<PrivateDisposalReceipt<'a>>())
            .ok_or_else(overflow)?;
        let bytes = u64::try_from(bytes).map_err(|_| overflow())?;
        Ok(Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, bytes))
    }
    pub fn prepare(
        precharge: &mut RequestGrant<'a>,
        expected: PrivateDisposalIdentity<'a>,
    ) -> Result<Self> {
        if !precharge.release_on_drop
            || !core::ptr::eq(precharge.ledger, expected.ledger)
            || precharge.id == expected.id
        {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        let marker = precharge.split(Self::reservation_bound()?)?;
        Ok(Self {
            expectation: PrivateDisposalExpectation {
                original: expected,
                marker: marker.id,
            },
            marker: Some(marker),
            original: None,
        })
    }
    pub fn expectation(&self) -> PrivateDisposalExpectation<'a> {
        self.expectation
    }

    /// No accounting lock or refund; wrong input is returned with its exact
    /// ownership intact. Caller retains/fences it if its disposition is
    /// unknown, never substitutes it or settles it through this escrow.
    pub fn bind(
        &mut self,
        original: RequestGrant<'a>,
    ) -> core::result::Result<(), RequestGrant<'a>> {
        if self.original.is_some()
            || self.marker.is_none()
            || !self.expectation.original.matches_grant(&original)
        {
            return Err(original);
        }
        self.original = Some(original);
        Ok(())
    }
    /// Only before the owner has selected the irreversible transition and
    /// while the original grant has not been moved. Refund marker alone.
    pub fn cancel_before_binding(mut self) -> Result<()> {
        if self.original.is_some() {
            return Err(crate::unavailable());
        }
        self.marker
            .take()
            .ok_or_else(crate::unavailable)?
            .release_checked()
    }
    /// Called only after owner independently knows all dependent disposals.
    /// Both original and marker refund in one checked Resource transition;
    /// on any failed accounting result no receipt and no Drop retry.
    pub fn settle(mut self) -> Result<PrivateDisposalReceipt<'a>> {
        let mut original = self.original.take().ok_or_else(crate::unavailable)?;
        let Some(mut marker) = self.marker.take() else {
            original.retain_unresolved();
            return Err(crate::unavailable());
        };
        if !self.expectation.original.matches_grant(&original)
            || !marker.release_on_drop
            || !core::ptr::eq(original.ledger, marker.ledger)
            || marker.id != self.expectation.marker
            || original.id == marker.id
        {
            original.retain_unresolved();
            marker.retain_unresolved();
            return Err(crate::unavailable());
        }
        original.release_on_drop = false;
        marker.release_on_drop = false;
        original.ledger.release_private_pair_checked(
            original.id,
            original.held,
            marker.id,
            marker.held,
        )?;
        Ok(PrivateDisposalReceipt {
            expectation: self.expectation,
        })
    }
}
#[cfg(feature = "private-disposal-fixture")]
impl Drop for PrivateDisposalEscrow<'_> {
    fn drop(&mut self) {
        if let Some(original) = self.original.as_mut() {
            original.retain_unresolved();
        }
        if let Some(marker) = self.marker.as_mut() {
            marker.retain_unresolved();
        }
    }
}

#[cfg(all(test, feature = "private-disposal-fixture"))]
mod private_disposal_tests {
    use super::*;
    use crate::Estimate;

    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 16384)
            .with(Dimension::RetainedBytes, 16384)
            .with(Dimension::WorkUnits, 16)
    }
    #[test]
    fn exact_escrow_receipt_foreign_sibling_and_one_time_original() {
        let ledger = ResourceLedger::new(budget());
        let foreign = ResourceLedger::new(budget());
        let mut parent = ledger.admit(Estimate::known(budget())).unwrap();
        let q = Quantities::ZERO.with(Dimension::RetainedBytes, 9);
        let (original, lineage) = parent.split_attempt(q).unwrap();
        let sibling = parent.split(q).unwrap();
        let other = foreign.admit(Estimate::known(q)).unwrap();
        let identity = original.private_disposal_identity();
        assert!(identity.matches_grant(&original));
        assert!(lineage.matches_root_grant(&original));
        let mut escrow = PrivateDisposalEscrow::prepare(&mut parent, identity).unwrap();
        let expected = escrow.expectation();
        assert!(expected.matches_original(&identity));
        assert!(!expected.matches_original(&sibling.private_disposal_identity()));
        assert!(!expected.matches_original(&other.private_disposal_identity()));
        let spare = PrivateDisposalEscrow::prepare(&mut parent, identity).unwrap();
        let unused = spare.expectation();
        assert!(expected != unused);
        let sibling = escrow.bind(sibling).err().unwrap();
        let other = escrow.bind(other).err().unwrap();
        assert!(!identity.matches_grant(&sibling));
        sibling.release_checked().unwrap();
        other.release_checked().unwrap();
        spare.cancel_before_binding().unwrap();
        assert!(escrow.bind(original).is_ok());
        let receipt = escrow.settle().unwrap();
        assert!(expected.matches_receipt(&receipt));
        assert!(identity.matches_receipt(&receipt));
        assert!(!unused.matches_receipt(&receipt));
        parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn shortage_and_known_cancel_preserve_original() {
        let ledger = ResourceLedger::new(budget());
        let mut parent = ledger.admit(Estimate::known(budget())).unwrap();
        let original = parent
            .split(Quantities::ZERO.with(Dimension::RetainedBytes, 1))
            .unwrap();
        let id = original.private_disposal_identity();
        let mut insufficient = parent.split(Quantities::ZERO).unwrap();
        let before = ledger.snapshot().unwrap();
        assert!(PrivateDisposalEscrow::prepare(&mut insufficient, id).is_err());
        assert_eq!(ledger.snapshot().unwrap(), before);
        insufficient.release_checked().unwrap();
        let escrow = PrivateDisposalEscrow::prepare(&mut parent, id).unwrap();
        escrow.cancel_before_binding().unwrap();
        assert!(id.matches_grant(&original));
        original.release_checked().unwrap();
        parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn bound_cancel_refuses_and_unknown_is_sticky() {
        let ledger = ResourceLedger::new(budget());
        let mut parent = ledger.admit(Estimate::known(budget())).unwrap();
        let original = parent
            .split(Quantities::ZERO.with(Dimension::RetainedBytes, 1))
            .unwrap();
        let mut escrow =
            PrivateDisposalEscrow::prepare(&mut parent, original.private_disposal_identity())
                .unwrap();
        assert!(escrow.bind(original).is_ok());
        assert!(escrow.cancel_before_binding().is_err());
        assert!(ledger.snapshot().is_err());
        parent.release_checked().unwrap();
    }
}
