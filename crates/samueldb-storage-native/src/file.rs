//! Mode3 bootstrap bytes and one exact fresh private WAL fixture identity.
use crate::{FilePair, PhysicalName};
use samueldb_encoding::{F1Header, FileKind};
use samueldb_error::Result;
use samueldb_platform::{ActiveWal, Fence, Name, OperationReceipt, Slot};
use samueldb_resource::{Dimension, RequestGrant};
use samueldb_storage_api::MediaTuple;
use std::{cell::Cell, sync::atomic::AtomicBool};
fn le<const N: usize>(b: &[u8], at: usize) -> Result<[u8; N]> {
    b.get(at..at.checked_add(N).ok_or_else(crate::overflow)?)
        .ok_or_else(crate::invalid)?
        .try_into()
        .map_err(|_| crate::invalid())
}
fn output(n: u64, g: &RequestGrant<'_>) -> Result<()> {
    if g.held().get(Dimension::OutputBytes) < n {
        return Err(crate::overflow());
    }
    Ok(())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoreMeta {
    pub store: [u8; 16],
    pub provider16: [u8; 16],
}
impl StoreMeta {
    fn check(self) -> Result<()> {
        if self.store == [0; 16] || self.provider16 == [0; 16] {
            return Err(crate::invalid());
        }
        Ok(())
    }
    pub fn encode(self, g: &mut RequestGrant<'_>) -> Result<[u8; 68]> {
        self.check()?;
        output(68, g)?;
        g.consume_work(68)?;
        let mut b = [0; 68];
        b[..8].copy_from_slice(b"SDBMETA1");
        b[8..10].copy_from_slice(&1_u16.to_le_bytes());
        b[16..32].copy_from_slice(&self.store);
        b[32..48].copy_from_slice(&self.provider16);
        b[48..56].copy_from_slice(&7_u64.to_le_bytes());
        b[56] = 3;
        let crc = samueldb_encoding::crc32c(&b[..64], g, &AtomicBool::new(false))?;
        b[64..].copy_from_slice(&crc.to_le_bytes());
        Ok(b)
    }
    pub fn verify(expected: Self, b: &[u8], g: &mut RequestGrant<'_>) -> Result<Self> {
        expected.check()?;
        if b.len() != 68 {
            return Err(crate::invalid());
        }
        g.check_input_bytes(68)?;
        g.consume_work(68)?;
        if &b[..8] != b"SDBMETA1"
            || b[8..10] != 1_u16.to_le_bytes()
            || b[10..16] != [0; 6]
            || b[48..56] != 7_u64.to_le_bytes()
            || b[56] != 3
            || b[57..64] != [0; 7]
        {
            return Err(crate::invalid());
        }
        crate::checksum::verify_crc(b, 64, g)?;
        if b[16..32] != expected.store || b[32..48] != expected.provider16 {
            return Err(crate::refused());
        }
        Ok(expected)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentDescriptor {
    pub store: [u8; 16],
    pub generation: u64,
    pub manifest: FilePair,
    pub digest: [u8; 32],
}
impl CurrentDescriptor {
    pub fn slot(self) -> Slot {
        if self.generation.is_multiple_of(2) {
            Slot::A
        } else {
            Slot::B
        }
    }
    pub fn encode(self, g: &mut RequestGrant<'_>) -> Result<[u8; 100]> {
        self.manifest.validate()?;
        if self.store == [0; 16] {
            return Err(crate::invalid());
        }
        output(100, g)?;
        g.consume_work(100)?;
        let mut b = [0; 100];
        b[..8].copy_from_slice(b"SDBCUR01");
        b[8..10].copy_from_slice(&1_u16.to_le_bytes());
        b[12] = (self.generation % 2) as u8;
        b[16..32].copy_from_slice(&self.store);
        b[32..40].copy_from_slice(&self.generation.to_le_bytes());
        b[40..56].copy_from_slice(&self.manifest.writer);
        b[56..64].copy_from_slice(&self.manifest.object.to_le_bytes());
        b[64..96].copy_from_slice(&self.digest);
        let crc = samueldb_encoding::crc32c(&b[..96], g, &AtomicBool::new(false))?;
        b[96..].copy_from_slice(&crc.to_le_bytes());
        Ok(b)
    }
    pub fn verify(store: [u8; 16], slot: Slot, b: &[u8], g: &mut RequestGrant<'_>) -> Result<Self> {
        if b.len() != 100 {
            return Err(crate::invalid());
        }
        g.check_input_bytes(100)?;
        g.consume_work(100)?;
        if &b[..8] != b"SDBCUR01"
            || b[8..10] != 1_u16.to_le_bytes()
            || b[10..12] != [0; 2]
            || b[12] != if slot == Slot::A { 0 } else { 1 }
            || b[13..16] != [0; 3]
            || b[16..32] != store
            || store == [0; 16]
        {
            return Err(crate::invalid());
        }
        crate::checksum::verify_crc(b, 96, g)?;
        let result = Self {
            store,
            generation: u64::from_le_bytes(le(b, 32)?),
            manifest: FilePair {
                writer: le(b, 40)?,
                object: u64::from_le_bytes(le(b, 56)?),
            },
            digest: le(b, 64)?,
        };
        result.manifest.validate()?;
        if result.slot() != slot {
            return Err(crate::invalid());
        }
        Ok(result)
    }
}
/// Private original fixture's one active WAL; no generic root/physical ID mint.
pub struct NativeObject<'n> {
    pub(crate) id: [u8; 16],
    pub(crate) wal: ActiveWal<'n>,
    pub(crate) pair: FilePair,
}
impl NativeObject<'_> {
    pub const fn physical_id(&self) -> [u8; 16] {
        self.id
    }
    pub const fn pair(&self) -> FilePair {
        self.pair
    }
}
/// Exact retired physical WAL bytes, permanently without append authority.
/// Not a semantic End, transaction terminal, or successor admission.
pub struct RetiredNativeWal<'a> {
    member: samueldb_platform::RetiredWal<'a>,
    pair: FilePair,
    media: MediaTuple,
    digest: [u8; 32],
    #[cfg(feature = "d1c-process-crash-verify")]
    frames: u64,
    #[cfg(feature = "d1c-process-crash-verify")]
    last_kind: Option<u16>,
}
impl<'a> RetiredNativeWal<'a> {
    pub fn bytes(&self) -> &[u8] {
        self.member.bytes()
    }
    pub const fn pair(&self) -> FilePair {
        self.pair
    }
    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn release_checked(self) -> Result<()> {
        self.member.release_checked()
    }
}
/// Completed checked disposal of one concrete local append owner and retained
/// read member. Not a semantic terminal, durable receipt, exclusion or permit.
/// No conversion to an ordinary fence, original object or new writer.
/// ```compile_fail
/// fn forge() -> samueldb_storage_native::NativeSourceDrained {
///     samueldb_storage_native::NativeSourceDrained { media: todo!(), pair: todo!(), length: 0, digest: [0;32], authority_generation: None }
/// }
/// ```
pub struct NativeSourceDrained {
    #[cfg(feature = "d1c-process-crash-verify")]
    pub(crate) prior_wal: samueldb_platform::WalWitness,
    #[cfg(feature = "d1c-process-crash-verify")]
    pub(crate) prior_meta: StoreMeta,
    #[cfg(feature = "d1c-process-crash-verify")]
    pub(crate) prior_descriptor: CurrentDescriptor,
    #[cfg(feature = "d1c-process-crash-verify")]
    prior_append: Option<crate::io::NativePriorAppendProvenance>,
    media: MediaTuple,
    pair: FilePair,
    length: u64,
    digest: [u8; 32],
    authority_generation: Option<u64>,
}
impl NativeSourceDrained {
    #[cfg(feature = "d1c-process-crash-verify")]
    pub fn prior_append(&self) -> Option<&crate::io::NativePriorAppendProvenance> {
        self.prior_append.as_ref()
    }
    pub const fn media(&self) -> MediaTuple {
        self.media
    }
    pub const fn pair(&self) -> FilePair {
        self.pair
    }
    pub const fn length(&self) -> u64 {
        self.length
    }
    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub const fn authority_generation(&self) -> Option<u64> {
        self.authority_generation
    }
}
/// Retained exact original genesis file receipts from successful private
/// namespace publication. No logical visibility or start-ready token.
struct GenesisAnchor {
    descriptor: CurrentDescriptor,
    pair: FilePair,
    object: [u8; 16],
    manifest: OperationReceipt<'static>,
    current: OperationReceipt<'static>,
}
pub struct NativeFence<'r, 'p, 'a> {
    platform: Option<Fence<'r, 'p>>,
    pub(crate) media: MediaTuple,
    pub(crate) meta: StoreMeta,
    // This receipt anchors the original immutable Store.meta file.
    bootstrap: OperationReceipt<'static>,
    genesis: Option<GenesisAnchor>,
    pub(crate) active: Option<[u8; 16]>,
    retired: bool,
    pub(crate) pending: Option<crate::io::Pending<'a>>,
    pub(crate) last_successful: Option<crate::io::Origin<'a>>,
    pub(crate) last_possible: Option<crate::io::Origin<'a>>,
    // Inert digest from the successful original complete written-prefix check.
    pub(crate) confirmed_prefix_digest: Cell<Option<[u8; 32]>>,
    pub(crate) last_sequence: u64,
    pub(crate) bound: bool,
}
impl<'r, 'p, 'a> NativeFence<'r, 'p, 'a> {
    pub(crate) fn platform(&self) -> Result<&Fence<'r, 'p>> {
        self.platform.as_ref().ok_or_else(crate::indeterminate)
    }
    pub(crate) fn platform_mut(&mut self) -> Result<&mut Fence<'r, 'p>> {
        self.platform.as_mut().ok_or_else(crate::indeterminate)
    }
    pub(crate) fn poison_platform(&mut self) {
        if let Some(platform) = self.platform.as_mut() {
            platform.fence_unresolved();
        }
    }
    /// The owner separately maps the 16-octet bootstrap provider ID to the
    /// independent full 32-octet Core provider fingerprint in media. No truncated
    /// or derived provider identity equality is inferred. This creates fresh
    /// fixture bytes only, not Ready or qualified durable admission.
    pub fn fresh(
        mut platform: Fence<'r, 'p>,
        media: MediaTuple,
        meta: StoreMeta,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !media.valid()
            || meta.store != media.store
            || !platform.scope_matches(meta.provider16, media.generation)
            || platform.generation() != media.fence
        {
            return Err(crate::refused());
        }
        let bytes = meta.encode(g)?;
        StoreMeta::verify(meta, &bytes, g)?;
        let bootstrap = platform.create_immutable(Name::store_meta(), &bytes, g)?;
        platform.observe(&bootstrap, g)?;
        Ok(Self {
            platform: Some(platform),
            media,
            meta,
            bootstrap,
            genesis: None,
            active: None,
            retired: false,
            pending: None,
            last_successful: None,
            last_possible: None,
            confirmed_prefix_digest: Cell::new(None),
            last_sequence: 0,
            bound: false,
        })
    }
    pub fn create_active_wal<'n>(
        &mut self,
        physical_id: [u8; 16],
        pair: FilePair,
        name: &'n PhysicalName,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeObject<'n>> {
        if self.retired
            || self.active.is_some()
            || physical_id == [0; 16]
            || name.text() != PhysicalName::wal(pair)?.text()
        {
            return Err(crate::refused());
        }
        let header = F1Header {
            kind: FileKind::Wal,
            writer: pair.writer,
            object: pair.object,
        };
        let bytes = samueldb_encoding::encode_f1_header(header, g, &AtomicBool::new(false))?;
        if samueldb_encoding::verify_f1_header(FileKind::Wal, &bytes, g, &AtomicBool::new(false))?
            != header
        {
            return Err(crate::invalid());
        }
        let wal = self
            .platform_mut()?
            .create_active_wal(name.name()?, &bytes, g)?;
        self.active = Some(physical_id);
        Ok(NativeObject {
            id: physical_id,
            wal,
            pair,
        })
    }
    /// Independent exact readback after original append/barrier reconciliation.
    /// Does not replace synchronization or establish transaction truth.
    pub fn read_wal(
        &mut self,
        object: &NativeObject<'_>,
        offset: u64,
        length: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<samueldb_platform::ReadOutcome<'a>> {
        if self.pending.is_some()
            || self.active != Some(object.id)
            || !self.platform()?.owns_wal(&object.wal)
        {
            return Err(crate::refused());
        }
        self.platform_mut()?
            .read_range(object.wal.target(), offset, length, g)
    }
    /// Quiesce the whole local append cell by consuming its exact sole handle.
    /// Refusals do not reopen, reissue or permit a new active object on this cell.
    /// A complete physical prefix can be retired without semantic End authority;
    /// publication and logical closure remain separate and held.
    pub fn retire_active_wal(
        &mut self,
        object: NativeObject<'_>,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<RetiredNativeWal<'a>> {
        if self.retired || self.active != Some(object.id) || !self.platform()?.owns_wal(&object.wal)
        {
            return Err(crate::refused());
        }
        // Once the exact owner handle is accepted, close the admission cell
        // before fallible verification. The retained active ID is internal
        // only during this exclusive borrow for the final anchor observation.
        self.retired = true;
        let result = (|| {
            if self.pending.is_some() {
                return Err(crate::indeterminate());
            }
            let length = u64::try_from(exact.len()).map_err(|_| crate::overflow())?;
            let digest =
                crate::checksum::digest(samueldb_encoding::DigestPurpose::WalObject, exact, g)?;
            if self.last_sequence == 0 {
                // Only the exact never-submitted fixed header is eligible for
                // structural retirement. Caller bytes cannot invent appends.
                if length != 64 || self.last_possible.is_some() || self.last_successful.is_some() {
                    return Err(crate::refused());
                }
            } else {
                // A later retirement call must not bless a new valid same-size
                // byte stream substituted after the actual original barrier.
                if !self.last_successful.is_some_and(|origin| {
                    origin.matches_retirement(self.media, &object, self.last_sequence, length)
                }) || !self.last_possible.is_some_and(|origin| {
                    origin.matches_retirement(self.media, &object, self.last_sequence, length)
                }) || self.confirmed_prefix_digest.get() != Some(digest)
                {
                    return Err(crate::indeterminate());
                }
                self.check_genesis_anchor(&object, g)?;
            }
            let (scan, _last_kind) =
                crate::recovery::scan_physical_details(FileKind::Wal, exact, g)?;
            let crate::PhysicalScan::Complete {
                frames: _frames, ..
            } = scan
            else {
                return Err(crate::indeterminate());
            };
            let header = samueldb_encoding::verify_f1_header(
                FileKind::Wal,
                exact.get(..64).ok_or_else(crate::invalid)?,
                g,
                &AtomicBool::new(false),
            )?;
            if header.writer != object.pair.writer || header.object != object.pair.object {
                return Err(crate::refused());
            }
            let member = self.platform_mut()?.retire_wal(object.wal, exact, g)?;
            Ok(RetiredNativeWal {
                member,
                pair: object.pair,
                media: self.media,
                digest,
                #[cfg(feature = "d1c-process-crash-verify")]
                frames: _frames,
                #[cfg(feature = "d1c-process-crash-verify")]
                last_kind: _last_kind,
            })
        })();
        self.active = None;
        self.last_successful = None;
        self.confirmed_prefix_digest.set(None);
        if result.is_err() {
            // Failure consumed the actual original capability. A subsequent
            // attempt cannot promote uncertain bytes to positive observation.
            self.poison_platform();
        }
        result
    }
    /// Consume the original private staging cell and its sole object. Checks
    /// the original physical prefix and disposes all retained read custody,
    /// then explicitly settles the physical lock. No semantic terminal or
    /// ordinary reopen permission is returned.
    pub fn drain_private_staging_fixture(
        self,
        object: NativeObject<'_>,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeSourceDrained> {
        self.drain_exact(object, exact, None, |_, _| Ok(()), g)
    }

    pub(crate) fn drain_exact(
        mut self,
        object: NativeObject<'_>,
        exact: &[u8],
        authority_generation: Option<u64>,
        recheck_authority: impl FnOnce(&Self, &mut RequestGrant<'a>) -> Result<()>,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeSourceDrained> {
        // The original object is consumed even on a refusal; retain no
        // usable cell or guessed proof. Header-only retirement requires
        // actual original clean genesis just like a submitted prefix.
        if let Err(e) = self.check_genesis_anchor(&object, g) {
            self.poison_platform();
            return Err(e);
        }
        #[cfg(feature = "d1c-process-crash-verify")]
        let prior_wal = object.wal.witness();
        #[cfg(feature = "d1c-process-crash-verify")]
        let prior_descriptor = self
            .genesis
            .as_ref()
            .ok_or_else(crate::indeterminate)?
            .descriptor;
        // Capture the exact actual old successful and possible origin before
        // retirement clears live writer/barrier state. Never infer it from
        // supplied bytes or the recovered terminal's ordinal.
        #[cfg(feature = "d1c-process-crash-verify")]
        let prior_origin = if self.last_sequence == 0 {
            None
        } else {
            match (
                self.last_successful,
                self.last_possible,
                self.confirmed_prefix_digest.get(),
            ) {
                (Some(success), Some(possible), Some(digest))
                    if success.same_retirement_origin(possible) =>
                {
                    Some((success, digest))
                }
                _ => {
                    self.poison_platform();
                    return Err(crate::indeterminate());
                }
            }
        };
        let retired = match self.retire_active_wal(object, exact, g) {
            Ok(retired) => retired,
            Err(e) => {
                self.poison_platform();
                return Err(e);
            }
        };
        let length = u64::try_from(retired.bytes().len()).map_err(|_| crate::overflow());
        let pair = retired.pair();
        let digest = retired.digest();
        #[cfg(feature = "d1c-process-crash-verify")]
        let prior_append = prior_origin
            .map(|(origin, confirmed)| {
                if confirmed != digest {
                    return Err(crate::indeterminate());
                }
                let provenance =
                    origin.retirement_provenance(digest, retired.frames, retired.last_kind)?;
                if !provenance.matches_wal(prior_wal) {
                    return Err(crate::indeterminate());
                }
                Ok(provenance)
            })
            .transpose();
        let checked = self
            .recheck_retired_wal(&retired, g)
            .and_then(|()| recheck_authority(&self, g))
            .and(length);
        let released = retired.release_checked();
        let length = match checked.and_then(|length| released.map(|()| length)) {
            Ok(length) => length,
            Err(e) => {
                self.poison_platform();
                return Err(e);
            }
        };
        #[cfg(feature = "d1c-process-crash-verify")]
        let prior_append = match prior_append {
            Ok(provenance) => provenance,
            Err(e) => {
                self.poison_platform();
                return Err(e);
            }
        };
        if self.pending.is_some() || self.active.is_some() || !self.retired {
            self.poison_platform();
            return Err(crate::indeterminate());
        }
        // Native Drop remains unchanged for all still-owned fences; take
        // only after the exact live object and read member both drained.
        let platform = self.platform.take().ok_or_else(crate::indeterminate)?;
        let witness = platform.root_witness();
        platform.release_read_checked(witness, g)?;
        Ok(NativeSourceDrained {
            #[cfg(feature = "d1c-process-crash-verify")]
            prior_wal,
            #[cfg(feature = "d1c-process-crash-verify")]
            prior_meta: self.meta,
            #[cfg(feature = "d1c-process-crash-verify")]
            prior_descriptor,
            #[cfg(feature = "d1c-process-crash-verify")]
            prior_append,

            media: self.media,
            pair,
            length,
            digest,
            authority_generation,
        })
    }
    pub fn recheck_retired_wal(
        &self,
        retired: &RetiredNativeWal<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.retired || retired.media != self.media {
            return Err(crate::refused());
        }
        retired.member.recheck(self.platform()?, g)
    }
    pub fn media(&self) -> MediaTuple {
        self.media
    }
    /// Physical synthetic genesis publication: exact verified empty manifest;
    /// no authority to open/recover an existing root or publish logical Ready.
    pub fn publish_clean_genesis(
        &mut self,
        active: &NativeObject<'_>,
        manifest_bytes: &[u8],
        descriptor: CurrentDescriptor,
        stage: Name<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<OperationReceipt<'static>> {
        if self.bound
            || self.genesis.is_some()
            || self.active != Some(active.id)
            || !self.platform()?.owns_wal(&active.wal)
            || self.pending.is_some()
            || stage.parent() != samueldb_platform::Parent::Root
            || descriptor.store != self.meta.store
            || descriptor.generation != 0
            || self.platform()?.wal_extent(&active.wal)? != 64
        {
            return Err(crate::refused());
        }
        let expected = samueldb_encoding::encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: active.pair.writer,
                object: active.pair.object,
            },
            g,
            &AtomicBool::new(false),
        )?;
        self.platform()?
            .check_wal_prefix(&active.wal, &expected, g)?;
        let manifest = crate::verify_manifest(descriptor, manifest_bytes, g)?;
        if !manifest.clean_genesis_shape() || manifest.active() != active.pair {
            return Err(crate::refused());
        }
        let name = Name::immutable(samueldb_platform::Parent::Manifests, "man-0")?;
        // Exact canonical generation-zero name, not a new namespace.
        if "man-0" != PhysicalName::manifest(0).text() {
            return Err(crate::invalid());
        }
        self.platform()?.recheck_absent_slot(Slot::A, g)?;
        self.platform()?.recheck_absent_slot(Slot::B, g)?;
        let installed = self
            .platform_mut()?
            .create_immutable(name, manifest_bytes, g)?;
        self.platform()?.observe(&installed, g)?;
        let bytes = descriptor.encode(g)?;
        CurrentDescriptor::verify(self.meta.store, Slot::A, &bytes, g)?;
        let pending = self
            .platform_mut()?
            .prepare_replace(stage, Slot::A, &bytes, g)?;
        let current = self.platform_mut()?.execute_replace(pending, g)?;
        let retained = match self.platform()?.retain_receipt(&current, g) {
            Ok(receipt) => receipt,
            Err(_) => {
                self.poison_platform();
                return Err(crate::indeterminate());
            }
        };
        self.genesis = Some(GenesisAnchor {
            descriptor,
            pair: active.pair,
            object: active.id,
            manifest: installed,
            current: retained,
        });
        if self.check_genesis_anchor(active, g).is_err() {
            self.genesis = None;
            self.poison_platform();
            return Err(crate::indeterminate());
        }
        Ok(current)
    }

    pub(crate) fn has_genesis_anchor(&self) -> bool {
        self.genesis.is_some()
    }

    /// Re-establish original immutable genesis physical coordinates/bytes
    /// under this exact live fixture fence. Later append does not change
    /// those immutable anchors. Never claim current F/E/H or logical state.
    pub(crate) fn check_genesis_anchor(
        &self,
        active: &NativeObject<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let anchor = self.genesis.as_ref().ok_or_else(crate::refused)?;
        if anchor.pair != active.pair
            || anchor.object != active.id
            || self.active != Some(active.id)
            || !self.platform()?.owns_wal(&active.wal)
        {
            return Err(crate::refused());
        }
        let meta = self.platform()?.read_receipt(&self.bootstrap, g)?;
        let meta_check = StoreMeta::verify(self.meta, meta.as_slice(), g);
        meta.into_charged().release_checked()?;
        meta_check?;
        let current = self.platform()?.read_receipt(&anchor.current, g)?;
        let current_check =
            CurrentDescriptor::verify(self.meta.store, Slot::A, current.as_slice(), g);
        current.into_charged().release_checked()?;
        if current_check? != anchor.descriptor {
            return Err(crate::refused());
        }
        self.platform()?.recheck_absent_slot(Slot::B, g)?;
        let manifest = self.platform()?.read_receipt(&anchor.manifest, g)?;
        let check = (|| {
            let view = crate::verify_manifest(anchor.descriptor, manifest.as_slice(), g)?;
            if !view.clean_genesis_shape() || view.active() != anchor.pair {
                return Err(crate::refused());
            }
            Ok(())
        })();
        manifest.into_charged().release_checked()?;
        check?;
        let expected = samueldb_encoding::encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: anchor.pair.writer,
                object: anchor.pair.object,
            },
            g,
            &AtomicBool::new(false),
        )?;
        self.platform()?
            .check_wal_initial_header(&active.wal, &expected, g)?;
        Ok(())
    }
}
impl Drop for NativeFence<'_, '_, '_> {
    fn drop(&mut self) {
        if self.pending.is_some() {
            self.poison_platform()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_platform::{FixtureRoot, FixtureScope, Parent, ReadOutcome};
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct Temp(PathBuf);
    impl Temp {
        fn unique() -> Self {
            let mut p = std::env::temp_dir();
            p.push(format!(
                "sdb-native224-{}-{}",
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
    fn limits() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 50000)
            .with(Dimension::RetainedBytes, 50000)
            .with(Dimension::InputBytes, 20000)
            .with(Dimension::OutputBytes, 20000)
            .with(Dimension::WorkUnits, 1000000)
    }
    fn meta() -> StoreMeta {
        StoreMeta {
            store: [1; 16],
            provider16: [2; 16],
        }
    }
    fn media() -> MediaTuple {
        MediaTuple {
            store: [1; 16],
            incarnation: 1,
            provider: [4; 32],
            generation: 1,
            fence: 1,
            namespace: 1,
        }
    }
    fn make_payload(active: FilePair) -> [u8; 153] {
        let mut p = [0_u8; 153];
        p[..16].copy_from_slice(&meta().store);
        // 80-byte fixed prefix, absent outcome, zero object/sealed counts,
        // active writer+object+first ordinal+predecessor digest.
        p[89..105].copy_from_slice(&active.writer);
        p[105..113].copy_from_slice(&active.object.to_le_bytes());
        p
    }
    fn make_manifest(g: &mut RequestGrant<'_>, active: FilePair) -> (CurrentDescriptor, Vec<u8>) {
        let payload = make_payload(active);
        let pair = FilePair {
            writer: [6; 16],
            object: 2,
        };
        let descriptor = CurrentDescriptor {
            store: meta().store,
            generation: 0,
            manifest: pair,
            digest: crate::checksum::digest(
                samueldb_encoding::DigestPurpose::Manifest,
                &payload,
                g,
            )
            .unwrap(),
        };
        let h = samueldb_encoding::encode_f1_header(
            F1Header {
                kind: FileKind::Manifest,
                writer: pair.writer,
                object: pair.object,
            },
            g,
            &AtomicBool::new(false),
        )
        .unwrap();
        let f = samueldb_encoding::encode_f1_frame(
            FileKind::Manifest,
            1,
            0,
            &payload,
            g,
            &AtomicBool::new(false),
        )
        .unwrap();
        let mut b = h.to_vec();
        b.extend_from_slice(f.as_slice());
        f.release_checked().unwrap();
        (descriptor, b)
    }
    #[test]
    fn actual_fresh_meta_wal_genesis_slot_without_ready_claim() {
        let dir = Temp::unique();
        let ledger = ResourceLedger::new(limits());
        let mut g = ledger.admit(Estimate::known(limits())).unwrap();
        let mut root = FixtureRoot::provision(
            &dir.0,
            FixtureScope {
                provider: meta().provider16,
                qualification_generation: 1,
                closed_private_parent: true,
                all_writers_cooperative: true,
                stable_mount: true,
            },
            &mut g,
        )
        .unwrap();
        let platform = root.acquire(&mut g).unwrap();
        let mut native = NativeFence::fresh(platform, media(), meta(), &mut g).unwrap();
        let pair = FilePair {
            writer: [3; 16],
            object: 1,
        };
        let name = PhysicalName::wal(pair).unwrap();
        let wal = native
            .create_active_wal([8; 16], pair, &name, &mut g)
            .unwrap();
        assert_ne!(wal.physical_id(), [0; 16]);
        assert!(native
            .create_active_wal([9; 16], pair, &name, &mut g)
            .is_err());
        let ReadOutcome::Complete(header) = native.read_wal(&wal, 0, 64, &mut g).unwrap() else {
            panic!("header")
        };
        assert_eq!(
            samueldb_encoding::verify_f1_header(
                FileKind::Wal,
                header.as_slice(),
                &mut g,
                &AtomicBool::new(false)
            )
            .unwrap()
            .object,
            1
        );
        header.into_charged().release_checked().unwrap();
        let (desc, manifest) = make_manifest(&mut g, pair);
        let mut changed = manifest.clone();
        let l = changed.len();
        changed[l - 1] ^= 1;
        assert!(crate::verify_manifest(desc, &changed, &mut g).is_err());
        assert!(crate::verify_manifest(desc, &manifest, &mut g)
            .unwrap()
            .clean_genesis_shape());
        assert!(native.check_genesis_anchor(&wal, &mut g).is_err());
        let slot = native
            .publish_clean_genesis(
                &wal,
                &manifest,
                desc,
                Name::immutable(Parent::Root, "genesis-stage").unwrap(),
                &mut g,
            )
            .unwrap();
        assert!(native
            .platform()
            .unwrap()
            .observe(&slot, &mut g)
            .unwrap()
            .directory_sync_returned());
        let metadata = std::fs::read(dir.0.join("Store.meta")).unwrap();
        assert_eq!(
            StoreMeta::verify(meta(), &metadata, &mut g).unwrap(),
            meta()
        );
        let current = std::fs::read(dir.0.join("CURRENT.A")).unwrap();
        assert_eq!(
            CurrentDescriptor::verify(meta().store, Slot::A, &current, &mut g).unwrap(),
            desc
        );
        assert_eq!(
            std::fs::read(dir.0.join("manifests/man-0")).unwrap(),
            manifest
        );
        assert!(native
            .publish_clean_genesis(
                &wal,
                &manifest,
                desc,
                Name::immutable(Parent::Root, "genesis-second").unwrap(),
                &mut g
            )
            .is_err());
        native.check_genesis_anchor(&wal, &mut g).unwrap();
        // Actual same-inode, same-length tampering of private disposable
        // fixture must refuse; restoring original bytes here is only a test.
        for (path, original) in [
            ("Store.meta", &metadata),
            ("CURRENT.A", &current),
            ("manifests/man-0", &manifest),
        ] {
            let mut bytes = original.clone();
            bytes[20] ^= 1;
            std::fs::write(dir.0.join(path), &bytes).unwrap();
            assert!(native.check_genesis_anchor(&wal, &mut g).is_err());
            std::fs::write(dir.0.join(path), original).unwrap();
            native.check_genesis_anchor(&wal, &mut g).unwrap();
        }
        std::fs::write(dir.0.join("CURRENT.B"), b"unexpected").unwrap();
        assert!(native.check_genesis_anchor(&wal, &mut g).is_err());
        drop(slot);
        drop(wal);
        drop(native);
        g.release_checked().unwrap();
    }
    #[test]
    fn exact_physical_retirement_consumes_only_active_native_cell() {
        let dir = Temp::unique();
        let ledger = ResourceLedger::new(limits());
        let mut g = ledger.admit(Estimate::known(limits())).unwrap();
        let mut root = FixtureRoot::provision(
            &dir.0,
            FixtureScope {
                provider: meta().provider16,
                qualification_generation: 1,
                closed_private_parent: true,
                all_writers_cooperative: true,
                stable_mount: true,
            },
            &mut g,
        )
        .unwrap();
        let p = root.acquire(&mut g).unwrap();
        let mut native = NativeFence::fresh(p, media(), meta(), &mut g).unwrap();
        let pair = FilePair {
            writer: [3; 16],
            object: 1,
        };
        let name = PhysicalName::wal(pair).unwrap();
        let object = native
            .create_active_wal([7; 16], pair, &name, &mut g)
            .unwrap();
        let header = samueldb_encoding::encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: pair.writer,
                object: pair.object,
            },
            &mut g,
            &AtomicBool::new(false),
        )
        .unwrap();
        let retired = native.retire_active_wal(object, &header, &mut g).unwrap();
        assert_eq!(retired.bytes(), header);
        assert_eq!(retired.pair(), pair);
        native.recheck_retired_wal(&retired, &mut g).unwrap();
        let next = FilePair {
            writer: [4; 16],
            object: 2,
        };
        let new_name = PhysicalName::wal(next).unwrap();
        assert!(native
            .create_active_wal([8; 16], next, &new_name, &mut g)
            .is_err());
        retired.release_checked().unwrap();
        drop(native);
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn consumed_private_staging_checks_original_and_unlocks_after_disposal() {
        for case in 0..3 {
            let dir = Temp::unique();
            let bound = limits().with(Dimension::InputBytes, 100_000);
            let ledger = ResourceLedger::new(bound);
            let mut g = ledger.admit(Estimate::known(bound)).unwrap();
            let mut root = FixtureRoot::provision(
                &dir.0,
                FixtureScope {
                    provider: meta().provider16,
                    qualification_generation: 1,
                    closed_private_parent: true,
                    all_writers_cooperative: true,
                    stable_mount: true,
                },
                &mut g,
            )
            .unwrap();
            let mut native =
                NativeFence::fresh(root.acquire(&mut g).unwrap(), media(), meta(), &mut g).unwrap();
            let pair = FilePair {
                writer: [3; 16],
                object: 1,
            };
            let name = PhysicalName::wal(pair).unwrap();
            let object = native
                .create_active_wal([7; 16], pair, &name, &mut g)
                .unwrap();
            let (desc, manifest) = make_manifest(&mut g, pair);
            let receipt = native
                .publish_clean_genesis(
                    &object,
                    &manifest,
                    desc,
                    Name::immutable(Parent::Root, "drain-stage").unwrap(),
                    &mut g,
                )
                .unwrap();
            drop(receipt);
            let header = samueldb_encoding::encode_f1_header(
                F1Header {
                    kind: FileKind::Wal,
                    writer: pair.writer,
                    object: pair.object,
                },
                &mut g,
                &AtomicBool::new(false),
            )
            .unwrap();
            let path = dir.0.join("wal").join(name.text());
            let mut expected = header;
            if case == 1 {
                expected[0] ^= 1;
            }
            if case == 2 {
                std::fs::write(&path, expected.map(|v| v ^ 1)).unwrap();
            }
            let contender = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(dir.0.join("lock"))
                .unwrap();
            assert!(matches!(
                contender.try_lock(),
                Err(std::fs::TryLockError::WouldBlock)
            ));
            let result = native.drain_private_staging_fixture(object, &expected, &mut g);
            if case == 0 {
                let drained = result.unwrap();
                assert_eq!(drained.pair(), pair);
                assert_eq!(drained.length(), 64);
                assert_eq!(drained.media(), media());
                assert_eq!(drained.authority_generation(), None);
                #[cfg(feature = "d1c-process-crash-verify")]
                assert!(drained.prior_append().is_none());
                assert_eq!(
                    drained.digest(),
                    crate::checksum::digest(
                        samueldb_encoding::DigestPurpose::WalObject,
                        &header,
                        &mut g
                    )
                    .unwrap()
                );
                assert_eq!(std::fs::read(&path).unwrap(), header);
            } else {
                assert!(result.is_err());
                assert!(root.acquire(&mut g).is_err());
            }
            contender.try_lock().unwrap();
            contender.unlock().unwrap();
            assert_eq!(
                std::fs::read(dir.0.join("CURRENT.A")).unwrap(),
                desc.encode(&mut g).unwrap()
            );
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn authority_source_drain_keeps_exact_current_journal_and_consumes_original_lock() {
        use samueldb_storage_api::{
            RelocationEndpoint, RelocationRecord, RelocationRoot, RelocationStore, RelocationWriter,
        };
        let dir = Temp::unique();
        let target_dir = Temp::unique();
        let j = Temp::unique();
        let bound = limits()
            .with(Dimension::InputBytes, 1_000_000)
            .with(Dimension::WorkUnits, 10_000_000)
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000);
        let ledger = ResourceLedger::new(bound);
        let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
        let scope = FixtureScope {
            provider: meta().provider16,
            qualification_generation: 1,
            closed_private_parent: true,
            all_writers_cooperative: true,
            stable_mount: true,
        };
        let mut root = FixtureRoot::provision(&dir.0, scope, &mut owner).unwrap();
        let target = FixtureRoot::provision(&target_dir.0, scope, &mut owner).unwrap();
        let pair = FilePair {
            writer: [3; 16],
            object: 1,
        };
        let source_endpoint = root.authority_endpoint(&mut owner).unwrap();
        let target_endpoint = target.authority_endpoint(&mut owner).unwrap();
        let record = RelocationRecord::source_assigned(
            RelocationStore(media().store),
            9,
            RelocationEndpoint {
                root: RelocationRoot(source_endpoint.root_identity()),
                writer: RelocationWriter(pair.writer),
                provider: media().provider,
            },
        )
        .unwrap();
        let encoded = record.encode(&mut owner).unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let journal = samueldb_platform::LocalAuthorityJournal::provision(
            &j.0,
            source_endpoint,
            target_endpoint,
            9,
            encoded.as_slice(),
            lineage,
            &mut g,
        )
        .unwrap();
        let guard = journal.acquire(9, encoded.as_slice(), &mut g).unwrap();
        let mut native =
            NativeFence::fresh(root.acquire(&mut g).unwrap(), media(), meta(), &mut g).unwrap();
        let name = PhysicalName::wal(pair).unwrap();
        let object = native
            .create_active_wal([7; 16], pair, &name, &mut g)
            .unwrap();
        let (desc, manifest) = make_manifest(&mut g, pair);
        let receipt = native
            .publish_clean_genesis(
                &object,
                &manifest,
                desc,
                Name::immutable(Parent::Root, "drain-stage").unwrap(),
                &mut g,
            )
            .unwrap();
        drop(receipt);
        let fence = crate::NativeAuthorityFence::bind(native, &object, &guard, &mut g).unwrap();
        let header = samueldb_encoding::encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: pair.writer,
                object: pair.object,
            },
            &mut g,
            &AtomicBool::new(false),
        )
        .unwrap();
        let contender = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(dir.0.join("lock"))
            .unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        let drained = fence.drain_source_fixture(object, &header, &mut g).unwrap();
        assert_eq!(drained.authority_generation(), Some(9));
        assert_eq!(drained.length(), 64);
        assert_eq!(drained.pair(), pair);
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        assert_eq!(guard.generation(), 9);
        guard.recheck(&mut g).unwrap();
        guard.release_checked(&mut g).unwrap();
        journal.release_checked(&mut g).unwrap();
        g.release_checked().unwrap();
        encoded.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mode_profiles_wrong_crc_and_slot_refuse() {
        let ledger = ResourceLedger::new(limits());
        let mut g = ledger.admit(Estimate::known(limits())).unwrap();
        let mut b = meta().encode(&mut g).unwrap();
        assert_eq!(b.len(), 68);
        b[56] = 2;
        assert!(StoreMeta::verify(meta(), &b, &mut g).is_err());
        let mut d = CurrentDescriptor {
            store: meta().store,
            generation: 1,
            manifest: FilePair {
                writer: [3; 16],
                object: 3,
            },
            digest: [5; 32],
        }
        .encode(&mut g)
        .unwrap();
        assert!(CurrentDescriptor::verify(meta().store, Slot::A, &d, &mut g).is_err());
        d[99] ^= 1;
        assert!(CurrentDescriptor::verify(meta().store, Slot::B, &d, &mut g).is_err());
        g.release_checked().unwrap();
    }
}
