//! Complete structural manifest inventory and exact descriptor binding.
//! Verified physical members and reservation provenance remain recovery-owned.
use crate::{CurrentDescriptor, FilePair};
use samueldb_encoding::{DigestPurpose, FileKind};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use std::sync::atomic::AtomicBool;
const OBJECT_BYTES: usize = 66;
const SEALED_BYTES: usize = 114;
struct Cursor<'b> {
    bytes: &'b [u8],
    at: usize,
}
impl<'b> Cursor<'b> {
    fn new(bytes: &'b [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    fn take(&mut self, n: usize) -> Result<&'b [u8]> {
        let end = self.at.checked_add(n).ok_or_else(crate::overflow)?;
        let out = self.bytes.get(self.at..end).ok_or_else(crate::invalid)?;
        self.at = end;
        Ok(out)
    }
    fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| crate::invalid())
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.fixed()?))
    }
    fn u32(&mut self) -> Result<usize> {
        usize::try_from(u32::from_le_bytes(self.fixed()?)).map_err(|_| crate::overflow())
    }
    fn pair(&mut self) -> Result<FilePair> {
        let p = FilePair {
            writer: self.fixed()?,
            object: self.u64()?,
        };
        p.validate()?;
        Ok(p)
    }
    fn done(&self) -> bool {
        self.at == self.bytes.len()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectDescriptor {
    pair: FilePair,
    kind: u16,
    length: u64,
    digest: [u8; 32],
}
impl ObjectDescriptor {
    fn parse(b: &[u8]) -> Result<Self> {
        if b.len() != OBJECT_BYTES {
            return Err(crate::invalid());
        }
        let mut c = Cursor::new(b);
        let pair = c.pair()?;
        let kind = u16::from_le_bytes(c.fixed()?);
        let length = c.u64()?;
        let digest = c.fixed()?;
        if !matches!(kind, 2..=5) || length < 64 {
            return Err(crate::invalid());
        }
        Ok(Self {
            pair,
            kind,
            length,
            digest,
        })
    }
    pub const fn pair(self) -> FilePair {
        self.pair
    }
    pub const fn kind(self) -> u16 {
        self.kind
    }
    pub const fn length(self) -> u64 {
        self.length
    }
    pub const fn digest(self) -> [u8; 32] {
        self.digest
    }
    pub(crate) fn format(self) -> (FileKind, DigestPurpose) {
        match self.kind {
            2 => (FileKind::Segment, DigestPurpose::Segment),
            3 => (FileKind::Chunk, DigestPurpose::Chunk),
            4 => (FileKind::Outcome, DigestPurpose::OutcomeObject),
            _ => (FileKind::Wal, DigestPurpose::WalObject),
        }
    }
    fn key(self) -> (u16, [u8; 16], u64) {
        (self.kind, self.pair.writer, self.pair.object)
    }
}
/// Checked structural sealed descriptor with its separate recorded commit coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealedDescriptor {
    pub object: ObjectDescriptor,
    pub first_commit: u64,
    pub last_commit: u64,
    pub predecessor: [u8; 32],
}
impl SealedDescriptor {
    fn parse(raw: &[u8]) -> Result<Self> {
        if raw.len() != SEALED_BYTES {
            return Err(crate::invalid());
        }
        let object = ObjectDescriptor::parse(&raw[..OBJECT_BYTES])?;
        let mut c = Cursor::new(&raw[OBJECT_BYTES..]);
        Ok(Self {
            object,
            first_commit: c.u64()?,
            last_commit: c.u64()?,
            predecessor: c.fixed()?,
        })
    }
}
pub struct ManifestView<'b> {
    pub(crate) descriptor: CurrentDescriptor,
    parent_digest: [u8; 32],
    commit: u64,
    catalog: u64,
    policy: u64,
    outcome: Option<FilePair>,
    objects: &'b [u8],
    sealed: &'b [u8],
    active: FilePair,
    active_previous: [u8; 32],
}
impl ManifestView<'_> {
    pub const fn active(&self) -> FilePair {
        self.active
    }
    pub const fn outcome(&self) -> Option<FilePair> {
        self.outcome
    }
    pub const fn checkpoint_position(&self) -> u64 {
        self.commit
    }
    pub const fn catalog_epoch(&self) -> u64 {
        self.catalog
    }
    pub const fn policy_epoch(&self) -> u64 {
        self.policy
    }
    pub fn objects(&self) -> impl Iterator<Item = ObjectDescriptor> + '_ {
        self.objects
            .chunks_exact(OBJECT_BYTES)
            .map(|p| ObjectDescriptor::parse(p).expect("verified inventory"))
    }
    pub const fn parent_digest(&self) -> [u8; 32] {
        self.parent_digest
    }
    pub const fn active_previous(&self) -> [u8; 32] {
        self.active_previous
    }
    pub fn sealed(&self) -> impl Iterator<Item = SealedDescriptor> + '_ {
        self.sealed
            .chunks_exact(SEALED_BYTES)
            .map(|p| SealedDescriptor::parse(p).expect("verified inventory"))
    }
    pub fn object_count(&self) -> usize {
        self.objects.len() / OBJECT_BYTES
    }
    pub fn clean_genesis_shape(&self) -> bool {
        self.descriptor.generation == 0
            && self.parent_digest == [0; 32]
            && self.commit == 0
            && self.catalog == 0
            && self.outcome.is_none()
            && self.objects.is_empty()
            && self.sealed.is_empty()
            && self.active_previous == [0; 32]
    }
}
/// Full exact mode3 F1 envelope and manifest payload shape. No inference of
/// logical genesis or checkpoint coverage merely from readable bytes.
pub fn verify_manifest<'b>(
    descriptor: CurrentDescriptor,
    b: &'b [u8],
    g: &mut RequestGrant<'_>,
) -> Result<ManifestView<'b>> {
    let cancel = AtomicBool::new(false);
    let header = samueldb_encoding::verify_f1_header(
        FileKind::Manifest,
        b.get(..64).ok_or_else(crate::invalid)?,
        g,
        &cancel,
    )?;
    if header.writer != descriptor.manifest.writer || header.object != descriptor.manifest.object {
        return Err(crate::refused());
    }
    let frame = samueldb_encoding::verify_f1_frame(
        FileKind::Manifest,
        0,
        b.get(64..).ok_or_else(crate::invalid)?,
        g,
        &cancel,
    )?;
    if crate::checksum::digest(DigestPurpose::Manifest, frame.payload(), g)? != descriptor.digest {
        return Err(crate::refused());
    }
    let mut c = Cursor::new(frame.payload());
    g.consume_work(u64::try_from(frame.payload().len()).map_err(|_| crate::overflow())?)?;
    let store: [u8; 16] = c.fixed()?;
    let generation = c.u64()?;
    let parent_digest = c.fixed()?;
    if store != descriptor.store
        || store == [0; 16]
        || generation != descriptor.generation
        || (generation == 0) != (parent_digest == [0; 32])
    {
        return Err(crate::refused());
    }
    let commit = c.u64()?;
    let catalog = c.u64()?;
    let policy = c.u64()?;
    let outcome = match c.fixed::<1>()?[0] {
        0 => None,
        1 => Some(c.pair()?),
        _ => return Err(crate::invalid()),
    };
    let count = c.u32()?;
    let objects = c.take(
        count
            .checked_mul(OBJECT_BYTES)
            .ok_or_else(crate::overflow)?,
    )?;
    let count = c.u32()?;
    let sealed = c.take(
        count
            .checked_mul(SEALED_BYTES)
            .ok_or_else(crate::overflow)?,
    )?;
    let active = c.pair()?;
    if c.u64()? != 0 {
        return Err(crate::invalid());
    }
    let active_previous = c.fixed()?;
    if !c.done() {
        return Err(crate::invalid());
    }
    let mut previous = None;
    let mut outcome_found = false;
    let mut sealed_objects = 0_usize;
    for (i, raw) in objects.chunks_exact(OBJECT_BYTES).enumerate() {
        g.consume_work(1)?;
        let obj = ObjectDescriptor::parse(raw)?;
        if previous.is_some_and(|p| p >= obj.key()) || active == obj.pair {
            return Err(crate::invalid());
        }
        previous = Some(obj.key());
        for prev in objects[..i * OBJECT_BYTES].chunks_exact(OBJECT_BYTES) {
            g.consume_work(1)?;
            if ObjectDescriptor::parse(prev)?.pair == obj.pair {
                return Err(crate::invalid());
            }
        }
        if obj.kind == 4 && outcome == Some(obj.pair) {
            outcome_found = true
        }
        if obj.kind == 5 {
            sealed_objects = sealed_objects.checked_add(1).ok_or_else(crate::overflow)?
        }
    }
    if outcome.is_some() && !outcome_found {
        return Err(crate::refused());
    }
    let mut previous_digest = None;
    let mut sealed_count = 0_usize;
    for (i, raw) in sealed.chunks_exact(SEALED_BYTES).enumerate() {
        g.consume_work(1)?;
        let obj = ObjectDescriptor::parse(&raw[..OBJECT_BYTES])?;
        if obj.kind != 5 {
            return Err(crate::invalid());
        }
        let mut tail = Cursor::new(&raw[OBJECT_BYTES..]);
        let first = tail.u64()?;
        let last = tail.u64()?;
        let predecessor: [u8; 32] = tail.fixed()?;
        if (first == 0) != (last == 0)
            || first > last
            || previous_digest.is_some_and(|d| d != predecessor)
        {
            return Err(crate::invalid());
        }
        previous_digest = Some(obj.digest);
        let mut matched = false;
        for candidate in objects.chunks_exact(OBJECT_BYTES) {
            g.consume_work(1)?;
            if ObjectDescriptor::parse(candidate)? == obj {
                matched = true;
                break;
            }
        }
        if !matched {
            return Err(crate::refused());
        }
        for earlier in sealed[..i * SEALED_BYTES].chunks_exact(SEALED_BYTES) {
            g.consume_work(1)?;
            if ObjectDescriptor::parse(&earlier[..OBJECT_BYTES])?.pair == obj.pair {
                return Err(crate::invalid());
            }
        }
        sealed_count = sealed_count.checked_add(1).ok_or_else(crate::overflow)?;
    }
    if sealed_count != sealed_objects || previous_digest.is_some_and(|d| d != active_previous) {
        return Err(crate::refused());
    }
    let view = ManifestView {
        descriptor,
        parent_digest,
        commit,
        catalog,
        policy,
        outcome,
        objects,
        sealed,
        active,
        active_previous,
    };
    if view.outcome.is_none() && !view.clean_genesis_shape() {
        return Err(crate::refused());
    }
    Ok(view)
}
#[cfg(test)]
#[test]
fn position_zero_non_genesis_without_outcome_is_not_clean_genesis() {
    use samueldb_encoding::{encode_f1_frame, encode_f1_header, F1Header};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 10000)
        .with(Dimension::RetainedBytes, 10000)
        .with(Dimension::OutputBytes, 10000)
        .with(Dimension::InputBytes, 10000)
        .with(Dimension::WorkUnits, 50000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let c = AtomicBool::new(false);
    let pair = FilePair {
        writer: [2; 16],
        object: 2,
    };
    let mut payload = [0_u8; 153];
    payload[..16].copy_from_slice(&[1; 16]);
    payload[16..24].copy_from_slice(&1_u64.to_le_bytes());
    payload[24..56].fill(4);
    payload[89..105].fill(3);
    payload[105..113].copy_from_slice(&1_u64.to_le_bytes());
    let descriptor = CurrentDescriptor {
        store: [1; 16],
        generation: 1,
        manifest: pair,
        digest: crate::checksum::digest(DigestPurpose::Manifest, &payload, &mut g).unwrap(),
    };
    let h = encode_f1_header(
        F1Header {
            kind: FileKind::Manifest,
            writer: pair.writer,
            object: pair.object,
        },
        &mut g,
        &c,
    )
    .unwrap();
    let f = encode_f1_frame(FileKind::Manifest, 1, 0, &payload, &mut g, &c).unwrap();
    let mut all = h.to_vec();
    all.extend_from_slice(f.as_slice());
    assert!(verify_manifest(descriptor, &all, &mut g).is_err());
    f.release_checked().unwrap();
    g.release_checked().unwrap();
}
#[cfg(test)]
#[test]
fn exact_original_immutable_segment_digest_and_extent() {
    use samueldb_encoding::{encode_f1_frame, encode_f1_header, F1Header};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 10000)
        .with(Dimension::RetainedBytes, 10000)
        .with(Dimension::OutputBytes, 10000)
        .with(Dimension::InputBytes, 10000)
        .with(Dimension::WorkUnits, 50000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let c = AtomicBool::new(false);
    let pair = FilePair {
        writer: [2; 16],
        object: 8,
    };
    let h = encode_f1_header(
        F1Header {
            kind: FileKind::Segment,
            writer: pair.writer,
            object: pair.object,
        },
        &mut g,
        &c,
    )
    .unwrap();
    let f = encode_f1_frame(
        FileKind::Segment,
        2,
        0,
        b"opaque physical fixture only",
        &mut g,
        &c,
    )
    .unwrap();
    let mut all = h.to_vec();
    all.extend_from_slice(f.as_slice());
    let length = u64::try_from(all.len()).unwrap();
    let desc = ObjectDescriptor {
        pair,
        kind: 2,
        length,
        digest: crate::checksum::digest(DigestPurpose::Segment, &all, &mut g).unwrap(),
    };
    assert_eq!(
        crate::verify_immutable(desc, &all, &mut g).unwrap(),
        crate::PhysicalScan::Complete {
            bytes: length,
            frames: 1
        }
    );
    assert!(crate::verify_immutable(desc, &all[..all.len() - 1], &mut g).is_err());
    all[70] ^= 1;
    assert!(crate::verify_immutable(desc, &all, &mut g).is_err());
    f.release_checked().unwrap();
    g.release_checked().unwrap();
}
