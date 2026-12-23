//! Exact physical prefix diagnostics. No replay, readiness or truncation.
use samueldb_encoding::FileKind;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use std::sync::atomic::AtomicBool;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalScan {
    Complete {
        bytes: u64,
        frames: u64,
    },
    Unresolved {
        first_offset: u64,
        verified_frames: u64,
    },
}
pub fn scan_physical(
    kind: FileKind,
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
) -> Result<PhysicalScan> {
    let cancel = AtomicBool::new(false);
    let n = u64::try_from(bytes.len()).map_err(|_| crate::overflow())?;
    g.check_input_bytes(n)?;
    let Some(header) = bytes.get(..64) else {
        return Ok(PhysicalScan::Unresolved {
            first_offset: 0,
            verified_frames: 0,
        });
    };
    samueldb_encoding::verify_f1_header(kind, header, g, &cancel)?;
    let mut at = 64_usize;
    let mut ordinal = 0_u64;
    while at < bytes.len() {
        g.consume_work(1)?;
        let remaining = &bytes[at..];
        if remaining.len() < 16 {
            return Ok(PhysicalScan::Unresolved {
                first_offset: u64::try_from(at).map_err(|_| crate::overflow())?,
                verified_frames: ordinal,
            });
        }
        let payload = usize::try_from(u32::from_le_bytes(
            remaining[4..8].try_into().map_err(|_| crate::invalid())?,
        ))
        .map_err(|_| crate::overflow())?;
        let extent = payload.checked_add(20).ok_or_else(crate::overflow)?;
        let Some(frame) = remaining.get(..extent) else {
            return Ok(PhysicalScan::Unresolved {
                first_offset: u64::try_from(at).map_err(|_| crate::overflow())?,
                verified_frames: ordinal,
            });
        };
        samueldb_encoding::verify_f1_frame(kind, ordinal, frame, g, &cancel)?;
        ordinal = ordinal.checked_add(1).ok_or_else(crate::overflow)?;
        at = at.checked_add(extent).ok_or_else(crate::overflow)?;
    }
    Ok(PhysicalScan::Complete {
        bytes: n,
        frames: ordinal,
    })
}

/// Retained concrete physical observation of the exact selected fixture root.
/// No conversion to NativeFence, Core readiness, recovery or write admission.
pub struct ReopenInspection<'r, 'p, 'a> {
    platform: samueldb_platform::Fence<'r, 'p>,
    media: samueldb_storage_api::MediaTuple,
    meta: crate::StoreMeta,
    selected: crate::CurrentDescriptor,
    meta_member: samueldb_platform::ExistingMember<'a>,
    slots: [Option<samueldb_platform::ExistingMember<'a>>; 2],
    older_manifest: Option<samueldb_platform::ExistingMember<'a>>,
    selected_manifest: samueldb_platform::ExistingMember<'a>,
    required: samueldb_resource::ChargedBuffer<'a, Vec<samueldb_platform::ExistingMember<'a>>>,
    active: samueldb_platform::ExistingMember<'a>,
    active_pair: crate::FilePair,
    active_scan: PhysicalScan,
}
/// New immutable physical rotation candidates staged under the exact old
/// retained root. No CURRENT update and no active append capability.
pub struct StagedRotation<'r, 'p, 'a> {
    original: ReopenInspection<'r, 'p, 'a>,
    descriptor: crate::CurrentDescriptor,
    new_manifest: samueldb_platform::ExistingMember<'a>,
    new_active: samueldb_platform::ExistingMember<'a>,
    inventory: samueldb_resource::ChargedBuffer<'a, Vec<samueldb_platform::ExistingMember<'a>>>,
}
/// Proposed new immutable member supplying exact bytes, independently checked
/// against candidate manifest descriptors. Missing or extra proposals refuse.
pub struct StagedInput<'b> {
    pub pair: crate::FilePair,
    pub bytes: &'b [u8],
}
fn member_name(obj: crate::ObjectDescriptor) -> Result<crate::PhysicalName> {
    if obj.kind() == 5 {
        crate::PhysicalName::wal(obj.pair())
    } else {
        crate::PhysicalName::object(obj.pair())
    }
}
fn required_member<'a>(
    platform: &mut samueldb_platform::Fence<'_, '_>,
    name: samueldb_platform::Name<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<samueldb_platform::ExistingMember<'a>> {
    platform
        .inspect_existing(name, g)?
        .ok_or_else(crate::indeterminate)
}
fn drain_members(
    mut members: samueldb_resource::ChargedBuffer<'_, Vec<samueldb_platform::ExistingMember<'_>>>,
) -> Result<()> {
    let mut result = Ok(());
    while let Some(m) = members.swap_remove_owned(0) {
        result = result.and(m.release_checked())
    }
    result.and(members.release_checked())
}
fn checked_descriptor(
    meta: crate::StoreMeta,
    slot: samueldb_platform::Slot,
    member: &Option<samueldb_platform::ExistingMember<'_>>,
    g: &mut RequestGrant<'_>,
) -> Result<Option<crate::CurrentDescriptor>> {
    member
        .as_ref()
        .map(|m| crate::CurrentDescriptor::verify(meta.store, slot, m.bytes(), g))
        .transpose()
}
fn manifest_member<'a>(
    platform: &mut samueldb_platform::Fence<'_, '_>,
    d: crate::CurrentDescriptor,
    g: &mut RequestGrant<'a>,
) -> Result<samueldb_platform::ExistingMember<'a>> {
    let n = crate::PhysicalName::manifest(d.generation);
    let m = required_member(platform, n.name()?, g)?;
    crate::verify_manifest(d, m.bytes(), g)?;
    Ok(m)
}
impl<'r, 'p, 'a> ReopenInspection<'r, 'p, 'a> {
    /// Only a previously provisioned closed fixture owner can supply this
    /// freshly acquired fence. Reads existing names only, no overwrite or scan
    /// of orphan names. Both slots independently checked; no silent fallback.
    pub fn inspect(
        mut platform: samueldb_platform::Fence<'r, 'p>,
        media: samueldb_storage_api::MediaTuple,
        meta: crate::StoreMeta,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !media.valid()
            || media.store != meta.store
            || !platform.scope_matches(meta.provider16, media.generation)
            || platform.generation() != media.fence
        {
            return Err(crate::refused());
        }
        let meta_member = required_member(&mut platform, samueldb_platform::Name::store_meta(), g)?;
        crate::StoreMeta::verify(meta, meta_member.bytes(), g)?;
        let a = platform.inspect_slot(samueldb_platform::Slot::A, g)?;
        let b = platform.inspect_slot(samueldb_platform::Slot::B, g)?;
        let da = checked_descriptor(meta, samueldb_platform::Slot::A, &a, g)?;
        let db = checked_descriptor(meta, samueldb_platform::Slot::B, &b, g)?;
        let (selected, older) = match (da, db) {
            (Some(a), Some(b)) => {
                let (new, old) = if a.generation > b.generation {
                    (a, b)
                } else {
                    (b, a)
                };
                if old.generation.checked_add(1) != Some(new.generation) {
                    return Err(crate::refused());
                }
                (new, Some(old))
            }
            (Some(a), None) if a.generation == 0 => (a, None),
            _ => return Err(crate::refused()),
        };
        let older_manifest = older
            .map(|d| manifest_member(&mut platform, d, g))
            .transpose()?;
        let selected_manifest = manifest_member(&mut platform, selected, g)?;
        let view = crate::verify_manifest(selected, selected_manifest.bytes(), g)?;
        if let Some(old) = older {
            if view.parent_digest() != old.digest {
                return Err(crate::refused());
            }
        }
        let mut required = g.try_retained_vector(
            u64::try_from(view.object_count()).map_err(|_| crate::overflow())?,
        )?;
        for obj in view.objects() {
            g.consume_work(1)?;
            let n = member_name(obj)?;
            let m = required_member(&mut platform, n.name()?, g)?;
            crate::verify_immutable(obj, m.bytes(), g)?;
            required.try_push_owned(m).map_err(|_| crate::overflow())?;
        }
        let active_pair = view.active();
        let n = crate::PhysicalName::wal(active_pair)?;
        let active = required_member(&mut platform, n.name()?, g)?;
        let h = samueldb_encoding::verify_f1_header(
            FileKind::Wal,
            active.bytes().get(..64).ok_or_else(crate::indeterminate)?,
            g,
            &AtomicBool::new(false),
        )?;
        if h.writer != active_pair.writer || h.object != active_pair.object {
            return Err(crate::refused());
        }
        let active_scan = scan_physical(FileKind::Wal, active.bytes(), g)?;
        // Re-establish the original membership under the same retained fixture
        // after all observations, never substitute matching length/digest alone.
        platform.recheck_existing(&meta_member, g)?;
        for (slot, member) in [samueldb_platform::Slot::A, samueldb_platform::Slot::B]
            .into_iter()
            .zip([&a, &b])
        {
            if let Some(m) = member {
                platform.recheck_existing(m, g)?;
            } else {
                platform.recheck_absent_slot(slot, g)?;
            }
        }
        if let Some(m) = &older_manifest {
            platform.recheck_existing(m, g)?
        }
        platform.recheck_existing(&selected_manifest, g)?;
        for m in required.as_slice() {
            platform.recheck_existing(m, g)?
        }
        platform.recheck_existing(&active, g)?;
        Ok(Self {
            platform,
            media,
            meta,
            selected,
            meta_member,
            slots: [a, b],
            older_manifest,
            selected_manifest,
            required,
            active,
            active_pair,
            active_scan,
        })
    }
    pub const fn selected(&self) -> crate::CurrentDescriptor {
        self.selected
    }
    pub const fn media(&self) -> samueldb_storage_api::MediaTuple {
        self.media
    }
    pub const fn active_pair(&self) -> crate::FilePair {
        self.active_pair
    }
    pub const fn active_scan(&self) -> PhysicalScan {
        self.active_scan
    }
    pub fn active_bytes(&self) -> &[u8] {
        self.active.bytes()
    }
    pub fn manifest_bytes(&self) -> &[u8] {
        self.selected_manifest.bytes()
    }
    pub fn required_count(&self) -> usize {
        self.required.as_slice().len()
    }
    /// Explicit absence of logical writable readiness is not a boolean grant.
    pub const fn writable_admitted(&self) -> bool {
        false
    }
    /// Physical retained member bytes in exact selected manifest descriptor order.
    pub fn required_bytes(&self, index: usize) -> Option<&[u8]> {
        self.required.as_slice().get(index).map(|m| m.bytes())
    }
    /// Recheck exact actual bytes, name, file identity and live retained scope.
    /// This does not qualify WAL semantics or recovered root authority.
    pub fn recheck(&self, g: &mut RequestGrant<'_>) -> Result<()> {
        self.platform.recheck_existing(&self.meta_member, g)?;
        for (slot, member) in [samueldb_platform::Slot::A, samueldb_platform::Slot::B]
            .into_iter()
            .zip(&self.slots)
        {
            if let Some(m) = member {
                self.platform.recheck_existing(m, g)?;
            } else {
                self.platform.recheck_absent_slot(slot, g)?;
            }
        }
        if let Some(m) = &self.older_manifest {
            self.platform.recheck_existing(m, g)?
        }
        self.platform.recheck_existing(&self.selected_manifest, g)?;
        for m in self.required.as_slice() {
            self.platform.recheck_existing(m, g)?
        }
        self.platform.recheck_existing(&self.active, g)
    }
    pub fn release_checked(self) -> Result<()> {
        let Self {
            platform,
            meta_member,
            slots,
            older_manifest,
            selected_manifest,
            required,
            active,
            ..
        } = self;
        let mut r = meta_member.release_checked();
        for m in slots.into_iter().flatten() {
            r = r.and(m.release_checked())
        }
        if let Some(m) = older_manifest {
            r = r.and(m.release_checked())
        }
        r = r.and(selected_manifest.release_checked());
        r = r.and(active.release_checked());
        r = r.and(drain_members(required));
        drop(platform);
        r
    }
    /// Concrete immutable rotation staging only. An independently verified
    /// recovery/terminal/allocation proof is still required before CURRENT
    /// publication; this owner never accepts a raw positive boolean.
    pub fn stage_rotation(
        mut self,
        descriptor: crate::CurrentDescriptor,
        bytes: &[u8],
        supplied: &[StagedInput<'_>],
        g: &mut RequestGrant<'a>,
    ) -> Result<StagedRotation<'r, 'p, 'a>> {
        self.recheck(g)?;
        if self.selected.generation.checked_add(1) != Some(descriptor.generation)
            || descriptor.store != self.meta.store
            || descriptor.manifest == self.selected.manifest
        {
            return Err(crate::refused());
        }
        let old = crate::verify_manifest(self.selected, self.selected_manifest.bytes(), g)?;
        let candidate = crate::verify_manifest(descriptor, bytes, g)?;
        let next = candidate.active();
        // New writer after takeover; no reuse of old physical pair or writer.
        if candidate.parent_digest() != self.selected.digest
            || next.writer == self.active_pair.writer
            || next == self.active_pair
            || candidate.checkpoint_position() != old.checkpoint_position()
            || candidate.catalog_epoch() != old.catalog_epoch()
            || candidate.policy_epoch() != old.policy_epoch()
        {
            return Err(crate::refused());
        }
        match self.active_scan {
            PhysicalScan::Complete { frames: 0, .. } => {
                if candidate.active_previous() != old.active_previous()
                    || candidate.objects().any(|o| o.pair() == self.active_pair)
                {
                    return Err(crate::refused());
                }
            }
            PhysicalScan::Complete { frames, .. } => {
                let old_bytes = self.active.bytes();
                let full = crate::checksum::digest(
                    samueldb_encoding::DigestPurpose::WalObject,
                    old_bytes,
                    g,
                )?;
                let sealed = candidate
                    .sealed()
                    .find(|s| s.object.pair() == self.active_pair)
                    .ok_or_else(crate::refused)?;
                let old_length = u64::try_from(old_bytes.len()).map_err(|_| crate::overflow())?;
                if sealed.object.length() != old_length
                    || sealed.object.digest() != full
                    || candidate.active_previous() != full
                    || sealed.predecessor != old.active_previous()
                {
                    return Err(crate::refused());
                }
                check_seal_shape(
                    old_bytes,
                    frames,
                    sealed.last_commit,
                    old.active_previous(),
                    g,
                )?;
            }
            PhysicalScan::Unresolved { .. } => return Err(crate::indeterminate()),
        }
        let mut next_sealed = candidate.sealed();
        for prior in old.sealed() {
            g.consume_work(1)?;
            if next_sealed.next() != Some(prior) {
                return Err(crate::refused());
            }
        }
        match self.active_scan {
            PhysicalScan::Complete { frames: 0, .. } => {
                if next_sealed.next().is_some() {
                    return Err(crate::refused());
                }
            }
            PhysicalScan::Complete { .. } => {
                if next_sealed
                    .next()
                    .is_none_or(|s| s.object.pair() != self.active_pair)
                    || next_sealed.next().is_some()
                {
                    return Err(crate::refused());
                }
            }
            PhysicalScan::Unresolved { .. } => return Err(crate::indeterminate()),
        }
        // Preserve existing history references in this narrow rotation candidate;
        // no omission/retirement or arbitrary checkpoint replacement qualifies.
        for previous in old.objects() {
            let mut found = false;
            for o in candidate.objects() {
                g.consume_work(1)?;
                if o == previous {
                    found = true;
                    break;
                }
            }
            if !found {
                return Err(crate::refused());
            }
        }
        // Verify supplied inventory before creating anything. No surplus or duplicates.
        for (i, s) in supplied.iter().enumerate() {
            let mut found = None;
            for o in candidate.objects() {
                g.consume_work(1)?;
                if o.pair() == s.pair {
                    found = Some(o);
                    break;
                }
            }
            crate::verify_immutable(found.ok_or_else(crate::refused)?, s.bytes, g)?;
            for prior in &supplied[..i] {
                g.consume_work(1)?;
                if prior.pair == s.pair {
                    return Err(crate::refused());
                }
            }
        }
        // Verify all existing required names, and preflight missing proposals.
        for obj in candidate.objects() {
            let n = member_name(obj)?;
            let existing = self.platform.inspect_existing(n.name()?, g)?;
            let proposed = supplied.iter().find(|i| i.pair == obj.pair());
            match (existing, proposed) {
                (Some(m), None) => {
                    crate::verify_immutable(obj, m.bytes(), g)?;
                    m.release_checked()?;
                }
                (None, Some(_)) => {}
                (Some(m), Some(_)) => {
                    m.release_checked()?;
                    return Err(crate::refused());
                }
                (None, None) => return Err(crate::indeterminate()),
            }
        }
        let next_name = crate::PhysicalName::wal(next)?;
        if let Some(existing) = self.platform.inspect_existing(next_name.name()?, g)? {
            existing.release_checked()?;
            return Err(crate::refused());
        }
        let manifest_name = crate::PhysicalName::manifest(descriptor.generation);
        if let Some(existing) = self.platform.inspect_existing(manifest_name.name()?, g)? {
            existing.release_checked()?;
            return Err(crate::refused());
        }
        // Stage only verified new immutable members with exact file+parent barriers.
        for input in supplied {
            let obj = candidate
                .objects()
                .find(|o| o.pair() == input.pair)
                .ok_or_else(crate::refused)?;
            let n = member_name(obj)?;
            let installed = self.platform.create_immutable(n.name()?, input.bytes, g)?;
            self.platform.observe(&installed, g)?;
        }
        let mut inventory = g.try_retained_vector(
            u64::try_from(candidate.object_count()).map_err(|_| crate::overflow())?,
        )?;
        for obj in candidate.objects() {
            let n = member_name(obj)?;
            let m = required_member(&mut self.platform, n.name()?, g)?;
            crate::verify_immutable(obj, m.bytes(), g)?;
            inventory.try_push_owned(m).map_err(|_| crate::overflow())?;
        }
        // Fresh successor header and immutable candidate manifest synchronized; do
        // not expose active WAL handle or change parity slot.
        let h = samueldb_encoding::encode_f1_header(
            samueldb_encoding::F1Header {
                kind: FileKind::Wal,
                writer: next.writer,
                object: next.object,
            },
            g,
            &AtomicBool::new(false),
        )?;
        let installed = self.platform.create_immutable(next_name.name()?, &h, g)?;
        self.platform.observe(&installed, g)?;
        let new_active = required_member(&mut self.platform, next_name.name()?, g)?;
        if new_active.bytes() != h {
            return Err(crate::refused());
        }
        let installed = self
            .platform
            .create_immutable(manifest_name.name()?, bytes, g)?;
        self.platform.observe(&installed, g)?;
        let new_manifest = required_member(&mut self.platform, manifest_name.name()?, g)?;
        crate::verify_manifest(descriptor, new_manifest.bytes(), g)?;
        self.recheck(g)?;
        self.platform.recheck_existing(&new_active, g)?;
        self.platform.recheck_existing(&new_manifest, g)?;
        for m in inventory.as_slice() {
            self.platform.recheck_existing(m, g)?
        }
        Ok(StagedRotation {
            original: self,
            descriptor,
            new_manifest,
            new_active,
            inventory,
        })
    }
}
impl samueldb_storage_api::ReopenedMaterialization for ReopenInspection<'_, '_, '_> {
    fn media(&self) -> samueldb_storage_api::MediaTuple {
        ReopenInspection::media(self)
    }
    fn selected_manifest(&self) -> &[u8] {
        self.manifest_bytes()
    }
    fn required_count(&self) -> usize {
        ReopenInspection::required_count(self)
    }
    fn required_bytes(&self, index: usize) -> Option<&[u8]> {
        ReopenInspection::required_bytes(self, index)
    }
    fn active_bytes(&self) -> &[u8] {
        ReopenInspection::active_bytes(self)
    }
    fn recheck(&self, grant: &mut RequestGrant<'_>) -> Result<()> {
        ReopenInspection::recheck(self, grant)
    }
}

impl StagedRotation<'_, '_, '_> {
    pub const fn candidate(&self) -> crate::CurrentDescriptor {
        self.descriptor
    }
    pub const fn original_selected(&self) -> crate::CurrentDescriptor {
        self.original.selected
    }
    pub const fn successor_published(&self) -> bool {
        false
    }
    pub fn candidate_manifest_bytes(&self) -> &[u8] {
        self.new_manifest.bytes()
    }
    pub fn successor_header_bytes(&self) -> &[u8] {
        self.new_active.bytes()
    }
    pub fn release_checked(self) -> Result<()> {
        let Self {
            original,
            new_manifest,
            new_active,
            inventory,
            ..
        } = self;
        new_manifest
            .release_checked()
            .and(new_active.release_checked())
            .and(drain_members(inventory))
            .and(original.release_checked())
    }
}
/// Seal checks are purely structural preconditions of physical staging. The WAL
/// owner still qualifies complete terminal semantics and exact last commit.
fn check_seal_shape(
    bytes: &[u8],
    frames: u64,
    last_commit: u64,
    previous: [u8; 32],
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    if frames < 2 {
        return Err(crate::refused());
    }
    let mut offset = 64_usize;
    let mut ordinal = 0_u64;
    let cancel = AtomicBool::new(false);
    while offset < bytes.len() {
        g.consume_work(1)?;
        let remaining = &bytes[offset..];
        let header = remaining.get(..16).ok_or_else(crate::invalid)?;
        let n = usize::try_from(u32::from_le_bytes(
            header[4..8].try_into().map_err(|_| crate::invalid())?,
        ))
        .map_err(|_| crate::overflow())?;
        let extent = n.checked_add(20).ok_or_else(crate::overflow)?;
        let frame = samueldb_encoding::verify_f1_frame(
            FileKind::Wal,
            ordinal,
            remaining.get(..extent).ok_or_else(crate::invalid)?,
            g,
            &cancel,
        )?;
        let end = offset.checked_add(extent).ok_or_else(crate::overflow)?;
        if frame.kind() == 0x0014 {
            let p = frame.payload();
            if end != bytes.len()
                || ordinal.checked_add(1) != Some(frames)
                || p.len() != 80
                || u64::from_le_bytes(p[..8].try_into().map_err(|_| crate::invalid())?)
                    != ordinal.checked_sub(1).ok_or_else(crate::invalid)?
                || u64::from_le_bytes(p[8..16].try_into().map_err(|_| crate::invalid())?)
                    != last_commit
                || p[16..48] != previous
                || p[48..]
                    != crate::checksum::digest(
                        samueldb_encoding::DigestPurpose::WalPrefix,
                        &bytes[..offset],
                        g,
                    )?
            {
                return Err(crate::refused());
            }
            return Ok(());
        }
        offset = end;
        ordinal = ordinal.checked_add(1).ok_or_else(crate::overflow)?;
    }
    Err(crate::refused())
}
#[cfg(test)]
#[test]
fn exact_first_unresolved_frame_keeps_verified_prefix() {
    use samueldb_encoding::{encode_f1_frame, encode_f1_header, F1Header};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 10000)
        .with(Dimension::RetainedBytes, 10000)
        .with(Dimension::InputBytes, 10000)
        .with(Dimension::OutputBytes, 10000)
        .with(Dimension::WorkUnits, 10000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let c = AtomicBool::new(false);
    let h = encode_f1_header(
        F1Header {
            kind: FileKind::Wal,
            writer: [1; 16],
            object: 1,
        },
        &mut g,
        &c,
    )
    .unwrap();
    let f = encode_f1_frame(FileKind::Wal, 0x0016, 0, b"not interpreted", &mut g, &c).unwrap();
    let mut bytes = h.to_vec();
    bytes.extend_from_slice(f.as_slice());
    let prefix = bytes.len() as u64;
    bytes.extend_from_slice(&f.as_slice()[..8]);
    assert_eq!(
        scan_physical(FileKind::Wal, &bytes, &mut g).unwrap(),
        PhysicalScan::Unresolved {
            first_offset: prefix,
            verified_frames: 1
        }
    );
    f.release_checked().unwrap();
    g.release_checked().unwrap();
}

#[cfg(test)]
mod reopen_tests {
    use super::*;
    use crate::{CurrentDescriptor, FilePair, NativeFence, PhysicalName, StoreMeta};
    use samueldb_encoding::{encode_f1_frame, encode_f1_header, DigestPurpose, F1Header};
    use samueldb_platform::{AppendProgress, FixtureRoot, FixtureScope, Name, Parent};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_storage_api::MediaTuple;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let mut p = std::env::temp_dir();
            p.push(format!(
                "sdb-native225-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            assert!(!p.exists());
            Self(p)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            if self.0.exists() {
                std::fs::remove_dir_all(&self.0).unwrap()
            }
        }
    }
    fn q() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::OutputBytes, 100000)
            .with(Dimension::WorkUnits, 2000000)
    }
    fn meta() -> StoreMeta {
        StoreMeta {
            store: [1; 16],
            provider16: [2; 16],
        }
    }
    fn media(fence: u64) -> MediaTuple {
        MediaTuple {
            store: [1; 16],
            incarnation: 1,
            provider: [4; 32],
            generation: 1,
            fence,
            namespace: 1,
        }
    }
    fn scope() -> FixtureScope {
        FixtureScope {
            provider: [2; 16],
            qualification_generation: 1,
            closed_private_parent: true,
            all_writers_cooperative: true,
            stable_mount: true,
        }
    }
    fn pair(writer: u8, object: u64) -> FilePair {
        FilePair {
            writer: [writer; 16],
            object,
        }
    }
    fn f1(
        kind: FileKind,
        p: FilePair,
        frame_kind: u16,
        payload: &[u8],
        g: &mut RequestGrant<'_>,
    ) -> Vec<u8> {
        let c = AtomicBool::new(false);
        let h = encode_f1_header(
            F1Header {
                kind,
                writer: p.writer,
                object: p.object,
            },
            g,
            &c,
        )
        .unwrap();
        let f = encode_f1_frame(kind, frame_kind, 0, payload, g, &c).unwrap();
        let mut out = h.to_vec();
        out.extend_from_slice(f.as_slice());
        f.release_checked().unwrap();
        out
    }
    fn manifest(
        payload: &[u8],
        generation: u64,
        p: FilePair,
        g: &mut RequestGrant<'_>,
    ) -> (CurrentDescriptor, Vec<u8>) {
        let descriptor = CurrentDescriptor {
            store: [1; 16],
            generation,
            manifest: p,
            digest: crate::checksum::digest(DigestPurpose::Manifest, payload, g).unwrap(),
        };
        (descriptor, f1(FileKind::Manifest, p, 1, payload, g))
    }
    fn genesis(active: FilePair, g: &mut RequestGrant<'_>) -> (CurrentDescriptor, Vec<u8>) {
        let mut p = [0_u8; 153];
        p[..16].copy_from_slice(&[1; 16]);
        p[89..105].copy_from_slice(&active.writer);
        p[105..113].copy_from_slice(&active.object.to_le_bytes());
        manifest(&p, 0, pair(6, 2), g)
    }
    fn setup<'p, 'a>(
        p: &'p Temp,
        g: &mut RequestGrant<'a>,
        append: bool,
    ) -> (FixtureRoot<'p>, CurrentDescriptor, FilePair, Vec<u8>) {
        let mut root = FixtureRoot::provision(&p.0, scope(), g).unwrap();
        let active = pair(3, 1);
        let (descriptor, m) = genesis(active, g);
        let name = PhysicalName::wal(active).unwrap();
        let platform = root.acquire(g).unwrap();
        let mut native = NativeFence::fresh(platform, media(1), meta(), g).unwrap();
        let wal = native.create_active_wal([8; 16], active, &name, g).unwrap();
        let slot = native
            .publish_clean_genesis(
                &wal,
                &m,
                descriptor,
                Name::immutable(Parent::Root, "genesis-stage").unwrap(),
                g,
            )
            .unwrap();
        drop(slot);
        if append {
            let frame = encode_f1_frame(
                FileKind::Wal,
                0x0016,
                0,
                b"physical-only frame",
                g,
                &AtomicBool::new(false),
            )
            .unwrap();
            let AppendProgress::Complete(a) = native
                .platform
                .append_wal(&wal.wal, 64, frame.as_slice(), g)
                .unwrap()
            else {
                panic!("append")
            };
            let _barrier = native.platform.barrier_append(&wal.wal, a, g).unwrap();
            frame.release_checked().unwrap();
        }
        drop(wal);
        drop(native);
        (root, descriptor, active, m)
    }
    #[test]
    fn actual_reopen_active_bytes_and_stale_metadata_fail_closed() {
        let p = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, descriptor, active, manifest) = setup(&p, &mut g, true);
        let inspected =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        assert_eq!(inspected.selected(), descriptor);
        assert_eq!(inspected.active_pair(), active);
        assert_eq!(inspected.manifest_bytes(), manifest);
        assert_eq!(inspected.required_count(), 0);
        assert!(!inspected.writable_admitted());
        let exact = std::fs::read(
            p.0.join("wal")
                .join(PhysicalName::wal(active).unwrap().text()),
        )
        .unwrap();
        assert_eq!(inspected.active_bytes(), exact);
        assert_eq!(
            inspected.active_scan(),
            PhysicalScan::Complete {
                bytes: u64::try_from(exact.len()).unwrap(),
                frames: 1
            }
        );
        inspected.release_checked().unwrap();
        // Deliberate fixture fault injection after releasing writer. No agency or
        // supported hostile-root claim: exact original bytes changed and refuse.
        let mut current = std::fs::read(p.0.join("CURRENT.A")).unwrap();
        current[99] ^= 1;
        std::fs::write(p.0.join("CURRENT.A"), current).unwrap();
        assert!(
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(3), meta(), &mut g)
                .is_err()
        );
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn actual_header_only_rotation_stages_but_does_not_publish() {
        let p = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, descriptor, old_active, _) = setup(&p, &mut g, false);
        let current = std::fs::read(p.0.join("CURRENT.A")).unwrap();
        let new_active = pair(9, 1);
        let outcome = pair(8, 1);
        let outcome_bytes = f1(
            FileKind::Outcome,
            outcome,
            6,
            b"structural only: semantic recovery remains held",
            &mut g,
        );
        let outcome_digest =
            crate::checksum::digest(DigestPurpose::OutcomeObject, &outcome_bytes, &mut g).unwrap();
        // Manifest prefix, one outcome reference, one exact object descriptor,
        // zero sealed entries and fresh active chain genesis. No checkpoint movement.
        let mut payload = Vec::new();
        payload.extend_from_slice(&[1; 16]);
        payload.extend_from_slice(&1_u64.to_le_bytes());
        payload.extend_from_slice(&descriptor.digest);
        payload.extend_from_slice(&[0; 24]);
        payload.push(1);
        payload.extend_from_slice(&outcome.writer);
        payload.extend_from_slice(&outcome.object.to_le_bytes());
        payload.extend_from_slice(&1_u32.to_le_bytes());
        payload.extend_from_slice(&outcome.writer);
        payload.extend_from_slice(&outcome.object.to_le_bytes());
        payload.extend_from_slice(&4_u16.to_le_bytes());
        payload.extend_from_slice(&(outcome_bytes.len() as u64).to_le_bytes());
        payload.extend_from_slice(&outcome_digest);
        payload.extend_from_slice(&0_u32.to_le_bytes());
        payload.extend_from_slice(&new_active.writer);
        payload.extend_from_slice(&new_active.object.to_le_bytes());
        payload.extend_from_slice(&[0; 40]);
        let (new_descriptor, new_manifest) = manifest(&payload, 1, pair(6, 3), &mut g);
        let inspection =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        assert_eq!(
            inspection.active_scan(),
            PhysicalScan::Complete {
                bytes: 64,
                frames: 0
            }
        );
        let staged = inspection
            .stage_rotation(
                new_descriptor,
                &new_manifest,
                &[StagedInput {
                    pair: outcome,
                    bytes: &outcome_bytes,
                }],
                &mut g,
            )
            .unwrap();
        assert_eq!(staged.original_selected(), descriptor);
        assert_eq!(staged.candidate(), new_descriptor);
        assert!(!staged.successor_published());
        assert_eq!(staged.candidate_manifest_bytes(), new_manifest);
        assert_eq!(staged.successor_header_bytes().len(), 64);
        assert_eq!(std::fs::read(p.0.join("CURRENT.A")).unwrap(), current);
        assert!(!p.0.join("CURRENT.B").exists());
        assert!(p
            .0
            .join("wal")
            .join(PhysicalName::wal(new_active).unwrap().text())
            .exists());
        staged.release_checked().unwrap();
        let inspected =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(3), meta(), &mut g)
                .unwrap();
        assert_eq!(inspected.active_pair(), old_active);
        assert_eq!(inspected.selected(), descriptor);
        inspected.release_checked().unwrap();
        g.release_checked().unwrap();
    }
}
