//! Match coherent independent fixture cut, exact predecessor, typed WAL coverage
//! and verified object bytes. Structural preparation is never publication.
use crate::{invalid, n64, step, Manifest, ObjectDescriptor, ObjectPair, OutcomeSnapshot};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, Dimension, RequestGrant};
use samueldb_storage_api::{structural_digest, verify_f1_header, DigestPurpose, FileKind};
use samueldb_wal::SegmentScan;
use std::sync::atomic::AtomicBool;
/// Each independent owner observes these immutable synthetic cut coordinates.
/// These are facts to compare, not a real root pin or live writer grant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CutObservation {
    pub store: [u8; 16],
    pub root: [u8; 16],
    pub position: u64,
    pub catalog_epoch: u64,
    pub policy_epoch: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoherentCut {
    pub data: CutObservation,
    pub catalog: CutObservation,
    pub pinned_complete: bool,
}
/// Additional independently available exact segment/chunk object byte observations.
pub struct ObjectBytes<'b> {
    pub pair: ObjectPair,
    pub bytes: &'b [u8],
}
pub struct PreparedCheckpoint<'b, 'a> {
    manifest: Manifest<'b, 'a>,
    outcome: Option<OutcomeSnapshot<'b, 'a>>,
    cut: CoherentCut,
    mixed_read_only: bool,
}
impl<'b, 'a> PreparedCheckpoint<'b, 'a> {
    pub fn manifest(&self) -> &Manifest<'b, 'a> {
        &self.manifest
    }
    pub fn outcome(&self) -> Option<&OutcomeSnapshot<'b, 'a>> {
        self.outcome.as_ref()
    }
    pub fn cut(&self) -> CoherentCut {
        self.cut
    }
    /// Repeat the exact original coverage comparison against later freshly
    /// parsed scans; genesis may have a later active suffix, never old receipts.
    /// Still only structural comparison, not actual authority selection.
    pub fn revalidate_recovery_prefix(
        &self,
        sealed: &[&SegmentScan<'_, '_>],
        active: &SegmentScan<'_, '_>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        crate::validation::coverage_mode(
            &self.manifest,
            self.outcome.as_ref(),
            sealed,
            active,
            false,
            self.mixed_read_only,
            g,
            c,
        )
    }
    /// Repeat both the WAL-prefix and materialized-object comparisons against
    /// fresh immutable bytes from a caller's separately selected native
    /// inspection. The actual native owner must still establish root/fence,
    /// file and slot provenance; this method returns no live authority proof.
    pub fn revalidate_materialized_cut(
        &self,
        cut: CoherentCut,
        sealed: &[&SegmentScan<'_, '_>],
        active: &SegmentScan<'_, '_>,
        objects: &[ObjectBytes<'_>],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        if cut != self.cut {
            return Err(invalid());
        }
        validate_materialized_objects(&self.manifest, objects, g, c)?;
        self.revalidate_recovery_prefix(sealed, active, g, c)?;
        crate::validation::coherent_segment_versions(
            &self.manifest,
            self.outcome.as_ref(),
            sealed,
            active,
            objects,
            self.mixed_read_only,
            g,
            c,
        )
    }
    pub fn release_checked(self) -> Result<()> {
        let a = self.manifest.release_checked();
        let b = self
            .outcome
            .map_or(Ok(()), OutcomeSnapshot::release_checked);
        a.and(b)
    }
}
/// All newly observed exact materialized bytes. These inputs are borrowed,
/// not by themselves authoritative native pin or namespace evidence.
pub struct ObservedMaterialization<'s, 'b, 'a> {
    pub cut: CoherentCut,
    pub selected_manifest: &'s [u8],
    pub selected_outcome: Option<&'s [u8]>,
    pub sealed: &'s [&'s SegmentScan<'b, 'a>],
    pub active: &'s SegmentScan<'b, 'a>,
    pub objects: &'s [ObjectBytes<'s>],
}

/// Owner-checked immutable byte correspondence. Cannot be fabricated by
/// asserting a digest or copying completion flags. No durability, root
/// installation, writer readiness or authority to release original files.
/// ```compile_fail
/// fn fake<'s,'b,'a>() -> samueldb_checkpoint::MaterializedCutProof<'s,'b,'a> {
///     samueldb_checkpoint::MaterializedCutProof { checkpoint: todo!(), observation: todo!() }
/// }
/// ```
pub struct MaterializedCutProof<'s, 'b, 'a> {
    checkpoint: &'s PreparedCheckpoint<'b, 'a>,
    observation: ObservedMaterialization<'s, 'b, 'a>,
    scan_count: usize,
}
impl<'s, 'b, 'a> MaterializedCutProof<'s, 'b, 'a> {
    pub fn matches_checkpoint(&self, checkpoint: &PreparedCheckpoint<'b, 'a>) -> bool {
        core::ptr::eq(self.checkpoint, checkpoint)
    }
    pub fn scan_count(&self) -> usize {
        self.scan_count
    }
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        // All borrowed charged inputs were verified against this ledger at construction.
        self.checkpoint.manifest.same_ledger(g)
    }
    pub fn matches_scan(&self, index: usize, scan: &SegmentScan<'b, 'a>) -> bool {
        let original = if index == self.observation.sealed.len() {
            Some(self.observation.active)
        } else {
            self.observation.sealed.get(index).copied()
        };
        original.is_some_and(|s| core::ptr::eq(s, scan))
    }
}
impl<'s, 'b, 'a> MaterializedCutProof<'s, 'b, 'a> {
    /// Borrow the exact original qualified scans in physical chain order.
    pub fn scans(&self) -> impl Iterator<Item = &SegmentScan<'b, 'a>> {
        self.observation
            .sealed
            .iter()
            .copied()
            .chain(core::iter::once(self.observation.active))
    }
    /// Independently verify selected canonical allocated-create history over
    /// all original complete scans, not just unconsumed replay suffix.
    /// No row-only operation is treated as an allocation.
    pub fn verify_selected_create_history(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<crate::SelectedCreateHistory<'b, 'a>> {
        if !self.same_ledger(g) {
            return Err(invalid());
        }
        let scans = self
            .observation
            .sealed
            .iter()
            .copied()
            .chain(core::iter::once(self.observation.active));
        crate::validation::selected_create_history(self.checkpoint.manifest().store(), scans, g, c)
    }
    pub fn verify_selected_mixed_history(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<crate::SelectedMixedHistory<'b, 'a>> {
        if !self.same_ledger(g)
            || !self.checkpoint.mixed_read_only
            || self.checkpoint.manifest.policy_epoch() != 0
        {
            return Err(invalid());
        }
        let scans = self
            .observation
            .sealed
            .iter()
            .copied()
            .chain(core::iter::once(self.observation.active));
        crate::validation::selected_mixed_history(self.checkpoint.manifest().store(), scans, g, c)
    }
    /// Replay complete retained genesis ancestry through a checked nonempty
    /// B1 materialization, then its exact newly sealed continuation. The base
    /// active observation MUST contain only the original header; no skipped
    /// covered records or caller-provided seed state. No authority implied.
    #[cfg(feature = "archive-typed-fixture")]
    pub fn verify_sealed_continuation_fixture(
        &self,
        suffix: &samueldb_wal::SealedHistory<'b, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<crate::SealedGenesisFixtureHistory<'b, 'a>> {
        step(g, c, 1)?;
        let active = self.observation.active;
        let manifest = self.checkpoint.manifest();
        let outcome = self.checkpoint.outcome().ok_or_else(invalid)?;
        let anchor = suffix.anchor();
        if !self.same_ledger(g)
            || !suffix.same_ledger(g)
            || !self.checkpoint.mixed_read_only
            || manifest.policy_epoch() != 0
            || self.observation.sealed.is_empty()
            || active.bytes().len() != 64
            || !active.records().is_empty()
            || active.has_open_batch()
            || !active.complete()
            || active.sealed()
            || active.context() != anchor.context
            || active.bytes() != anchor.active_header
            || anchor.context.previous_commit != manifest.position()
            || anchor.prior_sealed_objects.len() != self.observation.sealed.len()
            || suffix.members().is_empty()
        {
            return Err(invalid());
        }
        step(g, c, 64)?;
        for (scan, object) in self
            .observation
            .sealed
            .iter()
            .zip(anchor.prior_sealed_objects)
        {
            step(g, c, 1)?;
            if scan.context().object != *object {
                return Err(invalid());
            }
        }
        for member in suffix.members() {
            step(g, c, 1)?;
            if !member.complete() || !member.sealed() || member.has_open_batch() {
                return Err(invalid());
            }
        }
        // Revalidate the exact original prefix, including all outcomes and
        // allocations, before any extension can contribute evidence.
        self.checkpoint
            .revalidate_recovery_prefix(self.observation.sealed, active, g, c)?;
        let base = self.verify_selected_mixed_history(g, c)?;
        let base_ok = base.frontier() == manifest.position()
            && base.catalog_epoch() == manifest.catalog_epoch()
            && base.high_water() == outcome.highwater()
            && base.physical() == Some(outcome.coverage());
        base.release_checked()?;
        if !base_ok {
            return Err(invalid());
        }

        // One owner reducer over complete base ancestry + newly sealed suffix.
        // The header-only placeholder is omitted, not reapplied.
        let semantic = crate::validation::selected_mixed_history(
            manifest.store(),
            self.observation
                .sealed
                .iter()
                .copied()
                .chain(suffix.members().iter()),
            g,
            c,
        )?;
        if semantic.frontier() != suffix.frontier() {
            semantic.release_checked()?;
            return Err(invalid());
        }
        if let Err(e) = step(g, c, 0) {
            semantic.release_checked()?;
            return Err(e);
        }
        Ok(crate::SealedGenesisFixtureHistory { semantic })
    }
    /// Verify an independent, complete byte readback of the original selected
    /// mixed materialization, then replay its freshly parsed WAL scans. This
    /// does not attest destination identity or provider custody.
    pub fn verify_mixed_readback<'d>(
        &self,
        observed: ObservedMaterialization<'_, 'd, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<crate::SelectedMixedHistory<'d, 'a>> {
        step(g, c, 1)?;
        if !self.same_ledger(g)
            || !self.checkpoint.mixed_read_only
            || self.checkpoint.manifest.policy_epoch() != 0
            || observed.cut != self.observation.cut
            || observed.sealed.len() != self.observation.sealed.len()
            || !observed.active.same_ledger(g)
            || !observed.active.complete()
            || observed.active.sealed()
        {
            return Err(invalid());
        }
        exact_bytes(
            self.observation.selected_manifest,
            observed.selected_manifest,
            g,
            c,
        )?;
        match (self.observation.selected_outcome, observed.selected_outcome) {
            (None, None) => {}
            (Some(a), Some(b)) => exact_bytes(a, b, g, c)?,
            _ => return Err(invalid()),
        }
        for (old, new) in self.scans().zip(
            observed
                .sealed
                .iter()
                .copied()
                .chain(core::iter::once(observed.active)),
        ) {
            step(g, c, 1)?;
            if !new.same_ledger(g)
                || !new.complete()
                || old.sealed() != new.sealed()
                || old.context() != new.context()
                || core::ptr::eq(old.bytes(), new.bytes())
            {
                return Err(invalid());
            }
            exact_bytes(old.bytes(), new.bytes(), g, c)?;
        }
        if self.observation.objects.len() != observed.objects.len() {
            return Err(invalid());
        }
        for old in self.observation.objects {
            let mut matched = None;
            for new in observed.objects {
                step(g, c, 1)?;
                if old.pair == new.pair && matched.replace(new.bytes).is_some() {
                    return Err(invalid());
                }
            }
            exact_bytes(old.bytes, matched.ok_or_else(invalid)?, g, c)?;
        }
        self.checkpoint.revalidate_materialized_cut(
            observed.cut,
            observed.sealed,
            observed.active,
            observed.objects,
            g,
            c,
        )?;
        crate::validation::selected_mixed_history(
            self.checkpoint.manifest().store(),
            observed
                .sealed
                .iter()
                .copied()
                .chain(core::iter::once(observed.active)),
            g,
            c,
        )
    }
    pub fn original_cut(&self) -> CoherentCut {
        self.observation.cut
    }
    /// Compare the whole retained provider materialization to the original
    /// independently parsed proof, with live owner rechecks before and after.
    /// Public trait implementers are not qualified authority; this remains
    /// a read-only comparison, never a live writer or receipt.
    pub fn compare_reopened(
        &self,
        source: &impl samueldb_storage_api::ReopenedMaterialization,
        expected_media: samueldb_storage_api::MediaTuple,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        if !self.same_ledger(g)
            || !expected_media.valid()
            || expected_media.store != self.checkpoint.manifest().store()
            || source.media() != expected_media
        {
            return Err(invalid());
        }
        source.recheck(g)?;
        let manifest = self.checkpoint.manifest();
        exact_bytes(manifest.bytes(), source.selected_manifest(), g, c)?;
        if source.required_count() != manifest.objects().len() {
            return Err(invalid());
        }
        for (index, desc) in manifest.objects().iter().enumerate() {
            step(g, c, 1)?;
            let observed = source.required_bytes(index).ok_or_else(invalid)?;
            match desc.kind {
                2 | 3 => {
                    let mut expected = None;
                    for m in self.observation.objects {
                        step(g, c, 1)?;
                        if m.pair == desc.pair && expected.replace(m.bytes).is_some() {
                            return Err(invalid());
                        }
                    }
                    exact_bytes(expected.ok_or_else(invalid)?, observed, g, c)?;
                }
                4 => {
                    if manifest.outcome_ref() != Some(desc.pair) {
                        return Err(invalid());
                    }
                    exact_bytes(
                        self.observation.selected_outcome.ok_or_else(invalid)?,
                        observed,
                        g,
                        c,
                    )?;
                }
                5 => {
                    let mut expected = None;
                    for scan in self.observation.sealed {
                        step(g, c, 1)?;
                        let ctx = scan.context();
                        if (ctx.writer, ctx.object) == (desc.pair.writer, desc.pair.object)
                            && expected.replace(scan.bytes()).is_some()
                        {
                            return Err(invalid());
                        }
                    }
                    exact_bytes(expected.ok_or_else(invalid)?, observed, g, c)?;
                }
                _ => return Err(invalid()),
            }
        }
        exact_bytes(self.observation.active.bytes(), source.active_bytes(), g, c)?;
        source.recheck(g)?;
        if source.media() != expected_media {
            return Err(invalid());
        }
        step(g, c, 0)
    }
}
fn exact_bytes(left: &[u8], right: &[u8], g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if left.len() != right.len() {
        return Err(invalid());
    }
    g.check_input_bytes(n64(left.len())?)?;
    for (a, b) in left.chunks(64).zip(right.chunks(64)) {
        step(g, c, n64(a.len())?)?;
        if a != b {
            return Err(invalid());
        }
    }
    step(g, c, 0)
}
impl<'b, 'a> PreparedCheckpoint<'b, 'a> {
    /// The fresh selected manifest and outcome must match the exact prior
    /// structurally prepared objects, not merely generation or payload hash.
    /// Revalidated materialized objects and complete unsealed active prefix
    /// are borrowed into a private comparison proof for Recovery.
    pub fn qualify_materialization<'s>(
        &'s self,
        observation: ObservedMaterialization<'s, 'b, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<MaterializedCutProof<'s, 'b, 'a>> {
        if !self.manifest.same_ledger(g)
            || self.outcome.as_ref().is_some_and(|s| !s.same_ledger(g))
            || !observation.active.same_ledger(g)
        {
            return Err(invalid());
        }
        let scan_count = observation
            .sealed
            .len()
            .checked_add(1)
            .ok_or_else(crate::shortage)?;
        exact_bytes(self.manifest.bytes(), observation.selected_manifest, g, c)?;
        match (self.outcome.as_ref(), observation.selected_outcome) {
            (None, None) => {}
            (Some(a), Some(b)) => exact_bytes(a.bytes(), b, g, c)?,
            _ => return Err(invalid()),
        }
        if !observation.active.complete() || observation.active.sealed() {
            return Err(invalid());
        }
        for scan in observation.sealed {
            step(g, c, 1)?;
            if !scan.same_ledger(g) || !scan.complete() || !scan.sealed() {
                return Err(invalid());
            }
        }
        self.revalidate_materialized_cut(
            observation.cut,
            observation.sealed,
            observation.active,
            observation.objects,
            g,
            c,
        )?;
        Ok(MaterializedCutProof {
            checkpoint: self,
            observation,
            scan_count,
        })
    }
}

// A first candidate writer can emit exact qualified structural bytes without
// reinterpretation. No bytes are returned for partially validated state.
pub fn emit_exact<'a>(
    bytes: &[u8],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let n = n64(bytes.len())?;
    g.check_input_bytes(n)?;
    if g.held().get(Dimension::OutputBytes) < n {
        return Err(crate::shortage());
    }
    let mut out = g.try_retained_vector(n)?;
    for piece in bytes.chunks(64) {
        step(g, c, n64(piece.len())?)?;
        for b in piece {
            crate::push(&mut out, *b)?;
        }
    }
    step(g, c, 0)?;
    Ok(out)
}
impl PreparedCheckpoint<'_, '_> {
    pub fn emit_manifest<'a>(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<ChargedBuffer<'a, Vec<u8>>> {
        emit_exact(self.manifest.bytes(), g, c)
    }
    pub fn emit_outcome<'a>(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Option<ChargedBuffer<'a, Vec<u8>>>> {
        self.outcome
            .as_ref()
            .map(|s| emit_exact(s.bytes(), g, c))
            .transpose()
    }
}
fn check_object(
    desc: ObjectDescriptor,
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    let (file, domain) = match desc.kind {
        2 => (FileKind::Segment, DigestPurpose::Segment),
        3 => (FileKind::Chunk, DigestPurpose::Chunk),
        _ => return Err(invalid()),
    };
    if desc.length != n64(bytes.len())? {
        return Err(invalid());
    }
    let h = verify_f1_header(file, bytes.get(..64).ok_or_else(invalid)?, g, c)?;
    if (h.writer, h.object) != (desc.pair.writer, desc.pair.object)
        || structural_digest(domain, desc.length, &[bytes], g, c)? != desc.digest
    {
        return Err(invalid());
    }
    // Validate all exact structural frame bytes and order; typed semantic data
    // and coherent pinned cut are still independent owner observations.
    let mut pos = 64_usize;
    let mut ordinal = 0_u64;
    while pos < bytes.len() {
        step(g, c, 16)?;
        let prefix = bytes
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
        samueldb_storage_api::verify_f1_frame(
            file,
            ordinal,
            bytes.get(pos..end).ok_or_else(invalid)?,
            g,
            c,
        )?;
        ordinal = ordinal.checked_add(1).ok_or_else(invalid)?;
        pos = end;
    }
    if file == FileKind::Chunk && ordinal != 1 {
        return Err(invalid());
    }
    Ok(())
}
fn validate_materialized_objects(
    manifest: &Manifest<'_, '_>,
    objects: &[ObjectBytes<'_>],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    let mut expected_objects = 0_usize;
    for desc in manifest.objects() {
        step(g, c, 1)?;
        if matches!(desc.kind, 2 | 3) {
            expected_objects = expected_objects.checked_add(1).ok_or_else(invalid)?;
            let mut count = 0;
            for member in objects {
                step(g, c, 1)?;
                if member.pair == desc.pair {
                    check_object(*desc, member.bytes, g, c)?;
                    count += 1;
                }
            }
            if count != 1 {
                return Err(invalid());
            }
        }
    }
    if expected_objects != objects.len() {
        return Err(invalid());
    }
    Ok(())
}
fn validate_selected_outcome(
    manifest: &Manifest<'_, '_>,
    outcome: Option<&OutcomeSnapshot<'_, '_>>,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    match (outcome, manifest.outcome_ref()) {
        (None, None) => {}
        (Some(s), Some(id)) => {
            if s.store() != manifest.store()
                || s.position() != manifest.position()
                || (s.identity().writer, s.identity().object) != (id.writer, id.object)
            {
                return Err(invalid());
            }
            let mut found = false;
            for desc in manifest.objects() {
                step(g, c, 1)?;
                if desc.pair == id {
                    if desc.kind != 4
                        || desc.length != n64(s.bytes().len())?
                        || desc.digest != s.full_digest()
                    {
                        return Err(invalid());
                    }
                    found = true;
                }
            }
            if !found {
                return Err(invalid());
            }
        }
        _ => return Err(invalid()),
    }
    Ok(())
}

/// Independent selected-only detached archive comparison. The complete
/// original semantic ancestry and all materialized versions must be present;
/// absent older CURRENT/manifest is never fabricated. This is not a normal
/// checkpoint preparation or ordinary native root/publication proof.
pub fn verify_selected_archive_readonly<'s, 'b: 's, 'a: 's>(
    manifest: &Manifest<'_, 'a>,
    outcome: &OutcomeSnapshot<'_, 'a>,
    sealed: &'s [&'s SegmentScan<'b, 'a>],
    active: &'s SegmentScan<'b, 'a>,
    objects: &[ObjectBytes<'_>],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<crate::SelectedMixedHistory<'b, 'a>> {
    step(g, c, 1)?;
    if !manifest.same_ledger(g)
        || !outcome.same_ledger(g)
        || !active.same_ledger(g)
        || manifest.policy_epoch() != 0
        || manifest.position() == 0
        || sealed.is_empty()
        || active.bytes().len() != 64
        || !active.records().is_empty()
        || active.has_open_batch()
        || !active.complete()
        || active.sealed()
    {
        return Err(invalid());
    }
    for scan in sealed {
        step(g, c, 1)?;
        if !scan.same_ledger(g) || !scan.complete() || !scan.sealed() || scan.has_open_batch() {
            return Err(invalid());
        }
    }
    validate_selected_outcome(manifest, Some(outcome), g, c)?;
    validate_materialized_objects(manifest, objects, g, c)?;
    crate::validation::coverage_mode(manifest, Some(outcome), sealed, active, true, true, g, c)?;
    crate::validation::coherent_segment_versions(
        manifest,
        Some(outcome),
        sealed,
        active,
        objects,
        true,
        g,
        c,
    )?;
    let history = crate::validation::selected_mixed_history(
        manifest.store(),
        sealed.iter().copied().chain(core::iter::once(active)),
        g,
        c,
    )?;
    let checked = (|| {
        if history.frontier() != manifest.position()
            || history.catalog_epoch() != manifest.catalog_epoch()
            || history.high_water() != outcome.highwater()
            || history.physical() != Some(outcome.coverage())
        {
            return Err(invalid());
        }
        for original in history.operations() {
            step(g, c, 1)?;
            if matches!(original.outcome(), crate::MixedOutcome::Unknown) {
                return Err(invalid());
            }
        }
        step(g, c, 0)
    })();
    if let Err(e) = checked {
        history.release_checked()?;
        return Err(e);
    }
    Ok(history)
}
#[allow(clippy::too_many_arguments)]
pub fn prepare_checkpoint<'b, 'a>(
    manifest: Manifest<'b, 'a>,
    outcome: Option<OutcomeSnapshot<'b, 'a>>,
    parent: Option<&Manifest<'_, '_>>,
    cut: CoherentCut,
    sealed: &[&SegmentScan<'_, '_>],
    active: &SegmentScan<'_, '_>,
    objects: &[ObjectBytes<'_>],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<PreparedCheckpoint<'b, 'a>> {
    prepare_mode(
        manifest, outcome, parent, cut, sealed, active, objects, false, g, c,
    )
}
/// Separate read-only mixed selected profile. No publication candidate.
#[allow(clippy::too_many_arguments)]
pub fn prepare_mixed_checkpoint<'b, 'a>(
    manifest: Manifest<'b, 'a>,
    outcome: Option<OutcomeSnapshot<'b, 'a>>,
    parent: Option<&Manifest<'_, '_>>,
    cut: CoherentCut,
    sealed: &[&SegmentScan<'_, '_>],
    active: &SegmentScan<'_, '_>,
    objects: &[ObjectBytes<'_>],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<PreparedCheckpoint<'b, 'a>> {
    prepare_mode(
        manifest, outcome, parent, cut, sealed, active, objects, true, g, c,
    )
}
#[allow(clippy::too_many_arguments)]
fn prepare_mode<'b, 'a>(
    manifest: Manifest<'b, 'a>,
    outcome: Option<OutcomeSnapshot<'b, 'a>>,
    parent: Option<&Manifest<'_, '_>>,
    cut: CoherentCut,
    sealed: &[&SegmentScan<'_, '_>],
    active: &SegmentScan<'_, '_>,
    objects: &[ObjectBytes<'_>],
    mixed_read_only: bool,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<PreparedCheckpoint<'b, 'a>> {
    step(g, c, 1)?;
    if !cut.pinned_complete
        || cut.data != cut.catalog
        || cut.data.root == [0; 16]
        || cut.data.store != manifest.store()
        || cut.data.position != manifest.position()
        || cut.data.catalog_epoch != manifest.catalog_epoch()
        || cut.data.policy_epoch != manifest.policy_epoch()
    {
        return Err(invalid());
    }
    match parent {
        None if manifest.generation() == 0 => {}
        Some(p)
            if p.generation().checked_add(1) == Some(manifest.generation())
                && p.store() == manifest.store()
                && p.payload_digest() == manifest.parent_digest()
                && p.position() <= manifest.position()
                && p.catalog_epoch() <= manifest.catalog_epoch()
                && p.policy_epoch() <= manifest.policy_epoch() => {}
        _ => return Err(invalid()),
    }
    validate_selected_outcome(&manifest, outcome.as_ref(), g, c)?;
    validate_materialized_objects(&manifest, objects, g, c)?;
    if mixed_read_only {
        crate::validation::coverage_mode(
            &manifest,
            outcome.as_ref(),
            sealed,
            active,
            true,
            true,
            g,
            c,
        )?;
    } else {
        crate::validation::coverage(&manifest, outcome.as_ref(), sealed, active, true, g, c)?;
    }
    crate::validation::coherent_segment_versions(
        &manifest,
        outcome.as_ref(),
        sealed,
        active,
        objects,
        mixed_read_only,
        g,
        c,
    )?;
    Ok(PreparedCheckpoint {
        manifest,
        outcome,
        cut,
        mixed_read_only,
    })
}
/// Independent physical publication observations; pure candidate comparison,
/// not the native provider's actual gate or a receipt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicationObservation {
    pub store: [u8; 16],
    pub generation: u64,
    pub manifest: ObjectPair,
    pub digest: [u8; 32],
    pub immutable_objects_barrier: bool,
    pub manifest_file_barrier: bool,
    pub same_parent_slot: bool,
    pub slot_replaced: bool,
    pub parent_barrier: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicationDisposition {
    RetainOriginal,
    EligibleForOwnerReview,
}
impl PreparedCheckpoint<'_, '_> {
    pub fn verify_publication(
        &self,
        o: PublicationObservation,
        current: PublicationObservation,
    ) -> PublicationDisposition {
        let h = self.manifest.identity();
        if self.mixed_read_only
            || o != current
            || o.store != self.manifest.store()
            || o.generation != self.manifest.generation()
            || o.manifest
                != (ObjectPair {
                    writer: h.writer,
                    object: h.object,
                })
            || o.digest != self.manifest.payload_digest()
            || !(o.immutable_objects_barrier
                && o.manifest_file_barrier
                && o.same_parent_slot
                && o.slot_replaced
                && o.parent_barrier)
        {
            return PublicationDisposition::RetainOriginal;
        }
        PublicationDisposition::EligibleForOwnerReview
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_manifest, parse_outcome};
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    use samueldb_storage_api::encode_f1_frame;
    use samueldb_wal::{scan_segment, WalContext};
    const STORE: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    const WRITER: [u8; 16] = [
        16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    ];
    fn hex(text: &str) -> Vec<u8> {
        text.as_bytes()
            .chunks_exact(2)
            .map(|n| u8::from_str_radix(core::str::from_utf8(n).unwrap(), 16).unwrap())
            .collect()
    }
    const E:&str="53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000";
    const H:&str="53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c57b67b97214000000500000000100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e3164583c7a5fe78af3586da5e09ab352f7bf0f569ac8808418c369624ef89f6cacf28b1";
    const I:&str="53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f0800000000000000297595b200000000";
    const J:&str="5344424d414e303101000000400000000c000000000000000000000000000000101112131415161718191a1b1c1d1e1f0100000000000000234cbf9200000000010000009900000000000000000000000102030405060708090a0b0c0d0e0f1000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000101112131415161718191a1b1c1d1e1f0700000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001cd3d2f2";
    const N:&str="5344424f5554303101000000400000000c000000000000000000000000000000101112131415161718191a1b1c1d1e1f0900000000000000fd23779b00000000060000005800000000000000000000000102030405060708090a0b0c0d0e0f100000000000000000101112131415161718191a1b1c1d1e1f07000000000000000100000000000000000000000000000000000000000000000000000000000002010000000000000087404f5f07000000af00000001000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5101112131415161718191a1b1c1d1e1f07000000000000000000000000000000e27b467b";
    const O:&str="5344424d414e303101000000400000000c000000000000000000000000000000101112131415161718191a1b1c1d1e1f0200000000000000d02c47810000000001000000a701000000000000000000000102030405060708090a0b0c0d0e0f100100000000000000e682c36f86e7aa02e9cd4f58f9bbfae5269893eea395fad1e740f8ff4b8d68bb00000000000000000000000000000000000000000000000001101112131415161718191a1b1c1d1e1f090000000000000002000000101112131415161718191a1b1c1d1e1f090000000000000004006f010000000000002bc65eefff303f7add3d35b36aa78b50cbd9d9328fabb01cbb26dc73878b694a101112131415161718191a1b1c1d1e1f070000000000000005004701000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f01000000101112131415161718191a1b1c1d1e1f070000000000000005004701000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000101112131415161718191a1b1c1d1e1f08000000000000000000000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f16a9d3d6";

    fn budget(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::InputBytes, 100_000)
            .with(Dimension::OutputBytes, 100_000)
            .with(Dimension::WorkUnits, work)
    }
    fn cut() -> CoherentCut {
        let obs = CutObservation {
            store: STORE,
            root: [9; 16],
            position: 0,
            catalog_epoch: 0,
            policy_epoch: 0,
        };
        CoherentCut {
            data: obs,
            catalog: obs,
            pinned_complete: true,
        }
    }
    fn ctx(object: u64, preceding_sealed_digest: [u8; 32]) -> WalContext {
        WalContext {
            store: STORE,
            writer: WRITER,
            object,
            preceding_sealed_digest,
            previous_commit: 0,
        }
    }
    const B:&str="086803020101030201010302010106056974656d730853071000000000000000000000000000000001083f081c07100000000000000000000000000000000106026964030201010100081f07100000000000000000000000000000000206057072696365030201020200";
    const D: &str = "d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5";
    #[test]
    fn doc67_genesis_and_reserve_only_prepare_roundtrip() {
        let (e, h, i, j, n, o) = (hex(E), hex(H), hex(I), hex(J), hex(N), hex(O));
        let q = budget(1_000_000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let genesis = scan_segment(&e, ctx(7, [0; 32]), &mut g, &c).unwrap();
        let parent = prepare_checkpoint(
            parse_manifest(&j, &mut g, &c).unwrap(),
            None,
            None,
            cut(),
            &[],
            &genesis,
            &[],
            &mut g,
            &c,
        )
        .unwrap();
        // An originally clean genesis may later have an exact active
        // reserve-only prefix; reread must never fabricate genesis anew.
        let later = scan_segment(&h[..h.len() - 100], ctx(7, [0; 32]), &mut g, &c).unwrap();
        assert!(parent
            .revalidate_recovery_prefix(&[], &later, &mut g, &c)
            .is_ok());
        later.release_checked().unwrap();
        let sealed = scan_segment(&h, ctx(7, [0; 32]), &mut g, &c).unwrap();
        let active = scan_segment(&i, ctx(8, sealed.sealed_digest().unwrap()), &mut g, &c).unwrap();
        let prepared = prepare_checkpoint(
            parse_manifest(&o, &mut g, &c).unwrap(),
            Some(parse_outcome(&n, &mut g, &c).unwrap()),
            Some(parent.manifest()),
            cut(),
            &[&sealed],
            &active,
            &[],
            &mut g,
            &c,
        )
        .unwrap();
        assert!(prepared
            .revalidate_recovery_prefix(&[&sealed], &active, &mut g, &c)
            .is_ok());
        assert_eq!(prepared.outcome().unwrap().highwater(), 2);
        assert_eq!(prepared.outcome().unwrap().position(), 0);
        assert_eq!(prepared.outcome().unwrap().allocations()[0].object, 2);
        assert_eq!(prepared.outcome().unwrap().coverage().ordinal, 1);
        let sealed_refs = [&sealed];
        let proof = prepared
            .qualify_materialization(
                ObservedMaterialization {
                    cut: cut(),
                    selected_manifest: &o,
                    selected_outcome: Some(&n),
                    sealed: &sealed_refs,
                    active: &active,
                    objects: &[],
                },
                &mut g,
                &c,
            )
            .unwrap();
        let history = proof.verify_selected_create_history(&mut g, &c).unwrap();
        assert_eq!(
            (
                history.high_water(),
                history.frontier(),
                history.catalog_epoch()
            ),
            (2, 0, 0)
        );
        assert_eq!(
            (history.committed(), history.aborted(), history.unknown()),
            (0, 0, 1)
        );
        assert!(matches!(
            history.allocations()[0].outcome(),
            crate::SelectedAllocationOutcome::Unknown
        ));
        history.release_checked().unwrap();

        let m = prepared.emit_manifest(&mut g, &c).unwrap();
        assert_eq!(m.as_slice(), &o);
        m.release_checked().unwrap();
        let v = prepared.emit_outcome(&mut g, &c).unwrap().unwrap();
        assert_eq!(v.as_slice(), &n);
        v.release_checked().unwrap();
        let id = prepared.manifest().identity();
        let facts = PublicationObservation {
            store: STORE,
            generation: 1,
            manifest: ObjectPair {
                writer: id.writer,
                object: id.object,
            },
            digest: prepared.manifest().payload_digest(),
            immutable_objects_barrier: true,
            manifest_file_barrier: true,
            same_parent_slot: true,
            slot_replaced: true,
            parent_barrier: true,
        };
        let interrupted = PublicationObservation {
            parent_barrier: false,
            ..facts
        };
        assert_eq!(
            prepared.verify_publication(interrupted, interrupted),
            PublicationDisposition::RetainOriginal
        );
        assert_eq!(
            prepared.verify_publication(facts, interrupted),
            PublicationDisposition::RetainOriginal
        );
        assert_eq!(
            prepared.verify_publication(facts, facts),
            PublicationDisposition::EligibleForOwnerReview
        );
        prepared.release_checked().unwrap();
        parent.release_checked().unwrap();
        genesis.release_checked().unwrap();
        sealed.release_checked().unwrap();
        active.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn source_coverage_rejects_valid_crc_foreign_reservation_and_cut() {
        let (h, i, j, n, o) = (hex(H), hex(I), hex(J), hex(N), hex(O));
        let q = budget(1_000_000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let sealed = scan_segment(&h, ctx(7, [0; 32]), &mut g, &c).unwrap();
        let active = scan_segment(&i, ctx(8, sealed.sealed_digest().unwrap()), &mut g, &c).unwrap();
        let parent = parse_manifest(&j, &mut g, &c).unwrap();
        let mut wrong = cut();
        wrong.catalog.root = [8; 16];
        assert!(prepare_checkpoint(
            parse_manifest(&o, &mut g, &c).unwrap(),
            Some(parse_outcome(&n, &mut g, &c).unwrap()),
            Some(&parent),
            wrong,
            &[&sealed],
            &active,
            &[],
            &mut g,
            &c
        )
        .is_err());
        // Re-encode the exact allocation F1 body with another transaction ID,
        // so CRC and structural payload parse still pass, but WAL match fails.
        let start = 64 + 108;
        let mut body = n[start + 16..n.len() - 4].to_vec();
        body[16] ^= 0xff;
        let frame = encode_f1_frame(FileKind::Outcome, 7, 1, &body, &mut g, &c).unwrap();
        let mut changed = n[..start].to_vec();
        changed.extend_from_slice(frame.as_slice());
        frame.release_checked().unwrap();
        let changed = parse_outcome(&changed, &mut g, &c).unwrap();
        let manifest = parse_manifest(&o, &mut g, &c).unwrap();
        assert!(crate::validation::coverage(
            &manifest,
            Some(&changed),
            &[&sealed],
            &active,
            true,
            &mut g,
            &c
        )
        .is_err());
        assert!(crate::validation::coverage(
            &manifest,
            None,
            &[&sealed],
            &active,
            true,
            &mut g,
            &c
        )
        .is_err());
        changed.release_checked().unwrap();
        manifest.release_checked().unwrap();
        parent.release_checked().unwrap();
        sealed.release_checked().unwrap();
        active.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn short_budget_cancellation_and_truncated_refuse() {
        let q = budget(125);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let input = hex(O);
        assert!(parse_manifest(&input, &mut g, &c).is_err());
        c.store(true, std::sync::atomic::Ordering::Release);
        assert!(parse_manifest(&input, &mut g, &c).is_err());
        let input = hex(N);
        assert!(parse_outcome(&input[..input.len() - 1], &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    fn lp(out: &mut Vec<u8>, bytes: &[u8]) {
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    fn object_pair(object: u64) -> ObjectPair {
        ObjectPair {
            writer: WRITER,
            object,
        }
    }
    fn digest(
        p: DigestPurpose,
        bytes: &[u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> [u8; 32] {
        structural_digest(p, bytes.len() as u64, &[bytes], g, c).unwrap()
    }
    fn append_frame(
        seq: &mut Vec<u8>,
        kind: u16,
        ordinal: u64,
        payload: &[u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) {
        let f = encode_f1_frame(FileKind::Wal, kind, ordinal, payload, g, c).unwrap();
        seq.extend_from_slice(f.as_slice());
        f.release_checked().unwrap();
    }
    #[test]
    fn terminal_create_abort_and_catalog_segment_exact_coherent_checkpoint() {
        use crate::{
            encode_manifest, encode_outcome, ActiveDescriptor, AllocationEntry, ManifestDraft,
            OutcomeDraft, OutcomeEntry, SealedEntry, Terminal, WalCoordinate,
        };
        use samueldb_storage_api::encode_f1_header;
        use samueldb_wal::Record;
        let q = budget(3_000_000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let e = hex(E);
        let h = hex(H);
        let j = hex(J);
        let reservation_end = h.len() - 100;
        let reserve = h[..reservation_end].to_vec(); // complete active reserve-only prefix
        let reservation_scan = scan_segment(&reserve, ctx(7, [0; 32]), &mut g, &c).unwrap();
        let rr = &reservation_scan.records()[0];
        let Record::Reservation(res) = rr.record() else {
            panic!("golden reservation")
        };
        let tx = res.tx;
        let client = res.key.client;
        let tenant = res.key.tenant;
        let desc = hex(B);
        let request = hex(D);
        assert_eq!(res.digest.as_slice(), request);
        let kind_create = b"\x06\x0ad1c.create";
        let caller_key = b"\x07\x01A";
        let mut begin = Vec::new();
        begin.extend_from_slice(&tx);
        for n in [0_u64, 0, 0, 1] {
            begin.extend_from_slice(&n.to_le_bytes());
        }
        begin.extend_from_slice(&request);
        begin.push(1);
        begin.extend_from_slice(&tenant);
        lp(&mut begin, kind_create);
        begin.extend_from_slice(&client);
        lp(&mut begin, caller_key);
        let catalog_id = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let mut key = vec![7, 16];
        key.extend_from_slice(&res.object);
        let mut mutation = Vec::new();
        mutation.extend_from_slice(&tx);
        mutation.extend_from_slice(&catalog_id);
        mutation.push(1);
        lp(&mut mutation, &key);
        mutation.extend_from_slice(&[0, 1]);
        lp(&mut mutation, &desc);
        let mut wal = reserve.clone();
        let begin_start = wal.len();
        append_frame(&mut wal, 0x10, 1, &begin, &mut g, &c);
        let mutation_start = wal.len();
        append_frame(&mut wal, 0x11, 2, &mutation, &mut g, &c);
        let commit_start = wal.len();
        // Independent byte concatenation of the documented batch preimage.
        let mut preimage = digest(DigestPurpose::Raw, &e, &mut g, &c).to_vec();
        for raw in [
            &wal[begin_start..mutation_start],
            &wal[mutation_start..commit_start],
        ] {
            preimage.extend_from_slice(&raw[..2]);
            preimage.extend_from_slice(&raw[8..16]);
            preimage.extend_from_slice(&raw[4..8]);
            preimage.extend_from_slice(&raw[16..raw.len() - 4]);
        }
        let batch = digest(DigestPurpose::WalBatch, &preimage, &mut g, &c);
        let mut commit = Vec::new();
        commit.extend_from_slice(&tx);
        for n in [1_u64, 1, 2] {
            commit.extend_from_slice(&n.to_le_bytes());
        }
        commit.extend_from_slice(&2_u32.to_le_bytes());
        commit.extend_from_slice(&request);
        commit.extend_from_slice(&batch);
        append_frame(&mut wal, 0x13, 3, &commit, &mut g, &c);
        // Independent authorized reservation of ID3, followed by a known abort.
        // Both original identities remain burned at H3.
        let abort_tx = [0x31; 16];
        let abort_digest = [0x71; 32];
        let kind_abort = kind_create;
        let key_abort = b"\x07\x01B";
        let mut abort_reservation = Vec::new();
        abort_reservation.extend_from_slice(&STORE);
        abort_reservation.extend_from_slice(&abort_tx);
        abort_reservation.extend_from_slice(&3_u128.to_be_bytes());
        abort_reservation.extend_from_slice(&1_u64.to_le_bytes());
        abort_reservation.extend_from_slice(&tenant);
        lp(&mut abort_reservation, kind_abort);
        abort_reservation.extend_from_slice(&client);
        lp(&mut abort_reservation, key_abort);
        abort_reservation.extend_from_slice(&abort_digest);
        let before_second_reservation = wal.clone();
        append_frame(&mut wal, 0x16, 4, &abort_reservation, &mut g, &c);
        let mut abort = Vec::new();
        abort.extend_from_slice(&abort_tx);
        abort.extend_from_slice(&tenant);
        abort.extend_from_slice(&1_u64.to_le_bytes());
        lp(&mut abort, kind_abort);
        abort.extend_from_slice(&client);
        lp(&mut abort, key_abort);
        abort.extend_from_slice(&abort_digest);
        abort.extend_from_slice(&[1, 0, 0]);
        append_frame(&mut wal, 0x15, 5, &abort, &mut g, &c);
        let prefix = digest(DigestPurpose::WalPrefix, &wal, &mut g, &c);
        let mut end = Vec::new();
        end.extend_from_slice(&5_u64.to_le_bytes());
        end.extend_from_slice(&1_u64.to_le_bytes());
        end.extend_from_slice(&[0; 32]);
        end.extend_from_slice(&prefix);
        append_frame(&mut wal, 0x14, 6, &end, &mut g, &c);
        let sealed = scan_segment(&wal, ctx(7, [0; 32]), &mut g, &c).unwrap();
        let sealed_digest = sealed.sealed_digest().unwrap();
        let active_header = encode_f1_header(
            samueldb_storage_api::F1Header {
                kind: FileKind::Wal,
                writer: WRITER,
                object: 8,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let active = scan_segment(
            &active_header,
            WalContext {
                previous_commit: 1,
                ..ctx(8, sealed_digest)
            },
            &mut g,
            &c,
        )
        .unwrap();
        // Build exact non-genesis snapshot with both distinct terminal states.
        let outcomes = [
            OutcomeEntry {
                tenant,
                kind: kind_create,
                client,
                key: caller_key,
                epoch: 1,
                digest: res.digest,
                tx,
                disposition: Terminal::Committed(1),
                origin: WalCoordinate {
                    pair: object_pair(7),
                    ordinal: 3,
                },
            },
            OutcomeEntry {
                tenant,
                kind: kind_abort,
                client,
                key: key_abort,
                epoch: 1,
                digest: abort_digest,
                tx: abort_tx,
                disposition: Terminal::Aborted(1),
                origin: WalCoordinate {
                    pair: object_pair(7),
                    ordinal: 5,
                },
            },
        ];
        let abort_record = &sealed.records()[4];
        let Record::Reservation(abort_res) = abort_record.record() else {
            panic!("second reservation")
        };
        let allocations = [
            AllocationEntry {
                object: 2,
                body: rr.payload(),
                reservation: res,
                origin: WalCoordinate {
                    pair: object_pair(7),
                    ordinal: 0,
                },
            },
            AllocationEntry {
                object: 3,
                body: abort_record.payload(),
                reservation: abort_res,
                origin: WalCoordinate {
                    pair: object_pair(7),
                    ordinal: 4,
                },
            },
        ];
        macro_rules! build_outcome {
            ($outs:expr,$grant:expr) => {{
                let outs = $outs;
                let g = $grant;
                encode_outcome(
                    OutcomeDraft {
                        identity: object_pair(9),
                        store: STORE,
                        position: 1,
                        coverage: WalCoordinate {
                            pair: object_pair(7),
                            ordinal: 6,
                        },
                        highwater: 3,
                        outcomes: outs,
                        allocations: &allocations,
                    },
                    g,
                    &c,
                )
                .unwrap()
            }};
        }
        let outcome_bytes = build_outcome!(&outcomes, &mut g);
        let snapshot = parse_outcome(outcome_bytes.as_slice(), &mut g, &c).unwrap();
        assert_eq!(snapshot.highwater(), 3);
        assert_eq!(snapshot.position(), 1);
        assert_eq!(snapshot.outcomes(), &outcomes);
        // Exact catalog segment class2, same original logical identity key
        // descriptor bytes and original committed position.
        let mut member = vec![2];
        member.extend_from_slice(&tenant);
        member.extend_from_slice(&catalog_id);
        member.extend_from_slice(&1_u64.to_le_bytes());
        lp(&mut member, &key);
        member.push(1);
        lp(&mut member, &desc);
        let mut segment = encode_f1_header(
            samueldb_storage_api::F1Header {
                kind: FileKind::Segment,
                writer: WRITER,
                object: 10,
            },
            &mut g,
            &c,
        )
        .unwrap()
        .to_vec();
        let f = encode_f1_frame(FileKind::Segment, 2, 0, &member, &mut g, &c).unwrap();
        segment.extend_from_slice(f.as_slice());
        f.release_checked().unwrap();
        let seal_desc = ObjectDescriptor {
            pair: object_pair(7),
            kind: 5,
            length: wal.len() as u64,
            digest: sealed_digest,
        };
        let tables = [SealedEntry {
            descriptor: seal_desc,
            first: 1,
            last: 1,
            predecessor: [0; 32],
        }];
        let parent = parse_manifest(&j, &mut g, &c).unwrap();
        macro_rules! build_manifest {
            ($segment:expr,$out:expr,$grant:expr) => {{
                let segment = $segment;
                let out = $out;
                let g = $grant;
                let objects = [
                    ObjectDescriptor {
                        pair: object_pair(10),
                        kind: 2,
                        length: segment.len() as u64,
                        digest: digest(DigestPurpose::Segment, segment, g, &c),
                    },
                    ObjectDescriptor {
                        pair: object_pair(9),
                        kind: 4,
                        length: out.len() as u64,
                        digest: digest(DigestPurpose::OutcomeObject, out, g, &c),
                    },
                    seal_desc,
                ];
                encode_manifest(
                    ManifestDraft {
                        identity: object_pair(11),
                        store: STORE,
                        generation: 1,
                        parent_digest: parent.payload_digest(),
                        position: 1,
                        catalog_epoch: 1,
                        policy_epoch: 0,
                        outcome: Some(object_pair(9)),
                        objects: &objects,
                        sealed: &tables,
                        active: ActiveDescriptor {
                            pair: object_pair(8),
                            first_ordinal: 0,
                            predecessor: sealed_digest,
                        },
                    },
                    g,
                    &c,
                )
                .unwrap()
            }};
        }
        let manifest_bytes = build_manifest!(&segment, outcome_bytes.as_slice(), &mut g);
        let correct = CutObservation {
            store: STORE,
            root: [9; 16],
            position: 1,
            catalog_epoch: 1,
            policy_epoch: 0,
        };
        let cut = CoherentCut {
            data: correct,
            catalog: correct,
            pinned_complete: true,
        };
        let members = [ObjectBytes {
            pair: object_pair(10),
            bytes: &segment,
        }];
        let prepared = prepare_checkpoint(
            parse_manifest(manifest_bytes.as_slice(), &mut g, &c).unwrap(),
            Some(snapshot),
            Some(&parent),
            cut,
            &[&sealed],
            &active,
            &members,
            &mut g,
            &c,
        )
        .unwrap();
        assert!(prepared
            .revalidate_materialized_cut(cut, &[&sealed], &active, &members, &mut g, &c)
            .is_ok());
        assert!(prepared
            .revalidate_materialized_cut(cut, &[&sealed], &active, &[], &mut g, &c)
            .is_err());
        assert_eq!(prepared.manifest().position(), 1);
        assert_eq!(prepared.manifest().catalog_epoch(), 1);
        assert_eq!(prepared.outcome().unwrap().outcomes().len(), 2);
        assert_eq!(prepared.outcome().unwrap().allocations().len(), 2);
        prepared.release_checked().unwrap();
        // Missing receipt cannot be covered by an otherwise genuine WAL or
        // independently reconstructed manifest holding the shortened snapshot.
        let shortened = build_outcome!(&outcomes[..1], &mut g);
        let mm = build_manifest!(&segment, shortened.as_slice(), &mut g);
        assert!(prepare_checkpoint(
            parse_manifest(mm.as_slice(), &mut g, &c).unwrap(),
            Some(parse_outcome(shortened.as_slice(), &mut g, &c).unwrap()),
            Some(&parent),
            cut,
            &[&sealed],
            &active,
            &members,
            &mut g,
            &c
        )
        .is_err());
        mm.release_checked().unwrap();
        shortened.release_checked().unwrap();
        // Independently rebuild the physical chain with no original ID3
        // reservation. The broader outcome-only abort syntax still parses,
        // but the selected create-only checkpoint must not accept the receipt.
        let mut unallocated = before_second_reservation;
        append_frame(&mut unallocated, 0x15, 4, &abort, &mut g, &c);
        let unallocated_prefix = digest(DigestPurpose::WalPrefix, &unallocated, &mut g, &c);
        let mut e2 = Vec::new();
        e2.extend_from_slice(&4_u64.to_le_bytes());
        e2.extend_from_slice(&1_u64.to_le_bytes());
        e2.extend_from_slice(&[0; 32]);
        e2.extend_from_slice(&unallocated_prefix);
        append_frame(&mut unallocated, 0x14, 5, &e2, &mut g, &c);
        let unallocated_scan = scan_segment(&unallocated, ctx(7, [0; 32]), &mut g, &c).unwrap();
        let unallocated_digest = unallocated_scan.sealed_digest().unwrap();
        let unallocated_active = scan_segment(
            &active_header,
            WalContext {
                previous_commit: 1,
                ..ctx(8, unallocated_digest)
            },
            &mut g,
            &c,
        )
        .unwrap();
        let unallocated_outcomes = [
            outcomes[0],
            OutcomeEntry {
                origin: WalCoordinate {
                    pair: object_pair(7),
                    ordinal: 4,
                },
                ..outcomes[1]
            },
        ];
        let no_original = encode_outcome(
            OutcomeDraft {
                identity: object_pair(9),
                store: STORE,
                position: 1,
                coverage: WalCoordinate {
                    pair: object_pair(7),
                    ordinal: 5,
                },
                highwater: 2,
                outcomes: &unallocated_outcomes,
                allocations: &allocations[..1],
            },
            &mut g,
            &c,
        )
        .unwrap();
        let unallocated_descriptor = ObjectDescriptor {
            pair: object_pair(7),
            kind: 5,
            length: unallocated.len() as u64,
            digest: unallocated_digest,
        };
        let unallocated_objects = [
            ObjectDescriptor {
                pair: object_pair(10),
                kind: 2,
                length: segment.len() as u64,
                digest: digest(DigestPurpose::Segment, &segment, &mut g, &c),
            },
            ObjectDescriptor {
                pair: object_pair(9),
                kind: 4,
                length: no_original.as_slice().len() as u64,
                digest: digest(
                    DigestPurpose::OutcomeObject,
                    no_original.as_slice(),
                    &mut g,
                    &c,
                ),
            },
            unallocated_descriptor,
        ];
        let unallocated_table = [SealedEntry {
            descriptor: unallocated_descriptor,
            first: 1,
            last: 1,
            predecessor: [0; 32],
        }];
        let unallocated_manifest = encode_manifest(
            ManifestDraft {
                identity: object_pair(11),
                store: STORE,
                generation: 1,
                parent_digest: parent.payload_digest(),
                position: 1,
                catalog_epoch: 1,
                policy_epoch: 0,
                outcome: Some(object_pair(9)),
                objects: &unallocated_objects,
                sealed: &unallocated_table,
                active: ActiveDescriptor {
                    pair: object_pair(8),
                    first_ordinal: 0,
                    predecessor: unallocated_digest,
                },
            },
            &mut g,
            &c,
        )
        .unwrap();
        assert!(prepare_checkpoint(
            parse_manifest(unallocated_manifest.as_slice(), &mut g, &c).unwrap(),
            Some(parse_outcome(no_original.as_slice(), &mut g, &c).unwrap()),
            Some(&parent),
            cut,
            &[&unallocated_scan],
            &unallocated_active,
            &members,
            &mut g,
            &c
        )
        .is_err());
        no_original.release_checked().unwrap();
        unallocated_manifest.release_checked().unwrap();
        unallocated_scan.release_checked().unwrap();
        unallocated_active.release_checked().unwrap();
        // Exact recomputation of F1 frame/digest on substituted tenant cannot
        // change original committed scope.
        member[1] ^= 1;
        let wrong_frame = encode_f1_frame(FileKind::Segment, 2, 0, &member, &mut g, &c).unwrap();
        let mut wrong = segment[..64].to_vec();
        wrong.extend_from_slice(wrong_frame.as_slice());
        wrong_frame.release_checked().unwrap();
        let mm = build_manifest!(&wrong, outcome_bytes.as_slice(), &mut g);
        let members = [ObjectBytes {
            pair: object_pair(10),
            bytes: &wrong,
        }];
        assert!(prepare_checkpoint(
            parse_manifest(mm.as_slice(), &mut g, &c).unwrap(),
            Some(parse_outcome(outcome_bytes.as_slice(), &mut g, &c).unwrap()),
            Some(&parent),
            cut,
            &[&sealed],
            &active,
            &members,
            &mut g,
            &c
        )
        .is_err());
        mm.release_checked().unwrap();
        manifest_bytes.release_checked().unwrap();
        outcome_bytes.release_checked().unwrap();
        parent.release_checked().unwrap();
        active.release_checked().unwrap();
        sealed.release_checked().unwrap();
        reservation_scan.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
