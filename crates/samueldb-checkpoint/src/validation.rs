//! Exact checked WAL prefix coverage for retained checkpoint state. No
//! reconstructed allocation frontier, authority selection or reclamation.
use crate::{
    checkpoint::{OutcomeEntry, OutcomeSnapshot, Terminal, WalCoordinate},
    invalid,
    metadata::{Manifest, ObjectPair},
    n64, step,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use samueldb_wal::{OperationKey, Record, SegmentScan};
use std::sync::atomic::AtomicBool;
fn pair(scan: &SegmentScan<'_, '_>) -> ObjectPair {
    let x = scan.context();
    ObjectPair {
        writer: x.writer,
        object: x.object,
    }
}
fn matches_key(
    entry: &OutcomeEntry<'_>,
    key: OperationKey<'_>,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<bool> {
    // WAL owner interprets the exact canonical CV1 operation atoms, rather
    // than the checkpoint parser creating another CV1 decoder.
    let (kind, bytes) = entry.operation(g, cancel)?;
    for width in [kind.len(), bytes.len(), key.kind.len(), key.key.len()] {
        step(g, cancel, n64(width)?)?;
    }
    Ok((entry.tenant, kind, entry.client, bytes) == (key.tenant, key.kind, key.client, key.key))
}
#[allow(clippy::too_many_arguments)]
fn check_entry(
    snapshot: &OutcomeSnapshot<'_, '_>,
    origin: WalCoordinate,
    observed_allocations: usize,
    mixed: bool,
    tx: [u8; 16],
    epoch: u64,
    key: OperationKey<'_>,
    digest: [u8; 32],
    terminal: Terminal,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<()> {
    // Selected create-only scope: require original reservation already
    // included in the observed prefix. Outcome-only unallocated syntax may
    // parse structurally but cannot produce a prepared checkpoint.
    let mut original = 0_u64;
    for a in snapshot
        .allocations()
        .get(..observed_allocations)
        .ok_or_else(invalid)?
    {
        step(g, cancel, 1)?;
        let r = a.reservation;
        if r.tx == tx {
            for width in [
                r.key.kind.len(),
                r.key.key.len(),
                key.kind.len(),
                key.key.len(),
            ] {
                step(g, cancel, n64(width)?)?;
            }
            if r.key != key || r.window != epoch || r.digest != digest {
                return Err(invalid());
            }
            original = original.checked_add(1).ok_or_else(invalid)?;
        }
    }
    if !((key.kind == "d1c.create" && original == 1)
        || (mixed && key.kind == "d1c.write" && original == 0))
    {
        return Err(invalid());
    }
    // A missing or duplicate owner-qualified receipt is not a known abort.
    let mut matched = 0_u64;
    for entry in snapshot.outcomes() {
        step(g, cancel, 1)?;
        if entry.origin == origin {
            if entry.tx != tx
                || entry.epoch != epoch
                || entry.digest != digest
                || entry.disposition != terminal
                || !matches_key(entry, key, g, cancel)?
            {
                return Err(invalid());
            }
            matched = matched.checked_add(1).ok_or_else(invalid)?;
        }
    }
    if matched != 1 {
        return Err(invalid());
    }
    Ok(())
}
/// First exact local scope: independently parsed complete retained chain from
/// genesis, plus complete active WAL. Trimmed-prefix/expired fence proofs
/// remain separate, never inferred from a later structurally valid file.
pub(crate) fn coverage(
    manifest: &Manifest<'_, '_>,
    snapshot: Option<&OutcomeSnapshot<'_, '_>>,
    sealed: &[&SegmentScan<'_, '_>],
    active: &SegmentScan<'_, '_>,
    require_clean_genesis: bool,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<()> {
    coverage_mode(
        manifest,
        snapshot,
        sealed,
        active,
        require_clean_genesis,
        false,
        g,
        cancel,
    )
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn coverage_mode(
    manifest: &Manifest<'_, '_>,
    snapshot: Option<&OutcomeSnapshot<'_, '_>>,
    sealed: &[&SegmentScan<'_, '_>],
    active: &SegmentScan<'_, '_>,
    require_clean_genesis: bool,
    mixed: bool,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<()> {
    if sealed.len() != manifest.sealed().len() {
        return Err(invalid());
    }
    let mut predecessor = [0; 32];
    let mut last_commit = 0;
    for (scan, desc) in sealed.iter().zip(manifest.sealed()) {
        step(g, cancel, 1)?;
        let context = scan.context();
        if !scan.complete()
            || !scan.sealed()
            || context.store != manifest.store()
            || pair(scan) != desc.descriptor.pair
            || scan.sealed_digest() != Some(desc.descriptor.digest)
            || n64(scan.bytes().len())? != desc.descriptor.length
            || context.preceding_sealed_digest != predecessor
            || desc.predecessor != predecessor
            || context.previous_commit != last_commit
        {
            return Err(invalid());
        }
        let mut first = 0;
        let mut last = 0;
        for r in scan.records() {
            step(g, cancel, 1)?;
            if let Record::Commit(commit) = r.record() {
                if first == 0 {
                    first = commit.position;
                }
                last = commit.position;
            }
        }
        if first != desc.first || last != desc.last {
            return Err(invalid());
        }
        predecessor = desc.descriptor.digest;
        last_commit = scan.last_commit();
    }
    let context = active.context();
    let expected = manifest.active();
    if !active.complete()
        || active.sealed()
        || context.store != manifest.store()
        || pair(active) != expected.pair
        || context.preceding_sealed_digest != predecessor
        || expected.predecessor != predecessor
        || context.previous_commit != last_commit
    {
        return Err(invalid());
    }
    let Some(snapshot) = snapshot else {
        // Clean first genesis: no opaque reservations or receipts, no other
        // records. Metadata alone cannot manufacture genesis.
        if !sealed.is_empty()
            || (require_clean_genesis && !active.records().is_empty())
            || manifest.position() != 0
            || manifest.generation() != 0
        {
            return Err(invalid());
        }
        return Ok(());
    };
    if !snapshot.fences().is_empty() {
        return Err(invalid());
    } // independent expired receipt closure held
    let coverage = snapshot.coverage();
    let mut seen_cut = false;
    let mut allocations = 0_usize;
    let mut terminals = 0_usize;
    let mut commit_position = 0_u64;
    for scan in sealed.iter().copied().chain(core::iter::once(active)) {
        for r in scan.records() {
            step(g, cancel, 1)?;
            if seen_cut {
                continue;
            } // suffix stays retained and cannot fill earlier coverage
            let origin = WalCoordinate {
                pair: pair(scan),
                ordinal: r.ordinal(),
            };
            match r.record() {
                Record::Reservation(res) => {
                    let entry = snapshot
                        .allocations()
                        .get(allocations)
                        .ok_or_else(invalid)?;
                    step(g, cancel, n64(entry.body.len())?)?;
                    if entry.object != u128::from_be_bytes(res.object)
                        || entry.origin != origin
                        || entry.body != r.payload()
                        || res.store != snapshot.store()
                    {
                        return Err(invalid());
                    }
                    allocations = allocations.checked_add(1).ok_or_else(invalid)?;
                }
                Record::Commit(comm) => {
                    commit_position = comm.position;
                    let begin = scan
                        .records()
                        .get(usize::try_from(comm.first).map_err(|_| invalid())?)
                        .ok_or_else(invalid)?;
                    let Record::Begin(begin) = begin.record() else {
                        return Err(invalid());
                    };
                    let key = begin.key.ok_or_else(invalid)?;
                    {
                        check_entry(
                            snapshot,
                            origin,
                            allocations,
                            mixed,
                            comm.tx,
                            begin.window,
                            key,
                            comm.digest,
                            Terminal::Committed(comm.position),
                            g,
                            cancel,
                        )?;
                        terminals = terminals.checked_add(1).ok_or_else(invalid)?;
                    }
                }
                Record::Abort(abort) => {
                    check_entry(
                        snapshot,
                        origin,
                        allocations,
                        mixed,
                        abort.tx,
                        abort.window,
                        abort.key,
                        abort.digest,
                        Terminal::Aborted(abort.reason),
                        g,
                        cancel,
                    )?;
                    terminals = terminals.checked_add(1).ok_or_else(invalid)?;
                }
                _ => {}
            }
            if origin == coverage {
                if !matches!(
                    r.record(),
                    Record::Reservation(_) | Record::Commit(_) | Record::Abort(_) | Record::End(_)
                ) {
                    return Err(invalid());
                }
                seen_cut = true;
            }
        }
    }
    if !seen_cut
        || commit_position != snapshot.position()
        || allocations != snapshot.allocations().len()
        || terminals != snapshot.outcomes().len()
        || snapshot.highwater()
            != u128::try_from(allocations)
                .map_err(|_| invalid())?
                .checked_add(1)
                .ok_or_else(invalid)?
    {
        return Err(invalid());
    }
    Ok(())
}

/// First complete-history materialization scope retains every committed
/// mutation, including tombstones. Typed row/descriptor meaning and actual
/// native immutable ownership remain separate authorities.
#[derive(Clone, Copy)]
struct VersionFact<'b> {
    tenant: [u8; 16],
    object: [u8; 16],
    position: u64,
    key: &'b [u8],
    kind: u8,
    value: &'b [u8],
    seen: bool,
    created: Option<[u8; 16]>,
}
const CATALOG: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

#[allow(clippy::too_many_arguments)] // separate observed scan/commit, captured scope and checked grant
fn committed_mutations<'b>(
    snapshot: &OutcomeSnapshot<'_, '_>,
    scan: &SegmentScan<'b, '_>,
    commit: samueldb_wal::Commit,
    begin: samueldb_wal::Begin<'b>,
    facts: &mut samueldb_resource::ChargedBuffer<'_, Vec<VersionFact<'b>>>,
    catalog: &mut u64,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<()> {
    if begin.catalog_epoch != *catalog {
        return Err(invalid());
    }
    let first = usize::try_from(commit.first).map_err(|_| invalid())?;
    let last = usize::try_from(commit.last).map_err(|_| invalid())?;
    let mut creates = 0_u64;
    for checked in scan.records().get(first..=last).ok_or_else(invalid)? {
        step(g, cancel, 1)?;
        let Record::Mutation(m) = checked.record() else {
            continue;
        };
        let key = begin.key.ok_or_else(invalid)?;
        if !matches!(m.value_kind, 0 | 1) {
            return Err(invalid());
        }
        let mut created = None;
        if m.object == CATALOG {
            if key.kind != "d1c.create"
                || m.kind != 1
                || m.old_position.is_some()
                || m.value_kind != 1
            {
                return Err(invalid());
            }
            let id = samueldb_storage_api::verify_cv1_atom(m.key, Some(7), g, cancel)?;
            let id: [u8; 16] = id.try_into().map_err(|_| invalid())?;
            let mut found = false;
            for x in snapshot.allocations() {
                step(g, cancel, 1)?;
                let r = x.reservation;
                if r.tx == commit.tx {
                    for len in [
                        r.key.kind.len(),
                        r.key.key.len(),
                        key.kind.len(),
                        key.key.len(),
                    ] {
                        step(g, cancel, n64(len)?)?;
                    }
                    if r.object != id
                        || r.key != key
                        || r.digest != commit.digest
                        || r.window != begin.window
                    {
                        return Err(invalid());
                    }
                    found = true;
                }
            }
            if !found {
                return Err(invalid());
            }
            creates = creates.checked_add(1).ok_or_else(invalid)?;
            if creates != 1 {
                return Err(invalid());
            }
            created = Some(id);
        } else {
            let mut found = false;
            for prior in facts.as_slice() {
                step(g, cancel, 1)?;
                if prior.tenant == key.tenant
                    && prior.created == Some(m.object)
                    && prior.position < commit.position
                {
                    found = true;
                }
            }
            if !found {
                return Err(invalid());
            }
        }
        for prior in facts.as_slice() {
            step(g, cancel, 1)?;
            if prior.tenant == key.tenant
                && prior.object == m.object
                && prior.position == commit.position
            {
                step(
                    g,
                    cancel,
                    n64(prior.key.len())?
                        .checked_add(n64(m.key.len())?)
                        .ok_or_else(invalid)?,
                )?;
                if prior.key == m.key {
                    return Err(invalid());
                }
            }
        }
        crate::push(
            facts,
            VersionFact {
                tenant: key.tenant,
                object: m.object,
                position: commit.position,
                key: m.key,
                kind: m.value_kind,
                value: m.value,
                seen: false,
                created,
            },
        )?;
    }
    *catalog = catalog.checked_add(creates).ok_or_else(invalid)?;
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn coherent_segment_versions(
    manifest: &Manifest<'_, '_>,
    snapshot: Option<&OutcomeSnapshot<'_, '_>>,
    sealed: &[&SegmentScan<'_, '_>],
    active: &SegmentScan<'_, '_>,
    objects: &[crate::coordinator::ObjectBytes<'_>],
    require_order: bool,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<()> {
    use crate::Cursor;
    // No source for expiry/compaction/ChunkRef proof in first qualifying cell.
    if manifest.objects().iter().any(|o| o.kind == 3) {
        return Err(invalid());
    }
    let Some(snapshot) = snapshot else {
        if !objects.is_empty() {
            return Err(invalid());
        }
        return Ok(());
    };
    let mut upper = 0_u64;
    for scan in sealed.iter().copied().chain(core::iter::once(active)) {
        step(g, cancel, 1)?;
        upper = upper
            .checked_add(n64(scan.records().len())?)
            .ok_or_else(invalid)?;
    }
    let mut facts = g.try_retained_vector::<VersionFact>(upper)?;
    let mut catalog = 0_u64;
    let mut reached = false;
    // No record after the inclusive checkpoint cut participates in its state.
    for scan in sealed.iter().copied().chain(core::iter::once(active)) {
        for r in scan.records() {
            step(g, cancel, 1)?;
            if reached {
                continue;
            }
            if let Record::Commit(commit) = r.record() {
                let begin = scan
                    .records()
                    .get(usize::try_from(commit.first).map_err(|_| invalid())?)
                    .ok_or_else(invalid)?;
                let Record::Begin(begin) = begin.record() else {
                    return Err(invalid());
                };
                committed_mutations(
                    snapshot,
                    scan,
                    commit,
                    begin,
                    &mut facts,
                    &mut catalog,
                    g,
                    cancel,
                )?;
            }
            if (WalCoordinate {
                pair: pair(scan),
                ordinal: r.ordinal(),
            }) == snapshot.coverage()
            {
                reached = true;
            }
        }
    }
    if !reached || catalog != manifest.catalog_epoch() {
        return Err(invalid());
    }
    // Stage only exact segment bytes verified by check_object() before this
    // pass. Require every observed member to match one original committed
    // mutation and every original mutation to be represented exactly once.
    for member in objects {
        let mut pos = 64_usize;
        let mut ordinal = 0_u64;
        let mut prior = None::<(u8, [u8; 16], [u8; 16], &[u8], u64)>;
        while pos < member.bytes.len() {
            step(g, cancel, 16)?;
            let prefix = member
                .bytes
                .get(pos..pos.checked_add(16).ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            let n = usize::try_from(u32::from_le_bytes(
                prefix[4..8].try_into().map_err(|_| invalid())?,
            ))
            .map_err(|_| invalid())?;
            let end = pos
                .checked_add(20)
                .and_then(|x| x.checked_add(n))
                .ok_or_else(invalid)?;
            let frame = samueldb_storage_api::verify_f1_frame(
                samueldb_storage_api::FileKind::Segment,
                ordinal,
                member.bytes.get(pos..end).ok_or_else(invalid)?,
                g,
                cancel,
            )?;
            let mut r = Cursor::new(frame.payload());
            let class = r.u8(g, cancel)?;
            let tenant = r.id(g, cancel)?;
            let object = r.id(g, cancel)?;
            let position = r.u64(g, cancel)?;
            let key = r.lp(g, cancel)?;
            let kind = r.u8(g, cancel)?;
            let value = r.lp(g, cancel)?;
            r.end()?;
            if class != if object == CATALOG { 2 } else { 1 } {
                return Err(invalid());
            }
            let order = (class, tenant, object, key, position);
            if require_order {
                if let Some(old) = prior {
                    step(
                        g,
                        cancel,
                        n64(old.3.len())?
                            .checked_add(n64(key.len())?)
                            .ok_or_else(invalid)?,
                    )?;
                    if old >= order {
                        return Err(invalid());
                    }
                }
                prior = Some(order);
            }
            if position == 0 || position > snapshot.position() {
                return Err(invalid());
            }
            let mut match_index = None;
            for (i, x) in facts.as_slice().iter().enumerate() {
                step(g, cancel, 1)?;
                if x.tenant == tenant
                    && x.object == object
                    && x.position == position
                    && x.kind == kind
                {
                    for width in [x.key.len(), x.value.len(), key.len(), value.len()] {
                        step(g, cancel, n64(width)?)?;
                    }
                    if x.key == key && x.value == value {
                        if x.seen || match_index.is_some() {
                            return Err(invalid());
                        }
                        match_index = Some(i);
                    }
                }
            }
            facts.as_mut_slice()[match_index.ok_or_else(invalid)?].seen = true;
            ordinal = ordinal.checked_add(1).ok_or_else(invalid)?;
            pos = end;
        }
        if ordinal == 0 {
            return Err(invalid());
        }
    }
    for f in facts.as_slice() {
        step(g, cancel, 1)?;
        if !f.seen {
            return Err(invalid());
        }
    }
    facts.release_checked()
}

/// Selected allocation-only historical facts. No row-only outcome ledger is
/// inferred: the reservation high-water is distinct from terminal counts.
#[derive(Clone, Copy)]
pub enum SelectedAllocationOutcome<'b> {
    Committed { position: u64, descriptor: &'b [u8] },
    Aborted { reason: u8 },
    Unknown,
}
pub struct SelectedAllocation<'b> {
    original: samueldb_wal::Reservation<'b>,
    outcome: SelectedAllocationOutcome<'b>,
}
impl<'b> SelectedAllocation<'b> {
    pub fn object(&self) -> [u8; 16] {
        self.original.object
    }
    pub fn outcome(&self) -> SelectedAllocationOutcome<'b> {
        self.outcome
    }
}
/// Inert selected canonical history over the exact borrowed scans; no
/// authority to issue identifiers, read live records or publish roots.
pub struct SelectedCreateHistory<'b, 'a> {
    allocations: samueldb_resource::ChargedBuffer<'a, Vec<SelectedAllocation<'b>>>,
    high_water: u128,
    frontier: u64,
    epoch: u64,
    committed: u64,
    aborted: u64,
    unknown: u64,
}
impl<'b, 'a> SelectedCreateHistory<'b, 'a> {
    pub const fn high_water(&self) -> u128 {
        self.high_water
    }
    pub const fn frontier(&self) -> u64 {
        self.frontier
    }
    pub const fn catalog_epoch(&self) -> u64 {
        self.epoch
    }
    pub const fn committed(&self) -> u64 {
        self.committed
    }
    pub const fn aborted(&self) -> u64 {
        self.aborted
    }
    pub const fn unknown(&self) -> u64 {
        self.unknown
    }
    pub fn allocations(&self) -> &[SelectedAllocation<'b>] {
        self.allocations.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.allocations.release_checked()
    }
}
fn exact_key(
    a: OperationKey<'_>,
    b: OperationKey<'_>,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<bool> {
    for len in [a.kind.len(), a.key.len(), b.kind.len(), b.key.len()] {
        step(g, c, n64(len)?)?;
    }
    Ok(a == b)
}
pub(crate) fn selected_create_history<'s, 'b: 's, 'a: 's>(
    store: [u8; 16],
    scans: impl Iterator<Item = &'s SegmentScan<'b, 'a>> + Clone,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<SelectedCreateHistory<'b, 'a>> {
    let mut upper = 0u64;
    for scan in scans.clone() {
        step(g, c, 1)?;
        upper = upper
            .checked_add(n64(scan.records().len())?)
            .ok_or_else(invalid)?;
    }
    let mut allocations = g.try_retained_vector::<SelectedAllocation>(upper)?;
    let result = (|| {
        let mut high_water = 1u128;
        let mut frontier = 0u64;
        let mut epoch = 0u64;
        let mut committed = 0u64;
        let mut aborted = 0u64;
        let mut unknown = 0u64;
        for scan in scans {
            step(g, c, 1)?;
            if !scan.same_ledger(g)
                || !scan.complete()
                || scan.has_open_batch()
                || scan.context().store != store
                || scan.context().previous_commit != frontier
            {
                return Err(invalid());
            }
            let mut at = 0usize;
            let records = scan.records();
            while at < records.len() {
                step(g, c, 1)?;
                let record = &records[at];
                if matches!(record.record(), Record::End(_)) {
                    if !scan.sealed() || at.checked_add(1) != Some(records.len()) {
                        return Err(invalid());
                    }
                    at = records.len();
                    continue;
                }
                let Record::Reservation(res) = record.record() else {
                    return Err(invalid());
                };
                if res.store != store
                    || res.key.tenant != store
                    || res.key.kind != "d1c.create"
                    || res.window != 1
                {
                    return Err(invalid());
                }
                high_water = high_water.checked_add(1).ok_or_else(invalid)?;
                if u128::from_be_bytes(res.object) != high_water {
                    return Err(invalid());
                }
                for prior in allocations.as_slice() {
                    step(g, c, 1)?;
                    if prior.original.tx == res.tx
                        || (prior.original.window == res.window
                            && exact_key(prior.original.key, res.key, g, c)?)
                    {
                        return Err(invalid());
                    }
                }
                at = at.checked_add(1).ok_or_else(invalid)?;
                let outcome = match records.get(at).map(|x| x.record()) {
                    Some(Record::Begin(_)) => {
                        let terminal_index = at.checked_add(2).ok_or_else(invalid)?;
                        let terminal = records.get(terminal_index).ok_or_else(invalid)?;
                        let (original, begin, m, commit) =
                            samueldb_wal::verify_historical_create(scan, terminal.ordinal(), g, c)?;
                        if !exact_key(original.key, res.key, g, c)?
                            || original.store != res.store
                            || original.tx != res.tx
                            || original.object != res.object
                            || original.window != res.window
                            || original.digest != res.digest
                            || begin.snapshot != frontier
                            || begin.catalog_epoch != epoch
                            || commit.position != frontier.checked_add(1).ok_or_else(invalid)?
                        {
                            return Err(invalid());
                        }
                        let descriptor =
                            samueldb_storage_api::decode_d1c_descriptor(m.value, g, c)?;
                        let next_epoch = epoch.checked_add(1).ok_or_else(invalid)?;
                        if descriptor.epoch() != next_epoch {
                            return Err(invalid());
                        }
                        // Catalog name uniqueness over all previously committed
                        // descriptors; unknown/aborted reservations own no name.
                        for prior in allocations.as_slice() {
                            step(g, c, 1)?;
                            if let SelectedAllocationOutcome::Committed {
                                descriptor: old, ..
                            } = prior.outcome
                            {
                                let old = samueldb_storage_api::decode_d1c_descriptor(old, g, c)?;
                                step(
                                    g,
                                    c,
                                    n64(old.name().len())?
                                        .checked_add(n64(descriptor.name().len())?)
                                        .ok_or_else(invalid)?,
                                )?;
                                if old.name() == descriptor.name() {
                                    return Err(invalid());
                                }
                            }
                        }
                        frontier = commit.position;
                        epoch = next_epoch;
                        committed = committed.checked_add(1).ok_or_else(invalid)?;
                        at = terminal_index.checked_add(1).ok_or_else(invalid)?;
                        SelectedAllocationOutcome::Committed {
                            position: frontier,
                            descriptor: m.value,
                        }
                    }
                    Some(Record::Abort(abort)) => {
                        if abort.tx != res.tx
                            || abort.digest != res.digest
                            || abort.window != res.window
                            || abort.begin.is_some()
                            || !exact_key(abort.key, res.key, g, c)?
                        {
                            return Err(invalid());
                        }
                        aborted = aborted.checked_add(1).ok_or_else(invalid)?;
                        at = at.checked_add(1).ok_or_else(invalid)?;
                        SelectedAllocationOutcome::Aborted {
                            reason: abort.reason,
                        }
                    }
                    None | Some(Record::Reservation(_) | Record::End(_)) => {
                        unknown = unknown.checked_add(1).ok_or_else(invalid)?;
                        SelectedAllocationOutcome::Unknown
                    }
                    _ => return Err(invalid()),
                };
                crate::push(
                    &mut allocations,
                    SelectedAllocation {
                        original: res,
                        outcome,
                    },
                )?;
            }
            if scan.last_commit() != frontier {
                return Err(invalid());
            }
        }
        if u128::from(committed) + u128::from(aborted) + u128::from(unknown) != high_water - 1 {
            return Err(invalid());
        }
        Ok((high_water, frontier, epoch, committed, aborted, unknown))
    })();
    let (high_water, frontier, epoch, committed, aborted, unknown) = match result {
        Ok(x) => x,
        Err(e) => {
            allocations.release_checked()?;
            return Err(e);
        }
    };
    Ok(SelectedCreateHistory {
        allocations,
        high_water,
        frontier,
        epoch,
        committed,
        aborted,
        unknown,
    })
}

/// One independently accounted original operation. A row operation never owns an allocation.
#[derive(Clone, Copy)]
pub enum MixedOutcome<'b> {
    Created { position: u64, descriptor: &'b [u8] },
    Written { position: u64 },
    Aborted { reason: u8 },
    Unknown,
}
pub struct MixedOperation<'b> {
    tx: [u8; 16],
    key: OperationKey<'b>,
    #[cfg(feature = "archive-typed-fixture")]
    window: u64,
    #[cfg(feature = "archive-typed-fixture")]
    original_digest: [u8; 32],
    #[cfg(feature = "archive-typed-fixture")]
    origin: WalCoordinate,
    object: Option<[u8; 16]>,
    outcome: MixedOutcome<'b>,
    terminal: Option<WalCoordinate>,
    row_start: usize,
    row_end: usize,
}
impl<'b> MixedOperation<'b> {
    #[cfg(feature = "archive-typed-fixture")]
    pub fn tx(&self) -> [u8; 16] {
        self.tx
    }
    #[cfg(feature = "archive-typed-fixture")]
    pub fn original_key(&self) -> OperationKey<'b> {
        self.key
    }
    #[cfg(feature = "archive-typed-fixture")]
    pub fn original_digest(&self) -> [u8; 32] {
        self.original_digest
    }
    #[cfg(feature = "archive-typed-fixture")]
    pub fn window(&self) -> u64 {
        self.window
    }
    #[cfg(feature = "archive-typed-fixture")]
    pub fn origin(&self) -> WalCoordinate {
        self.origin
    }
    pub fn object(&self) -> Option<[u8; 16]> {
        self.object
    }
    pub fn outcome(&self) -> MixedOutcome<'b> {
        self.outcome
    }
    pub fn terminal(&self) -> Option<WalCoordinate> {
        self.terminal
    }
    pub fn is_create(&self) -> bool {
        self.object.is_some()
    }
}
/// Exact retained historical row effect, not an installed model or a live read.
#[derive(Clone, Copy)]
pub struct HistoricalRow<'b> {
    pub object: [u8; 16],
    pub key: &'b [u8],
    pub position: u64,
    pub value: Option<&'b [u8]>,
}
/// Original checked committed descriptor at a historical data cut.
#[derive(Clone, Copy)]
pub struct HistoricalDescriptor<'b> {
    pub object: [u8; 16],
    pub created_at: u64,
    pub epoch: u64,
    pub terminal: WalCoordinate,
    pub bytes: &'b [u8],
}
/// Complete present catalog descriptors at the selected data cut, in original
/// monotonic object-creation order. No installed catalog or query authority.
pub struct HistoricalCatalog<'b, 'a> {
    rows: samueldb_resource::ChargedBuffer<'a, Vec<HistoricalDescriptor<'b>>>,
    epoch: u64,
}
impl<'b, 'a> HistoricalCatalog<'b, 'a> {
    pub fn descriptors(&self) -> &[HistoricalDescriptor<'b>] {
        self.rows.as_slice()
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows.release_checked()
    }
}
/// Live-only complete historical members in canonical physical key-byte order.
/// This is deliberately not a logically ordered typed query range.
pub struct HistoricalInventory<'b, 'a> {
    descriptor: HistoricalDescriptor<'b>,
    frontier: u64,
    rows: samueldb_resource::ChargedBuffer<'a, Vec<HistoricalRow<'b>>>,
}
impl<'b, 'a> HistoricalInventory<'b, 'a> {
    pub fn descriptor(&self) -> HistoricalDescriptor<'b> {
        self.descriptor
    }
    pub fn frontier(&self) -> u64 {
        self.frontier
    }
    pub fn members(&self) -> &[HistoricalRow<'b>] {
        self.rows.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows.release_checked()
    }
}
pub struct SelectedMixedHistory<'b, 'a> {
    operations: samueldb_resource::ChargedBuffer<'a, Vec<MixedOperation<'b>>>,
    rows: samueldb_resource::ChargedBuffer<'a, Vec<HistoricalRow<'b>>>,
    high_water: u128,
    frontier: u64,
    epoch: u64,
    physical: Option<WalCoordinate>,
}
impl<'b, 'a> SelectedMixedHistory<'b, 'a> {
    #[cfg(feature = "archive-typed-fixture")]
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.operations.same_ledger(g) && self.rows.same_ledger(g)
    }
    pub fn operations(&self) -> &[MixedOperation<'b>] {
        self.operations.as_slice()
    }
    pub fn rows(&self) -> &[HistoricalRow<'b>] {
        self.rows.as_slice()
    }
    /// Whole selected row batch at the operation's exact terminal; no
    /// intermediate mutation state is exposed. Non-row outcomes own no rows.
    pub fn rows_for_operation(&self, index: usize) -> Option<&[HistoricalRow<'b>]> {
        let op = self.operations.as_slice().get(index)?;
        self.rows.as_slice().get(op.row_start..op.row_end)
    }
    /// Select the descriptor only from earlier committed create history.
    /// This profile has immutable create-only catalog descriptors; no
    /// schema rewrite, drop, current-catalog substitution or retention inference.
    pub fn descriptor_at(
        &self,
        object: [u8; 16],
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<HistoricalDescriptor<'b>>> {
        if !self.operations.same_ledger(g)
            || !self.rows.same_ledger(g)
            || frontier > self.frontier
            || u128::from_be_bytes(object) < 2
        {
            return Err(invalid());
        }
        let mut found = None;
        for op in self.operations.as_slice() {
            step(g, c, 1)?;
            if op.object == Some(object) {
                if let MixedOutcome::Created {
                    position,
                    descriptor,
                } = op.outcome
                {
                    if position <= frontier {
                        if found.is_some() {
                            return Err(invalid());
                        }
                        let view = samueldb_storage_api::decode_d1c_descriptor(descriptor, g, c)?;
                        found = Some(HistoricalDescriptor {
                            object,
                            created_at: position,
                            epoch: view.epoch(),
                            terminal: op.terminal.ok_or_else(invalid)?,
                            bytes: descriptor,
                        });
                    }
                }
            }
        }
        step(g, c, 0)?;
        Ok(found)
    }
    /// Complete immutable catalog prefix with independent epoch check.
    pub fn catalog_at(
        &self,
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoricalCatalog<'b, 'a>> {
        if !self.operations.same_ledger(g) || !self.rows.same_ledger(g) || frontier > self.frontier
        {
            return Err(invalid());
        }
        let mut rows = g.try_retained_vector(n64(self.operations.as_slice().len())?)?;
        let result = (|| {
            let mut epoch = 0u64;
            for op in self.operations.as_slice() {
                step(g, c, 1)?;
                if let (
                    Some(object),
                    MixedOutcome::Created {
                        position,
                        descriptor,
                    },
                ) = (op.object, op.outcome)
                {
                    if position > frontier {
                        continue;
                    }
                    epoch = epoch.checked_add(1).ok_or_else(invalid)?;
                    let view = samueldb_storage_api::decode_d1c_descriptor(descriptor, g, c)?;
                    if view.epoch() != epoch {
                        return Err(invalid());
                    }
                    crate::push(
                        &mut rows,
                        HistoricalDescriptor {
                            object,
                            created_at: position,
                            epoch,
                            terminal: op.terminal.ok_or_else(invalid)?,
                            bytes: descriptor,
                        },
                    )?;
                }
            }
            step(g, c, 0)?;
            Ok(epoch)
        })();
        match result {
            Ok(epoch) => Ok(HistoricalCatalog { rows, epoch }),
            Err(e) => {
                rows.release_checked()?;
                Err(e)
            }
        }
    }
    /// Match one exact historical descriptor name as stored, without
    /// normalization, fallback, or inspection of future names.
    pub fn descriptor_named_at(
        &self,
        name: &str,
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<HistoricalDescriptor<'b>>> {
        if name.is_empty() {
            return Err(invalid());
        }
        g.check_input_bytes(n64(name.len())?)?;
        let catalog = self.catalog_at(frontier, g, c)?;
        let result = (|| {
            let mut found = None;
            for descriptor in catalog.descriptors() {
                step(g, c, 1)?;
                let view = samueldb_storage_api::decode_d1c_descriptor(descriptor.bytes, g, c)?;
                step(
                    g,
                    c,
                    n64(name.len())?
                        .checked_add(n64(view.name().len())?)
                        .ok_or_else(invalid)?,
                )?;
                if view.name() == name && found.replace(*descriptor).is_some() {
                    return Err(invalid());
                }
            }
            step(g, c, 0)?;
            Ok(found)
        })();
        catalog.release_checked()?;
        result
    }
    /// Complete latest live version inventory. Tombstones hide earlier values;
    /// future versions do not affect visible membership. Output only inert
    /// borrowed bytes under the same charged grant, physically sorted.
    pub fn live_inventory_at(
        &self,
        object: [u8; 16],
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<HistoricalInventory<'b, 'a>>> {
        let Some(descriptor) = self.descriptor_at(object, frontier, g, c)? else {
            return Ok(None);
        };
        let view = samueldb_storage_api::decode_d1c_descriptor(descriptor.bytes, g, c)?;
        let history = self.rows.as_slice();
        let mut rows = g.try_retained_vector(n64(history.len())?)?;
        let result = (|| {
            for (i, row) in history.iter().enumerate() {
                step(g, c, 1)?;
                if row.object != object || row.position > frontier || row.value.is_none() {
                    continue;
                }
                let mut latest = true;
                let next = i.checked_add(1).ok_or_else(invalid)?;
                for later in history.get(next..).ok_or_else(invalid)? {
                    step(g, c, 1)?;
                    if later.object == object && later.position <= frontier {
                        step(
                            g,
                            c,
                            n64(later.key.len())?
                                .checked_add(n64(row.key.len())?)
                                .ok_or_else(invalid)?,
                        )?;
                        if later.key == row.key {
                            latest = false;
                            break;
                        }
                    }
                }
                if !latest {
                    continue;
                }
                samueldb_storage_api::validate_d1c_record(
                    &view,
                    row.key,
                    row.value.ok_or_else(invalid)?,
                    g,
                    c,
                )?;
                crate::push(&mut rows, *row)?;
                let mut at = rows.as_slice().len().checked_sub(1).ok_or_else(invalid)?;
                while at > 0 {
                    let previous = at - 1;
                    let prior = rows.as_slice()[previous].key;
                    let key = rows.as_slice()[at].key;
                    step(
                        g,
                        c,
                        n64(prior.len())?
                            .checked_add(n64(key.len())?)
                            .ok_or_else(invalid)?,
                    )?;
                    match prior.cmp(key) {
                        core::cmp::Ordering::Less => break,
                        core::cmp::Ordering::Equal => return Err(invalid()),
                        core::cmp::Ordering::Greater => {
                            rows.as_mut_slice().swap(previous, at);
                            at = previous;
                        }
                    }
                }
            }
            step(g, c, 0)?;
            Ok(())
        })();
        match result {
            Ok(()) => Ok(Some(HistoricalInventory {
                descriptor,
                frontier,
                rows,
            })),
            Err(e) => {
                rows.release_checked()?;
                Err(e)
            }
        }
    }
    /// Inert exact historical projection; NotCreated/unqualified key/cut is
    /// refusal, never false absence. Some(row) may be a retained tombstone.
    pub fn row_at(
        &self,
        object: [u8; 16],
        key: &[u8],
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<HistoricalRow<'b>>> {
        let descriptor = self
            .descriptor_at(object, frontier, g, c)?
            .ok_or_else(invalid)?;
        let view = samueldb_storage_api::decode_d1c_descriptor(descriptor.bytes, g, c)?;
        samueldb_storage_api::validate_d1c_key(&view, key, g, c)?;
        for row in self.rows.as_slice().iter().rev() {
            step(g, c, 1)?;
            if row.object == object && row.position <= frontier {
                step(
                    g,
                    c,
                    n64(row.key.len())?
                        .checked_add(n64(key.len())?)
                        .ok_or_else(invalid)?,
                )?;
                if row.key == key {
                    step(g, c, 0)?;
                    return Ok(Some(*row));
                }
            }
        }
        step(g, c, 0)?;
        Ok(None)
    }
    pub fn high_water(&self) -> u128 {
        self.high_water
    }
    pub fn frontier(&self) -> u64 {
        self.frontier
    }
    pub fn catalog_epoch(&self) -> u64 {
        self.epoch
    }
    pub fn physical(&self) -> Option<WalCoordinate> {
        self.physical
    }
    pub fn release_checked(self) -> Result<()> {
        self.operations
            .release_checked()
            .and(self.rows.release_checked())
    }
}
type HistoryBuffer<'b, 'a> = samueldb_resource::ChargedBuffer<'a, Vec<MixedOperation<'b>>>;
type RowBuffer<'b, 'a> = samueldb_resource::ChargedBuffer<'a, Vec<HistoricalRow<'b>>>;
fn distinct_operation(
    ops: &[MixedOperation<'_>],
    tx: [u8; 16],
    key: OperationKey<'_>,
    store: [u8; 16],
    window: u64,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    if window != 1 || key.tenant != store {
        return Err(invalid());
    }
    for prior in ops {
        step(g, c, 1)?;
        if prior.tx == tx || exact_key(prior.key, key, g, c)? {
            return Err(invalid());
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn check_row_commit<'b, 'a>(
    scan: &SegmentScan<'b, 'a>,
    terminal: &samueldb_wal::CheckedRecord<'b>,
    begin: samueldb_wal::Begin<'b>,
    frontier: u64,
    epoch: u64,
    ops: &HistoryBuffer<'b, 'a>,
    rows: &mut RowBuffer<'b, 'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<samueldb_wal::Commit> {
    use samueldb_storage_api::{decode_d1c_descriptor, D1cObjectDescriptor};
    let mut views = g.try_retained_vector(n64(ops.as_slice().len())?)?;
    let filled = (|| {
        for op in ops.as_slice() {
            step(g, c, 1)?;
            if let (Some(id), MixedOutcome::Created { descriptor, .. }) = (op.object, op.outcome) {
                crate::push(&mut views, (id, decode_d1c_descriptor(descriptor, g, c)?))?;
            }
        }
        Ok(())
    })();
    if let Err(e) = filled {
        views.release_checked()?;
        return Err(e);
    }
    let mut bindings = match g.try_retained_vector(n64(views.as_slice().len())?) {
        Ok(v) => v,
        Err(e) => {
            views.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| {
        for (id, view) in views.as_slice() {
            step(g, c, 1)?;
            crate::push(
                &mut bindings,
                D1cObjectDescriptor {
                    object_id: *id,
                    descriptor: view,
                },
            )?;
        }
        samueldb_wal::verify_historical_row(scan, terminal.ordinal(), bindings.as_slice(), g, c)
    })();
    bindings.release_checked().and(views.release_checked())?;
    let (original, commit) = result?;
    if original != begin
        || begin.snapshot != frontier
        || begin.catalog_epoch != epoch
        || commit.position != frontier.checked_add(1).ok_or_else(invalid)?
    {
        return Err(invalid());
    }
    let first =
        usize::try_from(commit.first.checked_add(1).ok_or_else(invalid)?).map_err(|_| invalid())?;
    let last = usize::try_from(commit.last).map_err(|_| invalid())?;
    let batch = scan.records().get(first..=last).ok_or_else(invalid)?;
    if n64(batch.len())? != u64::from(commit.count).checked_sub(1).ok_or_else(invalid)? {
        return Err(invalid());
    }
    // The entire batch must validate against the same pre-commit row root.
    // The history is private and discarded on any failure, including push
    // or cancellation in the second pass.
    for rec in batch {
        step(g, c, 1)?;
        let Record::Mutation(m) = rec.record() else {
            return Err(invalid());
        };
        let mut expected = None;
        let mut previous_value = None;
        for prior in rows.as_slice().iter().rev() {
            step(g, c, 1)?;
            if prior.object == m.object && prior.position <= frontier {
                step(
                    g,
                    c,
                    n64(prior.key.len())?
                        .checked_add(n64(m.key.len())?)
                        .ok_or_else(invalid)?,
                )?;
                if prior.key == m.key {
                    expected = prior.value.map(|_| prior.position);
                    previous_value = prior.value;
                    break;
                }
            }
        }
        if m.old_position != expected {
            return Err(invalid());
        }
        // Both the prior retained row and new Put have already passed the
        // same immutable descriptor owner and canonical encoding checks.
        // Exact canonical bytes therefore identify the same typed row.
        // Doc72 requires no-effect entries to be omitted before a commit;
        // recovery cannot silently accept an impossible live mutation.
        match (m.kind, m.value_kind, previous_value) {
            (1, 1, Some(previous)) => {
                step(
                    g,
                    c,
                    n64(previous.len())?
                        .checked_add(n64(m.value.len())?)
                        .ok_or_else(invalid)?,
                )?;
                if previous == m.value {
                    return Err(invalid());
                }
            }
            (2, 0, None) => return Err(invalid()),
            _ => {}
        }
    }
    for rec in batch {
        step(g, c, 1)?;
        let Record::Mutation(m) = rec.record() else {
            return Err(invalid());
        };
        let value = match (m.kind, m.value_kind) {
            (1, 1) => Some(m.value),
            (2, 0) if m.value.is_empty() => None,
            _ => return Err(invalid()),
        };
        crate::push(
            rows,
            HistoricalRow {
                object: m.object,
                key: m.key,
                position: commit.position,
                value,
            },
        )?;
    }
    Ok(commit)
}
pub(crate) fn selected_mixed_history<'s, 'b: 's, 'a: 's>(
    store: [u8; 16],
    scans: impl Iterator<Item = &'s SegmentScan<'b, 'a>> + Clone,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<SelectedMixedHistory<'b, 'a>> {
    let mut upper = 0u64;
    for scan in scans.clone() {
        step(g, c, 1)?;
        upper = upper
            .checked_add(n64(scan.records().len())?)
            .ok_or_else(invalid)?;
    }
    let operations = g.try_retained_vector(upper)?;
    let rows = match g.try_retained_vector(upper) {
        Ok(v) => v,
        Err(e) => {
            operations.release_checked()?;
            return Err(e);
        }
    };
    let mut history = SelectedMixedHistory {
        operations,
        rows,
        high_water: 1,
        frontier: 0,
        epoch: 0,
        physical: None,
    };
    let result = (|| {
        for scan in scans {
            if !scan.same_ledger(g)
                || !scan.complete()
                || scan.has_open_batch()
                || scan.context().store != store
                || scan.context().previous_commit != history.frontier
            {
                return Err(invalid());
            }
            let mut at = 0usize;
            let records = scan.records();
            while at < records.len() {
                step(g, c, 1)?;
                let record = &records[at];
                let next = at.checked_add(1).ok_or_else(invalid)?;
                let row_start = history.rows.as_slice().len();
                let (mut op, last) = match record.record() {
                    Record::End(_) if scan.sealed() && next == records.len() => {
                        history.physical = Some(WalCoordinate {
                            pair: pair(scan),
                            ordinal: record.ordinal(),
                        });
                        at = next;
                        continue;
                    }
                    Record::Reservation(res) => {
                        distinct_operation(
                            history.operations.as_slice(),
                            res.tx,
                            res.key,
                            store,
                            res.window,
                            g,
                            c,
                        )?;
                        if res.store != store || res.key.kind != "d1c.create" {
                            return Err(invalid());
                        }
                        history.high_water =
                            history.high_water.checked_add(1).ok_or_else(invalid)?;
                        if res.object != history.high_water.to_be_bytes() {
                            return Err(invalid());
                        }
                        let (outcome, last) = match records.get(next).map(|x| x.record()) {
                            Some(Record::Begin(_)) => {
                                let index = next.checked_add(2).ok_or_else(invalid)?;
                                let terminal = records.get(index).ok_or_else(invalid)?;
                                let (original, begin, m, commit) =
                                    samueldb_wal::verify_historical_create(
                                        scan,
                                        terminal.ordinal(),
                                        g,
                                        c,
                                    )?;
                                if original != res
                                    || begin.snapshot != history.frontier
                                    || begin.catalog_epoch != history.epoch
                                    || commit.position
                                        != history.frontier.checked_add(1).ok_or_else(invalid)?
                                {
                                    return Err(invalid());
                                }
                                let descriptor =
                                    samueldb_storage_api::decode_d1c_descriptor(m.value, g, c)?;
                                let epoch = history.epoch.checked_add(1).ok_or_else(invalid)?;
                                if descriptor.epoch() != epoch {
                                    return Err(invalid());
                                }
                                for prior in history.operations.as_slice() {
                                    step(g, c, 1)?;
                                    if let (
                                        Some(_),
                                        MixedOutcome::Created {
                                            descriptor: old, ..
                                        },
                                    ) = (prior.object, prior.outcome)
                                    {
                                        let old =
                                            samueldb_storage_api::decode_d1c_descriptor(old, g, c)?;
                                        step(
                                            g,
                                            c,
                                            n64(old.name().len())?
                                                .checked_add(n64(descriptor.name().len())?)
                                                .ok_or_else(invalid)?,
                                        )?;
                                        if old.name() == descriptor.name() {
                                            return Err(invalid());
                                        }
                                    }
                                }
                                history.frontier = commit.position;
                                history.epoch = epoch;
                                (
                                    MixedOutcome::Created {
                                        position: commit.position,
                                        descriptor: m.value,
                                    },
                                    index,
                                )
                            }
                            Some(Record::Abort(a)) if a.tx == res.tx => {
                                if a.digest != res.digest
                                    || a.window != res.window
                                    || a.begin.is_some()
                                    || !exact_key(a.key, res.key, g, c)?
                                {
                                    return Err(invalid());
                                }
                                (MixedOutcome::Aborted { reason: a.reason }, next)
                            }
                            None
                            | Some(Record::Reservation(_) | Record::End(_) | Record::Abort(_)) => {
                                (MixedOutcome::Unknown, at)
                            }
                            _ => return Err(invalid()),
                        };
                        (
                            MixedOperation {
                                tx: res.tx,
                                #[cfg(feature = "archive-typed-fixture")]
                                window: res.window,
                                #[cfg(feature = "archive-typed-fixture")]
                                original_digest: res.digest,
                                #[cfg(feature = "archive-typed-fixture")]
                                origin: WalCoordinate {
                                    pair: pair(scan),
                                    ordinal: record.ordinal(),
                                },
                                key: res.key,
                                object: Some(res.object),
                                outcome,
                                terminal: None,
                                row_start,
                                row_end: row_start,
                            },
                            last,
                        )
                    }
                    Record::Begin(begin) => {
                        let key = begin.key.ok_or_else(invalid)?;
                        distinct_operation(
                            history.operations.as_slice(),
                            begin.tx,
                            key,
                            store,
                            begin.window,
                            g,
                            c,
                        )?;
                        if key.kind != "d1c.write" {
                            return Err(invalid());
                        }
                        let mut index = next;
                        while matches!(
                            records.get(index).map(|x| x.record()),
                            Some(Record::Mutation(_))
                        ) {
                            step(g, c, 1)?;
                            index = index.checked_add(1).ok_or_else(invalid)?;
                        }
                        let terminal = records.get(index).ok_or_else(invalid)?;
                        let commit = check_row_commit(
                            scan,
                            terminal,
                            begin,
                            history.frontier,
                            history.epoch,
                            &history.operations,
                            &mut history.rows,
                            g,
                            c,
                        )?;
                        history.frontier = commit.position;
                        (
                            MixedOperation {
                                tx: begin.tx,
                                #[cfg(feature = "archive-typed-fixture")]
                                window: begin.window,
                                #[cfg(feature = "archive-typed-fixture")]
                                original_digest: begin.digest,
                                #[cfg(feature = "archive-typed-fixture")]
                                origin: WalCoordinate {
                                    pair: pair(scan),
                                    ordinal: record.ordinal(),
                                },
                                key,
                                object: None,
                                outcome: MixedOutcome::Written {
                                    position: commit.position,
                                },
                                terminal: None,
                                row_start,
                                row_end: row_start,
                            },
                            index,
                        )
                    }
                    Record::Abort(a) => {
                        distinct_operation(
                            history.operations.as_slice(),
                            a.tx,
                            a.key,
                            store,
                            a.window,
                            g,
                            c,
                        )?;
                        if a.key.kind != "d1c.write" || a.begin.is_some() {
                            return Err(invalid());
                        }
                        (
                            MixedOperation {
                                tx: a.tx,
                                #[cfg(feature = "archive-typed-fixture")]
                                window: a.window,
                                #[cfg(feature = "archive-typed-fixture")]
                                original_digest: a.digest,
                                #[cfg(feature = "archive-typed-fixture")]
                                origin: WalCoordinate {
                                    pair: pair(scan),
                                    ordinal: record.ordinal(),
                                },
                                key: a.key,
                                object: None,
                                outcome: MixedOutcome::Aborted { reason: a.reason },
                                terminal: None,
                                row_start,
                                row_end: row_start,
                            },
                            at,
                        )
                    }
                    _ => return Err(invalid()),
                };
                history.physical = Some(WalCoordinate {
                    pair: pair(scan),
                    ordinal: records[last].ordinal(),
                });
                op.row_end = history.rows.as_slice().len();
                op.terminal = if matches!(op.outcome, MixedOutcome::Unknown) {
                    None
                } else {
                    history.physical
                };
                crate::push(&mut history.operations, op)?;
                at = last.checked_add(1).ok_or_else(invalid)?;
            }
            if scan.last_commit() != history.frontier {
                return Err(invalid());
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        history.release_checked()?;
        return Err(e);
    }
    Ok(history)
}

/// Separate fixture-only semantic backing. It cannot be substituted for
/// MaterializedCutProof or any selected live source evidence.
#[cfg(feature = "archive-typed-fixture")]
pub struct SealedGenesisFixtureHistory<'b, 'a> {
    pub(crate) semantic: SelectedMixedHistory<'b, 'a>,
}
#[cfg(feature = "archive-typed-fixture")]
impl<'b, 'a> SealedGenesisFixtureHistory<'b, 'a> {
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.semantic.same_ledger(g)
    }
    pub fn operations(&self) -> &[MixedOperation<'b>] {
        self.semantic.operations()
    }
    pub fn descriptor_at(
        &self,
        object: [u8; 16],
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<HistoricalDescriptor<'b>>> {
        self.semantic.descriptor_at(object, frontier, g, c)
    }
    pub fn row_at(
        &self,
        object: [u8; 16],
        key: &[u8],
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<HistoricalRow<'b>>> {
        self.semantic.row_at(object, key, frontier, g, c)
    }
    pub fn catalog_at(
        &self,
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoricalCatalog<'b, 'a>> {
        self.semantic.catalog_at(frontier, g, c)
    }
    pub fn live_inventory_at(
        &self,
        object: [u8; 16],
        frontier: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<HistoricalInventory<'b, 'a>>> {
        self.semantic.live_inventory_at(object, frontier, g, c)
    }
    pub fn release_checked(self) -> Result<()> {
        self.semantic.release_checked()
    }
}

/// Independently selected synthetic genesis archive semantics; the source is
/// the nonforgeable structurally checked sealed chain, never arbitrary scans.
/// Only empty genesis ancestry is admitted. This does not attest actual B1
/// publication, authoritative source ancestry or any restored target.
#[cfg(feature = "archive-typed-fixture")]
pub fn verify_sealed_genesis_fixture<'b, 'a>(
    sealed: &samueldb_wal::SealedHistory<'b, 'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<SealedGenesisFixtureHistory<'b, 'a>> {
    let anchor = sealed.anchor();
    step(g, c, 1)?;
    if !sealed.same_ledger(g)
        || anchor.context.previous_commit != 0
        || anchor.context.preceding_sealed_digest != [0; 32]
        || !anchor.prior_sealed_objects.is_empty()
        || sealed.members().is_empty()
    {
        return Err(invalid());
    }
    for member in sealed.members() {
        step(g, c, 1)?;
        if !member.complete() || !member.sealed() || member.has_open_batch() {
            return Err(invalid());
        }
    }
    let semantic = selected_mixed_history(anchor.context.store, sealed.members().iter(), g, c)?;
    if semantic.frontier() != sealed.frontier() {
        semantic.release_checked()?;
        return Err(invalid());
    }
    Ok(SealedGenesisFixtureHistory { semantic })
}

/// Inert selected complete genesis active WAL prefix only. No checkpoint,
/// provider, recovery installation or durable publication authority.
#[cfg(feature = "archive-typed-fixture")]
pub fn verify_genesis_active_fixture<'b, 'a>(
    scan: &SegmentScan<'b, 'a>,
    expected: samueldb_wal::WalContext,
    digest: [u8; 32],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<SelectedMixedHistory<'b, 'a>> {
    step(g, c, 1)?;
    if !scan.same_ledger(g)
        || expected.store == [0; 16]
        || expected.previous_commit != 0
        || expected.preceding_sealed_digest != [0; 32]
        || scan.context() != expected
        || scan.observed_digest() != digest
        || !scan.complete()
        || scan.sealed()
        || scan.has_open_batch()
    {
        return Err(invalid());
    }
    selected_mixed_history(expected.store, core::iter::once(scan), g, c)
}
