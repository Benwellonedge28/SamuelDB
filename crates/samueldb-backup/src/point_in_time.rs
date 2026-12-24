//! Exact H1-ID1 sealed extent binding, no logical replay or publication.
use crate::*;
use samueldb_storage_api::DigestPurpose;
use samueldb_wal::{
    verify_sealed_history, ArchiveAnchor, ArchivePhysicalLocator, ArchiveRecordKind, Record,
    SealedHistory,
};
pub struct H1Archive<'b, 'a> {
    history: SealedHistory<'b, 'a>,
    base_footer: [u8; 32],
    footer: [u8; 32],
    store: [u8; 16],
    high_water: u128,
}
impl<'b, 'a> H1Archive<'b, 'a> {
    pub fn footer(&self) -> [u8; 32] {
        self.footer
    }
    pub fn base_footer(&self) -> [u8; 32] {
        self.base_footer
    }
    pub fn history(&self) -> &SealedHistory<'b, 'a> {
        &self.history
    }
    pub fn release_checked(self) -> Result<()> {
        self.history.release_checked()
    }
}
/// Expected prior context comes from independent B1 expectation, not H1 fields.
pub fn inspect_h1<'b, 'a>(
    base: &BoundSnapshot<'_, 'b, 'a>,
    anchor: ArchiveAnchor<'b>,
    bytes: &'b [u8],
    expected_footer: [u8; 32],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<H1Archive<'b, 'a>> {
    let archive = base.archive();
    if !archive.same_ledger(g) || !base.empty_state_checked() {
        return Err(error(ErrorCode::Denied));
    }
    inspect_h1_bound(
        archive,
        base.high_water(),
        anchor,
        bytes,
        expected_footer,
        g,
        c,
    )
}

// Sole H1 wire verifier, reached only via verified empty or typed base.
fn inspect_h1_bound<'b, 'a>(
    archive: &B1Archive<'_, 'a>,
    initial_high: u128,
    anchor: ArchiveAnchor<'b>,
    bytes: &'b [u8],
    expected_footer: [u8; 32],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<H1Archive<'b, 'a>> {
    let cut = archive.cut();
    if !archive.same_ledger(g) {
        return Err(error(ErrorCode::Denied));
    }
    g.check_input_bytes(n(bytes.len())?)?;
    step(g, c, 104)?;
    let hdr = bytes.get(..104).ok_or_else(invalid)?;
    if &hdr[..8] != b"SDBHST01"
        || u16at(hdr, 8)? != 1
        || u16at(hdr, 10)? != 1
        || u32at(hdr, 12)? != 1
    {
        return Err(error(ErrorCode::Unsupported));
    }
    if hdr[16..32] != cut.store || hdr[32..64] != archive.footer() || u32at(hdr, 100)? != 0 {
        return Err(invalid());
    }
    let actual_active = archive
        .members()
        .iter()
        .find(|m| m.kind == 7)
        .ok_or_else(invalid)?;
    if actual_active.bytes != anchor.active_header
        || actual_active.writer != anchor.context.writer
        || actual_active.object != anchor.context.object
        || anchor.context.store != cut.store
        || anchor.context.previous_commit != cut.position
    {
        return Err(invalid());
    }
    if hash(DigestPurpose::H1BaseActive, actual_active.bytes, g, c)? != array(hdr, 64)? {
        return Err(invalid());
    }
    let manifest = samueldb_checkpoint::parse_manifest(
        archive
            .members()
            .iter()
            .find(|m| m.kind == 3)
            .ok_or_else(invalid)?
            .bytes,
        g,
        c,
    )?;
    let anchor_ok = (|| {
        if manifest.active().predecessor != anchor.context.preceding_sealed_digest
            || anchor.prior_sealed_objects.len() != manifest.sealed().len()
        {
            return Err(invalid());
        }
        for (old, want) in manifest.sealed().iter().zip(anchor.prior_sealed_objects) {
            step(g, c, 1)?;
            if old.descriptor.pair.object != *want {
                return Err(invalid());
            }
        }
        Ok(())
    })();
    manifest.release_checked()?;
    anchor_ok?;
    let count = u64::from(u32at(hdr, 96)?);
    let end = bytes.len().checked_sub(32).ok_or_else(invalid)?;
    let body = bytes.get(..end).ok_or_else(invalid)?;
    if end < 104 || count == 0 || count > n((end - 104) / 176)? {
        return Err(invalid());
    }
    let footer = array(bytes, end)?;
    if footer != expected_footer || hash(DigestPurpose::H1Extent, body, g, c)? != footer {
        return Err(error(ErrorCode::Corrupt));
    }
    let mut members = g.try_retained_vector(count)?;
    let mut prefixes = match g.try_retained_vector(count) {
        Ok(v) => v,
        Err(e) => {
            members.release_checked()?;
            return Err(e);
        }
    };
    let built = (|| {
        let mut at = 104usize;
        for _ in 0..count {
            step(g, c, 112)?;
            let p = body
                .get(at..at.checked_add(112).ok_or_else(shortage)?)
                .ok_or_else(invalid)?;
            at += 112;
            let len = usize::try_from(u64at(p, 24)?).map_err(|_| shortage())?;
            if len < 64 {
                return Err(invalid());
            }
            let end = at.checked_add(len).ok_or_else(shortage)?;
            let wal = body.get(at..end).ok_or_else(invalid)?;
            at = end;
            push(&mut members, wal)?;
            push(&mut prefixes, p)?;
        }
        if at != body.len() {
            return Err(invalid());
        }
        verify_sealed_history(anchor, members.as_slice(), g, c)
    })();
    let history = match built {
        Ok(h) => h,
        Err(e) => {
            members.release_checked().and(prefixes.release_checked())?;
            return Err(e);
        }
    };
    let checked = (|| {
        let mut full_h = initial_high;
        for (p, m) in prefixes.as_slice().iter().zip(history.members()) {
            step(g, c, 112)?;
            let ctx = m.context();
            let mut first = 0;
            let mut last = 0;
            for record in m.records() {
                step(g, c, 1)?;
                if let Record::Reservation(x) = record.record() {
                    full_h = full_h.checked_add(1).ok_or_else(shortage)?;
                    if u128::from_be_bytes(x.object) != full_h {
                        return Err(invalid());
                    }
                }
                if let Record::Commit(x) = record.record() {
                    if first == 0 {
                        first = x.position
                    }
                    last = x.position
                }
            }
            if p[..16] != ctx.writer
                || u64at(p, 16)? != ctx.object
                || array::<32>(p, 32)? != ctx.preceding_sealed_digest
                || Some(array(p, 64)?) != m.sealed_digest()
                || u64at(p, 96)? != first
                || u64at(p, 104)? != last
            {
                return Err(invalid());
            }
        }
        step(g, c, 1)
    })();
    let drain = members.release_checked().and(prefixes.release_checked());
    if let Err(e) = checked.and(drain) {
        history.release_checked()?;
        return Err(e);
    }
    Ok(H1Archive {
        history,
        base_footer: archive.footer(),
        footer,
        store: cut.store,
        high_water: initial_high,
    })
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StructuralTarget {
    CommitThrough(u64),
    PhysicalThrough(ArchivePhysicalLocator),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StructuralCut {
    pub store: [u8; 16],
    pub base_footer: [u8; 32],
    pub extent_footer: [u8; 32],
    pub physical: ArchivePhysicalLocator,
    pub frontier: u64,
    pub high_water: u128,
}
/// Only physical prefix disposition; catalog/policy/row/outcome replay not established.
pub fn select_structural_cut<'a>(
    h: &H1Archive<'_, 'a>,
    target: StructuralTarget,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<StructuralCut> {
    let found = match target {
        StructuralTarget::CommitThrough(pos) => h.history.find_commit(pos, g, c)?,
        StructuralTarget::PhysicalThrough(loc) => h.history.find_physical(loc, g, c)?,
    };
    let mut frontier = h.history.anchor().context.previous_commit;
    let mut high_water = h.high_water;
    for s in h.history.members() {
        for r in s.records() {
            step(g, c, 1)?;
            match r.record() {
                Record::Reservation(v) => {
                    let id = u128::from_be_bytes(v.object);
                    if id != high_water.checked_add(1).ok_or_else(shortage)? {
                        return Err(invalid());
                    }
                    high_water = id
                }
                Record::Commit(v) => frontier = v.position,
                _ => {}
            }
            if core::ptr::eq(found, r) {
                let kind = match r.record() {
                    Record::Commit(_) => ArchiveRecordKind::Commit,
                    Record::Abort(_) => ArchiveRecordKind::Abort,
                    Record::Reservation(_) => ArchiveRecordKind::Allocation,
                    _ => return Err(invalid()),
                };
                let physical = ArchivePhysicalLocator {
                    writer: s.context().writer,
                    locator: samueldb_wal::WalLocator {
                        object: s.context().object,
                        ordinal: r.ordinal(),
                    },
                    kind,
                };
                return Ok(StructuralCut {
                    store: h.store,
                    base_footer: h.base_footer,
                    extent_footer: h.footer,
                    physical,
                    frontier,
                    high_water,
                });
            }
        }
    }
    Err(unavailable())
}

/// Private fixture extent assembly over complete actual owner-checked scans.
/// No external destination or publication. Caller separately pins expected footer.
pub fn assemble_h1<'b, 'a>(
    base: &BoundSnapshot<'_, 'b, 'a>,
    anchor: ArchiveAnchor<'b>,
    members: &[&'b [u8]],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    if !base.empty_state_checked() {
        return Err(error(ErrorCode::Denied));
    }
    assemble_h1_bound(base.archive(), base.high_water(), anchor, members, g, c)
}

fn assemble_h1_bound<'b, 'a>(
    archive: &B1Archive<'_, 'a>,
    initial_high: u128,
    anchor: ArchiveAnchor<'b>,
    members: &[&'b [u8]],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    if !archive.same_ledger(g) {
        return Err(error(ErrorCode::Denied));
    }
    let h = verify_sealed_history(anchor, members, g, c)?;
    let result = (|| {
        let count = u32::try_from(h.members().len()).map_err(|_| shortage())?;
        let total = h.members().iter().try_fold(136u64, |n_, m| {
            n_.checked_add(112)
                .and_then(|x| x.checked_add(u64::try_from(m.bytes().len()).ok()?))
                .ok_or_else(shortage)
        })?;
        g.check_input_bytes(total)?;
        let mut out = g.try_retained_vector(total)?;
        let written = (|| {
            let mut head = [0; 104];
            head[..8].copy_from_slice(b"SDBHST01");
            head[8..10].copy_from_slice(&1u16.to_le_bytes());
            head[10..12].copy_from_slice(&1u16.to_le_bytes());
            head[12..16].copy_from_slice(&1u32.to_le_bytes());
            head[16..32].copy_from_slice(&archive.cut().store);
            head[32..64].copy_from_slice(&archive.footer());
            head[64..96].copy_from_slice(&hash(
                DigestPurpose::H1BaseActive,
                anchor.active_header,
                g,
                c,
            )?);
            head[96..100].copy_from_slice(&count.to_le_bytes());
            fn append(
                out: &mut ChargedBuffer<'_, Vec<u8>>,
                bytes: &[u8],
                g: &mut RequestGrant<'_>,
                c: &AtomicBool,
            ) -> Result<()> {
                for x in bytes {
                    step(g, c, 1)?;
                    push(out, *x)?
                }
                Ok(())
            }
            append(&mut out, &head, g, c)?;
            for s in h.members() {
                let mut prefix = [0; 112];
                let ctx = s.context();
                prefix[..16].copy_from_slice(&ctx.writer);
                prefix[16..24].copy_from_slice(&ctx.object.to_le_bytes());
                prefix[24..32].copy_from_slice(&n(s.bytes().len())?.to_le_bytes());
                prefix[32..64].copy_from_slice(&ctx.preceding_sealed_digest);
                prefix[64..96].copy_from_slice(&s.sealed_digest().ok_or_else(invalid)?);
                let mut first = 0u64;
                let mut last = 0u64;
                for r in s.records() {
                    step(g, c, 1)?;
                    if let Record::Commit(x) = r.record() {
                        if first == 0 {
                            first = x.position
                        }
                        last = x.position
                    }
                }
                prefix[96..104].copy_from_slice(&first.to_le_bytes());
                prefix[104..112].copy_from_slice(&last.to_le_bytes());
                append(&mut out, &prefix, g, c)?;
                append(&mut out, s.bytes(), g, c)?;
            }
            let footer = hash(DigestPurpose::H1Extent, out.as_slice(), g, c)?;
            append(&mut out, &footer, g, c)?;
            // This private output is structurally checked; its generated footer is
            // not independent authority. The caller must independently pin it.
            let checked =
                inspect_h1_bound(archive, initial_high, anchor, out.as_slice(), footer, g, c)?;
            checked.release_checked()
        })();
        if let Err(e) = written {
            out.release_checked()?;
            return Err(e);
        }
        Ok(out)
    })();
    h.release_checked()?;
    result
}

use samueldb_storage_api::ReopenedMaterialization;

/// A nonempty typed B1 owner paired with an exact immutable structural H1
/// suffix. The base remains borrowed for subsequent recheck. No typed suffix
/// result, live source pin, restore handle, authorization or receipt.
pub struct TypedBaseH1<'t, 's, 'p, 'b, 'w, 'a, S> {
    base: &'t TypedReopenedSnapshot<'s, 'p, 'b, 'a, S>,
    extent: H1Archive<'w, 'a>,
}
impl<'t, 's, 'p, 'b, 'w, 'a, S: ReopenedMaterialization> TypedBaseH1<'t, 's, 'p, 'b, 'w, 'a, S> {
    #[cfg(feature = "archive-typed-fixture")]
    pub(crate) fn proof(&self) -> &'p samueldb_checkpoint::MaterializedCutProof<'p, 'b, 'a> {
        self.base.proof()
    }
    #[cfg(feature = "archive-typed-fixture")]
    pub(crate) fn original_cut(&self) -> B1Cut {
        self.base.archive().cut()
    }
    pub fn footer(&self) -> [u8; 32] {
        self.extent.footer()
    }
    pub fn base_footer(&self) -> [u8; 32] {
        self.extent.base_footer()
    }
    /// Observed structural history, not independently sufficient for logical
    /// replay or read authority. Refuse stale original physical observation.
    pub fn checked_history(
        &self,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<&SealedHistory<'w, 'a>> {
        self.base.recheck(g, c)?;
        if !self.extent.history().same_ledger(g)
            || self.extent.base_footer() != self.base.archive().footer()
            || self.extent.store != self.base.archive().cut().store
            || self.extent.high_water != self.base.facts().high_water
        {
            return Err(error(ErrorCode::Denied));
        }
        step(g, c, 1)?;
        Ok(self.extent.history())
    }
    pub fn select(
        &self,
        target: StructuralTarget,
        expected: StructuralCut,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<StructuralCut> {
        self.checked_history(g, c)?;
        let actual = select_structural_cut(&self.extent, target, g, c)?;
        if actual != expected {
            return Err(error(ErrorCode::Denied));
        }
        self.checked_history(g, c)?;
        Ok(actual)
    }
    pub fn release_checked(self) -> Result<()> {
        self.extent.release_checked()
    }
}

/// Validate structural suffix against an already owner-qualified typed B1.
/// Never accepts a plain caller-supplied high-water value or nonempty
/// BoundSnapshot. Footer expectation remains independent of generated bytes.
pub fn inspect_typed_base_h1<'t, 's, 'p, 'b, 'w, 'a, S: ReopenedMaterialization>(
    base: &'t TypedReopenedSnapshot<'s, 'p, 'b, 'a, S>,
    anchor: ArchiveAnchor<'w>,
    bytes: &'w [u8],
    expected_footer: [u8; 32],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<TypedBaseH1<'t, 's, 'p, 'b, 'w, 'a, S>> {
    base.recheck(g, c)?;
    let extent = inspect_h1_bound(
        base.archive(),
        base.facts().high_water,
        anchor,
        bytes,
        expected_footer,
        g,
        c,
    )?;
    let paired = TypedBaseH1 { base, extent };
    if let Err(e) = paired.checked_history(g, c) {
        paired.release_checked()?;
        return Err(e);
    }
    Ok(paired)
}

/// Detached structural assembly over original nonempty typed B1 and complete
/// later owner-checked WAL members. Recheck retained source before and after;
/// generated footer is not independent acceptance evidence.
pub fn assemble_typed_base_h1<'w, 'a, S: ReopenedMaterialization>(
    base: &TypedReopenedSnapshot<'_, '_, '_, 'a, S>,
    anchor: ArchiveAnchor<'w>,
    members: &[&'w [u8]],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    base.recheck(g, c)?;
    let out = assemble_h1_bound(
        base.archive(),
        base.facts().high_water,
        anchor,
        members,
        g,
        c,
    )?;
    if let Err(e) = base.recheck(g, c) {
        out.release_checked()?;
        return Err(e);
    }
    Ok(out)
}
