//! Replay complete independently scoped mode3 checkpoint plus exact retained
//! WAL chain. All logical reserve/terminal transitions delegated to Transaction;
//! no provider calls, physical repair, root installation, or durable receipt.
use crate::validation::{corrupt, denied, exhausted, unavailable};
use crate::{
    AuthorityDisposition, AuthorityObservation, PhysicalCoordinate, RecoveryCut, RecoveryState,
    RecoveryStatus, TerminalInventory,
};
use samueldb_checkpoint::{
    PreparedCheckpoint, PublicationDisposition, PublicationObservation, Terminal,
};
use samueldb_core::RequestGrant;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_storage_api::{
    structural_digest, BarrierFact, DigestPurpose, MediaTuple, ObjectExtent, Reachability,
};
use samueldb_transaction::{ReplayKey, ReplayState, ReservationLocation, TerminalCandidate};
use samueldb_wal::{parse_reservation_body, Record, SegmentScan};
use std::sync::atomic::{AtomicBool, Ordering};

/// Independent synthetic provider observations over the original scan bytes.
/// Physical extent uses independently named physical object, never a generated
/// ID from WAL file number. These fixture observations do not prove live media.
pub struct ObservedSegment<'s, 'b, 'a> {
    pub scan: &'s SegmentScan<'b, 'a>,
    pub physical_extent: ObjectExtent,
    pub sequence: u64,
    pub original_bytes_digest: [u8; 32],
    pub barrier: Option<BarrierFact>,
    pub reachability: Option<Reachability>,
}
pub struct RecoveryInput<'s, 'b, 'a> {
    pub checkpoint: &'s PreparedCheckpoint<'b, 'a>,
    pub selected_authority: AuthorityObservation,
    pub expected_manifest_digest: [u8; 32],
    pub publication: PublicationObservation,
    pub current_publication: PublicationObservation,
    pub expected_media: MediaTuple,
    pub required_cut: RecoveryCut,
    pub segments: &'s [ObservedSegment<'s, 'b, 'a>],
    pub reservation_capacity: u64,
}
fn location(x: PhysicalCoordinate) -> ReservationLocation {
    ReservationLocation {
        writer: x.writer,
        object: x.object,
        ordinal: x.ordinal,
    }
}
fn checkpoint_coord(x: samueldb_checkpoint::WalCoordinate) -> PhysicalCoordinate {
    PhysicalCoordinate {
        writer: x.pair.writer,
        object: x.pair.object,
        ordinal: x.ordinal,
    }
}
fn n(v: usize) -> Result<u64> {
    u64::try_from(v).map_err(|_| exhausted())
}
fn step(g: &mut RequestGrant<'_>, cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Admission,
        ));
    }
    g.consume_work(1)
}
fn exact_segment_evidence(
    observed: &ObservedSegment<'_, '_, '_>,
    media: MediaTuple,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<bool> {
    let scan = observed.scan;
    if !media.valid()
        || scan.context().store != media.store
        || observed.sequence == 0
        || observed.physical_extent.offset() != 0
        || observed.physical_extent.end() != n(scan.bytes().len())?
    {
        return Err(denied());
    }
    let Some(barrier) = observed.barrier else {
        return Ok(false);
    };
    let Some(reachability) = observed.reachability else {
        return Ok(false);
    };
    barrier.check(media, observed.physical_extent, observed.sequence)?;
    reachability.check(media, observed.physical_extent.object(), observed.sequence)?;
    let digest = structural_digest(
        DigestPurpose::Raw,
        n(scan.bytes().len())?,
        &[scan.bytes()],
        g,
        cancel,
    )?;
    if digest != observed.original_bytes_digest {
        return Err(corrupt());
    }
    Ok(true)
}
fn seed<'a>(
    checkpoint: &PreparedCheckpoint<'_, 'a>,
    required_cut: RecoveryCut,
    reservation_capacity: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<(ReplayState<'a>, RecoveryCut)> {
    let manifest = checkpoint.manifest();
    let outcome = checkpoint.outcome();
    let physical = outcome
        .map(|o| checkpoint_coord(o.coverage()))
        .map(PhysicalCoordinate::checked)
        .transpose()?;
    let base = RecoveryCut {
        frontier: manifest.position(),
        catalog_epoch: manifest.catalog_epoch(),
        high_water: outcome.map_or(1, |o| o.highwater()),
        physical,
    };
    if !base.structurally_valid()
        || !required_cut.structurally_valid()
        || required_cut.frontier < base.frontier
        || required_cut.catalog_epoch < base.catalog_epoch
        || required_cut.high_water < base.high_water
    {
        return Err(corrupt());
    }
    if outcome.is_none()
        && (manifest.position() != 0
            || manifest.catalog_epoch() != 0
            || manifest.outcome_ref().is_some())
    {
        return Err(corrupt());
    }
    if let Some(o) = outcome {
        if o.store() != manifest.store()
            || o.position() != base.frontier
            || manifest.outcome_ref().is_none()
        {
            return Err(corrupt());
        }
        // Original retired-window proof chain remains outside this scoped cell.
        if !o.fences().is_empty() {
            return Err(unavailable());
        }
    }
    let mut state = ReplayState::from_seed(
        manifest.store(),
        base.frontier,
        base.catalog_epoch,
        base.high_water,
        physical.map(location),
        reservation_capacity,
        g,
    )?;
    let loaded = (|| {
        if let Some(o) = outcome {
            for a in o.allocations() {
                step(g, cancel)?;
                let r = parse_reservation_body(a.body, g, cancel)?;
                if r.store != manifest.store() || u128::from_be_bytes(r.object) != a.object {
                    return Err(corrupt());
                }
                state.seed_allocation(
                    crate::redo::reservation(r),
                    location(checkpoint_coord(a.origin).checked()?),
                    g,
                )?;
            }
            for entry in o.outcomes() {
                step(g, cancel)?;
                let (kind, key) = entry.operation(g, cancel)?;
                let k = ReplayKey {
                    store: manifest.store(),
                    tenant: entry.tenant,
                    client: entry.client,
                    window: entry.epoch,
                    kind,
                    key,
                };
                let binding =
                    crate::redo::match_checkpoint_binding(&state, k, entry.tx, entry.digest, g)?;
                let origin = location(checkpoint_coord(entry.origin).checked()?);
                let terminal = match entry.disposition {
                    Terminal::Committed(position) => TerminalCandidate::Committed {
                        position,
                        location: origin,
                    },
                    Terminal::Aborted(reason) => TerminalCandidate::Aborted {
                        reason,
                        location: origin,
                    },
                };
                state.seed_outcome(binding, terminal, g)?;
            }
        }
        state.finish_seed()
    })();
    if let Err(e) = loaded {
        state.release_checked()?;
        return Err(e);
    }
    Ok((state, base))
}

pub fn replay_candidate<'a>(
    input: RecoveryInput<'_, '_, 'a>,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<RecoveryState<'a>> {
    let manifest = input.checkpoint.manifest();
    match crate::classify_selected_authority(input.selected_authority) {
        AuthorityDisposition::CurrentCandidate => {}
        AuthorityDisposition::Corrupt => return Err(corrupt()),
        _ => return Err(unavailable()),
    }
    if input.expected_manifest_digest != manifest.payload_digest()
        || input.expected_media.store != manifest.store()
        || !input.expected_media.valid()
    {
        return Err(denied());
    }
    if input
        .checkpoint
        .verify_publication(input.publication, input.current_publication)
        != PublicationDisposition::EligibleForOwnerReview
    {
        return Err(unavailable());
    }
    let (mut state, base) = seed(
        input.checkpoint,
        input.required_cut,
        input.reservation_capacity,
        g,
        cancel,
    )?;
    let attempt = (|| {
        let total = manifest
            .sealed()
            .len()
            .checked_add(1)
            .ok_or_else(exhausted)?;
        if input.segments.len() > total {
            return Err(corrupt());
        }
        let mut prior: Option<[u8; 32]> = Some([0; 32]);
        let mut commit: Option<u64> = Some(0);
        let mut status = RecoveryStatus::PrefixCandidate;
        let mut complete = true;
        for (index, observed) in input.segments.iter().enumerate() {
            step(g, cancel)?;
            // Physical objects are independent provider identities, not aliases
            // which may be reused under different structured file coordinates.
            for earlier in &input.segments[..index] {
                step(g, cancel)?;
                if earlier.physical_extent.object() == observed.physical_extent.object() {
                    return Err(corrupt());
                }
            }
            let scan = observed.scan;
            let ctx = scan.context();
            let sealed = manifest.sealed().get(index);
            let (writer, object, previous) = match sealed {
                Some(s) => (
                    s.descriptor.pair.writer,
                    s.descriptor.pair.object,
                    s.predecessor,
                ),
                None => {
                    let a = manifest.active();
                    if a.first_ordinal != 0 {
                        return Err(corrupt());
                    }
                    (a.pair.writer, a.pair.object, a.predecessor)
                }
            };
            if ctx.writer != writer
                || ctx.object != object
                || ctx.preceding_sealed_digest != previous
                || prior.is_some_and(|p| p != previous)
                || commit.is_some_and(|p| p != ctx.previous_commit)
            {
                return Err(corrupt());
            }
            if let Some(s) = sealed {
                if !scan.sealed()
                    || scan.sealed_digest() != Some(s.descriptor.digest)
                    || n(scan.bytes().len())? != s.descriptor.length
                {
                    return Err(corrupt());
                }
                let mut first = 0;
                let mut last = 0;
                for r in scan.records() {
                    step(g, cancel)?;
                    if let Record::Commit(c) = r.record() {
                        if first == 0 {
                            first = c.position;
                        }
                        last = c.position;
                    }
                }
                if (first, last) != (s.first, s.last) {
                    return Err(corrupt());
                }
            } else if scan.sealed() {
                return Err(corrupt());
            }
            if !exact_segment_evidence(observed, input.expected_media, g, cancel)? {
                status = RecoveryStatus::Fenced;
                complete = false;
                break;
            }
            if !scan.complete() {
                status = RecoveryStatus::TornSuffix;
                complete = false;
                break;
            }
            prior = scan.sealed_digest();
            commit = Some(scan.last_commit());
        }
        if input.segments.len() != total || !complete {
            if status == RecoveryStatus::PrefixCandidate {
                status = RecoveryStatus::Incomplete;
            }
            return Ok((base, status, false, false, None));
        }
        // Reconcile the newly observed exact original chain against checkpoint
        // coverage again. PreparedCheckpoint was qualified previously; its
        // recorded active file may have since grown. No re-use of stale prefix.
        let mut sealed_scans = g.try_retained_vector(n(total - 1)?)?;
        let checked = (|| {
            for observed in &input.segments[..total - 1] {
                step(g, cancel)?;
                sealed_scans.try_push(observed.scan)?;
            }
            input.checkpoint.revalidate_recovery_prefix(
                sealed_scans.as_slice(),
                input.segments[total - 1].scan,
                g,
                cancel,
            )
        })();
        let released = sealed_scans.release_checked();
        checked.and(released)?;
        replay_checked_chain(
            &mut state,
            base,
            input.required_cut,
            input.segments.iter().map(|o| o.scan),
            g,
            cancel,
        )
    })();
    match attempt {
        Ok((cut, status, complete, all_terminal_known, terminals)) => Ok(RecoveryState {
            replay: state,
            status,
            cut,
            prefix_verified: complete,
            all_terminal_known,
            terminals,
        }),
        Err(e) => {
            state.release_checked()?;
            Err(e)
        }
    }
}

type ReplayReport = (
    RecoveryCut,
    RecoveryStatus,
    bool,
    bool,
    Option<TerminalInventory>,
);
/// Common logical reducer after full independent structural and observation
/// verification; no provider or namespace evidence can be manufactured here.
fn replay_checked_chain<'s, 'b: 's, 'a: 's>(
    state: &mut ReplayState<'a>,
    base: RecoveryCut,
    required_cut: RecoveryCut,
    scans: impl Iterator<Item = &'s SegmentScan<'b, 'a>>,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ReplayReport> {
    let mut coverage_found = base.physical.is_none();
    let mut cursor = base.physical;
    for scan in scans {
        let ctx = scan.context();
        let (writer, object) = (ctx.writer, ctx.object);
        // Skip only the inclusive physically covered checkpoint prefix.
        for (record_index, record) in scan.records().iter().enumerate() {
            step(g, cancel)?;
            let coord = PhysicalCoordinate {
                writer,
                object,
                ordinal: record.ordinal(),
            }
            .checked()?;
            if !coverage_found {
                if Some(coord) == base.physical {
                    coverage_found = true;
                }
                continue;
            }
            if cursor.is_some_and(|p| p.writer != writer || p.object != object) {
                let p = cursor.ok_or_else(corrupt)?;
                if coord.ordinal != 0 {
                    return Err(corrupt());
                }
                state.advance_segment(location(p), writer, object)?;
            } else if cursor.is_some_and(|p| p.successor_ordinal().ok() != Some(coord.ordinal)) {
                return Err(corrupt());
            }
            crate::redo::apply(state, scan, record_index, g, cancel)?;
            cursor = Some(coord);
        }
    }
    if !coverage_found {
        return Err(corrupt());
    }
    let cut = RecoveryCut {
        frontier: state.frontier(),
        catalog_epoch: state.catalog_epoch(),
        high_water: state.high_water(),
        physical: cursor,
    };
    if cut != required_cut {
        if cut.frontier > required_cut.frontier
            || cut.catalog_epoch > required_cut.catalog_epoch
            || cut.high_water > required_cut.high_water
        {
            return Err(corrupt());
        }
        // Unqualified exact target does not publish a different candidate.
        return Err(unavailable());
    }
    // A fully verified physical prefix and allocation high-water are
    // independent of a missing terminal. Do not erase verified reservation
    // evidence merely because its terminal outcome remains unknown.
    let status = crate::undo::unresolved_status(!state.complete_candidate());
    let mut terminals = TerminalInventory::default();
    for entry in state.entries() {
        step(g, cancel)?;
        let count = match entry.terminal() {
            Some(TerminalCandidate::Committed { .. }) => &mut terminals.committed,
            Some(TerminalCandidate::Aborted { .. }) => &mut terminals.aborted,
            None => &mut terminals.unknown,
        };
        *count = count.checked_add(1).ok_or_else(exhausted)?;
    }
    // Cached, bounded aggregate of the actual original ledger entries.
    // The accounting identity is exact for this untrimmed profile.
    let total = u128::from(terminals.committed)
        + u128::from(terminals.aborted)
        + u128::from(terminals.unknown);
    if total != cut.high_water - 1 {
        return Err(corrupt());
    }
    let all_terminal_known = state.complete_candidate() && terminals.unknown == 0;
    Ok((cut, status, true, all_terminal_known, Some(terminals)))
}

/// Inert replay candidate with exact owner-checked materialization still
/// borrowed. The synthetic publication/media facts in RecoveryInput cannot
/// qualify actual native authority; there is no conversion to writer or receipt.
/// ```compile_fail
/// fn mint<'s,'b,'a>() -> samueldb_recovery::MaterializedRecoveryProof<'s,'b,'a> {
///     samueldb_recovery::MaterializedRecoveryProof { materialization: todo!(), state: todo!() }
/// }
/// ```
pub struct MaterializedRecoveryProof<'s, 'b, 'a> {
    materialization: &'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>,
    state: RecoveryState<'a>,
}
impl MaterializedRecoveryProof<'_, '_, '_> {
    pub fn state(&self) -> &RecoveryState<'_> {
        &self.state
    }
    pub fn scan_count(&self) -> usize {
        self.materialization.scan_count()
    }
    pub fn release_checked(self) -> Result<()> {
        self.state.release_checked()
    }
}
/// Repeat replay against the exact same borrowed checkpoint and every scan
/// qualified during current materialization, refusing replacement scans even
/// if their scalar coordinates happen to match.
pub fn replay_materialized_candidate<'s, 'b, 'a>(
    input: RecoveryInput<'s, 'b, 'a>,
    materialization: &'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<MaterializedRecoveryProof<'s, 'b, 'a>> {
    if !materialization.same_ledger(g)
        || !materialization.matches_checkpoint(input.checkpoint)
        || materialization.scan_count() != input.segments.len()
    {
        return Err(denied());
    }
    for (index, segment) in input.segments.iter().enumerate() {
        step(g, cancel)?;
        if !materialization.matches_scan(index, segment.scan) {
            return Err(denied());
        }
    }
    let state = replay_candidate(input, g, cancel)?;
    if !state.prefix_verified()
        || !state.allocation_ledger_verified()
        || !state.terminal_outcomes_known()
    {
        state.release_checked()?;
        return Err(unavailable());
    }
    Ok(MaterializedRecoveryProof {
        materialization,
        state,
    })
}

/// Read-only logical replay result borrowing the exact compared source and
/// materialization. No public trait, matched bytes or logical terminal count
/// can mint native adoption, writer, installation or receipt authority.
/// ```compile_fail
/// fn mint<'s,'b,'a,S>() -> samueldb_recovery::ReopenedRecoveryCandidate<'s,'b,'a,S> {
///     samueldb_recovery::ReopenedRecoveryCandidate { source: todo!(), materialization: todo!(), media: todo!(), state: todo!() }
/// }
/// ```
pub struct ReopenedRecoveryCandidate<'s, 'b, 'a, S> {
    source: &'s S,
    materialization: &'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>,
    media: MediaTuple,
    state: RecoveryState<'a>,
}
impl<'s, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    ReopenedRecoveryCandidate<'s, 'b, 'a, S>
{
    pub fn state(&self) -> &RecoveryState<'a> {
        &self.state
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>, cancel: &AtomicBool) -> Result<()> {
        self.materialization
            .compare_reopened(self.source, self.media, g, cancel)
    }
    pub fn release_checked(self) -> Result<()> {
        self.state.release_checked()
    }
}
/// Actual native implementations can supply retained reopened observations
/// without any synthetic barrier/publication booleans. Every descriptor and
/// active byte must match the exact qualified structural materialization;
/// replay uses the exact same charged scan objects, not caller facts.
#[allow(clippy::too_many_arguments)]
pub fn replay_reopened_candidate<'s, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>(
    checkpoint: &'s PreparedCheckpoint<'b, 'a>,
    materialization: &'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>,
    source: &'s S,
    expected_media: MediaTuple,
    required_cut: RecoveryCut,
    reservation_capacity: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ReopenedRecoveryCandidate<'s, 'b, 'a, S>> {
    if !materialization.matches_checkpoint(checkpoint) {
        return Err(denied());
    }
    materialization.compare_reopened(source, expected_media, g, cancel)?;
    let (mut state, base) = seed(checkpoint, required_cut, reservation_capacity, g, cancel)?;
    let result = replay_checked_chain(
        &mut state,
        base,
        required_cut,
        materialization.scans(),
        g,
        cancel,
    );
    let (cut, status, complete, all_terminal_known, terminals) = match result {
        Ok(report) => report,
        Err(e) => {
            state.release_checked()?;
            return Err(e);
        }
    };
    if let Err(e) = materialization.compare_reopened(source, expected_media, g, cancel) {
        state.release_checked()?;
        return Err(e);
    }
    if !complete || !all_terminal_known {
        state.release_checked()?;
        return Err(unavailable());
    }
    Ok(ReopenedRecoveryCandidate {
        source,
        materialization,
        media: expected_media,
        state: RecoveryState {
            replay: state,
            status,
            cut,
            prefix_verified: complete,
            all_terminal_known,
            terminals,
        },
    })
}

/// Read-only typed allocated-create evidence from exact original WAL and
/// independently retained reopened bytes. Not a live catalog or model pin.
/// ```compile_fail
/// fn forge<'s,'b,'a,S>() -> samueldb_recovery::TypedReopenedCandidate<'s,'b,'a,S> {
///     samueldb_recovery::TypedReopenedCandidate { reopened: todo!(), history: todo!() }
/// }
/// ```
pub struct TypedReopenedCandidate<'s, 'b, 'a, S> {
    reopened: ReopenedRecoveryCandidate<'s, 'b, 'a, S>,
    history: samueldb_checkpoint::SelectedCreateHistory<'b, 'a>,
}
impl<'s, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    TypedReopenedCandidate<'s, 'b, 'a, S>
{
    pub fn state(&self) -> &RecoveryState<'a> {
        self.reopened.state()
    }
    pub fn history(&self) -> &samueldb_checkpoint::SelectedCreateHistory<'b, 'a> {
        &self.history
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        self.reopened.recheck(g, c)
    }
    pub fn release_checked(self) -> Result<()> {
        self.history
            .release_checked()
            .and(self.reopened.release_checked())
    }
}
/// The selected positive typed read-only comparison is intentionally
/// stricter than prior structural diagnostics. Fully rechecks canonical
/// descriptor/request bytes across covered and replayed history before
/// matching independent replay cut/terminal counts; no row-only allocation.
#[allow(clippy::too_many_arguments)]
pub fn replay_reopened_typed_candidate<
    's,
    'b,
    'a,
    S: samueldb_storage_api::ReopenedMaterialization,
>(
    checkpoint: &'s PreparedCheckpoint<'b, 'a>,
    materialization: &'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>,
    source: &'s S,
    media: MediaTuple,
    required_cut: RecoveryCut,
    reservation_capacity: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<TypedReopenedCandidate<'s, 'b, 'a, S>> {
    if !materialization.matches_checkpoint(checkpoint) {
        return Err(denied());
    }
    let history = materialization.verify_selected_create_history(g, cancel)?;
    let reopened = match replay_reopened_candidate(
        checkpoint,
        materialization,
        source,
        media,
        required_cut,
        reservation_capacity,
        g,
        cancel,
    ) {
        Ok(v) => v,
        Err(e) => {
            history.release_checked()?;
            return Err(e);
        }
    };
    let state = reopened.state();
    if (
        history.high_water(),
        history.frontier(),
        history.catalog_epoch(),
    ) != (
        state.cut().high_water,
        state.cut().frontier,
        state.cut().catalog_epoch,
    ) || state.terminal_inventory()
        != Some(TerminalInventory {
            committed: history.committed(),
            aborted: history.aborted(),
            unknown: history.unknown(),
        })
    {
        history.release_checked()?;
        reopened.release_checked()?;
        return Err(corrupt());
    }
    Ok(TypedReopenedCandidate { reopened, history })
}

/// Independently recomputed mixed historical candidate. Its complete retained
/// ledger is read-only, cannot become RecoveryState or an installed owner.
/// ```compile_fail
/// fn forge<'s,'b,'a,S>() -> samueldb_recovery::MixedReopenedCandidate<'s,'b,'a,S> {
///     samueldb_recovery::MixedReopenedCandidate { source: todo!(), materialization: todo!(), media: todo!(), history: todo!() }
/// }
/// ```
pub struct MixedReopenedCandidate<'s, 'b, 'a, S> {
    source: &'s S,
    materialization: &'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>,
    media: MediaTuple,
    scope: HistoricalScope,
    history: samueldb_checkpoint::SelectedMixedHistory<'b, 'a>,
}
impl<'s, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    MixedReopenedCandidate<'s, 'b, 'a, S>
{
    pub fn history(&self) -> &samueldb_checkpoint::SelectedMixedHistory<'b, 'a> {
        &self.history
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        self.materialization
            .compare_reopened(self.source, self.media, g, c)
    }
    /// Exact historical inert row, rechecking retained selected bytes before
    /// and after lookup. No live-read authorization, model pin or receipt.
    pub fn project_row_at(
        &self,
        object: [u8; 16],
        key: &[u8],
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<samueldb_checkpoint::HistoricalRow<'b>>> {
        self.recheck(g, c)?;
        let result = self.history.row_at(object, key, frontier, g, c)?;
        self.recheck(g, c)?;
        Ok(result)
    }
    pub fn release_checked(self) -> Result<()> {
        self.history.release_checked()
    }
}
/// Exact inert retained-lineage discriminator. A media tuple and complete
/// selected member fingerprints are comparison data, never authentication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoricalScope {
    pub media: MediaTuple,
    pub manifest_digest: [u8; 32],
    pub active_digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoricalTerminalKind {
    Commit,
    Abort,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoricalTarget {
    CommitThrough(u64),
    TerminalThrough {
        coordinate: PhysicalCoordinate,
        kind: HistoricalTerminalKind,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoricalCut {
    pub cut: RecoveryCut,
    pub terminal_kind: HistoricalTerminalKind,
    pub commits: u64,
    pub aborts: u64,
}
/// No future or incompatible evidence is projected as a missing row.
pub enum HistoricalSelectionResult<'v, 's, 'b, 'a, S> {
    Selected(HistoricalSelection<'v, 's, 'b, 'a, S>),
    Unavailable,
    Incomparable,
}
pub enum HistoricalPoint<'b> {
    DescriptorAbsent,
    RowAbsent,
    Tombstone(samueldb_checkpoint::HistoricalRow<'b>),
    Live(samueldb_checkpoint::HistoricalRow<'b>),
}
/// Inert historical target borrowed from one exact selected retained source.
/// Never a B1/H1 archive authority, live model pin or authorized query handle.
/// ```compile_fail
/// fn forge<'v,'s,'b,'a,S>() -> samueldb_recovery::HistoricalSelection<'v,'s,'b,'a,S> {
///     samueldb_recovery::HistoricalSelection { source:todo!(), scope:todo!(), cut:todo!() }
/// }
/// ```
pub struct HistoricalSelection<'v, 's, 'b, 'a, S> {
    source: &'v MixedReopenedCandidate<'s, 'b, 'a, S>,
    cut: HistoricalCut,
}
impl<'v, 's, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    HistoricalSelection<'v, 's, 'b, 'a, S>
{
    pub fn scope(&self) -> HistoricalScope {
        self.source.scope
    }
    pub fn cut(&self) -> HistoricalCut {
        self.cut
    }
    pub fn descriptor(
        &self,
        object: [u8; 16],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<samueldb_checkpoint::HistoricalDescriptor<'b>>> {
        self.source.recheck(g, c)?;
        let descriptor = self
            .source
            .history
            .descriptor_at(object, self.cut.cut.frontier, g, c)?;
        self.source.recheck(g, c)?;
        Ok(descriptor)
    }
    pub fn catalog(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_checkpoint::HistoricalCatalog<'b, 'a>> {
        self.source.recheck(g, c)?;
        let catalog = self
            .source
            .history
            .catalog_at(self.cut.cut.frontier, g, c)?;
        if catalog.epoch() != self.cut.cut.catalog_epoch {
            catalog.release_checked()?;
            return Err(corrupt());
        }
        if let Err(e) = self.source.recheck(g, c) {
            catalog.release_checked()?;
            return Err(e);
        }
        Ok(catalog)
    }
    pub fn descriptor_named(
        &self,
        name: &str,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<samueldb_checkpoint::HistoricalDescriptor<'b>>> {
        self.source.recheck(g, c)?;
        let found = self
            .source
            .history
            .descriptor_named_at(name, self.cut.cut.frontier, g, c)?;
        self.source.recheck(g, c)?;
        Ok(found)
    }
    /// Complete live member inventory ordered only by canonical physical
    /// key bytes; no typed range/query ordering or authorized cursor.
    pub fn live_inventory(
        &self,
        object: [u8; 16],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<samueldb_checkpoint::HistoricalInventory<'b, 'a>>> {
        self.source.recheck(g, c)?;
        let inventory =
            self.source
                .history
                .live_inventory_at(object, self.cut.cut.frontier, g, c)?;
        if let Err(e) = self.source.recheck(g, c) {
            if let Some(inventory) = inventory {
                inventory.release_checked()?;
            }
            return Err(e);
        }
        Ok(inventory)
    }
    pub fn point(
        &self,
        object: [u8; 16],
        key: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoricalPoint<'b>> {
        self.source.recheck(g, c)?;
        let result = if self
            .source
            .history
            .descriptor_at(object, self.cut.cut.frontier, g, c)?
            .is_none()
        {
            HistoricalPoint::DescriptorAbsent
        } else {
            match self
                .source
                .history
                .row_at(object, key, self.cut.cut.frontier, g, c)?
            {
                None => HistoricalPoint::RowAbsent,
                Some(row) if row.value.is_none() => HistoricalPoint::Tombstone(row),
                Some(row) => HistoricalPoint::Live(row),
            }
        };
        self.source.recheck(g, c)?;
        Ok(result)
    }
}
impl<'s, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    MixedReopenedCandidate<'s, 'b, 'a, S>
{
    /// Bind an inert exact retained-source scope; includes the exact active
    /// bytes in addition to the manifest's sealed/member descriptor set.
    pub fn historical_scope(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoricalScope> {
        self.recheck(g, c)?;
        Ok(self.scope)
    }
    /// Exact terminal selection from a verified complete genesis-retained
    /// candidate, not a B1 BaseCheckpoint or a qualified H1 footer cursor.
    /// CommitThrough excludes all later aborts at the same data frontier.
    pub fn select_historical<'v>(
        &'v self,
        expected: HistoricalScope,
        target: HistoricalTarget,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoricalSelectionResult<'v, 's, 'b, 'a, S>> {
        use samueldb_checkpoint::MixedOutcome;
        let scope = self.historical_scope(g, c)?;
        if expected != scope {
            return Ok(HistoricalSelectionResult::Incomparable);
        }
        let mut frontier = 0u64;
        let mut epoch = 0u64;
        let mut high = 1u128;
        let mut aborts = 0u64;
        let mut found = None;
        for op in self.history.operations() {
            step(g, c)?;
            if op.is_create() {
                high = high.checked_add(1).ok_or_else(exhausted)?;
            }
            let kind = match op.outcome() {
                MixedOutcome::Created { position, .. } => {
                    if position != frontier.checked_add(1).ok_or_else(exhausted)? {
                        return Err(corrupt());
                    }
                    frontier = position;
                    epoch = epoch.checked_add(1).ok_or_else(exhausted)?;
                    HistoricalTerminalKind::Commit
                }
                MixedOutcome::Written { position } => {
                    if position != frontier.checked_add(1).ok_or_else(exhausted)? {
                        return Err(corrupt());
                    }
                    frontier = position;
                    HistoricalTerminalKind::Commit
                }
                MixedOutcome::Aborted { .. } => {
                    aborts = aborts.checked_add(1).ok_or_else(exhausted)?;
                    HistoricalTerminalKind::Abort
                }
                MixedOutcome::Unknown => return Err(unavailable()),
            };
            let coordinate = checkpoint_coord(op.terminal().ok_or_else(corrupt)?);
            let matches = match target {
                HistoricalTarget::CommitThrough(position) => {
                    kind == HistoricalTerminalKind::Commit && frontier == position
                }
                HistoricalTarget::TerminalThrough {
                    coordinate: expected,
                    kind: expected_kind,
                } => coordinate == expected && kind == expected_kind,
            };
            if matches {
                if found.is_some() {
                    return Err(corrupt());
                }
                found = Some(HistoricalCut {
                    cut: RecoveryCut {
                        frontier,
                        catalog_epoch: epoch,
                        high_water: high,
                        physical: Some(coordinate),
                    },
                    terminal_kind: kind,
                    commits: frontier,
                    aborts,
                });
            }
        }
        if (frontier, epoch, high)
            != (
                self.history.frontier(),
                self.history.catalog_epoch(),
                self.history.high_water(),
            )
        {
            return Err(corrupt());
        }
        self.recheck(g, c)?;
        Ok(match found {
            Some(cut) => {
                HistoricalSelectionResult::Selected(HistoricalSelection { source: self, cut })
            }
            None => HistoricalSelectionResult::Unavailable,
        })
    }
}
/// Reconstruct complete selected read-only history, including independent row
/// outcomes. Unknown allocation retains its burn but prevents this result.
pub fn replay_reopened_mixed_candidate<
    's,
    'b,
    'a,
    S: samueldb_storage_api::ReopenedMaterialization,
>(
    materialization: &'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>,
    source: &'s S,
    media: MediaTuple,
    required_cut: RecoveryCut,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<MixedReopenedCandidate<'s, 'b, 'a, S>> {
    if !required_cut.structurally_valid() {
        return Err(corrupt());
    }
    materialization.compare_reopened(source, media, g, c)?;
    let history = materialization.verify_selected_mixed_history(g, c)?;
    let checked = (|| {
        if (
            history.high_water(),
            history.frontier(),
            history.catalog_epoch(),
            history.physical().map(checkpoint_coord),
        ) != (
            required_cut.high_water,
            required_cut.frontier,
            required_cut.catalog_epoch,
            required_cut.physical,
        ) {
            return Err(corrupt());
        }
        for op in history.operations() {
            step(g, c)?;
            if matches!(op.outcome(), samueldb_checkpoint::MixedOutcome::Unknown) {
                return Err(unavailable());
            }
        }
        let manifest = source.selected_manifest();
        let active = source.active_bytes();
        let scope = HistoricalScope {
            media,
            manifest_digest: structural_digest(
                DigestPurpose::Raw,
                n(manifest.len())?,
                &[manifest],
                g,
                c,
            )?,
            active_digest: structural_digest(
                DigestPurpose::Raw,
                n(active.len())?,
                &[active],
                g,
                c,
            )?,
        };
        materialization.compare_reopened(source, media, g, c)?;
        Ok(scope)
    })();
    let scope = match checked {
        Ok(s) => s,
        Err(e) => {
            history.release_checked()?;
            return Err(e);
        }
    };
    Ok(MixedReopenedCandidate {
        source,
        materialization,
        media,
        scope,
        history,
    })
}

/// Independent fixture identity of a checked sealed member. Digest includes End
/// and entire physical member; it is not a synthetic writer or restore token.
#[cfg(feature = "archive-typed-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchiveFixtureMember {
    pub writer: [u8; 16],
    pub object: u64,
    pub sealed_digest: [u8; 32],
}
#[cfg(feature = "archive-typed-fixture")]
pub struct ArchiveFixtureExpected<'p> {
    pub context: samueldb_wal::WalContext,
    pub active_header: &'p [u8; 64],
    pub members: &'p [ArchiveFixtureMember],
}
/// Private fully replayed synthetic genesis chain, no source enrollment or
/// target materialization. A fixture expectation is not actual source truth.
/// ```compile_fail
/// fn forge<'s,'b,'a>() -> samueldb_recovery::ArchiveTypedFixture<'s,'b,'a> {
///     samueldb_recovery::ArchiveTypedFixture { sealed:todo!(), semantic:todo!() }
/// }
/// ```
#[cfg(feature = "archive-typed-fixture")]
pub struct ArchiveTypedFixture<'s, 'b, 'a> {
    sealed: &'s samueldb_wal::SealedHistory<'b, 'a>,
    base: Option<&'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>>,
    semantic: samueldb_checkpoint::SealedGenesisFixtureHistory<'b, 'a>,
}
#[cfg(feature = "archive-typed-fixture")]
fn check_archive_expectation<'b, 'a>(
    sealed: &samueldb_wal::SealedHistory<'b, 'a>,
    expected: ArchiveFixtureExpected<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<()> {
    step(g, c)?;
    let anchor = sealed.anchor();
    g.consume_work(64)?;
    if !sealed.same_ledger(g)
        || expected.context != anchor.context
        || expected.active_header != anchor.active_header
        || expected.members.len() != sealed.members().len()
    {
        return Err(denied());
    }
    for (want, actual) in expected.members.iter().zip(sealed.members()) {
        step(g, c)?;
        let context = actual.context();
        if want.writer != context.writer
            || want.object != context.object
            || Some(want.sealed_digest) != actual.sealed_digest()
        {
            return Err(denied());
        }
    }
    step(g, c)
}
#[cfg(feature = "archive-typed-fixture")]
pub fn replay_archive_genesis_fixture<'s, 'b, 'a>(
    sealed: &'s samueldb_wal::SealedHistory<'b, 'a>,
    expected: ArchiveFixtureExpected<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ArchiveTypedFixture<'s, 'b, 'a>> {
    check_archive_expectation(sealed, expected, g, c)?;
    let anchor = sealed.anchor();
    if anchor.context.previous_commit != 0
        || anchor.context.preceding_sealed_digest != [0; 32]
        || !anchor.prior_sealed_objects.is_empty()
    {
        return Err(denied());
    }
    let semantic = samueldb_checkpoint::verify_sealed_genesis_fixture(sealed, g, c)?;
    if let Err(e) = step(g, c) {
        semantic.release_checked()?;
        return Err(e);
    }
    Ok(ArchiveTypedFixture {
        sealed,
        base: None,
        semantic,
    })
}
/// Nonempty B1-to-H1 continuation with original full typed base evidence.
/// No seed from H/F/E alone; no source authorization or destination state.
#[cfg(feature = "archive-typed-fixture")]
pub fn replay_archive_continuation_fixture<'s, 'b, 'a>(
    base: &'s samueldb_checkpoint::MaterializedCutProof<'s, 'b, 'a>,
    suffix: &'s samueldb_wal::SealedHistory<'b, 'a>,
    expected: ArchiveFixtureExpected<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ArchiveTypedFixture<'s, 'b, 'a>> {
    check_archive_expectation(suffix, expected, g, c)?;
    let semantic = base.verify_sealed_continuation_fixture(suffix, g, c)?;
    if let Err(e) = step(g, c) {
        semantic.release_checked()?;
        return Err(e);
    }
    Ok(ArchiveTypedFixture {
        sealed: suffix,
        base: Some(base),
        semantic,
    })
}
#[cfg(feature = "archive-typed-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchiveFixtureTarget {
    CommitThrough(u64),
    PhysicalThrough(samueldb_wal::ArchivePhysicalLocator),
}
#[cfg(feature = "archive-typed-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchiveFixtureCut {
    pub cut: RecoveryCut,
    pub kind: samueldb_wal::ArchiveRecordKind,
    pub aborts: u64,
}
#[cfg(feature = "archive-typed-fixture")]
pub struct ArchiveFixtureSelection<'v, 's, 'b, 'a> {
    fixture: &'v ArchiveTypedFixture<'s, 'b, 'a>,
    cut: ArchiveFixtureCut,
    visible: usize,
}
#[cfg(feature = "archive-typed-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchiveFixtureOutcome {
    NotObservedAtCut,
    Mismatch,
    ReserveOnly {
        object: [u8; 16],
        origin: PhysicalCoordinate,
    },
    Committed {
        position: u64,
        terminal: PhysicalCoordinate,
    },
    Aborted {
        reason: u8,
        terminal: PhysicalCoordinate,
    },
}
#[cfg(feature = "archive-typed-fixture")]
impl<'s, 'b, 'a> ArchiveTypedFixture<'s, 'b, 'a> {
    fn check(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        if !self.sealed.same_ledger(g)
            || !self.semantic.same_ledger(g)
            || self.base.is_some_and(|b| !b.same_ledger(g))
        {
            return Err(denied());
        }
        step(g, c)
    }
    /// Check the exact retained owner-validated history, not an equal digest
    /// or a second parsing of identical bytes. This does not confer authority.
    pub fn check_exact_history(
        &self,
        history: &samueldb_wal::SealedHistory<'b, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        self.check(g, c)?;
        if !core::ptr::eq(self.sealed, history) {
            return Err(denied());
        }
        self.check(g, c)
    }
    /// Compare the exact retained nonempty base-owner proof. A separately
    /// qualified proof over identical bytes is not this fixture's base.
    /// Genesis fixtures have no base proof and refuse this comparison.
    pub fn check_exact_base(
        &self,
        base: &samueldb_checkpoint::MaterializedCutProof<'_, 'b, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        self.check(g, c)?;
        if !self
            .base
            .is_some_and(|retained| core::ptr::eq(retained, base))
        {
            return Err(denied());
        }
        self.check(g, c)
    }
    pub fn release_checked(self) -> Result<()> {
        self.semantic.release_checked()
    }
    /// Compare against independently expected exact cut. Full semantic replay
    /// was completed before selection, so a bad later effect cannot qualify an
    /// earlier requested cut. AllocationThrough excludes even a matching later
    /// terminal of that same original operation.
    pub fn select<'v>(
        &'v self,
        target: ArchiveFixtureTarget,
        expected: ArchiveFixtureCut,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<ArchiveFixtureSelection<'v, 's, 'b, 'a>> {
        use samueldb_checkpoint::MixedOutcome;
        use samueldb_wal::ArchiveRecordKind;
        self.check(g, c)?;
        let found = match target {
            ArchiveFixtureTarget::CommitThrough(pos) => self.sealed.find_commit(pos, g, c)?,
            ArchiveFixtureTarget::PhysicalThrough(loc) => self.sealed.find_physical(loc, g, c)?,
        };
        let mut frontier = 0u64;
        let mut epoch = 0u64;
        let mut high = 1u128;
        let mut aborts = 0u64;
        for (i, op) in self.semantic.operations().iter().enumerate() {
            step(g, c)?;
            if let Some(object) = op.object() {
                high = high.checked_add(1).ok_or_else(exhausted)?;
                if object != high.to_be_bytes() {
                    return Err(corrupt());
                }
                let origin = checkpoint_coord(op.origin());
                let allocation_matches = matches!(target,ArchiveFixtureTarget::PhysicalThrough(x) if x.kind==ArchiveRecordKind::Allocation&&x.writer==origin.writer&&x.locator.object==origin.object&&x.locator.ordinal==origin.ordinal);
                if allocation_matches {
                    if !matches!(found.record(),Record::Reservation(r) if r.tx==op.tx()&&r.digest==op.original_digest()&&r.object==object)
                    {
                        return Err(corrupt());
                    }
                    let cut = ArchiveFixtureCut {
                        cut: RecoveryCut {
                            frontier,
                            catalog_epoch: epoch,
                            high_water: high,
                            physical: Some(origin),
                        },
                        kind: ArchiveRecordKind::Allocation,
                        aborts,
                    };
                    if cut != expected {
                        return Err(denied());
                    }
                    self.check(g, c)?;
                    return Ok(ArchiveFixtureSelection {
                        fixture: self,
                        cut,
                        visible: i.checked_add(1).ok_or_else(exhausted)?,
                    });
                }
            }
            let kind = match op.outcome() {
                MixedOutcome::Created { position, .. } => {
                    if position != frontier.checked_add(1).ok_or_else(exhausted)? {
                        return Err(corrupt());
                    }
                    frontier = position;
                    epoch = epoch.checked_add(1).ok_or_else(exhausted)?;
                    ArchiveRecordKind::Commit
                }
                MixedOutcome::Written { position } => {
                    if position != frontier.checked_add(1).ok_or_else(exhausted)? {
                        return Err(corrupt());
                    }
                    frontier = position;
                    ArchiveRecordKind::Commit
                }
                MixedOutcome::Aborted { .. } => {
                    aborts = aborts.checked_add(1).ok_or_else(exhausted)?;
                    ArchiveRecordKind::Abort
                }
                MixedOutcome::Unknown => continue,
            };
            let terminal = checkpoint_coord(op.terminal().ok_or_else(corrupt)?);
            let matches = match target {
                ArchiveFixtureTarget::CommitThrough(pos) => {
                    kind == ArchiveRecordKind::Commit && frontier == pos
                }
                ArchiveFixtureTarget::PhysicalThrough(x) => {
                    x.kind == kind
                        && x.writer == terminal.writer
                        && x.locator.object == terminal.object
                        && x.locator.ordinal == terminal.ordinal
                }
            };
            if matches {
                let exact = match found.record() {
                    Record::Commit(x) => {
                        kind == ArchiveRecordKind::Commit
                            && x.tx == op.tx()
                            && x.digest == op.original_digest()
                            && x.position == frontier
                    }
                    Record::Abort(x) => {
                        kind == ArchiveRecordKind::Abort
                            && x.tx == op.tx()
                            && x.digest == op.original_digest()
                    }
                    _ => false,
                };
                if !exact || found.ordinal() != terminal.ordinal {
                    return Err(corrupt());
                }
                let cut = ArchiveFixtureCut {
                    cut: RecoveryCut {
                        frontier,
                        catalog_epoch: epoch,
                        high_water: high,
                        physical: Some(terminal),
                    },
                    kind,
                    aborts,
                };
                if cut != expected {
                    return Err(denied());
                }
                self.check(g, c)?;
                return Ok(ArchiveFixtureSelection {
                    fixture: self,
                    cut,
                    visible: i.checked_add(1).ok_or_else(exhausted)?,
                });
            }
        }
        Err(unavailable())
    }
}
#[cfg(feature = "archive-typed-fixture")]
impl<'v, 's, 'b, 'a> ArchiveFixtureSelection<'v, 's, 'b, 'a> {
    /// Bind the selected cut to the very same retained structural history.
    pub fn check_exact_history(
        &self,
        history: &samueldb_wal::SealedHistory<'b, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        self.fixture.check_exact_history(history, g, c)
    }
    /// Bind this selected cut to the same original retained nonempty base.
    pub fn check_exact_base(
        &self,
        base: &samueldb_checkpoint::MaterializedCutProof<'_, 'b, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        self.fixture.check_exact_base(base, g, c)
    }
    pub fn cut(&self) -> ArchiveFixtureCut {
        self.cut
    }
    /// Inert same-selected-cut original facts; no query/receipt authority.
    pub fn inspect_original(
        &self,
        key: ReplayKey<'_>,
        tx: [u8; 16],
        digest: [u8; 32],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<ArchiveFixtureOutcome> {
        use samueldb_checkpoint::MixedOutcome;
        use samueldb_wal::ArchiveRecordKind;
        self.fixture.check(g, c)?;
        let store = self.fixture.sealed.anchor().context.store;
        if key.store != store
            || key.tenant != store
            || key.client == [0; 16]
            || key.window != 1
            || !matches!(key.kind, "d1c.create" | "d1c.write")
            || key.key.is_empty()
        {
            return Err(denied());
        }
        g.check_input_bytes(n(key.key.len())?)?;
        let ops = self
            .fixture
            .semantic
            .operations()
            .get(..self.visible)
            .ok_or_else(corrupt)?;
        for (i, op) in ops.iter().enumerate() {
            step(g, c)?;
            let original = op.original_key();
            if original.tenant != key.tenant
                || original.client != key.client
                || original.kind != key.kind
                || op.window() != key.window
            {
                continue;
            }
            g.consume_work(
                n(original.key.len())?
                    .checked_add(n(key.key.len())?)
                    .ok_or_else(exhausted)?,
            )?;
            if original.key != key.key {
                continue;
            }
            if op.tx() != tx || op.original_digest() != digest {
                self.fixture.check(g, c)?;
                return Ok(ArchiveFixtureOutcome::Mismatch);
            }
            let reserve_only = matches!(op.outcome(), MixedOutcome::Unknown)
                || (self.cut.kind == ArchiveRecordKind::Allocation
                    && i.checked_add(1) == Some(self.visible));
            if reserve_only {
                let object = op.object().ok_or_else(corrupt)?;
                self.fixture.check(g, c)?;
                return Ok(ArchiveFixtureOutcome::ReserveOnly {
                    object,
                    origin: checkpoint_coord(op.origin()),
                });
            }
            let terminal = checkpoint_coord(op.terminal().ok_or_else(corrupt)?);
            self.fixture.check(g, c)?;
            return Ok(match op.outcome() {
                MixedOutcome::Created { position, .. } | MixedOutcome::Written { position } => {
                    ArchiveFixtureOutcome::Committed { position, terminal }
                }
                MixedOutcome::Aborted { reason } => {
                    ArchiveFixtureOutcome::Aborted { reason, terminal }
                }
                MixedOutcome::Unknown => return Err(corrupt()),
            });
        }
        self.fixture.check(g, c)?;
        Ok(ArchiveFixtureOutcome::NotObservedAtCut)
    }
    pub fn catalog(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_checkpoint::HistoricalCatalog<'b, 'a>> {
        self.fixture.check(g, c)?;
        let catalog = self
            .fixture
            .semantic
            .catalog_at(self.cut.cut.frontier, g, c)?;
        if catalog.epoch() != self.cut.cut.catalog_epoch {
            catalog.release_checked()?;
            return Err(corrupt());
        }
        if let Err(e) = self.fixture.check(g, c) {
            catalog.release_checked()?;
            return Err(e);
        }
        Ok(catalog)
    }
    pub fn point(
        &self,
        object: [u8; 16],
        key: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoricalPoint<'b>> {
        self.fixture.check(g, c)?;
        let f = self.cut.cut.frontier;
        let result = if self
            .fixture
            .semantic
            .descriptor_at(object, f, g, c)?
            .is_none()
        {
            HistoricalPoint::DescriptorAbsent
        } else {
            match self.fixture.semantic.row_at(object, key, f, g, c)? {
                None => HistoricalPoint::RowAbsent,
                Some(row) if row.value.is_none() => HistoricalPoint::Tombstone(row),
                Some(row) => HistoricalPoint::Live(row),
            }
        };
        self.fixture.check(g, c)?;
        Ok(result)
    }
    pub fn live_inventory(
        &self,
        object: [u8; 16],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<samueldb_checkpoint::HistoricalInventory<'b, 'a>>> {
        self.fixture.check(g, c)?;
        let inventory =
            self.fixture
                .semantic
                .live_inventory_at(object, self.cut.cut.frontier, g, c)?;
        if let Err(e) = self.fixture.check(g, c) {
            if let Some(inv) = inventory {
                inv.release_checked()?
            }
            return Err(e);
        }
        Ok(inventory)
    }
}
