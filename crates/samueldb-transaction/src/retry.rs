//! Private synthetic mode3 replay candidate. This code does not establish
//! native barrier reachability, typed logical effect apply, or a live receipt.
use crate::{replay_corrupt, replay_denied, replay_exhausted, Id1AllocationCandidate};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReservationLocation {
    pub writer: [u8; 16],
    pub object: u64,
    pub ordinal: u64,
}
impl ReservationLocation {
    fn validate(self) -> Result<()> {
        if self.writer == [0; 16] || self.object == 0 {
            return Err(replay_corrupt());
        }
        Ok(())
    }
    fn precedes_or_equal(self, other: Self) -> bool {
        self.object < other.object
            || (self.object == other.object
                && self.writer == other.writer
                && self.ordinal <= other.ordinal)
    }
}
/// Inert scoped historical selector, with no permission or payload authority.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct ReplayKey<'p> {
    pub store: [u8; 16],
    pub tenant: [u8; 16],
    pub client: [u8; 16],
    pub window: u64,
    pub kind: &'p str,
    pub key: &'p [u8],
}
impl ReplayKey<'_> {
    pub(crate) fn validate(self) -> Result<()> {
        if self.store == [0; 16]
            || self.tenant == [0; 16]
            || self.client == [0; 16]
            || self.window != 1
            || self.kind != "d1c.create"
        {
            return Err(replay_corrupt());
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct ReplayBinding<'p> {
    pub key: ReplayKey<'p>,
    pub tx: [u8; 16],
    pub object: [u8; 16],
    pub digest: [u8; 32],
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum TerminalCandidate {
    Committed {
        position: u64,
        location: ReservationLocation,
    },
    Aborted {
        reason: u8,
        location: ReservationLocation,
    },
}
impl TerminalCandidate {
    pub(crate) fn location(self) -> ReservationLocation {
        match self {
            Self::Committed { location, .. } | Self::Aborted { location, .. } => location,
        }
    }
}
/// Inert candidate-only facts; KnownDecision requires separate current proof
/// and actual coherent typed application before external publication.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum ReplayLookup {
    Unknown,
    ReserveOnly,
    Conflict,
    Retired,
    KnownDecision(TerminalCandidate),
}

#[derive(Clone, Copy)]
pub struct WindowFence<'p> {
    pub tenant: [u8; 16],
    pub client: [u8; 16],
    pub kind: &'p str,
    pub retired_through: u64,
}

pub struct ReplayEntry<'a> {
    store: [u8; 16],
    tenant: [u8; 16],
    client: [u8; 16],
    window: u64,
    key: ChargedBuffer<'a, Vec<u8>>,
    tx: [u8; 16],
    object: [u8; 16],
    digest: [u8; 32],
    reservation: ReservationLocation,
    terminal: Option<TerminalCandidate>,
    begun: bool,
}
impl<'a> ReplayEntry<'a> {
    pub fn binding(&self) -> ReplayBinding<'_> {
        ReplayBinding {
            key: ReplayKey {
                store: self.store,
                tenant: self.tenant,
                client: self.client,
                window: self.window,
                kind: "d1c.create",
                key: self.key.as_slice(),
            },
            tx: self.tx,
            object: self.object,
            digest: self.digest,
        }
    }
    pub const fn reservation(&self) -> ReservationLocation {
        self.reservation
    }
    pub const fn terminal(&self) -> Option<TerminalCandidate> {
        self.terminal
    }
    fn matches_key(&self, k: ReplayKey<'_>, g: &mut RequestGrant<'a>) -> Result<bool> {
        let work = u64::try_from(k.key.len()).map_err(|_| replay_exhausted())?;
        g.consume_work(work.checked_add(1).ok_or_else(replay_exhausted)?)?;
        Ok(self.binding().key == k)
    }
    fn matches_binding(&self, b: ReplayBinding<'_>, g: &mut RequestGrant<'a>) -> Result<bool> {
        Ok(self.matches_key(b.key, g)?
            && self.tx == b.tx
            && self.object == b.object
            && self.digest == b.digest)
    }
}

/// Caller maps fully checked WAL segment records. No raw frame or candidate
/// can attest a physical owner barrier or a logical applied result.
enum ReplayEvent<'p> {
    Reserve(ReplayBinding<'p>),
    Begin {
        binding: ReplayBinding<'p>,
        frontier: u64,
        catalog_epoch: u64,
    },
    Mutation {
        tx: [u8; 16],
    },
    Intent {
        tx: [u8; 16],
    },
    Commit {
        tx: [u8; 16],
        digest: [u8; 32],
        position: u64,
        first: u64,
        last: u64,
        count: u32,
    },
    Abort {
        binding: ReplayBinding<'p>,
        reason: u8,
        begin_ordinal: Option<u64>,
    },
    End,
}
struct Batch {
    index: usize,
    first: u64,
    count: u32,
    has_mutation: bool,
}
pub struct ReplayState<'a> {
    store: [u8; 16],
    decision_frontier: u64,
    catalog_epoch: u64,
    high_water: u128,
    coverage: Option<ReservationLocation>,
    next_segment: Option<([u8; 16], u64)>,
    entries: ChargedBuffer<'a, Vec<ReplayEntry<'a>>>,
    fences: ChargedBuffer<'a, Vec<WindowFence<'static>>>,
    batch: Option<Batch>,
    seed_finished: bool,
    blocked: bool,
    sealed: bool,
    observed_scan: Option<([u8; 16], u64, [u8; 32])>,
    // Exact possibly submitted operation, retained without advancing H.
    uncertain_reservation: Option<UncertainReservation<'a>>,
}
impl<'a> ReplayState<'a> {
    /// Caller supplies checked checkpoint coordinates as an inert candidate.
    /// Exact allocation and outcome inventory is independently seeded before replay.
    pub fn from_seed(
        store: [u8; 16],
        frontier: u64,
        catalog_epoch: u64,
        high_water: u128,
        coverage: Option<ReservationLocation>,
        capacity: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        crate::isolation::validate_candidate_cut(frontier, catalog_epoch, high_water)?;
        if store == [0; 16]
            || (coverage.is_none() && (frontier != 0 || catalog_epoch != 0 || high_water != 1))
        {
            return Err(replay_corrupt());
        }
        if let Some(c) = coverage {
            c.validate()?;
        }
        if high_water - 1 > u128::from(capacity) {
            return Err(replay_exhausted());
        }
        let entries = g.try_retained_vector(capacity)?;
        let fences = match g.try_retained_vector(capacity) {
            Ok(v) => v,
            Err(e) => {
                entries.release_checked()?;
                return Err(e);
            }
        };
        Ok(Self {
            store,
            decision_frontier: frontier,
            catalog_epoch,
            high_water,
            coverage,
            next_segment: None,
            entries,
            fences,
            batch: None,
            seed_finished: false,
            blocked: false,
            sealed: false,
            observed_scan: None,
            uncertain_reservation: None,
        })
    }
    pub const fn store(&self) -> [u8; 16] {
        self.store
    }
    pub const fn frontier(&self) -> u64 {
        self.decision_frontier
    }
    pub const fn catalog_epoch(&self) -> u64 {
        self.catalog_epoch
    }
    pub const fn high_water(&self) -> u128 {
        self.high_water
    }
    pub const fn coverage(&self) -> Option<ReservationLocation> {
        self.coverage
    }
    pub const fn is_blocked(&self) -> bool {
        self.blocked
    }
    pub fn entries(&self) -> &[ReplayEntry<'a>] {
        self.entries.as_slice()
    }
    fn check_grant(&self, g: &RequestGrant<'a>) -> Result<()> {
        if self.entries.same_ledger(g) && self.fences.same_ledger(g) {
            Ok(())
        } else {
            Err(replay_denied())
        }
    }
    fn validate_binding(&self, b: ReplayBinding<'_>) -> Result<()> {
        crate::transaction::validate_selected_create(b)?;
        if b.key.store != self.store {
            return Err(replay_denied());
        }
        Ok(())
    }
    fn find_key(&self, k: ReplayKey<'_>, g: &mut RequestGrant<'a>) -> Result<Option<usize>> {
        for (i, e) in self.entries.as_slice().iter().enumerate() {
            if e.matches_key(k, g)? {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }
    /// No authority conveyed: Recovery owner must authorize the historical
    /// scope before any external disclosure of this exact candidate fact.
    pub fn binding_for_key(
        &self,
        key: ReplayKey<'_>,
        digest: [u8; 32],
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<ReplayBinding<'_>>> {
        self.check_grant(g)?;
        key.validate()?;
        if key.store != self.store {
            return Err(replay_denied());
        }
        let Some(i) = self.find_key(key, g)? else {
            return Ok(None);
        };
        let b = self.entries.as_slice()[i].binding();
        if b.digest != digest {
            return Err(replay_corrupt());
        }
        Ok(Some(b))
    }
    fn find_binding(&self, b: ReplayBinding<'_>, g: &mut RequestGrant<'a>) -> Result<usize> {
        self.validate_binding(b)?;
        let i = self.find_key(b.key, g)?.ok_or_else(replay_corrupt)?;
        if !self.entries.as_slice()[i].matches_binding(b, g)? {
            return Err(replay_corrupt());
        }
        Ok(i)
    }
    fn retired(&self, k: ReplayKey<'_>, g: &mut RequestGrant<'a>) -> Result<bool> {
        for &f in self.fences.as_slice() {
            g.consume_work(1)?;
            if crate::closed_scope::is_retired(f, k) {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn prepare_entry(
        &self,
        b: ReplayBinding<'_>,
        location: ReservationLocation,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReplayEntry<'a>> {
        self.validate_binding(b)?;
        if self.entries.as_slice().len() == self.entries.capacity() {
            return Err(replay_exhausted());
        }
        location.validate()?;
        for e in self.entries.as_slice() {
            g.consume_work(1)?;
            if e.tx == b.tx
                || e.object == b.object
                || e.reservation == location
                || e.matches_key(b.key, g)?
            {
                return Err(replay_corrupt());
            }
        }
        let len = u64::try_from(b.key.key.len()).map_err(|_| replay_exhausted())?;
        g.check_input_bytes(len)?;
        let mut key = g.try_retained_vector(len)?;
        for &v in b.key.key {
            if let Err(e) = g.consume_work(1) {
                key.release_checked()?;
                return Err(e);
            }
            if let Err(e) = key.try_push(v) {
                key.release_checked()?;
                return Err(e);
            }
        }
        Ok(ReplayEntry {
            store: b.key.store,
            tenant: b.key.tenant,
            client: b.key.client,
            window: b.key.window,
            key,
            tx: b.tx,
            object: b.object,
            digest: b.digest,
            reservation: location,
            terminal: None,
            begun: false,
        })
    }
    fn push_binding(
        &mut self,
        b: ReplayBinding<'_>,
        location: ReservationLocation,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let entry = self.prepare_entry(b, location, g)?;
        self.entries
            .try_push_owned(entry)
            .map_err(|_| replay_exhausted())
    }
    /// Preallocate the entire exact replay entry and outer slot before any
    /// reservation submit. Holding the private borrow excludes a second plan.
    /// This remains an inert owner candidate, not admission or an issued ID.
    pub fn prepare_reservation_candidate(
        &mut self,
        b: ReplayBinding<'_>,
        location: ReservationLocation,
        g: &mut RequestGrant<'a>,
    ) -> Result<PreparedReservation<'_, 'a>> {
        self.check_grant(g)?;
        self.check_position(location)?;
        if self.plan_next(b.key, g)?.bytes() != b.object {
            return Err(replay_denied());
        }
        let entry = self.prepare_entry(b, location, g)?;
        Ok(PreparedReservation { state: self, entry })
    }
    /// Freeze one exact structural terminal candidate, separate from live
    /// typed descriptor/apply authority. No physical submit occurs here.
    pub fn prepare_terminal_candidate(
        &mut self,
        binding: ReplayBinding<'_>,
        scan: &samueldb_wal::SegmentScan<'_, 'a>,
        first: u64,
        expected_descriptor: Option<&[u8]>,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<PreparedTerminal<'_, 'a>> {
        self.check_grant(g)?;
        if self.batch.is_some()
            || !matches!(
                self.inspect_candidate(binding.key, Some(binding.digest), g)?,
                ReplayLookup::ReserveOnly
            )
        {
            return Err(replay_denied());
        }
        let index = self.find_binding(binding, g)?;
        let plan = crate::commit::check_create_batch(
            binding,
            self.decision_frontier,
            self.catalog_epoch,
            scan,
            first,
            expected_descriptor,
            g,
            cancel,
        )?;
        self.check_position(plan.first)?;
        // The closure-free final update requires no fallible work or growth.
        Ok(PreparedTerminal {
            state: self,
            index,
            plan,
        })
    }
    pub fn seed_allocation(
        &mut self,
        b: ReplayBinding<'_>,
        location: ReservationLocation,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_grant(g)?;
        if self.seed_finished
            || self.blocked
            || self.coverage.is_none_or(|c| !location.precedes_or_equal(c))
        {
            return Err(replay_corrupt());
        }
        let expected = (self.entries.as_slice().len() as u128)
            .checked_add(2)
            .ok_or_else(replay_exhausted)?;
        if u128::from_be_bytes(b.object) != expected || expected > self.high_water {
            return Err(replay_corrupt());
        }
        self.push_binding(b, location, g)
    }
    pub fn seed_outcome(
        &mut self,
        b: ReplayBinding<'_>,
        out: TerminalCandidate,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_grant(g)?;
        let loc = out.location();
        loc.validate()?;
        if self.blocked
            || self.seed_finished
            || self.coverage.is_none_or(|c| !loc.precedes_or_equal(c))
        {
            return Err(replay_corrupt());
        }
        let i = self.find_binding(b, g)?;
        let entry = &self.entries.as_slice()[i];
        if entry.terminal.is_some()
            || entry.reservation == loc
            || !entry.reservation.precedes_or_equal(loc)
        {
            return Err(replay_corrupt());
        }
        match out {
            TerminalCandidate::Committed { position, .. } => {
                if position == 0 || position > self.decision_frontier {
                    return Err(replay_corrupt());
                }
                for e in self.entries.as_slice() {
                    g.consume_work(1)?;
                    if matches!(e.terminal,Some(TerminalCandidate::Committed{position:p,..}) if p==position)
                    {
                        return Err(replay_corrupt());
                    }
                }
            }
            TerminalCandidate::Aborted { reason, .. } => {
                crate::rollback::validate_abort_reason(reason)?
            }
        }
        for e in self.entries.as_slice() {
            g.consume_work(1)?;
            if e.terminal.is_some_and(|t| t.location() == loc) {
                return Err(replay_corrupt());
            }
        }
        self.entries.as_mut_slice()[i].terminal = Some(out);
        Ok(())
    }
    pub fn seed_fence(&mut self, f: WindowFence<'_>, g: &mut RequestGrant<'a>) -> Result<()> {
        self.check_grant(g)?;
        if self.blocked
            || self.seed_finished
            || f.tenant == [0; 16]
            || f.client == [0; 16]
            || f.kind != "d1c.create"
            || f.retired_through == 0
        {
            return Err(replay_corrupt());
        }
        for v in self.fences.as_slice() {
            g.consume_work(1)?;
            if v.tenant == f.tenant && v.client == f.client && v.kind == f.kind {
                return Err(replay_corrupt());
            }
        }
        self.fences
            .try_push_owned(WindowFence {
                tenant: f.tenant,
                client: f.client,
                kind: "d1c.create",
                retired_through: f.retired_through,
            })
            .map_err(|_| replay_exhausted())
    }
    pub fn finish_seed(&mut self) -> Result<()> {
        if self.blocked
            || self.seed_finished
            || self.entries.as_slice().len() as u128 != self.high_water - 1
        {
            return Err(replay_corrupt());
        }
        self.seed_finished = true;
        Ok(())
    }
    pub fn inspect_candidate(
        &self,
        key: ReplayKey<'_>,
        digest: Option<[u8; 32]>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReplayLookup> {
        self.check_grant(g)?;
        key.validate()?;
        if key.store != self.store || !self.seed_finished || self.blocked {
            return Err(replay_denied());
        }
        if self.retired(key, g)? {
            return Ok(ReplayLookup::Retired);
        }
        match self.find_key(key, g)? {
            None => Ok(ReplayLookup::Unknown),
            Some(i) => {
                let e = &self.entries.as_slice()[i];
                if digest.is_some_and(|d| d != e.digest) {
                    return Ok(ReplayLookup::Conflict);
                }
                Ok(e.terminal
                    .map_or(ReplayLookup::ReserveOnly, ReplayLookup::KnownDecision))
            }
        }
    }
    /// Candidate H+1 from existing replay only. Calling cannot reserve or issue.
    pub fn plan_next(
        &self,
        key: ReplayKey<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Id1AllocationCandidate> {
        if self.batch.is_some()
            || self.next_segment.is_some()
            || !matches!(self.inspect_candidate(key, None, g)?, ReplayLookup::Unknown)
        {
            return Err(replay_denied());
        }
        Id1AllocationCandidate::from_h(self.high_water)
    }
    pub fn advance_segment(
        &mut self,
        previous: ReservationLocation,
        next_writer: [u8; 16],
        next_object: u64,
    ) -> Result<()> {
        if !self.seed_finished
            || self.blocked
            || self.next_segment.is_some()
            || self.coverage != Some(previous)
            || self.batch.is_some()
            || (self.observed_scan.is_some() && !self.sealed)
            || next_writer == [0; 16]
            || next_object <= previous.object
        {
            return Err(replay_corrupt());
        }
        self.next_segment = Some((next_writer, next_object));
        self.sealed = false;
        self.observed_scan = None;
        Ok(())
    }
    pub(crate) fn check_position(&self, loc: ReservationLocation) -> Result<()> {
        loc.validate()?;
        if let Some((writer, object)) = self.next_segment {
            if loc.writer == writer && loc.object == object && loc.ordinal == 0 {
                return Ok(());
            }
            return Err(replay_corrupt());
        }
        if self.sealed {
            return Err(replay_corrupt());
        }
        if let Some(previous) = self.coverage {
            crate::durability::follow_ordinal(previous, loc)
        } else if loc.ordinal == 0 {
            Ok(())
        } else {
            Err(replay_corrupt())
        }
    }
    fn observe_record(
        &mut self,
        location: ReservationLocation,
        event: ReplayEvent<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_grant(g)?;
        if !self.seed_finished || self.blocked {
            return Err(replay_denied());
        }
        let result = (|| {
            g.consume_work(1)?;
            self.check_position(location)?;
            match event {
                ReplayEvent::Reserve(b) => {
                    if self.batch.is_some() || self.retired(b.key, g)? {
                        return Err(replay_corrupt());
                    }
                    let next = Id1AllocationCandidate::from_h(self.high_water)?;
                    if b.object != next.bytes() {
                        return Err(replay_corrupt());
                    }
                    self.push_binding(b, location, g)?;
                    self.high_water = u128::from_be_bytes(b.object);
                }
                ReplayEvent::Begin {
                    binding,
                    frontier,
                    catalog_epoch,
                } => {
                    if self.batch.is_some()
                        || frontier != self.decision_frontier
                        || catalog_epoch != self.catalog_epoch
                    {
                        return Err(replay_corrupt());
                    }
                    let index = self.find_binding(binding, g)?;
                    if self.entries.as_slice()[index].terminal.is_some()
                        || self.entries.as_slice()[index].begun
                    {
                        return Err(replay_corrupt());
                    }
                    self.entries.as_mut_slice()[index].begun = true;
                    self.batch = Some(Batch {
                        index,
                        first: location.ordinal,
                        count: 1,
                        has_mutation: false,
                    });
                }
                ReplayEvent::Mutation { tx } | ReplayEvent::Intent { tx } => {
                    let b = self.batch.as_mut().ok_or_else(replay_corrupt)?;
                    if self.entries.as_slice()[b.index].tx != tx {
                        return Err(replay_corrupt());
                    }
                    b.count = b.count.checked_add(1).ok_or_else(replay_exhausted)?;
                    b.has_mutation |= matches!(event, ReplayEvent::Mutation { .. });
                }
                ReplayEvent::Commit {
                    tx,
                    digest,
                    position,
                    first,
                    last,
                    count,
                } => {
                    let b = self.batch.as_ref().ok_or_else(replay_corrupt)?;
                    let e = &self.entries.as_slice()[b.index];
                    if !b.has_mutation
                        || e.tx != tx
                        || e.digest != digest
                        || e.terminal.is_some()
                        || b.first != first
                        || b.count != count
                        || last.checked_add(1) != Some(location.ordinal)
                        || last.checked_sub(first).and_then(|n| n.checked_add(1))
                            != Some(u64::from(count))
                    {
                        return Err(replay_corrupt());
                    }
                    let (new_f, new_e) = crate::commit::next_create_cut(
                        self.decision_frontier,
                        self.catalog_epoch,
                        position,
                    )?;
                    let index = b.index;
                    self.entries.as_mut_slice()[index].terminal =
                        Some(TerminalCandidate::Committed { position, location });
                    self.decision_frontier = new_f;
                    self.catalog_epoch = new_e;
                    self.batch = None;
                }
                ReplayEvent::Abort {
                    binding,
                    reason,
                    begin_ordinal,
                } => {
                    crate::rollback::validate_abort_reason(reason)?;
                    let index = self.find_binding(binding, g)?;
                    if self.entries.as_slice()[index].terminal.is_some() {
                        return Err(replay_corrupt());
                    }
                    match (&self.batch, begin_ordinal) {
                        (Some(b), Some(first)) if b.index == index && b.first == first => {}
                        (None, None) => {}
                        _ => return Err(replay_corrupt()),
                    }
                    self.entries.as_mut_slice()[index].terminal =
                        Some(TerminalCandidate::Aborted { reason, location });
                    self.batch = None;
                }
                ReplayEvent::End => {
                    self.batch = None;
                    self.sealed = true;
                }
            }
            self.coverage = Some(location);
            self.next_segment = None;
            Ok(())
        })();
        if result.is_err() {
            self.blocked = true;
        }
        result
    }
    /// Accept a structurally complete exact WAL SegmentScan, not a standalone
    /// raw parsed frame or freestanding hash. This remains candidate replay only.
    pub fn observe_scanned_record(
        &mut self,
        scan: &samueldb_wal::SegmentScan<'_, 'a>,
        index: usize,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<()> {
        use samueldb_wal::Record;
        self.check_grant(g)?;
        if !scan.same_ledger(g) {
            return Err(replay_denied());
        }
        if cancel.load(core::sync::atomic::Ordering::Acquire) {
            return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
        }
        let result = (|| {
            let context = scan.context();
            if !scan.complete() || self.store != context.store {
                return Err(replay_corrupt());
            }
            let observed = (context.writer, context.object, scan.observed_digest());
            if self
                .observed_scan
                .is_some_and(|previous| previous != observed)
            {
                return Err(replay_corrupt());
            }

            let rec = scan.records().get(index).ok_or_else(replay_corrupt)?;
            let location = ReservationLocation {
                writer: context.writer,
                object: context.object,
                ordinal: rec.ordinal(),
            };
            fn make_key(
                store: [u8; 16],
                op: samueldb_wal::OperationKey<'_>,
                window: u64,
            ) -> ReplayKey<'_> {
                ReplayKey {
                    store,
                    tenant: op.tenant,
                    client: op.client,
                    window,
                    kind: op.kind,
                    key: op.key,
                }
            }
            let event = match rec.record() {
                Record::Reservation(r) => ReplayEvent::Reserve(ReplayBinding {
                    key: make_key(context.store, r.key, r.window),
                    tx: r.tx,
                    object: r.object,
                    digest: r.digest,
                }),
                Record::Begin(b) => {
                    let key = make_key(context.store, b.key.ok_or_else(replay_corrupt)?, b.window);
                    let object = self
                        .binding_for_key(key, b.digest, g)?
                        .ok_or_else(replay_corrupt)?
                        .object;
                    ReplayEvent::Begin {
                        binding: ReplayBinding {
                            key,
                            tx: b.tx,
                            object,
                            digest: b.digest,
                        },
                        frontier: b.snapshot,
                        catalog_epoch: b.catalog_epoch,
                    }
                }
                Record::Mutation(m) => ReplayEvent::Mutation { tx: m.tx },
                Record::Intent(i) => ReplayEvent::Intent { tx: i.tx },
                Record::Commit(c) => ReplayEvent::Commit {
                    tx: c.tx,
                    digest: c.digest,
                    position: c.position,
                    first: c.first,
                    last: c.last,
                    count: c.count,
                },
                Record::Abort(a) => {
                    let key = make_key(context.store, a.key, a.window);
                    let object = self
                        .binding_for_key(key, a.digest, g)?
                        .ok_or_else(replay_corrupt)?
                        .object;
                    ReplayEvent::Abort {
                        binding: ReplayBinding {
                            key,
                            tx: a.tx,
                            object,
                            digest: a.digest,
                        },
                        reason: a.reason,
                        begin_ordinal: a.begin,
                    }
                }
                Record::End(_) => ReplayEvent::End,
            };
            self.observe_record(location, event, g)?;
            self.observed_scan = Some(observed);
            if cancel.load(core::sync::atomic::Ordering::Acquire) {
                return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
            }
            Ok(())
        })();
        if result.is_err() {
            self.blocked = true;
        }
        result
    }
    /// Strict selected create-only replay entry. Every committed range must
    /// cover one typed catalog Put, canonical descriptor and independently
    /// recomputed original logical request. Sealed scans and earlier commits
    /// are verified at their exact terminal ordinal. No recovered read/write
    /// authority or complete inventory evidence is inferred here. The legacy
    /// structural diagnostic entry remains available for fixture inspection.
    pub fn observe_scanned_create_record(
        &mut self,
        scan: &samueldb_wal::SegmentScan<'_, 'a>,
        index: usize,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<()> {
        use samueldb_wal::Record;
        self.check_grant(g)?;
        let verified = (|| {
            let rec = scan.records().get(index).ok_or_else(replay_corrupt)?;
            if let Record::Commit(commit) = rec.record() {
                let batch = self.batch.as_ref().ok_or_else(replay_corrupt)?;
                if batch.first != commit.first {
                    return Err(replay_corrupt());
                }
                let b = self
                    .entries
                    .as_slice()
                    .get(batch.index)
                    .ok_or_else(replay_corrupt)?
                    .binding();
                let m_index =
                    usize::try_from(commit.first.checked_add(1).ok_or_else(replay_exhausted)?)
                        .map_err(|_| replay_exhausted())?;
                let mutation = scan.records().get(m_index).ok_or_else(replay_corrupt)?;
                let Record::Mutation(m) = mutation.record() else {
                    return Err(replay_corrupt());
                };
                crate::commit::check_create_range(
                    b,
                    self.decision_frontier,
                    self.catalog_epoch,
                    scan,
                    commit.first,
                    index,
                    Some(m.value),
                    g,
                    cancel,
                )?;
            }
            Ok(())
        })();
        if let Err(e) = verified {
            self.blocked = true;
            return Err(e);
        }
        self.observe_scanned_record(scan, index, g, cancel)
    }
    pub fn complete_candidate(&self) -> bool {
        self.seed_finished && !self.blocked && self.next_segment.is_none() && self.batch.is_none()
    }
    /// The first closed-root fixture may adopt only completely empty genesis.
    pub(crate) fn is_closed_genesis(&self) -> bool {
        self.complete_candidate()
            && self.coverage.is_none()
            && self.entries.as_slice().is_empty()
            && self.fences.as_slice().is_empty()
            && self.uncertain_reservation.is_none()
            && self.high_water == 1
            && self.catalog_epoch == 0
            && self.decision_frontier == 0
    }
    /// Fence all original charged candidate evidence after possible submission
    /// whose logical installation or exact cleanup cannot be proven.
    pub(crate) fn retain_unresolved(&mut self) {
        self.blocked = true;
        self.entries.retain_unresolved();
        self.fences.retain_unresolved();
        for entry in self.entries.as_mut_slice() {
            entry.key.retain_unresolved();
        }
        if let Some(entry) = self.uncertain_reservation.as_mut() {
            entry.0.key.retain_unresolved();
        }
    }
    pub fn release_checked(mut self) -> Result<()> {
        if let Some(_entry) = self.uncertain_reservation.take() {
            self.entries.retain_unresolved();
            self.fences.retain_unresolved();
            for prior in self.entries.as_mut_slice() {
                prior.key.retain_unresolved();
            }
            return Err(samueldb_error::G1vError::unavailable_fence(
                samueldb_error::OperationPhase::Cleanup,
            ));
        }
        let mut first = Ok(());
        while !self.entries.as_slice().is_empty() {
            let Some(e) = self
                .entries
                .swap_remove_owned(self.entries.as_slice().len() - 1)
            else {
                return Err(replay_corrupt());
            };
            first = first.and(e.key.release_checked());
        }
        first
            .and(self.entries.release_checked())
            .and(self.fences.release_checked())
    }
}

/// Move-only exclusive candidate reservation preflight. It contains every
/// allocation needed for candidate accounting, not physical admission.
/// Stage evidence never produces a public ObjectID or Ready state.
pub struct PreparedReservation<'s, 'a> {
    state: &'s mut ReplayState<'a>,
    entry: ReplayEntry<'a>,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ReservationCandidateProgress {
    NoSubmission,
    Uncertain,
    ExactBarrierCandidate,
}
impl<'a> PreparedReservation<'_, 'a> {
    pub fn binding(&self) -> ReplayBinding<'_> {
        self.entry.binding()
    }
    pub fn location(&self) -> ReservationLocation {
        self.entry.reservation()
    }
    /// Reconcile a stage exact to this candidate. The result is not provider
    /// adoption or stable-ID issuance; even ExactBarrierCandidate has no
    /// logical permission. A mismatch after possible submit fences the
    /// candidate and retains the original rather than allowing new work.
    pub fn reconcile(
        self,
        stage: &samueldb_wal::WalStage<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReservationCandidateProgress> {
        use crate::durability::{assess_reservation_stage, DurableStageAssessment};
        let loc = self.location();
        let stage_matches = stage.writer() == loc.writer
            && stage.locator().object == loc.object
            && stage.locator().ordinal == loc.ordinal;
        let result = if stage_matches {
            assess_reservation_stage(self.state, self.binding(), stage, g)
        } else {
            Err(replay_denied())
        };
        // Only an exact typed no-submission observation releases original
        // custody without advancing. All ambiguity conservatively retains it.
        if matches!(result, Ok(DurableStageAssessment::NoSubmission)) {
            self.entry.key.release_checked()?;
            return Ok(ReservationCandidateProgress::NoSubmission);
        }
        let mut entry = self.entry;
        if matches!(
            result,
            Ok(DurableStageAssessment::ExactFileBarrierAwaitingReachability)
        ) {
            let h = u128::from_be_bytes(entry.object);
            // Capacity held before submit; no growth or revalidation requiring
            // allocation. This advances only inert candidate ledger evidence.
            match self.state.entries.try_push_owned(entry) {
                Ok(()) => {
                    self.state.high_water = h;
                    self.state.coverage = Some(loc);
                    self.state.next_segment = None;
                    // Subsequent live append needs separately current complete
                    // prefix evidence, not the earlier partial scan identity.
                    self.state.observed_scan = None;
                    return Ok(ReservationCandidateProgress::ExactBarrierCandidate);
                }
                Err(e) => entry = e,
            }
        }
        self.state.blocked = true;
        // Keep exact original key, target and location, no H change.
        self.state.uncertain_reservation = Some(UncertainReservation(entry));
        match result {
            Err(e) => Err(e),
            _ => Ok(ReservationCandidateProgress::Uncertain),
        }
    }
    pub fn discard_before_submission(self) -> Result<()> {
        self.entry.key.release_checked()
    }
}
/// One exact privately checked structural batch candidate. This is not
/// typed application proof or a logical terminal receipt.
pub struct PreparedTerminal<'s, 'a> {
    state: &'s mut ReplayState<'a>,
    index: usize,
    plan: crate::commit::CheckedCreateBatch,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum TerminalCandidateProgress {
    NoSubmission,
    Uncertain,
    ExactBarrierAwaitingApply,
}
impl<'a> PreparedTerminal<'_, 'a> {
    pub fn scan_digest(&self) -> [u8; 32] {
        self.plan.scan_digest
    }
    pub fn first(&self) -> ReservationLocation {
        self.plan.first
    }
    pub fn terminal_location(&self) -> ReservationLocation {
        self.plan.terminal.location()
    }
    /// Only the exact privately staged checked scan may be reconciled.
    /// Neither the result nor candidate state is external commit evidence.
    pub fn reconcile(
        self,
        stage: &samueldb_wal::WalStage<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<TerminalCandidateProgress> {
        use crate::durability::{assess_terminal_stage, DurableStageAssessment};
        let location = self.plan.terminal.location();
        let matches = stage.writer() == location.writer
            && stage.locator().object == location.object
            && stage.locator().ordinal == location.ordinal
            && stage.first_ordinal() == self.plan.first.ordinal
            && stage.candidate_digest() == Some(self.plan.scan_digest)
            && self.plan.matches_terminal(stage.terminal_identity());
        let result = if matches {
            assess_terminal_stage(
                self.state,
                self.state.entries.as_slice()[self.index].binding(),
                stage,
                g,
            )
        } else {
            Err(replay_denied())
        };
        match result {
            Ok(DurableStageAssessment::NoSubmission) => Ok(TerminalCandidateProgress::NoSubmission),
            Ok(DurableStageAssessment::ExactFileBarrierAwaitingReachability) => {
                self.state.entries.as_mut_slice()[self.index].terminal = Some(self.plan.terminal);
                self.state.decision_frontier = self.plan.next_frontier;
                self.state.catalog_epoch = self.plan.next_epoch;
                self.state.coverage = Some(location);
                self.state.next_segment = None;
                self.state.observed_scan = None;
                Ok(TerminalCandidateProgress::ExactBarrierAwaitingApply)
            }
            result => {
                self.state.blocked = true;
                // Possible original terminal submission cannot be erased by
                // resource settlement. Fence the original live resource debt.
                self.state.entries.retain_unresolved();
                self.state.fences.retain_unresolved();
                for e in self.state.entries.as_mut_slice() {
                    e.key.retain_unresolved();
                }
                match result {
                    Err(e) => Err(e),
                    _ => Ok(TerminalCandidateProgress::Uncertain),
                }
            }
        }
    }
}
struct UncertainReservation<'a>(ReplayEntry<'a>);
impl Drop for UncertainReservation<'_> {
    fn drop(&mut self) {
        self.0.key.retain_unresolved();
    }
}

/// Row-only original, deliberately without an allocated ObjectID. Row effects
/// are identified by their complete canonical request, not an allocator entry.
#[derive(Clone, Copy)]
pub struct RowReplayBinding<'p> {
    pub key: ReplayKey<'p>,
    pub tx: [u8; 16],
    pub digest: [u8; 32],
}
impl RowReplayBinding<'_> {
    fn validate(self, store: [u8; 16]) -> Result<()> {
        if self.key.store != store
            || store == [0; 16]
            || self.key.tenant != store
            || self.key.client == [0; 16]
            || self.key.window != 1
            || self.key.kind != "d1c.write"
        {
            return Err(replay_denied());
        }
        crate::transaction_id::ReplayTxId::checked(self.tx)?;
        Ok(())
    }
    fn matches_key(
        self,
        key: samueldb_wal::OperationKey<'_>,
        window: u64,
        g: &mut RequestGrant<'_>,
    ) -> Result<bool> {
        g.consume_work(
            u64::try_from(key.key.len())
                .map_err(|_| replay_exhausted())?
                .checked_add(1)
                .ok_or_else(replay_exhausted)?,
        )?;
        Ok(self.key.tenant == key.tenant
            && self.key.client == key.client
            && self.key.kind == key.kind
            && self.key.key == key.key
            && self.key.window == window)
    }
}
struct RowOutcomeEntry<'a> {
    tenant: [u8; 16],
    client: [u8; 16],
    key: ChargedBuffer<'a, Vec<u8>>,
    tx: [u8; 16],
    digest: [u8; 32],
    terminal: TerminalCandidate,
}
/// Separate charged row-only candidate ledger. Base coordinates are inert
/// caller-supplied observations, not a recovered authority. No row operation
/// consumes H or increments E. Positive historical observations are candidate
/// facts only; live processing must separately install a typed Model root.
pub struct RowOutcomeLedger<'a> {
    store: [u8; 16],
    frontier: u64,
    epoch: u64,
    h: u128,
    coverage: Option<ReservationLocation>,
    entries: ChargedBuffer<'a, Vec<RowOutcomeEntry<'a>>>,
    uncertain: Option<RowOutcomeEntry<'a>>,
    blocked: bool,
}
impl<'a> RowOutcomeLedger<'a> {
    pub fn from_candidate(
        store: [u8; 16],
        frontier: u64,
        epoch: u64,
        h: u128,
        coverage: Option<ReservationLocation>,
        capacity: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        crate::isolation::validate_candidate_cut(frontier, epoch, h)?;
        if store == [0; 16] || (coverage.is_none() && (frontier, epoch, h) != (0, 0, 1)) {
            return Err(replay_corrupt());
        }
        if let Some(loc) = coverage {
            loc.validate()?;
        }
        Ok(Self {
            store,
            frontier,
            epoch,
            h,
            coverage,
            entries: g.try_retained_vector(capacity)?,
            uncertain: None,
            blocked: false,
        })
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        (self.frontier, self.epoch, self.h)
    }
    pub fn coverage(&self) -> Option<ReservationLocation> {
        self.coverage
    }
    pub fn is_blocked(&self) -> bool {
        self.blocked
    }
    pub fn len(&self) -> usize {
        self.entries.as_slice().len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.as_slice().is_empty()
    }
    fn check_grant(&self, g: &RequestGrant<'a>) -> Result<()> {
        if !self.entries.same_ledger(g) || self.blocked {
            return Err(replay_denied());
        }
        Ok(())
    }
    pub fn inspect_candidate(
        &self,
        key: ReplayKey<'_>,
        digest: Option<[u8; 32]>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReplayLookup> {
        self.check_grant(g)?;
        if key.store != self.store
            || key.tenant != self.store
            || key.client == [0; 16]
            || key.window != 1
            || key.kind != "d1c.write"
        {
            return Err(replay_denied());
        }
        for e in self.entries.as_slice() {
            g.consume_work(
                u64::try_from(key.key.len())
                    .map_err(|_| replay_exhausted())?
                    .checked_add(1)
                    .ok_or_else(replay_exhausted)?,
            )?;
            if e.client == key.client && e.tenant == key.tenant && e.key.as_slice() == key.key {
                return Ok(if digest.is_some_and(|d| d != e.digest) {
                    ReplayLookup::Conflict
                } else {
                    ReplayLookup::KnownDecision(e.terminal)
                });
            }
        }
        Ok(ReplayLookup::Unknown)
    }
    #[allow(clippy::too_many_arguments)]
    fn checked_entry(
        &self,
        b: RowReplayBinding<'_>,
        scan: &samueldb_wal::SegmentScan<'_, 'a>,
        first: u64,
        terminal_index: usize,
        request: Option<&[u8]>,
        descriptors: &[samueldb_storage_api::D1cObjectDescriptor<'_>],
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<RowOutcomeEntry<'a>> {
        use samueldb_wal::Record;
        self.check_grant(g)?;
        b.validate(self.store)?;
        if !scan.same_ledger(g)
            || !scan.complete()
            || scan.context().store != self.store
            || self.entries.capacity() == self.len()
            || !matches!(
                self.inspect_candidate(b.key, None, g)?,
                ReplayLookup::Unknown
            )
        {
            return Err(replay_denied());
        }
        for e in self.entries.as_slice() {
            g.consume_work(1)?;
            if e.tx == b.tx {
                return Err(replay_corrupt());
            }
        }
        if cancel.load(core::sync::atomic::Ordering::Acquire) {
            return Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled));
        }
        let records = scan.records();
        let first_index = usize::try_from(first).map_err(|_| replay_exhausted())?;
        let start = records.get(first_index).ok_or_else(replay_corrupt)?;
        let terminal = records.get(terminal_index).ok_or_else(replay_corrupt)?;
        let context = scan.context();
        let first_loc = ReservationLocation {
            writer: context.writer,
            object: context.object,
            ordinal: first,
        };
        first_loc.validate()?;
        if first_index > terminal_index || start.ordinal() != first {
            return Err(replay_corrupt());
        }
        if let Some(prior) = self.coverage {
            crate::durability::follow_ordinal(prior, first_loc)?;
        } else if first != 0 {
            return Err(replay_corrupt());
        }
        // This ledger is strictly same-segment. Cross-segment authority belongs
        // to separate recovery/rotation qualification. Detect any earlier
        // conflicting TxID or scoped row identity in the full checked prefix,
        // including prior allocation records and non-row terminal scopes.
        for record in &records[..first_index] {
            g.consume_work(1)?;
            let (tx, key, window) = match record.record() {
                Record::Reservation(r) => (r.tx, Some(r.key), r.window),
                Record::Begin(r) => (r.tx, r.key, r.window),
                Record::Abort(r) => (r.tx, Some(r.key), r.window),
                Record::Commit(r) => (r.tx, None, 0),
                Record::Mutation(r) => (r.tx, None, 0),
                Record::Intent(r) => (r.tx, None, 0),
                Record::End(_) => return Err(replay_corrupt()),
            };
            if tx == b.tx
                || match key {
                    Some(k) => b.matches_key(k, window, g)?,
                    None => false,
                }
            {
                return Err(replay_corrupt());
            }
        }
        let location = ReservationLocation {
            ordinal: terminal.ordinal(),
            ..first_loc
        };
        let output = match terminal.record() {
            Record::Commit(t) => {
                let Record::Begin(begin) = start.record() else {
                    return Err(replay_corrupt());
                };
                if begin.tx != b.tx
                    || begin.digest != b.digest
                    || begin.snapshot != self.frontier
                    || begin.catalog_epoch != self.epoch
                    || begin.policy_epoch != 0
                    || !b.matches_key(begin.key.ok_or_else(replay_corrupt)?, begin.window, g)?
                    || t.tx != b.tx
                    || t.digest != b.digest
                    || t.first != first
                    || t.last.checked_add(1) != Some(location.ordinal)
                    || t.position != self.frontier.checked_add(1).ok_or_else(replay_exhausted)?
                    || t.last.checked_sub(first).and_then(|n| n.checked_add(1))
                        != Some(u64::from(t.count))
                    || terminal_index <= first_index + 1
                {
                    return Err(replay_corrupt());
                }
                let decoded = samueldb_storage_api::decode_d1c_write_request(
                    request.ok_or_else(replay_corrupt)?,
                    descriptors,
                    g,
                    cancel,
                )?;
                if decoded.store() != self.store
                    || decoded.tenant() != b.key.tenant
                    || decoded.epoch() != self.epoch
                    || decoded.digest(g, cancel)? != b.digest
                {
                    return Err(replay_corrupt());
                }
                let mut expected = decoded.mutations();
                for record in &records[first_index + 1..terminal_index] {
                    let Record::Mutation(m) = record.record() else {
                        return Err(replay_corrupt());
                    };
                    let r = expected.next(g, cancel)?.ok_or_else(replay_corrupt)?;
                    let (kind, value_kind, value) = match r.effect {
                        samueldb_storage_api::D1cRowEffect::Put(v) => (1, 1, v),
                        samueldb_storage_api::D1cRowEffect::Delete => (2, 0, &[][..]),
                    };
                    g.consume_work(
                        u64::try_from(r.key.len())
                            .map_err(|_| replay_exhausted())?
                            .checked_add(
                                u64::try_from(value.len()).map_err(|_| replay_exhausted())?,
                            )
                            .ok_or_else(replay_exhausted)?,
                    )?;
                    if m.tx != b.tx
                        || m.object != r.object_id
                        || m.key != r.key
                        || m.old_position != r.old_position
                        || m.kind != kind
                        || m.value_kind != value_kind
                        || m.value != value
                        || m.old_position.is_some_and(|p| p > self.frontier)
                    {
                        return Err(replay_corrupt());
                    }
                }
                expected.finish()?;
                TerminalCandidate::Committed {
                    position: t.position,
                    location,
                }
            }
            Record::Abort(t) => {
                crate::rollback::validate_abort_reason(t.reason)?;
                if t.tx != b.tx
                    || t.digest != b.digest
                    || !b.matches_key(t.key, t.window, g)?
                    || request.is_some()
                {
                    return Err(replay_corrupt());
                }
                match (t.begin, start.record()) {
                    (None, Record::Abort(_)) if first_index == terminal_index => {}
                    (Some(ordinal), Record::Begin(begin))
                        if ordinal == first && terminal_index > first_index =>
                    {
                        if begin.tx != b.tx
                            || begin.digest != b.digest
                            || begin.snapshot != self.frontier
                            || begin.catalog_epoch != self.epoch
                            || begin.policy_epoch != 0
                            || !b.matches_key(
                                begin.key.ok_or_else(replay_corrupt)?,
                                begin.window,
                                g,
                            )?
                        {
                            return Err(replay_corrupt());
                        }
                        for rec in &records[first_index + 1..terminal_index] {
                            match rec.record() {
                                Record::Mutation(m)
                                    if m.tx == b.tx && u128::from_be_bytes(m.object) >= 2 => {}
                                _ => return Err(replay_corrupt()),
                            }
                        }
                    }
                    _ => return Err(replay_corrupt()),
                }
                TerminalCandidate::Aborted {
                    reason: t.reason,
                    location,
                }
            }
            _ => return Err(replay_corrupt()),
        };
        let len = u64::try_from(b.key.key.len()).map_err(|_| replay_exhausted())?;
        g.check_input_bytes(len)?;
        let mut key = g.try_retained_vector(len)?;
        for &v in b.key.key {
            if let Err(e) = g.consume_work(1) {
                key.release_checked()?;
                return Err(e);
            }
            if let Err(e) = key.try_push(v) {
                key.release_checked()?;
                return Err(e);
            }
        }
        Ok(RowOutcomeEntry {
            tenant: b.key.tenant,
            client: b.key.client,
            key,
            tx: b.tx,
            digest: b.digest,
            terminal: output,
        })
    }
    fn install(&mut self, entry: RowOutcomeEntry<'a>) -> Result<()> {
        let terminal = entry.terminal;
        if let Err(entry) = self.entries.try_push_owned(entry) {
            self.uncertain = Some(entry);
            self.retain_unresolved();
            return Err(replay_corrupt());
        }
        if let TerminalCandidate::Committed { position, .. } = terminal {
            self.frontier = position;
        }
        self.coverage = Some(terminal.location());
        Ok(())
    }
    /// Historical candidate only. No qualified physical owner or typed Model
    /// root is implied by these bytes. On inconsistency fence the candidate.
    #[allow(clippy::too_many_arguments)]
    pub fn observe_scanned_terminal(
        &mut self,
        b: RowReplayBinding<'_>,
        scan: &samueldb_wal::SegmentScan<'_, 'a>,
        first: u64,
        terminal_index: usize,
        request: Option<&[u8]>,
        descriptors: &[samueldb_storage_api::D1cObjectDescriptor<'_>],
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<()> {
        self.check_grant(g)?;
        match self.checked_entry(
            b,
            scan,
            first,
            terminal_index,
            request,
            descriptors,
            g,
            cancel,
        ) {
            Ok(entry) => self.install(entry),
            Err(e) => {
                self.blocked = true;
                Err(e)
            }
        }
    }
    /// Live selected row terminal preflight; no authority from candidate
    /// bytes. Physical observation must match the exact current original.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_scanned_terminal(
        &mut self,
        b: RowReplayBinding<'_>,
        scan: &samueldb_wal::SegmentScan<'_, 'a>,
        first: u64,
        request: Option<&[u8]>,
        descriptors: &[samueldb_storage_api::D1cObjectDescriptor<'_>],
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<PreparedRowTerminal<'_, 'a>> {
        if scan.sealed() || scan.has_open_batch() {
            return Err(replay_corrupt());
        }
        let index = scan
            .records()
            .len()
            .checked_sub(1)
            .ok_or_else(replay_corrupt)?;
        let entry = self.checked_entry(b, scan, first, index, request, descriptors, g, cancel)?;
        Ok(PreparedRowTerminal {
            state: self,
            entry: Some(entry),
            first,
            scan_digest: scan.observed_digest(),
        })
    }
    pub(crate) fn retain_unresolved(&mut self) {
        self.blocked = true;
        self.entries.retain_unresolved();
        for e in self.entries.as_mut_slice() {
            e.key.retain_unresolved();
        }
        if let Some(e) = self.uncertain.as_mut() {
            e.key.retain_unresolved();
        }
    }
    pub fn release_checked(mut self) -> Result<()> {
        if self.uncertain.is_some() {
            self.retain_unresolved();
            return Err(samueldb_error::G1vError::unavailable_fence(
                samueldb_error::OperationPhase::Cleanup,
            ));
        }
        let mut result = Ok(());
        while !self.entries.as_slice().is_empty() {
            let e = self
                .entries
                .swap_remove_owned(self.len() - 1)
                .ok_or_else(replay_corrupt)?;
            result = result.and(e.key.release_checked());
        }
        result.and(self.entries.release_checked())
    }
}
/// Prepaid row-only terminal candidate. Drop is conservative; use explicit
/// discard before physical submission. Exact barrier is still awaiting typed
/// Model installation and cannot be converted to public durable receipt.
pub struct PreparedRowTerminal<'s, 'a> {
    state: &'s mut RowOutcomeLedger<'a>,
    entry: Option<RowOutcomeEntry<'a>>,
    first: u64,
    scan_digest: [u8; 32],
}
impl<'a> PreparedRowTerminal<'_, 'a> {
    pub fn discard_before_submission(mut self) -> Result<()> {
        self.entry
            .take()
            .ok_or_else(replay_corrupt)?
            .key
            .release_checked()
    }
    pub fn reconcile(
        mut self,
        stage: &samueldb_wal::WalStage<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<TerminalCandidateProgress> {
        use samueldb_storage_api::PhysicalProgress;
        use samueldb_wal::TerminalIdentity;
        let entry = self.entry.take().ok_or_else(replay_corrupt)?;
        let loc = entry.terminal.location();
        let identity = match entry.terminal {
            TerminalCandidate::Committed { position, .. } => TerminalIdentity::Commit {
                tx: entry.tx,
                position,
                digest: entry.digest,
            },
            TerminalCandidate::Aborted { reason, .. } => TerminalIdentity::Abort {
                tx: entry.tx,
                window: 1,
                digest: entry.digest,
                reason,
            },
        };
        let binding = stage.binding();
        let check = (|| {
            self.state.check_grant(g)?;
            binding.validate_current(g)?;
            let original = binding.attempt().original().ok_or_else(replay_denied)?;
            g.consume_work(
                u64::try_from(entry.key.as_slice().len()).map_err(|_| replay_exhausted())?,
            )?;
            if original.store_id().bytes() != self.state.store
                || original.scope().tenant() != entry.tenant
                || original.scope().client() != entry.client
                || original.window() != 1
                || original.kind() != "d1c.write"
                || original.key() != entry.key.as_slice()
                || original.digest() != entry.digest
                || stage.writer() != loc.writer
                || stage.locator().object != loc.object
                || stage.locator().ordinal != loc.ordinal
                || stage.first_ordinal() != self.first
                || stage.candidate_digest() != Some(self.scan_digest)
                || stage.terminal_identity() != Some(identity)
            {
                return Err(replay_denied());
            }
            Ok(())
        })();
        if check.is_ok() && matches!(stage.progress(), PhysicalProgress::NoSubmission) {
            entry.key.release_checked()?;
            return Ok(TerminalCandidateProgress::NoSubmission);
        }
        if check.is_ok()
            && stage.written_prefix_verified()
            && matches!(stage.progress(), PhysicalProgress::ExactFileBarrier { .. })
        {
            self.state.install(entry)?;
            return Ok(TerminalCandidateProgress::ExactBarrierAwaitingApply);
        }
        self.state.uncertain = Some(entry);
        self.state.retain_unresolved();
        check.map(|_| TerminalCandidateProgress::Uncertain)
    }
}
impl Drop for PreparedRowTerminal<'_, '_> {
    fn drop(&mut self) {
        if let Some(entry) = self.entry.take() {
            self.state.uncertain = Some(entry);
            self.state.retain_unresolved();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicBool;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_storage_api::{encode_f1_header, F1Header, FileKind};
    use samueldb_wal::{
        encode_record, encode_reservation, scan_segment, OperationKey, Reservation, WalContext,
    };
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 1_000_000)
            .with(Dimension::InputBytes, 1_000_000)
            .with(Dimension::OutputBytes, 1_000_000)
    }
    #[test]
    fn replay_second_allocation_refusal_releases_first_reservation() {
        let bytes = core::mem::size_of::<ReplayEntry<'_>>() as u64;
        let q = budget()
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, bytes);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        assert!(ReplayState::from_seed([1; 16], 0, 0, 1, None, 1, &mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    fn loc(ord: u64) -> ReservationLocation {
        ReservationLocation {
            writer: [7; 16],
            object: 1,
            ordinal: ord,
        }
    }
    fn key(bytes: &[u8]) -> ReplayKey<'_> {
        ReplayKey {
            store: [1; 16],
            tenant: [2; 16],
            client: [3; 16],
            window: 1,
            kind: "d1c.create",
            key: bytes,
        }
    }
    fn binding(bytes: &[u8], n: u128) -> ReplayBinding<'_> {
        ReplayBinding {
            key: key(bytes),
            tx: n.to_be_bytes(),
            object: n.to_be_bytes(),
            digest: [4; 32],
        }
    }
    #[test]
    fn actual_wal_reserve_and_abort_candidate_no_issuance() {
        let l = ResourceLedger::new(budget());
        let prior = l.snapshot().unwrap().held();
        let mut g = l.admit(Estimate::known(budget())).unwrap();
        let c = AtomicBool::new(false);
        let b = binding(b"exact", 2);
        let r = Reservation {
            store: b.key.store,
            tx: b.tx,
            object: b.object,
            window: b.key.window,
            key: OperationKey {
                tenant: b.key.tenant,
                client: b.key.client,
                kind: b.key.kind,
                key: b.key.key,
            },
            digest: b.digest,
        };
        let header = encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: [7; 16],
                object: 1,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let reserve = encode_reservation(&r, 0, &mut g, &c).unwrap();
        // Reuse the exact canonical operation-key LP extents from the actual reserve.
        // This small test fixture assembles the independently checked abort payload.
        let raw = reserve.as_slice();
        let payload = &raw[16..raw.len() - 4];
        let mut abort_payload = Vec::new();
        abort_payload.extend_from_slice(&payload[16..32]);
        abort_payload.extend_from_slice(&payload[56..72]);
        abort_payload.extend_from_slice(&payload[48..56]);
        abort_payload.extend_from_slice(&payload[72..]);
        abort_payload.extend_from_slice(&[4, 0, 0]);
        let abort = encode_record(0x15, 1, &abort_payload, &mut g, &c).unwrap();
        let bytes = [header.as_slice(), reserve.as_slice(), abort.as_slice()].concat();
        let scan = scan_segment(
            &bytes,
            WalContext {
                store: [1; 16],
                writer: [7; 16],
                object: 1,
                preceding_sealed_digest: [0; 32],
                previous_commit: 0,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let mut state = ReplayState::from_seed([1; 16], 0, 0, 1, None, 4, &mut g).unwrap();
        state.finish_seed().unwrap();
        assert_eq!(
            state.plan_next(b.key, &mut g).unwrap().bytes(),
            2u128.to_be_bytes()
        );
        state.observe_scanned_record(&scan, 0, &mut g, &c).unwrap();
        assert_eq!(
            (state.high_water(), state.frontier(), state.catalog_epoch()),
            (2, 0, 0)
        );
        assert!(matches!(
            state.inspect_candidate(b.key, None, &mut g).unwrap(),
            ReplayLookup::ReserveOnly
        ));
        assert!(state.plan_next(b.key, &mut g).is_err());
        state.observe_scanned_record(&scan, 1, &mut g, &c).unwrap();
        assert!(matches!(
            state.inspect_candidate(b.key, None, &mut g).unwrap(),
            ReplayLookup::KnownDecision(TerminalCandidate::Aborted { reason: 4, .. })
        ));
        assert!(matches!(
            state
                .inspect_candidate(b.key, Some([5; 32]), &mut g)
                .unwrap(),
            ReplayLookup::Conflict
        ));
        assert_eq!(
            (state.high_water(), state.frontier(), state.catalog_epoch()),
            (2, 0, 0)
        );
        assert_eq!(
            state.plan_next(key(b"new"), &mut g).unwrap().bytes(),
            3u128.to_be_bytes()
        );
        let candidate = crate::RecoveredStateCandidate::from_replay(state).unwrap();
        candidate.into_replay().release_checked().unwrap();

        // Two independently valid scans with same physical labels but different
        // terminal bytes cannot be spliced into one replay candidate.
        let len = abort_payload.len();
        abort_payload[len - 3] = 5;
        let other_abort = encode_record(0x15, 1, &abort_payload, &mut g, &c).unwrap();
        let other_bytes = [
            header.as_slice(),
            reserve.as_slice(),
            other_abort.as_slice(),
        ]
        .concat();
        let other = scan_segment(&other_bytes, scan.context(), &mut g, &c).unwrap();
        let mut state = ReplayState::from_seed([1; 16], 0, 0, 1, None, 4, &mut g).unwrap();
        state.finish_seed().unwrap();
        let foreign_ledger = ResourceLedger::new(budget());
        let mut foreign = foreign_ledger.admit(Estimate::known(budget())).unwrap();
        let foreign_scan = scan_segment(&bytes, scan.context(), &mut foreign, &c).unwrap();
        assert!(state
            .observe_scanned_record(&foreign_scan, 0, &mut g, &c)
            .is_err());
        assert!(!state.is_blocked());
        foreign_scan.release_checked().unwrap();
        foreign.release_checked().unwrap();
        c.store(true, core::sync::atomic::Ordering::Release);
        assert!(state.observe_scanned_record(&scan, 0, &mut g, &c).is_err());
        assert!(!state.is_blocked() && state.high_water() == 1);
        c.store(false, core::sync::atomic::Ordering::Release);
        state.observe_scanned_record(&scan, 0, &mut g, &c).unwrap();
        assert!(state.observe_scanned_record(&other, 1, &mut g, &c).is_err());
        assert!(state.is_blocked() && state.high_water() == 2 && state.frontier() == 0);
        state.release_checked().unwrap();
        other.release_checked().unwrap();
        other_abort.release_checked().unwrap();
        scan.release_checked().unwrap();
        reserve.release_checked().unwrap();
        abort.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), prior);
    }
    #[test]
    fn replay_candidate_requires_exact_batch_cut_and_monotone_burn() {
        let l = ResourceLedger::new(budget());
        let mut g = l.admit(Estimate::known(budget())).unwrap();
        let mut state = ReplayState::from_seed([1; 16], 0, 0, 1, None, 4, &mut g).unwrap();
        state.finish_seed().unwrap();
        let b = binding(b"create", 2);
        state
            .observe_record(loc(0), ReplayEvent::Reserve(b), &mut g)
            .unwrap();
        state
            .observe_record(
                loc(1),
                ReplayEvent::Begin {
                    binding: b,
                    frontier: 0,
                    catalog_epoch: 0,
                },
                &mut g,
            )
            .unwrap();
        state
            .observe_record(loc(2), ReplayEvent::Mutation { tx: b.tx }, &mut g)
            .unwrap();
        state
            .observe_record(
                loc(3),
                ReplayEvent::Commit {
                    tx: b.tx,
                    digest: b.digest,
                    position: 1,
                    first: 1,
                    last: 2,
                    count: 2,
                },
                &mut g,
            )
            .unwrap();
        assert_eq!(
            (state.high_water(), state.frontier(), state.catalog_epoch()),
            (2, 1, 1)
        );
        let second = binding(b"second", 3);
        state
            .observe_record(loc(4), ReplayEvent::Reserve(second), &mut g)
            .unwrap();
        assert_eq!(
            (state.high_water(), state.frontier(), state.catalog_epoch()),
            (3, 1, 1)
        );
        assert!(state
            .observe_record(loc(5), ReplayEvent::Reserve(second), &mut g)
            .is_err());
        assert!(state.is_blocked() && !state.complete_candidate());
        assert!(state.plan_next(key(b"fresh"), &mut g).is_err());
        state.release_checked().unwrap();
    }
    #[test]
    fn checkpoint_seed_exact_contiguous_and_retired_scope() {
        let l = ResourceLedger::new(budget());
        let mut g = l.admit(Estimate::known(budget())).unwrap();
        let mut state = ReplayState::from_seed([1; 16], 1, 1, 3, Some(loc(9)), 4, &mut g).unwrap();
        let a = binding(b"a", 2);
        let b = binding(b"b", 3);
        assert!(state.seed_allocation(b, loc(1), &mut g).is_err());
        state.seed_allocation(a, loc(1), &mut g).unwrap();
        assert!(state.finish_seed().is_err());
        state.seed_allocation(b, loc(3), &mut g).unwrap();
        state
            .seed_outcome(
                a,
                TerminalCandidate::Committed {
                    position: 1,
                    location: loc(2),
                },
                &mut g,
            )
            .unwrap();
        state
            .seed_outcome(
                b,
                TerminalCandidate::Aborted {
                    reason: 1,
                    location: loc(4),
                },
                &mut g,
            )
            .unwrap();
        state
            .seed_fence(
                WindowFence {
                    tenant: [2; 16],
                    client: [3; 16],
                    kind: "d1c.create",
                    retired_through: 1,
                },
                &mut g,
            )
            .unwrap();
        state.finish_seed().unwrap();
        assert!(matches!(
            state.inspect_candidate(a.key, None, &mut g).unwrap(),
            ReplayLookup::Retired
        ));
        assert!(state.plan_next(key(b"fresh"), &mut g).is_err());
        state.advance_segment(loc(9), [8; 16], 2).unwrap();
        let wrong = ReservationLocation {
            writer: [7; 16],
            object: 2,
            ordinal: 0,
        };
        assert!(state
            .observe_record(wrong, ReplayEvent::End, &mut g)
            .is_err());
        assert!(state.is_blocked());
        state.release_checked().unwrap();
    }

    #[test]
    fn preallocated_reservation_refuses_capacity_and_does_not_burn_before_stage() {
        let l = ResourceLedger::new(budget());
        let mut g = l.admit(Estimate::known(budget())).unwrap();
        let b = binding(b"ready", 2);
        let mut empty = ReplayState::from_seed([1; 16], 0, 0, 1, None, 0, &mut g).unwrap();
        empty.finish_seed().unwrap();
        assert!(empty
            .prepare_reservation_candidate(b, loc(0), &mut g)
            .is_err());
        assert_eq!(empty.high_water(), 1);
        empty.release_checked().unwrap();
        let mut s = ReplayState::from_seed([1; 16], 0, 0, 1, None, 1, &mut g).unwrap();
        s.finish_seed().unwrap();
        assert!(s
            .prepare_reservation_candidate(binding(b"wrong", 3), loc(0), &mut g)
            .is_err());
        assert!(s.prepare_reservation_candidate(b, loc(1), &mut g).is_err());
        let plan = s.prepare_reservation_candidate(b, loc(0), &mut g).unwrap();
        assert_eq!(plan.location(), loc(0));
        assert_eq!(plan.binding().key.key, b"ready");
        plan.discard_before_submission().unwrap();
        assert_eq!(s.high_water(), 1);
        assert!(s.plan_next(b.key, &mut g).is_ok());
        s.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn actual_wal_batch_commit_only_candidate_cut() {
        use samueldb_storage_api::{structural_digest, DigestPurpose};
        let l = ResourceLedger::new(budget());
        let mut g = l.admit(Estimate::known(budget())).unwrap();
        let c = AtomicBool::new(false);
        let mut b = binding(b"commit", 2);
        b.key.tenant = b.key.store;
        let descriptor = samueldb_storage_api::encode_d1c_descriptor(
            1,
            "items",
            samueldb_storage_api::D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 4,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let request = samueldb_storage_api::encode_d1c_create_request(
            b.key.store,
            b.key.tenant,
            0,
            b.object,
            descriptor.as_slice(),
            &mut g,
            &c,
        )
        .unwrap();
        b.digest = samueldb_wal::request_digest(request.as_slice(), &mut g, &c).unwrap();
        request.release_checked().unwrap();
        let r = Reservation {
            store: b.key.store,
            tx: b.tx,
            object: b.object,
            window: b.key.window,
            key: OperationKey {
                tenant: b.key.tenant,
                client: b.key.client,
                kind: b.key.kind,
                key: b.key.key,
            },
            digest: b.digest,
        };
        let header = encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: [7; 16],
                object: 1,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let reserve = encode_reservation(&r, 0, &mut g, &c).unwrap();
        let payload = &reserve.as_slice()[16..reserve.as_slice().len() - 4];
        let op_key = &payload[56..payload.len() - 32];
        let mut begin_payload = Vec::new();
        begin_payload.extend_from_slice(&b.tx);
        for n in [0u64, 0, 0, 1] {
            begin_payload.extend_from_slice(&n.to_le_bytes());
        }
        begin_payload.extend_from_slice(&b.digest);
        begin_payload.push(1);
        begin_payload.extend_from_slice(op_key);
        let begin = encode_record(0x10, 1, &begin_payload, &mut g, &c).unwrap();
        let cv1 = descriptor.as_slice();
        let mut m = Vec::new();
        m.extend_from_slice(&b.tx);
        m.extend_from_slice(&1u128.to_be_bytes());
        m.push(1);
        let mut allocated_key = vec![7, 16];
        allocated_key.extend_from_slice(&b.object);
        m.extend_from_slice(&(allocated_key.len() as u32).to_le_bytes());
        m.extend_from_slice(&allocated_key);
        m.extend_from_slice(&[0, 1]);
        m.extend_from_slice(&(cv1.len() as u32).to_le_bytes());
        m.extend_from_slice(cv1);
        let mutation = encode_record(0x11, 2, &m, &mut g, &c).unwrap();
        let header_digest =
            structural_digest(DigestPurpose::Raw, 64, &[&header], &mut g, &c).unwrap();
        let mut preimage = header_digest.to_vec();
        for frame in [begin.as_slice(), mutation.as_slice()] {
            preimage.extend_from_slice(&frame[..2]);
            preimage.extend_from_slice(&frame[8..16]);
            preimage.extend_from_slice(&frame[4..8]);
            preimage.extend_from_slice(&frame[16..frame.len() - 4]);
        }
        let digest = structural_digest(
            DigestPurpose::WalBatch,
            preimage.len() as u64,
            &[&preimage],
            &mut g,
            &c,
        )
        .unwrap();
        let mut cp = b.tx.to_vec();
        for n in [1u64, 1, 2] {
            cp.extend_from_slice(&n.to_le_bytes());
        }
        cp.extend_from_slice(&2u32.to_le_bytes());
        cp.extend_from_slice(&b.digest);
        cp.extend_from_slice(&digest);
        let commit = encode_record(0x13, 3, &cp, &mut g, &c).unwrap();
        let bytes = [
            header.as_slice(),
            reserve.as_slice(),
            begin.as_slice(),
            mutation.as_slice(),
            commit.as_slice(),
        ]
        .concat();
        let scan = scan_segment(
            &bytes,
            WalContext {
                store: [1; 16],
                writer: [7; 16],
                object: 1,
                preceding_sealed_digest: [0; 32],
                previous_commit: 0,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let mut state = ReplayState::from_seed([1; 16], 0, 0, 1, None, 2, &mut g).unwrap();
        state.finish_seed().unwrap();
        state.observe_scanned_record(&scan, 0, &mut g, &c).unwrap();
        // Same original key/TxID/request digest retained, but a fully valid
        // different descriptor and recomputed CRC/batch digest. Structural WAL
        // authentication alone cannot authenticate the original logical request.
        let alternate = samueldb_storage_api::encode_d1c_descriptor(
            1,
            "other",
            samueldb_storage_api::D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 4,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let alt_mutation = samueldb_wal::encode_mutation(
            &samueldb_wal::Mutation {
                tx: b.tx,
                object: 1u128.to_be_bytes(),
                kind: 1,
                key: &allocated_key,
                old_position: None,
                value_kind: 1,
                value: alternate.as_slice(),
            },
            2,
            &mut g,
            &c,
        )
        .unwrap();
        let alt_digest = samueldb_wal::batch_digest(
            &header,
            &[begin.as_slice(), alt_mutation.as_slice()],
            1,
            &mut g,
            &c,
        )
        .unwrap();
        let alt_commit = samueldb_wal::encode_commit(
            &samueldb_wal::Commit {
                tx: b.tx,
                position: 1,
                first: 1,
                last: 2,
                count: 2,
                digest: b.digest,
                batch_digest: alt_digest,
            },
            3,
            &mut g,
            &c,
        )
        .unwrap();
        let alt_bytes = [
            header.as_slice(),
            reserve.as_slice(),
            begin.as_slice(),
            alt_mutation.as_slice(),
            alt_commit.as_slice(),
        ]
        .concat();
        let alternate_scan = scan_segment(&alt_bytes, scan.context(), &mut g, &c).unwrap();
        assert!(state
            .prepare_terminal_candidate(
                b,
                &alternate_scan,
                1,
                Some(alternate.as_slice()),
                &mut g,
                &c
            )
            .is_err());
        let mut malformed = ReplayState::from_seed(b.key.store, 0, 0, 1, None, 2, &mut g).unwrap();
        malformed.finish_seed().unwrap();
        for i in 0..3 {
            malformed
                .observe_scanned_create_record(&alternate_scan, i, &mut g, &c)
                .unwrap();
        }
        assert!(malformed
            .observe_scanned_create_record(&alternate_scan, 3, &mut g, &c)
            .is_err());
        assert_eq!(
            (
                malformed.high_water(),
                malformed.frontier(),
                malformed.catalog_epoch()
            ),
            (2, 0, 0)
        );
        assert!(malformed.is_blocked());
        malformed.release_checked().unwrap();
        alternate_scan.release_checked().unwrap();
        alternate.release_checked().unwrap();
        alt_mutation.release_checked().unwrap();
        alt_commit.release_checked().unwrap();
        assert!(state
            .prepare_terminal_candidate(b, &scan, 1, Some(b"changed"), &mut g, &c)
            .is_err());
        assert!(state
            .prepare_terminal_candidate(b, &scan, 2, Some(cv1), &mut g, &c)
            .is_err());
        c.store(true, core::sync::atomic::Ordering::Release);
        assert!(state
            .prepare_terminal_candidate(b, &scan, 1, Some(cv1), &mut g, &c)
            .is_err());
        c.store(false, core::sync::atomic::Ordering::Release);
        {
            let plan = state
                .prepare_terminal_candidate(b, &scan, 1, Some(cv1), &mut g, &c)
                .unwrap();
            assert_eq!(plan.scan_digest(), scan.observed_digest());
            assert_eq!(plan.first(), loc(1));
            assert_eq!(plan.terminal_location(), loc(3));
        }
        assert_eq!(
            (state.high_water(), state.frontier(), state.catalog_epoch()),
            (2, 0, 0)
        );
        for idx in 1..scan.records().len() {
            state
                .observe_scanned_create_record(&scan, idx, &mut g, &c)
                .unwrap();
        }
        assert_eq!(
            (state.high_water(), state.frontier(), state.catalog_epoch()),
            (2, 1, 1)
        );
        assert!(matches!(
            state.inspect_candidate(b.key, None, &mut g).unwrap(),
            ReplayLookup::KnownDecision(TerminalCandidate::Committed { position: 1, .. })
        ));
        assert!(state.complete_candidate());
        state.release_checked().unwrap();
        scan.release_checked().unwrap();
        reserve.release_checked().unwrap();
        begin.release_checked().unwrap();
        mutation.release_checked().unwrap();
        commit.release_checked().unwrap();
        descriptor.release_checked().unwrap();
        g.release_checked().unwrap();
    }
    #[test]
    fn row_outcome_ledger_exact_commit_and_abort_without_allocation() {
        use samueldb_storage_api::{
            decode_d1c_descriptor, encode_cv1_u64, encode_d1c_descriptor, encode_d1c_write_request,
            D1cDescriptorShape, D1cObjectDescriptor, D1cRowEffect, D1cRowMutation,
        };
        use samueldb_wal::{Abort, Begin, Commit, Mutation};
        let q = budget().with(Dimension::NestingDepth, 8);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let cancel = AtomicBool::new(false);
        let store = [1; 16];
        let context = WalContext {
            store,
            writer: [7; 16],
            object: 1,
            preceding_sealed_digest: [0; 32],
            previous_commit: 1,
        };
        let header = encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: context.writer,
                object: context.object,
            },
            &mut g,
            &cancel,
        )
        .unwrap();
        // Inert seeded prior cut, not a recovered owner or proof of allocation.
        // Start at physical ordinal 0 with first standalone outcome-only abort.
        assert!(RowOutcomeLedger::from_candidate(store, 1, 1, 2, None, 4, &mut g).is_err()); // non-genesis requires explicit coverage.
        let desc = encode_d1c_descriptor(
            1,
            "row",
            D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 1,
            },
            &mut g,
            &cancel,
        )
        .unwrap();
        let view = decode_d1c_descriptor(desc.as_slice(), &mut g, &cancel).unwrap();
        let object = 2u128.to_be_bytes();
        let descriptors = [D1cObjectDescriptor {
            object_id: object,
            descriptor: &view,
        }];
        let key = encode_cv1_u64(9, &mut g, &cancel).unwrap();
        let val = encode_cv1_u64(11, &mut g, &cancel).unwrap();
        let req = encode_d1c_write_request(
            store,
            store,
            1,
            &[D1cRowMutation {
                object_id: object,
                key: key.as_slice(),
                old_position: None,
                effect: D1cRowEffect::Put(val.as_slice()),
            }],
            &descriptors,
            &mut g,
            &cancel,
        )
        .unwrap();
        let digest = samueldb_wal::request_digest(req.as_slice(), &mut g, &cancel).unwrap();
        let rowkey = |bytes| ReplayKey {
            store,
            tenant: store,
            client: [3; 16],
            window: 1,
            kind: "d1c.write",
            key: bytes,
        };
        let op = |bytes| OperationKey {
            tenant: store,
            client: [3; 16],
            kind: "d1c.write",
            key: bytes,
        };
        let abort0 = samueldb_wal::encode_abort(
            &Abort {
                tx: [5; 16],
                window: 1,
                key: op(b"prior"),
                digest: [7; 32],
                reason: 1,
                trace: None,
                begin: None,
            },
            0,
            &mut g,
            &cancel,
        )
        .unwrap();
        let b = samueldb_wal::encode_begin(
            &Begin {
                tx: [6; 16],
                snapshot: 1,
                catalog_epoch: 1,
                policy_epoch: 0,
                window: 1,
                digest,
                key: Some(op(b"row")),
            },
            1,
            &mut g,
            &cancel,
        )
        .unwrap();
        let m = samueldb_wal::encode_mutation(
            &Mutation {
                tx: [6; 16],
                object,
                kind: 1,
                key: key.as_slice(),
                old_position: None,
                value_kind: 1,
                value: val.as_slice(),
            },
            2,
            &mut g,
            &cancel,
        )
        .unwrap();
        let hash =
            samueldb_wal::batch_digest(&header, &[b.as_slice(), m.as_slice()], 1, &mut g, &cancel)
                .unwrap();
        let t = samueldb_wal::encode_commit(
            &Commit {
                tx: [6; 16],
                position: 2,
                first: 1,
                last: 2,
                count: 2,
                digest,
                batch_digest: hash,
            },
            3,
            &mut g,
            &cancel,
        )
        .unwrap();
        let abort1 = samueldb_wal::encode_abort(
            &Abort {
                tx: [8; 16],
                window: 1,
                key: op(b"abort"),
                digest: [8; 32],
                reason: 4,
                trace: None,
                begin: None,
            },
            4,
            &mut g,
            &cancel,
        )
        .unwrap();
        let b2 = samueldb_wal::encode_begin(
            &Begin {
                tx: [9; 16],
                snapshot: 2,
                catalog_epoch: 1,
                policy_epoch: 0,
                window: 1,
                digest: [9; 32],
                key: Some(op(b"linked")),
            },
            5,
            &mut g,
            &cancel,
        )
        .unwrap();
        let abort2 = samueldb_wal::encode_abort(
            &Abort {
                tx: [9; 16],
                window: 1,
                key: op(b"linked"),
                digest: [9; 32],
                reason: 2,
                trace: None,
                begin: Some(5),
            },
            6,
            &mut g,
            &cancel,
        )
        .unwrap();
        let bytes = [
            header.as_slice(),
            abort0.as_slice(),
            b.as_slice(),
            m.as_slice(),
            t.as_slice(),
            abort1.as_slice(),
            b2.as_slice(),
            abort2.as_slice(),
        ]
        .concat();
        let scan = scan_segment(&bytes, context, &mut g, &cancel).unwrap();
        // Seeded coverage at ordinal0, with independent typed candidate F1/E1/H2.
        let mut ledger =
            RowOutcomeLedger::from_candidate(store, 1, 1, 2, Some(loc(0)), 4, &mut g).unwrap();
        let original = RowReplayBinding {
            key: rowkey(b"row"),
            tx: [6; 16],
            digest,
        };
        ledger
            .observe_scanned_terminal(
                original,
                &scan,
                1,
                3,
                Some(req.as_slice()),
                &descriptors,
                &mut g,
                &cancel,
            )
            .unwrap();
        assert_eq!(ledger.coordinates(), (2, 1, 2));
        assert!(matches!(
            ledger
                .inspect_candidate(original.key, Some(digest), &mut g)
                .unwrap(),
            ReplayLookup::KnownDecision(TerminalCandidate::Committed { position: 2, .. })
        ));
        assert!(matches!(
            ledger
                .inspect_candidate(original.key, Some([0; 32]), &mut g)
                .unwrap(),
            ReplayLookup::Conflict
        ));
        let a = RowReplayBinding {
            key: rowkey(b"abort"),
            tx: [8; 16],
            digest: [8; 32],
        };
        ledger
            .observe_scanned_terminal(a, &scan, 4, 4, None, &[], &mut g, &cancel)
            .unwrap();
        let a2 = RowReplayBinding {
            key: rowkey(b"linked"),
            tx: [9; 16],
            digest: [9; 32],
        };
        ledger
            .observe_scanned_terminal(a2, &scan, 5, 6, None, &[], &mut g, &cancel)
            .unwrap();
        assert_eq!(ledger.coordinates(), (2, 1, 2));
        assert_eq!(ledger.len(), 3);
        assert!(matches!(
            ledger
                .inspect_candidate(a2.key, Some(a2.digest), &mut g)
                .unwrap(),
            ReplayLookup::KnownDecision(TerminalCandidate::Aborted { reason: 2, .. })
        ));
        let mut denied =
            RowOutcomeLedger::from_candidate(store, 1, 1, 2, Some(loc(0)), 1, &mut g).unwrap();
        assert!(denied
            .observe_scanned_terminal(
                RowReplayBinding {
                    digest: [0; 32],
                    ..original
                },
                &scan,
                1,
                3,
                Some(req.as_slice()),
                &descriptors,
                &mut g,
                &cancel
            )
            .is_err());
        assert_eq!(denied.coordinates(), (1, 1, 2));
        assert!(denied.is_blocked());
        denied.release_checked().unwrap();
        ledger.release_checked().unwrap();
        scan.release_checked().unwrap();
        for x in [desc, key, val, req, abort0, b, m, t, abort1, b2, abort2] {
            x.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
