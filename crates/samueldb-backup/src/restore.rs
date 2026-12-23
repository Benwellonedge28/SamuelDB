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
                self.replay_fresh_members(&fresh, observed, points, g, c)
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

    fn replay_fresh_members(
        &self,
        fresh: &B1Archive<'_, 'a>,
        members: &[ExpectedMember<'_>],
        points: &[B1StagePointExpectation<'_>],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<TypedB1Facts> {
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
                            let proof = self.source.proof();
                            let history = proof.verify_mixed_readback(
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
                            )?;
                            let result = (|| {
                                let facts = crate::verification::typed_state(
                                    fresh,
                                    &history,
                                    self.expected.high_water,
                                    self.expected.coverage,
                                    g,
                                    c,
                                )?;
                                for point in points {
                                    step(g, c, 1)?;
                                    let actual = history.row_at(
                                        point.object,
                                        point.key,
                                        self.expected.cut.position,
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
                                Ok(facts)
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
}
