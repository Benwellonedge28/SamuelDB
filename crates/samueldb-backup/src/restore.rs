//! Private inert inspection matching a distinct independently expected cut.
//! This result is expressly not a restored data handle or a writer capability.
use crate::*;
pub struct StructuralInspection {
    cut: StructuralCut,
}
impl StructuralInspection {
    pub fn cut(&self) -> StructuralCut {
        self.cut
    }
}
pub fn inspect_exact_target<'a>(
    archive: &H1Archive<'_, 'a>,
    target: StructuralTarget,
    expected: StructuralCut,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<StructuralInspection> {
    let actual = select_structural_cut(archive, target, g, c)?;
    if actual != expected {
        return Err(error(ErrorCode::Denied));
    }
    step(g, c, 1)?;
    Ok(StructuralInspection { cut: actual })
}

#[cfg(feature = "archive-typed-fixture")]
use samueldb_recovery::{
    replay_archive_genesis_fixture, ArchiveFixtureCut, ArchiveFixtureExpected,
    ArchiveFixtureSelection, ArchiveFixtureTarget, ArchiveTypedFixture, HistoricalPoint,
};
#[cfg(feature = "archive-typed-fixture")]
use samueldb_wal::{ArchiveRecordKind, WalLocator};

/// Independently expected immutable fixture facts, not a live source grant.
#[cfg(feature = "archive-typed-fixture")]
pub struct TypedH1Expected<'p> {
    pub store: [u8; 16],
    pub base_footer: [u8; 32],
    pub extent_footer: [u8; 32],
    pub history: ArchiveFixtureExpected<'p>,
}

/// Retains the original checked B1, H1 and fully replayed semantic history.
/// No restore handle, receipt, authorization, or provider enrollment.
#[cfg(feature = "archive-typed-fixture")]
pub struct TypedH1Fixture<'s, 'b, 'a> {
    base: &'s B1Archive<'b, 'a>,
    extent: &'s H1Archive<'b, 'a>,
    semantic: ArchiveTypedFixture<'s, 'b, 'a>,
    store: [u8; 16],
    base_footer: [u8; 32],
    extent_footer: [u8; 32],
}

/// Full genesis replay must succeed before any selected typed cut is returned.
/// A later semantically invalid segment invalidates the complete extent.
#[cfg(feature = "archive-typed-fixture")]
pub fn verify_typed_h1<'s, 'b, 'a>(
    base: &'s BoundSnapshot<'_, 'b, 'a>,
    extent: &'s H1Archive<'b, 'a>,
    expected: TypedH1Expected<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<TypedH1Fixture<'s, 'b, 'a>> {
    let archive = base.archive();
    let cut = archive.cut();
    let anchor = extent.history().anchor();
    step(g, c, 1)?;
    if !archive.same_ledger(g)
        || !extent.history().same_ledger(g)
        || !base.empty_state_checked()
        || base.high_water() != 1
        || base.allocation_count() != 0
        || base.coverage().is_some()
        || cut.generation != 0
        || cut.position != 0
        || cut.catalog_epoch != 0
        || cut.store != expected.store
        || anchor.context.store != expected.store
        || archive.footer() != expected.base_footer
        || extent.base_footer() != expected.base_footer
        || extent.footer() != expected.extent_footer
        || anchor.context.previous_commit != 0
        || anchor.context.preceding_sealed_digest != [0; 32]
        || !anchor.prior_sealed_objects.is_empty()
    {
        return Err(error(ErrorCode::Denied));
    }
    let actual_active = archive
        .members()
        .iter()
        .find(|m| m.kind == 7)
        .ok_or_else(invalid)?;
    step(g, c, 64)?;
    if actual_active.bytes != anchor.active_header
        || actual_active.writer != anchor.context.writer
        || actual_active.object != anchor.context.object
    {
        return Err(error(ErrorCode::Denied));
    }
    let semantic = replay_archive_genesis_fixture(extent.history(), expected.history, g, c)?;
    let fixture = TypedH1Fixture {
        base: archive,
        extent,
        semantic,
        store: expected.store,
        base_footer: expected.base_footer,
        extent_footer: expected.extent_footer,
    };
    if let Err(e) = fixture.recheck(g, c) {
        fixture.release_checked()?;
        return Err(e);
    }
    Ok(fixture)
}

#[cfg(feature = "archive-typed-fixture")]
impl<'s, 'b, 'a> TypedH1Fixture<'s, 'b, 'a> {
    fn recheck(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        step(g, c, 1)?;
        if !self.base.same_ledger(g)
            || !self.extent.history().same_ledger(g)
            || self.base.cut().store != self.store
            || self.base.footer() != self.base_footer
            || self.extent.base_footer() != self.base_footer
            || self.extent.footer() != self.extent_footer
            || self.extent.history().anchor().context.store != self.store
        {
            return Err(error(ErrorCode::Denied));
        }
        self.semantic
            .check_exact_history(self.extent.history(), g, c)
    }
    pub fn release_checked(self) -> Result<()> {
        self.semantic.release_checked()
    }
    pub fn select<'v>(
        &'v self,
        target: StructuralTarget,
        expected_structure: StructuralCut,
        expected_typed: ArchiveFixtureCut,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<TypedH1Selection<'v, 's, 'b, 'a>> {
        self.recheck(g, c)?;
        let structural = select_structural_cut(self.extent, target, g, c)?;
        if structural != expected_structure {
            return Err(error(ErrorCode::Denied));
        }
        let semantic_target = match target {
            StructuralTarget::CommitThrough(pos) => ArchiveFixtureTarget::CommitThrough(pos),
            StructuralTarget::PhysicalThrough(loc) => ArchiveFixtureTarget::PhysicalThrough(loc),
        };
        let semantic = self
            .semantic
            .select(semantic_target, expected_typed, g, c)?;
        let typed = semantic.cut();
        let physical = typed.cut.physical.ok_or_else(invalid)?;
        if structural.store != self.store
            || structural.base_footer != self.base_footer
            || structural.extent_footer != self.extent_footer
            || structural.frontier != typed.cut.frontier
            || structural.high_water != typed.cut.high_water
            || structural.physical.writer != physical.writer
            || structural.physical.locator
                != (WalLocator {
                    object: physical.object,
                    ordinal: physical.ordinal,
                })
            || structural.physical.kind != typed.kind
            || matches!(target, StructuralTarget::CommitThrough(_))
                && typed.kind != ArchiveRecordKind::Commit
        {
            return Err(error(ErrorCode::Denied));
        }
        semantic.check_exact_history(self.extent.history(), g, c)?;
        self.recheck(g, c)?;
        Ok(TypedH1Selection {
            owner: self,
            structural,
            semantic,
        })
    }
}

/// Exactly one selected cut; there is no public access to the unselected full
/// replay through a selected projection.
#[cfg(feature = "archive-typed-fixture")]
pub struct TypedH1Selection<'v, 's, 'b, 'a> {
    owner: &'v TypedH1Fixture<'s, 'b, 'a>,
    structural: StructuralCut,
    semantic: ArchiveFixtureSelection<'v, 's, 'b, 'a>,
}

#[cfg(feature = "archive-typed-fixture")]
impl<'v, 's, 'b, 'a> TypedH1Selection<'v, 's, 'b, 'a> {
    pub fn structural_cut(&self) -> StructuralCut {
        self.structural
    }
    pub fn typed_cut(&self) -> ArchiveFixtureCut {
        self.semantic.cut()
    }
    pub fn selected_fixture(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<&ArchiveFixtureSelection<'v, 's, 'b, 'a>> {
        self.owner.recheck(g, c)?;
        self.semantic
            .check_exact_history(self.owner.extent.history(), g, c)?;
        Ok(&self.semantic)
    }
    pub fn point(
        &self,
        object: [u8; 16],
        key: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoricalPoint<'b>> {
        let value = self.selected_fixture(g, c)?.point(object, key, g, c)?;
        self.selected_fixture(g, c)?;
        Ok(value)
    }
    pub fn catalog(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_checkpoint::HistoricalCatalog<'b, 'a>> {
        let catalog = self.selected_fixture(g, c)?.catalog(g, c)?;
        if let Err(e) = self.selected_fixture(g, c) {
            catalog.release_checked()?;
            return Err(e);
        }
        Ok(catalog)
    }
    pub fn live_inventory(
        &self,
        object: [u8; 16],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<samueldb_checkpoint::HistoricalInventory<'b, 'a>>> {
        let inventory = self.selected_fixture(g, c)?.live_inventory(object, g, c)?;
        if let Err(e) = self.selected_fixture(g, c) {
            if let Some(inv) = inventory {
                inv.release_checked()?;
            }
            return Err(e);
        }
        Ok(inventory)
    }
}

/// Concrete detached fixture-only adapter of the already selected exact
/// retained typed H1 owner. No actual source enrollment, live lease,
/// current policy permit, provider drain or ordinary result authority.
///
/// The original selection remains borrowed across the returned fact.
/// ```compile_fail
/// use samueldb_backup::TypedH1Selection;
/// use samueldb_storage_api::{HistoricalFixtureBinding, HistoricalPointFactFixture};
/// use samueldb_resource::{AttemptLineage,RequestGrant};
/// use std::sync::atomic::AtomicBool;
/// fn detach<'v,'s,'b,'a>(selected: TypedH1Selection<'v,'s,'b,'a>,
///     expected:HistoricalFixtureBinding, key:&'b[u8], lineage:AttemptLineage<'a>,
///     g:&mut RequestGrant<'a>,c:&AtomicBool)->HistoricalPointFactFixture<'b,'a> {
///     selected.observe_point_fixture(expected,[2;16],key,lineage,g,c).unwrap()
/// }
/// ```
#[cfg(feature = "archive-history-point-fixture")]
impl<'v, 's, 'b, 'a> TypedH1Selection<'v, 's, 'b, 'a> {
    /// The host supplies separately expected fixture labels and exact key;
    /// the retained owner supplies the actual descriptor, point and selected
    /// coordinate. All comparisons are inert: even a successful result is
    /// not an owner-authorized or publicly releasable historical read.
    pub fn observe_point_fixture<'p>(
        &'p self,
        expected: samueldb_storage_api::HistoricalFixtureBinding,
        object: [u8; 16],
        canonical_key: &'p [u8],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_storage_api::HistoricalPointFactFixture<'p, 'a>> {
        use samueldb_storage_api::{
            HistoricalFixtureBinding, HistoricalReadFixture, HistoryDescriptorInput,
            HistoryPointInput, HistoryReportedPoint,
        };
        if !lineage.matches_grant(g) {
            return Err(error(ErrorCode::Denied));
        }
        step(g, c, 1)?;
        let selected = self.typed_cut();
        let structural = self.structural_cut();
        let actual = HistoricalFixtureBinding {
            store: structural.store,
            source_digest: structural.base_footer,
            extent_digest: structural.extent_footer,
            base_frontier: self.owner.base.cut().position,
            commit: selected.cut.frontier,
            catalog_epoch: selected.cut.catalog_epoch,
        };
        if actual != expected
            || u128::from_be_bytes(object) < 2
            || selected.kind != ArchiveRecordKind::Commit
            || structural.physical.kind != ArchiveRecordKind::Commit
            || actual.commit <= actual.base_frontier
        {
            return Err(error(ErrorCode::Denied));
        }
        self.selected_fixture(g, c)?;
        // Existing Recovery owner produces the complete original catalog at
        // the selected cut. Copying the inert descriptor view does not detach
        // its underlying original bytes. Explicitly settle the outer catalog
        // allocation before checking the exact point.
        let catalog = self.catalog(g, c)?;
        let descriptor = (|| {
            let mut found = None;
            for entry in catalog.descriptors() {
                step(g, c, 1)?;
                if entry.object == object {
                    if found.is_some() {
                        return Err(invalid());
                    }
                    found = Some(*entry);
                }
            }
            found.ok_or_else(|| error(ErrorCode::Denied))
        })();
        catalog.release_checked()?;
        let descriptor = descriptor?;
        let read = HistoricalReadFixture::begin(
            expected,
            object,
            canonical_key,
            HistoryDescriptorInput {
                binding: actual,
                object: descriptor.object,
                created_at: descriptor.created_at,
                bytes: descriptor.bytes,
            },
            lineage,
            g,
            c,
        )?;
        let observed = self.point(object, canonical_key, g, c)?;
        let (observed_object, observed_key, point) = match observed {
            HistoricalPoint::DescriptorAbsent => return Err(invalid()),
            HistoricalPoint::RowAbsent => (object, canonical_key, HistoryReportedPoint::Absent),
            HistoricalPoint::Tombstone(row) => (
                row.object,
                row.key,
                HistoryReportedPoint::Tombstone {
                    position: row.position,
                },
            ),
            HistoricalPoint::Live(row) => (
                row.object,
                row.key,
                HistoryReportedPoint::Live {
                    position: row.position,
                    row: row.value.ok_or_else(invalid)?,
                },
            ),
        };
        let fact = read.observe(
            HistoryPointInput {
                binding: actual,
                object: observed_object,
                descriptor_created_at: descriptor.created_at,
                descriptor_bytes: descriptor.bytes,
                key: observed_key,
                point,
            },
            g,
            c,
        )?;
        self.selected_fixture(g, c)?;
        fact.check_original(g, c)?;
        Ok(fact)
    }
}

/// Exact nonempty B1/H1 typed continuation. Holds the original structural
/// owner, its original reopened source/proof, and the complete semantic
/// continuation verified by Recovery. No authority for a live read/restore.
#[cfg(feature = "archive-typed-fixture")]
pub struct TypedNonemptyH1Fixture<'r, 't, 's, 'p, 'b, 'a, S> {
    source: &'r TypedBaseH1<'t, 's, 'p, 'b, 'b, 'a, S>,
    semantic: ArchiveTypedFixture<'r, 'b, 'a>,
    store: [u8; 16],
    base_footer: [u8; 32],
    extent_footer: [u8; 32],
}

/// Accept solely the already-bound original Native observation and exact H1
/// extent. There is no caller-supplied replacement proof or base cut seed.
#[cfg(feature = "archive-typed-fixture")]
pub fn verify_typed_nonempty_h1<
    'r,
    't,
    's,
    'p,
    'b,
    'a,
    S: samueldb_storage_api::ReopenedMaterialization,
>(
    source: &'r TypedBaseH1<'t, 's, 'p, 'b, 'b, 'a, S>,
    expected: TypedH1Expected<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<TypedNonemptyH1Fixture<'r, 't, 's, 'p, 'b, 'a, S>> {
    let history = source.checked_history(g, c)?;
    step(g, c, 1)?;
    if source.original_cut().store != expected.store
        || source.base_footer() != expected.base_footer
        || source.footer() != expected.extent_footer
        || history.anchor().context.store != expected.store
        || history.anchor().context.previous_commit != source.original_cut().position
    {
        return Err(error(ErrorCode::Denied));
    }
    let semantic = samueldb_recovery::replay_archive_continuation_fixture(
        source.proof(),
        history,
        expected.history,
        g,
        c,
    )?;
    let paired = TypedNonemptyH1Fixture {
        source,
        semantic,
        store: expected.store,
        base_footer: expected.base_footer,
        extent_footer: expected.extent_footer,
    };
    if let Err(e) = paired.recheck(g, c) {
        paired.release_checked()?;
        return Err(e);
    }
    Ok(paired)
}

#[cfg(feature = "archive-typed-fixture")]
impl<'r, 't, 's, 'p, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    TypedNonemptyH1Fixture<'r, 't, 's, 'p, 'b, 'a, S>
{
    fn recheck(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<&samueldb_wal::SealedHistory<'b, 'a>> {
        let history = self.source.checked_history(g, c)?;
        if self.source.original_cut().store != self.store
            || self.source.base_footer() != self.base_footer
            || self.source.footer() != self.extent_footer
            || history.anchor().context.store != self.store
            || history.anchor().context.previous_commit != self.source.original_cut().position
        {
            return Err(error(ErrorCode::Denied));
        }
        self.semantic.check_exact_base(self.source.proof(), g, c)?;
        self.semantic.check_exact_history(history, g, c)?;
        step(g, c, 1)?;
        Ok(history)
    }
    pub fn release_checked(self) -> Result<()> {
        self.semantic.release_checked()
    }
    pub fn select<'v>(
        &'v self,
        target: StructuralTarget,
        expected_structure: StructuralCut,
        expected_typed: ArchiveFixtureCut,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<TypedNonemptyH1Selection<'v, 'r, 't, 's, 'p, 'b, 'a, S>> {
        self.recheck(g, c)?;
        let structural = self.source.select(target, expected_structure, g, c)?;
        let semantic_target = match target {
            StructuralTarget::CommitThrough(pos) => ArchiveFixtureTarget::CommitThrough(pos),
            StructuralTarget::PhysicalThrough(loc) => ArchiveFixtureTarget::PhysicalThrough(loc),
        };
        let semantic = self
            .semantic
            .select(semantic_target, expected_typed, g, c)?;
        let typed = semantic.cut();
        let physical = typed.cut.physical.ok_or_else(invalid)?;
        if structural.store != self.store
            || structural.base_footer != self.base_footer
            || structural.extent_footer != self.extent_footer
            || structural.frontier != typed.cut.frontier
            || structural.high_water != typed.cut.high_water
            || structural.physical.writer != physical.writer
            || structural.physical.locator
                != (WalLocator {
                    object: physical.object,
                    ordinal: physical.ordinal,
                })
            || structural.physical.kind != typed.kind
            || matches!(target, StructuralTarget::CommitThrough(_))
                && typed.kind != ArchiveRecordKind::Commit
        {
            return Err(error(ErrorCode::Denied));
        }
        semantic.check_exact_base(self.source.proof(), g, c)?;
        let history = self.recheck(g, c)?;
        semantic.check_exact_history(history, g, c)?;
        Ok(TypedNonemptyH1Selection {
            owner: self,
            structural,
            semantic,
        })
    }
}

/// Exactly selected typed continuation. No raw Recovery selection escape:
/// every point, catalog or inventory observation rechecks the original source
/// on both sides of the owner operation.
#[cfg(feature = "archive-typed-fixture")]
pub struct TypedNonemptyH1Selection<'v, 'r, 't, 's, 'p, 'b, 'a, S> {
    owner: &'v TypedNonemptyH1Fixture<'r, 't, 's, 'p, 'b, 'a, S>,
    structural: StructuralCut,
    semantic: ArchiveFixtureSelection<'v, 'r, 'b, 'a>,
}

#[cfg(feature = "archive-typed-fixture")]
impl<'v, 'r, 't, 's, 'p, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    TypedNonemptyH1Selection<'v, 'r, 't, 's, 'p, 'b, 'a, S>
{
    fn recheck(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        let history = self.owner.recheck(g, c)?;
        self.semantic
            .check_exact_base(self.owner.source.proof(), g, c)?;
        self.semantic.check_exact_history(history, g, c)
    }
    pub fn structural_cut(&self) -> StructuralCut {
        self.structural
    }
    pub fn typed_cut(&self) -> ArchiveFixtureCut {
        self.semantic.cut()
    }
    pub fn point(
        &self,
        object: [u8; 16],
        key: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoricalPoint<'b>> {
        self.recheck(g, c)?;
        let result = self.semantic.point(object, key, g, c)?;
        self.recheck(g, c)?;
        Ok(result)
    }
    pub fn catalog(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_checkpoint::HistoricalCatalog<'b, 'a>> {
        self.recheck(g, c)?;
        let result = self.semantic.catalog(g, c)?;
        if let Err(e) = self.recheck(g, c) {
            result.release_checked()?;
            return Err(e);
        }
        Ok(result)
    }
    pub fn live_inventory(
        &self,
        object: [u8; 16],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<samueldb_checkpoint::HistoricalInventory<'b, 'a>>> {
        self.recheck(g, c)?;
        let result = self.semantic.live_inventory(object, g, c)?;
        if let Err(e) = self.recheck(g, c) {
            if let Some(inv) = result {
                inv.release_checked()?;
            }
            return Err(e);
        }
        Ok(result)
    }
}

#[cfg(feature = "archive-history-source-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum HistorySourceFixturePhase {
    Fresh,
    Refused,
    Observed,
    Settled,
}

/// Original moved Core accounting token retained across local source work.
/// Pending destruction fences the Core registration; this is not a physical
/// provider drain. Only a known synchronous refusal before exposure or an
/// exact owner-origin completion settles it.
#[cfg(feature = "archive-history-source-fixture")]
struct FixtureSourceWorkCell<'r, 'p, 'a> {
    token: std::cell::RefCell<Option<samueldb_core::HistoryFixtureSourceWork<'r, 'p, 'a>>>,
}
#[cfg(feature = "archive-history-source-fixture")]
impl<'r, 'p, 'a> FixtureSourceWorkCell<'r, 'p, 'a> {
    fn fresh() -> Self {
        Self {
            token: std::cell::RefCell::new(None),
        }
    }
    fn begin(
        &self,
        slot: &samueldb_core::HistoryFixtureSourceSlot<'r, 'p, 'a>,
        attempt: &samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        let mut cell = self
            .token
            .try_borrow_mut()
            .map_err(|_| error(ErrorCode::Denied))?;
        if cell.is_some() {
            return Err(error(ErrorCode::Denied));
        }
        *cell = Some(slot.begin_local_work(attempt, g)?);
        Ok(())
    }
    fn finish(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        let token = self
            .token
            .try_borrow_mut()
            .map_err(|_| error(ErrorCode::Denied))?
            .take()
            .ok_or_else(|| error(ErrorCode::Denied))?;
        token.finish_local(g)
    }
}
/// Concrete fixture source lease. The unique original Core source slot
/// is move-owned and the actual selected Backup/Recovery owner borrowed.
/// Neither matching labels nor the neutral fact is a real source pin or
/// production provider-drain witness. No public raw constructor.
#[cfg(feature = "archive-history-source-fixture")]
pub struct HistoryFixtureSourceLease<'q, 'v, 's, 'b, 'r, 'p, 'a> {
    selection: &'q TypedH1Selection<'v, 's, 'b, 'a>,
    slot: samueldb_core::HistoryFixtureSourceSlot<'r, 'p, 'a>,
    origin: samueldb_storage_api::HistoricalFixtureOrigin,
    phase: std::cell::Cell<HistorySourceFixturePhase>,
    work: FixtureSourceWorkCell<'r, 'p, 'a>,
    lineage: samueldb_resource::AttemptLineage<'a>,
}
/// Original fixture point completion. Borrows the exact concrete source
/// lease indirectly through the private neutral completion's origin marker.
/// Never sufficient for Core's physical provider drain or public release.
///
/// ```compile_fail
/// fn forge<'q,'a>() -> samueldb_backup::HistoryFixtureSourceCompletion<'q,'a> {
///     samueldb_backup::HistoryFixtureSourceCompletion { original: todo!() }
/// }
/// ```
#[cfg(feature = "archive-history-source-fixture")]
pub struct HistoryFixtureSourceCompletion<'q, 'a> {
    original: samueldb_storage_api::HistoricalFixtureCompletion<'q, 'a>,
}
#[cfg(feature = "archive-history-source-fixture")]
impl HistoryFixtureSourceCompletion<'_, '_> {
    pub fn binding(&self) -> samueldb_storage_api::HistoricalFixtureBinding {
        self.original.binding()
    }
}

#[cfg(feature = "archive-history-source-fixture")]
fn fixture_binding_from_point(
    point: &samueldb_core::HistoryFixturePoint<'_>,
) -> samueldb_storage_api::HistoricalFixtureBinding {
    samueldb_storage_api::HistoricalFixtureBinding {
        store: point.store,
        source_digest: point.source_digest,
        extent_digest: point.extent_digest,
        base_frontier: point.base_frontier,
        commit: point.commit,
        catalog_epoch: point.catalog_epoch,
    }
}
#[cfg(feature = "archive-history-source-fixture")]
impl<'v, 's, 'b, 'a> TypedH1Selection<'v, 's, 'b, 'a> {
    /// Admit only one moved original source slot and same original current
    /// fixture permit. No new actual source or policy authority is installed.
    pub fn bind_history_fixture_source<'q, 'r, 'p>(
        &'q self,
        slot: samueldb_core::HistoryFixtureSourceSlot<'r, 'p, 'a>,
        attempt: &samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoryFixtureSourceLease<'q, 'v, 's, 'b, 'r, 'p, 'a>> {
        permit.revalidate(attempt, g)?;
        if !attempt.matches_source_slot(&slot) {
            return Err(error(ErrorCode::Denied));
        }
        slot.validate_current()?;
        attempt.validate_current(g)?;
        step(g, c, 1)?;
        let p = attempt.point();
        let structural = self.structural_cut();
        let typed = self.typed_cut();
        let expected = fixture_binding_from_point(p);
        if structural.store != expected.store
            || structural.base_footer != expected.source_digest
            || structural.extent_footer != expected.extent_digest
            || self.owner.base.cut().position != expected.base_frontier
            || structural.frontier != expected.commit
            || typed.cut.frontier != expected.commit
            || typed.cut.catalog_epoch != expected.catalog_epoch
            || structural.physical.kind != ArchiveRecordKind::Commit
            || typed.kind != ArchiveRecordKind::Commit
        {
            return Err(error(ErrorCode::Denied));
        }
        self.selected_fixture(g, c)?;
        permit.revalidate(attempt, g)?;
        slot.validate_current()?;
        Ok(HistoryFixtureSourceLease {
            selection: self,
            slot,
            origin: samueldb_storage_api::HistoricalFixtureOrigin::fixture_marker(),
            phase: std::cell::Cell::new(HistorySourceFixturePhase::Fresh),
            work: FixtureSourceWorkCell::fresh(),
            lineage: attempt.lineage(),
        })
    }
}
#[cfg(feature = "archive-history-source-fixture")]
impl<'q, 'v, 's, 'b, 'r, 'p, 'a> HistoryFixtureSourceLease<'q, 'v, 's, 'b, 'r, 'p, 'a> {
    fn current(
        &self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        validate_history_fixture_source(&self.slot, attempt, permit, g, c)
    }
    /// One original point only. All current authorization checks precede
    /// source/descriptor/key lookup. The marker cannot be detached or replaced
    /// by a caller; the returned fact borrows this concrete lease.
    pub fn observe_point<'o>(
        &'o self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_storage_api::HistoricalPointFactFixture<'o, 'a>> {
        self.current(attempt, permit, g, c)?;
        if self.phase.get() != HistorySourceFixturePhase::Fresh {
            return Err(error(ErrorCode::Denied));
        }
        // Pure local fixture, no asynchronous/provider work survives failure.
        self.phase.set(HistorySourceFixturePhase::Refused);
        self.work.begin(&self.slot, attempt, g)?;
        let observed = (|| {
            let point = self.slot.point();
            let fact = self
                .selection
                .observe_point_fixture(
                    fixture_binding_from_point(point),
                    point.object,
                    point.key,
                    attempt.lineage(),
                    g,
                    c,
                )?
                .bind_fixture_origin(&self.origin, g, c)?;
            self.current(attempt, permit, g, c)?;
            Ok(fact)
        })();
        let fact = match observed {
            Ok(fact) => fact,
            Err(e) => {
                // No point escaped. Local synchronous work has returned;
                // Core still refuses settlement if accounting is unresolved.
                self.work.finish(g)?;
                return Err(e);
            }
        };
        self.phase.set(HistorySourceFixturePhase::Observed);
        Ok(fact)
    }
    /// This consumes only the exact original neutral completion returned by
    /// the fixture consumer, verifies original pointer/lineage and current
    /// slot/permission, and rechecks the retained source. No production drain.
    pub fn complete_point<'o>(
        &'o self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        completion: samueldb_storage_api::HistoricalFixtureCompletion<'o, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoryFixtureSourceCompletion<'o, 'a>> {
        self.current(attempt, permit, g, c)?;
        if self.phase.get() != HistorySourceFixturePhase::Observed {
            return Err(error(ErrorCode::Denied));
        }
        self.origin.check_completion(&completion, g, c)?;
        self.phase.set(HistorySourceFixturePhase::Refused);
        self.selection.selected_fixture(g, c)?;
        self.current(attempt, permit, g, c)?;
        self.work.finish(g)?;
        self.phase.set(HistorySourceFixturePhase::Settled);
        Ok(HistoryFixtureSourceCompletion {
            original: completion,
        })
    }
    /// Final original Prepared-bound check of the selected immutable genesis
    /// B1/H1 fixture. The static host must separately check its actual native
    /// source root; detached H1 fixture bytes carry no physical source proof.
    pub fn recheck_completed_source(
        &self,
        prepared: &samueldb_core::HistoryFixturePrepared<'_, 'p, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        if !self.lineage.matches_grant(g) || self.phase.get() != HistorySourceFixturePhase::Settled
        {
            return Err(error(ErrorCode::Denied));
        }
        self.slot.recheck_prepared(prepared, g)?;
        let observed = (|| {
            step(g, c, 1)?;
            self.selection.selected_fixture(g, c)?;
            self.slot.recheck_prepared(prepared, g)?;
            step(g, c, 1)
        })();
        if let Err(e) = observed {
            self.slot.invalidate()?;
            return Err(e);
        }
        Ok(())
    }
    /// Exact same settled lease handoff before the host disposes native
    /// observations, without claiming any physical retention or drain.
    pub fn into_prepared_source_slot(
        self,
        prepared: &samueldb_core::HistoryFixturePrepared<'_, 'p, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_core::HistoryFixtureSourceSlot<'r, 'p, 'a>> {
        self.recheck_completed_source(prepared, g, c)?;
        Ok(self.slot)
    }
    pub fn invalidate(&self) -> Result<()> {
        self.slot.invalidate()
    }
}

/// Concrete nonempty fixture source lease. The move-owned original Core
/// source slot and borrowed exact typed continuation remain bound for one
/// diagnostic point. Generic ReopenedMaterialization does not prove concrete
/// Native provenance. This is not a real production source pin.
#[cfg(feature = "archive-history-source-fixture")]
pub struct NonemptyHistoryFixtureSourceLease<'q, 'v, 'r, 't, 's, 'p, 'b, 'u, 'h, 'a, S> {
    selection: &'q TypedNonemptyH1Selection<'v, 'r, 't, 's, 'p, 'b, 'a, S>,
    slot: samueldb_core::HistoryFixtureSourceSlot<'u, 'h, 'a>,
    origin: samueldb_storage_api::HistoricalFixtureOrigin,
    phase: std::cell::Cell<HistorySourceFixturePhase>,
    work: FixtureSourceWorkCell<'u, 'h, 'a>,
    lineage: samueldb_resource::AttemptLineage<'a>,
}

#[cfg(feature = "archive-history-source-fixture")]
impl<'v, 'r, 't, 's, 'p, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    TypedNonemptyH1Selection<'v, 'r, 't, 's, 'p, 'b, 'a, S>
{
    fn fixture_binding(&self) -> samueldb_storage_api::HistoricalFixtureBinding {
        let structural = self.structural_cut();
        let typed = self.typed_cut();
        samueldb_storage_api::HistoricalFixtureBinding {
            store: structural.store,
            source_digest: structural.base_footer,
            extent_digest: structural.extent_footer,
            base_frontier: self.owner.source.original_cut().position,
            commit: typed.cut.frontier,
            catalog_epoch: typed.cut.catalog_epoch,
        }
    }
    /// Bind the exact original Core source slot and current Security fixture
    /// permit before retained source/semantic lookup. Cannot replace prior proof.
    pub fn bind_history_fixture_source<'q, 'u, 'h>(
        &'q self,
        slot: samueldb_core::HistoryFixtureSourceSlot<'u, 'h, 'a>,
        attempt: &samueldb_core::HistoryFixtureAttempt<'u, 'h, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<NonemptyHistoryFixtureSourceLease<'q, 'v, 'r, 't, 's, 'p, 'b, 'u, 'h, 'a, S>> {
        validate_history_fixture_source(&slot, attempt, permit, g, c)?;
        let expected = fixture_binding_from_point(attempt.point());
        if self.fixture_binding() != expected
            || self.structural_cut().frontier != expected.commit
            || self.structural_cut().physical.kind != ArchiveRecordKind::Commit
            || self.typed_cut().kind != ArchiveRecordKind::Commit
            || expected.commit <= expected.base_frontier
        {
            return Err(error(ErrorCode::Denied));
        }
        self.recheck(g, c)?;
        validate_history_fixture_source(&slot, attempt, permit, g, c)?;
        Ok(NonemptyHistoryFixtureSourceLease {
            selection: self,
            slot,
            origin: samueldb_storage_api::HistoricalFixtureOrigin::fixture_marker(),
            phase: std::cell::Cell::new(HistorySourceFixturePhase::Fresh),
            work: FixtureSourceWorkCell::fresh(),
            lineage: attempt.lineage(),
        })
    }
    /// Private neutral fact construction for exact moved slot's requested key.
    /// The existing StorageAPI checks canonical descriptor, key and point bytes.
    fn observe_nonempty_point_fixture<'q>(
        &'q self,
        expected: samueldb_storage_api::HistoricalFixtureBinding,
        object: [u8; 16],
        canonical_key: &'q [u8],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_storage_api::HistoricalPointFactFixture<'q, 'a>> {
        use samueldb_storage_api::{
            HistoricalReadFixture, HistoryDescriptorInput, HistoryPointInput, HistoryReportedPoint,
        };
        if !lineage.matches_grant(g)
            || self.fixture_binding() != expected
            || u128::from_be_bytes(object) < 2
            || self.structural_cut().physical.kind != ArchiveRecordKind::Commit
            || self.typed_cut().kind != ArchiveRecordKind::Commit
            || expected.commit <= expected.base_frontier
        {
            return Err(error(ErrorCode::Denied));
        }
        self.recheck(g, c)?;
        let catalog = self.catalog(g, c)?;
        let descriptor = (|| {
            let mut found = None;
            for entry in catalog.descriptors() {
                step(g, c, 1)?;
                if entry.object == object {
                    if found.is_some() {
                        return Err(invalid());
                    }
                    found = Some(*entry);
                }
            }
            found.ok_or_else(|| error(ErrorCode::Denied))
        })();
        catalog.release_checked()?;
        let descriptor = descriptor?;
        let read = HistoricalReadFixture::begin(
            expected,
            object,
            canonical_key,
            HistoryDescriptorInput {
                binding: expected,
                object: descriptor.object,
                created_at: descriptor.created_at,
                bytes: descriptor.bytes,
            },
            lineage,
            g,
            c,
        )?;
        let observed = self.point(object, canonical_key, g, c)?;
        let (observed_object, observed_key, point) = match observed {
            HistoricalPoint::DescriptorAbsent => return Err(invalid()),
            HistoricalPoint::RowAbsent => (object, canonical_key, HistoryReportedPoint::Absent),
            HistoricalPoint::Tombstone(row) => (
                row.object,
                row.key,
                HistoryReportedPoint::Tombstone {
                    position: row.position,
                },
            ),
            HistoricalPoint::Live(row) => (
                row.object,
                row.key,
                HistoryReportedPoint::Live {
                    position: row.position,
                    row: row.value.ok_or_else(invalid)?,
                },
            ),
        };
        let fact = read.observe(
            HistoryPointInput {
                binding: expected,
                object: observed_object,
                descriptor_created_at: descriptor.created_at,
                descriptor_bytes: descriptor.bytes,
                key: observed_key,
                point,
            },
            g,
            c,
        )?;
        self.recheck(g, c)?;
        fact.check_original(g, c)?;
        Ok(fact)
    }
}

#[cfg(feature = "archive-history-source-fixture")]
fn validate_history_fixture_source<'u, 'h, 'a>(
    slot: &samueldb_core::HistoryFixtureSourceSlot<'u, 'h, 'a>,
    attempt: &samueldb_core::HistoryFixtureAttempt<'u, 'h, 'a>,
    permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<()> {
    permit.revalidate(attempt, g)?;
    if !attempt.matches_source_slot(slot) {
        return Err(error(ErrorCode::Denied));
    }
    slot.validate_current()?;
    attempt.validate_current(g)?;
    step(g, c, 1)
}

#[cfg(feature = "archive-history-source-fixture")]
impl<'q, 'v, 'r, 't, 's, 'p, 'b, 'u, 'h, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    NonemptyHistoryFixtureSourceLease<'q, 'v, 'r, 't, 's, 'p, 'b, 'u, 'h, 'a, S>
{
    pub fn observe_point<'o>(
        &'o self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'u, 'h, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_storage_api::HistoricalPointFactFixture<'o, 'a>> {
        validate_history_fixture_source(&self.slot, attempt, permit, g, c)?;
        if self.phase.get() != HistorySourceFixturePhase::Fresh {
            return Err(error(ErrorCode::Denied));
        }
        self.phase.set(HistorySourceFixturePhase::Refused);
        self.work.begin(&self.slot, attempt, g)?;
        let observed = (|| {
            let point = self.slot.point();
            let fact = self
                .selection
                .observe_nonempty_point_fixture(
                    fixture_binding_from_point(point),
                    point.object,
                    point.key,
                    attempt.lineage(),
                    g,
                    c,
                )?
                .bind_fixture_origin(&self.origin, g, c)?;
            self.selection.recheck(g, c)?;
            validate_history_fixture_source(&self.slot, attempt, permit, g, c)?;
            Ok(fact)
        })();
        let fact = match observed {
            Ok(fact) => fact,
            Err(e) => {
                self.work.finish(g)?;
                return Err(e);
            }
        };
        self.phase.set(HistorySourceFixturePhase::Observed);
        Ok(fact)
    }
    pub fn complete_point<'o>(
        &'o self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'u, 'h, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        completion: samueldb_storage_api::HistoricalFixtureCompletion<'o, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoryFixtureSourceCompletion<'o, 'a>> {
        validate_history_fixture_source(&self.slot, attempt, permit, g, c)?;
        if self.phase.get() != HistorySourceFixturePhase::Observed {
            return Err(error(ErrorCode::Denied));
        }
        self.origin.check_completion(&completion, g, c)?;
        self.phase.set(HistorySourceFixturePhase::Refused);
        self.selection.recheck(g, c)?;
        validate_history_fixture_source(&self.slot, attempt, permit, g, c)?;
        self.work.finish(g)?;
        self.phase.set(HistorySourceFixturePhase::Settled);
        Ok(HistoryFixtureSourceCompletion {
            original: completion,
        })
    }
    /// Optional host-composed final observation after exact source completion,
    /// including after Core has moved the attempt into Prepared. Any failure
    /// checked against the original current grant invalidates that same source
    /// slot before returning. This is not an atomic source pin, provider drain,
    /// or a substitute for disposing the concrete original Native observation.
    pub fn recheck_completed_source(
        &self,
        prepared: &samueldb_core::HistoryFixturePrepared<'_, 'h, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        // A foreign grant cannot use this call to mutate the original slot.
        if !self.lineage.matches_grant(g) || self.phase.get() != HistorySourceFixturePhase::Settled
        {
            return Err(error(ErrorCode::Denied));
        }
        // Authentication of the exact original staged candidate precedes any
        // mutation of the source slot. An unrelated Prepared must not poison it.
        self.slot.recheck_prepared(prepared, g)?;
        let observed = (|| {
            step(g, c, 1)?;
            self.selection.recheck(g, c)?;
            self.slot.recheck_prepared(prepared, g)?;
            step(g, c, 1)
        })();
        if let Err(e) = observed {
            self.slot.invalidate()?;
            return Err(e);
        }
        Ok(())
    }
    /// Consume the exact completed local lease after its final Prepared-bound
    /// source recheck. Return only the original move-owned Core source slot,
    /// allowing the static fixture host to end selected Native member borrows
    /// while retaining the ability to revalidate/invalidate that same staged
    /// registration. The slot is not a physical retention or drain witness.
    pub fn into_prepared_source_slot(
        self,
        prepared: &samueldb_core::HistoryFixturePrepared<'_, 'h, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_core::HistoryFixtureSourceSlot<'u, 'h, 'a>> {
        self.recheck_completed_source(prepared, g, c)?;
        Ok(self.slot)
    }
    pub fn invalidate(&self) -> Result<()> {
        self.slot.invalidate()
    }
}

/// Independently expected original B1 typed staging cut, not a destination
/// grant or authority to restore a writer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct B1StageExpectation {
    pub cut: B1Cut,
    pub footer: [u8; 32],
    pub high_water: u128,
    pub coverage: samueldb_checkpoint::WalCoordinate,
}

/// Inert exact original member roster for private destination staging.
/// It retains the original typed snapshot and has no output path, physical
/// destination identity or provider authority. Only a qualified static
/// fixture host may separately create and inspect an actual disjoint stage.
pub struct TypedB1StagePlan<'q, 's, 'p, 'b, 'a, S> {
    source: &'q TypedReopenedSnapshot<'s, 'p, 'b, 'a, S>,
    expected: B1StageExpectation,
    count: u64,
    source_failed: std::cell::Cell<bool>,
}

/// Exact typed B1 member-readback comparison, not a physical proof.
/// Public byte observations are not trusted provider attestations.
pub struct B1StageReadback {
    cut: B1Cut,
    footer: [u8; 32],
    count: u64,
    facts: TypedB1Facts,
}
impl B1StageReadback {
    pub fn cut(&self) -> B1Cut {
        self.cut
    }
    pub fn footer(&self) -> [u8; 32] {
        self.footer
    }
    pub fn member_count(&self) -> u64 {
        self.count
    }
    pub fn facts(&self) -> TypedB1Facts {
        self.facts
    }
}

/// No detached structurally valid nonempty archive can mint this typed plan.
/// Exact independent expected cut, footer, allocation frontier and physical
/// coverage must already match the original typed owner.
pub fn prepare_typed_b1_stage<
    'q,
    's,
    'p,
    'b,
    'a,
    S: samueldb_storage_api::ReopenedMaterialization,
>(
    source: &'q TypedReopenedSnapshot<'s, 'p, 'b, 'a, S>,
    expected: B1StageExpectation,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<TypedB1StagePlan<'q, 's, 'p, 'b, 'a, S>> {
    source.recheck(g, c)?;
    let plan = TypedB1StagePlan {
        source,
        expected,
        count: n(source.archive().members().len())?,
        source_failed: std::cell::Cell::new(false),
    };
    plan.recheck(g, c)?;
    Ok(plan)
}
impl<'q, 's, 'p, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    TypedB1StagePlan<'q, 's, 'p, 'b, 'a, S>
{
    fn recheck(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        let a = self.source.archive();
        // A foreign ledger may not poison the original retained source plan.
        if !a.same_ledger(g) || self.source_failed.get() {
            return Err(error(ErrorCode::Denied));
        }
        let observed = (|| {
            self.source.recheck(g, c)?;
            let facts = self.source.facts();
            if a.cut() != self.expected.cut
                || a.footer() != self.expected.footer
                || facts.high_water != self.expected.high_water
                || facts.coverage != self.expected.coverage
                || facts.state_digest != self.expected.cut.state_digest
                || n(a.members().len())? != self.count
            {
                return Err(error(ErrorCode::Denied));
            }
            step(g, c, 1)
        })();
        if observed.is_err() {
            // An original attempted source check that failed cannot be
            // laundered by later byte restoration within this staging plan.
            self.source_failed.set(true);
        }
        observed
    }
    pub fn member_count(&self) -> u64 {
        self.count
    }
    /// Exact original ordered B1 role, logical physical pair, digest and bytes.
    /// The host allocates destination names by ordinal; never interpret these
    /// payload bytes as path names and never use a source file as destination.
    pub fn member(
        &self,
        ordinal: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<B1Member<'s>> {
        self.recheck(g, c)?;
        let index = usize::try_from(ordinal).map_err(|_| shortage())?;
        let member = self
            .source
            .archive()
            .members()
            .get(index)
            .copied()
            .ok_or_else(invalid)?;
        step(g, c, 1)?;
        Ok(member)
    }
    /// Compare all actual reported readback members, strictly in original B1
    /// order, with no missing, extra, duplicate, reordered or changed bytes.
    /// The source remains checked on both sides. No destination physical
    /// authority, independent directory inventory or alias proof is inferred
    /// from supplied bytes. Those belong exclusively to the concrete host.
    pub fn compare_readback(
        &self,
        observed: &[ExpectedMember<'_>],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<B1StageReadback> {
        self.recheck(g, c)?;
        let a = self.source.archive();
        let bound = compare_snapshot(
            a,
            SnapshotExpectation {
                cut: self.expected.cut,
                members: observed,
            },
            g,
            c,
        )?;
        if bound.high_water() != self.expected.high_water
            || bound.coverage() != Some(self.expected.coverage)
            || n(observed.len())? != self.count
        {
            return Err(error(ErrorCode::Denied));
        }
        self.recheck(g, c)?;
        Ok(B1StageReadback {
            cut: self.expected.cut,
            footer: self.expected.footer,
            count: self.count,
            facts: self.source.facts(),
        })
    }
}

/// Independent typed point expected at the reconstructed B1 frontier.
/// A missing point is distinct from a retained tombstone with a version.
/// This is comparison input only, not a query permit.
#[derive(Clone, Copy)]
pub struct B1StagePointExpectation<'d> {
    pub object: [u8; 16],
    pub key: &'d [u8],
    pub row: Option<(u64, Option<&'d [u8]>)>,
}

/// Inert completed semantic readback, after freshly scanning the reported
/// destination member bytes and comparing the original checkpoint state.
pub struct B1StageSemanticReadback {
    readback: B1StageReadback,
    checked_points: u64,
}
impl B1StageSemanticReadback {
    pub fn readback(&self) -> &B1StageReadback {
        &self.readback
    }
    pub fn checked_points(&self) -> u64 {
        self.checked_points
    }
}
impl<'q, 's, 'p, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    TypedB1StagePlan<'q, 's, 'p, 'b, 'a, S>
{
    /// Fresh semantic replay from reported destination members, not the
    /// original history. The host must retain and separately recheck actual
    /// destination custody throughout, before accepting this inert result.
    pub fn verify_typed_readback(
        &self,
        observed: &[ExpectedMember<'_>],
        points: &[B1StagePointExpectation<'_>],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<B1StageSemanticReadback> {
        let report = self.compare_readback(observed, g, c)?;
        let pack = assemble_b1(
            SnapshotExpectation {
                cut: self.expected.cut,
                members: observed,
            },
            g,
            c,
        )?;
        let result = (|| {
            let fresh = inspect_b1(pack.as_slice(), g, c)?;
            let checked = (|| {
                if fresh.footer() != self.expected.footer || fresh.cut() != self.expected.cut {
                    return Err(invalid());
                }
                replay_archived_members(
                    &fresh,
                    observed,
                    points,
                    self.expected,
                    Some(self.source.proof()),
                    g,
                    c,
                    |_, facts, _, _| Ok(facts),
                )
            })();
            fresh.release_checked()?;
            checked
        })();
        pack.release_checked()?;
        let facts = result?;
        if facts != report.facts() {
            return Err(invalid());
        }
        self.recheck(g, c)?;
        Ok(B1StageSemanticReadback {
            readback: report,
            checked_points: n(points.len())?,
        })
    }

    /// Doc79 local read-only inspection: independently reconstruct the same
    /// exact archived state twice from separately reported target snapshots.
    /// The static host must hold the concrete original private target identity
    /// through both actual reads and final checked disposition. This method
    /// does not convert a B1-selected-only target to an ordinary native root.
    pub fn verify_independent_readonly_target(
        &self,
        first: &[ExpectedMember<'_>],
        second: &[ExpectedMember<'_>],
        points: &[B1StagePointExpectation<'_>],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<B1StageSemanticReadback> {
        // Original source mutation only follows its own authenticated check.
        // Repeating the same observation is not independent reconstruction.
        if !lineage.matches_grant(g)
            || !self.source.archive().same_ledger(g)
            || n(first.len())? != self.count
            || n(second.len())? != self.count
        {
            return Err(error(ErrorCode::Denied));
        }
        for (a, b) in first.iter().zip(second) {
            step(g, c, 1)?;
            if (a.kind, a.writer, a.object) != (b.kind, b.writer, b.object)
                || core::ptr::eq(a.bytes, b.bytes)
            {
                return Err(invalid());
            }
        }
        self.recheck(g, c)?;
        let a = self.verify_typed_readback(first, points, g, c)?;
        let b = self.verify_typed_readback(second, points, g, c)?;
        if a.readback.cut() != b.readback.cut()
            || a.readback.footer() != b.readback.footer()
            || a.readback.member_count() != b.readback.member_count()
            || a.readback.facts() != b.readback.facts()
            || a.checked_points() != b.checked_points()
        {
            return Err(invalid());
        }
        self.recheck(g, c)?;
        Ok(b)
    }
}

#[allow(clippy::too_many_arguments)] // distinct immutable archive, owner proof and private result visitor
fn replay_archived_members<'b, 'a, R>(
    fresh: &B1Archive<'_, 'a>,
    members: &[ExpectedMember<'b>],
    points: &[B1StagePointExpectation<'_>],
    expected: B1StageExpectation,
    proof: Option<&samueldb_checkpoint::MaterializedCutProof<'_, '_, 'a>>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
    visit: impl FnOnce(
        &samueldb_checkpoint::SelectedMixedHistory<'b, 'a>,
        TypedB1Facts,
        &mut RequestGrant<'a>,
        &AtomicBool,
    ) -> Result<R>,
) -> Result<R> {
    use samueldb_checkpoint::{ObjectBytes, ObjectPair, ObservedMaterialization};
    use samueldb_wal::{scan_segment, WalContext};
    let find = |kind| members.iter().find(|m| m.kind == kind).ok_or_else(invalid);
    let manifest = samueldb_checkpoint::parse_manifest(find(3)?.bytes, g, c)?;
    let result = (|| {
        let mut scans = g.try_retained_vector(n(manifest.sealed().len())?)?;
        let scanned = (|| {
            let mut previous_commit = 0;
            let mut predecessor = [0; 32];
            for item in manifest.sealed() {
                step(g, c, 1)?;
                let pair = item.descriptor.pair;
                let bytes = members
                    .iter()
                    .find(|m| m.kind == 6 && m.writer == pair.writer && m.object == pair.object)
                    .ok_or_else(invalid)?
                    .bytes;
                if item.predecessor != predecessor {
                    return Err(invalid());
                }
                let scan = scan_segment(
                    bytes,
                    WalContext {
                        store: fresh.cut().store,
                        writer: pair.writer,
                        object: pair.object,
                        preceding_sealed_digest: predecessor,
                        previous_commit,
                    },
                    g,
                    c,
                )?;
                let digest = scan.sealed_digest();
                previous_commit = scan.last_commit();
                if !scan.complete()
                    || digest != Some(item.descriptor.digest)
                    || scan.has_open_batch()
                {
                    scan.release_checked()?;
                    return Err(invalid());
                }
                predecessor = digest.ok_or_else(invalid)?;
                if let Err(Some(scan)) = scans.try_push_owned(Some(scan)) {
                    scan.release_checked()?;
                    return Err(shortage());
                }
            }
            let active_member = find(7)?;
            if manifest.active().predecessor != predecessor {
                return Err(invalid());
            }
            let active = scan_segment(
                active_member.bytes,
                WalContext {
                    store: fresh.cut().store,
                    writer: active_member.writer,
                    object: active_member.object,
                    preceding_sealed_digest: predecessor,
                    previous_commit,
                },
                g,
                c,
            )?;
            let checked = (|| {
                let mut refs = g.try_retained_vector(n(scans.as_slice().len())?)?;
                let result = (|| {
                    for scan in scans.as_slice() {
                        push(&mut refs, scan.as_ref().ok_or_else(invalid)?)?;
                    }
                    let mut objects = g.try_retained_vector(n(members.len())?)?;
                    let result = (|| {
                        for m in members.iter().filter(|m| m.kind == 5) {
                            step(g, c, 1)?;
                            push(
                                &mut objects,
                                ObjectBytes {
                                    pair: ObjectPair {
                                        writer: m.writer,
                                        object: m.object,
                                    },
                                    bytes: m.bytes,
                                },
                            )?;
                        }
                        let history = match proof {
                            Some(proof) => proof.verify_mixed_readback(
                                ObservedMaterialization {
                                    cut: proof.original_cut(),
                                    selected_manifest: find(3)?.bytes,
                                    selected_outcome: Some(find(4)?.bytes),
                                    sealed: refs.as_slice(),
                                    active: &active,
                                    objects: objects.as_slice(),
                                },
                                g,
                                c,
                            )?,
                            None => {
                                let outcome =
                                    samueldb_checkpoint::parse_outcome(find(4)?.bytes, g, c)?;
                                let checked = samueldb_checkpoint::verify_selected_archive_readonly(
                                    &manifest,
                                    &outcome,
                                    refs.as_slice(),
                                    &active,
                                    objects.as_slice(),
                                    g,
                                    c,
                                );
                                let settled = outcome.release_checked();
                                match (checked, settled) {
                                    (Ok(history), Ok(())) => history,
                                    (Ok(history), Err(e)) => {
                                        history.release_checked()?;
                                        return Err(e);
                                    }
                                    (Err(e), Ok(())) => return Err(e),
                                    (Err(_), Err(e)) => return Err(e),
                                }
                            }
                        };
                        let result = (|| {
                            let facts = crate::verification::typed_state(
                                fresh,
                                &history,
                                expected.high_water,
                                expected.coverage,
                                g,
                                c,
                            )?;
                            for point in points {
                                step(g, c, 1)?;
                                let actual = history.row_at(
                                    point.object,
                                    point.key,
                                    expected.cut.position,
                                    g,
                                    c,
                                )?;
                                match (actual, point.row) {
                                    (None, None) => {}
                                    (Some(row), Some((pos, value))) if row.position == pos => {
                                        match (row.value, value) {
                                            (None, None) => {}
                                            (Some(a), Some(b)) if a.len() == b.len() => {
                                                for (x, y) in a.chunks(64).zip(b.chunks(64)) {
                                                    step(g, c, n(x.len())?)?;
                                                    if x != y {
                                                        return Err(invalid());
                                                    }
                                                }
                                            }
                                            _ => return Err(invalid()),
                                        }
                                    }
                                    _ => return Err(invalid()),
                                }
                            }
                            step(g, c, 0)?;
                            visit(&history, facts, g, c)
                        })();
                        history.release_checked()?;
                        result
                    })();
                    objects.release_checked()?;
                    result
                })();
                refs.release_checked()?;
                result
            })();
            active.release_checked()?;
            checked
        })();
        let mut disposed = Ok(());
        for scan in scans.as_mut_slice() {
            if let Some(scan) = scan.take() {
                disposed = disposed.and(scan.release_checked());
            }
        }
        disposed.and(scans.release_checked())?;
        scanned
    })();
    manifest.release_checked()?;
    result
}

/// Fixed local diagnostic marker, not a production archive or bootstrap
/// format. All fields are covered by its final raw SHA-256.
const STAGE_MARKER_LEN: usize = 280;
const STAGE_MARKER_PAYLOAD: usize = 248;

/// One concrete semantic replay and its exact retained reported-readback
/// roster. This move-only candidate cannot be manufactured from a previous
/// detached semantic report or an independently equal copied roster.
///
/// A static fixture host must separately authenticate the concrete Platform
/// readback and its actual original source/target identity.
///
/// ```compile_fail
/// use samueldb_backup::B1StageMarkerCandidate;
/// fn duplicate<S>(c: B1StageMarkerCandidate<'_, '_, '_, '_, '_, '_, '_, S>) {
///     let _first = c;
///     let _second = c;
/// }
/// ```
pub struct B1StageMarkerCandidate<'m, 'd, 'q, 's, 'p, 'b, 'a, S> {
    plan: &'m TypedB1StagePlan<'q, 's, 'p, 'b, 'a, S>,
    observed: &'m [ExpectedMember<'d>],
    lineage: samueldb_resource::AttemptLineage<'a>,
    semantic: B1StageSemanticReadback,
    marker: [u8; STAGE_MARKER_LEN],
}

/// Inert exact marker comparison, not physical marker publication evidence,
/// a target-open capability, writer authority or a receipt for a restore.
pub struct B1StagePublishedMarker {
    semantic: B1StageSemanticReadback,
    digest: [u8; 32],
}
impl B1StagePublishedMarker {
    pub fn semantic(&self) -> &B1StageSemanticReadback {
        &self.semantic
    }
    pub fn marker_digest(&self) -> [u8; 32] {
        self.digest
    }
}

impl<'q, 's, 'p, 'b, 'a, S: samueldb_storage_api::ReopenedMaterialization>
    TypedB1StagePlan<'q, 's, 'p, 'b, 'a, S>
{
    /// Fresh full staged semantic verification precedes each unique marker
    /// proposal. No old detached B1StageSemanticReadback input is accepted.
    pub fn prepare_candidate_marker<'m, 'd>(
        &'m self,
        observed: &'m [ExpectedMember<'d>],
        points: &[B1StagePointExpectation<'_>],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<B1StageMarkerCandidate<'m, 'd, 'q, 's, 'p, 'b, 'a, S>> {
        if !lineage.matches_grant(g) {
            return Err(error(ErrorCode::Denied));
        }
        g.check_input_bytes(n(STAGE_MARKER_LEN)?)?;
        if g.held().get(samueldb_resource::Dimension::OutputBytes) < n(STAGE_MARKER_LEN)? {
            return Err(shortage());
        }
        self.recheck(g, c)?;
        let semantic = self.verify_typed_readback(observed, points, g, c)?;
        let report = semantic.readback();
        let cut = report.cut();
        let facts = report.facts();
        let mut marker = [0; STAGE_MARKER_LEN];
        marker[..8].copy_from_slice(b"SDBSTG01");
        marker[8..24].copy_from_slice(&cut.store);
        for (offset, value) in [
            (24, cut.generation),
            (32, cut.position),
            (40, cut.catalog_epoch),
            (48, cut.policy_epoch),
            (184, facts.coverage.pair.object),
            (192, facts.coverage.ordinal),
            (200, report.member_count()),
            (208, facts.catalog_count),
            (216, facts.live_row_count),
            (224, facts.outcome_count),
            (232, facts.allocation_count),
            (240, semantic.checked_points()),
        ] {
            marker[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
        }
        marker[56..88].copy_from_slice(&cut.manifest_digest);
        marker[88..120].copy_from_slice(&cut.state_digest);
        marker[120..152].copy_from_slice(&report.footer());
        marker[152..168].copy_from_slice(&facts.high_water.to_be_bytes());
        marker[168..184].copy_from_slice(&facts.coverage.pair.writer);
        step(g, c, n(STAGE_MARKER_PAYLOAD)?)?;
        let digest = hash(
            samueldb_storage_api::DigestPurpose::Raw,
            &marker[..STAGE_MARKER_PAYLOAD],
            g,
            c,
        )?;
        marker[STAGE_MARKER_PAYLOAD..].copy_from_slice(&digest);
        self.recheck(g, c)?;
        if !lineage.matches_grant(g) {
            return Err(error(ErrorCode::Denied));
        }
        Ok(B1StageMarkerCandidate {
            plan: self,
            observed,
            lineage,
            semantic,
            marker,
        })
    }
}
impl<'a, S: samueldb_storage_api::ReopenedMaterialization>
    B1StageMarkerCandidate<'_, '_, '_, '_, '_, '_, 'a, S>
{
    /// Exact one-use local diagnostic proposal. The concrete host must
    /// create it under the original readback and compare actual readback,
    /// never substitute these input bytes as physical publication evidence.
    pub fn marker_bytes(&self) -> &[u8] {
        &self.marker
    }
    /// Consume the exact replay and compare actual marker observation. An
    /// equal independently rebuilt roster cannot replace the borrowed one.
    /// This does not prove a provider: the host independently qualifies the
    /// original concrete source/target and marker namespace through disposal.
    pub fn verify_published_marker(
        self,
        observed: &[ExpectedMember<'_>],
        actual_marker: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<B1StagePublishedMarker> {
        if !self.lineage.matches_grant(g) || !core::ptr::eq(self.observed, observed) {
            return Err(error(ErrorCode::Denied));
        }
        self.plan.recheck(g, c)?;
        if actual_marker.len() != STAGE_MARKER_LEN {
            return Err(invalid());
        }
        g.check_input_bytes(n(actual_marker.len())?)?;
        for (a, b) in self.marker.chunks(64).zip(actual_marker.chunks(64)) {
            step(g, c, n(a.len())?)?;
            if a != b {
                return Err(invalid());
            }
        }
        let digest = hash(
            samueldb_storage_api::DigestPurpose::Raw,
            &actual_marker[..STAGE_MARKER_PAYLOAD],
            g,
            c,
        )?;
        if actual_marker[STAGE_MARKER_PAYLOAD..] != digest {
            return Err(invalid());
        }
        self.plan.recheck(g, c)?;
        step(g, c, 0)?;
        Ok(B1StagePublishedMarker {
            semantic: self.semantic,
            digest,
        })
    }
}

/// Original independently verified detached nonempty B1 archive. No live
/// database, predecessor manifest, native reopen proof or caller seed is used.
/// Concrete physical archive pinning is a separate host responsibility.
///
/// ```compile_fail
/// fn forge<'s,'b,'a>() -> samueldb_backup::DetachedTypedB1<'s,'b,'a> {
///     samueldb_backup::DetachedTypedB1 { archive: todo!(), expected: todo!(), facts: todo!() }
/// }
/// ```
pub struct DetachedTypedB1<'s, 'b, 'a> {
    archive: &'s B1Archive<'b, 'a>,
    expected: B1StageExpectation,
    facts: TypedB1Facts,
}

/// Verify complete original selected archive bytes and typed ancestry using
/// only the independently expected B1 cut/footer/H/coverage. This is the
/// detached read-only inspection branch, not source custody or new writer.
pub fn verify_detached_typed_b1<'s, 'b, 'a>(
    archive: &'s B1Archive<'b, 'a>,
    expected: B1StageExpectation,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<DetachedTypedB1<'s, 'b, 'a>> {
    if !archive.same_ledger(g)
        || archive.cut() != expected.cut
        || archive.footer() != expected.footer
        || archive.cut().position == 0
    {
        return Err(error(ErrorCode::Denied));
    }
    let mut roster = g.try_retained_vector(n(archive.members().len())?)?;
    let result = (|| {
        for original in archive.members() {
            step(g, c, 1)?;
            push(
                &mut roster,
                ExpectedMember {
                    kind: original.kind,
                    writer: original.writer,
                    object: original.object,
                    bytes: original.bytes,
                },
            )?;
        }
        let bound = compare_snapshot(
            archive,
            SnapshotExpectation {
                cut: expected.cut,
                members: roster.as_slice(),
            },
            g,
            c,
        )?;
        if bound.high_water() != expected.high_water || bound.coverage() != Some(expected.coverage)
        {
            return Err(invalid());
        }
        replay_archived_members(
            archive,
            roster.as_slice(),
            &[],
            expected,
            None,
            g,
            c,
            |_, facts, _, _| Ok(facts),
        )
    })();
    roster.release_checked()?;
    let facts = result?;
    step(g, c, 0)?;
    Ok(DetachedTypedB1 {
        archive,
        expected,
        facts,
    })
}
impl<'a> DetachedTypedB1<'_, '_, 'a> {
    pub fn facts(&self) -> TypedB1Facts {
        self.facts
    }

    /// Exactly the same detached selected-only B1 inspection twice, each
    /// from separate reported target member backing, not from source slices
    /// or a reused first readback. The host separately must retain/recheck
    /// the actual pinned archive and concrete original target through both
    /// independent observations and their known checked disposal.
    pub fn verify_independent_readonly_target(
        &self,
        first: &[ExpectedMember<'_>],
        second: &[ExpectedMember<'_>],
        points: &[B1StagePointExpectation<'_>],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<B1StageSemanticReadback> {
        if !lineage.matches_grant(g)
            || !self.archive.same_ledger(g)
            || first.len() != self.archive.members().len()
            || second.len() != self.archive.members().len()
        {
            return Err(error(ErrorCode::Denied));
        }
        for ((original, a), b) in self.archive.members().iter().zip(first).zip(second) {
            step(g, c, 1)?;
            if core::ptr::eq(original.bytes, a.bytes)
                || core::ptr::eq(original.bytes, b.bytes)
                || core::ptr::eq(a.bytes, b.bytes)
                || (a.kind, a.writer, a.object) != (b.kind, b.writer, b.object)
            {
                return Err(invalid());
            }
        }
        for observed in [first, second] {
            let bound = compare_snapshot(
                self.archive,
                SnapshotExpectation {
                    cut: self.expected.cut,
                    members: observed,
                },
                g,
                c,
            )?;
            if bound.high_water() != self.expected.high_water
                || bound.coverage() != Some(self.expected.coverage)
            {
                return Err(invalid());
            }
            let pack = assemble_b1(
                SnapshotExpectation {
                    cut: self.expected.cut,
                    members: observed,
                },
                g,
                c,
            )?;
            let result = (|| {
                let rebuilt = inspect_b1(pack.as_slice(), g, c)?;
                let checked = (|| {
                    if rebuilt.cut() != self.expected.cut
                        || rebuilt.footer() != self.expected.footer
                    {
                        return Err(invalid());
                    }
                    replay_archived_members(
                        &rebuilt,
                        observed,
                        points,
                        self.expected,
                        None,
                        g,
                        c,
                        |_, facts, _, _| Ok(facts),
                    )
                })();
                rebuilt.release_checked()?;
                checked
            })();
            pack.release_checked()?;
            if result? != self.facts {
                return Err(invalid());
            }
        }
        step(g, c, 0)?;
        Ok(B1StageSemanticReadback {
            readback: B1StageReadback {
                cut: self.expected.cut,
                footer: self.expected.footer,
                count: n(first.len())?,
                facts: self.facts,
            },
            checked_points: n(points.len())?,
        })
    }
}

/// Independently expected live row in a selected source import inventory;
/// source version is comparison evidence, never a target write coordinate.
#[derive(Clone, Copy)]
pub struct B1ImportRowExpectation<'e> {
    pub key: &'e [u8],
    pub row: &'e [u8],
    pub source_version: u64,
}
/// Exactly one explicitly selected source object and its entire live
/// inventory at the original B1 cut, in owner canonical order.
#[derive(Clone, Copy)]
pub struct B1ImportObjectExpectation<'e> {
    pub source_object: [u8; 16],
    pub created_at: u64,
    pub descriptor_epoch: u64,
    pub descriptor: &'e [u8],
    pub rows: &'e [B1ImportRowExpectation<'e>],
}
/// Inert source copy input comparison, privately constructed from the exact
/// retained detached typed archive. No target ID, receipt, mutation permit
/// or ordinary disclosure. A separately qualified host must retain and
/// recheck the actual pinned source, current policy and target authorization.
///
/// ```compile_fail
/// fn forge<'s,'e,'v,'b,'a>() -> samueldb_backup::DetachedImportSelection<'s,'e,'v,'b,'a> {
///     samueldb_backup::DetachedImportSelection {
///         source: todo!(), objects: todo!(), lineage: todo!()
///     }
/// }
/// ```
pub struct DetachedImportSelection<'s, 'e, 'v, 'b, 'a> {
    source: &'s DetachedTypedB1<'v, 'b, 'a>,
    objects: &'e [B1ImportObjectExpectation<'e>],
    lineage: samueldb_resource::AttemptLineage<'a>,
}
impl<'s, 'e, 'v, 'b, 'a> DetachedImportSelection<'s, 'e, 'v, 'b, 'a> {
    pub fn source_cut(&self) -> B1Cut {
        self.source.expected.cut
    }
    pub fn source_footer(&self) -> [u8; 32] {
        self.source.expected.footer
    }
    /// Only return the independently supplied/owner-compared source copy
    /// inputs. Neither the archive outcome ledger nor old grants are exposed.
    pub fn objects(&self) -> &[B1ImportObjectExpectation<'e>] {
        self.objects
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        self.source
            .check_import_inventory(self.objects, self.lineage, g, c)
    }
}
impl<'v, 'b, 'a> DetachedTypedB1<'v, 'b, 'a> {
    /// Use actual owner-produced history only inside this module;
    /// explicit cleanup before any borrowed typed value escapes.
    fn inspect_original_history<R>(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
        visit: impl FnOnce(
            &samueldb_checkpoint::SelectedMixedHistory<'b, 'a>,
            &mut RequestGrant<'a>,
            &AtomicBool,
        ) -> Result<R>,
    ) -> Result<R> {
        if !self.archive.same_ledger(g) {
            return Err(error(ErrorCode::Denied));
        }
        let mut roster = g.try_retained_vector(n(self.archive.members().len())?)?;
        let result = (|| {
            for original in self.archive.members() {
                step(g, c, 1)?;
                push(
                    &mut roster,
                    ExpectedMember {
                        kind: original.kind,
                        writer: original.writer,
                        object: original.object,
                        bytes: original.bytes,
                    },
                )?;
            }
            replay_archived_members(
                self.archive,
                roster.as_slice(),
                &[],
                self.expected,
                None,
                g,
                c,
                |history, facts, g, c| {
                    if facts != self.facts {
                        return Err(invalid());
                    }
                    visit(history, g, c)
                },
            )
        })();
        roster.release_checked()?;
        result
    }
    /// Compare a distinct explicit source-object selection (not implicit
    /// copy-all); each selected object's complete current live inventory
    /// must agree. No source outcomes, tombstones, operation IDs or grants
    /// enter target mutation admission.
    pub fn verify_import_inventory<'s, 'e>(
        &'s self,
        objects: &'e [B1ImportObjectExpectation<'e>],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<DetachedImportSelection<'s, 'e, 'v, 'b, 'a>> {
        self.check_import_inventory(objects, lineage, g, c)?;
        Ok(DetachedImportSelection {
            source: self,
            objects,
            lineage,
        })
    }
    fn check_import_inventory(
        &self,
        objects: &[B1ImportObjectExpectation<'_>],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        if !lineage.matches_grant(g) || !self.archive.same_ledger(g) || objects.is_empty() {
            return Err(error(ErrorCode::Denied));
        }
        let mut previous = None;
        for object in objects {
            step(g, c, 1)?;
            if u128::from_be_bytes(object.source_object) < 2
                || previous.is_some_and(|id| id >= object.source_object)
            {
                return Err(invalid());
            }
            previous = Some(object.source_object);
        }
        self.inspect_original_history(g, c, |history, g, c| {
            for object in objects {
                step(g, c, 1)?;
                let inventory = history
                    .live_inventory_at(object.source_object, self.expected.cut.position, g, c)?
                    .ok_or_else(invalid)?;
                let checked = (|| {
                    let descriptor = inventory.descriptor();
                    if inventory.frontier() != self.expected.cut.position
                        || descriptor.object != object.source_object
                        || descriptor.created_at != object.created_at
                        || descriptor.epoch != object.descriptor_epoch
                        || inventory.members().len() != object.rows.len()
                    {
                        return Err(invalid());
                    }
                    compare_import_bytes(descriptor.bytes, object.descriptor, g, c)?;
                    for (actual, expected) in inventory.members().iter().zip(object.rows) {
                        step(g, c, 1)?;
                        if actual.object != object.source_object
                            || actual.position != expected.source_version
                        {
                            return Err(invalid());
                        }
                        compare_import_bytes(actual.key, expected.key, g, c)?;
                        compare_import_bytes(
                            actual.value.ok_or_else(invalid)?,
                            expected.row,
                            g,
                            c,
                        )?;
                    }
                    step(g, c, 0)
                })();
                inventory.release_checked()?;
                checked?;
            }
            step(g, c, 0)
        })
    }
}
fn compare_import_bytes(
    a: &[u8],
    b: &[u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    if a.len() != b.len() {
        return Err(invalid());
    }
    g.check_input_bytes(n(a.len())?)?;
    for (x, y) in a.chunks(64).zip(b.chunks(64)) {
        step(g, c, n(x.len())?)?;
        if x != y {
            return Err(invalid());
        }
    }
    Ok(())
}

/// One actual detached B1 selected point source lease in the existing
/// local historical diagnostic profile. The source archive's concrete
/// physical pin and exact provider work/retention are separate host custody.
#[cfg(feature = "archive-history-source-fixture")]
pub struct DetachedB1HistorySourceLease<'q, 'v, 'b, 'r, 'p, 'a> {
    source: &'q DetachedTypedB1<'v, 'b, 'a>,
    slot: samueldb_core::HistoryFixtureSourceSlot<'r, 'p, 'a>,
    origin: samueldb_storage_api::HistoricalFixtureOrigin,
    phase: std::cell::Cell<HistorySourceFixturePhase>,
    work: FixtureSourceWorkCell<'r, 'p, 'a>,
    lineage: samueldb_resource::AttemptLineage<'a>,
}
#[cfg(feature = "archive-history-source-fixture")]
impl<'v, 'b, 'a> DetachedTypedB1<'v, 'b, 'a> {
    fn fixture_b1_binding(&self) -> samueldb_storage_api::HistoricalFixtureBinding {
        let cut = self.expected.cut;
        samueldb_storage_api::HistoricalFixtureBinding {
            store: cut.store,
            source_digest: self.expected.footer,
            extent_digest: [0; 32],
            base_frontier: cut.position,
            commit: cut.position,
            catalog_epoch: cut.catalog_epoch,
        }
    }
    fn recheck_b1_source(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        self.inspect_original_history(g, c, |_, _, _| Ok(()))
    }
    /// Exact explicitly selected B1-only original source slot and current
    /// policy permit. H1 extent or earlier point cannot be substituted.
    pub fn bind_history_fixture_source<'q, 'r, 'p>(
        &'q self,
        slot: samueldb_core::HistoryFixtureSourceSlot<'r, 'p, 'a>,
        attempt: &samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<DetachedB1HistorySourceLease<'q, 'v, 'b, 'r, 'p, 'a>> {
        validate_history_fixture_source(&slot, attempt, permit, g, c)?;
        if attempt.point_kind() != samueldb_core::HistoryFixturePointKind::B1
            || slot.point_kind() != samueldb_core::HistoryFixturePointKind::B1
            || fixture_binding_from_point(attempt.point()) != self.fixture_b1_binding()
            || self.expected.cut.position == 0
        {
            return Err(error(ErrorCode::Denied));
        }
        self.recheck_b1_source(g, c)?;
        validate_history_fixture_source(&slot, attempt, permit, g, c)?;
        Ok(DetachedB1HistorySourceLease {
            source: self,
            slot,
            origin: samueldb_storage_api::HistoricalFixtureOrigin::fixture_marker(),
            phase: std::cell::Cell::new(HistorySourceFixturePhase::Fresh),
            work: FixtureSourceWorkCell::fresh(),
            lineage: attempt.lineage(),
        })
    }
    fn observe_b1_fixture_point<'q>(
        &'q self,
        object: [u8; 16],
        key: &'q [u8],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_storage_api::HistoricalPointFactFixture<'q, 'a>> {
        use samueldb_storage_api::{
            HistoricalReadFixture, HistoryDescriptorInput, HistoryPointInput, HistoryReportedPoint,
        };
        if !lineage.matches_grant(g) || u128::from_be_bytes(object) < 2 {
            return Err(error(ErrorCode::Denied));
        }
        let expected = self.fixture_b1_binding();
        let (descriptor, row) = self.inspect_original_history(g, c, |history, g, c| {
            let descriptor = history
                .descriptor_at(object, expected.commit, g, c)?
                .ok_or_else(|| error(ErrorCode::Denied))?;
            let row = history.row_at(object, key, expected.commit, g, c)?;
            Ok((descriptor, row))
        })?;
        let read = HistoricalReadFixture::begin_b1(
            expected,
            object,
            key,
            HistoryDescriptorInput {
                binding: expected,
                object: descriptor.object,
                created_at: descriptor.created_at,
                bytes: descriptor.bytes,
            },
            lineage,
            g,
            c,
        )?;
        let (observed_object, observed_key, point) = match row {
            None => (object, key, HistoryReportedPoint::Absent),
            Some(row) => match row.value {
                None => (
                    row.object,
                    row.key,
                    HistoryReportedPoint::Tombstone {
                        position: row.position,
                    },
                ),
                Some(value) => (
                    row.object,
                    row.key,
                    HistoryReportedPoint::Live {
                        position: row.position,
                        row: value,
                    },
                ),
            },
        };
        let fact = read.observe(
            HistoryPointInput {
                binding: expected,
                object: observed_object,
                descriptor_created_at: descriptor.created_at,
                descriptor_bytes: descriptor.bytes,
                key: observed_key,
                point,
            },
            g,
            c,
        )?;
        self.recheck_b1_source(g, c)?;
        fact.check_original(g, c)?;
        Ok(fact)
    }
}
#[cfg(feature = "archive-history-source-fixture")]
impl<'q, 'v, 'b, 'r, 'p, 'a> DetachedB1HistorySourceLease<'q, 'v, 'b, 'r, 'p, 'a> {
    pub fn observe_point<'o>(
        &'o self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_storage_api::HistoricalPointFactFixture<'o, 'a>> {
        validate_history_fixture_source(&self.slot, attempt, permit, g, c)?;
        if self.phase.get() != HistorySourceFixturePhase::Fresh {
            return Err(error(ErrorCode::Denied));
        }
        self.phase.set(HistorySourceFixturePhase::Refused);
        self.work.begin(&self.slot, attempt, g)?;
        let observed = (|| {
            let point = self.slot.point();
            let fact = self
                .source
                .observe_b1_fixture_point(point.object, point.key, self.lineage, g, c)?
                .bind_fixture_origin(&self.origin, g, c)?;
            validate_history_fixture_source(&self.slot, attempt, permit, g, c)?;
            Ok(fact)
        })();
        let fact = match observed {
            Ok(fact) => fact,
            Err(e) => {
                self.work.finish(g)?;
                return Err(e);
            }
        };
        self.phase.set(HistorySourceFixturePhase::Observed);
        Ok(fact)
    }
    pub fn complete_point<'o>(
        &'o self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        permit: &samueldb_security::HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        completion: samueldb_storage_api::HistoricalFixtureCompletion<'o, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<HistoryFixtureSourceCompletion<'o, 'a>> {
        validate_history_fixture_source(&self.slot, attempt, permit, g, c)?;
        if self.phase.get() != HistorySourceFixturePhase::Observed {
            return Err(error(ErrorCode::Denied));
        }
        self.origin.check_completion(&completion, g, c)?;
        self.phase.set(HistorySourceFixturePhase::Refused);
        self.source.recheck_b1_source(g, c)?;
        validate_history_fixture_source(&self.slot, attempt, permit, g, c)?;
        self.work.finish(g)?;
        self.phase.set(HistorySourceFixturePhase::Settled);
        Ok(HistoryFixtureSourceCompletion {
            original: completion,
        })
    }
    pub fn recheck_completed_source(
        &self,
        prepared: &samueldb_core::HistoryFixturePrepared<'_, 'p, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        if !self.lineage.matches_grant(g) || self.phase.get() != HistorySourceFixturePhase::Settled
        {
            return Err(error(ErrorCode::Denied));
        }
        self.slot.recheck_prepared(prepared, g)?;
        let observed = (|| {
            step(g, c, 1)?;
            self.source.recheck_b1_source(g, c)?;
            self.slot.recheck_prepared(prepared, g)?;
            step(g, c, 1)
        })();
        if let Err(e) = observed {
            self.slot.invalidate()?;
            return Err(e);
        }
        Ok(())
    }
    pub fn into_prepared_source_slot(
        self,
        prepared: &samueldb_core::HistoryFixturePrepared<'_, 'p, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_core::HistoryFixtureSourceSlot<'r, 'p, 'a>> {
        self.recheck_completed_source(prepared, g, c)?;
        Ok(self.slot)
    }
    pub fn invalidate(&self) -> Result<()> {
        self.slot.invalidate()
    }
}

/// Independent expected target operation identity and committed position,
/// supplied by the target owner, not copied from the source receipt ledger.
#[cfg(feature = "archive-typed-fixture")]
pub struct CopyTargetOperation<'e> {
    pub tx: [u8; 16],
    pub key: samueldb_wal::OperationKey<'e>,
    pub window: u64,
    pub digest: [u8; 32],
    pub origin: samueldb_checkpoint::WalCoordinate,
    pub terminal: samueldb_checkpoint::WalCoordinate,
    pub object: Option<[u8; 16]>,
    pub position: u64,
}
#[cfg(feature = "archive-typed-fixture")]
pub struct CopyTargetRow<'e> {
    /// Original live member identity in the checked source inventory;
    /// never interpreted as a target identity or write coordinate.
    pub source_key: &'e [u8],
    pub source_version: u64,
    pub key: &'e [u8],
    pub value: &'e [u8],
    pub target_version: u64,
}
/// Explicit mapping in original selected-source order. Exact target
/// descriptors and mapped row bytes come from independently checked
/// Catalog/Encoding expectations; Backup does not derive mapping semantics.
#[cfg(feature = "archive-typed-fixture")]
pub struct CopyTargetObject<'e> {
    pub source_object: [u8; 16],
    pub target_object: [u8; 16],
    pub created_at: u64,
    pub epoch: u64,
    pub descriptor: &'e [u8],
    pub rows: &'e [CopyTargetRow<'e>],
}
/// The two private comparison states are deliberately distinct; an empty
/// target row inventory does not prove a complete import.
#[cfg(feature = "archive-typed-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CopyTargetStage {
    CatalogOnly,
    LiveRowsCompared,
}
#[cfg(feature = "archive-typed-fixture")]
#[derive(Clone, Copy)]
pub struct CopyTargetExpectation<'e> {
    pub context: samueldb_wal::WalContext,
    pub digest: [u8; 32],
    pub high_water: u128,
    pub frontier: u64,
    pub epoch: u64,
    pub coverage: Option<samueldb_checkpoint::WalCoordinate>,
    pub stage: CopyTargetStage,
    pub objects: &'e [CopyTargetObject<'e>],
    pub operations: &'e [CopyTargetOperation<'e>],
}
/// Exact complete retained Transaction roster projection, including every
/// future canonical row request and its source member mapping. No future
/// digest or prospective physical image can prove actual current completion.
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub struct CopyRosterPlan<'e> {
    pub context: samueldb_wal::WalContext,
    pub high_water: u128,
    pub epoch: u64,
    pub objects: &'e [CopyTargetObject<'e>],
    pub operations: &'e [CopyTargetOperation<'e>],
    /// One canonical write request per row operation, in retained roster order.
    pub requests: &'e [&'e [u8]],
}
/// Logical progress only after exact independently observed closed replay.
/// Next does not authorize submission; a malformed/torn/unknown observation
/// returns refusal instead of incorrectly classifying it as missing.
#[cfg(feature = "private-staging-plan-disposition-fixture")]
#[derive(Debug, Eq, PartialEq)]
pub enum CopyRosterStatus {
    Complete,
    Next {
        index: u64,
        position: u64,
        origin: samueldb_checkpoint::WalCoordinate,
        terminal: samueldb_checkpoint::WalCoordinate,
    },
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
#[derive(Debug, Eq, PartialEq)]
pub struct CopyRosterObservation {
    status: CopyRosterStatus,
    completed: u64,
    total: u64,
    rows: u64,
    digest: [u8; 32],
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl CopyRosterObservation {
    pub fn status(&self) -> &CopyRosterStatus {
        &self.status
    }
    pub fn completed_rows_stages(&self) -> u64 {
        self.completed
    }
    pub fn total_row_stages(&self) -> u64 {
        self.total
    }
    pub fn row_count(&self) -> u64 {
        self.rows
    }
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
}
/// No write/disclosure capability; only the matched independent scoped
/// observation. Host retains original physical source and target identities.
#[cfg(feature = "archive-typed-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CopyTargetComparison {
    stage: CopyTargetStage,
    frontier: u64,
    objects: u64,
    rows: u64,
}
#[cfg(feature = "archive-typed-fixture")]
impl CopyTargetComparison {
    pub fn stage(&self) -> CopyTargetStage {
        self.stage
    }
    pub fn frontier(&self) -> u64 {
        self.frontier
    }
    pub fn object_count(&self) -> u64 {
        self.objects
    }
    pub fn row_count(&self) -> u64 {
        self.rows
    }
}
/// One expected privately inspected target prefix and two independently
/// acquired readbacks. Equal-byte observations alone attest no provider.
#[cfg(feature = "archive-typed-fixture")]
pub struct IndependentCopyPrefix<'s, 'b, 'a, 'e> {
    pub first: &'s samueldb_wal::SegmentScan<'b, 'a>,
    pub second: &'s samueldb_wal::SegmentScan<'b, 'a>,
    pub expected: &'s CopyTargetExpectation<'e>,
}

/// Exact logical relationship of the unchanged catalog-only base to a
/// separate prospective complete-row inspection. Never a writer permit,
/// physical drain proof, installed state, or original operation receipt.
#[cfg(feature = "archive-typed-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CopyContinuationComparison {
    catalog: CopyTargetComparison,
    prospective: CopyTargetComparison,
}
#[cfg(feature = "archive-typed-fixture")]
impl CopyContinuationComparison {
    pub fn catalog(&self) -> CopyTargetComparison {
        self.catalog
    }
    pub fn prospective(&self) -> CopyTargetComparison {
        self.prospective
    }
}
/// Inert report tied to the exact borrowed prospective image input.
/// It is not Transaction plan provenance, approval, a writer, or a receipt.
/// No ordinary consumer can upgrade this comparison to a release token.
#[cfg(feature = "archive-typed-fixture")]
pub struct PlannedCopyComparison<'p> {
    planned: &'p [u8],
    comparison: CopyContinuationComparison,
    source_cut: crate::B1Cut,
    source_footer: [u8; 32],
    target: samueldb_wal::WalContext,
    target_digest: [u8; 32],
}
#[cfg(feature = "archive-typed-fixture")]
impl PlannedCopyComparison<'_> {
    pub fn comparison(&self) -> CopyContinuationComparison {
        self.comparison
    }
    /// Exact original input identity, not merely a separately equal copy.
    pub fn matches_planned_input(&self, image: &[u8]) -> bool {
        core::ptr::eq(self.planned, image)
    }
    pub fn source_cut(&self) -> crate::B1Cut {
        self.source_cut
    }
    pub fn source_footer(&self) -> [u8; 32] {
        self.source_footer
    }
    pub fn target_context(&self) -> samueldb_wal::WalContext {
        self.target
    }
    pub fn target_digest(&self) -> [u8; 32] {
        self.target_digest
    }
}
/// Neutral intended first operation derived by the original Transaction
/// plan owner. The host independently binds current selected review/policy.
#[cfg(feature = "archive-typed-fixture")]
pub struct CopyNextRequest<'e> {
    pub operation: &'e CopyTargetOperation<'e>,
    pub request: &'e [u8],
}

/// Inert exact intended first operation comparison against the fully
/// checked selected source inventory and independently inspected image.
/// No authority, admission, write result, receipt, or later-op readiness.
#[cfg(feature = "archive-typed-fixture")]
pub struct CopyNextRequestComparison<'p, 'e, 'a> {
    planned: PlannedCopyComparison<'p>,
    request: &'e [u8],
    selection: &'e [B1ImportObjectExpectation<'e>],
    lineage: samueldb_resource::AttemptLineage<'a>,
    base_bytes: usize,
    operation_count: usize,
    epoch: u64,
    high_water: u128,
    position: u64,
    origin: samueldb_checkpoint::WalCoordinate,
    terminal: samueldb_checkpoint::WalCoordinate,
    row_count: u64,
}
#[cfg(feature = "archive-typed-fixture")]
impl CopyNextRequestComparison<'_, '_, '_> {
    pub fn planned(&self) -> &PlannedCopyComparison<'_> {
        &self.planned
    }
    pub fn matches_request_input(&self, request: &[u8]) -> bool {
        core::ptr::eq(self.request, request)
    }
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn origin(&self) -> samueldb_checkpoint::WalCoordinate {
        self.origin
    }
    pub fn terminal(&self) -> samueldb_checkpoint::WalCoordinate {
        self.terminal
    }
    pub fn row_count(&self) -> u64 {
        self.row_count
    }
}
/// Exact observed logical terminal prefix, not a native append receipt,
/// current policy decision, physical provenance, or publication authority.
#[cfg(feature = "archive-typed-fixture")]
#[derive(Debug, Eq, PartialEq)]
pub struct CopyNextObservation {
    position: u64,
    terminal: samueldb_checkpoint::WalCoordinate,
    rows: u64,
    digest: [u8; 32],
}
#[cfg(feature = "archive-typed-fixture")]
impl CopyNextObservation {
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn terminal(&self) -> samueldb_checkpoint::WalCoordinate {
        self.terminal
    }
    pub fn row_count(&self) -> u64 {
        self.rows
    }
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
}
#[cfg(feature = "archive-typed-fixture")]
impl<'a> DetachedImportSelection<'_, '_, '_, '_, 'a> {
    /// Compare complete target history from a fresh independent active
    /// genesis prefix. All objects, rows and terminal operations must match.
    /// This never promotes a target or resolves an unknown write.
    pub fn compare_private_copy_target(
        &self,
        actual: &samueldb_wal::SegmentScan<'_, 'a>,
        expected: &CopyTargetExpectation<'_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<CopyTargetComparison> {
        if !self.lineage.matches_grant(g)
            || expected.context.store == self.source_cut().store
            || expected.objects.len() != self.objects.len()
        {
            return Err(error(ErrorCode::Denied));
        }
        self.recheck(g, c)?;
        let history = samueldb_checkpoint::verify_genesis_active_fixture(
            actual,
            expected.context,
            expected.digest,
            g,
            c,
        )?;
        let result = self.compare_target_history(&history, expected, false, g, c);
        history.release_checked()?;
        let matched = result?;
        self.recheck(g, c)?;
        step(g, c, 0)?;
        Ok(matched)
    }

    /// Independently re-read both observations of one private target prefix.
    /// Distinct backing and exact bytes are necessary logical checks, not
    /// proof of physical provenance. The original host must retain the
    /// actual same target identity, independently reacquire each observation,
    /// and settle source/target custody around this comparison.
    pub fn compare_independent_copy_target(
        &self,
        first: &samueldb_wal::SegmentScan<'_, 'a>,
        second: &samueldb_wal::SegmentScan<'_, 'a>,
        expected: &CopyTargetExpectation<'_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<CopyTargetComparison> {
        if !self.lineage.matches_grant(g)
            || !first.same_ledger(g)
            || !second.same_ledger(g)
            || core::ptr::eq(first.bytes(), second.bytes())
        {
            return Err(error(ErrorCode::Denied));
        }
        self.recheck(g, c)?;
        compare_import_bytes(first.bytes(), second.bytes(), g, c)?;
        let a = self.compare_private_copy_target(first, expected, g, c)?;
        let b = self.compare_private_copy_target(second, expected, g, c)?;
        if a != b {
            return Err(invalid());
        }
        self.recheck(g, c)?;
        step(g, c, 0)?;
        Ok(a)
    }

    /// Compare the complete independently re-read original catalog target
    /// and prospective full row prefix in one original selection/attempt.
    /// The added bytes are inspected only; never call this an authorized
    /// continuation, submission, recovery installation, or promotion.
    pub fn compare_private_copy_continuation(
        &self,
        base: IndependentCopyPrefix<'_, '_, 'a, '_>,
        prospective: IndependentCopyPrefix<'_, '_, 'a, '_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<CopyContinuationComparison> {
        let b = base.expected;
        let p = prospective.expected;
        if !self.lineage.matches_grant(g)
            || b.stage != CopyTargetStage::CatalogOnly
            || p.stage != CopyTargetStage::LiveRowsCompared
            || b.context != p.context
            || b.context.store == self.source_cut().store
            || b.epoch != p.epoch
            || b.high_water != p.high_water
            || b.frontier >= p.frontier
            || b.objects.len() != p.objects.len()
            || b.operations.len() >= p.operations.len()
            || !base.first.same_ledger(g)
            || !base.second.same_ledger(g)
            || !prospective.first.same_ledger(g)
            || !prospective.second.same_ledger(g)
        {
            return Err(error(ErrorCode::Denied));
        }
        // Refuse caller-constructed base observations borrowed directly
        // from either staged prefix. Independent physical provenance
        // remains a concrete host obligation.
        for original in [base.first.bytes(), base.second.bytes()] {
            for staged in [prospective.first.bytes(), prospective.second.bytes()] {
                step(g, c, 1)?;
                if staged.len() <= original.len() {
                    return Err(invalid());
                }
                let prefix = &staged[..original.len()];
                if core::ptr::eq(original, prefix) {
                    return Err(error(ErrorCode::Denied));
                }
                compare_import_bytes(original, prefix, g, c)?;
            }
        }
        // Same source identity maps to the same original target descriptor.
        // The independent replays verify their exact operation census against
        // these same bytes, not a second caller-proposed create history.
        for (original, staged) in b.objects.iter().zip(p.objects) {
            step(g, c, 1)?;
            if original.source_object != staged.source_object
                || original.target_object != staged.target_object
                || original.created_at != staged.created_at
                || original.epoch != staged.epoch
            {
                return Err(invalid());
            }
            compare_import_bytes(original.descriptor, staged.descriptor, g, c)?;
        }
        self.recheck(g, c)?;
        let catalog = self.compare_independent_copy_target(base.first, base.second, b, g, c)?;
        let prospective =
            self.compare_independent_copy_target(prospective.first, prospective.second, p, g, c)?;
        if catalog.row_count() != 0 || prospective.row_count() == 0 {
            return Err(invalid());
        }
        self.recheck(g, c)?;
        step(g, c, 0)?;
        Ok(CopyContinuationComparison {
            catalog,
            prospective,
        })
    }

    /// Compare the owner-supplied exact prospective bytes with *each*
    /// independent retained scratch-target readback and couple the unchanged
    /// independently inspected catalog-only original to both. Bytes here
    /// are neutral input: the static integrated host must independently
    /// retain and authenticate the actual Transaction plan/image owner.
    /// Never accepts the plan itself as a physical readback.
    pub fn compare_private_copy_planned_image<'p>(
        &self,
        base: IndependentCopyPrefix<'_, '_, 'a, '_>,
        prospective: IndependentCopyPrefix<'_, '_, 'a, '_>,
        planned: &'p [u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<PlannedCopyComparison<'p>> {
        if !self.lineage.matches_grant(g) || planned.is_empty() {
            return Err(error(ErrorCode::Denied));
        }
        for readback in [prospective.first.bytes(), prospective.second.bytes()] {
            step(g, c, 1)?;
            if core::ptr::eq(planned, readback) {
                return Err(error(ErrorCode::Denied));
            }
            compare_import_bytes(planned, readback, g, c)?;
        }
        let expected = prospective.expected;
        let comparison = self.compare_private_copy_continuation(base, prospective, g, c)?;
        self.recheck(g, c)?;
        step(g, c, 0)?;
        Ok(PlannedCopyComparison {
            planned,
            comparison,
            source_cut: self.source_cut(),
            source_footer: self.source_footer(),
            target: expected.context,
            target_digest: expected.digest,
        })
    }

    /// Verify exactly the first planned row-operation preimage and its
    /// complete ordered typed effects, not a later same-shaped operation.
    /// This rechecks the entire source and prospective mapping first, then
    /// delegates request decode and semantic history replay to their owners.
    /// Source policy and current actual retained custody remain separate
    /// static owner checks; a diagnostic result cannot authorize StageNext.
    pub fn compare_private_copy_next_request<'p, 'e>(
        &'e self,
        base: IndependentCopyPrefix<'_, '_, 'a, '_>,
        prospective: IndependentCopyPrefix<'_, '_, 'a, '_>,
        planned: &'p [u8],
        intended: CopyNextRequest<'e>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<CopyNextRequestComparison<'p, 'e, 'a>> {
        let index = base.expected.operations.len();
        let base_bytes = base.first.bytes().len();
        let operation_count = index.checked_add(1).ok_or_else(shortage)?;
        let expected = prospective.expected;
        let first = expected.operations.get(index).ok_or_else(invalid)?;
        let next = intended.operation;
        step(g, c, 1)?;
        if first.object.is_some()
            || next.object.is_some()
            || first.key.kind != "d1c.write"
            || first.position != base.expected.frontier.checked_add(1).ok_or_else(shortage)?
            || first.position != next.position
            || first.tx != next.tx
            || first.window != next.window
            || first.digest != next.digest
            || first.origin != next.origin
            || first.terminal != next.terminal
            || first.key.tenant != next.key.tenant
            || first.key.client != next.key.client
        {
            return Err(invalid());
        }
        compare_import_bytes(first.key.kind.as_bytes(), next.key.kind.as_bytes(), g, c)?;
        compare_import_bytes(first.key.key, next.key.key, g, c)?;
        let actual = prospective.first;
        let report = self.compare_private_copy_planned_image(base, prospective, planned, g, c)?;
        let history = samueldb_checkpoint::verify_genesis_active_fixture(
            actual,
            expected.context,
            expected.digest,
            g,
            c,
        )?;
        let result = match history.rows_for_operation(index) {
            Some(rows) if !rows.is_empty() => {
                compare_next_request_rows(rows, expected, next, intended.request, g, c)
            }
            _ => Err(invalid()),
        };
        history.release_checked()?;
        let row_count = result?;
        self.recheck(g, c)?;
        step(g, c, 0)?;
        Ok(CopyNextRequestComparison {
            planned: report,
            request: intended.request,
            selection: self.objects,
            lineage: self.lineage,
            base_bytes,
            operation_count,
            epoch: expected.epoch,
            high_water: expected.high_water,
            position: next.position,
            origin: next.origin,
            terminal: next.terminal,
            row_count,
        })
    }

    /// Reconcile two independently acquired post-effect observations with
    /// the exact previously checked next request and its original source
    /// selection. Accepts only the first terminal prefix, even if the
    /// intended complete image includes later operations. This is observed
    /// logical evidence, not physical append/barrier or publication proof;
    /// the qualified host must independently establish original target
    /// identity, durable effect and acquisition provenance before using it.
    pub fn compare_private_copy_next_observation(
        &self,
        prior: &CopyNextRequestComparison<'_, '_, 'a>,
        first: &samueldb_wal::SegmentScan<'_, 'a>,
        second: &samueldb_wal::SegmentScan<'_, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<CopyNextObservation> {
        if !self.lineage.matches_grant(g)
            || !prior.lineage.matches_grant(g)
            || !core::ptr::eq(self.objects, prior.selection)
            || self.source_cut() != prior.planned.source_cut
            || self.source_footer() != prior.planned.source_footer
            || !first.same_ledger(g)
            || !second.same_ledger(g)
            || core::ptr::eq(first.bytes(), second.bytes())
        {
            return Err(error(ErrorCode::Denied));
        }
        self.recheck(g, c)?;
        compare_import_bytes(first.bytes(), second.bytes(), g, c)?;
        for scan in [first, second] {
            step(g, c, 1)?;
            let bytes = scan.bytes();
            if scan.context() != prior.planned.target
                || !scan.complete()
                || scan.sealed()
                || scan.has_open_batch()
                || scan.last_commit() != prior.position
                || bytes.len() <= prior.base_bytes
                || scan.records().last().map(|record| record.ordinal())
                    != Some(prior.terminal.ordinal)
            {
                return Err(invalid());
            }
            let prefix = prior
                .planned
                .planned
                .get(..bytes.len())
                .ok_or_else(invalid)?;
            if core::ptr::eq(prefix, bytes) {
                return Err(error(ErrorCode::Denied));
            }
            compare_import_bytes(prefix, bytes, g, c)?;
            let history = samueldb_checkpoint::verify_genesis_active_fixture(
                scan,
                prior.planned.target,
                scan.observed_digest(),
                g,
                c,
            )?;
            let check = (|| {
                let index = prior.operation_count.checked_sub(1).ok_or_else(invalid)?;
                if history.frontier() != prior.position
                    || history.catalog_epoch() != prior.epoch
                    || history.high_water() != prior.high_water
                    || history.physical() != Some(prior.terminal)
                    || history.operations().len() != prior.operation_count
                    || n(history.rows().len())? != prior.row_count
                    || history
                        .rows_for_operation(index)
                        .map(|rows| rows.len())
                        .map(n)
                        .transpose()?
                        != Some(prior.row_count)
                {
                    return Err(invalid());
                }
                let operation = history.operations().get(index).ok_or_else(invalid)?;
                if operation.origin() != prior.origin
                    || operation.terminal() != Some(prior.terminal)
                    || operation.object().is_some()
                    || !matches!(operation.outcome(), samueldb_checkpoint::MixedOutcome::Written { position } if position == prior.position)
                {
                    return Err(invalid());
                }
                step(g, c, 0)
            })();
            history.release_checked()?;
            check?;
        }
        self.recheck(g, c)?;
        step(g, c, 0)?;
        Ok(CopyNextObservation {
            position: prior.position,
            terminal: prior.terminal,
            rows: prior.row_count,
            digest: first.observed_digest(),
        })
    }

    /// Compare the entire retained plan/source mapping against the actual
    /// independent complete current target prefix. Every committed operation
    /// is an exact original roster prefix member; future typed requests are
    /// validated but never supplied as physical proof. Static owner still
    /// independently establishes exact plan, native custody, current source
    /// permission and known terminal disposition before this diagnostic use.
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    pub fn compare_private_copy_roster(
        &self,
        first: &samueldb_wal::SegmentScan<'_, 'a>,
        second: &samueldb_wal::SegmentScan<'_, 'a>,
        expected_digest: [u8; 32],
        plan: &CopyRosterPlan<'_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<CopyRosterObservation> {
        if !self.lineage.matches_grant(g)
            || plan.context.store == self.source_cut().store
            || plan.objects.len() != self.objects.len()
            || !first.same_ledger(g)
            || !second.same_ledger(g)
            || core::ptr::eq(first.bytes(), second.bytes())
        {
            return Err(error(ErrorCode::Denied));
        }
        self.recheck(g, c)?;
        compare_import_bytes(first.bytes(), second.bytes(), g, c)?;
        let epoch = usize::try_from(plan.epoch).map_err(|_| shortage())?;
        if epoch == 0
            || epoch != plan.objects.len()
            || u128::from(plan.epoch).checked_add(1) != Some(plan.high_water)
            || epoch.checked_add(plan.requests.len()) != Some(plan.operations.len())
        {
            return Err(invalid());
        }
        validate_copy_roster_plan(self.objects, plan, g, c)?;
        let check = |scan: &samueldb_wal::SegmentScan<'_, 'a>,
                     g: &mut RequestGrant<'a>,
                     c: &AtomicBool|
         -> Result<(usize, u64)> {
            let history = samueldb_checkpoint::verify_genesis_active_fixture(
                scan,
                plan.context,
                expected_digest,
                g,
                c,
            )?;
            let result = (|| {
                let count = history.operations().len();
                if count < epoch || count > plan.operations.len() {
                    return Err(invalid());
                }
                let operation = plan
                    .operations
                    .get(count.checked_sub(1).ok_or_else(invalid)?)
                    .ok_or_else(invalid)?;
                let expected = CopyTargetExpectation {
                    context: plan.context,
                    digest: expected_digest,
                    high_water: plan.high_water,
                    frontier: operation.position,
                    epoch: plan.epoch,
                    coverage: Some(operation.terminal),
                    stage: CopyTargetStage::LiveRowsCompared,
                    objects: plan.objects,
                    operations: &plan.operations[..count],
                };
                let compared = self.compare_target_history(&history, &expected, true, g, c)?;
                // Match every actual committed row's original canonical
                // request order as well as the complete filtered live census.
                for index in epoch..count {
                    step(g, c, 1)?;
                    let rows = history.rows_for_operation(index).ok_or_else(invalid)?;
                    if rows.is_empty() {
                        return Err(invalid());
                    }
                    compare_next_request_rows(
                        rows,
                        &expected,
                        &plan.operations[index],
                        plan.requests[index - epoch],
                        g,
                        c,
                    )?;
                }
                Ok((count, compared.row_count()))
            })();
            history.release_checked()?;
            result
        };
        let (count, rows) = check(first, g, c)?;
        if check(second, g, c)? != (count, rows) {
            return Err(invalid());
        }
        let completed = n(count.checked_sub(epoch).ok_or_else(invalid)?)?;
        let total = n(plan.requests.len())?;
        let status = match plan.operations.get(count) {
            None if completed == total => CopyRosterStatus::Complete,
            Some(next) if completed < total => CopyRosterStatus::Next {
                index: completed,
                position: next.position,
                origin: next.origin,
                terminal: next.terminal,
            },
            _ => return Err(invalid()),
        };
        self.recheck(g, c)?;
        step(g, c, 0)?;
        Ok(CopyRosterObservation {
            status,
            completed,
            total,
            rows,
            digest: expected_digest,
        })
    }

    fn compare_target_history(
        &self,
        history: &samueldb_checkpoint::SelectedMixedHistory<'_, 'a>,
        e: &CopyTargetExpectation<'_>,
        full_roster: bool,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<CopyTargetComparison> {
        use samueldb_checkpoint::MixedOutcome;
        if history.high_water() != e.high_water
            || history.frontier() != e.frontier
            || history.catalog_epoch() != e.epoch
            || history.physical() != e.coverage
            || history.operations().len() != e.operations.len()
            || u128::from(e.epoch).checked_add(1) != Some(e.high_water)
            || n(e.objects.len())? != e.epoch
        {
            return Err(invalid());
        }
        for (op, want) in history.operations().iter().zip(e.operations) {
            step(g, c, 1)?;
            let key = op.original_key();
            if op.tx() != want.tx
                || op.window() != want.window
                || op.original_digest() != want.digest
                || op.origin() != want.origin
                || op.terminal() != Some(want.terminal)
                || op.object() != want.object
                || key.tenant != want.key.tenant
                || key.client != want.key.client
            {
                return Err(invalid());
            }
            compare_import_bytes(key.kind.as_bytes(), want.key.kind.as_bytes(), g, c)?;
            compare_import_bytes(key.key, want.key.key, g, c)?;
            match op.outcome() {
                MixedOutcome::Created { position, .. }
                    if want.object.is_some() && position == want.position => {}
                MixedOutcome::Written { position }
                    if want.object.is_none()
                        && position == want.position
                        && e.stage == CopyTargetStage::LiveRowsCompared => {}
                _ => return Err(invalid()),
            }
        }
        let mut rows = 0u64;
        for (index, (source, target)) in self.objects.iter().zip(e.objects).enumerate() {
            step(g, c, 1)?;
            if source.source_object != target.source_object
                || (match e.stage {
                    CopyTargetStage::CatalogOnly => !target.rows.is_empty(),
                    CopyTargetStage::LiveRowsCompared => source.rows.len() != target.rows.len(),
                })
            {
                return Err(invalid());
            }
            if !full_roster {
                for prior in &e.objects[..index] {
                    step(g, c, 1)?;
                    if prior.target_object == target.target_object {
                        return Err(invalid());
                    }
                }
            }
            let inventory = history
                .live_inventory_at(target.target_object, e.frontier, g, c)?
                .ok_or_else(invalid)?;
            let check = (|| {
                let desc = inventory.descriptor();
                if desc.created_at != target.created_at
                    || desc.epoch != target.epoch
                    || desc.object != target.target_object
                {
                    return Err(invalid());
                }
                compare_import_bytes(desc.bytes, target.descriptor, g, c)?;
                if e.stage == CopyTargetStage::LiveRowsCompared && !full_roster {
                    compare_source_member_mapping(source.rows, target.rows, g, c)?;
                }
                let mut actual = inventory.members().iter();
                let mut count = 0u64;
                for want in target.rows {
                    step(g, c, 1)?;
                    if full_roster && want.target_version > e.frontier {
                        continue;
                    }
                    let row = actual.next().ok_or_else(invalid)?;
                    if row.position != want.target_version || row.object != target.target_object {
                        return Err(invalid());
                    }
                    compare_import_bytes(row.key, want.key, g, c)?;
                    compare_import_bytes(row.value.ok_or_else(invalid)?, want.value, g, c)?;
                    count = count.checked_add(1).ok_or_else(shortage)?;
                }
                if actual.next().is_some() {
                    return Err(invalid());
                }
                Ok(count)
            })();
            inventory.release_checked()?;
            rows = rows.checked_add(check?).ok_or_else(shortage)?;
        }
        // Reject unselected earlier writes, overwritten duplicates and
        // tombstones: every effect is one of the final live members.
        if n(history.rows().len())? != rows {
            return Err(invalid());
        }
        step(g, c, 0)?;
        Ok(CopyTargetComparison {
            stage: e.stage,
            frontier: e.frontier,
            objects: e.epoch,
            rows,
        })
    }
}

#[cfg(feature = "private-staging-plan-disposition-fixture")]
fn validate_copy_roster_plan<'a>(
    source: &[B1ImportObjectExpectation<'_>],
    plan: &CopyRosterPlan<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<()> {
    use samueldb_storage_api::{
        decode_d1c_descriptor, decode_d1c_write_request, D1cObjectDescriptor, D1cRowEffect,
    };
    let epoch = plan.objects.len();
    let mut slots = g.try_retained_vector(n(epoch)?)?;
    let setup = (|| {
        for _ in plan.objects {
            step(g, c, 1)?;
            push(&mut slots, None)?;
        }
        let mut total = 0usize;
        for (s, o) in source.iter().zip(plan.objects) {
            step(g, c, 1)?;
            if s.source_object != o.source_object {
                return Err(invalid());
            }
            let slot = usize::try_from(
                u128::from_be_bytes(o.target_object)
                    .checked_sub(2)
                    .ok_or_else(invalid)?,
            )
            .map_err(|_| invalid())?;
            let entry = slots.as_mut_slice().get_mut(slot).ok_or_else(invalid)?;
            if entry.is_some() {
                return Err(invalid());
            }
            *entry = Some((o, total));
            total = total.checked_add(o.rows.len()).ok_or_else(shortage)?;
            compare_source_member_mapping(s.rows, o.rows, g, c)?;
            for r in o.rows {
                step(g, c, 1)?;
                if r.target_version <= plan.epoch || r.target_version > n(plan.operations.len())? {
                    return Err(invalid());
                }
            }
            for pair in o.rows.windows(2) {
                if import_key_cmp(pair[0].key, pair[1].key, g, c)? != core::cmp::Ordering::Less {
                    return Err(invalid());
                }
            }
        }
        let mut previous = None;
        for (i, operation) in plan.operations.iter().enumerate() {
            step(g, c, 1)?;
            let position = n(i)?.checked_add(1).ok_or_else(shortage)?;
            let origin = previous.unwrap_or(0);
            if operation.position != position
                || operation.tx == [0; 16]
                || operation.origin.ordinal != origin
                || operation.terminal.ordinal < origin
                || [operation.origin.pair, operation.terminal.pair]
                    .iter()
                    .any(|p| p.writer != plan.context.writer || p.object != plan.context.object)
            {
                return Err(invalid());
            }
            previous = Some(
                operation
                    .terminal
                    .ordinal
                    .checked_add(1)
                    .ok_or_else(shortage)?,
            );
            if i < epoch {
                let (o, _) = slots
                    .as_slice()
                    .get(i)
                    .and_then(Option::as_ref)
                    .ok_or_else(invalid)?;
                if operation.object != Some(o.target_object)
                    || operation.key.kind != "d1c.create"
                    || o.created_at != position
                    || o.epoch != position
                    || operation.origin.ordinal.checked_add(3) != Some(operation.terminal.ordinal)
                {
                    return Err(invalid());
                }
            } else if operation.object.is_some() || operation.key.kind != "d1c.write" {
                return Err(invalid());
            }
        }
        Ok(total)
    })();
    let total = match setup {
        Ok(v) => v,
        Err(e) => {
            slots.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| {
        let mut views = g.try_retained_vector(n(epoch)?)?;
        let decoded = (|| {
            for object in plan.objects {
                step(g, c, 1)?;
                push(&mut views, decode_d1c_descriptor(object.descriptor, g, c)?)?;
            }
            Ok(())
        })();
        if let Err(e) = decoded {
            views.release_checked()?;
            return Err(e);
        }
        let result = (|| {
            let mut bindings = g.try_retained_vector(n(epoch)?)?;
            let checked = (|| {
                for (o, v) in plan.objects.iter().zip(views.as_slice()) {
                    step(g, c, 1)?;
                    push(
                        &mut bindings,
                        D1cObjectDescriptor {
                            object_id: o.target_object,
                            descriptor: v,
                        },
                    )?;
                }
                let mut seen = g.try_retained_vector::<u8>(n(total)?)?;
                let result = (|| {
                    for _ in 0..total {
                        step(g, c, 1)?;
                        push(&mut seen, 0)?;
                    }
                    for (op, request) in plan.operations[epoch..].iter().zip(plan.requests) {
                        step(g, c, 1)?;
                        let decoded = decode_d1c_write_request(request, bindings.as_slice(), g, c)?;
                        if decoded.store() != plan.context.store
                            || decoded.tenant() != op.key.tenant
                            || decoded.epoch() != plan.epoch
                            || decoded.digest(g, c)? != op.digest
                        {
                            return Err(invalid());
                        }
                        let mut cursor = decoded.mutations();
                        let mut count = 0u64;
                        while let Some(m) = cursor.next(g, c)? {
                            step(g, c, 1)?;
                            let slot = usize::try_from(
                                u128::from_be_bytes(m.object_id)
                                    .checked_sub(2)
                                    .ok_or_else(invalid)?,
                            )
                            .map_err(|_| invalid())?;
                            let (o, base) = slots
                                .as_slice()
                                .get(slot)
                                .and_then(Option::as_ref)
                                .ok_or_else(invalid)?;
                            let mut lo = 0;
                            let mut hi = o.rows.len();
                            let mut found = None;
                            while lo < hi {
                                step(g, c, 1)?;
                                let mid = lo + (hi - lo) / 2;
                                match import_key_cmp(o.rows[mid].key, m.key, g, c)? {
                                    core::cmp::Ordering::Less => {
                                        lo = mid.checked_add(1).ok_or_else(shortage)?
                                    }
                                    core::cmp::Ordering::Greater => hi = mid,
                                    core::cmp::Ordering::Equal => {
                                        found = Some(mid);
                                        break;
                                    }
                                }
                            }
                            let index = found.ok_or_else(invalid)?;
                            let row = &o.rows[index];
                            let seen_slot = seen
                                .as_mut_slice()
                                .get_mut(base.checked_add(index).ok_or_else(shortage)?)
                                .ok_or_else(invalid)?;
                            if *seen_slot != 0
                                || m.old_position.is_some()
                                || row.target_version != op.position
                            {
                                return Err(invalid());
                            }
                            let D1cRowEffect::Put(value) = m.effect else {
                                return Err(invalid());
                            };
                            compare_import_bytes(value, row.value, g, c)?;
                            *seen_slot = 1;
                            count = count.checked_add(1).ok_or_else(shortage)?;
                        }
                        cursor.finish()?;
                        if count == 0
                            || op
                                .origin
                                .ordinal
                                .checked_add(count)
                                .and_then(|v| v.checked_add(1))
                                != Some(op.terminal.ordinal)
                        {
                            return Err(invalid());
                        }
                    }
                    for v in seen.as_slice() {
                        step(g, c, 1)?;
                        if *v != 1 {
                            return Err(invalid());
                        }
                    }
                    step(g, c, 0)
                })();
                seen.release_checked()?;
                result
            })();
            bindings.release_checked()?;
            checked
        })();
        views.release_checked()?;
        result
    })();
    slots.release_checked()?;
    result
}

#[cfg(feature = "archive-typed-fixture")]
fn compare_next_request_rows<'a>(
    rows: &[samueldb_checkpoint::HistoricalRow<'_>],
    expected: &CopyTargetExpectation<'_>,
    operation: &CopyTargetOperation<'_>,
    request: &[u8],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<u64> {
    use samueldb_storage_api::{
        decode_d1c_descriptor, decode_d1c_write_request, D1cObjectDescriptor, D1cRowEffect,
    };
    let mut views = g.try_retained_vector(n(expected.objects.len())?)?;
    let prepared = (|| {
        for object in expected.objects {
            step(g, c, 1)?;
            let view = decode_d1c_descriptor(object.descriptor, g, c)?;
            push(&mut views, view)?;
        }
        Ok(())
    })();
    if let Err(e) = prepared {
        views.release_checked()?;
        return Err(e);
    }
    let mut bindings = match g.try_retained_vector(n(expected.objects.len())?) {
        Ok(v) => v,
        Err(e) => {
            views.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| {
        for (object, view) in expected.objects.iter().zip(views.as_slice()) {
            step(g, c, 1)?;
            push(
                &mut bindings,
                D1cObjectDescriptor {
                    object_id: object.target_object,
                    descriptor: view,
                },
            )?;
        }
        let decoded = decode_d1c_write_request(request, bindings.as_slice(), g, c)?;
        if decoded.store() != expected.context.store
            || decoded.tenant() != operation.key.tenant
            || decoded.epoch() != expected.epoch
            || decoded.digest(g, c)? != operation.digest
        {
            return Err(invalid());
        }
        let mut cursor = decoded.mutations();
        for row in rows {
            step(g, c, 1)?;
            let mutation = cursor.next(g, c)?.ok_or_else(invalid)?;
            if mutation.object_id != row.object
                || row.position != operation.position
                || mutation.old_position.is_some()
            {
                return Err(invalid());
            }
            compare_import_bytes(mutation.key, row.key, g, c)?;
            let D1cRowEffect::Put(value) = mutation.effect else {
                return Err(invalid());
            };
            compare_import_bytes(value, row.value.ok_or_else(invalid)?, g, c)?;
        }
        if cursor.next(g, c)?.is_some() {
            return Err(invalid());
        }
        cursor.finish()?;
        step(g, c, 0)?;
        n(rows.len())
    })();
    bindings.release_checked().and(views.release_checked())?;
    result
}

/// Existing Checkpoint live inventory is strictly lexicographically ordered
/// by canonical key bytes, independently of logical query ordering. The
/// source expectations have already been rechecked in that exact order.
#[cfg(feature = "archive-typed-fixture")]
fn compare_source_member_mapping<'a>(
    source: &[B1ImportRowExpectation<'_>],
    target: &[CopyTargetRow<'_>],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<()> {
    if source.len() != target.len() {
        return Err(invalid());
    }
    let mut seen = g.try_retained_vector::<u8>(n(source.len())?)?;
    let result = (|| {
        for _ in source {
            step(g, c, 1)?;
            push(&mut seen, 0)?;
        }
        for row in target {
            step(g, c, 1)?;
            let (mut lo, mut hi) = (0usize, source.len());
            let mut matched = None;
            while lo < hi {
                step(g, c, 1)?;
                let mid = lo + (hi - lo) / 2;
                match import_key_cmp(source[mid].key, row.source_key, g, c)? {
                    core::cmp::Ordering::Less => lo = mid.checked_add(1).ok_or_else(shortage)?,
                    core::cmp::Ordering::Greater => hi = mid,
                    core::cmp::Ordering::Equal => {
                        matched = Some(mid);
                        break;
                    }
                }
            }
            let at = matched.ok_or_else(invalid)?;
            let slot = seen.as_mut_slice().get_mut(at).ok_or_else(invalid)?;
            if *slot != 0 || source[at].source_version != row.source_version {
                return Err(invalid());
            }
            *slot = 1;
        }
        for slot in seen.as_slice() {
            step(g, c, 1)?;
            if *slot != 1 {
                return Err(invalid());
            }
        }
        step(g, c, 0)
    })();
    seen.release_checked()?;
    result
}

#[cfg(feature = "archive-typed-fixture")]
fn import_key_cmp(
    a: &[u8],
    b: &[u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<core::cmp::Ordering> {
    g.check_input_bytes(n(a.len())?)?;
    g.check_input_bytes(n(b.len())?)?;
    step(g, c, 0)?;
    for (x, y) in a.chunks(64).zip(b.chunks(64)) {
        step(
            g,
            c,
            n(x.len())?.checked_add(n(y.len())?).ok_or_else(shortage)?,
        )?;
        let order = x.cmp(y);
        if order != core::cmp::Ordering::Equal {
            return Ok(order);
        }
    }
    Ok(a.len().cmp(&b.len()))
}

#[cfg(all(test, feature = "archive-typed-fixture"))]
mod copy_source_mapping_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn complete_nonpositional_bijection_duplicate_and_prefix_keys() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::WorkUnits, 10000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let a = [1u8; 64];
        let mut longer = a.to_vec();
        longer.push(2);
        let source = [
            B1ImportRowExpectation {
                key: &a,
                row: b"A",
                source_version: 3,
            },
            B1ImportRowExpectation {
                key: &longer,
                row: b"B",
                source_version: 4,
            },
        ];
        let one = CopyTargetRow {
            source_key: &longer,
            source_version: 4,
            key: b"1",
            value: b"B",
            target_version: 2,
        };
        let two = CopyTargetRow {
            source_key: &a,
            source_version: 3,
            key: b"2",
            value: b"A",
            target_version: 2,
        };
        compare_source_member_mapping(&source, &[one, two], &mut g, &c).unwrap();
        let same1 = CopyTargetRow {
            source_key: &longer,
            source_version: 4,
            key: b"1",
            value: b"B",
            target_version: 2,
        };
        let same2 = CopyTargetRow {
            source_key: &longer,
            source_version: 4,
            key: b"2",
            value: b"B",
            target_version: 2,
        };
        assert!(compare_source_member_mapping(&source, &[same1, same2], &mut g, &c).is_err());
        c.store(true, core::sync::atomic::Ordering::Release);
        let row = CopyTargetRow {
            source_key: &a,
            source_version: 3,
            key: b"1",
            value: b"A",
            target_version: 2,
        };
        assert!(compare_source_member_mapping(&source[..1], &[row], &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
