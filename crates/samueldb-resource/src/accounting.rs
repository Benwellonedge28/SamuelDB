//! # Ownership
//! Single finite in-process ledger with atomic checked multidimensional reservations.
//! # Does not own
//! Transaction authorizations or publication state.
//! # Invariants
//! Held + consumed never exceeds the finite root limit. Ticket IDs never wrap.
//! # Concurrency
//! One safe mutex, no user callbacks or allocations under it.
//! # Recovery
//! Poisoned accounting fences new work and retains unresolved charge.

use crate::{
    exhausted, overflow, unavailable, Dimension, Estimate, PrivateExcess, Quantities, RequestGrant,
    UsageSnapshot,
};
use samueldb_error::Result;
use std::sync::{Mutex, MutexGuard};

struct State {
    held: Quantities,
    consumed: Quantities,
    last_id: u64,
    fenced: bool,
    excess: Option<PrivateExcess>,
}

pub struct ResourceLedger {
    limit: Quantities,
    state: Mutex<State>,
}

impl ResourceLedger {
    pub const fn new(limit: Quantities) -> Self {
        Self {
            limit,
            state: Mutex::new(State {
                held: Quantities::ZERO,
                consumed: Quantities::ZERO,
                last_id: 0,
                fenced: false,
                excess: None,
            }),
        }
    }

    fn lock(&self) -> Result<MutexGuard<'_, State>> {
        let state = self.state.lock().map_err(|_| unavailable())?;
        if state.fenced {
            return Err(unavailable());
        }
        Ok(state)
    }

    pub fn snapshot(&self) -> Result<UsageSnapshot> {
        let state = self.lock()?;
        Ok(UsageSnapshot {
            held: state.held,
            consumed: state.consumed,
            limit: self.limit,
        })
    }

    /// Reserves the whole bound, or leaves every ledger dimension unchanged.
    pub fn admit(&self, estimate: Estimate) -> Result<RequestGrant<'_>> {
        let quantity = estimate.quantities();
        let mut state = self.lock()?;
        if state.excess.is_some() {
            return Err(unavailable());
        }
        let held = state.held.checked_add(quantity)?;
        if !held.checked_add(state.consumed)?.fits(self.limit) {
            return Err(exhausted());
        }
        let id = state.last_id.checked_add(1).ok_or_else(overflow)?;
        state.last_id = id;
        state.held = held;
        drop(state);
        Ok(RequestGrant::new(self, id, quantity))
    }

    pub(crate) fn next_split_id(&self) -> Result<u64> {
        let mut state = self.lock()?;
        if state.excess.is_some() {
            return Err(unavailable());
        }
        let id = state.last_id.checked_add(1).ok_or_else(overflow)?;
        state.last_id = id;
        Ok(id)
    }

    pub(crate) fn consume_work(&self, work: u64) -> Result<()> {
        let quantity = Quantities::ZERO.with(Dimension::WorkUnits, work);
        let mut state = self.lock()?;
        let held = state.held.checked_sub(quantity)?;
        let consumed = state.consumed.checked_add(quantity)?;
        state.held = held;
        state.consumed = consumed;
        Ok(())
    }

    pub(crate) fn allocation_allowed(&self) -> Result<()> {
        let state = self.lock()?;
        if state.excess.is_some() {
            return Err(unavailable());
        }
        Ok(())
    }

    pub(crate) fn record_excess(&self, ticket_id: u64, admitted: u64, measured: u64) -> Result<()> {
        let mut state = self.lock()?;
        if state.excess.is_some() || measured <= admitted {
            // A second simultaneous exceptional observation cannot be silently overwritten.
            state.fenced = true;
            return Err(unavailable());
        }
        state.excess = Some(PrivateExcess {
            ticket_id,
            admitted_bytes: admitted,
            measured_bytes: measured,
            disposed: false,
        });
        Ok(())
    }

    /// Exclusive owning borrow rules out any live borrowed reservations. This
    /// observation is not an ordinary usage metric or a new grant.
    pub fn take_private_excess(&mut self) -> Result<Option<PrivateExcess>> {
        let state = self.state.get_mut().map_err(|_| unavailable())?;
        if state.fenced || state.excess.is_some_and(|e| !e.disposed) {
            return Err(unavailable());
        }
        Ok(state.excess.take())
    }

    pub(crate) fn fence_unresolved(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.fenced = true;
        }
    }

    /// Exact selected owner disposal of two distinct reservations from this
    /// existing ledger, in one checked accounting transition. Neither can
    /// refund independently on failure. No provider or owner callback.
    #[cfg(feature = "private-disposal-fixture")]
    pub(crate) fn release_private_pair_checked(
        &self,
        original: u64,
        original_held: Quantities,
        marker: u64,
        marker_held: Quantities,
    ) -> Result<()> {
        let mut state = self.state.lock().map_err(|_| unavailable())?;
        let next = if original == marker {
            Err(unavailable())
        } else {
            original_held
                .checked_add(marker_held)
                .and_then(|sum| state.held.checked_sub(sum))
        };
        match next {
            Ok(value) => {
                state.held = value;
                if let Some(excess) = state.excess.as_mut() {
                    if excess.ticket_id == original || excess.ticket_id == marker {
                        excess.disposed = true;
                    }
                }
                Ok(())
            }
            Err(_) => {
                state.fenced = true;
                Err(unavailable())
            }
        }
    }

    pub(crate) fn release_checked(&self, id: u64, quantity: Quantities) -> Result<()> {
        // Known cleanup remains possible on an explicitly fenced ledger;
        // poisoned accounting or an underflow cannot prove settlement.
        let mut state = self.state.lock().map_err(|_| unavailable())?;
        match state.held.checked_sub(quantity) {
            Ok(value) => {
                state.held = value;
                if let Some(e) = state.excess.as_mut() {
                    if e.ticket_id == id {
                        e.disposed = true;
                    }
                }
                Ok(())
            }
            Err(_) => {
                state.fenced = true;
                Err(unavailable())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parent_child_concurrent_reservation_is_exact() {
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::OutputBytes, 4)
            .with(Dimension::WorkUnits, 10);
        let ledger = ResourceLedger::new(bound);
        let need = Quantities::ZERO
            .with(Dimension::MemoryBytes, 6)
            .with(Dimension::OutputBytes, 4)
            .with(Dimension::WorkUnits, 7);
        let mut grant = ledger.admit(Estimate::known(need)).unwrap();
        std::thread::scope(|s| {
            s.spawn(|| {
                assert!(ledger
                    .admit(Estimate::known(
                        Quantities::ZERO.with(Dimension::MemoryBytes, 3)
                    ))
                    .is_err())
            })
            .join()
            .unwrap();
        });
        assert_eq!(ledger.snapshot().unwrap().held(), need);
        let child = grant
            .split(Quantities::ZERO.with(Dimension::MemoryBytes, 4))
            .unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), need);
        grant.consume_work(3).unwrap();
        drop(child);
        drop(grant);
        let result = ledger.snapshot().unwrap();
        assert_eq!(result.held(), Quantities::ZERO);
        assert_eq!(result.consumed().get(Dimension::WorkUnits), 3);
    }

    // Owner-private exact accounting assertion even after the public ledger
    // correctly refuses snapshots. No new public debt observation.
    #[test]
    fn original_attempt_uncertain_root_and_pin_do_not_refund_on_drop() {
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 80)
            .with(Dimension::RetainedBytes, 96)
            .with(Dimension::WorkUnits, 2);
        let ledger = ResourceLedger::new(bound);
        let mut parent = ledger.admit(Estimate::known(bound)).unwrap();
        let (mut root, marker) = parent.split_attempt(bound).unwrap();
        let mut pin = root
            .split(Quantities::ZERO.with(Dimension::RetainedBytes, 32))
            .unwrap();
        root.consume_work(1).unwrap();
        assert!(marker.matches_root_grant(&root));
        assert!(!marker.matches_root_grant(&pin));
        let expected = root.held().checked_add(pin.held()).unwrap();
        root.retain_unresolved();
        pin.retain_unresolved();
        drop(root);
        drop(pin);
        parent.release_checked().unwrap();
        assert!(ledger.snapshot().is_err());
        // Inspect exact private owner counters, not an inferred debt amount.
        let state = ledger.state.lock().unwrap();
        assert!(state.fenced);
        assert_eq!(state.held, expected);
        assert_eq!(state.consumed.get(Dimension::WorkUnits), 1);
    }

    #[test]
    fn simultaneous_exact_admission_has_one_winner_and_no_minted_work() {
        use std::sync::Barrier;

        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 64)
            .with(Dimension::WorkUnits, 10);
        let ledger = ResourceLedger::new(bound);
        let start = Barrier::new(3);
        let observed = Barrier::new(3);
        let release = Barrier::new(3);
        std::thread::scope(|scope| {
            let attempt = || {
                start.wait();
                match ledger.admit(Estimate::known(bound)) {
                    Ok(mut grant) => {
                        let consumed = grant.consume_work(3);
                        observed.wait();
                        release.wait();
                        consumed.unwrap();
                        grant.release_checked().unwrap();
                        Ok(())
                    }
                    Err(error) => {
                        observed.wait();
                        release.wait();
                        Err(error.code())
                    }
                }
            };
            let a = scope.spawn(attempt);
            let b = scope.spawn(attempt);
            start.wait();
            observed.wait();
            let during = ledger.snapshot();
            // Release both threads before checking, so a failing assertion
            // cannot strand a scoped worker at its barrier.
            release.wait();
            let outcome_a = a.join().unwrap();
            let outcome_b = b.join().unwrap();
            use samueldb_error::ErrorCode;
            let winner = Ok(());
            let loser = Err(ErrorCode::ResourceExhausted);
            assert!(
                (outcome_a == winner && outcome_b == loser)
                    || (outcome_a == loser && outcome_b == winner)
            );
            let during = during.unwrap();
            assert_eq!(during.held(), bound.with(Dimension::WorkUnits, 7));
            assert_eq!(
                during.consumed(),
                Quantities::ZERO.with(Dimension::WorkUnits, 3)
            );
        });
        let settled = ledger.snapshot().unwrap();
        assert_eq!(settled.held(), Quantities::ZERO);
        assert_eq!(settled.consumed().get(Dimension::WorkUnits), 3);
        assert!(ledger.admit(Estimate::known(bound)).is_err());
        let exact_remainder = bound.with(Dimension::WorkUnits, 7);
        let remainder = ledger.admit(Estimate::known(exact_remainder)).unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), exact_remainder);
        remainder.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(ledger.snapshot().unwrap().consumed(), settled.consumed());
    }
}

#[cfg(all(test, feature = "private-disposal-fixture"))]
mod private_disposal_accounting_tests {
    use super::*;
    use crate::PrivateDisposalEscrow;

    #[test]
    fn selected_drop_and_failed_pair_keep_original_accounted() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8192)
            .with(Dimension::RetainedBytes, 8192);
        let ledger = ResourceLedger::new(q);
        let mut parent = ledger.admit(Estimate::known(q)).unwrap();
        let original = parent
            .split(Quantities::ZERO.with(Dimension::RetainedBytes, 7))
            .unwrap();
        let expected = original.private_disposal_identity();
        let mut escrow = PrivateDisposalEscrow::prepare(&mut parent, expected).unwrap();
        assert!(escrow.bind(original).is_ok());
        let independently_held = parent.held();
        // Dropping unresolved bound escrow neither silently refunds marker
        // nor original, even though the separate parent can settle.
        drop(escrow);
        parent.release_checked().unwrap();
        let state = ledger.state.lock().unwrap();
        assert!(state.fenced);
        assert_eq!(state.held, q.checked_sub(independently_held).unwrap());
        drop(state);

        // Inject accounting underflow into the atomic pair primitive itself;
        // neither partial refund nor successful marker is possible.
        let ledger = ResourceLedger::new(q);
        let first = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::MemoryBytes, 3),
            ))
            .unwrap();
        let second = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::MemoryBytes, 2),
            ))
            .unwrap();
        let false_amount = q;
        assert!(ledger
            .release_private_pair_checked(1, first.held(), 2, false_amount)
            .is_err());
        {
            let observed = ledger.state.lock().unwrap();
            assert!(observed.fenced);
            assert_eq!(
                observed.held,
                Quantities::ZERO.with(Dimension::MemoryBytes, 5)
            );
        }
        first.release_checked().unwrap();
        second.release_checked().unwrap();
    }
}
