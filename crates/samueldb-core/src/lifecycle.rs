//! Fixed charged child-obligation book and logically consuming admission fence.
//! No allocation, provider calls or accounting settlement under the gate.

#[cfg(feature = "q0-read-extension")]
use crate::database::Q0BindingClass;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{checked_host_len, ChargedBuffer, Dimension, Quantities, RequestGrant};
use std::sync::{Mutex, MutexGuard};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LifecycleState {
    Ready,
    Draining,
    Closed,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CloseDeadline {
    Immediate,
    At(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrainObservation {
    Closed,
    DrainIncomplete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ChildId {
    pub(crate) sequence: u64,
    pub(crate) generation: u64,
    slot: usize,
}
#[derive(Clone, Copy, Eq, PartialEq)]
enum ChildState {
    Pending,
    Active,
    Unresolved,
}
struct Child<'a> {
    id: ChildId,
    state: ChildState,
    grant: RequestGrant<'a>,
    #[cfg(feature = "d1c-historical-release-fixture")]
    history: Option<HistoryRecord>,
    #[cfg(feature = "q0-read-extension")]
    attempt: Option<Q0AttemptRecord<'a>>,
    #[cfg(feature = "q0-read-extension")]
    last_q0_transfer: Option<Q0AttemptKey>,
}
#[cfg(feature = "private-staging-retirement-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum PrivateStaging {
    Armed(ChildId),
    Decided(ChildId),
    ProviderDrained(ChildId),
    RetirementUnresolved(ChildId),
    ReviewActive(ChildId),
    Reviewed(ChildId),
    ReviewUnresolved(ChildId),
    ResolutionActive(ChildId),
    PrivateCommitObserved(ChildId, crate::database::PrivateStageCommitCoordinates),
    #[cfg(feature = "private-staging-settlement-fixture")]
    SettlementReserved(ChildId, [u8; 16]),
    #[cfg(feature = "private-staging-settlement-fixture")]
    ChildDisposalPending(ChildId, [u8; 16]),
    #[cfg(feature = "private-staging-settlement-fixture")]
    ChildSettled(ChildId, [u8; 16]),
    ResolutionUnresolved(ChildId),
}

#[cfg(feature = "private-staging-retirement-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum PrivateRetirementOutcome {
    KnownIncomplete,
    Drained,
    Unknown,
}

#[cfg(feature = "private-staging-settlement-fixture")]
struct PrivateSettlementRecord<'a> {
    exact: ChargedBuffer<'a, Vec<u8>>,
    terminal: crate::database::PrivateStageCommitCoordinates,
    expected_child: samueldb_resource::PrivateDisposalExpectation<'a>,
}
struct State<'a> {
    state: LifecycleState,
    generation: u64,
    next_child: u64,
    #[cfg(feature = "q0-read-extension")]
    next_attempt: u64,
    #[cfg(feature = "q0-read-extension")]
    q0_last_tick: Option<u64>,
    closing: bool,
    close_notified: bool,
    #[cfg(feature = "private-staging-retirement-fixture")]
    private_staging: Option<PrivateStaging>,
    #[cfg(feature = "private-staging-settlement-fixture")]
    private_settlement_record: Option<PrivateSettlementRecord<'a>>,
    book: ChargedBuffer<'a, Vec<Option<Child<'a>>>>,
}
pub(crate) struct Gate<'a> {
    capacity: u64,
    state: Mutex<State<'a>>,
}
fn unavailable() -> G1vError {
    G1vError::unavailable_fence(OperationPhase::Cleanup)
}
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}

pub fn required_child_retained_bytes() -> Result<u64> {
    u64::try_from(core::mem::size_of::<Child<'_>>()).map_err(|_| overflow())
}
pub fn required_child_book_bytes(capacity: u64) -> Result<u64> {
    let each = u64::try_from(core::mem::size_of::<Option<Child<'_>>>()).map_err(|_| overflow())?;
    capacity.checked_mul(each).ok_or_else(overflow)
}
impl<'a> Gate<'a> {
    pub(crate) fn new(initial: &mut RequestGrant<'a>, capacity: u64) -> Result<Self> {
        required_child_book_bytes(capacity)?;
        initial.consume_work(capacity)?;
        let mut book = initial.try_retained_vector::<Option<Child<'a>>>(capacity)?;
        for _ in 0..checked_host_len(capacity)? {
            book.try_push_owned(None).map_err(|_| exhausted())?;
        }
        Ok(Self {
            capacity,
            state: Mutex::new(State {
                state: LifecycleState::Ready,
                generation: 1,
                next_child: 0,
                #[cfg(feature = "q0-read-extension")]
                next_attempt: 0,
                #[cfg(feature = "q0-read-extension")]
                q0_last_tick: None,
                closing: false,
                close_notified: false,
                #[cfg(feature = "private-staging-retirement-fixture")]
                private_staging: None,
                #[cfg(feature = "private-staging-settlement-fixture")]
                private_settlement_record: None,
                book,
            }),
        })
    }
    fn lock(&self) -> Result<MutexGuard<'_, State<'a>>> {
        self.state.lock().map_err(|_| unavailable())
    }
    pub(crate) fn state(&self) -> LifecycleState {
        self.lock()
            .map(|s| s.state)
            .unwrap_or(LifecycleState::Unavailable)
    }
    pub(crate) fn reserve_child(&self, grant: &mut RequestGrant<'a>) -> Result<ChildId> {
        // Search work and original custody charged before acquiring the gate.
        grant.consume_work(self.capacity)?;
        let hold = grant.split(
            Quantities::ZERO.with(Dimension::RetainedBytes, required_child_retained_bytes()?),
        )?;
        let mut s = self.lock()?;
        if s.state != LifecycleState::Ready {
            return Err(unavailable());
        }
        #[cfg(feature = "private-staging-retirement-fixture")]
        if s.private_staging.is_some() {
            return Err(unavailable());
        }
        let next = s.next_child.checked_add(1).ok_or_else(overflow)?;
        let slot = s
            .book
            .as_slice()
            .iter()
            .position(Option::is_none)
            .ok_or_else(exhausted)?;
        let id = ChildId {
            sequence: next,
            generation: s.generation,
            slot,
        };
        s.book.as_mut_slice()[slot] = Some(Child {
            id,
            state: ChildState::Pending,
            grant: hold,
            #[cfg(feature = "d1c-historical-release-fixture")]
            history: None,
            #[cfg(feature = "q0-read-extension")]
            attempt: None,
            #[cfg(feature = "q0-read-extension")]
            last_q0_transfer: None,
        });
        s.next_child = next;
        Ok(id)
    }
    fn child<'s>(s: &'s State<'a>, id: ChildId) -> Result<&'s Child<'a>> {
        let c = s
            .book
            .as_slice()
            .get(id.slot)
            .and_then(Option::as_ref)
            .ok_or_else(denied)?;
        if c.id != id {
            return Err(denied());
        }
        Ok(c)
    }
    pub(crate) fn activate(&self, id: ChildId) -> Result<()> {
        let mut s = self.lock()?;
        if s.state != LifecycleState::Ready
            || s.generation != id.generation
            || Self::child(&s, id)?.state != ChildState::Pending
        {
            return Err(unavailable());
        }
        let c = s.book.as_mut_slice()[id.slot].as_mut().ok_or_else(denied)?;
        c.state = ChildState::Active;
        Ok(())
    }
    pub(crate) fn validate_operation(&self, id: ChildId) -> Result<()> {
        let s = self.lock()?;
        if s.state != LifecycleState::Ready
            || s.generation != id.generation
            || Self::child(&s, id)?.state == ChildState::Unresolved
        {
            return Err(unavailable());
        }
        Ok(())
    }
    /// Cancellation authority is not a new child or a cleanup projection.
    /// A consumed writer can still be counted Active while its owner decides
    /// publication already won. A retired/reused slot is refused first.
    pub(crate) fn validate_cancel(&self, id: ChildId) -> Result<()> {
        let s = self.lock()?;
        if Self::child(&s, id)?.state != ChildState::Active {
            return Err(denied());
        }
        if s.state != LifecycleState::Ready || s.generation != id.generation {
            return Err(unavailable());
        }
        Ok(())
    }
    pub(crate) fn ready(&self) -> Result<()> {
        if self.lock()?.state != LifecycleState::Ready {
            return Err(unavailable());
        }
        Ok(())
    }
    pub(crate) fn validate_cleanup(&self, id: ChildId) -> Result<()> {
        Self::child(&*self.lock()?, id).map(|_| ())
    }
    pub(crate) fn finish_child(&self, id: ChildId) -> Result<()> {
        let child = {
            let mut s = self.lock()?;
            Self::child(&s, id)?;
            #[cfg(feature = "d1c-historical-release-fixture")]
            if Self::child(&s, id)?.history.is_some() {
                return Err(unavailable());
            }
            #[cfg(feature = "q0-read-extension")]
            if Self::child(&s, id)?.attempt.is_some() {
                // Losing a parent wrapper never proves attempt cleanup.
                if let Some(c) = s.book.as_mut_slice()[id.slot].as_mut() {
                    c.state = ChildState::Unresolved;
                }
                Self::set_fenced(&mut s, LifecycleState::Unavailable);
                return Err(unavailable());
            }
            s.book.as_mut_slice()[id.slot].take().ok_or_else(denied)?
        };
        if child.grant.release_checked().is_err() {
            self.fence();
            return Err(unavailable());
        }
        Ok(())
    }
    /// The same admission gate orders final qualified durable disposition
    /// release against close/fence. Accounting and backing disposal occur
    /// after leaving the gate. No durability or terminal fact is inferred.
    #[cfg(feature = "d1c-id1")]
    pub(crate) fn finish_durable_current(&self, id: ChildId) -> Result<()> {
        let record = {
            let mut s = self.lock()?;
            if s.state != LifecycleState::Ready
                || s.generation != id.generation
                || Self::child(&s, id)?.state != ChildState::Active
            {
                return Err(unavailable());
            }
            s.book.as_mut_slice()[id.slot].take().ok_or_else(denied)?
        };
        if record.grant.release_checked().is_err() {
            self.fence();
            return Err(unavailable());
        }
        Ok(())
    }
    pub(crate) fn unresolved(&self, id: ChildId) {
        if let Ok(mut s) = self.lock() {
            if Self::child(&s, id).is_ok() {
                if let Some(c) = s.book.as_mut_slice()[id.slot].as_mut() {
                    c.state = ChildState::Unresolved;
                }
            }
            Self::set_fenced(&mut s, LifecycleState::Unavailable);
        }
    }
    fn set_fenced(s: &mut State<'a>, target: LifecycleState) {
        if s.state == LifecycleState::Ready {
            if let Some(g) = s.generation.checked_add(1) {
                s.generation = g;
            } else {
                s.state = LifecycleState::Unavailable;
                return;
            }
        }
        if s.state != LifecycleState::Closed {
            s.state = target;
        }
    }
    pub(crate) fn fence(&self) {
        if let Ok(mut s) = self.lock() {
            Self::set_fenced(&mut s, LifecycleState::Unavailable);
        }
    }
    /// Returns false if another close owns notification/retirement, not if
    /// the instance is ready. The admission fence takes effect immediately.
    pub(crate) fn begin_close(&self) -> Result<bool> {
        let mut s = self.lock()?;
        #[cfg(feature = "private-staging-retirement-fixture")]
        if s.private_staging.is_some() {
            return Ok(false);
        }
        if s.state == LifecycleState::Closed || s.closing {
            return Ok(false);
        }
        if s.state == LifecycleState::Ready {
            Self::set_fenced(&mut s, LifecycleState::Draining);
        }
        s.closing = true;
        Ok(true)
    }
    /// Exact owner-selected child may be armed only before dispatch, while
    /// it is the sole counted child and ordinary admission is still open.
    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn arm_private_staging(&self, id: ChildId) -> Result<()> {
        let mut s = self.lock()?;
        if s.state != LifecycleState::Ready
            || s.closing
            || s.private_staging.is_some()
            || Self::child(&s, id)?.state != ChildState::Active
            || s.book.as_slice().iter().flatten().any(|c| c.id != id)
        {
            return Err(denied());
        }
        s.private_staging = Some(PrivateStaging::Armed(id));
        Ok(())
    }

    /// Only an exact original owner-reported DecidedUnpublished can enter
    /// this branch. Still unresolved custody; no terminal receipt.
    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn private_staging_decided(&self, id: ChildId) -> Result<()> {
        let mut s = self.lock()?;
        if s.private_staging != Some(PrivateStaging::Armed(id))
            || Self::child(&s, id)?.state != ChildState::Active
        {
            return Err(denied());
        }
        s.book.as_mut_slice()[id.slot]
            .as_mut()
            .ok_or_else(denied)?
            .state = ChildState::Unresolved;
        s.private_staging = Some(PrivateStaging::Decided(id));
        Self::set_fenced(&mut s, LifecycleState::Unavailable);
        Ok(())
    }

    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn private_staging_child(&self) -> Result<ChildId> {
        let s = self.lock()?;
        match s.private_staging {
            Some(PrivateStaging::Decided(id))
                if Self::child(&s, id)?.state == ChildState::Unresolved =>
            {
                Ok(id)
            }
            _ => Err(denied()),
        }
    }

    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn begin_private_staging_retirement(&self, id: ChildId) -> Result<Option<bool>> {
        let mut s = self.lock()?;
        if s.state != LifecycleState::Unavailable
            || Self::child(&s, id)?.state != ChildState::Unresolved
            || s.book
                .as_slice()
                .iter()
                .flatten()
                .any(|child| child.id != id)
        {
            return Err(denied());
        }
        match s.private_staging {
            Some(PrivateStaging::ProviderDrained(original)) if original == id => Ok(Some(false)),
            Some(PrivateStaging::Decided(original)) if original == id && !s.closing => {
                s.closing = true;
                Ok(Some(true))
            }
            Some(PrivateStaging::Decided(original)) if original == id => Ok(None),
            _ => Err(denied()),
        }
    }

    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn validate_private_staging_retirement(&self, id: ChildId) -> Result<()> {
        let s = self.lock()?;
        if s.state != LifecycleState::Unavailable
            || !s.closing
            || s.private_staging != Some(PrivateStaging::Decided(id))
            || Self::child(&s, id)?.state != ChildState::Unresolved
            || s.book
                .as_slice()
                .iter()
                .flatten()
                .any(|child| child.id != id)
        {
            return Err(denied());
        }
        Ok(())
    }

    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn end_private_staging_retirement(
        &self,
        id: ChildId,
        outcome: PrivateRetirementOutcome,
    ) -> Result<()> {
        let mut s = self.lock()?;
        if !s.closing
            || s.private_staging != Some(PrivateStaging::Decided(id))
            || Self::child(&s, id)?.state != ChildState::Unresolved
        {
            return Err(denied());
        }
        s.closing = false;
        s.private_staging = Some(match outcome {
            PrivateRetirementOutcome::KnownIncomplete => PrivateStaging::Decided(id),
            PrivateRetirementOutcome::Drained => PrivateStaging::ProviderDrained(id),
            PrivateRetirementOutcome::Unknown => PrivateStaging::RetirementUnresolved(id),
        });
        Ok(())
    }

    /// Exactly one selected read-only review of the original drained but
    /// still unresolved child. It cannot become any operation admission.
    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn begin_private_continuation_review(&self, id: ChildId) -> Result<()> {
        let mut s = self.lock()?;
        if s.state != LifecycleState::Unavailable
            || s.closing
            || s.private_staging != Some(PrivateStaging::ProviderDrained(id))
            || Self::child(&s, id)?.state != ChildState::Unresolved
            || s.book
                .as_slice()
                .iter()
                .flatten()
                .any(|child| child.id != id)
        {
            return Err(denied());
        }
        s.closing = true;
        s.private_staging = Some(PrivateStaging::ReviewActive(id));
        Ok(())
    }

    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn validate_private_continuation_review(&self, id: ChildId) -> Result<()> {
        let s = self.lock()?;
        if s.state != LifecycleState::Unavailable
            || !s.closing
            || s.private_staging != Some(PrivateStaging::ReviewActive(id))
            || Self::child(&s, id)?.state != ChildState::Unresolved
            || s.book
                .as_slice()
                .iter()
                .flatten()
                .any(|child| child.id != id)
        {
            return Err(denied());
        }
        Ok(())
    }

    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn end_private_continuation_review(
        &self,
        id: ChildId,
        reviewed: bool,
    ) -> Result<()> {
        let mut s = self.lock()?;
        if s.state != LifecycleState::Unavailable
            || !s.closing
            || s.private_staging != Some(PrivateStaging::ReviewActive(id))
            || Self::child(&s, id)?.state != ChildState::Unresolved
        {
            return Err(denied());
        }
        s.closing = false;
        s.private_staging = Some(if reviewed {
            PrivateStaging::Reviewed(id)
        } else {
            PrivateStaging::ReviewUnresolved(id)
        });
        Ok(())
    }

    /// Observe one exact private terminal after an original one-use review.
    /// This diagnostic never changes the counted original child or its lease.
    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn begin_private_stage_resolution(&self, id: ChildId) -> Result<()> {
        let mut s = self.lock()?;
        if s.state != LifecycleState::Unavailable
            || s.closing
            || s.private_staging != Some(PrivateStaging::Reviewed(id))
            || Self::child(&s, id)?.state != ChildState::Unresolved
            || s.book
                .as_slice()
                .iter()
                .flatten()
                .any(|child| child.id != id)
        {
            return Err(denied());
        }
        s.closing = true;
        s.private_staging = Some(PrivateStaging::ResolutionActive(id));
        Ok(())
    }

    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn validate_private_stage_resolution(&self, id: ChildId) -> Result<()> {
        let s = self.lock()?;
        if s.state != LifecycleState::Unavailable
            || !s.closing
            || s.private_staging != Some(PrivateStaging::ResolutionActive(id))
            || Self::child(&s, id)?.state != ChildState::Unresolved
            || s.book
                .as_slice()
                .iter()
                .flatten()
                .any(|child| child.id != id)
        {
            return Err(denied());
        }
        Ok(())
    }

    #[cfg(feature = "private-staging-retirement-fixture")]
    pub(crate) fn end_private_stage_resolution(
        &self,
        id: ChildId,
        committed: Option<crate::database::PrivateStageCommitCoordinates>,
    ) -> Result<()> {
        let mut s = self.lock()?;
        if s.state != LifecycleState::Unavailable
            || !s.closing
            || s.private_staging != Some(PrivateStaging::ResolutionActive(id))
            || Self::child(&s, id)?.state != ChildState::Unresolved
        {
            return Err(denied());
        }
        s.closing = false;
        s.private_staging = Some(if let Some(coordinates) = committed {
            PrivateStaging::PrivateCommitObserved(id, coordinates)
        } else {
            PrivateStaging::ResolutionUnresolved(id)
        });
        Ok(())
    }

    #[cfg(feature = "private-staging-settlement-fixture")]
    pub(crate) fn private_settlement_basis(
        &self,
        id: ChildId,
    ) -> Result<(
        crate::database::PrivateStageCommitCoordinates,
        samueldb_resource::PrivateDisposalIdentity<'a>,
    )> {
        let s = self.lock()?;
        let Some(PrivateStaging::PrivateCommitObserved(original, terminal)) = s.private_staging
        else {
            return Err(denied());
        };
        let child = Self::child(&s, id)?;
        if original != id
            || s.state != LifecycleState::Unavailable
            || s.closing
            || child.state != ChildState::Unresolved
            || s.book.as_slice().iter().flatten().any(|c| c.id != id)
        {
            return Err(denied());
        }
        #[cfg(feature = "d1c-historical-release-fixture")]
        if child.history.is_some() {
            return Err(denied());
        }
        Ok((terminal, child.grant.private_disposal_identity()))
    }

    #[cfg(feature = "private-staging-settlement-fixture")]
    pub(crate) fn reserve_private_settlement(
        &self,
        id: ChildId,
        settlement: [u8; 16],
        terminal: crate::database::PrivateStageCommitCoordinates,
        record: ChargedBuffer<'a, Vec<u8>>,
        expected_child: samueldb_resource::PrivateDisposalExpectation<'a>,
    ) -> Result<()> {
        let mut s = self.lock()?;
        if s.private_staging != Some(PrivateStaging::PrivateCommitObserved(id, terminal))
            || s.state != LifecycleState::Unavailable
            || s.closing
            || Self::child(&s, id)?.state != ChildState::Unresolved
        {
            return Err(denied());
        }
        if s.private_settlement_record.is_some()
            || !expected_child
                .matches_original(&Self::child(&s, id)?.grant.private_disposal_identity())
        {
            return Err(denied());
        }
        s.private_settlement_record = Some(PrivateSettlementRecord {
            exact: record,
            terminal,
            expected_child,
        });
        s.private_staging = Some(PrivateStaging::SettlementReserved(id, settlement));
        Ok(())
    }

    #[cfg(feature = "private-staging-settlement-fixture")]
    pub(crate) fn validate_private_settlement(
        &self,
        id: ChildId,
        settlement: [u8; 16],
        terminal: crate::database::PrivateStageCommitCoordinates,
    ) -> Result<()> {
        let s = self.lock()?;
        if s.state != LifecycleState::Unavailable || s.closing {
            return Err(denied());
        }
        if s.private_staging == Some(PrivateStaging::PrivateCommitObserved(id, terminal)) {
            return Ok(());
        }
        if (s.private_staging == Some(PrivateStaging::SettlementReserved(id, settlement))
            || s.private_staging == Some(PrivateStaging::ChildSettled(id, settlement)))
            && s.private_settlement_record
                .as_ref()
                .is_some_and(|r| r.terminal == terminal)
        {
            return Ok(());
        }
        Err(denied())
    }

    #[cfg(feature = "private-staging-settlement-fixture")]
    pub(crate) fn take_private_child(
        &self,
        id: ChildId,
        settlement: [u8; 16],
    ) -> Result<RequestGrant<'a>> {
        let record = {
            let mut s = self.lock()?;
            if s.private_staging != Some(PrivateStaging::SettlementReserved(id, settlement))
                || s.state != LifecycleState::Unavailable
                || s.closing
                || Self::child(&s, id)?.state != ChildState::Unresolved
            {
                return Err(denied());
            }
            #[cfg(feature = "d1c-historical-release-fixture")]
            if Self::child(&s, id)?.history.is_some() {
                return Err(denied());
            }
            #[cfg(feature = "q0-read-extension")]
            if Self::child(&s, id)?.attempt.is_some() {
                return Err(denied());
            }
            let record = s.book.as_mut_slice()[id.slot]
                .take()
                .ok_or_else(unavailable)?;
            s.private_staging = Some(PrivateStaging::ChildDisposalPending(id, settlement));
            record
        };
        Ok(record.grant)
    }

    #[cfg(feature = "private-staging-settlement-fixture")]
    pub(crate) fn attest_private_child(
        &self,
        id: ChildId,
        settlement: [u8; 16],
        receipt: &samueldb_resource::PrivateDisposalReceipt<'a>,
    ) -> Result<()> {
        let mut s = self.lock()?;
        if s.private_staging != Some(PrivateStaging::ChildDisposalPending(id, settlement))
            || s.book.as_slice().iter().any(Option::is_some)
            || !s
                .private_settlement_record
                .as_ref()
                .is_some_and(|r| r.expected_child.matches_receipt(receipt))
        {
            return Err(denied());
        }
        s.private_staging = Some(PrivateStaging::ChildSettled(id, settlement));
        Ok(())
    }

    #[cfg(feature = "private-staging-settlement-fixture")]
    pub(crate) fn verify_settled_record(
        &self,
        id: ChildId,
        settlement: [u8; 16],
        exact: &[u8],
    ) -> Result<()> {
        let s = self.lock()?;
        if s.private_staging != Some(PrivateStaging::ChildSettled(id, settlement))
            || !s
                .private_settlement_record
                .as_ref()
                .is_some_and(|x| x.exact.as_slice() == exact)
        {
            return Err(denied());
        }
        Ok(())
    }

    pub(crate) fn notified(&self) -> Result<bool> {
        Ok(self.lock()?.close_notified)
    }
    pub(crate) fn set_notified(&self) -> Result<()> {
        self.lock()?.close_notified = true;
        Ok(())
    }
    pub(crate) fn active_children(&self) -> Result<bool> {
        Ok(self.lock()?.book.as_slice().iter().flatten().any(|c| {
            #[cfg(feature = "d1c-historical-release-fixture")]
            if c.history.is_some() {
                return true;
            }
            #[cfg(feature = "q0-read-extension")]
            if c.attempt.is_some() {
                return true;
            }
            c.state != ChildState::Unresolved
        }))
    }
    #[cfg(feature = "relocation-authority-fixture")]
    pub(crate) fn has_any_children(&self) -> Result<bool> {
        Ok(self.lock()?.book.as_slice().iter().any(Option::is_some))
    }
    pub(crate) fn release_resolved_children(&self) -> Result<()> {
        // Invoked only after actual original adapter retirement confirms drain.
        loop {
            let record = {
                let mut s = self.lock()?;
                if s.book
                    .as_slice()
                    .iter()
                    .flatten()
                    .any(|c| c.state != ChildState::Unresolved)
                {
                    return Err(unavailable());
                }
                #[cfg(feature = "d1c-historical-release-fixture")]
                if s.book
                    .as_slice()
                    .iter()
                    .flatten()
                    .any(|c| c.history.is_some())
                {
                    return Err(unavailable());
                }
                #[cfg(feature = "q0-read-extension")]
                if s.book
                    .as_slice()
                    .iter()
                    .flatten()
                    .any(|c| c.attempt.is_some())
                {
                    // The provider's physical retirement cannot attest a
                    // separate original Q0's output/registration obligation.
                    return Err(unavailable());
                }
                let slot = s.book.as_slice().iter().position(Option::is_some);
                slot.and_then(|i| s.book.as_mut_slice()[i].take())
            };
            match record {
                None => return Ok(()),
                Some(record) => {
                    if record.grant.release_checked().is_err() {
                        self.fence();
                        return Err(unavailable());
                    }
                }
            }
        }
    }
    pub(crate) fn end_close(&self, closed: bool) {
        if let Ok(mut s) = self.lock() {
            s.closing = false;
            if closed {
                s.state = LifecycleState::Closed;
            }
        }
    }
}
impl Drop for Gate<'_> {
    fn drop(&mut self) {
        let s = self.state.get_mut().unwrap_or_else(|e| e.into_inner());
        // No release inferred from loss of a wrapper.
        for record in s.book.as_mut_slice().iter_mut().flatten() {
            record.grant.retain_unresolved();
            #[cfg(feature = "q0-read-extension")]
            if let Some(attempt) = record.attempt.as_mut() {
                if let Some(grant) = attempt.grant.as_mut() {
                    grant.retain_unresolved();
                }
            }
        }
    }
}

// DRAFT OWNER PRIMITIVE ONLY. The separately planned selector is not active
// in the repository. No positive output transfer, public entrypoint or
// scan-authorization hook exists until the actual qualified owner's
// The extension remains default-off. Qualified static owner invocation binds
// the actual original adapter and issues the only attempt permit.
#[cfg(feature = "q0-read-extension")]
use crate::{context::LocalContext, database_id::InstanceIdentity, SnapshotStamp};
#[cfg(feature = "q0-read-extension")]
use samueldb_resource::{
    AdmissionCheckpoint, AttemptLineage, BufferCustody, ClockState, Deadlines, SyntheticClock,
};

#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Q0AttemptKey {
    parent: ChildId,
    serial: u64,
}
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Q0AttemptPhase {
    Registered,
    Prepared,
    TransferWon,
    Settling,
    Unresolved,
}
#[cfg(feature = "q0-read-extension")]
struct Q0AttemptRecord<'a> {
    key: Q0AttemptKey,
    stamp: SnapshotStamp,
    local: LocalContext,
    class: Q0BindingClass,
    phase: Q0AttemptPhase,
    grant: Option<RequestGrant<'a>>,
    clock_state: ClockState,
    initial_tick: Option<u64>,
    prepared_floor: Option<u64>,
    cancelled: bool,
    cancel_issued: bool,
    transfer_won: bool,
    prepared_lineage: Option<AttemptLineage<'a>>,
    prepared_custody: Option<BufferCustody<'a>>,
    prepared_deadlines: Option<Deadlines>,
    prepared_completion: Option<CompletionEvidence>,
}

/// The sole move-only registration right, borrowing its exact original gate.
/// The holder cannot make a completed result or mint another provider pin.
#[cfg(feature = "q0-read-extension")]
pub(crate) struct Q0Registration<'p, 'a> {
    gate: &'p Gate<'a>,
    identity: InstanceIdentity<'p, 'a>,
    key: Q0AttemptKey,
    stamp: SnapshotStamp,
    local: LocalContext,
    class: Q0BindingClass,
    resolved: bool,
}

/// Private final-gate witness prepared from the one registered attempt,
/// actual static-owner completion, pinned clock and exact chosen escrow.
#[cfg(feature = "q0-read-extension")]
struct Q0Prepared<'p, 'a> {
    key: Q0AttemptKey,
    gate: &'p Gate<'a>,
    clock: &'p SyntheticClock,
    deadlines: Deadlines,
    lineage: AttemptLineage<'a>,
    custody: BufferCustody<'a>,
    class: Q0BindingClass,
    completion: CompletionEvidence,
}

/// Inert synthetic evidence captured from the original prepared/settled
/// attempt. No result values, grant or admission rights are exposed.
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Q0ReleaseWitness {
    child_sequence: u64,
    attempt_sequence: u64,
    stamp: SnapshotStamp,
}
#[cfg(feature = "q0-read-extension")]
impl Q0ReleaseWitness {
    pub const fn child_sequence(self) -> u64 {
        self.child_sequence
    }
    pub const fn attempt_sequence(self) -> u64 {
        self.attempt_sequence
    }
    pub const fn stamp(self) -> SnapshotStamp {
        self.stamp
    }
}
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy)]
enum ReleaseLatchState {
    Idle,
    Armed,
    Reached(Q0ReleaseWitness),
    Released,
    Abandoned,
}
#[cfg(feature = "q0-read-extension")]
struct ReleaseLatch {
    state: Mutex<ReleaseLatchState>,
    change: std::sync::Condvar,
}
#[cfg(feature = "q0-read-extension")]
impl ReleaseLatch {
    const fn new() -> Self {
        Self {
            state: Mutex::new(ReleaseLatchState::Idle),
            change: std::sync::Condvar::new(),
        }
    }
    fn arm(&self) -> Result<()> {
        let mut state = self.state.lock().map_err(|_| unavailable())?;
        if !matches!(*state, ReleaseLatchState::Idle) {
            return Err(denied());
        }
        *state = ReleaseLatchState::Armed;
        Ok(())
    }
    fn wait(&self, wait: std::time::Duration) -> Result<Q0ReleaseWitness> {
        let state = self.state.lock().map_err(|_| unavailable())?;
        let (mut state, _) = self
            .change
            .wait_timeout_while(state, wait, |s| matches!(*s, ReleaseLatchState::Armed))
            .map_err(|_| unavailable())?;
        match *state {
            ReleaseLatchState::Reached(w) => Ok(w),
            ReleaseLatchState::Armed => {
                *state = ReleaseLatchState::Abandoned;
                self.change.notify_all();
                Err(G1vError::refusal(
                    ErrorCode::Deadline,
                    OperationPhase::Admission,
                ))
            }
            _ => Err(denied()),
        }
    }
    fn release(&self) -> Result<()> {
        let mut state = self.state.lock().map_err(|_| unavailable())?;
        if !matches!(*state, ReleaseLatchState::Reached(_)) {
            return Err(denied());
        }
        *state = ReleaseLatchState::Released;
        self.change.notify_all();
        Ok(())
    }
    fn reach(&self, w: Q0ReleaseWitness, wait: std::time::Duration) -> Result<()> {
        let mut state = self.state.lock().map_err(|_| unavailable())?;
        match *state {
            ReleaseLatchState::Idle | ReleaseLatchState::Released => return Ok(()),
            ReleaseLatchState::Armed => {
                *state = ReleaseLatchState::Reached(w);
                self.change.notify_all();
            }
            ReleaseLatchState::Reached(_) => {
                return Err(G1vError::refusal(
                    ErrorCode::Busy,
                    OperationPhase::Admission,
                ))
            }
            ReleaseLatchState::Abandoned => {
                return Err(G1vError::refusal(
                    ErrorCode::Deadline,
                    OperationPhase::Admission,
                ))
            }
        }
        let (mut state, _) = self
            .change
            .wait_timeout_while(state, wait, |s| matches!(*s, ReleaseLatchState::Reached(_)))
            .map_err(|_| unavailable())?;
        match *state {
            ReleaseLatchState::Released => Ok(()),
            ReleaseLatchState::Reached(_) => {
                *state = ReleaseLatchState::Abandoned;
                self.change.notify_all();
                Err(G1vError::refusal(
                    ErrorCode::Deadline,
                    OperationPhase::Admission,
                ))
            }
            _ => Err(unavailable()),
        }
    }
}

/// Host-owned bounded one-shot synthetic observer. Static adapter construction
/// claims it once; no per-operation callback, lock held during transfer, or
/// production clock/qualification evidence.
#[cfg(feature = "q0-read-extension")]
pub struct SyntheticQ0ReleaseObserver {
    claimed: std::sync::atomic::AtomicBool,
    wait: std::time::Duration,
    scan: ReleaseLatch,
    before: ReleaseLatch,
    after: ReleaseLatch,
}
#[cfg(feature = "q0-read-extension")]
impl SyntheticQ0ReleaseObserver {
    pub const fn new(wait: std::time::Duration) -> Self {
        Self {
            claimed: std::sync::atomic::AtomicBool::new(false),
            wait,
            scan: ReleaseLatch::new(),
            before: ReleaseLatch::new(),
            after: ReleaseLatch::new(),
        }
    }
    pub fn claim_binding(&self) -> Result<()> {
        self.claimed
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map(|_| ())
            .map_err(|_| denied())
    }
    /// Host fixture only, pauses an actual bound owner checkpoint after a
    /// private physical member is decoded while its original borrow is live.
    pub fn arm_scan(&self) -> Result<()> {
        self.scan.arm()
    }
    pub fn wait_scan(&self) -> Result<Q0ReleaseWitness> {
        self.scan.wait(self.wait)
    }
    pub fn release_scan(&self) -> Result<()> {
        self.scan.release()
    }
    fn scan_progress(&self, w: Q0ReleaseWitness) -> Result<()> {
        self.scan.reach(w, self.wait)
    }
    pub fn arm_before(&self) -> Result<()> {
        self.before.arm()
    }
    pub fn arm_after(&self) -> Result<()> {
        self.after.arm()
    }
    pub fn wait_before(&self) -> Result<Q0ReleaseWitness> {
        self.before.wait(self.wait)
    }
    pub fn wait_after(&self) -> Result<Q0ReleaseWitness> {
        self.after.wait(self.wait)
    }
    pub fn release_before(&self) -> Result<()> {
        self.before.release()
    }
    pub fn release_after(&self) -> Result<()> {
        self.after.release()
    }
    fn before_transfer(&self, w: Q0ReleaseWitness) -> Result<()> {
        self.before.reach(w, self.wait)
    }
    fn after_transfer(&self, w: Q0ReleaseWitness) -> Result<()> {
        self.after.reach(w, self.wait)
    }
}

/// Ordering observation only; even TransferAlreadyWon does not certify
/// successful settlement, runtime delivery or a durable receipt.
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Q0CancellationObservation {
    AppliedBeforeTransfer,
    TransferAlreadyWon,
}

/// Single-use exact cancellation-only authority for the original admitted
/// attempt. Borrows the database gate, not the read wrapper. Never provides
/// a callback, data access, cleanup, retry, or parent cancellation.
///
/// ```compile_fail
/// use samueldb_core::Q0Cancel;
/// fn clone_cancel<'d,'a>(cancel: &Q0Cancel<'d,'a>) {
///     let _:Q0Cancel<'d,'a> = cancel.clone();
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct Q0Cancel<'d, 'a> {
    gate: &'d Gate<'a>,
    key: Q0AttemptKey,
}
#[cfg(feature = "q0-read-extension")]
impl Q0Cancel<'_, '_> {
    pub fn cancel(self) -> Result<Q0CancellationObservation> {
        self.gate.cancel_q0(self.key)
    }
}

/// Inert, unforgeable exact identity projection of one admitted attempt.
/// This does not grant data access, mutate the attempt, or attest a drain.
#[cfg(feature = "q0-read-extension")]
pub struct Q0AttemptIdentity<'p, 'a> {
    gate: &'p Gate<'a>,
    key: Q0AttemptKey,
    identity: InstanceIdentity<'p, 'a>,
    stamp: SnapshotStamp,
    local: LocalContext,
    class: Q0BindingClass,
}

#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum CompletionEvidence {
    Scan,
    #[cfg(feature = "k1-read-extension")]
    Point(PointResolution),
}
#[cfg(feature = "q0-read-extension")]
impl CompletionEvidence {
    fn matches_class(self, class: Q0BindingClass) -> bool {
        match self {
            Self::Scan => !class.is_point(),
            #[cfg(feature = "k1-read-extension")]
            Self::Point(_) => class.is_point(),
        }
    }
}

/// Inert discriminant supplied by the trusted native point owner after
/// actual typed resolution. Not itself a result, a proof or permission.
#[cfg(feature = "k1-read-extension")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PointResolution {
    Found,
    NotFound,
}

/// Move-only actual original point-resolution witness. No external
/// constructor, data disclosure or standalone drain authority.
/// ```compile_fail
/// use samueldb_core::PointResolved;
/// fn forge_resolution<'p,'a>(r: &PointResolved<'p,'a>) -> PointResolved<'p,'a> { r.clone() }
/// ```
#[cfg(feature = "k1-read-extension")]
#[must_use]
pub struct PointResolved<'p, 'a> {
    identity: Q0AttemptIdentity<'p, 'a>,
    resolution: PointResolution,
    custody: BufferCustody<'a>,
}

/// Separate move-only original point-child drain witness; not scan EOF or
/// evidence of successful point resolution by itself.
/// ```compile_fail
/// use samueldb_core::PointChildDrained;
/// fn forge_drain<'p,'a>(r: &PointChildDrained<'p,'a>) -> PointChildDrained<'p,'a> { r.clone() }
/// ```
#[cfg(feature = "k1-read-extension")]
#[must_use]
pub struct PointChildDrained<'p, 'a> {
    identity: Q0AttemptIdentity<'p, 'a>,
    resolution: PointResolution,
    custody: BufferCustody<'a>,
}

#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum DriveState {
    Unstarted,
    Scanning,
    Drained,
    #[cfg(feature = "k1-read-extension")]
    PointStarted,
    #[cfg(feature = "k1-read-extension")]
    PointResolved,
    #[cfg(feature = "k1-read-extension")]
    PointDrained,
    #[cfg(feature = "k1-read-extension")]
    PointFailedDrained,
    Sealed,
}

/// Sole scoped owner invocation. Constructed only by Core after checking the
/// actual qualified static adapter. The caller never obtains this permit.
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct Q0AttemptPermit<'p, 'a> {
    id: Q0AttemptIdentity<'p, 'a>,
    operation: &'p crate::context::OperationPermit<'p, 'a>,
    clock: &'p SyntheticClock,
    deadlines: Deadlines,
    observer: Option<&'p SyntheticQ0ReleaseObserver>,
    lineage: AttemptLineage<'a>,
    state: DriveState,
    floor: Option<u64>,
}

#[cfg(feature = "q0-read-extension")]
impl<'p, 'a> Q0AttemptPermit<'p, 'a> {
    pub fn stamp(&self) -> SnapshotStamp {
        self.id.stamp
    }
    pub fn identity(&self) -> &InstanceIdentity<'p, 'a> {
        &self.id.identity
    }
    pub fn local(&self) -> LocalContext {
        self.id.local
    }
    pub fn lineage(&self) -> AttemptLineage<'a> {
        self.lineage
    }
    pub fn validate_grant(&self, grant: &RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_grant(grant) {
            return Err(denied());
        }
        Ok(())
    }

    pub fn identity_witness(&self) -> Q0AttemptIdentity<'p, 'a> {
        Q0AttemptIdentity {
            gate: self.id.gate,
            key: self.id.key,
            identity: self.id.identity.project_same_instance(),
            stamp: self.id.stamp,
            local: self.id.local,
            class: self.id.class,
        }
    }
    pub fn is_k1_point_reference(&self) -> bool {
        self.id.class.is_point()
    }
    pub fn is_q0_join_reference(&self) -> bool {
        self.id.class == Q0BindingClass::Join
    }
    pub fn matches_identity(&self, other: &Q0AttemptIdentity<'_, 'a>) -> bool {
        core::ptr::eq(self.id.gate, other.gate)
            && self.id.key == other.key
            && self.id.identity.same_instance(&other.identity)
            && self.id.stamp == other.stamp
            && self.id.local == other.local
            && self.id.class == other.class
    }
    pub fn same_attempt(&self, other: &Q0AttemptPermit<'_, 'a>) -> bool {
        self.matches_identity(&other.id)
    }
    pub(crate) fn matches_fields(
        &self,
        gate: &Gate<'a>,
        child: ChildId,
        identity: &InstanceIdentity<'_, 'a>,
        local: LocalContext,
    ) -> bool {
        core::ptr::eq(self.id.gate, gate)
            && self.id.key.parent == child
            && self.id.identity.same_instance(identity)
            && self.id.local == local
    }
    pub fn matches_operation(&self, operation: &crate::context::OperationPermit<'_, 'a>) -> bool {
        core::ptr::eq(self.operation, operation) && operation.matches_q0(self)
    }
    pub fn validate_current(
        &self,
        operation: &crate::context::OperationPermit<'_, 'a>,
    ) -> Result<()> {
        if !self.matches_operation(operation) || self.state == DriveState::Sealed {
            return Err(denied());
        }
        let mut s = self.id.gate.lock()?;
        if s.state != LifecycleState::Ready
            || s.generation != self.id.key.parent.generation
            || Gate::child(&s, self.id.key.parent)?.state != ChildState::Active
        {
            return Err(unavailable());
        }
        let a = Gate::q0_record(&s, self.id.key)?;
        if a.phase != Q0AttemptPhase::Registered
            || a.stamp != self.id.stamp
            || a.local != self.id.local
            || a.class != self.id.class
        {
            return Err(denied());
        }
        let tick = Gate::q0_observe(&mut s, self.clock)?;
        let a = Gate::q0_record_mut(&mut s, self.id.key)?;
        let result = a.clock_state.check(
            AdmissionCheckpoint {
                authorized: true,
                supported_profile: true,
                observed_tick: Some(tick),
                cancelled: a.cancelled,
            },
            self.deadlines,
        );
        if matches!(&result,Err(e) if e.code()==ErrorCode::Unavailable) {
            Gate::set_fenced(&mut s, LifecycleState::Unavailable);
        }
        result
    }
    pub fn mark_scan_started(&mut self) -> Result<()> {
        if self.id.class.is_point() || self.state != DriveState::Unstarted {
            return Err(denied());
        }
        self.validate_current(self.operation)?;
        self.state = DriveState::Scanning;
        Ok(())
    }
    /// Called only from the reviewed bound owner after real physical
    /// progress. Host fixture latch carries no row/metadata and executes
    /// outside both owner and Core gates; no caller-supplied callback.
    pub fn observe_scan_progress(&self) -> Result<()> {
        if self.id.class.is_point() || self.state != DriveState::Scanning {
            return Err(denied());
        }
        self.validate_current(self.operation)?;
        if let Some(observer) = self.observer {
            let observed = observer.scan_progress(Q0ReleaseWitness {
                child_sequence: self.id.key.parent.sequence,
                attempt_sequence: self.id.key.serial,
                stamp: self.id.stamp,
            });
            // The synthetic wait is not the authority decision. Even a latch
            // failure must yield to the actual current clock/cancellation.
            self.validate_current(self.operation)?;
            observed?;
        }
        Ok(())
    }
    /// The actual bound Transaction owner may attest that this original scan
    /// was positively drained (or no borrow was retained). No result can seal
    /// without a provider-observed floor after this drain.
    pub fn mark_drained(&mut self) -> Result<()> {
        if self.id.class.is_point() || self.state != DriveState::Scanning {
            return Err(denied());
        }
        self.state = DriveState::Drained;
        Ok(())
    }
    pub fn mark_drained_at(&mut self, tick: u64) -> Result<()> {
        self.mark_drained()?;
        self.floor = Some(tick);
        Ok(())
    }
    pub fn seal<T>(
        &mut self,
        candidate: ChargedBuffer<'a, T>,
    ) -> core::result::Result<Q0Staged<'a, T>, (G1vError, ChargedBuffer<'a, T>)> {
        if self.id.class.is_point()
            || self.state != DriveState::Drained
            || self.floor.is_none()
            || !self.lineage.matches_buffer(&candidate)
        {
            return Err((denied(), candidate));
        }
        Ok(self.seal_completed(candidate, CompletionEvidence::Scan))
    }

    fn seal_completed<T>(
        &mut self,
        candidate: ChargedBuffer<'a, T>,
        completion: CompletionEvidence,
    ) -> Q0Staged<'a, T> {
        self.state = DriveState::Sealed;
        Q0Staged {
            key: self.id.key,
            class: self.id.class,
            completion,
            custody: candidate.custody(),
            candidate,
        }
    }

    /// Mark the one private native point child outstanding; no scan
    /// progress, second point start or success witness can be fabricated.
    #[cfg(feature = "k1-read-extension")]
    pub fn mark_point_started(&mut self) -> Result<()> {
        if !self.id.class.is_point() || self.state != DriveState::Unstarted {
            return Err(denied());
        }
        self.validate_current(self.operation)?;
        self.state = DriveState::PointStarted;
        Ok(())
    }

    /// Called only by the exact bound point owner after genuine Found or
    /// authorized NotFound and key/type/cut evidence. Binds the exact
    /// private result buffer; the witness never exposes payload.
    #[cfg(feature = "k1-read-extension")]
    pub fn attest_point_resolved<T>(
        &mut self,
        resolution: PointResolution,
        candidate: &ChargedBuffer<'a, T>,
    ) -> Result<PointResolved<'p, 'a>> {
        if !self.id.class.is_point()
            || self.state != DriveState::PointStarted
            || !self.lineage.matches_buffer(candidate)
        {
            return Err(denied());
        }
        self.validate_current(self.operation)?;
        self.state = DriveState::PointResolved;
        Ok(PointResolved {
            identity: self.identity_witness(),
            resolution,
            custody: candidate.custody(),
        })
    }

    /// Separate exact point-child drain after real checked original child
    /// closure. Cleanup remains attestable after cancellation; the final
    /// same original gate independently decides publication.
    #[cfg(feature = "k1-read-extension")]
    pub fn attest_point_child_drained(
        &mut self,
        resolved: &PointResolved<'_, 'a>,
        tick: u64,
    ) -> Result<PointChildDrained<'p, 'a>> {
        if !self.id.class.is_point()
            || self.state != DriveState::PointResolved
            || !self.matches_identity(&resolved.identity)
        {
            return Err(denied());
        }
        self.state = DriveState::PointDrained;
        self.floor = Some(tick);
        Ok(PointChildDrained {
            identity: self.identity_witness(),
            resolution: resolved.resolution,
            custody: resolved.custody,
        })
    }

    /// Explicit positive cleanup of failed or refused private point child.
    /// Not a success proof; never converts refusal or uncertainty to NotFound.
    #[cfg(feature = "k1-read-extension")]
    pub fn mark_point_failed_drained(&mut self) -> Result<()> {
        if !self.id.class.is_point()
            || !matches!(
                self.state,
                DriveState::PointStarted | DriveState::PointResolved | DriveState::PointDrained
            )
        {
            return Err(denied());
        }
        self.state = DriveState::PointFailedDrained;
        self.floor = None;
        Ok(())
    }

    /// Consume the two distinct actual point witnesses for this exact
    /// original child, selected branch, lineage and result custody.
    #[cfg(feature = "k1-read-extension")]
    pub fn seal_point<T>(
        &mut self,
        resolved: PointResolved<'_, 'a>,
        drained: PointChildDrained<'_, 'a>,
        candidate: ChargedBuffer<'a, T>,
    ) -> core::result::Result<Q0Staged<'a, T>, (G1vError, ChargedBuffer<'a, T>)> {
        if !self.id.class.is_point()
            || self.state != DriveState::PointDrained
            || self.floor.is_none()
            || !self.matches_identity(&resolved.identity)
            || !self.matches_identity(&drained.identity)
            || resolved.resolution != drained.resolution
            || !self.lineage.matches_buffer(&candidate)
            || !resolved.custody.matches(&candidate)
            || !drained.custody.matches(&candidate)
        {
            return Err((denied(), candidate));
        }
        Ok(self.seal_completed(candidate, CompletionEvidence::Point(resolved.resolution)))
    }

    pub(crate) fn known_clean(&self) -> bool {
        match self.state {
            DriveState::Scanning => false,
            #[cfg(feature = "k1-read-extension")]
            DriveState::PointStarted | DriveState::PointResolved => false,
            _ => true,
        }
    }
}

/// One unpublished, move-only result from the qualified static invocation.
/// No accessor exposes staged backing; only Core can move it to the receiver.
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct Q0Staged<'a, T> {
    key: Q0AttemptKey,
    class: Q0BindingClass,
    completion: CompletionEvidence,
    custody: BufferCustody<'a>,
    candidate: ChargedBuffer<'a, T>,
}

#[cfg(feature = "q0-read-extension")]
impl<'a> Gate<'a> {
    /// Called only by the internal owner permit seam after qualification.
    /// Registration alone neither opens a scan nor authenticates semantic scope.
    pub(crate) fn reserve_q0_registration<'p>(
        &'p self,
        parent: ChildId,
        identity: InstanceIdentity<'p, 'a>,
        stamp: SnapshotStamp,
        local: LocalContext,
        class: Q0BindingClass,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Q0Registration<'p, 'a>> {
        // Inline slot in existing charged child book. Charge separate owned
        // lifetime obligation, as with the underlying child. No new allocation.
        if !self.lock()?.book.same_ledger(grant) {
            return Err(denied());
        }
        let bytes =
            u64::try_from(core::mem::size_of::<Q0AttemptRecord<'_>>()).map_err(|_| overflow())?;
        let hold = grant.split(Quantities::ZERO.with(Dimension::RetainedBytes, bytes))?;
        let mut s = self.lock()?;
        if s.state != LifecycleState::Ready || s.generation != parent.generation {
            return Err(unavailable());
        }
        let c = Self::child(&s, parent)?;
        if c.state != ChildState::Active {
            return Err(denied());
        }
        if c.attempt.is_some() {
            return Err(G1vError::refusal(
                ErrorCode::Busy,
                OperationPhase::Admission,
            ));
        }
        let serial = s.next_attempt.checked_add(1).ok_or_else(overflow)?;
        let key = Q0AttemptKey { parent, serial };
        let child = s.book.as_mut_slice()[parent.slot]
            .as_mut()
            .ok_or_else(denied)?;
        child.last_q0_transfer = None;
        child.attempt = Some(Q0AttemptRecord {
            key,
            stamp,
            local,
            class,
            phase: Q0AttemptPhase::Registered,
            grant: Some(hold),
            clock_state: ClockState::new(),
            initial_tick: None,
            prepared_floor: None,
            cancelled: false,
            cancel_issued: false,
            transfer_won: false,
            prepared_lineage: None,
            prepared_custody: None,
            prepared_deadlines: None,
            prepared_completion: None,
        });
        s.next_attempt = serial;
        Ok(Q0Registration {
            gate: self,
            identity,
            key,
            stamp,
            local,
            class,
            resolved: false,
        })
    }
    fn q0_record<'s>(s: &'s State<'a>, key: Q0AttemptKey) -> Result<&'s Q0AttemptRecord<'a>> {
        let a = Self::child(s, key.parent)?
            .attempt
            .as_ref()
            .ok_or_else(denied)?;
        if a.key != key {
            return Err(denied());
        }
        Ok(a)
    }
    fn q0_record_mut<'s>(
        s: &'s mut State<'a>,
        key: Q0AttemptKey,
    ) -> Result<&'s mut Q0AttemptRecord<'a>> {
        Self::q0_record(s, key)?;
        s.book.as_mut_slice()[key.parent.slot]
            .as_mut()
            .and_then(|c| c.attempt.as_mut())
            .ok_or_else(denied)
    }
    // Shared monotonic floor across all attempts on this same Core owner.
    // Only actual current clock loads update the floor; a provider's earlier
    // authenticated floor may legitimately precede another live attempt.
    fn q0_observe(s: &mut State<'a>, clock: &SyntheticClock) -> Result<u64> {
        let current = clock.tick();
        let result = match current {
            Some(tick) if s.q0_last_tick.is_none_or(|last| tick >= last) => Ok(tick),
            Some(_) => Err(G1vError::clock_regressed(OperationPhase::Admission)),
            None => Err(G1vError::clock_unavailable(OperationPhase::Admission)),
        };
        match result {
            Ok(tick) => {
                s.q0_last_tick = Some(tick);
                Ok(tick)
            }
            Err(e) => {
                Self::set_fenced(s, LifecycleState::Unavailable);
                Err(e)
            }
        }
    }
    /// Issue once from the exact counted registration. The handle may
    /// outlive the read borrow, but cannot affect another child/attempt.
    pub(crate) fn issue_q0_cancel<'d>(
        &'d self,
        registration: &Q0Registration<'_, 'a>,
    ) -> Result<Q0Cancel<'d, 'a>> {
        if !core::ptr::eq(self, registration.gate) {
            return Err(denied());
        }
        let mut s = self.lock()?;
        if s.state != LifecycleState::Ready || s.generation != registration.key.parent.generation {
            return Err(unavailable());
        }
        let a = Self::q0_record_mut(&mut s, registration.key)?;
        if a.phase != Q0AttemptPhase::Registered || a.cancel_issued {
            return Err(denied());
        }
        a.cancel_issued = true;
        Ok(Q0Cancel {
            gate: self,
            key: registration.key,
        })
    }
    fn cancel_q0(&self, key: Q0AttemptKey) -> Result<Q0CancellationObservation> {
        let mut s = self.lock()?;
        let child = Self::child(&s, key.parent)?;
        if child.last_q0_transfer == Some(key) {
            return Ok(Q0CancellationObservation::TransferAlreadyWon);
        }
        let a = Self::q0_record(&s, key)?;
        if !a.cancel_issued {
            return Err(denied());
        }
        if a.transfer_won {
            return Ok(Q0CancellationObservation::TransferAlreadyWon);
        }
        if s.state != LifecycleState::Ready
            || s.generation != key.parent.generation
            || child.state != ChildState::Active
        {
            return Err(unavailable());
        }
        if !matches!(
            a.phase,
            Q0AttemptPhase::Registered | Q0AttemptPhase::Prepared
        ) || a.cancelled
        {
            return Err(denied());
        }
        Self::q0_record_mut(&mut s, key)?.cancelled = true;
        Ok(Q0CancellationObservation::AppliedBeforeTransfer)
    }
    fn q0_unresolved(&self, key: Q0AttemptKey) {
        if let Ok(mut s) = self.lock() {
            if let Ok(a) = Self::q0_record_mut(&mut s, key) {
                a.phase = Q0AttemptPhase::Unresolved;
                Self::set_fenced(&mut s, LifecycleState::Unavailable);
            }
        }
    }
}

#[cfg(feature = "q0-read-extension")]
impl<'p, 'a> Q0Registration<'p, 'a> {
    #[cfg(all(test, feature = "g1-v"))]
    pub(crate) fn validate_registered(
        &self,
        gate: &Gate<'a>,
        parent: ChildId,
        identity: &InstanceIdentity<'_, 'a>,
        stamp: SnapshotStamp,
        local: LocalContext,
    ) -> Result<()> {
        if !core::ptr::eq(self.gate, gate)
            || !self.identity.same_instance(identity)
            || self.key.parent != parent
            || self.stamp != stamp
            || self.local != local
        {
            return Err(denied());
        }
        let s = gate.lock()?;
        if s.state != LifecycleState::Ready || s.generation != parent.generation {
            return Err(unavailable());
        }
        let a = Gate::q0_record(&s, self.key)?;
        if a.phase != Q0AttemptPhase::Registered
            || a.stamp != stamp
            || a.local != local
            || a.class != self.class
            || a.grant.is_none()
        {
            return Err(denied());
        }
        Ok(())
    }

    pub(crate) fn make_attempt<'o>(
        &self,
        operation: &'o crate::context::OperationPermit<'p, 'a>,
        binding: &crate::database::Q0Binding<'p>,
        lineage: AttemptLineage<'a>,
    ) -> Q0AttemptPermit<'o, 'a>
    where
        'p: 'o,
    {
        Q0AttemptPermit {
            id: Q0AttemptIdentity {
                gate: self.gate,
                key: self.key,
                identity: self.identity.project_same_instance(),
                stamp: self.stamp,
                local: self.local,
                class: self.class,
            },
            operation,
            clock: binding.clock(),
            deadlines: binding.deadlines(),
            observer: binding.observer(),
            lineage,
            state: DriveState::Unstarted,
            floor: None,
        }
    }

    pub(crate) fn check_binding(&self, binding: &crate::database::Q0Binding<'p>) -> Result<()> {
        if binding.stamp() != self.stamp || binding.class() != self.class {
            return Err(denied());
        }
        let mut s = self.gate.lock()?;
        if s.state != LifecycleState::Ready
            || s.generation != self.key.parent.generation
            || Gate::child(&s, self.key.parent)?.state != ChildState::Active
        {
            return Err(unavailable());
        }
        let tick = Gate::q0_observe(&mut s, binding.clock())?;
        if tick < binding.observed_tick() {
            Gate::set_fenced(&mut s, LifecycleState::Unavailable);
            return Err(G1vError::clock_regressed(OperationPhase::Admission));
        }
        let a = Gate::q0_record_mut(&mut s, self.key)?;
        if a.class != self.class {
            return Err(denied());
        }
        let result = a.clock_state.check(
            AdmissionCheckpoint {
                authorized: true,
                supported_profile: true,
                observed_tick: Some(tick),
                cancelled: a.cancelled,
            },
            binding.deadlines(),
        );
        if result.is_ok() {
            a.initial_tick = Some(tick);
        }
        if matches!(&result,Err(e) if e.code()==ErrorCode::Unavailable) {
            Gate::set_fenced(&mut s, LifecycleState::Unavailable);
        }
        result
    }

    /// The trusted adapter already proved actual full scan and drain. Bind its
    /// particular output ticket and actual last provider tick to this exact
    /// registration; under the later gate a fresh shared-cell read still runs.
    pub(crate) fn finish<T>(
        self,
        attempt: Q0AttemptPermit<'_, 'a>,
        staged: Q0Staged<'a, T>,
        binding: &crate::database::Q0Binding<'p>,
        dispose: impl FnOnce(ChargedBuffer<'a, T>) -> Result<()>,
    ) -> Result<ChargedBuffer<'a, T>> {
        if attempt.state != DriveState::Sealed
            || self.key != staged.key
            || self.class != staged.class
            || self.class != attempt.id.class
            || self.class != binding.class()
            || !staged.completion.matches_class(self.class)
            || !core::ptr::eq(self.gate, attempt.id.gate)
            || self.key != attempt.id.key
            || !self.identity.same_instance(&attempt.id.identity)
            || self.stamp != attempt.id.stamp
            || self.local != attempt.id.local
            || !attempt.lineage.matches_buffer(&staged.candidate)
            || !staged.custody.matches(&staged.candidate)
        {
            let cleanup = dispose(staged.candidate);
            if cleanup.is_err() {
                return Err(unavailable());
            }
            if attempt.known_clean() {
                self.cancel_unstarted()?;
            }
            return Err(denied());
        }
        let Some(floor) = attempt.floor else {
            dispose(staged.candidate)?;
            self.cancel_unstarted()?;
            return Err(denied());
        };
        let prepared = Q0Prepared {
            key: self.key,
            gate: self.gate,
            clock: binding.clock(),
            deadlines: binding.deadlines(),
            lineage: attempt.lineage,
            custody: staged.custody,
            class: self.class,
            completion: staged.completion,
        };
        let check = (|| -> Result<()> {
            let mut s = self.gate.lock()?;
            // Finish may race close. Record remains counted; on known clean
            // refusal, detach the held candidate outside the gate.
            if s.state != LifecycleState::Ready || s.generation != self.key.parent.generation {
                Err(unavailable())
            } else {
                let a = Gate::q0_record_mut(&mut s, self.key)?;
                if a.phase != Q0AttemptPhase::Registered
                    || a.initial_tick.is_none()
                    || a.class != self.class
                {
                    Err(denied())
                } else if a.initial_tick.is_some_and(|init| floor < init) {
                    Gate::set_fenced(&mut s, LifecycleState::Unavailable);
                    Err(G1vError::clock_regressed(OperationPhase::Admission))
                } else {
                    a.prepared_floor = Some(floor);
                    a.prepared_lineage = Some(attempt.lineage);
                    a.prepared_custody = Some(staged.custody);
                    a.prepared_deadlines = Some(binding.deadlines());
                    a.prepared_completion = Some(staged.completion);
                    a.phase = Q0AttemptPhase::Prepared;
                    Ok(())
                }
            }
        })();
        if let Err(e) = check {
            dispose(staged.candidate)?;
            self.cancel_unstarted()?;
            return Err(e);
        }
        let witness = Q0ReleaseWitness {
            child_sequence: self.key.parent.sequence,
            attempt_sequence: self.key.serial,
            stamp: self.stamp,
        };
        if let Some(observer) = binding.observer() {
            // Refuse already stale/cancelled attempt before exposing even an
            // inert witness. This is check-only; no candidate movement.
            let eligible = self.check_prepared_only(&prepared, &staged.candidate);
            let observed = match eligible {
                Err(e) => Err(e),
                Ok(()) => match observer.before_transfer(witness) {
                    Ok(()) => Ok(()),
                    Err(latch) => match self.check_prepared_only(&prepared, &staged.candidate) {
                        Err(current) => Err(current),
                        Ok(()) => Err(latch),
                    },
                },
            };
            if let Err(e) = observed {
                dispose(staged.candidate)?;
                self.settle_phase(Q0AttemptPhase::Prepared)?;
                return Err(e);
            }
        }
        let mut escrow = Some(staged.candidate);
        match self.take_prepared(&prepared, &mut escrow) {
            Ok(candidate) => {
                // Positive public result requires known registration settlement.
                // Failure fences and disposes this still-private candidate.
                if let Err(e) = self.settle_transferred() {
                    dispose(candidate)?;
                    return Err(e);
                }
                if let Some(observer) = binding.observer() {
                    // Observation follows known settlement; timeout cannot
                    // retrospectively revoke the already-won value.
                    let _ = observer.after_transfer(witness);
                }
                Ok(candidate)
            }
            Err(e) => {
                let candidate = escrow.take().ok_or_else(unavailable)?;
                dispose(candidate)?;
                self.settle_phase(Q0AttemptPhase::Prepared)?;
                Err(e)
            }
        }
    }

    /// Private final gate primitive; callers cannot construct Q0Prepared.
    /// A current shared-clock load occurs inside the same gate that orders
    /// cancellation, parent closure and candidate movement. On refusal the
    /// original escrow remains intact outside the gate.
    fn take_prepared<T>(
        &self,
        prepared: &Q0Prepared<'p, 'a>,
        escrow: &mut Option<ChargedBuffer<'a, T>>,
    ) -> Result<ChargedBuffer<'a, T>> {
        let mut s = self.gate.lock()?;
        let candidate = escrow.as_ref().ok_or_else(denied)?;
        self.check_prepared_locked(&mut s, prepared, candidate)?;
        let a = Gate::q0_record_mut(&mut s, self.key)?;
        // No allocation, foreign calls or value destructor: move the sole
        // complete value out exactly once while the owner phase changes.
        let candidate = escrow.take().ok_or_else(denied)?;
        a.phase = Q0AttemptPhase::TransferWon;
        a.transfer_won = true;
        Ok(candidate)
    }

    // The same checked eligibility path is used with or without a transfer.
    // No output movement or phase mutation occurs on this check-only path.
    fn check_prepared_only<T>(
        &self,
        prepared: &Q0Prepared<'p, 'a>,
        candidate: &ChargedBuffer<'a, T>,
    ) -> Result<()> {
        let mut s = self.gate.lock()?;
        self.check_prepared_locked(&mut s, prepared, candidate)
    }
    fn check_prepared_locked<T>(
        &self,
        s: &mut State<'a>,
        prepared: &Q0Prepared<'p, 'a>,
        candidate: &ChargedBuffer<'a, T>,
    ) -> Result<()> {
        if prepared.key != self.key
            || !core::ptr::eq(prepared.gate, self.gate)
            || prepared.class != self.class
            || !prepared.completion.matches_class(self.class)
        {
            return Err(denied());
        }
        if !prepared.lineage.matches_buffer(candidate) || !prepared.custody.matches(candidate) {
            return Err(denied());
        }
        if s.state != LifecycleState::Ready
            || s.generation != self.key.parent.generation
            || Gate::child(s, self.key.parent)?.state != ChildState::Active
        {
            return Err(unavailable());
        }
        let a = Gate::q0_record(s, self.key)?;
        if a.phase != Q0AttemptPhase::Prepared
            || a.stamp != self.stamp
            || a.local != self.local
            || a.class != self.class
            || a.prepared_completion != Some(prepared.completion)
            || a.grant.is_none()
            || !a
                .prepared_lineage
                .is_some_and(|m| m.matches_buffer(candidate))
            || !a.prepared_custody.is_some_and(|m| m.matches(candidate))
            || a.prepared_deadlines != Some(prepared.deadlines)
        {
            return Err(denied());
        }
        let floor = a.prepared_floor.ok_or_else(unavailable)?;
        let tick = Gate::q0_observe(s, prepared.clock)?;
        if tick < floor {
            Gate::set_fenced(s, LifecycleState::Unavailable);
            return Err(G1vError::clock_regressed(OperationPhase::Admission));
        }
        let a = Gate::q0_record_mut(s, self.key)?;
        let result = a.clock_state.check(
            AdmissionCheckpoint {
                authorized: true,
                supported_profile: true,
                observed_tick: Some(tick),
                cancelled: a.cancelled,
            },
            prepared.deadlines,
        );
        if let Err(error) = result {
            if error.code() == ErrorCode::Unavailable {
                Gate::set_fenced(s, LifecycleState::Unavailable);
            }
            return Err(error);
        }
        Ok(())
    }

    // Settlement of an already-transferred result cannot recall the receiver's
    // custody. The grant is detached before invoking Resource settlement.
    fn settle_transferred(self) -> Result<()> {
        self.settle_phase(Q0AttemptPhase::TransferWon)
    }

    /// Settle a registered attempt only after Core knows no physical child
    /// opened or the actual bound owner positively drained it.
    /// No success value/transfer witness may be derived from this cleanup.
    pub(crate) fn cancel_unstarted(self) -> Result<()> {
        self.settle_phase(Q0AttemptPhase::Registered)
    }

    fn settle_phase(mut self, expected: Q0AttemptPhase) -> Result<()> {
        let grant = {
            let mut s = self.gate.lock()?;
            let a = Gate::q0_record_mut(&mut s, self.key)?;
            if a.phase != expected {
                return Err(denied());
            }
            let grant = a.grant.take().ok_or_else(unavailable)?;
            a.phase = Q0AttemptPhase::Settling;
            grant
        };
        let settled = grant.release_checked();
        let mut s = self.gate.lock()?;
        let a = Gate::q0_record_mut(&mut s, self.key)?;
        if settled.is_err() || a.phase != Q0AttemptPhase::Settling {
            a.phase = Q0AttemptPhase::Unresolved;
            Gate::set_fenced(&mut s, LifecycleState::Unavailable);
            return Err(unavailable());
        }
        let child = s.book.as_mut_slice()[self.key.parent.slot]
            .as_mut()
            .ok_or_else(denied)?;
        if expected == Q0AttemptPhase::TransferWon {
            child.last_q0_transfer = Some(self.key);
        }
        child.attempt = None;
        self.resolved = true;
        Ok(())
    }
}
#[cfg(feature = "q0-read-extension")]
impl Drop for Q0Registration<'_, '_> {
    fn drop(&mut self) {
        if !self.resolved {
            self.gate.q0_unresolved(self.key);
        }
    }
}

#[cfg(all(test, feature = "q0-read-extension"))]
mod q0_gate_tests {
    use super::*;
    use crate::{
        context::{Namespace, SyntheticPrincipal},
        database_id::DatabaseId,
    };
    use samueldb_registry::{LocalScope, Registry};
    use samueldb_resource::{Estimate, ResourceLedger};

    fn budget() -> Quantities {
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

    // Only fixture code pretends an external owner proved scan/drain; no
    // production code may manufacture this witness. The gate compares real
    // precharged vector identity and observes the real injected clock cell.
    fn prepare<'p, 'a>(
        registration: &Q0Registration<'p, 'a>,
        clock: &'p SyntheticClock,
        ledger: &'a ResourceLedger,
    ) -> (
        Q0Prepared<'p, 'a>,
        ChargedBuffer<'a, Vec<u64>>,
        ChargedBuffer<'a, Vec<u64>>,
    ) {
        let (mut attempt, lineage) = grant(ledger)
            .split_attempt(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 64)
                    .with(Dimension::RetainedBytes, 64),
            )
            .unwrap();
        let mut candidate = attempt.try_retained_vector::<u64>(2).unwrap();
        candidate.try_push_owned(99).unwrap();
        let sibling = attempt.try_retained_vector::<u64>(2).unwrap();
        let prepared = Q0Prepared {
            key: registration.key,
            gate: registration.gate,
            clock,
            deadlines: Deadlines::from_relative(1, 9, None).unwrap(),
            lineage,
            custody: candidate.custody(),
            class: registration.class,
            completion: CompletionEvidence::Scan,
        };
        let mut s = registration.gate.lock().unwrap();
        let a = Gate::q0_record_mut(&mut s, registration.key).unwrap();
        a.clock_state
            .check(
                AdmissionCheckpoint {
                    authorized: true,
                    supported_profile: true,
                    observed_tick: clock.tick(),
                    cancelled: false,
                },
                prepared.deadlines,
            )
            .unwrap();
        a.initial_tick = clock.tick();
        a.prepared_floor = clock.tick();
        a.prepared_lineage = Some(lineage);
        a.prepared_custody = Some(candidate.custody());
        a.prepared_deadlines = Some(prepared.deadlines);
        a.prepared_completion = Some(CompletionEvidence::Scan);
        a.phase = Q0AttemptPhase::Prepared;
        (prepared, candidate, sibling)
    }

    #[cfg(feature = "k1-read-extension")]
    #[test]
    fn point_witnesses_are_disjoint_and_original_gate_orders_transfer() {
        for variant in 0..6 {
            let ledger = ResourceLedger::new(budget());
            let registry = Registry::new(grant(&ledger), 2).unwrap();
            let view = registry.view().unwrap();
            let local = LocalContext::new(
                SyntheticPrincipal::from_host_label([1; 16]).unwrap(),
                LocalScope::from_reviewed_label([2; 16]),
                Namespace::Main,
                3,
            );
            let identity =
                InstanceIdentity::new(&view, DatabaseId::from_lease_sequence(1), local.scope());
            let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
            let parent = gate.reserve_child(&mut grant(&ledger)).unwrap();
            gate.activate(parent).unwrap();
            let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
            let baseline = ledger.snapshot().unwrap().held();
            let permit = crate::context::OperationPermit::new(
                identity.project_same_instance(),
                local,
                crate::context::PortPhase::Read,
                &gate,
                parent,
                budget(),
            );
            let clock = SyntheticClock::new(1);
            let binding = crate::Q0Binding::from_point_owner(
                stamp,
                &clock,
                Deadlines::from_relative(1, 100, None).unwrap(),
                1,
            );
            let registration = gate
                .reserve_q0_registration(
                    parent,
                    identity.project_same_instance(),
                    stamp,
                    local,
                    Q0BindingClass::Point,
                    &mut grant(&ledger),
                )
                .unwrap();
            registration.check_binding(&binding).unwrap();
            let mut cancel = Some(gate.issue_q0_cancel(&registration).unwrap());
            let (mut held, lineage) = grant(&ledger)
                .split_attempt(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, 64)
                        .with(Dimension::RetainedBytes, 64),
                )
                .unwrap();
            let mut candidate = held.try_retained_vector::<u64>(2).unwrap();
            if variant != 1 {
                candidate.try_push_owned(42).unwrap();
            }
            let sibling = held.try_retained_vector::<u64>(2).unwrap();
            held.release_checked().unwrap();
            let mut attempt = registration.make_attempt(&permit, &binding, lineage);
            assert!(attempt.is_k1_point_reference());
            assert!(!attempt.is_q0_join_reference());
            assert_eq!(
                attempt.mark_scan_started().unwrap_err().code(),
                ErrorCode::Denied
            );
            attempt.mark_point_started().unwrap();
            assert!(!attempt.known_clean()); // no evidence of physical child closure yet
            assert_eq!(
                attempt.mark_point_started().unwrap_err().code(),
                ErrorCode::Denied
            );
            assert_eq!(
                attempt.mark_drained_at(1).unwrap_err().code(),
                ErrorCode::Denied
            );
            let branch = if variant == 1 {
                PointResolution::NotFound
            } else {
                PointResolution::Found
            };
            let resolved = attempt.attest_point_resolved(branch, &candidate).unwrap();
            assert!(!attempt.known_clean());
            assert!(
                matches!(attempt.attest_point_resolved(branch,&candidate),Err(e) if e.code()==ErrorCode::Denied)
            );
            // Scan seal never substitutes for PointChildDrained.
            let candidate = match attempt.seal(candidate) {
                Err((e, b)) => {
                    assert_eq!(e.code(), ErrorCode::Denied);
                    b
                }
                Ok(_) => panic!("scan forged point success"),
            };
            if variant == 5 {
                // Positive checked cleanup of a failed point cannot seal success.
                attempt.mark_point_failed_drained().unwrap();
                assert!(attempt.known_clean());
                drop(resolved);
                candidate.release_checked().unwrap();
                sibling.release_checked().unwrap();
                registration.cancel_unstarted().unwrap();
            } else {
                let drain = attempt.attest_point_child_drained(&resolved, 1).unwrap();
                assert!(attempt.known_clean());
                assert!(
                    matches!(attempt.attest_point_child_drained(&resolved,1),Err(e) if e.code()==ErrorCode::Denied)
                );
                if variant == 4 {
                    // Same lineage is insufficient; custody must match exact
                    // candidate selected by both witnesses.
                    match attempt.seal_point(resolved, drain, sibling) {
                        Err((e, b)) => {
                            assert_eq!(e.code(), ErrorCode::Denied);
                            b.release_checked().unwrap();
                        }
                        Ok(_) => panic!("sibling custody accepted"),
                    }
                    candidate.release_checked().unwrap();
                    attempt.mark_point_failed_drained().unwrap();
                    registration.cancel_unstarted().unwrap();
                } else {
                    sibling.release_checked().unwrap();
                    let staged = attempt.seal_point(resolved, drain, candidate).ok().unwrap();
                    if variant == 2 {
                        assert_eq!(
                            cancel.take().unwrap().cancel().unwrap(),
                            Q0CancellationObservation::AppliedBeforeTransfer
                        );
                    } else if variant == 3 {
                        clock.observe(None);
                    }
                    let result = registration.finish(
                        attempt,
                        staged,
                        &binding,
                        ChargedBuffer::release_checked,
                    );
                    if variant == 0 || variant == 1 {
                        let result = result.unwrap();
                        assert_eq!(
                            result.as_slice(),
                            if variant == 0 { &[42][..] } else { &[] }
                        );
                        assert_eq!(
                            cancel.take().unwrap().cancel().unwrap(),
                            Q0CancellationObservation::TransferAlreadyWon
                        );
                        assert_ne!(ledger.snapshot().unwrap().held(), baseline);
                        result.release_checked().unwrap();
                    } else {
                        assert!(
                            matches!(result,Err(e) if e.code()==if variant==2 {ErrorCode::Cancelled} else {ErrorCode::Unavailable})
                        );
                    }
                }
            }
            assert_eq!(ledger.snapshot().unwrap().held(), baseline);
            gate.finish_child(parent).unwrap();
        }
    }

    #[cfg(feature = "k1-read-extension")]
    #[test]
    fn point_witnesses_cannot_rebind_to_successor_attempt_in_same_parent() {
        let ledger = ResourceLedger::new(budget());
        let registry = Registry::new(grant(&ledger), 2).unwrap();
        let view = registry.view().unwrap();
        let local = LocalContext::new(
            SyntheticPrincipal::from_host_label([1; 16]).unwrap(),
            LocalScope::from_reviewed_label([2; 16]),
            Namespace::Main,
            3,
        );
        let identity =
            InstanceIdentity::new(&view, DatabaseId::from_lease_sequence(1), local.scope());
        let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
        let parent = gate.reserve_child(&mut grant(&ledger)).unwrap();
        gate.activate(parent).unwrap();
        let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
        let baseline = ledger.snapshot().unwrap().held();
        let permit = crate::context::OperationPermit::new(
            identity.project_same_instance(),
            local,
            crate::context::PortPhase::Read,
            &gate,
            parent,
            budget(),
        );
        let clock = SyntheticClock::new(1);
        let binding = crate::Q0Binding::from_point_owner(
            stamp,
            &clock,
            Deadlines::from_relative(1, 100, None).unwrap(),
            1,
        );
        let registration = gate
            .reserve_q0_registration(
                parent,
                identity.project_same_instance(),
                stamp,
                local,
                Q0BindingClass::Point,
                &mut grant(&ledger),
            )
            .unwrap();
        registration.check_binding(&binding).unwrap();
        let (mut held, lineage) = grant(&ledger)
            .split_attempt(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 64)
                    .with(Dimension::RetainedBytes, 64),
            )
            .unwrap();
        let candidate = held.try_retained_vector::<u64>(2).unwrap();
        held.release_checked().unwrap();
        let mut attempt = registration.make_attempt(&permit, &binding, lineage);
        attempt.mark_point_started().unwrap();
        let old_resolved = attempt
            .attest_point_resolved(PointResolution::NotFound, &candidate)
            .unwrap();
        let old_drained = attempt
            .attest_point_child_drained(&old_resolved, 1)
            .unwrap();
        candidate.release_checked().unwrap();
        attempt.mark_point_failed_drained().unwrap();
        registration.cancel_unstarted().unwrap();
        let registration = gate
            .reserve_q0_registration(
                parent,
                identity.project_same_instance(),
                stamp,
                local,
                Q0BindingClass::Point,
                &mut grant(&ledger),
            )
            .unwrap();
        registration.check_binding(&binding).unwrap();
        let (mut held, lineage) = grant(&ledger)
            .split_attempt(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 64)
                    .with(Dimension::RetainedBytes, 64),
            )
            .unwrap();
        let candidate = held.try_retained_vector::<u64>(2).unwrap();
        held.release_checked().unwrap();
        let mut attempt = registration.make_attempt(&permit, &binding, lineage);
        attempt.mark_point_started().unwrap();
        let fresh = attempt
            .attest_point_resolved(PointResolution::NotFound, &candidate)
            .unwrap();
        assert!(
            matches!(attempt.attest_point_child_drained(&old_resolved,1),Err(e) if e.code()==ErrorCode::Denied)
        );
        let fresh_drain = attempt.attest_point_child_drained(&fresh, 1).unwrap();
        match attempt.seal_point(old_resolved, old_drained, candidate) {
            Err((e, b)) => {
                assert_eq!(e.code(), ErrorCode::Denied);
                b.release_checked().unwrap();
            }
            Ok(_) => panic!("old proof retargeted"),
        }
        drop(fresh);
        drop(fresh_drain);
        attempt.mark_point_failed_drained().unwrap();
        registration.cancel_unstarted().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), baseline);
        // Original scan kind refuses all point starts even with identical pin.
        let binding = crate::Q0Binding::from_owner(
            stamp,
            &clock,
            Deadlines::from_relative(1, 100, None).unwrap(),
            1,
        );
        let registration = gate
            .reserve_q0_registration(
                parent,
                identity.project_same_instance(),
                stamp,
                local,
                Q0BindingClass::Projection,
                &mut grant(&ledger),
            )
            .unwrap();
        registration.check_binding(&binding).unwrap();
        let (held, lineage) = grant(&ledger).split_attempt(Quantities::ZERO).unwrap();
        let mut attempt = registration.make_attempt(&permit, &binding, lineage);
        assert!(!attempt.is_k1_point_reference());
        assert_eq!(
            attempt.mark_point_started().unwrap_err().code(),
            ErrorCode::Denied
        );
        held.release_checked().unwrap();
        registration.cancel_unstarted().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), baseline);
        gate.finish_child(parent).unwrap();
    }

    #[cfg(feature = "k1-read-extension")]
    #[test]
    fn unresolved_point_child_remains_counted_and_fences_parent() {
        let ledger = ResourceLedger::new(budget());
        let registry = Registry::new(grant(&ledger), 2).unwrap();
        let view = registry.view().unwrap();
        let local = LocalContext::new(
            SyntheticPrincipal::from_host_label([1; 16]).unwrap(),
            LocalScope::from_reviewed_label([2; 16]),
            Namespace::Main,
            3,
        );
        let identity =
            InstanceIdentity::new(&view, DatabaseId::from_lease_sequence(1), local.scope());
        let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
        let parent = gate.reserve_child(&mut grant(&ledger)).unwrap();
        gate.activate(parent).unwrap();
        let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
        let permit = crate::context::OperationPermit::new(
            identity.project_same_instance(),
            local,
            crate::context::PortPhase::Read,
            &gate,
            parent,
            budget(),
        );
        let clock = SyntheticClock::new(1);
        let binding = crate::Q0Binding::from_point_owner(
            stamp,
            &clock,
            Deadlines::from_relative(1, 100, None).unwrap(),
            1,
        );
        let registration = gate
            .reserve_q0_registration(
                parent,
                identity,
                stamp,
                local,
                Q0BindingClass::Point,
                &mut grant(&ledger),
            )
            .unwrap();
        let key = registration.key;
        registration.check_binding(&binding).unwrap();
        let (held, lineage) = grant(&ledger).split_attempt(Quantities::ZERO).unwrap();
        let mut attempt = registration.make_attempt(&permit, &binding, lineage);
        attempt.mark_point_started().unwrap();
        assert!(!attempt.known_clean());
        held.release_checked().unwrap();
        let counted = ledger.snapshot().unwrap().held();
        // Actual original point child was not proved drained. Cannot settle
        // registration as an unused token or produce NotFound. Same owner
        // retains unresolved count even after trying parent End.
        drop(registration);
        assert_eq!(gate.state(), LifecycleState::Unavailable);
        assert_eq!(
            gate.finish_child(parent).unwrap_err().code(),
            ErrorCode::Unavailable
        );
        assert_eq!(ledger.snapshot().unwrap().held(), counted);
        let state = gate.lock().unwrap();
        let unresolved = Gate::q0_record(&state, key).unwrap();
        assert!(unresolved.phase == Q0AttemptPhase::Unresolved && unresolved.grant.is_some());
    }

    #[test]
    fn actual_gate_clock_floor_cannot_regress_across_attempts() {
        let ledger = ResourceLedger::new(budget());
        let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
        let clock = SyntheticClock::new(7);
        {
            let mut state = gate.lock().unwrap();
            assert_eq!(Gate::q0_observe(&mut state, &clock).unwrap(), 7);
        }
        clock.observe(Some(6));
        {
            let mut state = gate.lock().unwrap();
            assert_eq!(
                Gate::q0_observe(&mut state, &clock).unwrap_err().code(),
                ErrorCode::Unavailable
            );
        }
        assert_eq!(gate.state(), LifecycleState::Unavailable);
    }

    #[test]
    fn synthetic_latches_cannot_mask_actual_gate_refusals() {
        // 0: already cancelled scan must not reach latch; 1: cancel during
        // scan latch timeout; 2: cancel during transfer latch timeout;
        // 3: original clock unavailable during transfer latch timeout.
        for variant in 0..4 {
            let ledger = ResourceLedger::new(budget());
            let registry = Registry::new(grant(&ledger), 2).unwrap();
            let view = registry.view().unwrap();
            let local = LocalContext::new(
                SyntheticPrincipal::from_host_label([1; 16]).unwrap(),
                LocalScope::from_reviewed_label([2; 16]),
                Namespace::Main,
                3,
            );
            let identity =
                InstanceIdentity::new(&view, DatabaseId::from_lease_sequence(1), local.scope());
            let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
            let parent = gate.reserve_child(&mut grant(&ledger)).unwrap();
            gate.activate(parent).unwrap();
            let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
            let baseline = ledger.snapshot().unwrap().held();
            let permit = crate::context::OperationPermit::new(
                identity.project_same_instance(),
                local,
                crate::context::PortPhase::Read,
                &gate,
                parent,
                budget(),
            );
            let clock = SyntheticClock::new(1);
            let observer = SyntheticQ0ReleaseObserver::new(std::time::Duration::from_millis(500));
            observer.claim_binding().unwrap();
            if variant < 2 {
                observer.arm_scan().unwrap();
            } else {
                observer.arm_before().unwrap();
            }
            let binding = crate::Q0Binding::from_owner(
                stamp,
                &clock,
                Deadlines::from_relative(1, 100, None).unwrap(),
                1,
            )
            .with_synthetic_observer(&observer);
            let registration = gate
                .reserve_q0_registration(
                    parent,
                    identity,
                    stamp,
                    local,
                    Q0BindingClass::Projection,
                    &mut grant(&ledger),
                )
                .unwrap();
            registration.check_binding(&binding).unwrap();
            let cancel = gate.issue_q0_cancel(&registration).unwrap();
            let (mut held, lineage) = grant(&ledger)
                .split_attempt(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, 64)
                        .with(Dimension::RetainedBytes, 64),
                )
                .unwrap();
            let mut attempt = registration.make_attempt(&permit, &binding, lineage);
            attempt.mark_scan_started().unwrap();
            if variant == 0 {
                assert_eq!(
                    cancel.cancel().unwrap(),
                    Q0CancellationObservation::AppliedBeforeTransfer
                );
                assert_eq!(
                    attempt.observe_scan_progress().unwrap_err().code(),
                    ErrorCode::Cancelled
                );
                assert!(matches!(
                    *observer.scan.state.lock().unwrap(),
                    ReleaseLatchState::Armed
                ));
                attempt.mark_drained().unwrap();
                held.release_checked().unwrap();
                registration.cancel_unstarted().unwrap();
            } else if variant == 1 {
                std::thread::scope(|scope| {
                    let worker = scope.spawn(move || {
                        let code = attempt.observe_scan_progress().unwrap_err().code();
                        attempt.mark_drained().unwrap();
                        held.release_checked().unwrap();
                        registration.cancel_unstarted().unwrap();
                        code
                    });
                    observer.wait_scan().unwrap();
                    assert_eq!(
                        cancel.cancel().unwrap(),
                        Q0CancellationObservation::AppliedBeforeTransfer
                    );
                    // Intentionally do not release: actual cancel must win
                    // over the synthetic latch timeout.
                    assert_eq!(worker.join().unwrap(), ErrorCode::Cancelled);
                });
            } else {
                let mut candidate = held.try_retained_vector::<u64>(2).unwrap();
                candidate.try_push_owned(99).unwrap();
                held.release_checked().unwrap();
                attempt.mark_drained_at(1).unwrap();
                let staged = attempt.seal(candidate).ok().unwrap();
                let binding_ref = &binding;
                std::thread::scope(|scope| {
                    let worker = scope.spawn(move || {
                        registration
                            .finish(attempt, staged, binding_ref, ChargedBuffer::release_checked)
                            .err()
                            .unwrap()
                            .code()
                    });
                    observer.wait_before().unwrap();
                    assert_eq!(
                        cancel.cancel().unwrap(),
                        Q0CancellationObservation::AppliedBeforeTransfer
                    );
                    if variant == 3 {
                        clock.observe(None);
                    }
                    assert_eq!(
                        worker.join().unwrap(),
                        if variant == 2 {
                            ErrorCode::Cancelled
                        } else {
                            ErrorCode::Unavailable
                        }
                    );
                });
            }
            assert_eq!(ledger.snapshot().unwrap().held(), baseline);
            gate.finish_child(parent).unwrap();
        }
    }

    #[test]
    fn synthetic_exact_cut_clock_cancel_close_and_single_escrow_move() {
        for variant in 0..6 {
            let ledger = ResourceLedger::new(budget());
            let registry = Registry::new(grant(&ledger), 2).unwrap();
            let view = registry.view().unwrap();
            let local = LocalContext::new(
                SyntheticPrincipal::from_host_label([1; 16]).unwrap(),
                LocalScope::from_reviewed_label([2; 16]),
                Namespace::Main,
                3,
            );
            let identity =
                InstanceIdentity::new(&view, DatabaseId::from_lease_sequence(1), local.scope());
            let gate = Gate::new(&mut grant(&ledger), 1).unwrap();
            let parent = gate.reserve_child(&mut grant(&ledger)).unwrap();
            gate.activate(parent).unwrap();
            let stamp = SnapshotStamp::from_owner(&identity, 2, 1, 3);
            let baseline = ledger.snapshot().unwrap().held();
            let registration = gate
                .reserve_q0_registration(
                    parent,
                    identity,
                    stamp,
                    local,
                    Q0BindingClass::Projection,
                    &mut grant(&ledger),
                )
                .unwrap();
            let mut cancel = Some(gate.issue_q0_cancel(&registration).unwrap());
            assert_eq!(
                gate.issue_q0_cancel(&registration).err().unwrap().code(),
                ErrorCode::Denied
            );
            let clock = SyntheticClock::new(1);
            let (prepared, candidate, sibling) = prepare(&registration, &clock, &ledger);
            let mut escrow = Some(sibling);
            assert_eq!(
                registration
                    .take_prepared(&prepared, &mut escrow)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::Denied
            );
            assert!(escrow.is_some());
            drop(escrow.take());
            escrow = Some(candidate);
            match variant {
                0 => clock.observe(Some(9)),
                1 => clock.observe(Some(10)),
                2 => assert_eq!(
                    cancel.take().unwrap().cancel().unwrap(),
                    Q0CancellationObservation::AppliedBeforeTransfer
                ),
                3 => assert!(gate.begin_close().unwrap()),
                4 => clock.observe(None),
                5 => clock.observe(Some(0)),
                _ => unreachable!(),
            }
            if variant == 0 {
                let result = registration.take_prepared(&prepared, &mut escrow).unwrap();
                assert!(escrow.is_none());
                assert_eq!(result.as_slice(), &[99]);
                let mut replay = Some(result);
                assert_eq!(
                    registration
                        .take_prepared(&prepared, &mut replay)
                        .err()
                        .unwrap()
                        .code(),
                    ErrorCode::Denied
                );
                let result = replay.take().unwrap();
                assert!(gate.begin_close().unwrap());
                registration.settle_transferred().unwrap();
                assert_eq!(
                    cancel.take().unwrap().cancel().unwrap(),
                    Q0CancellationObservation::TransferAlreadyWon
                );
                assert_ne!(ledger.snapshot().unwrap().held(), baseline);
                drop(result);
            } else {
                let expected = match variant {
                    1 => ErrorCode::Deadline,
                    2 => ErrorCode::Cancelled,
                    _ => ErrorCode::Unavailable,
                };
                assert_eq!(
                    registration
                        .take_prepared(&prepared, &mut escrow)
                        .err()
                        .unwrap()
                        .code(),
                    expected
                );
                assert!(escrow.is_some());
                drop(escrow.take());
                // This test alone knows the synthetic scan was drained.
                registration.settle_phase(Q0AttemptPhase::Prepared).unwrap();
            }
            assert_eq!(ledger.snapshot().unwrap().held(), baseline);
            gate.finish_child(parent).unwrap();
        }
    }
}

// Deliberately unit-test-only: linked historical Security/source authority
// installation is not admitted.
#[cfg(all(test, feature = "d1c-historical-release-fixture"))]
pub(crate) mod historical_release_fixture {
    use super::*;
    use samueldb_resource::{AttemptLineage, BufferCustody, Estimate, ResourceLedger};

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ExactPoint {
        scope: [u8; 16],
        descriptor: [u8; 16],
        cutoff: u64,
        request: [u8; 32],
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Phase {
        Idle,
        Registered,
        Prepared,
        Refusing,
        Transferred,
        Settled,
        Fenced,
    }
    struct State {
        phase: Phase,
        attempt: u64,
        policy: u64,
        source: u64,
        closed: bool,
        revoked: bool,
        invalidated: bool,
    }
    struct HistoricalGate<'a> {
        anchor: ChargedBuffer<'a, Vec<u8>>,
        point: ExactPoint,
        state: Mutex<State>,
    }
    struct PolicySlot<'p, 'a> {
        gate: &'p HistoricalGate<'a>,
        generation: u64,
    }
    struct SourceSlot<'p, 'a> {
        gate: &'p HistoricalGate<'a>,
        generation: u64,
    }
    #[derive(Clone, Copy)]
    struct Key {
        attempt: u64,
        policy: u64,
        source: u64,
    }
    impl Key {
        fn matches(self, s: &State) -> bool {
            self.attempt == s.attempt && self.policy == s.policy && self.source == s.source
        }
    }
    struct Cancel<'p, 'a> {
        gate: &'p HistoricalGate<'a>,
        key: Key,
    }
    struct Attempt<'p, 'a> {
        gate: &'p HistoricalGate<'a>,
        key: Key,
        lineage: AttemptLineage<'a>,
        grant: RequestGrant<'a>,
        pin: RequestGrant<'a>,
    }
    struct Prepared<'p, 'a> {
        attempt: Attempt<'p, 'a>,
        candidate: Option<ChargedBuffer<'a, Vec<u8>>>,
    }
    struct Witness<'p, 'a> {
        gate: &'p HistoricalGate<'a>,
        key: Key,
        point: ExactPoint,
        custody: BufferCustody<'a>,
    }
    impl<'a> HistoricalGate<'a> {
        fn fixture(point: ExactPoint, initial: &mut RequestGrant<'a>) -> Result<Self> {
            Ok(Self {
                anchor: initial.try_retained_vector::<u8>(1)?,
                point,
                state: Mutex::new(State {
                    phase: Phase::Idle,
                    attempt: 0,
                    policy: 1,
                    source: 1,
                    closed: false,
                    revoked: false,
                    invalidated: false,
                }),
            })
        }
        fn lock(&self) -> Result<MutexGuard<'_, State>> {
            self.state.lock().map_err(|_| unavailable())
        }
        fn slots(&self) -> (PolicySlot<'_, 'a>, SourceSlot<'_, 'a>) {
            // Unit fixture's original immutable policy/source generations.
            (
                PolicySlot {
                    gate: self,
                    generation: 1,
                },
                SourceSlot {
                    gate: self,
                    generation: 1,
                },
            )
        }
        fn register(&self, parent: &mut RequestGrant<'a>) -> Result<Attempt<'_, 'a>> {
            if !self.anchor.same_ledger(parent) {
                return Err(denied());
            }
            let bound = Quantities::ZERO
                .with(Dimension::MemoryBytes, 256)
                .with(Dimension::RetainedBytes, 256);
            let (mut grant, lineage) = parent.split_attempt(bound)?;
            let pin = grant.split(Quantities::ZERO.with(Dimension::RetainedBytes, 32))?;
            let key = {
                let mut s = self.lock()?;
                if s.closed
                    || s.revoked
                    || s.invalidated
                    || !matches!(s.phase, Phase::Idle | Phase::Settled)
                {
                    return Err(denied());
                }
                s.attempt = s.attempt.checked_add(1).ok_or_else(overflow)?;
                s.phase = Phase::Registered;
                Key {
                    attempt: s.attempt,
                    policy: s.policy,
                    source: s.source,
                }
            };
            Ok(Attempt {
                gate: self,
                key,
                lineage,
                grant,
                pin,
            })
        }
        fn refuse_pending(s: &mut State) {
            if matches!(s.phase, Phase::Registered | Phase::Prepared) {
                s.phase = Phase::Refusing;
            }
        }
        fn revoke(&self, slot: &PolicySlot<'_, 'a>) -> Result<()> {
            let mut s = self.lock()?;
            if !core::ptr::eq(self, slot.gate) || s.policy != slot.generation {
                return Err(denied());
            }
            s.policy = s.policy.checked_add(1).ok_or_else(overflow)?;
            s.revoked = true;
            Self::refuse_pending(&mut s);
            Ok(())
        }
        fn invalidate(&self, slot: &SourceSlot<'_, 'a>) -> Result<()> {
            let mut s = self.lock()?;
            if !core::ptr::eq(self, slot.gate) || s.source != slot.generation {
                return Err(denied());
            }
            s.source = s.source.checked_add(1).ok_or_else(overflow)?;
            s.invalidated = true;
            Self::refuse_pending(&mut s);
            Ok(())
        }
        fn cancel(&self, original: &Cancel<'_, 'a>) -> Result<()> {
            let mut s = self.lock()?;
            if !core::ptr::eq(self, original.gate) || !original.key.matches(&s) {
                return Err(denied());
            }
            Self::refuse_pending(&mut s);
            Ok(())
        }
        fn close(&self) -> Result<()> {
            let mut s = self.lock()?;
            s.closed = true;
            Self::refuse_pending(&mut s);
            Ok(())
        }
        fn fence(&self) {
            if let Ok(mut s) = self.lock() {
                s.phase = Phase::Fenced;
            }
        }
    }
    impl<'p, 'a> Attempt<'p, 'a> {
        fn cancellation(&self) -> Cancel<'p, 'a> {
            Cancel {
                gate: self.gate,
                key: self.key,
            }
        }
        // Private synthetic adapter; exact bytes are not a real row or
        // authority/completion proof.
        fn prepare(mut self) -> Result<(Prepared<'p, 'a>, Witness<'p, 'a>)> {
            let mut candidate = match self.grant.try_retained_vector::<u8>(8) {
                Ok(c) => c,
                Err(error) => {
                    self.retain_unknown();
                    return Err(error);
                }
            };
            for byte in self.gate.point.cutoff.to_be_bytes() {
                if let Err(error) = candidate.try_push(byte) {
                    candidate.retain_unresolved();
                    self.retain_unknown();
                    return Err(error);
                }
            }
            let proof = Witness {
                gate: self.gate,
                key: self.key,
                point: self.gate.point,
                custody: candidate.custody(),
            };
            let eligible = self.gate.lock().map(|mut s| {
                if s.phase != Phase::Registered || !self.key.matches(&s) {
                    return false;
                }
                s.phase = Phase::Prepared;
                true
            });
            let prepared = Prepared {
                attempt: self,
                candidate: Some(candidate),
            };
            if !matches!(eligible, Ok(true)) {
                return match prepared.finish(proof) {
                    Ok(value) => {
                        let _ = value.release_checked();
                        Err(unavailable())
                    }
                    Err(error) => Err(error),
                };
            }
            Ok((prepared, proof))
        }
        fn retain_unknown(&mut self) {
            self.gate.fence();
            self.grant.retain_unresolved();
            self.pin.retain_unresolved();
        }
    }
    impl<'a> Prepared<'_, 'a> {
        fn finish(mut self, proof: Witness<'_, 'a>) -> Result<ChargedBuffer<'a, Vec<u8>>> {
            let gate = self.attempt.gate;
            if self.attempt.grant.consume_work(0).is_err() {
                self.retain_unknown();
                return Err(unavailable());
            }
            let matches = self.candidate.as_ref().is_some_and(|c| {
                self.attempt.lineage.matches_buffer(c) && proof.custody.matches(c)
            }) && core::ptr::eq(gate, proof.gate)
                && gate.point == proof.point;
            // Single gate: only fixed discriminant and move-only Option.
            // No Resource lock, allocation, callback or destructor.
            let decision = gate.lock().map(|mut s| {
                if s.phase == Phase::Fenced {
                    return Err(unavailable());
                }
                if s.phase == Phase::Prepared
                    && self.attempt.key.matches(&s)
                    && proof.key.matches(&s)
                    && matches
                {
                    s.phase = Phase::Transferred;
                    Ok(self.candidate.take())
                } else {
                    HistoricalGate::refuse_pending(&mut s);
                    Ok(None)
                }
            });
            let Ok(Ok(moved)) = decision else {
                self.retain_unknown();
                return Err(unavailable());
            };
            let transferred = moved.is_some();
            let mut candidate = moved
                .or_else(|| self.candidate.take())
                .expect("private candidate");
            if self.attempt.grant.consume_work(0).is_err() {
                candidate.retain_unresolved();
                self.attempt.retain_unknown();
                return Err(unavailable());
            }
            let Attempt { grant, pin, .. } = self.attempt;
            // Original pin held until gate ownership move/known refusal.
            // Known owner accounting happens only outside lock.
            let pin_result = pin.release_checked();
            let grant_result = grant.release_checked();
            if pin_result.is_err() || grant_result.is_err() {
                candidate.retain_unresolved();
                gate.fence();
                return Err(unavailable());
            }
            if !transferred {
                if candidate.release_checked().is_err() {
                    gate.fence();
                    return Err(unavailable());
                }
                gate.lock()?.phase = Phase::Settled;
                return Err(denied());
            }
            if let Ok(mut s) = gate.lock() {
                s.phase = Phase::Settled;
                Ok(candidate)
            } else {
                candidate.retain_unresolved();
                Err(unavailable())
            }
        }
        fn retain_unknown(&mut self) {
            self.attempt.retain_unknown();
            if let Some(candidate) = &mut self.candidate {
                candidate.retain_unresolved();
            }
        }
    }
    // Diagnostic bridge used only by the existing Core owner's real Registry
    // lease fixture. Identity comparisons are not authorization or a source
    // witness. The caller is crate-private test code, not an external adapter.
    pub(crate) fn host_bound_probe<'a>(
        original: &crate::database_id::DurableIdentity<'_, 'a>,
        current: &crate::database_id::DurableIdentity<'_, 'a>,
        host: &samueldb_registry::RegistryView<'_, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !original.same_instance(current)
            || current.generation() != host.generation()
            || !current
                .instance()
                .project_for_host(host)?
                .same_instance(current.instance())
        {
            return Err(denied());
        }
        let descriptor = ExactPoint {
            // This is inert identity labeling, not a real point/descriptor.
            scope: current.store_id().bytes(),
            ..point()
        };
        let gate = HistoricalGate::fixture(descriptor, grant)?;
        let (prepared, witness) = gate.register(grant)?.prepare()?;
        let result = prepared.finish(witness)?;
        if result.as_slice() != descriptor.cutoff.to_be_bytes() {
            result.release_checked()?;
            return Err(unavailable());
        }
        result.release_checked()?;
        gate.anchor.release_checked()
    }

    fn point() -> ExactPoint {
        ExactPoint {
            scope: [7; 16],
            descriptor: [8; 16],
            cutoff: 9007199254740993,
            request: [9; 32],
        }
    }
    fn ledger() -> ResourceLedger {
        ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 8192)
                .with(Dimension::RetainedBytes, 8192),
        )
    }
    fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
        l.admit(Estimate::known(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 4096)
                .with(Dimension::RetainedBytes, 4096),
        ))
        .unwrap()
    }
    #[test]
    fn historical_race_first_winner_and_no_second_release() {
        for event in 0..4 {
            let ledger = ledger();
            let mut grant = grant(&ledger);
            let gate = HistoricalGate::fixture(point(), &mut grant).unwrap();
            let (policy, source) = gate.slots();
            let (prepared, proof) = gate.register(&mut grant).unwrap().prepare().unwrap();
            let cancel = prepared.attempt.cancellation();
            let barrier = std::sync::Barrier::new(2);
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    match event {
                        0 => gate.revoke(&policy).unwrap(),
                        1 => gate.invalidate(&source).unwrap(),
                        2 => gate.close().unwrap(),
                        _ => gate.cancel(&cancel).unwrap(),
                    }
                    barrier.wait();
                });
                barrier.wait();
                assert!(prepared.finish(proof).is_err());
            });
            assert_eq!(gate.lock().unwrap().phase, Phase::Settled);
            drop(gate);
            grant.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        let ledger = ledger();
        let mut grant = grant(&ledger);
        let gate = HistoricalGate::fixture(point(), &mut grant).unwrap();
        let (policy, source) = gate.slots();
        let (prepared, proof) = gate.register(&mut grant).unwrap().prepare().unwrap();
        let result = prepared.finish(proof).unwrap();
        gate.revoke(&policy).unwrap();
        gate.invalidate(&source).unwrap();
        gate.close().unwrap();
        assert!(gate.register(&mut grant).is_err());
        assert_eq!(result.as_slice(), &point().cutoff.to_be_bytes());
        result.release_checked().unwrap();
        drop(gate);
        grant.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn historical_foreign_slot_and_witness_refused() {
        let ledger = ledger();
        let mut grant = grant(&ledger);
        let gate = HistoricalGate::fixture(point(), &mut grant).unwrap();
        let foreign = HistoricalGate::fixture(point(), &mut grant).unwrap();
        let (other_policy, other_source) = foreign.slots();
        assert!(gate.revoke(&other_policy).is_err());
        assert!(gate.invalidate(&other_source).is_err());
        let (p, w) = gate.register(&mut grant).unwrap().prepare().unwrap();
        let (q, v) = foreign.register(&mut grant).unwrap().prepare().unwrap();
        assert!(p.finish(v).is_err());
        assert!(q.finish(w).is_err());
        drop(gate);
        drop(foreign);
        grant.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn historical_old_attempt_foreign_ledger_and_transfer_first() {
        let owner = ledger();
        let other = ledger();
        let mut grant = grant(&owner);
        let mut foreign = other.admit(Estimate::known(Quantities::ZERO)).unwrap();
        let gate = HistoricalGate::fixture(point(), &mut grant).unwrap();
        assert!(gate.register(&mut foreign).is_err());
        foreign.release_checked().unwrap();
        let (p, w) = gate.register(&mut grant).unwrap().prepare().unwrap();
        let stale = p.attempt.cancellation();
        gate.cancel(&stale).unwrap();
        assert!(p.finish(w).is_err());
        let (p, w) = gate.register(&mut grant).unwrap().prepare().unwrap();
        assert!(gate.cancel(&stale).is_err());
        let (policy, source) = gate.slots();
        let barrier = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                barrier.wait();
                gate.revoke(&policy).unwrap();
                gate.invalidate(&source).unwrap();
            });
            let result = p.finish(w).unwrap();
            barrier.wait();
            assert_eq!(result.as_slice(), &point().cutoff.to_be_bytes());
            result.release_checked().unwrap();
        });
        assert!(gate.revoke(&policy).is_err());
        assert!(gate.invalidate(&source).is_err());
        assert!(gate.register(&mut grant).is_err());
        drop(gate);
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(other.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn historical_poison_and_accounting_failure_never_transfer() {
        for poison in [true, false] {
            let ledger = ledger();
            let mut grant = grant(&ledger);
            let gate = HistoricalGate::fixture(point(), &mut grant).unwrap();
            let (p, w) = gate.register(&mut grant).unwrap().prepare().unwrap();
            if poison {
                let _ = std::panic::catch_unwind(|| {
                    let _locked = gate.state.lock().unwrap();
                    panic!("fixture poison");
                });
            } else {
                grant.retain_unresolved();
            }
            assert!(p.finish(w).is_err());
            assert!(gate.register(&mut grant).is_err());
            assert!(ledger.snapshot().is_err());
        }
    }
    #[test]
    fn historical_unknown_retains_original_custody() {
        let ledger = ledger();
        let mut grant = grant(&ledger);
        let gate = HistoricalGate::fixture(point(), &mut grant).unwrap();
        let (mut prepared, _) = gate.register(&mut grant).unwrap().prepare().unwrap();
        prepared.retain_unknown();
        drop(prepared);
        assert_eq!(gate.lock().unwrap().phase, Phase::Fenced);
        assert!(gate.register(&mut grant).is_err());
        let _ = grant.release_checked();
        assert!(ledger.snapshot().is_err());
    }
}

// Explicitly selected linked diagnostic fixture. These types cannot return an
// ordinary row, qualify a historical source or mint an authentication proof.
#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryFixturePoint<'r> {
    pub store: [u8; 16],
    pub source_digest: [u8; 32],
    pub extent_digest: [u8; 32],
    pub base_frontier: u64,
    pub commit: u64,
    pub catalog_epoch: u64,
    pub object: [u8; 16],
    pub key: &'r [u8],
    pub projection: &'r [[u8; 16]],
}
/// Explicit detached checkpoint-only B1 fixture request. It has no tail
/// extent and can never be admitted by the H1 entry point.
#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryFixtureB1Point<'r> {
    pub store: [u8; 16],
    pub source_digest: [u8; 32],
    pub commit: u64,
    pub catalog_epoch: u64,
    pub object: [u8; 16],
    pub key: &'r [u8],
    pub projection: &'r [[u8; 16]],
}
#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryFixturePointKind {
    H1,
    B1,
}
#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum HistoryPhase {
    Registered,
    Attempted,
    Prepared,
    Terminal,
    Unresolved,
}
#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum HistoryLocalSourceWork {
    NotStarted,
    Pending,
    LocallyDrained,
}
#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum HistoryProviderDiagnosticWork {
    NotStarted,
    Pending,
    ResourceSettled,
}

#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum HistoryRetentionDiagnosticWork {
    NotStarted,
    Held,
    ReleaseAuthorized,
    ReleaseDispatched,
    ResourceSettled,
}

#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
struct HistoryComparisonKey {
    left: ChildId,
    right: ChildId,
}
#[cfg(feature = "d1c-historical-release-fixture")]
struct HistoryRecord {
    phase: HistoryPhase,
    slots: bool,
    policy_revoked: bool,
    source_invalid: bool,
    cancelled: bool,
    local_source: HistoryLocalSourceWork,
    provider_work: HistoryProviderDiagnosticWork,
    retention_work: HistoryRetentionDiagnosticWork,
    comparison: Option<HistoryComparisonKey>,
    comparison_disclosure: Option<bool>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
pub struct HistoricalFixtureRegistration<'p, 'a> {
    gate: &'p Gate<'a>,
    id: ChildId,
    identity: crate::database_id::DurableIdentity<'p, 'a>,
    scope: crate::context::DurableScope,
    point: HistoryFixturePoint<'p>,
    kind: HistoryFixturePointKind,
    lineage: samueldb_resource::AttemptLineage<'a>,
    pin: Option<RequestGrant<'a>>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
pub struct HistoryFixturePolicySlot<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
pub struct HistoryFixtureSourceSlot<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
}
/// Exact original counted local diagnostic source-work obligation. This is
/// not a physical source pin, provider-drain witness or release authority.
/// Losing unfinished work fences the original registration.
/// ```compile_fail
/// fn duplicate<'s, 'p, 'a>(work: samueldb_core::HistoryFixtureSourceWork<'s, 'p, 'a>) {
///     let _ = work.clone();
/// }
/// ```
/// ```compile_fail
/// fn forge<'s, 'p, 'a>() -> samueldb_core::HistoryFixtureSourceWork<'s, 'p, 'a> {
///     samueldb_core::HistoryFixtureSourceWork { registration: todo!(), pending: true }
/// }
/// ```
#[cfg(feature = "d1c-historical-release-fixture")]
#[must_use]
pub struct HistoryFixtureSourceWork<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
    pending: bool,
}
/// One original counted provider-side diagnostic accounting obligation.
/// Resource settlement alone is NOT evidence that a provider or FD drained.
#[cfg(feature = "d1c-historical-release-fixture")]
#[must_use]
pub struct HistoryFixtureProviderWork<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
    expectation: samueldb_resource::DiagnosticDrainExpectation<'a>,
    pending: bool,
}
/// Counted diagnostic obligation for the separate original retained source.
/// This is not the physical Platform handle nor a production semantic pin.
#[cfg(feature = "d1c-historical-release-fixture")]
#[must_use]
pub struct HistoryFixtureRetentionWork<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
    expectation: Option<samueldb_resource::DiagnosticDrainExpectation<'a>>,
}
/// One original postterminal diagnostic release authorization. The concrete
/// Native owner must independently check the actual retained physical handle.
/// Cannot authorize source mutation, production result, or another charge.
/// ```compile_fail
/// fn forge<'s,'p,'a>() -> samueldb_core::HistoryFixtureRetentionRelease<'s,'p,'a> {
///     samueldb_core::HistoryFixtureRetentionRelease { registration: todo!(), expectation: todo!(), pending: true }
/// }
/// ```
#[cfg(feature = "d1c-historical-release-fixture")]
#[must_use]
pub struct HistoryFixtureRetentionRelease<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
    expectation: samueldb_resource::DiagnosticDrainExpectation<'a>,
    pending: bool,
}
#[cfg(feature = "d1c-historical-release-fixture")]
pub struct HistoryFixtureAttempt<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
pub struct HistoryFixtureCancel<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl HistoryFixtureCancel<'_, '_, '_> {
    pub fn cancel(&self) -> Result<()> {
        self.registration.change(2)
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
pub struct HistoryFixturePrepared<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
    custody: samueldb_resource::BufferCustody<'a>,
    candidate: Option<ChargedBuffer<'a, Vec<u8>>>,
}
/// Inert selected single-point gate provenance bound to original policy slot.
/// No data or ordinary historical authority is returned by Core.
/// ```compile_fail
/// fn forge<'u,'s,'p,'a>() -> samueldb_core::HistoryFixturePointTerminal<'u,'s,'p,'a> {
///     samueldb_core::HistoryFixturePointTerminal { slot: todo!() }
/// }
/// ```
#[cfg(feature = "d1c-historical-release-fixture")]
#[must_use]
pub struct HistoryFixturePointTerminal<'u, 's, 'p, 'a> {
    slot: &'u HistoryFixturePolicySlot<'s, 'p, 'a>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'s, 'p, 'a> HistoryFixturePointTerminal<'_, 's, 'p, 'a> {
    pub fn matches(&self, slot: &HistoryFixturePolicySlot<'s, 'p, 'a>) -> bool {
        core::ptr::eq(self.slot, slot)
    }
}
/// One exact original paired diagnostic gate; no public data or semantic
/// comparison proof is produced by Core. Query owns typed comparison.
/// ```compile_fail
/// fn forge<'p,'a>() -> samueldb_core::HistoryFixtureComparison<'p,'a> {
///     samueldb_core::HistoryFixtureComparison { gate: todo!(), key: todo!(), pending: true }
/// }
/// ```
#[cfg(feature = "d1c-historical-release-fixture")]
#[must_use]
pub struct HistoryFixtureComparison<'p, 'a> {
    gate: &'p Gate<'a>,
    key: HistoryComparisonKey,
    pending: bool,
}
/// One-shot provenance slot for the selected diagnostic comparison gate.
/// This is not a Security right or a permission to release data.
/// ```compile_fail
/// fn forge<'p,'a>() -> samueldb_core::HistoryFixtureComparisonSlot<'p,'a> {
///     samueldb_core::HistoryFixtureComparisonSlot { gate: todo!(), key: todo!() }
/// }
/// ```
#[cfg(feature = "d1c-historical-release-fixture")]
#[must_use]
pub struct HistoryFixtureComparisonSlot<'p, 'a> {
    gate: &'p Gate<'a>,
    key: HistoryComparisonKey,
}
/// Exact selected fixture gate disposition, bound to its original slot.
/// Security and Query independently own entitlement and typed result custody.
/// No ordinary result or provider qualification can be inferred.
/// ```compile_fail
/// fn forge<'s,'p,'a>() -> samueldb_core::HistoryFixtureComparisonTerminal<'s,'p,'a> {
///     samueldb_core::HistoryFixtureComparisonTerminal { slot: todo!() }
/// }
/// ```
#[cfg(feature = "d1c-historical-release-fixture")]
#[must_use]
pub struct HistoryFixtureComparisonTerminal<'s, 'p, 'a> {
    slot: &'s HistoryFixtureComparisonSlot<'p, 'a>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'p, 'a> HistoryFixtureComparisonTerminal<'_, 'p, 'a> {
    pub fn matches(&self, slot: &HistoryFixtureComparisonSlot<'p, 'a>) -> bool {
        core::ptr::eq(self.slot, slot)
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'p, 'a> HistoryFixtureComparisonSlot<'p, 'a> {
    fn matches_registrations(
        &self,
        left: &HistoricalFixtureRegistration<'_, 'a>,
        right: &HistoricalFixtureRegistration<'_, 'a>,
    ) -> bool {
        core::ptr::eq(self.gate, left.gate)
            && core::ptr::eq(self.gate, right.gate)
            && self.key.left == left.id
            && self.key.right == right.id
    }

    pub fn matches_attempts(
        &self,
        left: &HistoryFixtureAttempt<'_, '_, 'a>,
        right: &HistoryFixtureAttempt<'_, '_, 'a>,
    ) -> bool {
        self.matches_registrations(left.registration, right.registration)
    }

    pub fn validate_current(&self) -> Result<()> {
        let mut s = self.gate.lock()?;
        Gate::history_current(&s, self.key.left)?;
        Gate::history_current(&s, self.key.right)?;
        let (l, r) = Gate::history_pair_mut(&mut s, self.key)?;
        if l.comparison != Some(self.key)
            || r.comparison != Some(self.key)
            || l.comparison_disclosure != Some(true)
            || r.comparison_disclosure != Some(true)
        {
            return Err(denied());
        }
        Ok(())
    }

    pub fn recheck_prepared_pair(
        &self,
        left: &HistoryFixturePrepared<'_, '_, 'a>,
        right: &HistoryFixturePrepared<'_, '_, 'a>,
        lg: &RequestGrant<'a>,
        rg: &RequestGrant<'a>,
    ) -> Result<()> {
        if !self.matches_registrations(left.registration, right.registration) {
            return Err(denied());
        }
        left.registration.recheck_prepared(left, lg)?;
        right.registration.recheck_prepared(right, rg)?;
        let mut s = self.gate.lock()?;
        Gate::history_current(&s, self.key.left)?;
        Gate::history_current(&s, self.key.right)?;
        let (l, r) = Gate::history_pair_mut(&mut s, self.key)?;
        if l.comparison_disclosure != Some(true) || r.comparison_disclosure != Some(true) {
            return Err(denied());
        }
        Ok(())
    }

    pub fn revoke(&self) -> Result<()> {
        let mut s = self.gate.lock()?;
        let (l, r) = Gate::history_pair_mut(&mut s, self.key)?;
        if l.comparison != Some(self.key)
            || r.comparison != Some(self.key)
            || l.comparison_disclosure.is_none()
            || r.comparison_disclosure.is_none()
        {
            return Err(denied());
        }
        l.comparison_disclosure = Some(false);
        r.comparison_disclosure = Some(false);
        Ok(())
    }
}
/// Exact original paired registration plus independently owned grants.
#[cfg(feature = "d1c-historical-release-fixture")]
pub type HistoryFixtureComparisonAdmission<'p, 'a> = (
    HistoryFixtureComparison<'p, 'a>,
    (HistoricalFixtureRegistration<'p, 'a>, RequestGrant<'a>),
    (HistoricalFixtureRegistration<'p, 'a>, RequestGrant<'a>),
);
/// One independently retained and privately staged role of the comparison.
/// Construction supplies original tokens; the counted pair is still checked.
#[cfg(feature = "d1c-historical-release-fixture")]
pub struct HistoryFixtureComparisonSide<'s, 'p, 'a> {
    prepared: HistoryFixturePrepared<'s, 'p, 'a>,
    retention: &'s HistoryFixtureRetentionWork<'s, 'p, 'a>,
    charge: &'s samueldb_resource::DiagnosticDrainCharge<'a>,
    grant: &'s mut RequestGrant<'a>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'s, 'p, 'a> HistoryFixtureComparisonSide<'s, 'p, 'a> {
    pub fn new(
        prepared: HistoryFixturePrepared<'s, 'p, 'a>,
        retention: &'s HistoryFixtureRetentionWork<'s, 'p, 'a>,
        charge: &'s samueldb_resource::DiagnosticDrainCharge<'a>,
        grant: &'s mut RequestGrant<'a>,
    ) -> Self {
        Self {
            prepared,
            retention,
            charge,
            grant,
        }
    }
    fn matches(&self, gate: &Gate<'a>, id: ChildId) -> bool {
        let r = self.prepared.registration;
        core::ptr::eq(r.gate, gate)
            && r.id == id
            && core::ptr::eq(self.retention.registration, r)
            && r.lineage.matches_grant(self.grant)
            && self
                .retention
                .expectation
                .as_ref()
                .is_some_and(|expected| expected.matches_charge(self.charge))
            && self.charge.matches_attempt(self.grant)
            && self
                .prepared
                .candidate
                .as_ref()
                .is_some_and(|c| self.prepared.custody.matches(c) && r.lineage.matches_buffer(c))
    }
}
/// One exact role for an explicitly known paired diagnostic refusal.
/// The gate independently verifies whether a prepared candidate or retained
/// charge is actually owed. Omitting one never proves it drained.
#[cfg(feature = "d1c-historical-release-fixture")]
pub struct HistoryFixtureComparisonRefusalSide<'s, 'p, 'a> {
    registration: &'s HistoricalFixtureRegistration<'p, 'a>,
    prepared: Option<HistoryFixturePrepared<'s, 'p, 'a>>,
    retention: Option<(
        &'s HistoryFixtureRetentionWork<'s, 'p, 'a>,
        &'s samueldb_resource::DiagnosticDrainCharge<'a>,
    )>,
    grant: &'s mut RequestGrant<'a>,
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'s, 'p, 'a> HistoryFixtureComparisonRefusalSide<'s, 'p, 'a> {
    pub fn prepared(side: HistoryFixtureComparisonSide<'s, 'p, 'a>) -> Self {
        Self {
            registration: side.prepared.registration,
            prepared: Some(side.prepared),
            retention: Some((side.retention, side.charge)),
            grant: side.grant,
        }
    }
    pub fn unprepared(
        registration: &'s HistoricalFixtureRegistration<'p, 'a>,
        retention: Option<(
            &'s HistoryFixtureRetentionWork<'s, 'p, 'a>,
            &'s samueldb_resource::DiagnosticDrainCharge<'a>,
        )>,
        grant: &'s mut RequestGrant<'a>,
    ) -> Self {
        Self {
            registration,
            prepared: None,
            retention,
            grant,
        }
    }
    fn matches(&self, gate: &Gate<'a>, id: ChildId) -> bool {
        let r = self.registration;
        core::ptr::eq(r.gate, gate)
            && r.id == id
            && r.lineage.matches_grant(self.grant)
            && self.prepared.as_ref().is_none_or(|p| {
                core::ptr::eq(p.registration, r)
                    && p.candidate
                        .as_ref()
                        .is_some_and(|c| p.custody.matches(c) && r.lineage.matches_buffer(c))
            })
            && self.retention.is_none_or(|(work, charge)| {
                core::ptr::eq(work.registration, r)
                    && work
                        .expectation
                        .as_ref()
                        .is_some_and(|expected| expected.matches_charge(charge))
                    && charge.matches_attempt(self.grant)
            })
    }
    fn known(&self, h: &HistoryRecord, key: HistoryComparisonKey) -> bool {
        let stage = match h.phase {
            HistoryPhase::Registered | HistoryPhase::Attempted => self.prepared.is_none(),
            HistoryPhase::Prepared => self.prepared.is_some(),
            _ => false,
        };
        let retained = match h.retention_work {
            HistoryRetentionDiagnosticWork::NotStarted => self.retention.is_none(),
            HistoryRetentionDiagnosticWork::Held => {
                self.retention.is_some()
                    && h.provider_work == HistoryProviderDiagnosticWork::ResourceSettled
            }
            _ => false,
        };
        h.comparison == Some(key)
            && stage
            && retained
            && h.local_source != HistoryLocalSourceWork::Pending
            && h.provider_work != HistoryProviderDiagnosticWork::Pending
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryFixtureDisposition {
    TransferredDiagnostic,
    Refused,
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'a> Gate<'a> {
    fn history<'s>(s: &'s mut State<'a>, id: ChildId) -> Result<&'s mut HistoryRecord> {
        Self::child(s, id)?;
        s.book.as_mut_slice()[id.slot]
            .as_mut()
            .and_then(|c| c.history.as_mut())
            .ok_or_else(denied)
    }
    fn history_current(s: &State<'a>, id: ChildId) -> Result<()> {
        let c = Self::child(s, id)?;
        let h = c.history.as_ref().ok_or_else(denied)?;
        if s.state != LifecycleState::Ready
            || id.generation != s.generation
            || c.state != ChildState::Active
            || h.cancelled
            || h.policy_revoked
            || h.source_invalid
            || matches!(h.phase, HistoryPhase::Terminal | HistoryPhase::Unresolved)
        {
            return Err(denied());
        }
        Ok(())
    }
    pub(crate) fn register_history_fixture<'p>(
        &'p self,
        identity: crate::database_id::DurableIdentity<'p, 'a>,
        scope: crate::context::DurableScope,
        point: HistoryFixturePoint<'p>,
        parent: RequestGrant<'a>,
    ) -> Result<(HistoricalFixtureRegistration<'p, 'a>, RequestGrant<'a>)> {
        self.register_history_fixture_kind(
            identity,
            scope,
            point,
            HistoryFixturePointKind::H1,
            parent,
        )
    }
    pub(crate) fn register_history_b1_fixture<'p>(
        &'p self,
        identity: crate::database_id::DurableIdentity<'p, 'a>,
        scope: crate::context::DurableScope,
        point: HistoryFixtureB1Point<'p>,
        parent: RequestGrant<'a>,
    ) -> Result<(HistoricalFixtureRegistration<'p, 'a>, RequestGrant<'a>)> {
        self.register_history_fixture_kind(
            identity,
            scope,
            HistoryFixturePoint {
                store: point.store,
                source_digest: point.source_digest,
                extent_digest: [0; 32],
                base_frontier: point.commit,
                commit: point.commit,
                catalog_epoch: point.catalog_epoch,
                object: point.object,
                key: point.key,
                projection: point.projection,
            },
            HistoryFixturePointKind::B1,
            parent,
        )
    }

    fn register_history_fixture_kind<'p>(
        &'p self,
        identity: crate::database_id::DurableIdentity<'p, 'a>,
        scope: crate::context::DurableScope,
        point: HistoryFixturePoint<'p>,
        kind: HistoryFixturePointKind,
        mut parent: RequestGrant<'a>,
    ) -> Result<(HistoricalFixtureRegistration<'p, 'a>, RequestGrant<'a>)> {
        let input = u64::try_from(point.key.len())
            .map_err(|_| overflow())?
            .checked_add(
                u64::try_from(point.projection.len())
                    .map_err(|_| overflow())?
                    .checked_mul(16)
                    .ok_or_else(overflow)?,
            )
            .ok_or_else(overflow)?;
        parent.check_input_bytes(input)?;
        if point.store != identity.store_id().bytes()
            || point.source_digest == [0; 32]
            || match kind {
                HistoryFixturePointKind::H1 => {
                    point.extent_digest == [0; 32] || point.base_frontier >= point.commit
                }
                HistoryFixturePointKind::B1 => {
                    point.extent_digest != [0; 32]
                        || point.commit == 0
                        || point.base_frontier != point.commit
                }
            }
            || point.catalog_epoch > point.commit
            || u128::from_be_bytes(point.object) < 2
            || point.key.is_empty()
            || point.projection.is_empty()
        {
            return Err(denied());
        }
        let id = self.reserve_child(&mut parent)?;
        let prepared = (|| {
            self.activate(id)?;
            let (mut grant, lineage) = parent.split_attempt(parent.held())?;
            let pin = grant.split(Quantities::ZERO.with(Dimension::RetainedBytes, 32))?;
            let mut s = self.lock()?;
            if s.state != LifecycleState::Ready || s.generation != id.generation {
                return Err(unavailable());
            }
            Self::child(&s, id)?;
            s.book.as_mut_slice()[id.slot]
                .as_mut()
                .ok_or_else(denied)?
                .history = Some(HistoryRecord {
                phase: HistoryPhase::Registered,
                slots: false,
                policy_revoked: false,
                source_invalid: false,
                cancelled: false,
                local_source: HistoryLocalSourceWork::NotStarted,
                provider_work: HistoryProviderDiagnosticWork::NotStarted,
                retention_work: HistoryRetentionDiagnosticWork::NotStarted,
                comparison: None,
                comparison_disclosure: None,
            });
            Ok((grant, lineage, pin))
        })();
        let (grant, lineage, pin) = match prepared {
            Ok(x) => x,
            Err(e) => {
                self.finish_child(id)?;
                return Err(e);
            }
        };
        if parent.release_checked().is_err() {
            let mut grant = grant;
            let mut pin = pin;
            grant.retain_unresolved();
            pin.retain_unresolved();
            self.unresolved(id);
            return Err(unavailable());
        }
        Ok((
            HistoricalFixtureRegistration {
                gate: self,
                id,
                identity,
                scope,
                point,
                kind,
                lineage,
                pin: Some(pin),
            },
            grant,
        ))
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'a> Gate<'a> {
    fn history_pair_mut<'s>(
        s: &'s mut State<'a>,
        key: HistoryComparisonKey,
    ) -> Result<(&'s mut HistoryRecord, &'s mut HistoryRecord)> {
        Self::child(s, key.left)?;
        Self::child(s, key.right)?;
        if key.left.slot == key.right.slot {
            return Err(denied());
        }
        let slots = s.book.as_mut_slice();
        let (left, right) = if key.left.slot < key.right.slot {
            let (before, after) = slots.split_at_mut(key.right.slot);
            (&mut before[key.left.slot], &mut after[0])
        } else {
            let (before, after) = slots.split_at_mut(key.left.slot);
            (&mut after[0], &mut before[key.right.slot])
        };
        Ok((
            left.as_mut()
                .and_then(|c| c.history.as_mut())
                .ok_or_else(denied)?,
            right
                .as_mut()
                .and_then(|c| c.history.as_mut())
                .ok_or_else(denied)?,
        ))
    }
    pub(crate) fn bind_history_comparison<'p>(
        &'p self,
        left: &HistoricalFixtureRegistration<'p, 'a>,
        right: &HistoricalFixtureRegistration<'p, 'a>,
    ) -> Result<HistoryFixtureComparison<'p, 'a>> {
        if !core::ptr::eq(self, left.gate)
            || !core::ptr::eq(self, right.gate)
            || left.kind != HistoryFixturePointKind::H1
            || right.kind != HistoryFixturePointKind::H1
            || left.id == right.id
            || !left.identity.same_instance(&right.identity)
            || left.scope != right.scope
        {
            return Err(denied());
        }
        let key = HistoryComparisonKey {
            left: left.id,
            right: right.id,
        };
        let mut s = self.lock()?;
        Gate::history_current(&s, left.id)?;
        Gate::history_current(&s, right.id)?;
        for id in [key.left, key.right] {
            let h = Gate::history(&mut s, id)?;
            if h.phase != HistoryPhase::Registered || h.slots || h.comparison.is_some() {
                return Err(denied());
            }
        }
        let (left, right) = Gate::history_pair_mut(&mut s, key)?;
        left.comparison = Some(key);
        right.comparison = Some(key);
        Ok(HistoryFixtureComparison {
            gate: self,
            key,
            pending: true,
        })
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'p, 'a> HistoryFixtureComparison<'p, 'a> {
    /// Enroll one original comparison provenance slot before either point
    /// begins. Actual entitlement is issued separately by Security.
    pub fn disclosure_slot(&self) -> Result<HistoryFixtureComparisonSlot<'p, 'a>> {
        let mut s = self.gate.lock()?;
        Gate::history_current(&s, self.key.left)?;
        Gate::history_current(&s, self.key.right)?;
        let (l, r) = Gate::history_pair_mut(&mut s, self.key)?;
        if !self.pending
            || l.comparison != Some(self.key)
            || r.comparison != Some(self.key)
            || l.comparison_disclosure.is_some()
            || r.comparison_disclosure.is_some()
            || l.phase != HistoryPhase::Registered
            || r.phase != HistoryPhase::Registered
        {
            return Err(denied());
        }
        l.comparison_disclosure = Some(true);
        r.comparison_disclosure = Some(true);
        Ok(HistoryFixtureComparisonSlot {
            gate: self.gate,
            key: self.key,
        })
    }
    fn unknown(&self) {
        // Both obligations remain counted; no two sequential releases.
        self.gate.unresolved(self.key.left);
        self.gate.unresolved(self.key.right);
        if let Ok(mut s) = self.gate.lock() {
            for id in [self.key.left, self.key.right] {
                if let Ok(h) = Gate::history(&mut s, id) {
                    h.phase = HistoryPhase::Unresolved;
                }
            }
        }
    }
    /// Consume an explicitly known refusal of the original pair. Both roles
    /// must independently have no outstanding local/provider diagnostic work;
    /// a staged candidate must be supplied, and enrolled retention must still
    /// be exactly held. Revocation, cancellation and close never imply drain.
    pub fn refuse_known(
        mut self,
        mut left: HistoryFixtureComparisonRefusalSide<'_, 'p, 'a>,
        mut right: HistoryFixtureComparisonRefusalSide<'_, 'p, 'a>,
    ) -> Result<HistoryFixtureDisposition> {
        if !left.matches(self.gate, self.key.left)
            || !right.matches(self.gate, self.key.right)
            || left.grant.consume_work(0).is_err()
            || right.grant.consume_work(0).is_err()
        {
            return Err(denied());
        }
        let (mut lc, mut rc) = {
            let mut s = self.gate.lock()?;
            // A refusal may be known after current admission closed, but no
            // unknown child or pending owner obligation may be discarded.
            for id in [self.key.left, self.key.right] {
                if Gate::child(&s, id)?.state != ChildState::Active {
                    return Err(unavailable());
                }
            }
            let (l, r) = Gate::history_pair_mut(&mut s, self.key)?;
            if !left.known(l, self.key) || !right.known(r, self.key) {
                return Err(unavailable());
            }
            l.phase = HistoryPhase::Terminal;
            r.phase = HistoryPhase::Terminal;
            // Move only pre-owned optional candidates; no fallible work,
            // callbacks, allocator, Resource lock or destructor in gate.
            (
                left.prepared.as_mut().and_then(|p| p.candidate.take()),
                right.prepared.as_mut().and_then(|p| p.candidate.take()),
            )
        };
        if left.prepared.is_some() != lc.is_some()
            || right.prepared.is_some() != rc.is_some()
            || left.grant.consume_work(0).is_err()
            || right.grant.consume_work(0).is_err()
        {
            if let Some(c) = &mut lc {
                c.retain_unresolved();
            }
            if let Some(c) = &mut rc {
                c.retain_unresolved();
            }
            return Err(unavailable());
        }
        if let Some(c) = lc {
            if c.release_checked().is_err() {
                if let Some(c) = &mut rc {
                    c.retain_unresolved();
                }
                return Err(unavailable());
            }
        }
        if let Some(c) = rc {
            c.release_checked()?;
        }
        self.pending = false;
        Ok(HistoryFixtureDisposition::Refused)
    }

    pub fn finish(
        self,
        left: HistoryFixtureComparisonSide<'_, 'p, 'a>,
        right: HistoryFixtureComparisonSide<'_, 'p, 'a>,
    ) -> Result<HistoryFixtureDisposition> {
        self.finish_inner(left, right, None)
    }

    /// Exact terminal provenance for selected private fixture only. A
    /// successful disposition does not prove Security entitlement, actual
    /// provider retention, or correctness of any externally computed value.
    pub fn finish_disclosure<'s>(
        self,
        left: HistoryFixtureComparisonSide<'_, 'p, 'a>,
        right: HistoryFixtureComparisonSide<'_, 'p, 'a>,
        slot: &'s HistoryFixtureComparisonSlot<'p, 'a>,
    ) -> Result<HistoryFixtureComparisonTerminal<'s, 'p, 'a>> {
        if !core::ptr::eq(self.gate, slot.gate) || self.key != slot.key {
            return Err(denied());
        }
        match self.finish_inner(left, right, Some(slot))? {
            HistoryFixtureDisposition::TransferredDiagnostic => {
                Ok(HistoryFixtureComparisonTerminal { slot })
            }
            HistoryFixtureDisposition::Refused => Err(denied()),
        }
    }

    fn finish_inner(
        mut self,
        mut left: HistoryFixtureComparisonSide<'_, 'p, 'a>,
        mut right: HistoryFixtureComparisonSide<'_, 'p, 'a>,
        slot: Option<&HistoryFixtureComparisonSlot<'p, 'a>>,
    ) -> Result<HistoryFixtureDisposition> {
        if !left.matches(self.gate, self.key.left)
            || !right.matches(self.gate, self.key.right)
            || left.grant.consume_work(0).is_err()
            || right.grant.consume_work(0).is_err()
        {
            return Err(denied());
        }
        let (accepted, moved_left, moved_right) = {
            let mut s = self.gate.lock()?;
            let mut eligible = Gate::history_current(&s, self.key.left).is_ok()
                && Gate::history_current(&s, self.key.right).is_ok();
            for id in [self.key.left, self.key.right] {
                let h = Gate::history(&mut s, id)?;
                if slot.is_some() != h.comparison_disclosure.is_some() {
                    return Err(denied());
                }
                eligible &= h.comparison_disclosure != Some(false);
                if h.comparison != Some(self.key)
                    || h.phase != HistoryPhase::Prepared
                    || h.local_source != HistoryLocalSourceWork::LocallyDrained
                    || h.provider_work != HistoryProviderDiagnosticWork::ResourceSettled
                    || h.retention_work != HistoryRetentionDiagnosticWork::Held
                {
                    return Err(unavailable());
                }
            }
            // Both exact independent source roles checked under one lock.
            // No allocation, Resource lock, callback or destruction here.
            let (left_record, right_record) = Gate::history_pair_mut(&mut s, self.key)?;
            left_record.phase = HistoryPhase::Terminal;
            right_record.phase = HistoryPhase::Terminal;
            if eligible {
                (
                    true,
                    left.prepared.candidate.take(),
                    right.prepared.candidate.take(),
                )
            } else {
                (false, None, None)
            }
        };
        let a = moved_left.or_else(|| left.prepared.candidate.take());
        let b = moved_right.or_else(|| right.prepared.candidate.take());
        let (mut a, mut b) = match (a, b) {
            (Some(a), Some(b)) => (a, b),
            (mut a, mut b) => {
                if let Some(candidate) = &mut a {
                    candidate.retain_unresolved();
                }
                if let Some(candidate) = &mut b {
                    candidate.retain_unresolved();
                }
                return Err(unavailable());
            }
        };
        if left.grant.consume_work(0).is_err() || right.grant.consume_work(0).is_err() {
            a.retain_unresolved();
            b.retain_unresolved();
            return Err(unavailable());
        }
        // Both independent known diagnostic buffers must settle; a failed
        // first release never becomes authority to refund the second.
        if a.release_checked().is_err() {
            b.retain_unresolved();
            return Err(unavailable());
        }
        if b.release_checked().is_err() {
            return Err(unavailable());
        }
        self.pending = false;
        Ok(if accepted {
            HistoryFixtureDisposition::TransferredDiagnostic
        } else {
            HistoryFixtureDisposition::Refused
        })
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl Drop for HistoryFixtureComparison<'_, '_> {
    fn drop(&mut self) {
        if self.pending {
            self.unknown();
        }
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'p, 'a> HistoricalFixtureRegistration<'p, 'a> {
    pub const fn point_kind(&self) -> HistoryFixturePointKind {
        self.kind
    }
    pub fn slots(
        &self,
    ) -> Result<(
        HistoryFixturePolicySlot<'_, 'p, 'a>,
        HistoryFixtureSourceSlot<'_, 'p, 'a>,
    )> {
        let mut s = self.gate.lock()?;
        Gate::history_current(&s, self.id)?;
        let h = Gate::history(&mut s, self.id)?;
        if h.slots || h.phase != HistoryPhase::Registered {
            return Err(denied());
        }
        h.slots = true;
        Ok((
            HistoryFixturePolicySlot { registration: self },
            HistoryFixtureSourceSlot { registration: self },
        ))
    }
    pub fn attempt(&self, grant: &RequestGrant<'a>) -> Result<HistoryFixtureAttempt<'_, 'p, 'a>> {
        if !self.lineage.matches_grant(grant) {
            return Err(denied());
        }
        let mut s = self.gate.lock()?;
        Gate::history_current(&s, self.id)?;
        let h = Gate::history(&mut s, self.id)?;
        if !h.slots || h.phase != HistoryPhase::Registered {
            return Err(denied());
        }
        h.phase = HistoryPhase::Attempted;
        Ok(HistoryFixtureAttempt { registration: self })
    }
    fn recheck_prepared(
        &self,
        prepared: &HistoryFixturePrepared<'_, 'p, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        let r = self;
        if !core::ptr::eq(r, prepared.registration)
            || !r.lineage.matches_grant(grant)
            || !prepared
                .candidate
                .as_ref()
                .is_some_and(|c| prepared.custody.matches(c) && r.lineage.matches_buffer(c))
        {
            return Err(denied());
        }
        let mut s = r.gate.lock()?;
        Gate::history_current(&s, r.id)?;
        let h = Gate::history(&mut s, r.id)?;
        if h.phase != HistoryPhase::Prepared || h.local_source == HistoryLocalSourceWork::Pending {
            return Err(denied());
        }
        Ok(())
    }
    fn current(&self) -> Result<()> {
        Gate::history_current(&*self.gate.lock()?, self.id)
    }
    fn change(&self, event: u8) -> Result<()> {
        let mut s = self.gate.lock()?;
        let h = Gate::history(&mut s, self.id)?;
        match event {
            0 => h.policy_revoked = true,
            1 => h.source_invalid = true,
            _ => h.cancelled = true,
        }
        Ok(())
    }
    fn unknown(&self) {
        self.gate.unresolved(self.id);
        if let Ok(mut s) = self.gate.lock() {
            if let Ok(h) = Gate::history(&mut s, self.id) {
                h.phase = HistoryPhase::Unresolved;
            }
        }
    }
    pub fn settle(mut self, mut grant: RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_root_grant(&grant) {
            // If the moved grant is a descendant of the original attempt,
            // retain it rather than refunding debt on ambiguous settlement.
            // An unrelated grant must not be poisoned by this origin.
            if self.lineage.matches_grant(&grant) {
                grant.retain_unresolved();
            }
            return Err(denied());
        }
        let known = self.gate.lock().and_then(|mut s| {
            let h = Gate::history(&mut s, self.id)?;
            // Registered/Attempted with no prepared custody can explicitly
            // drain as diagnostic refusal. Pending source work cannot.
            Ok(
                !matches!(h.phase, HistoryPhase::Prepared | HistoryPhase::Unresolved)
                    && h.local_source != HistoryLocalSourceWork::Pending
                    && h.provider_work != HistoryProviderDiagnosticWork::Pending
                    && matches!(
                        h.retention_work,
                        HistoryRetentionDiagnosticWork::NotStarted
                            | HistoryRetentionDiagnosticWork::ResourceSettled
                    )
                    && (h.comparison.is_none() || h.phase == HistoryPhase::Terminal),
            )
        });
        if !matches!(known, Ok(true)) {
            // We now own the exact original root grant. Never turn unknown
            // source/transfer debt into a successful refund via Drop.
            grant.retain_unresolved();
            self.unknown();
            return Err(unavailable());
        }
        let Some(pin) = self.pin.take() else {
            grant.retain_unresolved();
            self.unknown();
            return Err(unavailable());
        };
        if pin.release_checked().is_err() {
            grant.retain_unresolved();
            self.unknown();
            return Err(unavailable());
        }
        if grant.release_checked().is_err() {
            self.unknown();
            return Err(unavailable());
        }
        // Keep the original history obligation counted until both owner
        // charges settle. The outer durable provider's retirement cannot
        // attest this fixture's unresolved accounting.
        {
            let mut s = self.gate.lock()?;
            Gate::history(&mut s, self.id)?;
            s.book.as_mut_slice()[self.id.slot]
                .as_mut()
                .ok_or_else(denied)?
                .history = None;
        }
        self.gate.finish_child(self.id)
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl Drop for HistoricalFixtureRegistration<'_, '_> {
    fn drop(&mut self) {
        if let Some(mut pin) = self.pin.take() {
            self.unknown();
            pin.retain_unresolved();
        }
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
macro_rules! history_slot_access {
    () => {
        pub fn identity(&self) -> &crate::database_id::DurableIdentity<'p, 'a> {
            &self.registration.identity
        }
        pub fn scope(&self) -> crate::context::DurableScope {
            self.registration.scope
        }
        pub fn point(&self) -> &HistoryFixturePoint<'p> {
            &self.registration.point
        }
        pub const fn point_kind(&self) -> HistoryFixturePointKind {
            self.registration.kind
        }
        pub fn validate_current(&self) -> Result<()> {
            self.registration.current()
        }
    };
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'p, 'a> HistoryFixturePolicySlot<'_, 'p, 'a> {
    history_slot_access!();
    /// Revalidate exact original policy-side staged custody. This is a
    /// diagnostic binding check, not an independently verified rights proof.
    pub fn recheck_prepared(
        &self,
        prepared: &HistoryFixturePrepared<'_, 'p, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        self.registration.recheck_prepared(prepared, grant)
    }
    pub fn revoke(&self) -> Result<()> {
        self.registration.change(0)
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'s, 'p, 'a> HistoryFixtureSourceSlot<'s, 'p, 'a> {
    history_slot_access!();
    /// Begin the original owner's local diagnostic work once, before actual
    /// source lookup. The separately reviewed source owner must perform its
    /// own real source checks. No source contents, rights or proof arise here.
    pub fn begin_local_work(
        &self,
        attempt: &HistoryFixtureAttempt<'_, 'p, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<HistoryFixtureSourceWork<'s, 'p, 'a>> {
        if !attempt.matches_source_slot(self) || !attempt.lineage().matches_grant(grant) {
            return Err(denied());
        }
        let r = self.registration;
        let mut s = r.gate.lock()?;
        Gate::history_current(&s, r.id)?;
        let h = Gate::history(&mut s, r.id)?;
        if h.phase != HistoryPhase::Attempted
            || h.local_source != HistoryLocalSourceWork::NotStarted
        {
            return Err(denied());
        }
        h.local_source = HistoryLocalSourceWork::Pending;
        Ok(HistoryFixtureSourceWork {
            registration: r,
            pending: true,
        })
    }
    /// Register once before actual independent provider work. The host must
    /// separately validate the original concrete Native/Platform drain result.
    pub fn begin_provider_work(
        &self,
        attempt: &HistoryFixtureAttempt<'_, 'p, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<(
        HistoryFixtureProviderWork<'s, 'p, 'a>,
        samueldb_resource::DiagnosticDrainCharge<'a>,
    )> {
        if !attempt.matches_source_slot(self) || !attempt.lineage().matches_grant(grant) {
            return Err(denied());
        }
        let r = self.registration;
        // Check before allocating the actual split charge; recheck while
        // committing the one local diagnostic obligation.
        {
            let mut s = r.gate.lock()?;
            Gate::history_current(&s, r.id)?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase != HistoryPhase::Attempted
                || h.provider_work != HistoryProviderDiagnosticWork::NotStarted
            {
                return Err(denied());
            }
        }
        let (charge, expectation) = grant.diagnostic_drain_charge()?;
        let registered = (|| {
            let mut s = r.gate.lock()?;
            Gate::history_current(&s, r.id)?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase != HistoryPhase::Attempted
                || h.provider_work != HistoryProviderDiagnosticWork::NotStarted
            {
                return Err(denied());
            }
            h.provider_work = HistoryProviderDiagnosticWork::Pending;
            Ok(())
        })();
        if let Err(error) = registered {
            // No actual provider work dispatched. Independently known local
            // accounting cleanup, never inferred provider drain.
            if charge.finish_local().is_err() {
                r.unknown();
                return Err(unavailable());
            }
            return Err(error);
        }
        Ok((
            HistoryFixtureProviderWork {
                registration: r,
                expectation,
                pending: true,
            },
            charge,
        ))
    }
    /// Enroll a distinct original retained-source diagnostic obligation
    /// before terminal transfer. The concrete Native/Platform owner holds
    /// the actual exclusive retained fence independently.
    pub fn begin_retention_work(
        &self,
        attempt: &HistoryFixtureAttempt<'_, 'p, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<(
        HistoryFixtureRetentionWork<'s, 'p, 'a>,
        samueldb_resource::DiagnosticDrainCharge<'a>,
    )> {
        let r = self.registration;
        if !attempt.matches_source_slot(self) || !r.lineage.matches_grant(grant) {
            return Err(denied());
        }
        {
            let mut s = r.gate.lock()?;
            Gate::history_current(&s, r.id)?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase != HistoryPhase::Attempted
                || h.provider_work == HistoryProviderDiagnosticWork::NotStarted
                || h.retention_work != HistoryRetentionDiagnosticWork::NotStarted
            {
                return Err(denied());
            }
        }
        let (charge, expectation) = grant.diagnostic_drain_charge()?;
        let registered = (|| {
            let mut s = r.gate.lock()?;
            Gate::history_current(&s, r.id)?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase != HistoryPhase::Attempted
                || h.provider_work == HistoryProviderDiagnosticWork::NotStarted
                || h.retention_work != HistoryRetentionDiagnosticWork::NotStarted
            {
                return Err(denied());
            }
            h.retention_work = HistoryRetentionDiagnosticWork::Held;
            Ok(())
        })();
        if let Err(error) = registered {
            // No new physical work dispatched. Checked Resource-only cleanup.
            if charge.finish_local().is_err() {
                r.unknown();
                return Err(unavailable());
            }
            return Err(error);
        }
        Ok((
            HistoryFixtureRetentionWork {
                registration: r,
                expectation: Some(expectation),
            },
            charge,
        ))
    }
    /// Revalidate exact original source-side staged custody.
    pub fn recheck_prepared(
        &self,
        prepared: &HistoryFixturePrepared<'_, 'p, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        self.registration.recheck_prepared(prepared, grant)
    }
    pub fn invalidate(&self) -> Result<()> {
        self.registration.change(1)
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'a> HistoryFixtureSourceWork<'_, '_, 'a> {
    /// Local diagnostic disposition only. The trusted fixture source owner
    /// consumes this after exact original marker completion or independently
    /// known synchronous local cleanup without exposing a fact. Revocation
    /// and cancellation are not cleanup proofs. No physical retirement is
    /// authorized by this method; no ordinary result can be minted.
    pub fn finish_local(mut self, grant: &mut RequestGrant<'a>) -> Result<()> {
        let r = self.registration;
        if !r.lineage.matches_grant(grant) || grant.consume_work(0).is_err() {
            return Err(denied());
        }
        {
            let mut s = r.gate.lock()?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase == HistoryPhase::Unresolved
                || h.local_source != HistoryLocalSourceWork::Pending
            {
                return Err(unavailable());
            }
            h.local_source = HistoryLocalSourceWork::LocallyDrained;
        }
        self.pending = false;
        Ok(())
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl Drop for HistoryFixtureSourceWork<'_, '_, '_> {
    fn drop(&mut self) {
        if self.pending {
            self.registration.unknown();
        }
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'a> HistoryFixtureProviderWork<'_, '_, 'a> {
    /// Consume the exact original Resource accounting result. Concrete
    /// Native/Platform drain proof is checked separately by the fixture host.
    pub fn finish_local(
        mut self,
        settled: samueldb_resource::DiagnosticDrainSettled<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let r = self.registration;
        if !self.expectation.matches(&settled)
            || !r.lineage.matches_grant(grant)
            || grant.consume_work(0).is_err()
        {
            return Err(denied());
        }
        {
            let mut s = r.gate.lock()?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase == HistoryPhase::Unresolved
                || h.provider_work != HistoryProviderDiagnosticWork::Pending
            {
                return Err(unavailable());
            }
            h.provider_work = HistoryProviderDiagnosticWork::ResourceSettled;
        }
        self.pending = false;
        Ok(())
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl Drop for HistoryFixtureProviderWork<'_, '_, '_> {
    fn drop(&mut self) {
        if self.pending {
            self.registration.unknown();
        }
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'s, 'p, 'a> HistoryFixtureRetentionWork<'s, 'p, 'a> {
    /// Consuming original retention obligation into a one-shot postterminal
    /// release token. Early attempted retirement fails closed.
    pub fn postterminal_release(
        mut self,
        grant: &RequestGrant<'a>,
    ) -> Result<HistoryFixtureRetentionRelease<'s, 'p, 'a>> {
        let r = self.registration;
        if !r.lineage.matches_grant(grant) {
            return Err(denied());
        }
        {
            let mut s = r.gate.lock()?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase != HistoryPhase::Terminal
                || h.retention_work != HistoryRetentionDiagnosticWork::Held
                || h.provider_work != HistoryProviderDiagnosticWork::ResourceSettled
            {
                return Err(unavailable());
            }
            h.retention_work = HistoryRetentionDiagnosticWork::ReleaseAuthorized;
        }
        let expectation = self.expectation.take().ok_or_else(unavailable)?;
        Ok(HistoryFixtureRetentionRelease {
            registration: r,
            expectation,
            pending: true,
        })
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl Drop for HistoryFixtureRetentionWork<'_, '_, '_> {
    fn drop(&mut self) {
        if self.expectation.is_some() {
            self.registration.unknown();
        }
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'a> HistoryFixtureRetentionRelease<'_, '_, 'a> {
    /// The original Native fixture owner calls before actual checked unlock.
    /// Validate exact retained charge and lineage, and consume dispatch once
    /// at the original terminal gate. Does not attest physical release.
    pub fn validate_charge(
        &mut self,
        charge: &samueldb_resource::DiagnosticDrainCharge<'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        let r = self.registration;
        if !self.expectation.matches_charge(charge)
            || !r.lineage.matches_grant(grant)
            || !charge.matches_attempt(grant)
        {
            r.unknown();
            return Err(denied());
        }
        let checked = (|| {
            let mut s = r.gate.lock()?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase != HistoryPhase::Terminal
                || h.retention_work != HistoryRetentionDiagnosticWork::ReleaseAuthorized
            {
                return Err(unavailable());
            }
            h.retention_work = HistoryRetentionDiagnosticWork::ReleaseDispatched;
            Ok(())
        })();
        if checked.is_err() {
            r.unknown();
        }
        checked
    }
    /// Consume exact Resource settlement after the separately checked
    /// Native/Platform retention release. No production proof is inferred.
    pub fn finish_local(
        mut self,
        settled: samueldb_resource::DiagnosticDrainSettled<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let r = self.registration;
        if !self.expectation.matches(&settled)
            || !r.lineage.matches_grant(grant)
            || grant.consume_work(0).is_err()
        {
            return Err(denied());
        }
        {
            let mut s = r.gate.lock()?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase != HistoryPhase::Terminal
                || h.retention_work != HistoryRetentionDiagnosticWork::ReleaseDispatched
            {
                return Err(unavailable());
            }
            h.retention_work = HistoryRetentionDiagnosticWork::ResourceSettled;
        }
        self.pending = false;
        Ok(())
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl Drop for HistoryFixtureRetentionRelease<'_, '_, '_> {
    fn drop(&mut self) {
        if self.pending {
            self.registration.unknown();
        }
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'s, 'p, 'a> HistoryFixtureAttempt<'s, 'p, 'a> {
    pub fn identity(&self) -> &crate::database_id::DurableIdentity<'p, 'a> {
        &self.registration.identity
    }
    pub fn scope(&self) -> crate::context::DurableScope {
        self.registration.scope
    }
    pub fn point(&self) -> &HistoryFixturePoint<'p> {
        &self.registration.point
    }
    pub const fn point_kind(&self) -> HistoryFixturePointKind {
        self.registration.kind
    }
    pub fn lineage(&self) -> samueldb_resource::AttemptLineage<'a> {
        self.registration.lineage
    }
    pub fn validate_current(&self, grant: &RequestGrant<'a>) -> Result<()> {
        if !self.lineage().matches_grant(grant) {
            return Err(denied());
        }
        self.registration.current()
    }
    pub fn matches_policy_slot(&self, slot: &HistoryFixturePolicySlot<'_, 'p, 'a>) -> bool {
        core::ptr::eq(self.registration, slot.registration)
    }
    pub fn matches_source_slot(&self, slot: &HistoryFixtureSourceSlot<'_, 'p, 'a>) -> bool {
        core::ptr::eq(self.registration, slot.registration)
    }
    pub fn cancel(&self) -> Result<()> {
        self.registration.change(2)
    }
    pub fn cancellation(&self) -> HistoryFixtureCancel<'s, 'p, 'a> {
        HistoryFixtureCancel {
            registration: self.registration,
        }
    }
    pub fn prepare_diagnostic(
        self,
        candidate: ChargedBuffer<'a, Vec<u8>>,
        grant: &RequestGrant<'a>,
    ) -> Result<HistoryFixturePrepared<'s, 'p, 'a>> {
        let checked = (|| {
            self.validate_current(grant)?;
            if !self.lineage().matches_buffer(&candidate) {
                return Err(denied());
            }
            let r = self.registration;
            let mut s = r.gate.lock()?;
            Gate::history_current(&s, r.id)?;
            let h = Gate::history(&mut s, r.id)?;
            if h.phase != HistoryPhase::Attempted
                || h.local_source == HistoryLocalSourceWork::Pending
            {
                return Err(denied());
            }
            h.phase = HistoryPhase::Prepared;
            Ok(())
        })();
        if let Err(e) = checked {
            if candidate.release_checked().is_err() {
                self.registration.unknown();
                return Err(unavailable());
            }
            return Err(e);
        }
        Ok(HistoryFixturePrepared {
            registration: self.registration,
            custody: candidate.custody(),
            candidate: Some(candidate),
        })
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl<'p, 'a> HistoryFixturePrepared<'_, 'p, 'a> {
    pub fn finish(self, grant: &mut RequestGrant<'a>) -> Result<HistoryFixtureDisposition> {
        self.finish_inner(None, grant, None)
    }
    /// Diagnostic terminal transfer while the original retention obligation
    /// remains counted. Concrete retained fence recheck is independent.
    pub fn finish_retained(
        self,
        retention: &HistoryFixtureRetentionWork<'_, 'p, 'a>,
        retained_charge: &samueldb_resource::DiagnosticDrainCharge<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<HistoryFixtureDisposition> {
        self.finish_inner(Some((retention, retained_charge)), grant, None)
    }
    /// Selected private fixture only. Exact terminal provenance for the
    /// original policy slot, after the owner-local source work and independent
    /// retention obligations qualified. Actual Security entitlement and
    /// physical owner proof remain independently required by the host.
    pub fn finish_disclosure_retained<'u, 's>(
        self,
        retention: &HistoryFixtureRetentionWork<'_, 'p, 'a>,
        retained_charge: &samueldb_resource::DiagnosticDrainCharge<'a>,
        grant: &mut RequestGrant<'a>,
        slot: &'u HistoryFixturePolicySlot<'s, 'p, 'a>,
    ) -> Result<HistoryFixturePointTerminal<'u, 's, 'p, 'a>> {
        if !core::ptr::eq(self.registration, slot.registration) {
            return Err(denied());
        }
        match self.finish_inner(Some((retention, retained_charge)), grant, Some(slot))? {
            HistoryFixtureDisposition::TransferredDiagnostic => {
                Ok(HistoryFixturePointTerminal { slot })
            }
            HistoryFixtureDisposition::Refused => Err(denied()),
        }
    }
    fn finish_inner(
        mut self,
        retention: Option<(
            &HistoryFixtureRetentionWork<'_, 'p, 'a>,
            &samueldb_resource::DiagnosticDrainCharge<'a>,
        )>,
        grant: &mut RequestGrant<'a>,
        disclosure: Option<&HistoryFixturePolicySlot<'_, 'p, 'a>>,
    ) -> Result<HistoryFixtureDisposition> {
        let r = self.registration;
        if !r.lineage.matches_grant(grant) || grant.consume_work(0).is_err() {
            return Err(denied());
        }
        let candidate_matches = self
            .candidate
            .as_ref()
            .is_some_and(|c| self.custody.matches(c) && r.lineage.matches_buffer(c));
        let moved = {
            let mut s = r.gate.lock()?;
            let eligible = Gate::history_current(&s, r.id).is_ok() && candidate_matches;
            let h = Gate::history(&mut s, r.id)?;
            let retention_matches = match retention {
                None => h.retention_work == HistoryRetentionDiagnosticWork::NotStarted,
                Some((work, retained_charge)) => {
                    core::ptr::eq(work.registration, r)
                        && work
                            .expectation
                            .as_ref()
                            .is_some_and(|expected| expected.matches_charge(retained_charge))
                        && retained_charge.matches_attempt(grant)
                        && h.retention_work == HistoryRetentionDiagnosticWork::Held
                        && h.provider_work == HistoryProviderDiagnosticWork::ResourceSettled
                }
            };
            if disclosure.is_some() && h.local_source != HistoryLocalSourceWork::LocallyDrained {
                return Err(unavailable());
            }
            if !retention_matches
                || h.comparison.is_some()
                || h.phase != HistoryPhase::Prepared
                || h.local_source == HistoryLocalSourceWork::Pending
                || h.provider_work == HistoryProviderDiagnosticWork::Pending
            {
                return Err(unavailable());
            }
            h.phase = HistoryPhase::Terminal;
            if eligible {
                self.candidate.take()
            } else {
                None
            }
        };
        let accepted = moved.is_some();
        let mut candidate = moved
            .or_else(|| self.candidate.take())
            .ok_or_else(unavailable)?;
        if grant.consume_work(0).is_err() {
            candidate.retain_unresolved();
            r.unknown();
            return Err(unavailable());
        }
        if candidate.release_checked().is_err() {
            r.unknown();
            return Err(unavailable());
        }
        Ok(if accepted {
            HistoryFixtureDisposition::TransferredDiagnostic
        } else {
            HistoryFixtureDisposition::Refused
        })
    }
}
#[cfg(feature = "d1c-historical-release-fixture")]
impl Drop for HistoryFixturePrepared<'_, '_, '_> {
    fn drop(&mut self) {
        if let Some(candidate) = &mut self.candidate {
            self.registration.unknown();
            candidate.retain_unresolved();
        }
    }
}

#[cfg(all(test, feature = "d1c-historical-release-fixture"))]
#[test]
fn linked_fixture_unknown_and_wrong_root_preserve_original_gate_debt() {
    use crate::database_id::{DatabaseId, DurableIdentity, InstanceIdentity, StoreId};
    use samueldb_registry::{LocalScope, Registry};
    use samueldb_resource::{Estimate, ResourceLedger};
    let bounds = Quantities::ZERO
        .with(Dimension::MemoryBytes, 10000)
        .with(Dimension::RetainedBytes, 10000)
        .with(Dimension::InputBytes, 1000)
        .with(Dimension::WorkUnits, 1000);
    for wrong_root in [true, false] {
        let owner = ResourceLedger::new(bounds);
        let mut outer = owner.admit(Estimate::known(bounds)).unwrap();
        let reg_bound = Quantities::ZERO
            .with(
                Dimension::MemoryBytes,
                Registry::required_book_bytes(1).unwrap(),
            )
            .with(Dimension::WorkUnits, 1);
        let registry = Registry::new(outer.split(reg_bound).unwrap(), 1).unwrap();
        let gate = Gate::new(&mut outer, 1).unwrap();
        // This low-level negative uses an inert synthetic identity only;
        // original real adopted lease is tested separately in database.rs.
        let view = registry.view().unwrap();
        let identity = DurableIdentity::new(
            InstanceIdentity::new(
                &view,
                DatabaseId::from_lease_sequence(1),
                LocalScope::from_reviewed_label([1; 16]),
            ),
            StoreId::new([2; 16]).unwrap(),
            [3; 32],
            view.generation(),
        );
        let scope = crate::context::DurableScope::new([4; 16], [5; 16], 1).unwrap();
        let point = HistoryFixturePoint {
            store: [2; 16],
            source_digest: [6; 32],
            extent_digest: [7; 32],
            base_frontier: 0,
            commit: 4,
            catalog_epoch: 3,
            object: [8; 16],
            key: b"k",
            projection: &[[9; 16]],
        };
        let parent = outer.split(outer.held()).unwrap();
        let (registration, mut grant) = gate
            .register_history_fixture(identity, scope, point, parent)
            .unwrap();
        if wrong_root {
            let child = grant.split(Quantities::ZERO).unwrap();
            assert!(registration.settle(child).is_err());
            let _ = grant.release_checked();
        } else {
            let (_policy, _source) = registration.slots().unwrap();
            let attempt = registration.attempt(&grant).unwrap();
            let mut candidate = grant.try_retained_vector::<u8>(1).unwrap();
            candidate.try_push(3).unwrap();
            let prepared = attempt.prepare_diagnostic(candidate, &grant).unwrap();
            // Dropped prepared custody is never implicit drain.
            drop(prepared);
            assert!(registration.settle(grant).is_err());
        }
        assert_eq!(gate.state(), LifecycleState::Unavailable);
        assert!(gate.active_children().unwrap());
        assert!(gate.release_resolved_children().is_err());
        assert!(owner.snapshot().is_err());
    }
}

#[cfg(all(test, feature = "d1c-historical-release-fixture"))]
#[test]
fn linked_local_source_pending_and_lost_work_preserve_gate_debt() {
    use crate::database_id::{DatabaseId, DurableIdentity, InstanceIdentity, StoreId};
    use samueldb_registry::{LocalScope, Registry};
    use samueldb_resource::{Estimate, ResourceLedger};
    let bounds = Quantities::ZERO
        .with(Dimension::MemoryBytes, 10000)
        .with(Dimension::RetainedBytes, 10000)
        .with(Dimension::InputBytes, 1000)
        .with(Dimension::WorkUnits, 1000);
    for mode in [0, 1, 2] {
        let foreign = ResourceLedger::new(bounds);
        let owner = ResourceLedger::new(bounds);
        let mut outer = owner.admit(Estimate::known(bounds)).unwrap();
        let reg_bound = Quantities::ZERO
            .with(
                Dimension::MemoryBytes,
                Registry::required_book_bytes(1).unwrap(),
            )
            .with(Dimension::WorkUnits, 1);
        let registry = Registry::new(outer.split(reg_bound).unwrap(), 1).unwrap();
        let gate = Gate::new(&mut outer, 1).unwrap();
        // This low-level negative uses an inert synthetic identity only;
        // original real adopted lease is tested separately in database.rs.
        let view = registry.view().unwrap();
        let identity = DurableIdentity::new(
            InstanceIdentity::new(
                &view,
                DatabaseId::from_lease_sequence(1),
                LocalScope::from_reviewed_label([1; 16]),
            ),
            StoreId::new([2; 16]).unwrap(),
            [3; 32],
            view.generation(),
        );
        let scope = crate::context::DurableScope::new([4; 16], [5; 16], 1).unwrap();
        let point = HistoryFixturePoint {
            store: [2; 16],
            source_digest: [6; 32],
            extent_digest: [7; 32],
            base_frontier: 0,
            commit: 4,
            catalog_epoch: 3,
            object: [8; 16],
            key: b"k",
            projection: &[[9; 16]],
        };
        let parent = outer.split(outer.held()).unwrap();
        let (registration, grant) = gate
            .register_history_fixture(identity, scope, point, parent)
            .unwrap();
        let (policy, source) = registration.slots().unwrap();
        let attempt = registration.attempt(&grant).unwrap();
        let work = source.begin_local_work(&attempt, &grant).unwrap();
        match mode {
            0 => {
                // Explicit revoke is not source cleanup; leaking the move-only
                // token cannot make later registration settlement attest drain.
                policy.revoke().unwrap();
                core::mem::forget(work);
            }
            1 => {
                // Loss of observed local work immediately fences the gate.
                drop(work);
                assert_eq!(gate.state(), LifecycleState::Unavailable);
            }
            _ => {
                let mut wrong = foreign.admit(Estimate::known(bounds)).unwrap();
                assert!(work.finish_local(&mut wrong).is_err());
                wrong.release_checked().unwrap();
                assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
            }
        }
        assert!(registration.settle(grant).is_err());
        assert_eq!(gate.state(), LifecycleState::Unavailable);
        assert!(gate.active_children().unwrap());
        assert!(gate.release_resolved_children().is_err());
        assert!(owner.snapshot().is_err());
    }
}

#[cfg(all(test, feature = "d1c-historical-release-fixture"))]
#[test]
fn linked_provider_pending_and_unmatched_marker_preserve_original_debt() {
    use crate::database_id::{DatabaseId, DurableIdentity, InstanceIdentity, StoreId};
    use samueldb_registry::{LocalScope, Registry};
    use samueldb_resource::{Estimate, ResourceLedger};
    let bounds = Quantities::ZERO
        .with(Dimension::MemoryBytes, 10000)
        .with(Dimension::RetainedBytes, 10000)
        .with(Dimension::InputBytes, 1000)
        .with(Dimension::WorkUnits, 1000);
    for mode in [0, 1, 2] {
        let owner = ResourceLedger::new(bounds);
        let mut outer = owner.admit(Estimate::known(bounds)).unwrap();
        let reg_bound = Quantities::ZERO
            .with(
                Dimension::MemoryBytes,
                Registry::required_book_bytes(1).unwrap(),
            )
            .with(Dimension::WorkUnits, 1);
        let registry = Registry::new(outer.split(reg_bound).unwrap(), 1).unwrap();
        let gate = Gate::new(&mut outer, 1).unwrap();
        // This low-level negative uses an inert synthetic identity only;
        // original real adopted lease is tested separately in database.rs.
        let view = registry.view().unwrap();
        let identity = DurableIdentity::new(
            InstanceIdentity::new(
                &view,
                DatabaseId::from_lease_sequence(1),
                LocalScope::from_reviewed_label([1; 16]),
            ),
            StoreId::new([2; 16]).unwrap(),
            [3; 32],
            view.generation(),
        );
        let scope = crate::context::DurableScope::new([4; 16], [5; 16], 1).unwrap();
        let point = HistoryFixturePoint {
            store: [2; 16],
            source_digest: [6; 32],
            extent_digest: [7; 32],
            base_frontier: 0,
            commit: 4,
            catalog_epoch: 3,
            object: [8; 16],
            key: b"k",
            projection: &[[9; 16]],
        };
        let parent = outer.split(outer.held()).unwrap();
        let (registration, mut grant) = gate
            .register_history_fixture(identity, scope, point, parent)
            .unwrap();
        let (_policy, source) = registration.slots().unwrap();
        let attempt = registration.attempt(&grant).unwrap();
        let (prior, _) = grant.diagnostic_drain_charge().unwrap();
        let prior_marker = prior.finish_local().unwrap();
        let (work, charge) = source.begin_provider_work(&attempt, &mut grant).unwrap();
        let local = source.begin_local_work(&attempt, &grant).unwrap();
        local.finish_local(&mut grant).unwrap();
        match mode {
            0 => {
                // Local source finished, but provider obligation still
                // pending: neither a local marker nor dropped handle clears it.
                let mut candidate = grant.try_retained_vector::<u8>(1).unwrap();
                candidate.try_push(3).unwrap();
                let prepared = attempt.prepare_diagnostic(candidate, &grant).unwrap();
                source.recheck_prepared(&prepared, &grant).unwrap();
                assert!(prepared.finish(&mut grant).is_err());
                drop(work);
                drop(charge);
            }
            1 => {
                // Prior settlement from the same attempt is not this charge.
                assert!(work.finish_local(prior_marker, &mut grant).is_err());
                drop(charge);
            }
            _ => {
                // Even an exact settled charge does not clear counted work
                // if the original token is lost rather than consumed.
                let marker = charge.finish_local().unwrap();
                core::mem::forget(work);
                drop(marker);
            }
        }
        assert!(registration.settle(grant).is_err());
        assert_eq!(gate.state(), LifecycleState::Unavailable);
        assert!(gate.active_children().unwrap());
        assert!(gate.release_resolved_children().is_err());
        assert!(owner.snapshot().is_err());
    }
}

#[cfg(all(test, feature = "d1c-historical-release-fixture"))]
#[test]
fn linked_retention_early_foreign_or_lost_retirement_preserves_debt() {
    use crate::database_id::{DatabaseId, DurableIdentity, InstanceIdentity, StoreId};
    use samueldb_registry::{LocalScope, Registry};
    use samueldb_resource::{Estimate, ResourceLedger};
    let bounds = Quantities::ZERO
        .with(Dimension::MemoryBytes, 10000)
        .with(Dimension::RetainedBytes, 10000)
        .with(Dimension::InputBytes, 1000)
        .with(Dimension::WorkUnits, 1000);
    for mode in [0, 1, 2, 3, 4, 5, 6] {
        let owner = ResourceLedger::new(bounds);
        let mut outer = owner.admit(Estimate::known(bounds)).unwrap();
        let reg_bound = Quantities::ZERO
            .with(
                Dimension::MemoryBytes,
                Registry::required_book_bytes(1).unwrap(),
            )
            .with(Dimension::WorkUnits, 1);
        let registry = Registry::new(outer.split(reg_bound).unwrap(), 1).unwrap();
        let gate = Gate::new(&mut outer, 1).unwrap();
        // This low-level negative uses an inert synthetic identity only;
        // original real adopted lease is tested separately in database.rs.
        let view = registry.view().unwrap();
        let identity = DurableIdentity::new(
            InstanceIdentity::new(
                &view,
                DatabaseId::from_lease_sequence(1),
                LocalScope::from_reviewed_label([1; 16]),
            ),
            StoreId::new([2; 16]).unwrap(),
            [3; 32],
            view.generation(),
        );
        let scope = crate::context::DurableScope::new([4; 16], [5; 16], 1).unwrap();
        let point = HistoryFixturePoint {
            store: [2; 16],
            source_digest: [6; 32],
            extent_digest: [7; 32],
            base_frontier: 0,
            commit: 4,
            catalog_epoch: 3,
            object: [8; 16],
            key: b"k",
            projection: &[[9; 16]],
        };
        let parent = outer.split(outer.held()).unwrap();
        let (registration, mut grant) = gate
            .register_history_fixture(identity, scope, point, parent)
            .unwrap();
        let (_policy, source) = registration.slots().unwrap();
        let attempt = registration.attempt(&grant).unwrap();
        let (provider, provider_charge) = source.begin_provider_work(&attempt, &mut grant).unwrap();
        let (retention, retention_charge) =
            source.begin_retention_work(&attempt, &mut grant).unwrap();
        provider
            .finish_local(provider_charge.finish_local().unwrap(), &mut grant)
            .unwrap();
        let local = source.begin_local_work(&attempt, &grant).unwrap();
        local.finish_local(&mut grant).unwrap();
        if mode == 0 {
            // A provider Resource marker does not authorize early retained
            // source retirement before terminal gate.
            assert!(retention.postterminal_release(&grant).is_err());
            drop(retention_charge);
        } else {
            let mut candidate = grant.try_retained_vector::<u8>(1).unwrap();
            candidate.try_push(3).unwrap();
            let prepared = attempt.prepare_diagnostic(candidate, &grant).unwrap();
            if mode == 1 {
                // Legacy finish cannot bypass enrolled retention.
                assert!(prepared.finish(&mut grant).is_err());
                drop(retention);
                drop(retention_charge);
            } else if mode == 5 {
                // Caller may directly settle Resource accounting, but that
                // destroys exact still-held charge identity. A fresh sibling
                // cannot substitute after early retirement.
                let _early = retention_charge.finish_local().unwrap();
                let (sibling, _) = grant.diagnostic_drain_charge().unwrap();
                assert!(prepared
                    .finish_retained(&retention, &sibling, &mut grant)
                    .is_err());
                drop(sibling);
                drop(retention);
            } else if mode == 6 {
                let (sibling, _) = grant.diagnostic_drain_charge().unwrap();
                assert!(prepared
                    .finish_retained(&retention, &sibling, &mut grant)
                    .is_err());
                drop(sibling);
                drop(retention_charge);
                drop(retention);
            } else {
                assert_eq!(
                    prepared
                        .finish_retained(&retention, &retention_charge, &mut grant)
                        .unwrap(),
                    HistoryFixtureDisposition::TransferredDiagnostic
                );
                let mut permit = retention.postterminal_release(&grant).unwrap();
                if mode == 2 {
                    let (sibling, _) = grant.diagnostic_drain_charge().unwrap();
                    assert!(permit.validate_charge(&sibling, &grant).is_err());
                    drop(sibling);
                    drop(permit);
                    drop(retention_charge);
                } else if mode == 3 {
                    // Dispatch is single-use. Duplicate dispatch fences the
                    // original, even though the exact charge is still held.
                    permit.validate_charge(&retention_charge, &grant).unwrap();
                    assert!(permit.validate_charge(&retention_charge, &grant).is_err());
                    drop(permit);
                    drop(retention_charge);
                } else {
                    // Even settling the charge cannot clear lost terminal
                    // permit. No inferred provider or retention drain.
                    permit.validate_charge(&retention_charge, &grant).unwrap();
                    let _marker = retention_charge.finish_local().unwrap();
                    core::mem::forget(permit);
                }
            }
        }
        assert!(registration.settle(grant).is_err());
        assert_eq!(gate.state(), LifecycleState::Unavailable);
        assert!(gate.active_children().unwrap());
        assert!(gate.release_resolved_children().is_err());
        assert!(owner.snapshot().is_err());
    }
}

#[cfg(all(test, feature = "d1c-historical-release-fixture"))]
#[test]
fn linked_comparison_bypass_swapped_or_lost_pair_preserves_both_obligations() {
    use crate::database_id::{DatabaseId, DurableIdentity, InstanceIdentity, StoreId};
    use samueldb_registry::{LocalScope, Registry};
    use samueldb_resource::{Estimate, ResourceLedger};
    fn stage<'s, 'p, 'a>(
        registration: &'s HistoricalFixtureRegistration<'p, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> (
        HistoryFixturePrepared<'s, 'p, 'a>,
        HistoryFixtureRetentionWork<'s, 'p, 'a>,
        samueldb_resource::DiagnosticDrainCharge<'a>,
    ) {
        let (_policy, source) = registration.slots().unwrap();
        let attempt = registration.attempt(grant).unwrap();
        let (provider, provider_charge) = source.begin_provider_work(&attempt, grant).unwrap();
        let (retention, charge) = source.begin_retention_work(&attempt, grant).unwrap();
        source
            .begin_local_work(&attempt, grant)
            .unwrap()
            .finish_local(grant)
            .unwrap();
        provider
            .finish_local(provider_charge.finish_local().unwrap(), grant)
            .unwrap();
        let mut candidate = grant.try_retained_vector::<u8>(1).unwrap();
        candidate.try_push(3).unwrap();
        (
            attempt.prepare_diagnostic(candidate, grant).unwrap(),
            retention,
            charge,
        )
    }
    let bounds = Quantities::ZERO
        .with(Dimension::MemoryBytes, 30000)
        .with(Dimension::RetainedBytes, 30000)
        .with(Dimension::InputBytes, 3000)
        .with(Dimension::WorkUnits, 3000);
    for mode in [0, 1, 2, 3, 4, 5, 6] {
        let owner = ResourceLedger::new(bounds);
        let mut outer = owner.admit(Estimate::known(bounds)).unwrap();
        let registry_bound = Quantities::ZERO
            .with(
                Dimension::MemoryBytes,
                Registry::required_book_bytes(1).unwrap(),
            )
            .with(Dimension::WorkUnits, 1);
        let registry = Registry::new(outer.split(registry_bound).unwrap(), 1).unwrap();
        let gate = Gate::new(&mut outer, 2).unwrap();
        let view = registry.view().unwrap();
        let identity = || {
            DurableIdentity::new(
                InstanceIdentity::new(
                    &view,
                    DatabaseId::from_lease_sequence(1),
                    LocalScope::from_reviewed_label([1; 16]),
                ),
                StoreId::new([2; 16]).unwrap(),
                [3; 32],
                view.generation(),
            )
        };
        let scope = crate::context::DurableScope::new([4; 16], [5; 16], 1).unwrap();
        let point = HistoryFixturePoint {
            store: [2; 16],
            source_digest: [6; 32],
            extent_digest: [7; 32],
            base_frontier: 0,
            commit: 4,
            catalog_epoch: 3,
            object: [8; 16],
            key: b"k",
            projection: &[[9; 16]],
        };
        let half = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::InputBytes, 1000)
            .with(Dimension::WorkUnits, 1000);
        let (left, mut lg) = gate
            .register_history_fixture(identity(), scope, point, outer.split(half).unwrap())
            .unwrap();
        let (right, mut rg) = gate
            .register_history_fixture(
                identity(),
                scope,
                HistoryFixturePoint { commit: 5, ..point },
                outer.split(half).unwrap(),
            )
            .unwrap();
        let pair = gate.bind_history_comparison(&left, &right).unwrap();
        match mode {
            0 => core::mem::forget(pair),
            1 => {
                let (p, r, c) = stage(&left, &mut lg);
                // Even exact original independent charge cannot bypass pair.
                assert!(p.finish_retained(&r, &c, &mut lg).is_err());
                drop(pair);
                drop(r);
                drop(c);
            }
            2 => {
                let (lp, lr, lc) = stage(&left, &mut lg);
                let (rp, rr, rc) = stage(&right, &mut rg);
                assert!(pair
                    .finish(
                        HistoryFixtureComparisonSide::new(rp, &rr, &rc, &mut rg),
                        HistoryFixtureComparisonSide::new(lp, &lr, &lc, &mut lg)
                    )
                    .is_err());
                drop(lr);
                drop(lc);
                drop(rr);
                drop(rc);
            }
            4 => {
                let (_policy, source) = right.slots().unwrap();
                let attempt = right.attempt(&rg).unwrap();
                let work = source.begin_local_work(&attempt, &rg).unwrap();
                core::mem::forget(work);
                assert!(pair
                    .refuse_known(
                        HistoryFixtureComparisonRefusalSide::unprepared(&left, None, &mut lg),
                        HistoryFixtureComparisonRefusalSide::unprepared(&right, None, &mut rg),
                    )
                    .is_err());
            }
            6 => {
                let _slot = pair.disclosure_slot().unwrap();
                let (lp, lr, lc) = stage(&left, &mut lg);
                let (rp, rr, rc) = stage(&right, &mut rg);
                // Legacy gate cannot bypass enrollment of the separate
                // derived slot, even with exact original independent charges.
                assert!(pair
                    .finish(
                        HistoryFixtureComparisonSide::new(lp, &lr, &lc, &mut lg),
                        HistoryFixtureComparisonSide::new(rp, &rr, &rc, &mut rg)
                    )
                    .is_err());
                drop(lr);
                drop(lc);
                drop(rr);
                drop(rc);
            }
            5 => {
                let (p, r, c) = stage(&left, &mut lg);
                // Omission of a still-owned prepared candidate cannot assert
                // known refusal, even with the correct retained charge.
                assert!(pair
                    .refuse_known(
                        HistoryFixtureComparisonRefusalSide::unprepared(
                            &left,
                            Some((&r, &c)),
                            &mut lg
                        ),
                        HistoryFixtureComparisonRefusalSide::unprepared(&right, None, &mut rg),
                    )
                    .is_err());
                drop(p);
                drop(r);
                drop(c);
            }
            _ => {
                // One role staged, second role never proved complete. Losing
                // the pair cannot publish either staged candidate.
                let (p, r, c) = stage(&left, &mut lg);
                drop(pair);
                drop(p);
                drop(r);
                drop(c);
            }
        }
        assert!(left.settle(lg).is_err());
        assert!(right.settle(rg).is_err());
        assert_eq!(gate.state(), LifecycleState::Unavailable);
        assert!(gate.active_children().unwrap());
        assert!(gate.release_resolved_children().is_err());
        assert!(owner.snapshot().is_err());
    }
}
