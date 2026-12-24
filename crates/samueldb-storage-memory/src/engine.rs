//! Host-owned single-gate physical volatile provider. All allocations and
//! resource settlement occur outside the gate. The clock below is an explicit
//! synthetic owner-maintained source, not a qualified platform clock.
use crate::{snapshot::*, store::*};
use samueldb_core::{
    context::{CancelPermit, CleanupPermit, OpenPermit, OperationPermit, PortPhase},
    database_id::HostRootIdentity,
    CancellationObservation, CloseDeadline, DrainObservation, OpeningObservation, SnapshotStamp,
};
use samueldb_error::Result;
use samueldb_resource::{Deadlines, Dimension, Quantities, RequestGrant};
use samueldb_storage_api::{
    CheckedExtent, CheckedMemberCount, InstalledRootEvidence, MemberAccessScope, MemberOrdinal,
    PhysicalMemberShape, PreparedRootPayload, VolatileStorePort,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Condvar, Mutex, MutexGuard,
};
use std::time::Duration;

/// Budget-selected native registry capacities. Exhaustion is resource refusal,
/// not a logical row/operation limit; slots are reusable only with fresh IDs.
#[derive(Clone, Copy)]
pub struct MemoryCapacity {
    pub roots: u64,
    pub pins: u64,
    pub borrows: u64,
}
/// Shared Resource-owned synthetic input retains the exact atomic identity.
pub use samueldb_resource::SyntheticClock;
/// One host-owned non-reusable provider binding marker. Its live borrow
/// separates provider token origins even when numeric IDs and Core labels agree.
pub struct ProviderOwner(AtomicBool);
impl ProviderOwner {
    pub const fn new() -> Self {
        Self(AtomicBool::new(false))
    }
}
impl Default for ProviderOwner {
    fn default() -> Self {
        Self::new()
    }
}
/// Inert synthetic event metadata captured from an actual prepared/installed
/// physical owner record. It cannot be submitted as authority or replay.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicationWitness {
    child_sequence: u64,
    generation: u64,
    writer_id: u64,
    base_root_id: u64,
    root_id: u64,
    frontier: u64,
    catalog_epoch: u64,
}
impl PublicationWitness {
    pub const fn child_sequence(self) -> u64 {
        self.child_sequence
    }
    pub const fn generation(self) -> u64 {
        self.generation
    }
    pub const fn writer_id(self) -> u64 {
        self.writer_id
    }
    pub const fn base_root_id(self) -> u64 {
        self.base_root_id
    }
    pub const fn root_id(self) -> u64 {
        self.root_id
    }
    pub const fn frontier(self) -> u64 {
        self.frontier
    }
    pub const fn catalog_epoch(self) -> u64 {
        self.catalog_epoch
    }
}
#[derive(Clone, Copy)]
enum LatchState {
    Idle,
    Armed,
    Reached(PublicationWitness),
    Released(PublicationWitness),
    Abandoned,
}
struct ObserverLatch {
    state: Mutex<LatchState>,
    change: Condvar,
}
impl ObserverLatch {
    const fn new() -> Self {
        Self {
            state: Mutex::new(LatchState::Idle),
            change: Condvar::new(),
        }
    }
    fn arm(&self) -> Result<()> {
        let mut s = self.state.lock().map_err(|_| unavailable())?;
        if !matches!(*s, LatchState::Idle) {
            return Err(denied());
        }
        *s = LatchState::Armed;
        Ok(())
    }
    fn armed(&self) -> Result<bool> {
        match *self.state.lock().map_err(|_| unavailable())? {
            LatchState::Armed => Ok(true),
            LatchState::Abandoned => Err(deadline()),
            _ => Ok(false),
        }
    }
    fn wait(&self, wait: Duration) -> Result<PublicationWitness> {
        let s = self.state.lock().map_err(|_| unavailable())?;
        if matches!(*s, LatchState::Idle | LatchState::Abandoned) {
            return Err(denied());
        }
        let (mut s, _) = self
            .change
            .wait_timeout_while(s, wait, |s| matches!(*s, LatchState::Armed))
            .map_err(|_| unavailable())?;
        match *s {
            LatchState::Reached(w) | LatchState::Released(w) => Ok(w),
            LatchState::Armed => {
                *s = LatchState::Abandoned;
                self.change.notify_all();
                Err(deadline())
            }
            _ => Err(unavailable()),
        }
    }
    fn release(&self) -> Result<()> {
        let mut s = self.state.lock().map_err(|_| unavailable())?;
        let LatchState::Reached(w) = *s else {
            return Err(denied());
        };
        *s = LatchState::Released(w);
        self.change.notify_all();
        Ok(())
    }
    fn reach(&self, witness: PublicationWitness, wait: Duration) -> Result<()> {
        let mut s = self.state.lock().map_err(|_| unavailable())?;
        match *s {
            LatchState::Idle | LatchState::Released(_) => return Ok(()),
            LatchState::Armed => {
                *s = LatchState::Reached(witness);
                self.change.notify_all();
            }
            _ => return Err(unavailable()),
        }
        let (mut s, _) = self
            .change
            .wait_timeout_while(s, wait, |s| matches!(*s, LatchState::Reached(_)))
            .map_err(|_| unavailable())?;
        match *s {
            LatchState::Released(w) if w == witness => Ok(()),
            LatchState::Reached(_) => {
                *s = LatchState::Abandoned;
                self.change.notify_all();
                Err(deadline())
            }
            _ => Err(unavailable()),
        }
    }
}
/// Explicit one-provider synthetic host observer. Both latches are one-shot;
/// waits are caller-bounded harness operations outside the provider gate.
pub struct SyntheticPublicationObserver {
    claimed: AtomicBool,
    bound: AtomicBool,
    before: ObserverLatch,
    after: ObserverLatch,
    wait: Duration,
}
impl SyntheticPublicationObserver {
    pub const fn new(wait: Duration) -> Self {
        Self {
            claimed: AtomicBool::new(false),
            bound: AtomicBool::new(false),
            before: ObserverLatch::new(),
            after: ObserverLatch::new(),
            wait,
        }
    }
    fn reserve_binding(&self) -> Result<()> {
        if self.wait.is_zero() {
            return Err(invalid());
        }
        self.claimed
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| busy())?;
        Ok(())
    }
    fn activate_binding(&self) {
        self.bound.store(true, Ordering::Release);
    }
    fn undo_unbound_reservation(&self) {
        self.claimed.store(false, Ordering::Release);
    }
    pub fn arm_before(&self) -> Result<()> {
        if !self.bound.load(Ordering::Acquire) {
            return Err(denied());
        }
        self.before.arm()
    }
    pub fn arm_after(&self) -> Result<()> {
        if !self.bound.load(Ordering::Acquire) {
            return Err(denied());
        }
        self.after.arm()
    }
    pub fn wait_before(&self) -> Result<PublicationWitness> {
        self.before.wait(self.wait)
    }
    pub fn wait_after(&self) -> Result<PublicationWitness> {
        self.after.wait(self.wait)
    }
    pub fn release_before(&self) -> Result<()> {
        self.before.release()
    }
    pub fn release_after(&self) -> Result<()> {
        self.after.release()
    }
}
struct Envelope<'h, 'a> {
    live: Option<Live<'h, 'a>>,
    retired: bool,
}
pub struct MemoryStore<'h, 'a> {
    host: HostRootIdentity<'h, 'a>,
    owner: &'h ProviderOwner,
    clock: &'h SyntheticClock,
    capacity: MemoryCapacity,
    observer: Option<&'h SyntheticPublicationObserver>,
    gate: Mutex<Envelope<'h, 'a>>,
}
fn operation(p: &OperationPermit<'_, '_>, phase: PortPhase) -> Result<Child> {
    if p.phase() != phase {
        return Err(denied());
    }
    p.validate_current()?;
    Ok(Child {
        generation: p.generation(),
        sequence: p.child_sequence(),
    })
}
fn child_of(p: &OperationPermit<'_, '_>) -> Child {
    Child {
        generation: p.generation(),
        sequence: p.child_sequence(),
    }
}
fn cleanup(p: &CleanupPermit<'_, '_>, child: Child) -> Result<()> {
    if p.admitted_child() != Some((child.sequence, child.generation)) {
        return Err(denied());
    }
    Ok(())
}
impl<'h, 'a> MemoryStore<'h, 'a> {
    pub fn new(
        host: HostRootIdentity<'h, 'a>,
        owner: &'h ProviderOwner,
        clock: &'h SyntheticClock,
        capacity: MemoryCapacity,
    ) -> Result<Self> {
        Self::new_inner(host, owner, clock, capacity, None)
    }
    /// Explicitly injected synthetic verification observer. Ordinary provider
    /// construction does not acquire or use these latches.
    pub fn new_with_observer(
        host: HostRootIdentity<'h, 'a>,
        owner: &'h ProviderOwner,
        clock: &'h SyntheticClock,
        capacity: MemoryCapacity,
        observer: &'h SyntheticPublicationObserver,
    ) -> Result<Self> {
        Self::new_inner(host, owner, clock, capacity, Some(observer))
    }
    fn new_inner(
        host: HostRootIdentity<'h, 'a>,
        owner: &'h ProviderOwner,
        clock: &'h SyntheticClock,
        capacity: MemoryCapacity,
        observer: Option<&'h SyntheticPublicationObserver>,
    ) -> Result<Self> {
        // Reserve this observer first without making its latches visible.
        // If the owner is already claimed, undo only the reservation made
        // by this constructor; no live binding can have acquired it.
        if let Some(observer) = observer {
            observer.reserve_binding()?;
        }
        if owner
            .0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            if let Some(observer) = observer {
                observer.undo_unbound_reservation();
            }
            return Err(busy());
        }
        if let Some(observer) = observer {
            observer.activate_binding();
        }
        Ok(Self {
            host,
            owner,
            clock,
            capacity,
            observer,
            gate: Mutex::new(Envelope {
                live: None,
                retired: false,
            }),
        })
    }
    fn lock(&self) -> Result<MutexGuard<'_, Envelope<'h, 'a>>> {
        self.gate.lock().map_err(|_| unavailable())
    }
    fn live<'g>(guard: &'g mut Envelope<'h, 'a>) -> Result<&'g mut Live<'h, 'a>> {
        guard.live.as_mut().ok_or_else(unavailable)
    }
    fn begin_cleanup(s: &mut Live<'h, 'a>) -> Result<()> {
        s.pending_cleanup = s.pending_cleanup.checked_add(1).ok_or_else(overflow)?;
        Ok(())
    }
    fn settle(&self, result: Result<()>) -> Result<()> {
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        if result.is_err() {
            // Keep unresolved ownership counted and block Closed even though
            // physical backing was detached; accounting could not attest return.
            s.phase = Phase::Fenced;
            return Err(unavailable());
        }
        s.pending_cleanup = s.pending_cleanup.checked_sub(1).ok_or_else(unavailable)?;
        Ok(())
    }
    /// The owning adapter supplies the exact current instance and authorized
    /// changed revision. Narrowing invalidates old permits at the same mutex.
    /// No new logical policy or refreshed authorization is inferred here.
    pub fn narrow_scope(&self, p: &OperationPermit<'_, 'a>, new_revision: u64) -> Result<()> {
        p.validate_current()?;
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        s.admit(p.identity(), p.local().scope_revision(), self.clock.tick())?;
        if new_revision <= s.revision {
            return Err(invalid());
        }
        s.revision = new_revision;
        Ok(())
    }
    /// Only an already checked original ledger/incarnation can fence this
    /// provider on an unproved settlement. A foreign failed refund must not
    /// invalidate unrelated admitted owners.
    fn fence_unsettled(&self, p: &OperationPermit<'_, 'a>) {
        if let Ok(mut g) = self.lock() {
            if let Some(s) = g.live.as_mut() {
                if s.identity(p.identity()).is_ok() {
                    s.phase = Phase::Fenced;
                    let _ = Self::begin_cleanup(s);
                }
            }
        }
    }

    fn admit_pin(
        &self,
        p: &OperationPermit<'_, 'a>,
        i: &Instance<'h, 'a>,
        grant: RequestGrant<'a>,
        write: bool,
    ) -> Result<(ReadPin<'h, 'a>, SnapshotStamp, Option<u64>)> {
        let mut pending = Some(grant);
        let mut owned = false;
        let result = (|| {
            let child = operation(
                p,
                if write {
                    PortPhase::BeginWrite
                } else {
                    PortPhase::BeginRead
                },
            )?;
            let mut g = self.lock()?;
            let s = Self::live(&mut g)?;
            s.identity(&i.identity)?;
            if !core::ptr::eq(s.owner, i.owner) {
                return Err(denied());
            }
            if !s
                .pins
                .same_ledger(pending.as_ref().ok_or_else(unavailable)?)
            {
                return Err(denied());
            }
            s.identity(p.identity())?;
            owned = true;
            let tick = s.admit(p.identity(), p.local().scope_revision(), self.clock.tick())?;
            let end = deadline_from(tick, pending.as_ref().ok_or_else(unavailable)?)?;
            if write && s.writer.is_some() {
                return Err(busy());
            }
            let slot = free(s.pins.as_slice())?;
            let root = s.current;
            let stamp = s.root(root)?.stamp;
            let id = s.next_pin.issue()?;
            let writer = if write {
                Some(s.next_writer.issue()?)
            } else {
                None
            };
            let token = ReadPin {
                identity: s.identity.project_same_instance(),
                owner: s.owner,
                id,
                slot,
                root,
                child,
            };
            s.pins.as_mut_slice()[slot] = Some(PinRecord {
                id,
                root,
                child,
                active: true,
                deadline: end,
                _grant: pending.take().ok_or_else(unavailable)?,
            });
            if let Some(w) = writer {
                s.writer = Some(WriterRecord {
                    id: w,
                    child,
                    pin_slot: slot,
                    pin_id: id,
                    root,
                    publication: WriterPublication::Open,
                });
            }
            Ok((token, stamp, writer))
        })();
        if let Some(unused) = pending {
            if unused.release_checked().is_err() {
                if owned {
                    self.fence_unsettled(p);
                }
                return Err(unavailable());
            }
        }
        result
    }

    /// Resolve the exact provider-owned pin/child before sampling the local
    /// clock. A foreign or stale token must not regress/fence another owner's
    /// provider clock or disclose any root inventory.
    fn pin_deadline(
        s: &Live<'h, 'a>,
        p: &OperationPermit<'_, 'a>,
        pin: &ReadPin<'h, 'a>,
    ) -> Result<u64> {
        s.identity(p.identity())?;
        if p.local().scope_revision() != s.revision {
            return Err(denied());
        }
        let child = child_of(p);
        let r = s.pin(pin)?;
        if !r.active || r.child != child {
            return Err(denied());
        }
        let writer = s.writer.as_ref().is_some_and(|w| w.child == child);
        if !matches!(
            (p.phase(), writer),
            (PortPhase::Read, false) | (PortPhase::Write | PortPhase::Commit, true)
        ) {
            return Err(denied());
        }
        Ok(r.deadline)
    }
    fn check_pin_locked(
        &self,
        s: &mut Live<'h, 'a>,
        p: &OperationPermit<'_, 'a>,
        pin: &ReadPin<'h, 'a>,
    ) -> Result<u64> {
        let end = Self::pin_deadline(s, p, pin)?;
        let tick = s.admit(p.identity(), p.local().scope_revision(), self.clock.tick())?;
        if let Some(writer) = s.writer.as_ref().filter(|w| w.child == child_of(p)) {
            writer.require_open()?;
        }
        if tick >= end {
            return Err(deadline());
        }
        Ok(tick)
    }

    fn writer_deadline(
        s: &Live<'h, 'a>,
        p: &OperationPermit<'_, 'a>,
        w: &Writer<'h, 'a>,
    ) -> Result<u64> {
        let child = child_of(p);
        if !s.writer.as_ref().is_some_and(|r| {
            r.matches(w.id, child)
                && r.pin_slot == w.pin.slot
                && r.pin_id == w.pin.id
                && r.root == w.pin.root
        }) || w.pin.child != child
        {
            return Err(denied());
        }
        Self::pin_deadline(s, p, &w.pin)
    }
    fn check_writer_locked(
        &self,
        s: &mut Live<'h, 'a>,
        p: &OperationPermit<'_, 'a>,
        w: &Writer<'h, 'a>,
    ) -> Result<u64> {
        let end = Self::writer_deadline(s, p, w)?;
        let tick = s.admit(p.identity(), p.local().scope_revision(), self.clock.tick())?;
        s.writer.as_ref().ok_or_else(unavailable)?.require_open()?;
        if tick >= end {
            return Err(deadline());
        }
        Ok(tick)
    }
    /// Validate the original owner/child/scope and all retained dependency
    /// coordinates before sampling the clock. A foreign borrower cannot
    /// regress another live owner's clock or inspect a member.
    fn check_borrow_locked(
        &self,
        s: &mut Live<'h, 'a>,
        p: &OperationPermit<'_, 'a>,
        b: &ReadBorrow<'h, 'a>,
    ) -> Result<()> {
        s.identity(p.identity())?;
        if p.local().scope_revision() != s.revision {
            return Err(denied());
        }
        let child = child_of(p);
        let r = s.borrow(b)?;
        let pin = s
            .pins
            .as_slice()
            .get(r.pin_slot)
            .and_then(Option::as_ref)
            .filter(|p| p.id == r.pin_id && p.root == r.root && p.child == child)
            .ok_or_else(denied)?;
        if !pin.active || r.child != child {
            return Err(denied());
        }
        let writer = s.writer.as_ref().is_some_and(|w| w.child == child);
        if !matches!(
            (p.phase(), writer),
            (PortPhase::Read, false) | (PortPhase::Write | PortPhase::Commit, true)
        ) {
            return Err(denied());
        }
        let end = r.deadline.min(pin.deadline);
        let tick = s.admit(p.identity(), p.local().scope_revision(), self.clock.tick())?;
        if let Some(writer) = s.writer.as_ref().filter(|w| w.child == child_of(p)) {
            writer.require_open()?;
        }
        if tick >= end {
            return Err(deadline());
        }
        Ok(())
    }
    /// Return exact view-relative member offset, charging scan work against
    /// the finite work amount prepaid outside the mutex at child admission.
    fn view(
        s: &mut Live<'h, 'a>,
        b: &ReadBorrow<'h, 'a>,
        ordinal: Option<u64>,
    ) -> Result<(u64, Option<usize>)> {
        let n = s
            .root(b.root)?
            .payload
            .as_ref()
            .map_or(0, |v| v.members().len());
        // The count/ordinal lookup is itself a metered operation even for
        // an empty root. Every inspected member adds one work unit.
        let work = view_work(n)?;
        let scope = {
            let r = s.borrows.as_mut_slice()[b.slot]
                .as_mut()
                .ok_or_else(denied)?;
            r.work = r.work.checked_sub(work).ok_or_else(exhausted)?;
            r.scope
        };
        let mut count = 0u64;
        let mut found = None;
        if let Some(payload) = &s.root(b.root)?.payload {
            for (i, m) in payload.members().iter().enumerate() {
                if scope.includes(m.shape()) {
                    if ordinal == Some(count) {
                        found = Some(i)
                    }
                    count = count.checked_add(1).ok_or_else(overflow)?;
                }
            }
        }
        Ok((count, found))
    }
    fn release_pin_internal(
        &self,
        p: &CleanupPermit<'_, 'a>,
        pin: ReadPin<'h, 'a>,
        writer: Option<u64>,
    ) -> Result<()> {
        let (detached, retired, prepared) = {
            let mut g = self.lock()?;
            let s = Self::live(&mut g)?;
            s.identity(p.identity())?;
            cleanup(p, pin.child)?;
            if !s.pin(&pin)?.active {
                return Err(denied());
            }
            if let Some(w) = writer {
                if !s.writer.as_ref().is_some_and(|r| r.matches(w, pin.child)) {
                    return Err(denied());
                }
            } else if s.writer.as_ref().is_some_and(|w| w.child == pin.child) {
                return Err(denied());
            }
            Self::begin_cleanup(s)?;
            let prepared = if let Some(w) = writer {
                // At most one private root per writer, by preparation guard.
                let pending = s
                    .roots
                    .as_slice()
                    .iter()
                    .position(|r| r.as_ref().is_some_and(|r| r.prepared_by == Some(w)));
                s.writer = None;
                pending.and_then(|idx| s.roots.as_mut_slice()[idx].take())
            } else {
                None
            };
            s.pins.as_mut_slice()[pin.slot]
                .as_mut()
                .ok_or_else(unavailable)?
                .active = false;
            let detached = if s.has_borrow(pin.slot, pin.id) {
                None
            } else {
                s.pins.as_mut_slice()[pin.slot].take()
            };
            let retired = s.detach_retired(pin.root);
            (detached, retired, prepared)
        };
        let pin = detached.map_or(Ok(()), |p| p.release());
        let root = retired.map_or(Ok(()), |r| r.release());
        let stage = prepared.map_or(Ok(()), |r| r.release());
        self.settle(pin.and(root).and(stage))
    }
}
impl InstalledRootEvidence for InstalledVolatile {
    fn root_id(&self) -> u64 {
        self.root_id
    }
    fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
}
impl<'h, 'a> VolatileStorePort<'a> for MemoryStore<'h, 'a> {
    type Instance = Instance<'h, 'a>;
    type ReadPin = ReadPin<'h, 'a>;
    type Writer = Writer<'h, 'a>;
    type ReadBorrow = ReadBorrow<'h, 'a>;
    type PreparedRoot = PreparedRoot<'h, 'a>;
    type InstalledVolatile = InstalledVolatile;
    fn initialize<'p>(
        &self,
        p: &'p OpenPermit<'p, 'a>,
        mut grant: RequestGrant<'a>,
    ) -> Result<(Self::Instance, OpeningObservation<'p, 'a>)> {
        let identity = p.identity().project_to_host(&self.host)?;
        let tick = self.clock.tick().ok_or_else(unavailable)?;
        let revision = p.local().scope_revision();
        let observation = OpeningObservation::from_open_permit(p, 0, 0, revision);
        let mut roots = book(self.capacity.roots, &mut grant)?;
        let pins = book(self.capacity.pins, &mut grant)?;
        let borrows = book(self.capacity.borrows, &mut grant)?;
        let slot = free(roots.as_slice())?;
        let current = RootKey { slot, id: 1 };
        roots.as_mut_slice()[slot] = Some(Root {
            id: 1,
            stamp: observation.stamp(),
            payload: None,
            prepared_by: None,
            prepared_deadline: None,
            _grant: None,
        });
        let state = Live {
            identity: identity.project_same_instance(),
            owner: self.owner,
            revision,
            pending_cleanup: 0,
            last_tick: tick,
            phase: Phase::Open,
            roots,
            pins,
            borrows,
            current,
            writer: None,
            next_root: Counter::new(2),
            next_pin: Counter::new(1),
            next_borrow: Counter::new(1),
            next_writer: Counter::new(1),
        };
        grant.release_checked()?;
        let mut g = self.lock()?;
        if g.live.is_some() || g.retired {
            drop(g);
            state.release()?;
            return Err(busy());
        }
        g.live = Some(state);
        drop(g);
        Ok((
            Instance {
                identity,
                owner: self.owner,
            },
            observation,
        ))
    }
    fn pin(
        &self,
        p: &OperationPermit<'_, 'a>,
        i: &Self::Instance,
        grant: RequestGrant<'a>,
    ) -> Result<(Self::ReadPin, SnapshotStamp)> {
        let (pin, stamp, _) = self.admit_pin(p, i, grant, false)?;
        Ok((pin, stamp))
    }
    fn admit_writer(
        &self,
        p: &OperationPermit<'_, 'a>,
        i: &Self::Instance,
        grant: RequestGrant<'a>,
    ) -> Result<(Self::Writer, SnapshotStamp)> {
        let (pin, stamp, id) = self.admit_pin(p, i, grant, true)?;
        Ok((
            Writer {
                id: id.ok_or_else(unavailable)?,
                pin,
            },
            stamp,
        ))
    }
    fn cancel_writer(
        &self,
        p: &CancelPermit<'_, 'a>,
        i: &Self::Instance,
    ) -> Result<CancellationObservation> {
        p.validate_current()?;
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        s.identity(p.identity())?;
        s.identity(&i.identity)?;
        if !core::ptr::eq(s.owner, i.owner) || p.local().scope_revision() != s.revision {
            return Err(denied());
        }
        let child = Child {
            sequence: p.child_sequence(),
            generation: p.generation(),
        };
        let writer = s
            .writer
            .as_ref()
            .filter(|w| w.child == child)
            .ok_or_else(denied)?;
        let pin = s
            .pins
            .as_slice()
            .get(writer.pin_slot)
            .and_then(Option::as_ref)
            .filter(|r| {
                r.active && r.child == child && r.id == writer.pin_id && r.root == writer.root
            })
            .ok_or_else(denied)?;
        // Known publication is a monotonic observation, not undo and not a
        // historical receipt. Exact original still-counted scope is required.
        match writer.publication {
            WriterPublication::Published => {
                return Ok(CancellationObservation::PublicationAlreadyWon)
            }
            WriterPublication::Cancelled => {
                return Ok(CancellationObservation::AppliedBeforePublication)
            }
            WriterPublication::Open => {}
        }
        let end = pin.deadline;
        let tick = s.admit(p.identity(), p.local().scope_revision(), self.clock.tick())?;
        if tick >= end {
            return Err(deadline());
        }
        s.writer.as_mut().ok_or_else(unavailable)?.publication = WriterPublication::Cancelled;
        Ok(CancellationObservation::AppliedBeforePublication)
    }
    fn writer_base_pin<'w>(
        &self,
        p: &OperationPermit<'_, 'a>,
        w: &'w Self::Writer,
    ) -> Result<&'w Self::ReadPin> {
        if !matches!(p.phase(), PortPhase::Write | PortPhase::Commit) {
            return Err(denied());
        }
        p.validate_current()?;
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        self.check_writer_locked(s, p, w)?;
        Ok(&w.pin)
    }
    fn validate_read_pin(&self, p: &OperationPermit<'_, 'a>, pin: &Self::ReadPin) -> Result<()> {
        if !matches!(
            p.phase(),
            PortPhase::Read | PortPhase::Write | PortPhase::Commit
        ) {
            return Err(denied());
        }
        p.validate_current()?;
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        self.check_pin_locked(s, p, pin)?;
        Ok(())
    }
    fn q0_clock_binding<'p>(
        &'p self,
        p: &OperationPermit<'_, 'a>,
        pin: &Self::ReadPin,
        bound: Quantities,
    ) -> Result<(&'p SyntheticClock, Deadlines, u64)> {
        if p.phase() != PortPhase::Read {
            return Err(denied());
        }
        p.validate_current()?;
        let mut guard = self.lock()?;
        let s = Self::live(&mut guard)?;
        let tick = self.check_pin_locked(s, p, pin)?;
        let end = s.pin(pin)?.deadline;
        let deadlines =
            Deadlines::from_relative(tick, bound.get(Dimension::DurationTicks), Some(end))?;
        Ok((self.clock, deadlines, tick))
    }
    fn q0_no_members(&self, p: &OperationPermit<'_, 'a>, pin: &Self::ReadPin) -> Result<bool> {
        if p.phase() != PortPhase::Read {
            return Err(denied());
        }
        let mut guard = self.lock()?;
        let s = Self::live(&mut guard)?;
        // Cleanup observation is valid even if current clock or Core
        // authority has since refused new work. Exact original pin only.
        Self::pin_deadline(s, p, pin)?;
        Ok(!s.has_borrow(pin.slot, pin.id))
    }
    fn begin_members(
        &self,
        p: &OperationPermit<'_, 'a>,
        pin: &Self::ReadPin,
        scope: MemberAccessScope,
        grant: RequestGrant<'a>,
    ) -> Result<Self::ReadBorrow> {
        let mut pending = Some(grant);
        let mut owned = false;
        let result = (|| {
            scope.validate(p)?;
            {
                let mut g = self.lock()?;
                let s = Self::live(&mut g)?;
                if !s
                    .borrows
                    .same_ledger(pending.as_ref().ok_or_else(unavailable)?)
                {
                    return Err(denied());
                }
                s.identity(p.identity())?;
                owned = true;
                self.check_pin_locked(s, p, pin)?;
            }
            let work = pending
                .as_ref()
                .ok_or_else(unavailable)?
                .held()
                .get(Dimension::WorkUnits);
            let output = pending
                .as_ref()
                .ok_or_else(unavailable)?
                .held()
                .get(Dimension::OutputBytes);
            // Precharge the admitted finite inspection envelope; no ledger callback
            // occurs under the provider mutex and unused work is not refunded.
            pending
                .as_mut()
                .ok_or_else(unavailable)?
                .consume_work(work)?;
            let mut g = self.lock()?;
            let s = Self::live(&mut g)?;
            if !s
                .borrows
                .same_ledger(pending.as_ref().ok_or_else(unavailable)?)
            {
                return Err(denied());
            }
            let t = self.check_pin_locked(s, p, pin)?;
            let r = s.pin(pin)?;
            let end = deadline_from(t, pending.as_ref().ok_or_else(unavailable)?)?.min(r.deadline);
            if t >= end {
                return Err(deadline());
            }
            let slot = free(s.borrows.as_slice())?;
            let id = s.next_borrow.issue()?;
            let token = ReadBorrow {
                identity: s.identity.project_same_instance(),
                owner: s.owner,
                id,
                slot,
                pin_id: pin.id,
                pin_slot: pin.slot,
                root: pin.root,
                child: pin.child,
            };
            s.borrows.as_mut_slice()[slot] = Some(BorrowRecord {
                id,
                pin_slot: pin.slot,
                pin_id: pin.id,
                root: pin.root,
                child: pin.child,
                scope,
                deadline: end,
                work,
                output,
                _grant: pending.take().ok_or_else(unavailable)?,
            });
            Ok(token)
        })();
        if let Some(unused) = pending {
            if unused.release_checked().is_err() {
                if owned {
                    self.fence_unsettled(p);
                }
                return Err(unavailable());
            }
        }
        result
    }
    fn inventory_len(
        &self,
        p: &OperationPermit<'_, 'a>,
        b: &Self::ReadBorrow,
    ) -> Result<CheckedMemberCount> {
        if !matches!(
            p.phase(),
            PortPhase::Read | PortPhase::Write | PortPhase::Commit
        ) {
            return Err(denied());
        }
        p.validate_current()?;
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        self.check_borrow_locked(s, p, b)?;
        Ok(Self::view(s, b, None)?.0)
    }
    fn member_shape(
        &self,
        p: &OperationPermit<'_, 'a>,
        b: &Self::ReadBorrow,
        n: MemberOrdinal,
    ) -> Result<PhysicalMemberShape> {
        if !matches!(
            p.phase(),
            PortPhase::Read | PortPhase::Write | PortPhase::Commit
        ) {
            return Err(denied());
        }
        p.validate_current()?;
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        self.check_borrow_locked(s, p, b)?;
        let i = Self::view(s, b, Some(n))?.1.ok_or_else(invalid)?;
        Ok(s.root(b.root)?
            .payload
            .as_ref()
            .ok_or_else(unavailable)?
            .members()[i]
            .shape())
    }
    fn copy_member(
        &self,
        p: &OperationPermit<'_, 'a>,
        b: &Self::ReadBorrow,
        n: MemberOrdinal,
        offset: u64,
        out: &mut [u8],
    ) -> Result<CheckedExtent> {
        if !matches!(
            p.phase(),
            PortPhase::Read | PortPhase::Write | PortPhase::Commit
        ) {
            return Err(denied());
        }
        p.validate_current()?;
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        self.check_borrow_locked(s, p, b)?;
        let i = Self::view(s, b, Some(n))?.1.ok_or_else(invalid)?;
        let extent = s
            .root(b.root)?
            .payload
            .as_ref()
            .ok_or_else(unavailable)?
            .members()[i]
            .shape()
            .extent()?;
        let result = CheckedExtent::for_copy(extent, offset, out.len())?;
        let from = usize::try_from(offset).map_err(|_| overflow())?;
        let to = usize::try_from(result.next_offset()).map_err(|_| overflow())?;
        let len = usize::try_from(result.copied_bytes()).map_err(|_| overflow())?;
        {
            let r = s.borrows.as_mut_slice()[b.slot]
                .as_mut()
                .ok_or_else(unavailable)?;
            let next_output = r
                .output
                .checked_sub(result.copied_bytes())
                .ok_or_else(exhausted)?;
            let next_work = r
                .work
                .checked_sub(result.copied_bytes())
                .ok_or_else(exhausted)?;
            r.output = next_output;
            r.work = next_work;
        }
        let bytes = s
            .root(b.root)?
            .payload
            .as_ref()
            .ok_or_else(unavailable)?
            .members()[i]
            .bytes();
        let source = bytes.get(from..to).ok_or_else(unavailable)?;
        out[..len].copy_from_slice(source);
        Ok(result)
    }
    fn prepare(
        &self,
        p: &OperationPermit<'_, 'a>,
        w: &mut Self::Writer,
        expected: SnapshotStamp,
        payload: PreparedRootPayload<'a>,
        grant: RequestGrant<'a>,
    ) -> Result<Self::PreparedRoot> {
        let mut pending_grant = Some(grant);
        let mut pending_payload = Some(payload);
        let mut grant_owned = false;
        let mut payload_owned = false;
        let result = (|| {
            // A coordinator may freeze its candidate during staging or during
            // the admitted terminal Commit attempt; all writer/root/clock checks
            // below remain mandatory in either phase.
            if !matches!(p.phase(), PortPhase::Write | PortPhase::Commit) {
                return Err(denied());
            }
            operation(p, p.phase())?;
            {
                let mut g = self.lock()?;
                let s = Self::live(&mut g)?;
                if !s
                    .roots
                    .same_ledger(pending_grant.as_ref().ok_or_else(unavailable)?)
                {
                    return Err(denied());
                }
                s.identity(p.identity())?;
                grant_owned = true;
                payload_owned = pending_payload
                    .as_ref()
                    .ok_or_else(unavailable)?
                    .same_ledger(pending_grant.as_ref().ok_or_else(unavailable)?);
                if !payload_owned {
                    return Err(denied());
                }
                self.check_writer_locked(s, p, w)?;
                if w.pin.root != s.current || s.root(s.current)?.stamp != expected {
                    return Err(stale());
                }
            }
            pending_payload
                .as_ref()
                .ok_or_else(unavailable)?
                .validate_for_prepare(expected, pending_grant.as_mut().ok_or_else(unavailable)?)?;
            let next_frontier = expected.frontier().checked_add(1).ok_or_else(overflow)?;
            let mut epoch = 0u64;
            for m in pending_payload.as_ref().ok_or_else(unavailable)?.members() {
                pending_grant
                    .as_mut()
                    .ok_or_else(unavailable)?
                    .consume_work(1)?;
                match m.shape() {
                    PhysicalMemberShape::RelationHeader {
                        creation_epoch,
                        creation_position,
                        ..
                    }
                    | PhysicalMemberShape::KvHeader {
                        creation_epoch,
                        creation_position,
                        ..
                    } => {
                        epoch = epoch.checked_add(1).ok_or_else(overflow)?;
                        if creation_epoch != epoch
                            || creation_position == 0
                            || creation_position > next_frontier
                        {
                            return Err(invalid());
                        }
                    }
                    PhysicalMemberShape::RelationRow {
                        visible_commit_position,
                        ..
                    }
                    | PhysicalMemberShape::KvEntry {
                        visible_commit_position,
                        ..
                    } if visible_commit_position == 0
                        || visible_commit_position > next_frontier =>
                    {
                        return Err(invalid())
                    }
                    _ => {}
                }
            }
            if epoch != expected.catalog_epoch()
                && Some(epoch) != expected.catalog_epoch().checked_add(1)
            {
                return Err(stale());
            }
            let mut g = self.lock()?;
            let s = Self::live(&mut g)?;
            if !s
                .roots
                .same_ledger(pending_grant.as_ref().ok_or_else(unavailable)?)
            {
                return Err(denied());
            }
            let t = self.check_writer_locked(s, p, w)?;
            if w.pin.root != s.current || s.root(s.current)?.stamp != expected {
                return Err(stale());
            }
            if s.roots
                .as_slice()
                .iter()
                .flatten()
                .any(|r| r.prepared_by == Some(w.id))
            {
                return Err(busy());
            }
            let end = deadline_from(t, pending_grant.as_ref().ok_or_else(unavailable)?)?
                .min(s.pin(&w.pin)?.deadline);
            if t >= end {
                return Err(deadline());
            }
            let slot = free(s.roots.as_slice())?;
            let id = s.next_root.issue()?;
            let root = RootKey { slot, id };
            let stamp = SnapshotStamp::from_operation_permit(p, next_frontier, epoch, s.revision);
            s.roots.as_mut_slice()[slot] = Some(Root {
                id,
                stamp,
                payload: Some(pending_payload.take().ok_or_else(unavailable)?),
                prepared_by: Some(w.id),
                prepared_deadline: Some(end),
                _grant: Some(pending_grant.take().ok_or_else(unavailable)?),
            });
            Ok(PreparedRoot {
                identity: s.identity.project_same_instance(),
                owner: s.owner,
                root,
                base: w.pin.root,
                writer: w.id,
            })
        })();
        // Both exact unused owners must settle even if the first refuses.
        // These callbacks execute after the provider mutex is released.
        let payload_failed = pending_payload
            .map_or(Ok(()), |p| p.release_checked())
            .is_err();
        let grant_failed = pending_grant
            .map_or(Ok(()), |g| g.release_checked())
            .is_err();
        if payload_failed || grant_failed {
            if (payload_failed && payload_owned) || (grant_failed && grant_owned) {
                self.fence_unsettled(p);
            }
            return Err(unavailable());
        }
        result
    }
    fn publish(
        &self,
        p: &OperationPermit<'_, 'a>,
        w: &mut Self::Writer,
        prepared: Self::PreparedRoot,
    ) -> Result<Self::InstalledVolatile> {
        // Even on a phase check refusal, the consumed exact private token
        // must be detached, or retained fenced if ownership is unprovable.
        let mut admitted = operation(p, PortPhase::Commit);
        // Only explicitly armed synthetic hosts pause. Observe actual private
        // preparation under a short metadata check, then leave the provider
        // mutex before interacting with the latch. The real final gate below
        // still revalidates every original coordinate and fresh clock.
        if admitted.is_ok() {
            if let Some(observer) = self.observer {
                let before = (|| {
                    if !observer.before.armed()? {
                        return Ok(());
                    }
                    let witness = {
                        let mut g = self.lock()?;
                        let s = Self::live(&mut g)?;
                        s.identity(&prepared.identity)?;
                        if !core::ptr::eq(s.owner, prepared.owner) {
                            return Err(denied());
                        }
                        Self::writer_deadline(s, p, w)?;
                        if prepared.writer != w.id
                            || prepared.base != s.current
                            || prepared.base != w.pin.root
                        {
                            return Err(stale());
                        }
                        let root = s.root(prepared.root)?;
                        if root.prepared_by != Some(w.id)
                            || root.stamp.scope_revision() != s.revision
                        {
                            return Err(denied());
                        }
                        PublicationWitness {
                            child_sequence: w.pin.child.sequence,
                            generation: w.pin.child.generation,
                            writer_id: w.id,
                            base_root_id: prepared.base.id,
                            root_id: prepared.root.id,
                            frontier: root.stamp.frontier(),
                            catalog_epoch: root.stamp.catalog_epoch(),
                        }
                    };
                    observer.before.reach(witness, observer.wait)
                })();
                if let Err(e) = before {
                    admitted = Err(e);
                }
            }
        }
        let (result, detached, retired) = {
            let mut g = self.lock()?;
            let s = Self::live(&mut g)?;
            s.identity(&prepared.identity)?;
            if !core::ptr::eq(s.owner, prepared.owner) {
                return Err(denied());
            }
            Self::begin_cleanup(s)?;
            let decision = (|| {
                admitted?;
                let writer_end = Self::writer_deadline(s, p, w)?;
                // Prepared token's originating writer/root coordinates must
                // match before a foreign or stale candidate can touch the clock.
                if prepared.writer != w.id
                    || prepared.base != s.current
                    || prepared.base != w.pin.root
                {
                    return Err(stale());
                }
                let root = s.root(prepared.root)?;
                if root.prepared_by != Some(w.id) || root.stamp.scope_revision() != s.revision {
                    return Err(denied());
                }
                let end = root.prepared_deadline.ok_or_else(unavailable)?;
                let stamp = root.stamp;
                let t = s.admit(p.identity(), p.local().scope_revision(), self.clock.tick())?;
                s.writer.as_ref().ok_or_else(unavailable)?.require_open()?;
                if t >= end.min(writer_end) {
                    return Err(deadline());
                }
                // Resolve all fallible owner records before marking both the
                // exact writer and physical root under this single mutex.
                // A cancel observed before this check is a known refusal.
                let writer = s.writer.as_mut().ok_or_else(unavailable)?;
                let root = s.roots.as_mut_slice()[prepared.root.slot]
                    .as_mut()
                    .ok_or_else(unavailable)?;
                // No allocation, callback or fallible step between the flag
                // and root designation. Later cancel observes Published.
                writer.publication = WriterPublication::Published;
                root.prepared_by = None;
                s.current = prepared.root;
                Ok(InstalledVolatile {
                    root_id: prepared.root.id,
                    stamp,
                })
            })();
            let detached = if decision.is_err() {
                s.detach_prepared(prepared.root, prepared.writer)
            } else {
                None
            };
            let retired = if decision.is_ok() {
                s.detach_retired(prepared.base)
            } else {
                None
            };
            (decision, detached, retired)
        };
        // An installed root is already known. Synthetic observer timeout or
        // poison cannot retroactively change the installed result.
        if let (Some(observer), Ok(installed)) = (self.observer, &result) {
            let witness = PublicationWitness {
                child_sequence: w.pin.child.sequence,
                generation: w.pin.child.generation,
                writer_id: w.id,
                base_root_id: prepared.base.id,
                root_id: installed.root_id,
                frontier: installed.stamp.frontier(),
                catalog_epoch: installed.stamp.catalog_epoch(),
            };
            let _ = observer.after.reach(witness, observer.wait);
        }
        let stage = detached.map_or(Ok(()), |r| r.release());
        let old = retired.map_or(Ok(()), |r| r.release());
        let cleanup = self.settle(stage.and(old));
        match result {
            Ok(installed) => Ok(installed),
            Err(e) => cleanup.and(Err(e)),
        }
    }
    fn end_members(&self, p: &CleanupPermit<'_, 'a>, b: Self::ReadBorrow) -> Result<()> {
        let (detached, pin, root) = {
            let mut g = self.lock()?;
            let s = Self::live(&mut g)?;
            s.identity(p.identity())?;
            cleanup(p, b.child)?;
            s.borrow(&b)?;
            Self::begin_cleanup(s)?;
            let detached = s.borrows.as_mut_slice()[b.slot].take();
            let removable = s
                .pins
                .as_slice()
                .get(b.pin_slot)
                .and_then(Option::as_ref)
                .is_some_and(|r| r.id == b.pin_id && !r.active)
                && !s.has_borrow(b.pin_slot, b.pin_id);
            let pin = if removable {
                s.pins.as_mut_slice()[b.pin_slot].take()
            } else {
                None
            };
            let root = s.detach_retired(b.root);
            (detached, pin, root)
        };
        let child = detached.map_or(Ok(()), |b| b.release());
        let pin = pin.map_or(Ok(()), |p| p.release());
        let root = root.map_or(Ok(()), |r| r.release());
        self.settle(child.and(pin).and(root))
    }
    fn discard_prepared(
        &self,
        p: &CleanupPermit<'_, 'a>,
        w: &Self::Writer,
        r: Self::PreparedRoot,
    ) -> Result<()> {
        let detached = {
            let mut g = self.lock()?;
            let s = Self::live(&mut g)?;
            s.identity(p.identity())?;
            s.identity(&r.identity)?;
            if !core::ptr::eq(s.owner, r.owner) {
                return Err(denied());
            }
            cleanup(p, w.pin.child)?;
            s.pin(&w.pin)?;
            if r.writer != w.id
                || r.base != w.pin.root
                || !s
                    .writer
                    .as_ref()
                    .is_some_and(|r| r.matches(w.id, w.pin.child))
            {
                return Err(denied());
            }
            if s.root(r.root)?.prepared_by != Some(r.writer) || r.root == s.current {
                return Err(denied());
            }
            Self::begin_cleanup(s)?;
            s.detach_prepared(r.root, r.writer)
                .ok_or_else(unavailable)?
        };
        self.settle(detached.release())
    }
    fn release_pin(&self, p: &CleanupPermit<'_, 'a>, pin: Self::ReadPin) -> Result<()> {
        self.release_pin_internal(p, pin, None)
    }
    fn release_writer(&self, p: &CleanupPermit<'_, 'a>, w: Self::Writer) -> Result<()> {
        self.release_pin_internal(p, w.pin, Some(w.id))
    }
    fn failed_begin_drain(
        &self,
        p: &CleanupPermit<'_, 'a>,
        i: &Self::Instance,
    ) -> Result<DrainObservation> {
        let (sequence, generation) = p.admitted_child().ok_or_else(denied)?;
        let child = Child {
            sequence,
            generation,
        };
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        s.identity(p.identity())?;
        s.identity(&i.identity)?;
        if !core::ptr::eq(s.owner, i.owner) {
            return Err(denied());
        }
        let outstanding = s.pending_cleanup != 0
            || s.writer.as_ref().is_some_and(|w| w.child == child)
            || s.pins.as_slice().iter().flatten().any(|r| r.child == child)
            || s.borrows
                .as_slice()
                .iter()
                .flatten()
                .any(|r| r.child == child);
        Ok(if outstanding {
            DrainObservation::DrainIncomplete
        } else {
            DrainObservation::Closed
        })
    }
    fn close_admission(
        &self,
        p: &CleanupPermit<'_, 'a>,
        i: &Self::Instance,
        _: CloseDeadline,
    ) -> Result<DrainObservation> {
        if p.admitted_child().is_some() {
            return Err(denied());
        }
        let mut g = self.lock()?;
        let s = Self::live(&mut g)?;
        s.identity(p.identity())?;
        s.identity(&i.identity)?;
        if !core::ptr::eq(s.owner, i.owner) {
            return Err(denied());
        }
        if s.phase == Phase::Open {
            s.phase = Phase::Closing;
        }
        Ok(DrainObservation::DrainIncomplete)
    }
    fn retire_instance(
        &self,
        p: &CleanupPermit<'_, 'a>,
        i: &Self::Instance,
        _: CloseDeadline,
    ) -> Result<DrainObservation> {
        if p.admitted_child().is_some() {
            return Err(denied());
        }
        let detached = {
            let mut g = self.lock()?;
            let s = Self::live(&mut g)?;
            s.identity(p.identity())?;
            s.identity(&i.identity)?;
            if !core::ptr::eq(s.owner, i.owner) {
                return Err(denied());
            }
            if s.phase == Phase::Open
                || s.pending_cleanup != 0
                || s.writer.is_some()
                || s.pins.as_slice().iter().any(Option::is_some)
                || s.borrows.as_slice().iter().any(Option::is_some)
                || s.roots
                    .as_slice()
                    .iter()
                    .flatten()
                    .any(|r| r.prepared_by.is_some())
            {
                return Ok(DrainObservation::DrainIncomplete);
            }
            let state = g.live.take();
            g.retired = true;
            state
        };
        detached.ok_or_else(unavailable)?.release()?;
        Ok(DrainObservation::Closed)
    }
}

impl Drop for MemoryStore<'_, '_> {
    fn drop(&mut self) {
        // Exclusive host destruction, not poison recovery to Ready. Never
        // claim Closed or return charge for an unresolved live provider.
        let state = match self.gate.get_mut() {
            Ok(state) => state,
            Err(poison) => poison.into_inner(),
        };
        if let Some(live) = state.live.as_mut() {
            live.retain_unresolved();
        }
    }
}

#[cfg(test)]
mod observer_tests {
    use super::*;
    use samueldb_error::ErrorCode;

    #[test]
    fn synthetic_latch_one_shot_plumbing_does_not_imply_publication() {
        // Unit test of observer synchronization only, not LV5 effect evidence.
        let latch = ObserverLatch::new();
        latch.arm().unwrap();
        let witness = PublicationWitness {
            child_sequence: 7,
            generation: 2,
            writer_id: 9,
            base_root_id: 4,
            root_id: 5,
            frontier: 3,
            catalog_epoch: 1,
        };
        let wait = Duration::from_secs(3);
        std::thread::scope(|scope| {
            let publisher = scope.spawn(|| latch.reach(witness, wait));
            assert_eq!(latch.wait(wait).unwrap(), witness);
            latch.release().unwrap();
            assert!(publisher.join().unwrap().is_ok());
        });
        assert_eq!(latch.arm().unwrap_err().code(), ErrorCode::Denied);
        assert_eq!(latch.release().unwrap_err().code(), ErrorCode::Denied);
    }
    #[test]
    fn observer_invalid_or_reserved_binding_precedes_latch_visibility() {
        let invalid_observer = SyntheticPublicationObserver::new(Duration::ZERO);
        assert_eq!(
            invalid_observer.reserve_binding().unwrap_err().code(),
            ErrorCode::InvalidValue
        );
        assert!(!invalid_observer.claimed.load(Ordering::Acquire));
        let observer = SyntheticPublicationObserver::new(Duration::from_secs(1));
        observer.reserve_binding().unwrap();
        assert_eq!(observer.arm_before().unwrap_err().code(), ErrorCode::Denied);
        assert_eq!(
            observer.reserve_binding().unwrap_err().code(),
            ErrorCode::Busy
        );
        observer.undo_unbound_reservation();
        observer.reserve_binding().unwrap();
        observer.activate_binding();
        observer.arm_before().unwrap();
        assert_eq!(
            observer.reserve_binding().unwrap_err().code(),
            ErrorCode::Busy
        );
    }
    #[test]
    fn abandoned_latch_refuses_instead_of_infinite_wait() {
        let latch = ObserverLatch::new();
        latch.arm().unwrap();
        assert_eq!(
            latch.wait(Duration::ZERO).unwrap_err().code(),
            ErrorCode::Deadline
        );
        assert_eq!(latch.armed().unwrap_err().code(), ErrorCode::Deadline);
        assert_eq!(latch.release().unwrap_err().code(), ErrorCode::Denied);
    }
}
