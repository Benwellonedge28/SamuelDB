//! Private charged immutable roots and exact registries. Only metadata and
//! existing reserved slots are moved while locked; destruction is detached.
use crate::engine::ProviderOwner;
use crate::snapshot::{Child, ReadBorrow, ReadPin, RootKey};
use samueldb_core::{database_id::InstanceIdentity, SnapshotStamp};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, Dimension, RequestGrant};
use samueldb_storage_api::{MemberAccessScope, PreparedRootPayload};

pub(crate) fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
pub(crate) fn stale() -> G1vError {
    G1vError::refusal(ErrorCode::Serialization, OperationPhase::Publication)
}
pub(crate) fn unavailable() -> G1vError {
    G1vError::unavailable_fence(OperationPhase::Admission)
}
pub(crate) fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
pub(crate) fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
pub(crate) fn busy() -> G1vError {
    G1vError::refusal(ErrorCode::Busy, OperationPhase::Admission)
}
pub(crate) fn cancelled() -> G1vError {
    G1vError::refusal(ErrorCode::Cancelled, OperationPhase::Admission)
}
pub(crate) fn deadline() -> G1vError {
    G1vError::refusal(ErrorCode::Deadline, OperationPhase::Admission)
}

pub(crate) struct Counter(Option<u64>);
impl Counter {
    pub const fn new(first: u64) -> Self {
        Self(Some(first))
    }
    pub fn issue(&mut self) -> Result<u64> {
        let n = self.0.ok_or_else(overflow)?;
        self.0 = n.checked_add(1);
        Ok(n)
    }
}
pub(crate) struct Root<'a> {
    pub id: u64,
    pub stamp: SnapshotStamp,
    pub payload: Option<PreparedRootPayload<'a>>,
    /// Some only for an unpublished private successor.
    pub prepared_by: Option<u64>,
    pub prepared_deadline: Option<u64>,
    pub _grant: Option<RequestGrant<'a>>,
}
/// One original writer owns these fixed publication-state flags and its
/// counted base pin. Removing the writer burns its identity; flags are never
/// reused or reset for the same writer.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum WriterPublication {
    Open,
    Cancelled,
    Published,
}
pub(crate) struct WriterRecord {
    pub id: u64,
    pub child: Child,
    pub pin_slot: usize,
    pub pin_id: u64,
    pub root: RootKey,
    pub publication: WriterPublication,
}
impl WriterRecord {
    pub fn matches(&self, id: u64, child: Child) -> bool {
        self.id == id && self.child == child
    }
    pub fn require_open(&self) -> Result<()> {
        match self.publication {
            WriterPublication::Open => Ok(()),
            WriterPublication::Cancelled => Err(cancelled()),
            WriterPublication::Published => Err(denied()),
        }
    }
}

pub(crate) struct PinRecord<'a> {
    pub id: u64,
    pub root: RootKey,
    pub child: Child,
    pub active: bool,
    pub deadline: u64,
    pub _grant: RequestGrant<'a>,
}
pub(crate) struct BorrowRecord<'a> {
    pub id: u64,
    pub pin_slot: usize,
    pub pin_id: u64,
    pub root: RootKey,
    pub child: Child,
    pub scope: MemberAccessScope,
    pub deadline: u64,
    pub work: u64,
    pub output: u64,
    pub _grant: RequestGrant<'a>,
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Phase {
    Open,
    Closing,
    Fenced,
}
pub(crate) struct Live<'h, 'a> {
    pub identity: InstanceIdentity<'h, 'a>,
    pub owner: &'h ProviderOwner,
    pub revision: u64,
    pub pending_cleanup: u64,
    pub last_tick: u64,
    pub phase: Phase,
    pub roots: ChargedBuffer<'a, Vec<Option<Root<'a>>>>,
    pub pins: ChargedBuffer<'a, Vec<Option<PinRecord<'a>>>>,
    pub borrows: ChargedBuffer<'a, Vec<Option<BorrowRecord<'a>>>>,
    pub current: RootKey,
    pub writer: Option<WriterRecord>,
    pub next_root: Counter,
    pub next_pin: Counter,
    pub next_writer: Counter,
    pub next_borrow: Counter,
}
pub(crate) fn book<'a, T>(
    size: u64,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<Option<T>>>> {
    let mut out = g.try_retained_vector(size)?;
    for _ in 0..size {
        out.try_push_owned(None).map_err(|_| exhausted())?;
    }
    Ok(out)
}
pub(crate) fn free<T>(book: &[Option<T>]) -> Result<usize> {
    book.iter().position(Option::is_none).ok_or_else(exhausted)
}
/// Every view lookup reads a finite owner record, even if it contains no
/// members. Charge one probe plus one unit for each inspected member.
pub(crate) fn view_work(member_count: usize) -> Result<u64> {
    u64::try_from(member_count)
        .map_err(|_| overflow())?
        .checked_add(1)
        .ok_or_else(overflow)
}
pub(crate) fn deadline_from(now: u64, g: &RequestGrant<'_>) -> Result<u64> {
    let duration = g.held().get(Dimension::DurationTicks);
    if duration == 0 {
        return Err(deadline());
    }
    now.checked_add(duration).ok_or_else(overflow)
}
impl<'h, 'a> Live<'h, 'a> {
    pub fn identity(&self, identity: &InstanceIdentity<'_, 'a>) -> Result<()> {
        if self.identity.same_instance(identity) {
            Ok(())
        } else {
            Err(denied())
        }
    }
    pub fn clock(&mut self, tick: Option<u64>) -> Result<u64> {
        match tick {
            Some(t) if t >= self.last_tick => {
                self.last_tick = t;
                Ok(t)
            }
            Some(_) => {
                self.phase = Phase::Fenced;
                Err(G1vError::clock_regressed(OperationPhase::Admission))
            }
            None => {
                self.phase = Phase::Fenced;
                Err(G1vError::clock_unavailable(OperationPhase::Admission))
            }
        }
    }
    pub fn admit(
        &mut self,
        identity: &InstanceIdentity<'_, 'a>,
        revision: u64,
        tick: Option<u64>,
    ) -> Result<u64> {
        self.identity(identity)?;
        if self.phase != Phase::Open {
            return Err(unavailable());
        }
        if revision != self.revision {
            return Err(denied());
        }
        self.clock(tick)
    }
    pub fn root(&self, key: RootKey) -> Result<&Root<'a>> {
        self.roots
            .as_slice()
            .get(key.slot)
            .and_then(Option::as_ref)
            .filter(|r| r.id == key.id)
            .ok_or_else(unavailable)
    }
    pub fn pin(&self, p: &ReadPin<'h, 'a>) -> Result<&PinRecord<'a>> {
        self.identity(&p.identity)?;
        if !core::ptr::eq(self.owner, p.owner) {
            return Err(denied());
        }
        self.pins
            .as_slice()
            .get(p.slot)
            .and_then(Option::as_ref)
            .filter(|r| r.id == p.id && r.root == p.root && r.child == p.child)
            .ok_or_else(denied)
    }
    pub fn borrow(&self, b: &ReadBorrow<'h, 'a>) -> Result<&BorrowRecord<'a>> {
        self.identity(&b.identity)?;
        if !core::ptr::eq(self.owner, b.owner) {
            return Err(denied());
        }
        self.borrows
            .as_slice()
            .get(b.slot)
            .and_then(Option::as_ref)
            .filter(|r| {
                r.id == b.id
                    && r.pin_slot == b.pin_slot
                    && r.pin_id == b.pin_id
                    && r.root == b.root
                    && r.child == b.child
            })
            .ok_or_else(denied)
    }
    pub fn has_borrow(&self, pin_slot: usize, pin_id: u64) -> bool {
        self.borrows
            .as_slice()
            .iter()
            .flatten()
            .any(|b| b.pin_slot == pin_slot && b.pin_id == pin_id)
    }
    pub fn detach_retired(&mut self, key: RootKey) -> Option<Root<'a>> {
        if key == self.current
            || self.pins.as_slice().iter().flatten().any(|p| p.root == key)
            || self
                .borrows
                .as_slice()
                .iter()
                .flatten()
                .any(|b| b.root == key)
        {
            return None;
        }
        if self.root(key).is_ok_and(|r| r.prepared_by.is_none()) {
            self.roots.as_mut_slice()[key.slot].take()
        } else {
            None
        }
    }
    pub fn detach_prepared(&mut self, key: RootKey, writer: u64) -> Option<Root<'a>> {
        if key != self.current && self.root(key).is_ok_and(|r| r.prepared_by == Some(writer)) {
            self.roots.as_mut_slice()[key.slot].take()
        } else {
            None
        }
    }
}

impl Root<'_> {
    pub fn release(self) -> Result<()> {
        let payload = self.payload.map_or(Ok(()), |p| p.release_checked());
        let grant = self._grant.map_or(Ok(()), |g| g.release_checked());
        payload.and(grant)
    }
}
impl PinRecord<'_> {
    pub fn release(self) -> Result<()> {
        self._grant.release_checked()
    }
}
impl BorrowRecord<'_> {
    pub fn release(self) -> Result<()> {
        self._grant.release_checked()
    }
}
impl Live<'_, '_> {
    pub fn release(mut self) -> Result<()> {
        let mut result = Ok(());
        for slot in self.roots.as_mut_slice() {
            if let Some(root) = slot.take() {
                result = result.and(root.release());
            }
        }
        // Any still-live obligation is an invariant violation. This function
        // only receives an already drained state; detach and retain uncertainty.
        for slot in self.pins.as_mut_slice() {
            if let Some(mut pin) = slot.take() {
                pin._grant.retain_unresolved();
                result = Err(unavailable());
            }
        }
        for slot in self.borrows.as_mut_slice() {
            if let Some(mut borrow) = slot.take() {
                borrow._grant.retain_unresolved();
                result = Err(unavailable());
            }
        }
        result = result.and(self.roots.release_checked());
        result = result.and(self.pins.release_checked());
        result.and(self.borrows.release_checked())
    }
}

impl Live<'_, '_> {
    /// The host destroyed a live, non-retired provider. Safe borrows rule out
    /// backing use after destruction, but outstanding provider tokens and
    /// unacknowledged cleanup preclude a proven settlement.
    pub fn retain_unresolved(&mut self) {
        self.phase = Phase::Fenced;
        for root in self.roots.as_mut_slice().iter_mut().flatten() {
            if let Some(payload) = root.payload.as_mut() {
                payload.retain_unresolved();
            }
            if let Some(grant) = root._grant.as_mut() {
                grant.retain_unresolved();
            }
        }
        for pin in self.pins.as_mut_slice().iter_mut().flatten() {
            pin._grant.retain_unresolved();
        }
        for borrow in self.borrows.as_mut_slice().iter_mut().flatten() {
            borrow._grant.retain_unresolved();
        }
        self.roots.retain_unresolved();
        self.pins.retain_unresolved();
        self.borrows.retain_unresolved();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};

    #[test]
    fn zero_members_require_work_and_host_overflow_refuses() {
        assert_eq!(view_work(0).unwrap(), 1);
        assert_eq!(view_work(3).unwrap(), 4);
        if usize::BITS == 64 {
            assert_eq!(
                view_work(usize::MAX).unwrap_err().code(),
                ErrorCode::ResourceExhausted
            );
        }
    }
    #[test]
    fn actual_book_retains_exact_bytes_and_reuses_only_empty_slots() {
        let n = 2u64;
        let bytes = n * u64::try_from(core::mem::size_of::<Option<u64>>()).unwrap();
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, bytes);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let mut b = book::<u64>(n, &mut g).unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), q);
        assert_eq!(free(b.as_slice()).unwrap(), 0);
        b.as_mut_slice()[0] = Some(41);
        assert_eq!(free(b.as_slice()).unwrap(), 1);
        b.as_mut_slice()[1] = Some(42);
        assert_eq!(
            free(b.as_slice()).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(b.as_mut_slice()[0].take(), Some(41));
        assert_eq!(free(b.as_slice()).unwrap(), 0);
        b.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn deadline_exhaustion_refuses_without_wrap_or_stale_tick() {
        let q = Quantities::ZERO.with(Dimension::DurationTicks, 5);
        let ledger = ResourceLedger::new(q);
        let g = ledger.admit(Estimate::known(q)).unwrap();
        assert_eq!(deadline_from(8, &g).unwrap(), 13);
        assert_eq!(
            deadline_from(u64::MAX - 3, &g).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        g.release_checked().unwrap();
        let zero = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert_eq!(
            deadline_from(8, &zero).unwrap_err().code(),
            ErrorCode::Deadline
        );
        zero.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn unique_ids_never_wrap() {
        let mut counter = Counter::new(u64::MAX - 1);
        assert_eq!(counter.issue().unwrap(), u64::MAX - 1);
        assert_eq!(counter.issue().unwrap(), u64::MAX);
        assert_eq!(
            counter.issue().unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert!(counter.issue().is_err());
    }
}
