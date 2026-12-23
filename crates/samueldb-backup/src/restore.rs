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
