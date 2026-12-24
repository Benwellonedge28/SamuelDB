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
    scan_physical_details(kind, bytes, g).map(|(scan, _)| scan)
}
pub(crate) fn scan_physical_details(
    kind: FileKind,
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
) -> Result<(PhysicalScan, Option<u16>)> {
    let cancel = AtomicBool::new(false);
    let n = u64::try_from(bytes.len()).map_err(|_| crate::overflow())?;
    g.check_input_bytes(n)?;
    let Some(header) = bytes.get(..64) else {
        return Ok((
            PhysicalScan::Unresolved {
                first_offset: 0,
                verified_frames: 0,
            },
            None,
        ));
    };
    samueldb_encoding::verify_f1_header(kind, header, g, &cancel)?;
    let mut at = 64_usize;
    let mut ordinal = 0_u64;
    let mut last_kind = None;
    while at < bytes.len() {
        g.consume_work(1)?;
        let remaining = &bytes[at..];
        if remaining.len() < 16 {
            return Ok((
                PhysicalScan::Unresolved {
                    first_offset: u64::try_from(at).map_err(|_| crate::overflow())?,
                    verified_frames: ordinal,
                },
                last_kind,
            ));
        }
        let payload = usize::try_from(u32::from_le_bytes(
            remaining[4..8].try_into().map_err(|_| crate::invalid())?,
        ))
        .map_err(|_| crate::overflow())?;
        let extent = payload.checked_add(20).ok_or_else(crate::overflow)?;
        let Some(frame) = remaining.get(..extent) else {
            return Ok((
                PhysicalScan::Unresolved {
                    first_offset: u64::try_from(at).map_err(|_| crate::overflow())?,
                    verified_frames: ordinal,
                },
                last_kind,
            ));
        };
        last_kind =
            Some(samueldb_encoding::verify_f1_frame(kind, ordinal, frame, g, &cancel)?.kind());
        ordinal = ordinal.checked_add(1).ok_or_else(crate::overflow)?;
        at = at.checked_add(extent).ok_or_else(crate::overflow)?;
    }
    Ok((
        PhysicalScan::Complete {
            bytes: n,
            frames: ordinal,
        },
        last_kind,
    ))
}

/// Expected known genesis namespace member identities captured before the
/// original exclusive writer dies. No bytes, synchronization, or recovered
/// authority are inferred from these read-only descriptors.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct ReadOnlyGenesisCapture<'c, 'r, 'p, 'a> {
    expected_active: crate::FilePair,
    targets: [samueldb_platform::FixtureReadTarget<'c, 'r, 'p, 'a>; 5],
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'c, 'r, 'p, 'a> ReadOnlyGenesisCapture<'c, 'r, 'p, 'a> {
    pub fn capture(
        source: &'c samueldb_platform::CapturedFixtureRead<'r, 'p>,
        expected_active: crate::FilePair,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        use samueldb_platform::{Name, Slot};
        let mut stage = core::array::from_fn::<_, 5, _>(|_| None);
        let captured = (|| {
            stage[0] = Some(source.capture_target(Name::store_meta(), g)?);
            stage[1] = Some(source.capture_slot(Slot::A, g)?);
            stage[2] = Some(source.capture_slot(Slot::B, g)?);
            let manifest = crate::PhysicalName::manifest(0);
            stage[3] = Some(source.capture_target(manifest.name()?, g)?);
            let active = crate::PhysicalName::wal(expected_active)?;
            stage[4] = Some(source.capture_target(active.name()?, g)?);
            for (idx, target) in stage.iter().enumerate() {
                if target.as_ref().ok_or_else(crate::indeterminate)?.present() != (idx != 2) {
                    return Err(crate::refused());
                }
            }
            Ok(())
        })();
        if let Err(e) = captured {
            let mut cleanup = Ok(());
            for target in stage.into_iter().flatten() {
                cleanup = cleanup.and(target.release_checked());
            }
            cleanup?;
            return Err(e);
        }
        let [Some(meta), Some(a), Some(b), Some(manifest), Some(active)] = stage else {
            let mut cleanup = Ok(());
            for target in stage.into_iter().flatten() {
                cleanup = cleanup.and(target.release_checked());
            }
            cleanup?;
            return Err(crate::indeterminate());
        };
        Ok(Self {
            expected_active,
            targets: [meta, a, b, manifest, active],
        })
    }
    pub fn release_checked(self) -> Result<()> {
        let mut cleanup = Ok(());
        for target in self.targets {
            cleanup = cleanup.and(target.release_checked());
        }
        cleanup
    }
}
/// Selected private post-process-death inspection of the unchanged genesis
/// namespace only. It owns actual independently captured shared-lock readback,
/// not synchronized media evidence, a MediaTuple, ReopenedMaterialization,
/// writable Fence, staging/rotation, or recovery authority.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct ReadOnlyGenesisInspection<'c, 'r, 'p, 'a> {
    platform: samueldb_platform::FixtureReadInspection<'c, 'r, 'p>,
    captured: ReadOnlyGenesisCapture<'c, 'r, 'p, 'a>,
    members: [samueldb_platform::FixtureReadMember<'c, 'r, 'p, 'a>; 4],
    active_scan: PhysicalScan,
    drained_failed: core::cell::Cell<bool>,
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'c, 'r, 'p, 'a> ReadOnlyGenesisInspection<'c, 'r, 'p, 'a> {
    pub fn inspect(
        platform: samueldb_platform::FixtureReadInspection<'c, 'r, 'p>,
        captured: ReadOnlyGenesisCapture<'c, 'r, 'p, 'a>,
        expected: crate::StoreMeta,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !platform.fixture_provider_matches(expected.provider16) {
            captured.release_checked()?;
            return Err(crate::refused());
        }
        use samueldb_platform::Slot;
        let mut stage = core::array::from_fn::<_, 4, _>(|_| None);
        let result = (|| {
            stage[0] = platform.read_captured(&captured.targets[0], g)?;
            crate::StoreMeta::verify(
                expected,
                stage[0].as_ref().ok_or_else(crate::indeterminate)?.bytes(),
                g,
            )?;
            stage[1] = platform.read_captured(&captured.targets[1], g)?;
            let descriptor = crate::CurrentDescriptor::verify(
                expected.store,
                Slot::A,
                stage[1].as_ref().ok_or_else(crate::indeterminate)?.bytes(),
                g,
            )?;
            if descriptor.generation != 0 {
                return Err(crate::refused());
            }
            platform.recheck_target(&captured.targets[2], g)?;
            stage[2] = platform.read_captured(&captured.targets[3], g)?;
            let manifest = crate::verify_manifest(
                descriptor,
                stage[2].as_ref().ok_or_else(crate::indeterminate)?.bytes(),
                g,
            )?;
            if !manifest.clean_genesis_shape() {
                return Err(crate::refused());
            }
            let pair = manifest.active();
            if pair != captured.expected_active {
                return Err(crate::refused());
            }
            stage[3] = platform.read_captured(&captured.targets[4], g)?;
            let wal = stage[3].as_ref().ok_or_else(crate::indeterminate)?.bytes();
            let header = samueldb_encoding::verify_f1_header(
                FileKind::Wal,
                wal.get(..64).ok_or_else(crate::indeterminate)?,
                g,
                &AtomicBool::new(false),
            )?;
            if header.writer != pair.writer || header.object != pair.object {
                return Err(crate::refused());
            }
            let scan = scan_physical(FileKind::Wal, wal, g)?;
            for m in &stage {
                platform.recheck(m.as_ref().ok_or_else(crate::indeterminate)?, g)?;
            }
            platform.recheck_target(&captured.targets[2], g)?;
            Ok(scan)
        })();
        let active_scan = match result {
            Ok(v) => v,
            Err(e) => {
                let mut cleanup = Ok(());
                for m in stage.into_iter().flatten() {
                    cleanup = cleanup.and(m.release_checked());
                }
                cleanup.and(captured.release_checked())?;
                return Err(e);
            }
        };
        // Exact success fills each stage member. Handle impossible incomplete
        // state without relying on panic/drop to settle charged observations.
        let [Some(meta), Some(current), Some(manifest), Some(active)] = stage else {
            let mut cleanup = Ok(());
            for m in stage.into_iter().flatten() {
                cleanup = cleanup.and(m.release_checked());
            }
            cleanup.and(captured.release_checked())?;
            return Err(crate::indeterminate());
        };
        Ok(Self {
            platform,
            captured,
            members: [meta, current, manifest, active],
            active_scan,
            drained_failed: core::cell::Cell::new(false),
        })
    }
    pub fn store_meta_bytes(&self) -> &[u8] {
        self.members[0].bytes()
    }
    pub fn current_descriptor_bytes(&self) -> &[u8] {
        self.members[1].bytes()
    }
    pub fn manifest_bytes(&self) -> &[u8] {
        self.members[2].bytes()
    }
    pub fn active_bytes(&self) -> &[u8] {
        self.members[3].bytes()
    }
    pub const fn active_scan(&self) -> PhysicalScan {
        self.active_scan
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        for member in &self.members {
            self.platform.recheck(member, g)?;
        }
        self.platform.recheck_target(&self.captured.targets[2], g)
    }
    /// Independent captured shared-read observation of the exact previously
    /// consumed local append owner. Physical equality only, never recovery,
    /// settlement, writable admission, or permanent exclusion.
    pub fn verify_drained_fixture(
        &self,
        drained: &crate::NativeSourceDrained,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if self.drained_failed.get() {
            return Err(crate::refused());
        }
        self.recheck(g)?;
        self.platform
            .matches_prior_wal(&self.captured.targets[4], drained.prior_wal, g)?;
        crate::StoreMeta::verify(drained.prior_meta, self.store_meta_bytes(), g)?;
        let selected = crate::CurrentDescriptor::verify(
            drained.prior_meta.store,
            samueldb_platform::Slot::A,
            self.current_descriptor_bytes(),
            g,
        )?;
        let length = u64::try_from(exact.len()).map_err(|_| crate::overflow())?;
        g.check_input_bytes(length)?;
        g.consume_work(length)?;
        if selected != drained.prior_descriptor
            || self.captured.expected_active != drained.pair()
            || drained.media().store != drained.prior_meta.store
            || length != drained.length()
            || exact != self.active_bytes()
            || !matches!(self.active_scan, PhysicalScan::Complete { bytes, .. } if bytes == length)
            || crate::checksum::digest(
                samueldb_encoding::DigestPurpose::WalObject,
                self.active_bytes(),
                g,
            )? != drained.digest()
        {
            return Err(crate::refused());
        }
        self.recheck(g)?;
        self.platform
            .matches_prior_wal(&self.captured.targets[4], drained.prior_wal, g)
    }
    /// Bind the complete actual retained read owner to the exact original
    /// drained receipt and independently expected prefix for subsequent
    /// semantic replay. This does not execute replay or release any claim.
    pub fn capture_drained_fixture<'s>(
        &'s self,
        drained: &'s crate::NativeSourceDrained,
        exact: &'s [u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeDrainedRead<'s, 'c, 'r, 'p, 'a>> {
        self.verify_drained_fixture(drained, exact, g)?;
        Ok(NativeDrainedRead {
            source: self,
            drained,
            exact,
        })
    }
    /// Independent private settlement read-owner disposition. Verify exact
    /// complete original inventory and prefix under retained shared lock,
    /// dispose all current read members and captured targets, then explicitly
    /// check lock release. No affirmative disposition on any failure.
    pub fn dispose_private_settlement_fixture(
        self,
        drained: &crate::NativeSourceDrained,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<NativePrivateReadDisposed> {
        let checked = if self.platform.is_exclusive_observation() {
            Err(crate::refused())
        } else {
            self.capture_drained_fixture(drained, exact, g)
                .and_then(|proof| proof.recheck_complete_inventory(g))
        };
        let physical = NativePrivateReadDisposed::from_drained(drained);
        self.release_read_observation_checked(g)?;
        checked?;
        Ok(physical)
    }
    /// Independently recheck exact original physical evidence under a fresh
    /// exclusive read-only observation after checked shared disposition.
    /// This is an inert S5 prerequisite, never successor writer admission.
    pub fn verify_private_exclusive_fixture(
        &self,
        disposed: &NativePrivateReadDisposed,
        drained: &crate::NativeSourceDrained,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.platform.is_exclusive_observation() || !disposed.matches_drained(drained) {
            return Err(crate::refused());
        }
        let checked = self
            .capture_drained_fixture(drained, exact, g)
            .and_then(|proof| proof.recheck_complete_inventory(g));
        if checked.is_err() {
            self.drained_failed.set(true);
        }
        checked
    }
    /// Fresh actual exclusive read-only successor custody for the separately
    /// reviewed new-store private owner. It consumes the exact original drain
    /// and independent read disposition, retaining physical ownership without
    /// an unlock/reopen gap. No activation or append methods are issued.
    pub fn qualify_private_successor_fixture(
        self,
        disposed: NativePrivateReadDisposed,
        drained: crate::NativeSourceDrained,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<NativePrivateSuccessorCustody<'c, 'r, 'p, 'a>> {
        // Same-store journal-mediated relocation is a separate mode.
        let checked = if drained.authority_generation().is_some() {
            Err(crate::refused())
        } else {
            self.verify_private_exclusive_fixture(&disposed, &drained, exact, g)
        };
        if let Err(e) = checked {
            self.release_read_observation_checked(g)?;
            return Err(e);
        }
        let Self {
            platform,
            captured,
            members,
            ..
        } = self;
        let targets = captured.targets.each_ref();
        let observed = members.each_ref();
        let evidence = samueldb_platform::FixtureAppendEvidence {
            targets: &targets,
            members: &observed,
            original: &captured.targets[4],
            prior: drained.prior_wal,
            actual: &members[3],
            exact,
        };
        let custody = match platform.into_private_append_custody(evidence, g) {
            Ok(custody) => custody,
            Err((platform, e)) => {
                let mut result = Ok(());
                for member in members {
                    result = result.and(member.release_checked());
                }
                result = result.and(captured.release_checked());
                result.and(platform.release_read_checked(g))?;
                return Err(e);
            }
        };
        Ok(NativePrivateSuccessorCustody {
            platform: custody,
            captured,
            members,
            drained,
            disposed,
            failed: core::cell::Cell::new(false),
        })
    }
    // Settle all actual independent member and captured-target custody while
    // preserving original Platform observation lock until final disposition.
    fn dispose_read_members(
        self,
    ) -> (
        samueldb_platform::FixtureReadInspection<'c, 'r, 'p>,
        Result<()>,
    ) {
        let mut cleanup = Ok(());
        for member in self.members {
            cleanup = cleanup.and(member.release_checked());
        }
        let cleanup = cleanup.and(self.captured.release_checked());
        (self.platform, cleanup)
    }
    /// Explicit checked read-only lock disposal, including exclusive
    /// observation. No affirmative proof of current bytes from cleanup.
    pub fn release_read_observation_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let (platform, cleanup) = self.dispose_read_members();
        cleanup.and(platform.release_read_checked(g))
    }
    pub fn release_checked(self) -> Result<()> {
        let (platform, cleanup) = self.dispose_read_members();
        drop(platform);
        cleanup
    }
}

/// Move-only checked physical disposition of actual independent private
/// read owner. No original append owner, Registry claim, or writer conveyed.
/// ```compile_fail
/// fn forge() -> samueldb_storage_native::NativePrivateReadDisposed {
///     samueldb_storage_native::NativePrivateReadDisposed { media: todo!(), pair: todo!(), length:0, digest:[0;32], prior_wal:todo!(), prior_meta:todo!(), prior_descriptor:todo!(), authority_generation:None }
/// }
/// ```
#[cfg(feature = "d1c-process-crash-verify")]
pub struct NativePrivateReadDisposed {
    media: samueldb_storage_api::MediaTuple,
    pair: crate::FilePair,
    length: u64,
    digest: [u8; 32],
    prior_wal: samueldb_platform::WalWitness,
    prior_meta: crate::StoreMeta,
    prior_descriptor: crate::CurrentDescriptor,
    authority_generation: Option<u64>,
}
#[cfg(feature = "d1c-process-crash-verify")]
impl NativePrivateReadDisposed {
    fn from_drained(drained: &crate::NativeSourceDrained) -> Self {
        Self {
            media: drained.media(),
            pair: drained.pair(),
            length: drained.length(),
            digest: drained.digest(),
            prior_wal: drained.prior_wal,
            prior_meta: drained.prior_meta,
            prior_descriptor: drained.prior_descriptor,
            authority_generation: drained.authority_generation(),
        }
    }
    /// Original opaque physical identity and full comparison coordinates;
    /// label or digest equality alone is insufficient.
    pub fn matches_drained(&self, drained: &crate::NativeSourceDrained) -> bool {
        self.media == drained.media()
            && self.pair == drained.pair()
            && self.length == drained.length()
            && self.digest == drained.digest()
            && self.prior_wal == drained.prior_wal
            && self.prior_meta == drained.prior_meta
            && self.prior_descriptor == drained.prior_descriptor
            && self.authority_generation == drained.authority_generation()
    }
}
/// New-store selected, nonserving physical successor custody. Owns the
/// actual exclusive original lock and exact retained four-member observation,
/// original drained receipt and independent checked read disposition. No
/// conversion to NativeFence, ordinary writer, ActiveWal or public authority.
/// ```compile_fail
/// fn bypass<'c,'r,'p,'a>(custody: samueldb_storage_native::NativePrivateSuccessorCustody<'c,'r,'p,'a>)
///     -> samueldb_storage_native::NativeFence<'r,'p,'a> { custody.into() }
/// ```
#[cfg(feature = "d1c-process-crash-verify")]
pub struct NativePrivateSuccessorCustody<'c, 'r, 'p, 'a> {
    platform: samueldb_platform::FixtureAppendCustody<'c, 'r, 'p, 'a>,
    captured: ReadOnlyGenesisCapture<'c, 'r, 'p, 'a>,
    members: [samueldb_platform::FixtureReadMember<'c, 'r, 'p, 'a>; 4],
    drained: crate::NativeSourceDrained,
    disposed: NativePrivateReadDisposed,
    failed: core::cell::Cell<bool>,
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'a> NativePrivateSuccessorCustody<'_, '_, '_, 'a> {
    pub fn original_drain(&self) -> &crate::NativeSourceDrained {
        &self.drained
    }
    pub fn original_disposition(&self) -> &NativePrivateReadDisposed {
        &self.disposed
    }
    /// Recheck actual exclusive original custody including all original
    /// captured and retained read buffers, complete inventory and exact bytes.
    /// The checked independent expected prefix was compared at qualification;
    /// this retained original read member is the subsequent physical basis.
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if self.failed.get() {
            return Err(crate::refused());
        }
        let checked = (|| {
            let targets = self.captured.targets.each_ref();
            let observed = self.members.each_ref();
            self.platform.recheck(
                samueldb_platform::FixtureAppendEvidence {
                    targets: &targets,
                    members: &observed,
                    original: &self.captured.targets[4],
                    prior: self.drained.prior_wal,
                    actual: &self.members[3],
                    exact: self.members[3].bytes(),
                },
                g,
            )?;
            if !self.disposed.matches_drained(&self.drained) {
                return Err(crate::refused());
            }
            Ok(())
        })();
        if checked.is_err() {
            self.failed.set(true);
        }
        checked
    }
    /// Bind an independently retained full expected prior plan/prefix again
    /// without ever substituting it for actual current physical bytes.
    pub fn check_exact_expected(&self, exact: &[u8], g: &mut RequestGrant<'a>) -> Result<()> {
        self.recheck(g)?;
        let checked = (|| {
            let n = u64::try_from(exact.len()).map_err(|_| crate::overflow())?;
            g.check_input_bytes(n)?;
            g.consume_work(n)?;
            if n != self.drained.length() || exact != self.members[3].bytes() {
                return Err(crate::refused());
            }
            self.recheck(g)
        })();
        if checked.is_err() {
            self.failed.set(true);
        }
        checked
    }
    pub fn read(&self, g: &mut RequestGrant<'a>) -> Result<NativeDrainedReadView<'_>> {
        self.recheck(g)?;
        Ok(NativeDrainedReadView {
            meta: self.members[0].bytes(),
            current: self.members[1].bytes(),
            manifest: self.members[2].bytes(),
            active: self.members[3].bytes(),
        })
    }
    /// Explicit owner disposition; no writer, claim release or positive
    /// physical admission follows. Keep exclusive lock until read custody
    /// settles, including earlier failures.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let mut result = Ok(());
        for member in self.members {
            result = result.and(member.release_checked());
        }
        result = result.and(self.captured.release_checked());
        let closed = self.platform.release_checked(g);
        result.and(closed)?;
        if self.failed.get() {
            return Err(crate::indeterminate());
        }
        Ok(())
    }
}

#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(Clone, Copy, PartialEq, Eq)]
struct PrivateOperationCoordinates {
    store: samueldb_storage_api::StoreId,
    scope: samueldb_storage_api::DurableScope,
    window: u64,
    digest: [u8; 32],
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl PrivateOperationCoordinates {
    fn new(op: samueldb_storage_api::OriginalOperation<'_>) -> Self {
        Self {
            store: op.store_id(),
            scope: op.scope(),
            window: op.window(),
            digest: op.digest(),
        }
    }
}
/// Exact new runtime owner and full immutable operation/claim preimage.
/// Private fields, no caller-generated admission boolean.
#[cfg(feature = "private-staging-dispatch-fixture")]
struct NativePrivateDispatchBinding<'h, 'a> {
    old: samueldb_storage_api::InstanceIdentity<'h, 'a>,
    fresh: samueldb_storage_api::InstanceIdentity<'h, 'a>,
    old_provider: [u8; 32],
    old_generation: u64,
    fresh_provider: [u8; 32],
    fresh_generation: u64,
    original: PrivateOperationCoordinates,
    next: PrivateOperationCoordinates,
    terminal: samueldb_storage_api::PrivateStageCommitCoordinates,
    settlement: [u8; 16],
    child: u64,
    lengths: [usize; 6],
    bytes: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
fn private_basis<'p>(
    permit: &'p samueldb_storage_api::PrivateDispatchPermit<'_, '_>,
) -> [&'p [u8]; 6] {
    [
        permit.basis(),
        permit.record(),
        permit.original().kind().as_bytes(),
        permit.original().key(),
        permit.next().kind().as_bytes(),
        permit.next().key(),
    ]
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'h, 'a> NativePrivateDispatchBinding<'h, 'a> {
    fn new(
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        host: &samueldb_storage_api::HostRootIdentity<'h, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        permit.validate_current()?;
        if !permit.same_ledger(g)
            || permit.phase() != samueldb_storage_api::PrivateDispatchPhase::Prepared
        {
            return Err(crate::refused());
        }
        let old = permit
            .original_identity()
            .instance()
            .project_to_host(host)?;
        let fresh = permit.identity().instance().project_to_host(host)?;
        if old.same_instance(&fresh) {
            return Err(crate::refused());
        }
        let parts = private_basis(permit);
        let lengths = parts.map(<[u8]>::len);
        let total = lengths
            .iter()
            .try_fold(0_usize, |n, &v| n.checked_add(v))
            .ok_or_else(crate::overflow)?;
        let total = u64::try_from(total).map_err(|_| crate::overflow())?;
        g.check_input_bytes(total)?;
        g.consume_work(total)?;
        let mut bytes = g.try_retained_vector(total)?;
        for part in parts {
            for &byte in part {
                if let Err(e) = bytes.try_push(byte) {
                    bytes.release_checked()?;
                    return Err(e);
                }
            }
        }
        if let Err(e) = permit.validate_current() {
            bytes.release_checked()?;
            return Err(e);
        }
        Ok(Self {
            old,
            fresh,
            old_provider: permit.original_identity().provider(),
            old_generation: permit.original_identity().generation(),
            fresh_provider: permit.identity().provider(),
            fresh_generation: permit.identity().generation(),
            original: PrivateOperationCoordinates::new(permit.original()),
            next: PrivateOperationCoordinates::new(permit.next()),
            terminal: permit.terminal(),
            settlement: permit.settlement_id(),
            child: permit.child_sequence(),
            lengths,
            bytes,
        })
    }
    fn recheck(
        &self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        permit.validate_current()?;
        if !permit.same_ledger(g)
            || !self.bytes.same_ledger(g)
            || !self
                .old
                .same_instance(permit.original_identity().instance())
            || !self.fresh.same_instance(permit.identity().instance())
            || self.old_provider != permit.original_identity().provider()
            || self.old_generation != permit.original_identity().generation()
            || self.fresh_provider != permit.identity().provider()
            || self.fresh_generation != permit.identity().generation()
            || self.original != PrivateOperationCoordinates::new(permit.original())
            || self.next != PrivateOperationCoordinates::new(permit.next())
            || self.terminal != permit.terminal()
            || self.settlement != permit.settlement_id()
            || self.child != permit.child_sequence()
        {
            return Err(crate::refused());
        }
        self.check_parts(private_basis(permit), g)?;
        permit.validate_current()
    }
    fn check_parts(&self, parts: [&[u8]; 6], g: &mut RequestGrant<'a>) -> Result<()> {
        let mut offset = 0_usize;
        for (part, length) in parts.into_iter().zip(self.lengths) {
            let end = offset.checked_add(length).ok_or_else(crate::overflow)?;
            g.consume_work(u64::try_from(length).map_err(|_| crate::overflow())?)?;
            if self.bytes.as_slice().get(offset..end) != Some(part) {
                return Err(crate::refused());
            }
            offset = end;
        }
        if offset != self.bytes.as_slice().len() {
            return Err(crate::refused());
        }
        Ok(())
    }
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    fn recheck_post_stage(
        &self,
        permit: &samueldb_storage_api::PrivatePostStagePermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        permit.validate_current()?;
        if !permit.same_ledger(g)
            || !self.bytes.same_ledger(g)
            || !self
                .old
                .same_instance(permit.original_identity().instance())
            || !self.fresh.same_instance(permit.identity().instance())
            || self.old_provider != permit.original_identity().provider()
            || self.old_generation != permit.original_identity().generation()
            || self.fresh_provider != permit.identity().provider()
            || self.fresh_generation != permit.identity().generation()
            || self.original != PrivateOperationCoordinates::new(permit.original())
            || self.next != PrivateOperationCoordinates::new(permit.next())
            || self.terminal != permit.prior_terminal()
            || self.settlement != permit.settlement_id()
            || self.child != permit.child_sequence()
        {
            return Err(crate::refused());
        }
        self.check_parts(
            [
                permit.basis(),
                permit.record(),
                permit.original().kind().as_bytes(),
                permit.original().key(),
                permit.next().kind().as_bytes(),
                permit.next().key(),
            ],
            g,
        )?;
        permit.validate_current()
    }
    /// Independently retained identity-only plan preimage. The old selected
    /// binding is still explicitly settled at its actual retirement.
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    fn retain_plan_binding<'c>(
        &self,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativePrivateDispatchBinding<'c, 'a>>
    where
        'h: 'c,
    {
        if !self.bytes.same_ledger(g) {
            return Err(crate::refused());
        }
        let count = u64::try_from(self.bytes.as_slice().len()).map_err(|_| crate::overflow())?;
        g.check_input_bytes(count)?;
        g.consume_work(count)?;
        let mut bytes = g.try_retained_vector(count)?;
        for &byte in self.bytes.as_slice() {
            if let Err(e) = bytes.try_push(byte) {
                bytes.release_checked()?;
                return Err(e);
            }
        }
        Ok(NativePrivateDispatchBinding {
            old: self.old.project_same_instance(),
            fresh: self.fresh.project_same_instance(),
            old_provider: self.old_provider,
            old_generation: self.old_generation,
            fresh_provider: self.fresh_provider,
            fresh_generation: self.fresh_generation,
            original: self.original,
            next: self.next,
            terminal: self.terminal,
            settlement: self.settlement,
            child: self.child,
            lengths: self.lengths,
            bytes,
        })
    }
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    fn recheck_plan_disposition(
        &self,
        permit: &samueldb_storage_api::PrivatePlanDispositionPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        permit.validate_current()?;
        if !permit.same_ledger(g)
            || !self.bytes.same_ledger(g)
            || !self
                .old
                .same_instance(permit.original_identity().instance())
            || !self.fresh.same_instance(permit.identity().instance())
            || self.old_provider != permit.original_identity().provider()
            || self.old_generation != permit.original_identity().generation()
            || self.fresh_provider != permit.identity().provider()
            || self.fresh_generation != permit.identity().generation()
            || self.original != PrivateOperationCoordinates::new(permit.original())
            || self.next != PrivateOperationCoordinates::new(permit.next())
            || self.terminal != permit.prior_terminal()
            || self.settlement != permit.settlement_id()
            || self.child != permit.child_sequence()
        {
            return Err(crate::refused());
        }
        self.check_parts(
            [
                permit.basis(),
                permit.record(),
                permit.original().kind().as_bytes(),
                permit.original().key(),
                permit.next().kind().as_bytes(),
                permit.next().key(),
            ],
            g,
        )?;
        permit.validate_current()
    }
    /// The next newly qualified owner must match the complete retained exact
    /// original-create and immediately preceding committed-row binding. It
    /// cannot reuse the expired disposition permit or substitute raw labels.
    #[cfg(feature = "private-staging-next-owner-fixture")]
    fn recheck_next_predecessor(
        &self,
        permit: &samueldb_storage_api::PrivateNextOwnerPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        permit.validate_current()?;
        if !permit.same_ledger(g)
            || !self.bytes.same_ledger(g)
            || !self
                .old
                .same_instance(permit.original_identity().instance())
            || !self
                .fresh
                .same_instance(permit.predecessor_identity().instance())
            || self.old_provider != permit.original_identity().provider()
            || self.old_generation != permit.original_identity().generation()
            || self.fresh_provider != permit.predecessor_identity().provider()
            || self.fresh_generation != permit.predecessor_identity().generation()
            || self.original != PrivateOperationCoordinates::new(permit.original())
            || self.next != PrivateOperationCoordinates::new(permit.previous())
            || self.terminal != permit.prior_terminal()
            || self.settlement != permit.settlement_id()
        {
            return Err(crate::refused());
        }
        self.check_parts(
            [
                permit.basis(),
                permit.record(),
                permit.original().kind().as_bytes(),
                permit.original().key(),
                permit.previous().kind().as_bytes(),
                permit.previous().key(),
            ],
            g,
        )?;
        permit.validate_current()
    }
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    fn recheck_next_dispatch_predecessor(
        &self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        permit.validate_current()?;
        if !permit.same_ledger(g)
            || !self.bytes.same_ledger(g)
            || !self
                .old
                .same_instance(permit.original_identity().instance())
            || !self
                .fresh
                .same_instance(permit.predecessor_identity().instance())
            || self.old_provider != permit.original_identity().provider()
            || self.old_generation != permit.original_identity().generation()
            || self.fresh_provider != permit.predecessor_identity().provider()
            || self.fresh_generation != permit.predecessor_identity().generation()
            || self.original != PrivateOperationCoordinates::new(permit.original())
            || self.next != PrivateOperationCoordinates::new(permit.previous())
            || self.terminal != permit.prior_terminal()
            || self.settlement != permit.settlement_id()
        {
            return Err(crate::refused());
        }
        self.check_parts(
            [
                permit.basis(),
                permit.record(),
                permit.original().kind().as_bytes(),
                permit.original().key(),
                permit.previous().kind().as_bytes(),
                permit.previous().key(),
            ],
            g,
        )?;
        permit.validate_current()
    }
    fn release_checked(self) -> Result<()> {
        self.bytes.release_checked()
    }
}
/// Exact selected private actual writable FD custody, no ordinary Native
/// Fence or active WAL conversion, no new genesis or provider effect.
/// The prior original physical WAL identity remains unchanged; the fresh
/// runtime identity is independently bound by the actual Core permit.
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct NativePrivateWritableCustody<'c, 'r, 'p, 'h, 'a> {
    platform: samueldb_platform::FixturePrivateWritableCustody<'c, 'r, 'p, 'a>,
    captured: ReadOnlyGenesisCapture<'c, 'r, 'p, 'a>,
    members: [samueldb_platform::FixtureReadMember<'c, 'r, 'p, 'a>; 4],
    drained: crate::NativeSourceDrained,
    disposed: NativePrivateReadDisposed,
    binding: NativePrivateDispatchBinding<'h, 'a>,
    failed: core::cell::Cell<bool>,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'c, 'r, 'p, 'a> NativePrivateSuccessorCustody<'c, 'r, 'p, 'a> {
    /// Read-to-writable adoption requires exact genuine Prepared private
    /// Core permit and original actual acknowledged append provenance.
    /// It performs no write, retains the same actual exclusive anchor.
    pub fn adopt_private_writable_fixture<'h>(
        self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        host: &samueldb_storage_api::HostRootIdentity<'h, 'a>,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<NativePrivateWritableCustody<'c, 'r, 'p, 'h, 'a>> {
        let checked = (|| {
            self.check_exact_expected(exact, g)?;
            let prior = self.drained.prior_append().ok_or_else(crate::refused)?;
            let old = permit.original_identity();
            let fresh = permit.identity();
            let media = self.drained.media();
            let pair = self.drained.pair();
            let terminal = permit.terminal();
            if prior.media() != media
                || !prior.matches_wal(self.drained.prior_wal)
                || prior.extent().end() != self.drained.length()
                || prior.digest() != self.drained.digest()
                || prior.last_kind() != 0x0013
                || prior.last_ordinal() != terminal.wal_ordinal
                || terminal.wal_writer != pair.writer
                || terminal.wal_object != pair.object
                || old.store_id().bytes() != media.store
                || old.incarnation() != media.incarnation
                || old.provider() != media.provider
                || old.generation() != media.generation
                || fresh.store_id() != old.store_id()
                || fresh.incarnation() == old.incarnation()
                || permit.original().store_id() != old.store_id()
                || permit.next().store_id() != fresh.store_id()
                || permit.original().kind() != "d1c.create"
                || permit.next().kind() != "d1c.write"
            {
                return Err(crate::refused());
            }
            NativePrivateDispatchBinding::new(permit, host, g)
        })();
        let binding = match checked {
            Ok(binding) => binding,
            Err(e) => {
                self.release_checked(g)?;
                return Err(e);
            }
        };
        let Self {
            platform,
            captured,
            members,
            drained,
            disposed,
            ..
        } = self;
        let targets = captured.targets.each_ref();
        let observed = members.each_ref();
        let evidence = samueldb_platform::FixtureAppendEvidence {
            targets: &targets,
            members: &observed,
            original: &captured.targets[4],
            prior: drained.prior_wal,
            actual: &members[3],
            exact,
        };
        let platform = match platform.adopt_private_writable(evidence, g) {
            Ok(platform) => platform,
            Err((platform, e)) => {
                let mut cleanup = Ok(());
                for member in members {
                    cleanup = cleanup.and(member.release_checked());
                }
                cleanup = cleanup
                    .and(captured.release_checked())
                    .and(binding.release_checked());
                cleanup.and(platform.release_checked(g))?;
                return Err(e);
            }
        };
        let owned = NativePrivateWritableCustody {
            platform,
            captured,
            members,
            drained,
            disposed,
            binding,
            failed: core::cell::Cell::new(false),
        };
        if let Err(e) = owned.recheck(permit, g) {
            owned.release_checked(g)?;
            return Err(e);
        }
        Ok(owned)
    }
}
/// Retained original actual postimage after an uncertain checked disposal.
/// This is not a retired receipt. It has no fresh observation, write, or
/// semantic settlement method. The owning Core claim must remain unresolved.
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct NativePrivateRowRetirementHeld<'c, 'r, 'p, 'a> {
    witness: samueldb_platform::FixturePrivatePostAppendWitness<'c, 'r, 'p, 'a>,
    terminal: samueldb_storage_api::PrivateDispatchCommitCoordinates,
    digest: [u8; 32],
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'a> NativePrivateRowRetirementHeld<'_, '_, '_, 'a> {
    pub fn observed_bytes(&self) -> &[u8] {
        self.witness.bytes()
    }
    pub const fn original_terminal(
        &self,
    ) -> samueldb_storage_api::PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn observed_digest(&self) -> [u8; 32] {
        self.digest
    }
    /// Accounting cleanup alone, never a completed physical retirement.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.witness.release_checked(g)
    }
}

/// Inert exact first private row physical retirement. Construction requires
/// the genuine post-stage permit, actual full retained image, checked
/// dependent disposition and checked unlock of the same original stage.
/// No new append, old owner lease, or public receipt can be reconstructed.
/// ```compile_fail
/// use samueldb_storage_native::NativePrivateRowRetired;
/// fn fabricate<'a>() -> NativePrivateRowRetired<'a,'a,'a,'a> {
///     NativePrivateRowRetired { witness: todo!(), selection: todo!(), terminal: todo!(),
///         pair: todo!(), length: 0, digest: [0;32], failed: todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct NativePrivateRowRetired<'c, 'r, 'p, 'a> {
    witness: samueldb_platform::FixturePrivatePostAppendWitness<'c, 'r, 'p, 'a>,
    selection: samueldb_platform::FixturePrivateAppendSelection,
    terminal: samueldb_storage_api::PrivateDispatchCommitCoordinates,
    pair: crate::FilePair,
    length: u64,
    digest: [u8; 32],
    failed: core::cell::Cell<bool>,
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    plan_binding: Option<NativePrivateDispatchBinding<'c, 'a>>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'c, 'r, 'p, 'a> NativePrivateRowRetired<'c, 'r, 'p, 'a> {
    pub const fn terminal(&self) -> samueldb_storage_api::PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn selection(&self) -> samueldb_platform::FixturePrivateAppendSelection {
        self.selection
    }
    pub const fn pair(&self) -> crate::FilePair {
        self.pair
    }
    pub const fn length(&self) -> u64 {
        self.length
    }
    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn bytes(&self) -> &[u8] {
        self.witness.bytes()
    }
    /// Independently observe the exact previously retired original roster and
    /// full actual committed prefix under a fresh exclusive read-only lock.
    /// Retained witness checks all original physical members and no later
    /// writer or publication is implied. A changed observation stays failed.
    pub fn recheck_fresh_exclusive(
        &self,
        source: &'c samueldb_platform::CapturedFixtureRead<'r, 'p>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if self.failed.get() {
            return Err(crate::refused());
        }
        let platform = source.acquire_exclusive_observation(g)?;
        let captured = match ReadOnlyGenesisCapture::capture(source, self.pair, g) {
            Ok(captured) => captured,
            Err(e) => {
                self.failed.set(true);
                platform.release_read_checked(g)?;
                return Err(e);
            }
        };
        let targets = captured.targets.each_ref();
        let result = (|| {
            let bytes = self.witness.bytes();
            g.consume_work(u64::try_from(expected_full.len()).map_err(|_| crate::overflow())?)?;
            if bytes != expected_full
                || u64::try_from(bytes.len()).map_err(|_| crate::overflow())? != self.length
                || crate::checksum::digest(samueldb_encoding::DigestPurpose::WalObject, bytes, g)?
                    != self.digest
                || !matches!(scan_physical_details(FileKind::Wal, bytes, g)?, (PhysicalScan::Complete { bytes, frames }, Some(0x0013)) if bytes == self.length && frames.checked_sub(1) == Some(self.terminal.wal_ordinal))
            {
                return Err(crate::refused());
            }
            self.witness
                .recheck_fresh_exclusive(&platform, &targets, &captured.targets[4], g)
        })();
        let cleanup = captured
            .release_checked()
            .and(platform.release_read_checked(g));
        let result = result.and(cleanup);
        if result.is_err() {
            self.failed.set(true);
        }
        result
    }
    /// Move the exact previously retired receipt into a separately selected
    /// fresh, actual nonserving read owner. No lock-release gap after current
    /// verification. A failed conversion preserves one exact owner slot.
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    pub fn capture_next_fixture(
        slot: &mut Option<Self>,
        out: &mut Option<NativePrivateNextRead<'c, 'r, 'p, 'a>>,
        permit: &samueldb_storage_api::PrivatePlanDispositionPermit<'_, 'a>,
        source: &'c samueldb_platform::CapturedFixtureRead<'r, 'p>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if out.is_some() {
            return Err(crate::refused());
        }
        let receipt = slot.as_ref().ok_or_else(crate::refused)?;
        let binding = receipt.plan_binding.as_ref().ok_or_else(crate::refused)?;
        binding.recheck_plan_disposition(permit, g)?;
        if receipt.failed.get() || receipt.terminal != permit.terminal() {
            return Err(crate::refused());
        }
        verify_retired_row_prefix(
            receipt.witness.bytes(),
            expected_full,
            receipt.pair,
            receipt.length,
            receipt.digest,
            receipt.terminal,
            g,
        )?;
        let inspection = source.acquire_exclusive_observation(g)?;
        let Self {
            witness,
            selection,
            terminal,
            pair,
            length,
            digest,
            failed,
            plan_binding,
        } = slot.take().ok_or_else(crate::indeterminate)?;
        let observation = match witness.into_fresh_exclusive(inspection, g) {
            Ok(observation) => observation,
            Err((witness, inspection, e)) => {
                failed.set(true);
                *slot = Some(Self {
                    witness,
                    selection,
                    terminal,
                    pair,
                    length,
                    digest,
                    failed,
                    plan_binding,
                });
                inspection.release_read_checked(g)?;
                return Err(e);
            }
        };
        *out = Some(NativePrivateNextRead {
            observation,
            selection,
            terminal,
            pair,
            length,
            digest,
            failed,
            plan_binding,
        });
        out.as_ref()
            .ok_or_else(crate::indeterminate)?
            .recheck(permit, expected_full, g)?;
        Ok(())
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        #[cfg(feature = "private-staging-plan-disposition-fixture")]
        let cleanup = self
            .plan_binding
            .map_or(Ok(()), NativePrivateDispatchBinding::release_checked);
        #[cfg(feature = "private-staging-plan-disposition-fixture")]
        cleanup.and(self.witness.release_checked(g))?;
        #[cfg(not(feature = "private-staging-plan-disposition-fixture"))]
        self.witness.release_checked(g)?;
        if self.failed.get() {
            return Err(crate::indeterminate());
        }
        Ok(())
    }
}

/// Actual complete post-row bytes independently read under fresh exclusive
/// original-root observation, while the prior physical witness and exact
/// rooted current plan binding remain held. No writer conversion or dispatch.
/// ```compile_fail
/// use samueldb_storage_native::NativePrivateNextRead;
/// fn fabricate<'a>() -> NativePrivateNextRead<'a,'a,'a,'a> {
///     NativePrivateNextRead { observation: todo!(), selection: todo!(), terminal: todo!(),
///         pair: todo!(), length:0, digest:[0;32], failed:todo!(), plan_binding:None }
/// }
/// ```
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub struct NativePrivateNextRead<'c, 'r, 'p, 'a> {
    observation: samueldb_platform::FixturePrivateSuccessorObservation<'c, 'r, 'p, 'a>,
    selection: samueldb_platform::FixturePrivateAppendSelection,
    terminal: samueldb_storage_api::PrivateDispatchCommitCoordinates,
    pair: crate::FilePair,
    length: u64,
    digest: [u8; 32],
    failed: core::cell::Cell<bool>,
    plan_binding: Option<NativePrivateDispatchBinding<'c, 'a>>,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'c, 'r, 'p, 'a> NativePrivateNextRead<'c, 'r, 'p, 'a> {
    pub const fn terminal(&self) -> samueldb_storage_api::PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn selection(&self) -> samueldb_platform::FixturePrivateAppendSelection {
        self.selection
    }
    pub const fn pair(&self) -> crate::FilePair {
        self.pair
    }
    pub const fn length(&self) -> u64 {
        self.length
    }
    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn bytes(&self) -> &[u8] {
        self.observation.bytes()
    }
    pub fn recheck(
        &self,
        permit: &samueldb_storage_api::PrivatePlanDispositionPermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<&[u8]> {
        if self.failed.get() {
            return Err(crate::refused());
        }
        let result = (|| {
            let binding = self.plan_binding.as_ref().ok_or_else(crate::refused)?;
            binding.recheck_plan_disposition(permit, g)?;
            if self.terminal != permit.terminal()
                || self.selection != self.observation.selection()
                || self.length != self.observation.extent()
            {
                return Err(crate::refused());
            }
            verify_retired_row_prefix(
                self.observation.bytes(),
                expected_full,
                self.pair,
                self.length,
                self.digest,
                self.terminal,
                g,
            )?;
            self.observation.recheck(g)?;
            binding.recheck_plan_disposition(permit, g)
        })();
        if let Err(e) = result {
            self.failed.set(true);
            return Err(e);
        }
        Ok(self.observation.bytes())
    }
    /// Consume the retained genuine previous-cut observation only while the
    /// distinct new exact Core owner is current. No unlock, writable FD or
    /// effect; preflight failure keeps the original physical owner slot.
    #[cfg(feature = "private-staging-next-owner-fixture")]
    pub fn qualify_next_custody<'h>(
        slot: &mut Option<Self>,
        out: &mut Option<NativePrivateNextCustody<'c, 'r, 'p, 'h, 'a>>,
        permit: &samueldb_storage_api::PrivateNextOwnerPermit<'_, 'a>,
        host: &samueldb_storage_api::HostRootIdentity<'h, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if out.is_some() {
            return Err(crate::refused());
        }
        let stage = slot.as_ref().ok_or_else(crate::refused)?;
        let prior = stage.plan_binding.as_ref().ok_or_else(crate::refused)?;
        prior.recheck_next_predecessor(permit, g)?;
        if stage.failed.get()
            || stage.terminal != permit.terminal()
            || stage.selection != stage.observation.selection()
            || stage.length != stage.observation.extent()
            || stage.selection.dispatch_sequence != prior.child
            || !matches_prior_next_selection(stage.selection, permit)
        {
            return Err(crate::refused());
        }
        let verified = verify_retired_row_prefix(
            stage.observation.bytes(),
            expected_full,
            stage.pair,
            stage.length,
            stage.digest,
            stage.terminal,
            g,
        )
        .and_then(|()| stage.observation.recheck(g));
        if let Err(e) = verified {
            stage.failed.set(true);
            return Err(e);
        }
        let fresh = NativePrivateNextOwnerBinding::new(permit, host, stage.length, g)?;
        let next = fresh.selection;
        let Self {
            observation,
            selection,
            terminal,
            pair,
            length,
            digest,
            failed,
            plan_binding,
        } = slot.take().ok_or_else(crate::indeterminate)?;
        let custody = match observation.into_next_custody(next, g) {
            Ok(custody) => custody,
            Err((observation, e)) => {
                failed.set(true);
                *slot = Some(Self {
                    observation,
                    selection,
                    terminal,
                    pair,
                    length,
                    digest,
                    failed,
                    plan_binding,
                });
                fresh.release_checked()?;
                return Err(e);
            }
        };
        *out = Some(NativePrivateNextCustody {
            custody,
            prior_selection: selection,
            terminal,
            pair,
            length,
            digest,
            failed,
            plan_binding,
            fresh,
        });
        out.as_ref()
            .ok_or_else(crate::indeterminate)?
            .recheck(permit, expected_full, g)?;
        Ok(())
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let cleanup = self
            .plan_binding
            .map_or(Ok(()), NativePrivateDispatchBinding::release_checked);
        cleanup.and(self.observation.release_checked(g))?;
        if self.failed.get() {
            return Err(crate::indeterminate());
        }
        Ok(())
    }
}
#[cfg(feature = "private-staging-next-owner-fixture")]
fn matches_prior_next_selection(
    selection: samueldb_platform::FixturePrivateAppendSelection,
    permit: &samueldb_storage_api::PrivateNextOwnerPermit<'_, '_>,
) -> bool {
    let prior = permit.predecessor_identity();
    selection.store == prior.store_id().bytes()
        && selection.provider == prior.provider()
        && selection.qualification_generation == prior.generation()
        && selection.runtime_incarnation == prior.incarnation()
        && selection.runtime_fence == prior.incarnation()
        && selection.dispatch_sequence != 0
        && selection.request_digest == permit.previous().digest()
}

#[cfg(feature = "private-staging-next-dispatch-fixture")]
fn matches_prior_next_dispatch_selection(
    selection: samueldb_platform::FixturePrivateAppendSelection,
    permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, '_>,
) -> bool {
    let prior = permit.predecessor_identity();
    selection.store == prior.store_id().bytes()
        && selection.provider == prior.provider()
        && selection.qualification_generation == prior.generation()
        && selection.runtime_incarnation == prior.incarnation()
        && selection.runtime_fence == prior.incarnation()
        && selection.dispatch_sequence != 0
        && selection.request_digest == permit.previous().digest()
}

/// Inert rooted new owner projection and complete exact new operation
/// preimage. Separate from preceding retained identity and physical pair.
#[cfg(feature = "private-staging-next-owner-fixture")]
struct NativePrivateNextOwnerBinding<'h, 'a> {
    fresh: samueldb_storage_api::InstanceIdentity<'h, 'a>,
    selection: samueldb_platform::FixturePrivateAppendSelection,
    operation: PrivateOperationCoordinates,
    committed: u64,
    total: u64,
    first_ordinal: u64,
    lengths: [usize; 3],
    bytes: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
fn next_owner_parts<'p>(
    permit: &'p samueldb_storage_api::PrivateNextOwnerPermit<'_, '_>,
) -> [&'p [u8]; 3] {
    [
        permit.next_record(),
        permit.next().kind().as_bytes(),
        permit.next().key(),
    ]
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'h, 'a> NativePrivateNextOwnerBinding<'h, 'a> {
    fn new(
        permit: &samueldb_storage_api::PrivateNextOwnerPermit<'_, 'a>,
        host: &samueldb_storage_api::HostRootIdentity<'h, 'a>,
        offset: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        permit.validate_current()?;
        let identity = permit.identity();
        let previous = permit.predecessor_identity();
        let next = permit.next();
        if !permit.same_ledger(g)
            || identity.store_id() != previous.store_id()
            || identity.scope() != previous.scope()
            || identity.store_id() != next.store_id()
            || identity.provider() != previous.provider()
            || identity.generation() <= previous.generation()
            || identity.incarnation() <= previous.incarnation()
            || identity.instance().same_instance(previous.instance())
            || identity
                .instance()
                .same_instance(permit.original_identity().instance())
            || permit.child_sequence() == 0
            || permit.committed_count() == 0
            || permit.committed_count() >= permit.total_count()
            || next.scope() != permit.previous().scope()
            || [permit.previous(), permit.original()].iter().any(|old| {
                next.window() == old.window()
                    && next.kind() == old.kind()
                    && next.key() == old.key()
            })
        {
            return Err(crate::refused());
        }
        let fresh = identity.instance().project_to_host(host)?;
        let first_ordinal = permit
            .terminal()
            .wal_ordinal
            .checked_add(1)
            .ok_or_else(crate::overflow)?;
        let parts = next_owner_parts(permit);
        let lengths = parts.map(<[u8]>::len);
        let count = lengths
            .iter()
            .try_fold(0_usize, |n, &v| n.checked_add(v))
            .ok_or_else(crate::overflow)?;
        let count = u64::try_from(count).map_err(|_| crate::overflow())?;
        g.check_input_bytes(count)?;
        g.consume_work(count)?;
        let mut bytes = g.try_retained_vector(count)?;
        for part in parts {
            for &byte in part {
                if let Err(e) = bytes.try_push(byte) {
                    bytes.release_checked()?;
                    return Err(e);
                }
            }
        }
        if let Err(e) = permit.validate_current() {
            bytes.release_checked()?;
            return Err(e);
        }
        Ok(Self {
            fresh,
            selection: samueldb_platform::FixturePrivateAppendSelection {
                store: identity.store_id().bytes(),
                runtime_incarnation: identity.incarnation(),
                provider: identity.provider(),
                qualification_generation: identity.generation(),
                runtime_fence: identity.incarnation(),
                dispatch_sequence: permit.child_sequence(),
                request_digest: next.digest(),
                expected_offset: offset,
            },
            operation: PrivateOperationCoordinates::new(next),
            committed: permit.committed_count(),
            total: permit.total_count(),
            first_ordinal,
            lengths,
            bytes,
        })
    }
    fn recheck(
        &self,
        permit: &samueldb_storage_api::PrivateNextOwnerPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        permit.validate_current()?;
        let identity = permit.identity();
        if !permit.same_ledger(g)
            || !self.bytes.same_ledger(g)
            || !self.fresh.same_instance(identity.instance())
            || self.selection.store != identity.store_id().bytes()
            || self.selection.provider != identity.provider()
            || self.selection.qualification_generation != identity.generation()
            || self.selection.runtime_incarnation != identity.incarnation()
            || self.selection.runtime_fence != identity.incarnation()
            || self.selection.dispatch_sequence != permit.child_sequence()
            || self.selection.request_digest != permit.next().digest()
            || self.operation != PrivateOperationCoordinates::new(permit.next())
            || self.committed != permit.committed_count()
            || self.total != permit.total_count()
            || permit.terminal().wal_ordinal.checked_add(1) != Some(self.first_ordinal)
        {
            return Err(crate::refused());
        }
        self.check_next_parts(next_owner_parts(permit), g)?;
        permit.validate_current()
    }
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    fn recheck_dispatch(
        &self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        permit.validate_current()?;
        let identity = permit.identity();
        if !permit.same_ledger(g)
            || !self.bytes.same_ledger(g)
            || !self.fresh.same_instance(identity.instance())
            || self.selection.store != identity.store_id().bytes()
            || self.selection.provider != identity.provider()
            || self.selection.qualification_generation != identity.generation()
            || self.selection.runtime_incarnation != identity.incarnation()
            || self.selection.runtime_fence != identity.incarnation()
            || self.selection.dispatch_sequence != permit.child_sequence()
            || self.selection.request_digest != permit.next().digest()
            || self.operation != PrivateOperationCoordinates::new(permit.next())
            || self.committed != permit.committed_count()
            || self.total != permit.total_count()
            || permit.terminal().wal_ordinal.checked_add(1) != Some(self.first_ordinal)
        {
            return Err(crate::refused());
        }
        self.check_next_parts(
            [
                permit.next_record(),
                permit.next().kind().as_bytes(),
                permit.next().key(),
            ],
            g,
        )?;
        permit.validate_current()
    }
    fn check_next_parts(&self, parts: [&[u8]; 3], g: &mut RequestGrant<'a>) -> Result<()> {
        let mut offset = 0_usize;
        for (part, length) in parts.into_iter().zip(self.lengths) {
            let end = offset.checked_add(length).ok_or_else(crate::overflow)?;
            g.consume_work(u64::try_from(length).map_err(|_| crate::overflow())?)?;
            if self.bytes.as_slice().get(offset..end) != Some(part) {
                return Err(crate::refused());
            }
            offset = end;
        }
        if offset != self.bytes.as_slice().len() {
            return Err(crate::refused());
        }
        Ok(())
    }
    fn release_checked(self) -> Result<()> {
        self.bytes.release_checked()
    }
}

/// Exact retained same-inode physical next owner: fresh independently
/// qualified runtime lease and next operation, existing exclusive read-only
/// lock and complete prior actual committed prefix, never a write capability.
/// ```compile_fail
/// use samueldb_storage_native::NativePrivateNextCustody;
/// fn fabricate<'a>() -> NativePrivateNextCustody<'a,'a,'a,'a,'a> {
///     NativePrivateNextCustody { custody:todo!(),prior_selection:todo!(),terminal:todo!(),pair:todo!(),length:0,digest:[0;32],failed:todo!(),plan_binding:None,fresh:todo!() }
/// }
/// ```
/// ```compile_fail
/// use samueldb_storage_native::{NativePrivateNextCustody,NativePrivateWritableCustody};
/// fn no_writer<'c,'r,'p,'h,'a>(custody: NativePrivateNextCustody<'c,'r,'p,'h,'a>) -> NativePrivateWritableCustody<'c,'r,'p,'h,'a> { custody }
/// ```
#[cfg(feature = "private-staging-next-owner-fixture")]
pub struct NativePrivateNextCustody<'c, 'r, 'p, 'h, 'a> {
    custody: samueldb_platform::FixturePrivateNextCustody<'c, 'r, 'p, 'a>,
    prior_selection: samueldb_platform::FixturePrivateAppendSelection,
    terminal: samueldb_storage_api::PrivateDispatchCommitCoordinates,
    pair: crate::FilePair,
    length: u64,
    digest: [u8; 32],
    failed: core::cell::Cell<bool>,
    plan_binding: Option<NativePrivateDispatchBinding<'c, 'a>>,
    fresh: NativePrivateNextOwnerBinding<'h, 'a>,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'c, 'r, 'p, 'h, 'a> NativePrivateNextCustody<'c, 'r, 'p, 'h, 'a> {
    pub const fn terminal(&self) -> samueldb_storage_api::PrivateDispatchCommitCoordinates {
        self.terminal
    }
    pub const fn prior_selection(&self) -> samueldb_platform::FixturePrivateAppendSelection {
        self.prior_selection
    }
    pub const fn selection(&self) -> samueldb_platform::FixturePrivateAppendSelection {
        self.fresh.selection
    }
    pub const fn pair(&self) -> crate::FilePair {
        self.pair
    }
    pub const fn length(&self) -> u64 {
        self.length
    }
    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub const fn first_ordinal(&self) -> u64 {
        self.fresh.first_ordinal
    }
    pub fn bytes(&self) -> &[u8] {
        self.custody.bytes()
    }
    pub fn recheck(
        &self,
        permit: &samueldb_storage_api::PrivateNextOwnerPermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<&[u8]> {
        if self.failed.get() {
            return Err(crate::refused());
        }
        let result = (|| {
            let prior = self.plan_binding.as_ref().ok_or_else(crate::refused)?;
            prior.recheck_next_predecessor(permit, g)?;
            self.fresh.recheck(permit, g)?;
            if self.terminal != permit.terminal()
                || !matches_prior_next_selection(self.prior_selection, permit)
                || self.prior_selection.dispatch_sequence != prior.child
                || self.prior_selection != self.custody.prior_selection()
                || self.fresh.selection != self.custody.selection()
                || self.length != self.custody.extent()
                || self.fresh.selection.expected_offset != self.length
            {
                return Err(crate::refused());
            }
            verify_retired_row_prefix(
                self.custody.bytes(),
                expected_full,
                self.pair,
                self.length,
                self.digest,
                self.terminal,
                g,
            )?;
            self.custody.recheck(self.fresh.selection, g)?;
            prior.recheck_next_predecessor(permit, g)?;
            self.fresh.recheck(permit, g)
        })();
        if let Err(e) = result {
            self.failed.set(true);
            return Err(e);
        }
        Ok(self.custody.bytes())
    }
    /// Independently recheck the actual full retained previous image under
    /// the genuine fresh Prepared dispatch permit before semantic planning.
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    pub fn recheck_next_dispatch_prepared(
        &self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<&[u8]> {
        if permit.phase() != samueldb_storage_api::PrivateNextDispatchPhase::Prepared {
            return Err(crate::refused());
        }
        let prior = self.plan_binding.as_ref().ok_or_else(crate::refused)?;
        prior.recheck_next_dispatch_predecessor(permit, g)?;
        self.fresh.recheck_dispatch(permit, g)?;
        if self.failed.get()
            || self.terminal != permit.terminal()
            || !matches_prior_next_dispatch_selection(self.prior_selection, permit)
            || self.prior_selection.dispatch_sequence != prior.child
            || self.prior_selection != self.custody.prior_selection()
            || self.fresh.selection != self.custody.selection()
            || self.length != self.custody.extent()
            || self.fresh.selection.expected_offset != self.length
        {
            return Err(crate::refused());
        }
        let verified = verify_retired_row_prefix(
            self.custody.bytes(),
            expected_full,
            self.pair,
            self.length,
            self.digest,
            self.terminal,
            g,
        )
        .and_then(|()| self.custody.recheck(self.fresh.selection, g));
        if let Err(e) = verified {
            self.failed.set(true);
            return Err(e);
        }
        prior.recheck_next_dispatch_predecessor(permit, g)?;
        self.fresh.recheck_dispatch(permit, g)?;
        Ok(self.custody.bytes())
    }
    /// Real provider-only same-inode next append preparation. The exact old
    /// exclusive read lock is carried across adoption; no write in Prepared.
    /// Original custody remains in its slot on preflight/adoption failure.
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    pub fn prepare_next_append(
        slot: &mut Option<Self>,
        out: &mut Option<NativePrivateNextWalAppend<'c, 'r, 'p, 'h, 'a>>,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        prefix: &[u8],
        suffix: &[u8],
        expected_terminal_ordinal: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if out.is_some()
            || permit.phase() != samueldb_storage_api::PrivateNextDispatchPhase::Prepared
        {
            return Err(crate::refused());
        }
        let stage = slot.as_ref().ok_or_else(crate::refused)?;
        stage.recheck_next_dispatch_prepared(permit, prefix, g)?;
        verify_private_suffix(
            suffix,
            stage.fresh.first_ordinal,
            expected_terminal_ordinal,
            g,
        )?;
        let end = stage
            .length
            .checked_add(u64::try_from(suffix.len()).map_err(|_| crate::overflow())?)
            .ok_or_else(crate::overflow)?;
        let lineage = permit.lineage();
        let Self {
            custody,
            prior_selection,
            terminal,
            pair,
            length,
            digest,
            failed,
            plan_binding,
            fresh,
        } = slot.take().ok_or_else(crate::indeterminate)?;
        let platform = match custody.prepare_next_append(fresh.selection, suffix, g) {
            Ok(platform) => platform,
            Err((custody, e)) => {
                failed.set(true);
                *slot = Some(Self {
                    custody,
                    prior_selection,
                    terminal,
                    pair,
                    length,
                    digest,
                    failed,
                    plan_binding,
                    fresh,
                });
                return Err(e);
            }
        };
        *out = Some(NativePrivateNextWalAppend {
            platform,
            prior_selection,
            terminal,
            pair,
            length,
            digest,
            failed,
            plan_binding,
            fresh,
            lineage,
            end,
            terminal_ordinal: expected_terminal_ordinal,
            readback: None,
            confirmed: false,
        });
        let stage = out.as_ref().ok_or_else(crate::indeterminate)?;
        if let Err(e) = stage.check_binding(permit, g) {
            stage.failed.set(true);
            return Err(e);
        }
        Ok(())
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let cleanup = self
            .plan_binding
            .map_or(Ok(()), NativePrivateDispatchBinding::release_checked)
            .and(self.fresh.release_checked());
        if let Err(e) = cleanup {
            // No affirmative physical disposition on failed dependent owner
            // settlement. The exact Core claim remains unresolved.
            self.custody.release_unresolved_checked(g)?;
            return Err(e);
        }
        if self.failed.get() {
            self.custody.release_unresolved_checked(g)?;
            return Err(crate::indeterminate());
        }
        self.custody.release_checked(g)
    }
}

/// One separately selected actual next same-WAL append, no ordinary or
/// third operation authority. The existing original lock is retained while
/// the independently qualified fresh dispatch owner uses one exact suffix.
/// ```compile_fail
/// use samueldb_storage_native::NativePrivateNextWalAppend;
/// fn forge<'a>()->NativePrivateNextWalAppend<'a,'a,'a,'a,'a>{
/// NativePrivateNextWalAppend{platform:todo!(),prior_selection:todo!(),terminal:todo!(),pair:todo!(),length:0,digest:[0;32],failed:todo!(),plan_binding:None,fresh:todo!(),lineage:todo!(),end:0,terminal_ordinal:0,readback:None,confirmed:false}
/// }
/// ```
/// ```compile_fail
/// use samueldb_storage_native::{NativePrivateNextWalAppend, NativePrivateWritableCustody};
/// fn no_general_writer<'c,'r,'p,'h,'a>(stage: NativePrivateNextWalAppend<'c,'r,'p,'h,'a>) -> NativePrivateWritableCustody<'c,'r,'p,'h,'a> { stage }
/// ```
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub struct NativePrivateNextWalAppend<'c, 'r, 'p, 'h, 'a> {
    platform: samueldb_platform::FixturePrivateNextWalAppend<'c, 'r, 'p, 'a>,
    prior_selection: samueldb_platform::FixturePrivateAppendSelection,
    terminal: samueldb_storage_api::PrivateDispatchCommitCoordinates,
    pair: crate::FilePair,
    length: u64,
    digest: [u8; 32],
    failed: core::cell::Cell<bool>,
    plan_binding: Option<NativePrivateDispatchBinding<'c, 'a>>,
    fresh: NativePrivateNextOwnerBinding<'h, 'a>,
    lineage: samueldb_resource::AttemptLineage<'a>,
    end: u64,
    terminal_ordinal: u64,
    readback: Option<samueldb_platform::ByteBuffer<'a>>,
    confirmed: bool,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'a> NativePrivateNextWalAppend<'_, '_, '_, '_, 'a> {
    pub fn possible_submission(&self) -> bool {
        self.platform.possible_submission()
    }
    pub const fn end(&self) -> u64 {
        self.end
    }
    pub const fn terminal_ordinal(&self) -> u64 {
        self.terminal_ordinal
    }
    fn check_binding(
        &self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if self.failed.get() || !self.lineage.matches_grant(g) {
            return Err(crate::refused());
        }
        let prior = self.plan_binding.as_ref().ok_or_else(crate::refused)?;
        prior.recheck_next_dispatch_predecessor(permit, g)?;
        self.fresh.recheck_dispatch(permit, g)?;
        if self.terminal != permit.terminal()
            || !matches_prior_next_dispatch_selection(self.prior_selection, permit)
            || self.prior_selection.dispatch_sequence != prior.child
            || self.fresh.selection != self.platform.selection()
            || self.fresh.selection.expected_offset != self.length
        {
            return Err(crate::refused());
        }
        permit.validate_current()
    }
    fn check_pending(
        &self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let result =
            if permit.phase() != samueldb_storage_api::PrivateNextDispatchPhase::DispatchPending {
                Err(crate::refused())
            } else {
                self.check_binding(permit, g)
            };
        if result.is_err()
            && (self.possible_submission()
                || permit.phase()
                    == samueldb_storage_api::PrivateNextDispatchPhase::DispatchPending)
        {
            self.failed.set(true);
        }
        result
    }
    pub fn append_once(
        &mut self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_pending(permit, g)?;
        let result = self
            .platform
            .append_once(self.fresh.selection, g)
            .and_then(|()| self.check_pending(permit, g));
        if result.is_err() {
            self.failed.set(true);
        }
        result
    }
    pub fn barrier(
        &mut self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_pending(permit, g)?;
        let result = self
            .platform
            .barrier(self.fresh.selection, g)
            .and_then(|()| self.check_pending(permit, g));
        if result.is_err() {
            self.failed.set(true);
        }
        result
    }
    pub fn readback(
        &mut self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<&[u8]> {
        self.check_pending(permit, g)?;
        if self.readback.is_some() {
            self.failed.set(true);
            return Err(crate::refused());
        }
        let read = match self.platform.readback(self.fresh.selection, g) {
            Ok(read) => read,
            Err(e) => {
                self.failed.set(true);
                return Err(e);
            }
        };
        let checked = (|| {
            self.check_pending(permit, g)?;
            let bytes = read.as_slice();
            let prior = bytes
                .get(..usize::try_from(self.length).map_err(|_| crate::overflow())?)
                .ok_or_else(crate::refused)?;
            // Platform independently confirms exact original prefix bytes;
            // Native checks its prior digest, pair, complete Commit and ordinal.
            verify_retired_row_prefix(
                prior,
                prior,
                self.pair,
                self.length,
                self.digest,
                self.terminal,
                g,
            )?;
            if u64::try_from(bytes.len()).map_err(|_| crate::overflow())? != self.end
                || !matches!(scan_physical_details(FileKind::Wal,bytes,g)?,(PhysicalScan::Complete{bytes,frames},Some(0x0013)) if bytes==self.end && frames.checked_sub(1)==Some(self.terminal_ordinal))
            {
                return Err(crate::refused());
            }
            Ok(())
        })();
        self.readback = Some(read);
        if let Err(e) = checked {
            self.failed.set(true);
            return Err(e);
        }
        self.actual_readback()
    }
    fn actual_readback(&self) -> Result<&[u8]> {
        self.readback
            .as_ref()
            .map(|v| v.as_slice())
            .ok_or_else(crate::indeterminate)
    }
    /// Recheck returned exact physical backing against independently expected
    /// full bytes after independent typed semantic replay; no public receipt.
    pub fn recheck_confirmed(
        &mut self,
        permit: &samueldb_storage_api::PrivateNextDispatchPermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let result = (|| {
            self.check_pending(permit, g)?;
            let read = self.readback.as_ref().ok_or_else(crate::indeterminate)?;
            g.consume_work(u64::try_from(expected_full.len()).map_err(|_| crate::overflow())?)?;
            if read.as_slice() != expected_full {
                return Err(crate::refused());
            }
            self.platform
                .recheck_confirmed_image(self.fresh.selection, read, g)?;
            self.check_pending(permit, g)
        })();
        if result.is_err() {
            self.failed.set(true);
        } else {
            self.confirmed = true;
        }
        result
    }
    /// Checked disposal is not a semantic completion. Any possible effect
    /// lacking exact confirmed replay recheck or dependent cleanup success
    /// takes explicitly unresolved physical disposal, never positive release.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let unresolved = self.failed.get() || (self.possible_submission() && !self.confirmed);
        let mut cleanup = Ok(());
        if let Some(read) = self.readback {
            cleanup = cleanup.and(read.into_charged().release_checked());
        }
        cleanup = cleanup
            .and(
                self.plan_binding
                    .map_or(Ok(()), NativePrivateDispatchBinding::release_checked),
            )
            .and(self.fresh.release_checked());
        if let Err(e) = cleanup {
            self.platform.release_unresolved_checked(g)?;
            return Err(e);
        }
        if unresolved {
            self.platform.release_unresolved_checked(g)?;
            return Err(crate::indeterminate());
        }
        self.platform.release_checked(g)
    }
}

#[cfg(feature = "private-staging-plan-disposition-fixture")]
fn verify_retired_row_prefix(
    bytes: &[u8],
    expected: &[u8],
    pair: crate::FilePair,
    length: u64,
    digest: [u8; 32],
    terminal: samueldb_storage_api::PrivateDispatchCommitCoordinates,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    g.consume_work(u64::try_from(expected.len()).map_err(|_| crate::overflow())?)?;
    if bytes != expected
        || u64::try_from(bytes.len()).map_err(|_| crate::overflow())? != length
        || terminal.wal_writer != pair.writer
        || terminal.wal_object != pair.object
        || crate::checksum::digest(samueldb_encoding::DigestPurpose::WalObject, bytes, g)? != digest
        || !matches!(scan_physical_details(FileKind::Wal,bytes,g)?,(PhysicalScan::Complete{bytes,frames},Some(0x0013)) if bytes==length && frames.checked_sub(1)==Some(terminal.wal_ordinal))
    {
        return Err(crate::refused());
    }
    let header = samueldb_encoding::verify_f1_header(
        FileKind::Wal,
        bytes.get(..64).ok_or_else(crate::refused)?,
        g,
        &AtomicBool::new(false),
    )?;
    if header.writer != pair.writer || header.object != pair.object {
        return Err(crate::refused());
    }
    Ok(())
}

#[cfg(feature = "private-staging-dispatch-fixture")]
fn verify_private_suffix(
    suffix: &[u8],
    first: u64,
    expected_last: u64,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    let mut at = 0_usize;
    let mut ordinal = first;
    let mut mutations = 0_u64;
    let cancel = AtomicBool::new(false);
    let n = u64::try_from(suffix.len()).map_err(|_| crate::overflow())?;
    g.check_input_bytes(n)?;
    while at < suffix.len() {
        let remaining = suffix.get(at..).ok_or_else(crate::invalid)?;
        let header = remaining.get(..16).ok_or_else(crate::invalid)?;
        let length = u32::from_le_bytes(header[4..8].try_into().map_err(|_| crate::invalid())?);
        let extent = usize::try_from(length)
            .map_err(|_| crate::overflow())?
            .checked_add(20)
            .ok_or_else(crate::overflow)?;
        let frame = samueldb_encoding::verify_f1_frame(
            FileKind::Wal,
            ordinal,
            remaining.get(..extent).ok_or_else(crate::invalid)?,
            g,
            &cancel,
        )?;
        let next = at.checked_add(extent).ok_or_else(crate::overflow)?;
        if ordinal == first {
            if frame.kind() != 0x0010 {
                return Err(crate::refused());
            }
        } else if next == suffix.len() {
            if frame.kind() != 0x0013 || mutations == 0 || ordinal != expected_last {
                return Err(crate::refused());
            }
            return Ok(());
        } else {
            if frame.kind() != 0x0011 {
                return Err(crate::refused());
            }
            mutations = mutations.checked_add(1).ok_or_else(crate::overflow)?;
        }
        ordinal = ordinal.checked_add(1).ok_or_else(crate::overflow)?;
        at = next;
    }
    Err(crate::refused())
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'c, 'r, 'p, 'h, 'a> NativePrivateWritableCustody<'c, 'r, 'p, 'h, 'a> {
    /// Precharge exactly one canonical selected suffix before dispatch.
    /// Only structural frames/continuity here; Transaction owns typed intent.
    pub fn prepare_private_append(
        self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        prefix: &[u8],
        suffix: &[u8],
        expected_terminal_ordinal: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativePrivateWalAppend<'c, 'r, 'p, 'h, 'a>> {
        let checked = (|| {
            self.recheck(permit, g)?;
            if permit.phase() != samueldb_storage_api::PrivateDispatchPhase::Prepared
                || prefix != self.members[3].bytes()
            {
                return Err(crate::refused());
            }
            let prior = self.drained.prior_append().ok_or_else(crate::refused)?;
            let first = prior
                .last_ordinal()
                .checked_add(1)
                .ok_or_else(crate::overflow)?;
            verify_private_suffix(suffix, first, expected_terminal_ordinal, g)?;
            let end = self
                .drained
                .length()
                .checked_add(u64::try_from(suffix.len()).map_err(|_| crate::overflow())?)
                .ok_or_else(crate::overflow)?;
            let selection = samueldb_platform::FixturePrivateAppendSelection {
                store: permit.identity().store_id().bytes(),
                runtime_incarnation: permit.identity().incarnation(),
                provider: permit.identity().provider(),
                qualification_generation: permit.identity().generation(),
                // The fresh instance's nonreused incarnation identifies its
                // private append session; not an ordinary Platform fence.
                runtime_fence: permit.identity().incarnation(),
                dispatch_sequence: permit.child_sequence(),
                request_digest: permit.next().digest(),
                expected_offset: self.drained.length(),
            };
            Ok((selection, end))
        })();
        let (selection, end) = match checked {
            Ok(v) => v,
            Err(e) => {
                self.release_checked(g)?;
                return Err(e);
            }
        };
        let Self {
            platform,
            captured,
            members,
            drained,
            disposed,
            binding,
            ..
        } = self;
        let targets = captured.targets.each_ref();
        let observed = members.each_ref();
        let evidence = samueldb_platform::FixtureAppendEvidence {
            targets: &targets,
            members: &observed,
            original: &captured.targets[4],
            prior: drained.prior_wal,
            actual: &members[3],
            exact: prefix,
        };
        let platform = match platform.prepare_append(evidence, selection, suffix, g) {
            Ok(stage) => stage,
            Err((platform, e)) => {
                let mut cleanup = Ok(());
                for member in members {
                    cleanup = cleanup.and(member.release_checked());
                }
                cleanup = cleanup
                    .and(captured.release_checked())
                    .and(binding.release_checked());
                cleanup.and(platform.release_checked(g))?;
                return Err(e);
            }
        };
        Ok(NativePrivateWalAppend {
            platform,
            captured,
            members,
            drained,
            disposed,
            binding,
            selection,
            end,
            terminal_ordinal: expected_terminal_ordinal,
            readback: None,
            failed: false,
        })
    }
}

/// One actual selected private suffix scope. The complete original observed
/// prefix remains retained independently of the actual resulting readback.
/// No ordinary writer, arbitrary offset, second effect or public result.
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct NativePrivateWalAppend<'c, 'r, 'p, 'h, 'a> {
    platform: samueldb_platform::FixturePrivateWalAppend<'c, 'r, 'p, 'a>,
    captured: ReadOnlyGenesisCapture<'c, 'r, 'p, 'a>,
    members: [samueldb_platform::FixtureReadMember<'c, 'r, 'p, 'a>; 4],
    drained: crate::NativeSourceDrained,
    disposed: NativePrivateReadDisposed,
    binding: NativePrivateDispatchBinding<'h, 'a>,
    selection: samueldb_platform::FixturePrivateAppendSelection,
    end: u64,
    terminal_ordinal: u64,
    readback: Option<samueldb_platform::ByteBuffer<'a>>,
    failed: bool,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'c, 'r, 'p, 'h, 'a> NativePrivateWalAppend<'c, 'r, 'p, 'h, 'a> {
    pub fn possible_submission(&self) -> bool {
        self.platform.possible_submission()
    }
    pub const fn end(&self) -> u64 {
        self.end
    }
    pub const fn terminal_ordinal(&self) -> u64 {
        self.terminal_ordinal
    }
    fn validate(
        &self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if self.failed
            || permit.phase() != samueldb_storage_api::PrivateDispatchPhase::DispatchPending
            || !self.disposed.matches_drained(&self.drained)
        {
            return Err(crate::refused());
        }
        self.binding.recheck(permit, g)
    }
    pub fn append_once(
        &mut self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if let Err(e) = self.validate(permit, g) {
            if self.platform.possible_submission()
                || permit.phase() == samueldb_storage_api::PrivateDispatchPhase::DispatchPending
            {
                self.failed = true;
            }
            return Err(e);
        }
        let targets = self.captured.targets.each_ref();
        let observed = self.members.each_ref();
        let evidence = samueldb_platform::FixtureAppendEvidence {
            targets: &targets,
            members: &observed,
            original: &self.captured.targets[4],
            prior: self.drained.prior_wal,
            actual: &self.members[3],
            exact: self.members[3].bytes(),
        };
        let result = self
            .platform
            .append_once(self.selection, evidence, g)
            .and_then(|()| self.binding.recheck(permit, g));
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    pub fn barrier(
        &mut self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if let Err(e) = self.validate(permit, g) {
            if self.platform.possible_submission()
                || permit.phase() == samueldb_storage_api::PrivateDispatchPhase::DispatchPending
            {
                self.failed = true;
            }
            return Err(e);
        }
        let targets = self.captured.targets.each_ref();
        let observed = self.members.each_ref();
        let evidence = samueldb_platform::FixtureAppendEvidence {
            targets: &targets,
            members: &observed,
            original: &self.captured.targets[4],
            prior: self.drained.prior_wal,
            actual: &self.members[3],
            exact: self.members[3].bytes(),
        };
        let result = self
            .platform
            .barrier(self.selection, evidence, g)
            .and_then(|()| self.binding.recheck(permit, g));
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    /// Actual fresh full readback after separately successful physical
    /// barrier; retained by exact original selected owner. No semantic result.
    pub fn readback(
        &mut self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<&[u8]> {
        if let Err(e) = self.validate(permit, g) {
            if self.platform.possible_submission()
                || permit.phase() == samueldb_storage_api::PrivateDispatchPhase::DispatchPending
            {
                self.failed = true;
            }
            return Err(e);
        }
        if self.readback.is_some() {
            return Err(crate::refused());
        }
        let targets = self.captured.targets.each_ref();
        let observed = self.members.each_ref();
        let evidence = samueldb_platform::FixtureAppendEvidence {
            targets: &targets,
            members: &observed,
            original: &self.captured.targets[4],
            prior: self.drained.prior_wal,
            actual: &self.members[3],
            exact: self.members[3].bytes(),
        };
        let read = match self.platform.readback(self.selection, evidence, g) {
            Ok(read) => read,
            Err(e) => {
                self.failed = true;
                return Err(e);
            }
        };
        let checked=self.binding.recheck(permit,g).and_then(|()|{
            let expected_frames=self.terminal_ordinal.checked_add(1).ok_or_else(crate::overflow)?;
            if u64::try_from(read.as_slice().len()).map_err(|_|crate::overflow())?!=self.end
                || !matches!(scan_physical(FileKind::Wal,read.as_slice(),g)?,PhysicalScan::Complete{bytes,frames} if bytes==self.end && frames==expected_frames) {
                return Err(crate::refused());
            }
            Ok(())
        });
        self.readback = Some(read);
        if let Err(e) = checked {
            self.failed = true;
            return Err(e);
        }
        self.actual_readback()
    }
    fn actual_readback(&self) -> Result<&[u8]> {
        self.readback
            .as_ref()
            .map(|v| v.as_slice())
            .ok_or_else(crate::indeterminate)
    }
    /// Recheck actual same-FD full image after independent semantic replay
    /// against independently expected full bytes. No owner settlement.
    pub fn recheck_confirmed(
        &mut self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let result = (|| {
            self.validate(permit, g)?;
            let bytes = self.actual_readback()?;
            g.consume_work(u64::try_from(expected_full.len()).map_err(|_| crate::overflow())?)?;
            if bytes != expected_full {
                return Err(crate::refused());
            }
            let targets = self.captured.targets.each_ref();
            let observed = self.members.each_ref();
            let evidence = samueldb_platform::FixtureAppendEvidence {
                targets: &targets,
                members: &observed,
                original: &self.captured.targets[4],
                prior: self.drained.prior_wal,
                actual: &self.members[3],
                exact: self.members[3].bytes(),
            };
            self.platform
                .recheck_confirmed(self.selection, evidence, g)?;
            self.binding.recheck(permit, g)
        })();
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    /// Actual exact post-outcome physical recovery observation. The original
    /// private append owner still holds its original exclusive lock and exact
    /// returned readback backing. No dispatch or additional effect follows.
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    pub fn recheck_post_stage(
        &mut self,
        permit: &samueldb_storage_api::PrivatePostStagePermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<&[u8]> {
        let result = (|| {
            self.binding.recheck_post_stage(permit, g)?;
            let terminal = permit.terminal();
            let pair = self.drained.pair();
            let read = self.readback.as_ref().ok_or_else(crate::indeterminate)?;
            g.consume_work(u64::try_from(expected_full.len()).map_err(|_| crate::overflow())?)?;
            if self.failed
                || !self.disposed.matches_drained(&self.drained)
                || terminal.wal_writer != pair.writer
                || terminal.wal_object != pair.object
                || terminal.wal_ordinal != self.terminal_ordinal
                || terminal.effect_count == 0
                || self.binding.terminal.position.checked_add(1) != Some(terminal.position)
                || self
                    .binding
                    .terminal
                    .wal_ordinal
                    .checked_add(terminal.effect_count)
                    .and_then(|v| v.checked_add(2))
                    != Some(terminal.wal_ordinal)
                || u64::try_from(expected_full.len()).map_err(|_| crate::overflow())? != self.end
                || read.as_slice() != expected_full
            {
                return Err(crate::refused());
            }
            let targets = self.captured.targets.each_ref();
            let observed = self.members.each_ref();
            let evidence = samueldb_platform::FixtureAppendEvidence {
                targets: &targets,
                members: &observed,
                original: &self.captured.targets[4],
                prior: self.drained.prior_wal,
                actual: &self.members[3],
                exact: self.members[3].bytes(),
            };
            self.platform
                .recheck_confirmed_image(self.selection, evidence, read, g)?;
            self.binding.recheck_post_stage(permit, g)
        })();
        if let Err(e) = result {
            self.failed = true;
            return Err(e);
        }
        self.actual_readback()
    }

    /// Consume the exact physically confirmed private row owner only during
    /// the distinct current retirement phase. Preflight failures retain the
    /// original owner slot; no ordinary lock or writer permission is issued.
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    pub fn retire_confirmed(
        slot: &mut Option<Self>,
        held: &mut Option<NativePrivateRowRetirementHeld<'c, 'r, 'p, 'a>>,
        permit: &samueldb_storage_api::PrivatePostStagePermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<NativePrivateRowRetired<'c, 'r, 'p, 'a>> {
        #[cfg(feature = "private-staging-plan-disposition-fixture")]
        {
            Self::retire_confirmed_inner(slot, held, permit, expected_full, g, |_, _| Ok(None))
        }
        #[cfg(not(feature = "private-staging-plan-disposition-fixture"))]
        {
            Self::retire_confirmed_inner(slot, held, permit, expected_full, g)
        }
    }
    /// Separately selected exact retirement retaining an independent inert
    /// plan binding before the original owner and its dependent backing are
    /// disposed. Old row retirement alone never qualifies this new path.
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    pub fn retire_confirmed_for_plan(
        slot: &mut Option<Self>,
        held: &mut Option<NativePrivateRowRetirementHeld<'c, 'r, 'p, 'a>>,
        permit: &samueldb_storage_api::PrivatePostStagePermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<NativePrivateRowRetired<'c, 'r, 'p, 'a>>
    where
        'h: 'c,
    {
        Self::retire_confirmed_inner(slot, held, permit, expected_full, g, |stage, g| {
            stage.binding.retain_plan_binding(g).map(Some)
        })
    }
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    fn retire_confirmed_inner(
        slot: &mut Option<Self>,
        held: &mut Option<NativePrivateRowRetirementHeld<'c, 'r, 'p, 'a>>,
        permit: &samueldb_storage_api::PrivatePostStagePermit<'_, 'a>,
        expected_full: &[u8],
        g: &mut RequestGrant<'a>,
        #[cfg(feature = "private-staging-plan-disposition-fixture")] prepare_plan: impl FnOnce(
            &Self,
            &mut RequestGrant<'a>,
        )
            -> Result<
            Option<NativePrivateDispatchBinding<'c, 'a>>,
        >,
    ) -> Result<NativePrivateRowRetired<'c, 'r, 'p, 'a>> {
        if held.is_some()
            || permit.phase() != samueldb_storage_api::PrivatePostStagePhase::Retirement
        {
            return Err(crate::refused());
        }
        let stage = slot.as_mut().ok_or_else(crate::refused)?;
        let bytes = stage.recheck_post_stage(permit, expected_full, g)?;
        let digest =
            crate::checksum::digest(samueldb_encoding::DigestPurpose::WalObject, bytes, g)?;
        #[cfg(feature = "private-staging-plan-disposition-fixture")]
        let plan_binding = prepare_plan(stage, g)?;
        let targets = stage.captured.targets.each_ref();
        let observed = stage.members.each_ref();
        let evidence = samueldb_platform::FixtureAppendEvidence {
            targets: &targets,
            members: &observed,
            original: &stage.captured.targets[4],
            prior: stage.drained.prior_wal,
            actual: &stage.members[3],
            exact: stage.members[3].bytes(),
        };
        let read = stage.readback.take().ok_or_else(crate::indeterminate)?;
        let witness =
            match stage
                .platform
                .retain_post_append_witness(stage.selection, evidence, read, g)
            {
                Ok(witness) => witness,
                Err((read, e)) => {
                    stage.readback = Some(read);
                    stage.failed = true;
                    #[cfg(feature = "private-staging-plan-disposition-fixture")]
                    if let Some(binding) = plan_binding {
                        binding.release_checked()?;
                    }
                    return Err(e);
                }
            };
        let stage = slot.take().ok_or_else(crate::indeterminate)?;
        let NativePrivateWalAppend {
            platform,
            captured,
            members,
            drained,
            binding,
            selection,
            end,
            ..
        } = stage;
        let mut cleanup = Ok(());
        for member in members {
            cleanup = cleanup.and(member.release_checked());
        }
        cleanup = cleanup
            .and(captured.release_checked())
            .and(binding.release_checked());
        let terminal = permit.terminal();
        if let Err(e) = cleanup {
            // Do not qualify affirmative physical retirement after failed
            // dependency settlement. Preserve exact actual W and original
            // selected identity in caller-owned unresolved custody.
            *held = Some(NativePrivateRowRetirementHeld {
                witness,
                terminal,
                digest,
            });
            #[cfg(feature = "private-staging-plan-disposition-fixture")]
            let plan_cleanup =
                plan_binding.map_or(Ok(()), NativePrivateDispatchBinding::release_checked);
            #[cfg(feature = "private-staging-plan-disposition-fixture")]
            plan_cleanup.and(platform.release_unresolved_checked(g))?;
            #[cfg(not(feature = "private-staging-plan-disposition-fixture"))]
            platform.release_unresolved_checked(g)?;
            return Err(e);
        }
        if let Err(e) = platform
            .release_retired_checked(&witness, g)
            .and_then(|()| permit.validate_current())
        {
            *held = Some(NativePrivateRowRetirementHeld {
                witness,
                terminal,
                digest,
            });
            #[cfg(feature = "private-staging-plan-disposition-fixture")]
            if let Some(binding) = plan_binding {
                binding.release_checked()?;
            }
            return Err(e);
        }
        Ok(NativePrivateRowRetired {
            witness,
            selection,
            terminal,
            pair: drained.pair(),
            length: end,
            digest,
            failed: core::cell::Cell::new(false),
            #[cfg(feature = "private-staging-plan-disposition-fixture")]
            plan_binding,
        })
    }

    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let mut cleanup = Ok(());
        if let Some(read) = self.readback {
            cleanup = cleanup.and(read.into_charged().release_checked());
        }
        for member in self.members {
            cleanup = cleanup.and(member.release_checked());
        }
        cleanup = cleanup
            .and(self.captured.release_checked())
            .and(self.binding.release_checked());
        cleanup.and(self.platform.release_checked(g))?;
        if self.failed {
            return Err(crate::indeterminate());
        }
        Ok(())
    }
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'a> NativePrivateWritableCustody<'_, '_, '_, '_, 'a> {
    pub fn original_drain(&self) -> &crate::NativeSourceDrained {
        &self.drained
    }
    pub fn recheck(
        &self,
        permit: &samueldb_storage_api::PrivateDispatchPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if self.failed.get() {
            return Err(crate::refused());
        }
        let checked = (|| {
            self.binding.recheck(permit, g)?;
            if !self.disposed.matches_drained(&self.drained) {
                return Err(crate::refused());
            }
            let targets = self.captured.targets.each_ref();
            let observed = self.members.each_ref();
            self.platform.recheck(
                samueldb_platform::FixtureAppendEvidence {
                    targets: &targets,
                    members: &observed,
                    original: &self.captured.targets[4],
                    prior: self.drained.prior_wal,
                    actual: &self.members[3],
                    exact: self.members[3].bytes(),
                },
                g,
            )?;
            self.binding.recheck(permit, g)
        })();
        if checked.is_err() {
            self.failed.set(true);
        }
        checked
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let mut cleanup = Ok(());
        for member in self.members {
            cleanup = cleanup.and(member.release_checked());
        }
        cleanup = cleanup
            .and(self.captured.release_checked())
            .and(self.binding.release_checked());
        cleanup.and(self.platform.release_checked(g))?;
        if self.failed.get() {
            return Err(crate::indeterminate());
        }
        Ok(())
    }
}

/// Move-only original-bound shared-read evidence. The exact inspection
/// cannot be consumed while this evidence is borrowed by a replay owner.
/// No public construction or semantic result.
/// ```compile_fail
/// fn forge<'s,'c,'r,'p,'a>() -> samueldb_storage_native::NativeDrainedRead<'s,'c,'r,'p,'a> {
///     samueldb_storage_native::NativeDrainedRead { source: todo!(), drained: todo!(), exact: todo!() }
/// }
/// ```
/// ```compile_fail
/// fn no_early_release<'c,'r,'p,'a>(
///     source: samueldb_storage_native::ReadOnlyGenesisInspection<'c,'r,'p,'a>,
///     drained: &samueldb_storage_native::NativeSourceDrained,
///     expected: &[u8], g: &mut samueldb_resource::RequestGrant<'a>,
/// ) {
///     let proof = source.capture_drained_fixture(drained, expected, g).unwrap();
///     source.release_checked().unwrap();
///     proof.recheck(g).unwrap();
/// }
/// ```
#[cfg(feature = "d1c-process-crash-verify")]
pub struct NativeDrainedRead<'s, 'c, 'r, 'p, 'a> {
    source: &'s ReadOnlyGenesisInspection<'c, 'r, 'p, 'a>,
    drained: &'s crate::NativeSourceDrained,
    exact: &'s [u8],
}
/// Borrowed bytes only; not authority or a replay/terminal proof. Each field
/// is an actual retained observation, never the independently expected input.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct NativeDrainedReadView<'s> {
    meta: &'s [u8],
    current: &'s [u8],
    manifest: &'s [u8],
    active: &'s [u8],
}
#[cfg(feature = "d1c-process-crash-verify")]
impl NativeDrainedReadView<'_> {
    pub fn store_meta_bytes(&self) -> &[u8] {
        self.meta
    }
    pub fn current_descriptor_bytes(&self) -> &[u8] {
        self.current
    }
    pub fn manifest_bytes(&self) -> &[u8] {
        self.manifest
    }
    pub fn active_bytes(&self) -> &[u8] {
        self.active
    }
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'a> NativeDrainedRead<'_, '_, '_, '_, 'a> {
    /// Recheck before and after independent semantic replay; any failure
    /// latches the original inspection, including future captures over it.
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        let checked = self
            .source
            .verify_drained_fixture(self.drained, self.exact, g);
        if checked.is_err() {
            self.source.drained_failed.set(true);
        }
        checked
    }
    /// An independently observed equal physical copy or another receipt
    /// cannot stand in for the exact borrowed inspection/receipt pair.
    pub fn check_exact_source(
        &self,
        source: &ReadOnlyGenesisInspection<'_, '_, '_, 'a>,
        drained: &crate::NativeSourceDrained,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !core::ptr::eq(
            core::ptr::from_ref(self.source).cast::<()>(),
            core::ptr::from_ref(source).cast::<()>(),
        ) || !core::ptr::eq(self.drained, drained)
        {
            return Err(crate::refused());
        }
        self.recheck(g)
    }
    /// Complete current genesis namespace membership, including absence.
    /// Refuse extra physical names and retain sticky original refusal.
    pub fn recheck_complete_inventory(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.recheck(g)?;
        let targets = self.source.captured.targets.each_ref();
        let checked = self
            .source
            .platform
            .recheck_exact_captured_roster(&targets, g)
            .and_then(|()| self.recheck(g));
        if checked.is_err() {
            self.source.drained_failed.set(true);
        }
        checked
    }
    /// Actual four physical slices under complete current inventory.
    pub fn read_complete_inventory(
        &self,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeDrainedReadView<'_>> {
        self.recheck_complete_inventory(g)?;
        self.read(g)
    }
    pub fn read(&self, g: &mut RequestGrant<'a>) -> Result<NativeDrainedReadView<'_>> {
        self.recheck(g)?;
        Ok(NativeDrainedReadView {
            meta: self.source.store_meta_bytes(),
            current: self.source.current_descriptor_bytes(),
            manifest: self.source.manifest_bytes(),
            active: self.source.active_bytes(),
        })
    }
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
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    h1_archive: Option<FixtureH1Member<'a>>,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
struct FixtureH1Member<'a> {
    member: samueldb_platform::ExistingMember<'a>,
    raw_digest: [u8; 32],
    length: u64,
}
// These are Native file-role checks only. Backup owns the B1 wire grammar,
// archive footer and semantic state. A supplied payload must be a disjoint
// slice of the actual retained archive allocation, not an equal copied value.
#[cfg(feature = "historical-diagnostic-drain-fixture")]
fn check_detached_b1_roster(
    archive: &[u8],
    roster: &[samueldb_platform::RestoreLayoutMember<'_>],
    meta: crate::StoreMeta,
    selected: crate::CurrentDescriptor,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    use samueldb_platform::RestoreLayoutName as Role;
    let start = archive.as_ptr().addr();
    let end = start
        .checked_add(archive.len())
        .ok_or_else(crate::overflow)?;
    let mut prior_end = start;
    for member in roster {
        g.consume_work(1)?;
        let at = member.bytes.as_ptr().addr();
        let next = at
            .checked_add(member.bytes.len())
            .ok_or_else(crate::overflow)?;
        if member.bytes.is_empty() || at < prior_end || next > end {
            return Err(crate::refused());
        }
        if !archive
            .get(at - start..next - start)
            .is_some_and(|original| core::ptr::eq(original, member.bytes))
        {
            return Err(crate::refused());
        }
        prior_end = next;
    }
    if roster.len() < 4
        || roster[0].name != Role::StoreMeta
        || roster[1].name != Role::Current(selected.slot())
        || meta.store != selected.store
    {
        return Err(crate::refused());
    }
    crate::StoreMeta::verify(meta, roster[0].bytes, g)?;
    if crate::CurrentDescriptor::verify(meta.store, selected.slot(), roster[1].bytes, g)?
        != selected
    {
        return Err(crate::refused());
    }
    let manifest_name = crate::PhysicalName::manifest(selected.generation);
    if roster[2].name != Role::Member(manifest_name.name()?) {
        return Err(crate::refused());
    }
    let manifest = crate::verify_manifest(selected, roster[2].bytes, g)?;
    let count = manifest
        .object_count()
        .checked_add(4)
        .ok_or_else(crate::overflow)?;
    if count != roster.len() {
        return Err(crate::refused());
    }
    let active = manifest.active();
    let active_name = crate::PhysicalName::wal(active)?;
    let last = &roster[count - 1];
    if last.name != Role::Member(active_name.name()?) || last.bytes.len() != 64 {
        return Err(crate::refused());
    }
    let header =
        samueldb_encoding::verify_f1_header(FileKind::Wal, last.bytes, g, &AtomicBool::new(false))?;
    if header.writer != active.writer || header.object != active.object {
        return Err(crate::refused());
    }
    for object in manifest.objects() {
        let name = member_name(object)?;
        let mut found = false;
        for candidate in &roster[3..count - 1] {
            g.consume_work(1)?;
            if candidate.name == Role::Member(name.name()?) {
                if found {
                    return Err(crate::refused());
                }
                crate::verify_immutable(object, candidate.bytes, g)?;
                found = true;
            }
        }
        if !found {
            return Err(crate::refused());
        }
    }
    Ok(())
}

/// Physical detached local archive fixture, independently pinned raw digest.
/// It never enrolls an archived StoreID as a live database identity.
#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub struct NativeDetachedB1<'p, 'a> {
    source: samueldb_platform::DetachedArchiveFixture<'p, 'a>,
    raw_digest: [u8; 32],
    lineage: samueldb_resource::AttemptLineage<'a>,
    failed: AtomicBool,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'p, 'a> NativeDetachedB1<'p, 'a> {
    pub fn provision(
        path: &'p std::path::Path,
        expected: &'p [u8],
        expected_raw: [u8; 32],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !lineage.matches_grant(g)
            || crate::checksum::digest(samueldb_encoding::DigestPurpose::Raw, expected, g)?
                != expected_raw
        {
            return Err(crate::refused());
        }
        let source =
            samueldb_platform::DetachedArchiveFixture::provision(path, expected, lineage, g)?;
        let retained = Self {
            source,
            raw_digest: expected_raw,
            lineage,
            failed: AtomicBool::new(false),
        };
        if let Err(e) = retained.archive_bytes(g) {
            retained.release_checked(g)?;
            return Err(e);
        }
        Ok(retained)
    }
    pub fn archive_bytes(&self, g: &mut RequestGrant<'a>) -> Result<&[u8]> {
        if !self.lineage.matches_grant(g) || self.failed.load(core::sync::atomic::Ordering::Acquire)
        {
            return Err(crate::refused());
        }
        let checked = (|| {
            let bytes = self.source.bytes(g)?;
            if crate::checksum::digest(samueldb_encoding::DigestPurpose::Raw, bytes, g)?
                != self.raw_digest
            {
                return Err(crate::refused());
            }
            self.source.recheck(g)?;
            Ok(bytes)
        })();
        if checked.is_err() {
            self.failed
                .store(true, core::sync::atomic::Ordering::Release);
        }
        checked
    }
    /// Finish only the original completed transient read after the borrowed
    /// semantic observations have ended. The exact archive file, its charged
    /// bytes and exclusive cooperative anchor remain owned as retention.
    /// This provider marker does not assert physical handle closure.
    pub fn retain_after_transient_read(
        self,
        g: &mut RequestGrant<'a>,
        provider_charge: samueldb_resource::DiagnosticDrainCharge<'a>,
        retention_charge: samueldb_resource::DiagnosticDrainCharge<'a>,
    ) -> Result<(
        NativeRetainedDetachedB1<'p, 'a>,
        samueldb_resource::DiagnosticDrainSettled<'a>,
    )> {
        if !self.lineage.matches_grant(g)
            || !provider_charge.matches_attempt(g)
            || !retention_charge.matches_attempt(g)
        {
            return Err(crate::refused());
        }
        // Moving the original owner requires every earlier archive-byte
        // borrow to end. This reopens and rereads the original fixed file;
        // no transient path-read descriptor escapes that check.
        if let Err(e) = self.archive_bytes(g) {
            self.release_checked(g)?;
            return Err(e);
        }
        let settled = match provider_charge.finish_local() {
            Ok(marker) => marker,
            Err(e) => {
                self.release_checked(g)?;
                return Err(e);
            }
        };
        Ok((
            NativeRetainedDetachedB1 {
                source: self,
                retention_charge,
            },
            settled,
        ))
    }

    pub fn materialize_readonly_layout<'s>(
        &'s self,
        path: &'s std::path::Path,
        roster: &'s [samueldb_platform::RestoreLayoutMember<'s>],
        meta: crate::StoreMeta,
        selected: crate::CurrentDescriptor,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeDetachedB1Layout<'s, 'p, 'a>> {
        if !lineage.matches_grant(g) || !self.lineage.matches_grant(g) {
            return Err(crate::refused());
        }
        check_detached_b1_roster(self.archive_bytes(g)?, roster, meta, selected, g)?;
        let target = self
            .source
            .materialize_readonly_layout(path, roster, lineage, g)?;
        let layout = NativeDetachedB1Layout {
            source: self,
            roster,
            meta,
            selected,
            target,
            lineage,
            failed: AtomicBool::new(false),
        };
        if let Err(e) = layout.recheck(g) {
            layout.release_checked(g)?;
            return Err(e);
        }
        Ok(layout)
    }
    #[allow(clippy::result_large_err)]
    pub fn try_release_checked(
        self,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<Result<()>, Self> {
        if !self.lineage.matches_grant(g) {
            return Err(self);
        }
        let checked = self.archive_bytes(g).map(|_| ());
        let Self {
            source,
            raw_digest,
            lineage,
            failed,
        } = self;
        match source.try_release_checked(g) {
            Ok(released) => Ok(checked.and(released)),
            Err(source) => Err(Self {
                source,
                raw_digest,
                lineage,
                failed,
            }),
        }
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        match self.try_release_checked(g) {
            Ok(r) => r,
            Err(owner) => owner.source.release_checked(g),
        }
    }
}

/// Move-owned original physical archive retained through a selected
/// diagnostic terminal. No archive-byte access or ordinary open conversion
/// is exposed once transient observation is settled.
#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub struct NativeRetainedDetachedB1<'p, 'a> {
    source: NativeDetachedB1<'p, 'a>,
    retention_charge: samueldb_resource::DiagnosticDrainCharge<'a>,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'a> NativeRetainedDetachedB1<'_, 'a> {
    pub fn retention_charge(&self) -> &samueldb_resource::DiagnosticDrainCharge<'a> {
        &self.retention_charge
    }

    /// Recheck original file, exact charged readback, digest and namespace
    /// under the still-held original cooperative lock.
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.retention_charge.matches_attempt(g) {
            return Err(crate::refused());
        }
        self.source.archive_bytes(g).map(|_| ())
    }

    /// Only the original postterminal dispatch may dispose the actual
    /// physical archive owner and settle its independently retained charge.
    /// Failed/abandoned disposal cannot produce a positive marker.
    pub fn release_checked(
        self,
        g: &mut RequestGrant<'a>,
        permit: &mut samueldb_storage_api::HistoryFixtureRetentionRelease<'_, '_, 'a>,
    ) -> Result<samueldb_resource::DiagnosticDrainSettled<'a>> {
        self.recheck(g)?;
        permit.validate_charge(&self.retention_charge, g)?;
        let Self {
            source,
            retention_charge,
        } = self;
        source.release_checked(g)?;
        retention_charge.finish_local()
    }
}

/// Separate detached selected-only target. Neither source nor target can
/// become an ordinary Native writer or qualify a writable source incarnation.
/// ```compile_fail
/// fn promote<'s,'p,'a>(x: samueldb_storage_native::NativeDetachedB1Layout<'s,'p,'a>)
///     -> samueldb_storage_native::NativeFence<'s,'p,'a> { x.into() }
/// ```
#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub struct NativeDetachedB1Layout<'s, 'p, 'a> {
    source: &'s NativeDetachedB1<'p, 'a>,
    roster: &'s [samueldb_platform::RestoreLayoutMember<'s>],
    meta: crate::StoreMeta,
    selected: crate::CurrentDescriptor,
    target: samueldb_platform::ReadonlyRestoreLayout<'s, 's, 'p, 'a>,
    lineage: samueldb_resource::AttemptLineage<'a>,
    failed: AtomicBool,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'s, 'p, 'a> NativeDetachedB1Layout<'s, 'p, 'a> {
    pub fn member_count(&self) -> u64 {
        self.target.member_count()
    }
    pub fn name(&self, index: u64) -> Option<samueldb_platform::RestoreLayoutName<'_>> {
        self.target.name(index)
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_grant(g) || self.failed.load(core::sync::atomic::Ordering::Acquire)
        {
            return Err(crate::refused());
        }
        let checked = (|| {
            check_detached_b1_roster(
                self.source.archive_bytes(g)?,
                self.roster,
                self.meta,
                self.selected,
                g,
            )?;
            self.target.recheck(g)?;
            self.source.archive_bytes(g).map(|_| ())
        })();
        if checked.is_err() {
            self.failed
                .store(true, core::sync::atomic::Ordering::Release);
        }
        checked
    }
    pub fn read_member(
        &self,
        index: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<samueldb_platform::ByteBuffer<'a>> {
        self.recheck(g)?;
        let bytes = match self.target.read_member(index, g) {
            Ok(bytes) => bytes,
            Err(e) => {
                self.failed
                    .store(true, core::sync::atomic::Ordering::Release);
                return Err(e);
            }
        };
        if let Err(e) = self.source.archive_bytes(g) {
            self.failed
                .store(true, core::sync::atomic::Ordering::Release);
            bytes.into_charged().release_checked()?;
            return Err(e);
        }
        Ok(bytes)
    }
    #[allow(clippy::result_large_err)]
    pub fn try_release_checked(
        self,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<Result<()>, Self> {
        if !self.lineage.matches_grant(g) {
            return Err(self);
        }
        let checked = self.recheck(g);
        let Self {
            source,
            roster,
            meta,
            selected,
            target,
            lineage,
            failed,
        } = self;
        match target.try_release_checked(g) {
            Ok(released) => Ok(checked.and(released)),
            Err(target) => Err(Self {
                source,
                roster,
                meta,
                selected,
                target,
                lineage,
                failed,
            }),
        }
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        match self.try_release_checked(g) {
            Ok(r) => r,
            Err(owner) => owner.target.release_checked(g),
        }
    }
}

/// Fresh disjoint selected-only B1 inspection layout. The verified original
/// retained source, exact expected roster and actual new Platform namespace
/// stay borrowed/owned. This has no conversion to NativeFence or ordinary
/// ReopenInspection and does not assign a new store, incarnation or writer.
/// ```compile_fail
/// fn as_writer<'s,'r,'p,'a>(layout: samueldb_storage_native::NativeReadonlyB1Layout<'s,'r,'p,'a>)
///     -> samueldb_storage_native::NativeFence<'r,'p,'a> {
///     layout.into()
/// }
/// ```
#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub struct NativeReadonlyB1Layout<'s, 'r, 'p, 'a> {
    source: &'s ReopenInspection<'r, 'p, 'a>,
    roster: &'s [samueldb_platform::RestoreLayoutMember<'s>],
    target: samueldb_platform::ReadonlyRestoreLayout<'s, 'r, 'p, 'a>,
    lineage: samueldb_resource::AttemptLineage<'a>,
    failed: AtomicBool,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'s, 'r, 'p, 'a> NativeReadonlyB1Layout<'s, 'r, 'p, 'a> {
    pub fn member_count(&self) -> u64 {
        self.target.member_count()
    }
    pub fn name(&self, index: u64) -> Option<samueldb_platform::RestoreLayoutName<'_>> {
        self.target.name(index)
    }
    /// Recheck actual original source and complete fresh private target.
    /// This is not authentication of an archived StoreID as target authority.
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_grant(g) || self.failed.load(core::sync::atomic::Ordering::Acquire)
        {
            return Err(crate::refused());
        }
        let checked = (|| {
            self.source.check_readonly_b1_roster(self.roster, g)?;
            self.target.recheck(g)?;
            self.source.recheck(g)
        })();
        if checked.is_err() {
            self.failed
                .store(true, core::sync::atomic::Ordering::Release);
        }
        checked
    }
    /// Independently read this actual retained target member into a fresh
    /// charged output. Two calls retain separate owner-qualified buffers.
    pub fn read_member(
        &self,
        index: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<samueldb_platform::ByteBuffer<'a>> {
        self.recheck(g)?;
        let bytes = match self.target.read_member(index, g) {
            Ok(bytes) => bytes,
            Err(e) => {
                self.failed
                    .store(true, core::sync::atomic::Ordering::Release);
                return Err(e);
            }
        };
        if let Err(e) = self.source.recheck(g) {
            self.failed
                .store(true, core::sync::atomic::Ordering::Release);
            bytes.into_charged().release_checked()?;
            return Err(e);
        }
        Ok(bytes)
    }
    /// Foreign attempt leaves the original owner intact. An authorized failed
    /// comparison still disposes known local target ownership, no promotion.
    #[allow(clippy::result_large_err)]
    pub fn try_release_checked(
        self,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<Result<()>, Self> {
        if !self.lineage.matches_grant(g) {
            return Err(self);
        }
        let checked = self.recheck(g);
        let Self {
            source,
            roster,
            target,
            lineage,
            failed,
        } = self;
        match target.try_release_checked(g) {
            Ok(released) => Ok(checked.and(released)),
            Err(target) => Err(Self {
                source,
                roster,
                target,
                lineage,
                failed,
            }),
        }
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        match self.try_release_checked(g) {
            Ok(result) => result,
            Err(original) => original.target.release_checked(g),
        }
    }
}

/// Expected first archived sealed member facts, not physical or semantic proof.
#[cfg(feature = "historical-diagnostic-drain-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeSealedTailExpected {
    pub pair: crate::FilePair,
    pub previous_digest: [u8; 32],
    pub last_commit: u64,
    pub sealed_digest: [u8; 32],
}
/// Exact original closed fixture active file observed as the expected archive
/// tail. This is a borrowed physical comparison, not proof of logical WAL
/// semantics, source ownership, permanent seal or live writer exclusion after
/// releasing the original cooperative fence.
/// ```compile_fail
/// fn forge<'s,'r,'p,'a>() -> samueldb_storage_native::NativeSealedTail<'s,'r,'p,'a> {
///     samueldb_storage_native::NativeSealedTail { source: todo!(), expected: todo!() }
/// }
/// ```
#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub struct NativeSealedTail<'s, 'r, 'p, 'a> {
    source: &'s ReopenInspection<'r, 'p, 'a>,
    expected: NativeSealedTailExpected,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'s, 'r, 'p, 'a> NativeSealedTail<'s, 'r, 'p, 'a> {
    /// Inspect only the exact original retained owner, never an equivalent
    /// independently acquired root or reconstructed descriptor.
    pub fn check_exact_source(
        &self,
        source: &ReopenInspection<'_, '_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !core::ptr::eq(
            core::ptr::from_ref(self.source).cast::<()>(),
            core::ptr::from_ref(source).cast::<()>(),
        ) {
            return Err(crate::refused());
        }
        self.source
            .check_sealed_active_fixture(self.source.active.bytes(), self.expected, g)
    }
    pub fn bytes(&self, g: &mut RequestGrant<'a>) -> Result<&[u8]> {
        self.check_exact_source(self.source, g)?;
        Ok(self.source.active.bytes())
    }
}
/// Inert, non-forgeable identity of one retained concrete Native inspection.
/// Its Resource ticket distinguishes separately acquired or identically
/// described inspections. It does not hold or grant physical authority.
pub struct NativeReadDrainIdentity<'a> {
    root: samueldb_platform::RootWitness,
    custody: samueldb_resource::BufferCustody<'a>,
    media: samueldb_storage_api::MediaTuple,
    selected: crate::CurrentDescriptor,
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    h1_identity: Option<([u8; 32], u64)>,
}
/// Evidence of one local checked disposal sequence, not an OS close status,
/// restored root, write permission, production drain, or receipt. Move-only.
/// ```compile_fail
/// fn forge<'i, 'a>(v: &'i samueldb_storage_native::NativeReadDrainIdentity<'a>)
///     -> samueldb_storage_native::NativeReadDrained<'i, 'a> {
///     samueldb_storage_native::NativeReadDrained { original: v }
/// }
/// ```
pub struct NativeReadDrained<'i, 'a> {
    original: &'i NativeReadDrainIdentity<'a>,
}
impl<'a> NativeReadDrained<'_, 'a> {
    pub fn matches(&self, original: &NativeReadDrainIdentity<'a>) -> bool {
        core::ptr::eq(self.original, original)
    }
}
/// Original concrete Native read member custody has been disposed, while
/// the exact original cooperative exclusive Platform lock and separate
/// Resource retention obligation remain held. No member-byte read interface,
/// replacement fence, write capability or public authority is exposed.
/// ```compile_fail
/// fn forge<'r,'p,'i,'a>() -> samueldb_storage_native::NativeRetainedRead<'r,'p,'i,'a> {
///     samueldb_storage_native::NativeRetainedRead {
///         platform: todo!(), original: todo!(), retention_charge: todo!()
///     }
/// }
/// ```
#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub struct NativeRetainedRead<'r, 'p, 'i, 'a> {
    platform: samueldb_platform::ReadRetention<'r, 'p>,
    original: &'i NativeReadDrainIdentity<'a>,
    retention_charge: samueldb_resource::DiagnosticDrainCharge<'a>,
}
#[cfg(feature = "historical-diagnostic-drain-fixture")]
impl<'i, 'a> NativeRetainedRead<'_, '_, 'i, 'a> {
    pub fn matches(&self, original: &NativeReadDrainIdentity<'a>) -> bool {
        core::ptr::eq(self.original, original)
    }
    /// Borrow the still-owned exact retention marker for the Core final gate.
    /// No marker transfer, disposal or authority is available through this reference.
    pub fn retention_charge(&self) -> &samueldb_resource::DiagnosticDrainCharge<'a> {
        &self.retention_charge
    }
    /// Recheck actual retained original root/anchor/parent identities and the
    /// still-exclusive cooperative lock, not member bytes after their drain.
    pub fn recheck(
        &self,
        original: &NativeReadDrainIdentity<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.matches(original) || !self.retention_charge.matches_attempt(g) {
            return Err(crate::refused());
        }
        self.platform.recheck(self.original.root, g)
    }
    /// Only the exact Core postterminal dispatch permit can release the
    /// actual retained local lock and settle its independent charge.
    /// Failed or abandoned retention never emits a positive marker.
    pub fn release_checked(
        self,
        original: &NativeReadDrainIdentity<'a>,
        g: &mut RequestGrant<'a>,
        permit: &mut samueldb_storage_api::HistoryFixtureRetentionRelease<'_, '_, 'a>,
    ) -> Result<(
        NativeReadDrained<'i, 'a>,
        samueldb_resource::DiagnosticDrainSettled<'a>,
    )> {
        self.recheck(original, g)?;
        permit.validate_charge(&self.retention_charge, g)?;
        let Self {
            platform,
            original,
            retention_charge,
        } = self;
        platform.release_checked(original.root, g)?;
        let settled = retention_charge.finish_local()?;
        Ok((NativeReadDrained { original }, settled))
    }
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
    if let Err(e) = crate::verify_manifest(d, m.bytes(), g) {
        m.release_checked()?;
        return Err(e);
    }
    Ok(m)
}
// Read-only stage custody. A failed validation is not unresolved physical
// write custody. Dispose each independent retained member explicitly, even
// when an earlier accounting release fails; report the cleanup failure.
type Member<'a> = samueldb_platform::ExistingMember<'a>;
type Members<'a> = samueldb_resource::ChargedBuffer<'a, Vec<Member<'a>>>;
struct InspectionStage<'a> {
    meta_member: Member<'a>,
    slots: [Option<Member<'a>>; 2],
    older_manifest: Option<Member<'a>>,
    selected_manifest: Option<Member<'a>>,
    required: Option<Members<'a>>,
    active: Option<Member<'a>>,
}
impl InspectionStage<'_> {
    fn release_checked(self) -> Result<()> {
        let mut r = self.meta_member.release_checked();
        for m in self
            .slots
            .into_iter()
            .chain([self.older_manifest, self.selected_manifest, self.active])
            .flatten()
        {
            r = r.and(m.release_checked());
        }
        if let Some(m) = self.required {
            r = r.and(drain_members(m));
        }
        r
    }
}

// Exact staged rotation readback custody. Each initialized member remains
// independently disposable on any fallible return; possible immutable writes
// are not undone or inferred absent by disposing their read observations.
#[derive(Default)]
struct RotationReadStage<'a> {
    inventory: Option<Members<'a>>,
    new_active: Option<Member<'a>>,
    new_manifest: Option<Member<'a>>,
    possible_submission: bool,
}
impl RotationReadStage<'_> {
    fn release_checked(self) -> Result<()> {
        let mut released = Ok(());
        for member in [self.new_active, self.new_manifest].into_iter().flatten() {
            released = released.and(member.release_checked());
        }
        if let Some(inventory) = self.inventory {
            released = released.and(drain_members(inventory));
        }
        released
    }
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
        if let Err(e) = crate::StoreMeta::verify(meta, meta_member.bytes(), g) {
            // This is a proved read-only bootstrap refusal: no writer or
            // unresolved write was admitted. Dispose exact retained input.
            meta_member.release_checked()?;
            return Err(e);
        }
        let mut stage = InspectionStage {
            meta_member,
            slots: [None, None],
            older_manifest: None,
            selected_manifest: None,
            required: None,
            active: None,
        };
        let checked = (|| {
            stage.slots[0] = platform.inspect_slot(samueldb_platform::Slot::A, g)?;
            stage.slots[1] = platform.inspect_slot(samueldb_platform::Slot::B, g)?;
            let da = checked_descriptor(meta, samueldb_platform::Slot::A, &stage.slots[0], g)?;
            let db = checked_descriptor(meta, samueldb_platform::Slot::B, &stage.slots[1], g)?;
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
            stage.older_manifest = older
                .map(|d| manifest_member(&mut platform, d, g))
                .transpose()?;
            stage.selected_manifest = Some(manifest_member(&mut platform, selected, g)?);
            let selected_member = stage
                .selected_manifest
                .as_ref()
                .ok_or_else(crate::indeterminate)?;
            let view = crate::verify_manifest(selected, selected_member.bytes(), g)?;
            if let Some(old) = older {
                if view.parent_digest() != old.digest {
                    return Err(crate::refused());
                }
            }
            stage.required = Some(g.try_retained_vector(
                u64::try_from(view.object_count()).map_err(|_| crate::overflow())?,
            )?);
            let required = stage.required.as_mut().ok_or_else(crate::indeterminate)?;
            for obj in view.objects() {
                g.consume_work(1)?;
                let n = member_name(obj)?;
                let m = required_member(&mut platform, n.name()?, g)?;
                if let Err(e) = crate::verify_immutable(obj, m.bytes(), g) {
                    m.release_checked()?;
                    return Err(e);
                }
                if let Err(m) = required.try_push_owned(m) {
                    m.release_checked()?;
                    return Err(crate::overflow());
                }
            }
            let active_pair = view.active();
            let n = crate::PhysicalName::wal(active_pair)?;
            stage.active = Some(required_member(&mut platform, n.name()?, g)?);
            let active = stage.active.as_ref().ok_or_else(crate::indeterminate)?;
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
            // Re-establish exact original membership under the retained fence.
            platform.recheck_existing(&stage.meta_member, g)?;
            for (slot, member) in [samueldb_platform::Slot::A, samueldb_platform::Slot::B]
                .into_iter()
                .zip(&stage.slots)
            {
                if let Some(m) = member {
                    platform.recheck_existing(m, g)?;
                } else {
                    platform.recheck_absent_slot(slot, g)?;
                }
            }
            if let Some(m) = &stage.older_manifest {
                platform.recheck_existing(m, g)?;
            }
            platform.recheck_existing(selected_member, g)?;
            for m in required.as_slice() {
                platform.recheck_existing(m, g)?;
            }
            platform.recheck_existing(active, g)?;
            Ok((selected, active_pair, active_scan))
        })();
        match checked {
            Err(e) => {
                stage.release_checked()?;
                Err(e)
            }
            Ok((selected, active_pair, active_scan)) => {
                let InspectionStage {
                    meta_member,
                    slots,
                    older_manifest,
                    selected_manifest,
                    required,
                    active,
                } = stage;
                // A complete successful stage necessarily has all three
                // initialized. Defensive missing-state refusal still settles
                // every available independent observation.
                match (selected_manifest, required, active) {
                    (Some(selected_manifest), Some(required), Some(active)) => Ok(Self {
                        platform,
                        media,
                        meta,
                        selected,
                        meta_member,
                        slots,
                        older_manifest,
                        selected_manifest,
                        required,
                        active,
                        active_pair,
                        active_scan,
                        #[cfg(feature = "historical-diagnostic-drain-fixture")]
                        h1_archive: None,
                    }),
                    (selected_manifest, required, active) => {
                        InspectionStage {
                            meta_member,
                            slots,
                            older_manifest,
                            selected_manifest,
                            required,
                            active,
                        }
                        .release_checked()?;
                        Err(crate::indeterminate())
                    }
                }
            }
        }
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
        // Recheck work belongs to the same retained resource ledger, never
        // an arbitrary external ledger with numerically equal budget.
        if !self.required.same_ledger(g) {
            return Err(crate::refused());
        }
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
        self.platform.recheck_existing(&self.active, g)?;
        #[cfg(feature = "historical-diagnostic-drain-fixture")]
        if let Some(archive) = &self.h1_archive {
            self.platform.recheck_existing(&archive.member, g)?;
        }
        Ok(())
    }
    /// Prove physical exact equality between this original closed fixture's
    /// actual active WAL and the independently expected first archived member.
    /// The original exclusive lock remains held through the borrowed result.
    /// Does not append End, rotate, truncate, authenticate history or activate
    /// a writer. In particular a header-only B1 current observation refuses.
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    pub fn capture_sealed_active_fixture<'s>(
        &'s self,
        expected_first_member: &[u8],
        expected: NativeSealedTailExpected,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeSealedTail<'s, 'r, 'p, 'a>> {
        self.check_sealed_active_fixture(expected_first_member, expected, g)?;
        Ok(NativeSealedTail {
            source: self,
            expected,
        })
    }
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    fn check_sealed_active_fixture(
        &self,
        expected_first_member: &[u8],
        expected: NativeSealedTailExpected,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.recheck(g)?;
        let manifest = crate::verify_manifest(self.selected, self.selected_manifest.bytes(), g)?;
        let PhysicalScan::Complete { bytes, frames } = self.active_scan else {
            return Err(crate::indeterminate());
        };
        let actual = self.active.bytes();
        let length = u64::try_from(expected_first_member.len()).map_err(|_| crate::overflow())?;
        g.check_input_bytes(length)?;
        g.consume_work(length)?;
        if expected.pair != self.active_pair
            || expected.previous_digest != manifest.active_previous()
            || expected.last_commit < manifest.checkpoint_position()
            || bytes != length
            || expected_first_member != actual
            || crate::checksum::digest(samueldb_encoding::DigestPurpose::WalObject, actual, g)?
                != expected.sealed_digest
        {
            return Err(crate::refused());
        }
        check_seal_shape(
            actual,
            frames,
            expected.last_commit,
            expected.previous_digest,
            g,
        )?;
        self.recheck(g)
    }
    /// Independently check the physical portion of a frozen local source
    /// cut against its actual retained owner and exact current journal.
    /// This is not exclusion, semantic recovery, a drain or a live seal.
    #[cfg(feature = "relocation-authority-fixture")]
    pub fn verify_relocation_closed_source_fixture(
        &self,
        authority: &samueldb_platform::LocalAuthorityGuard<'_, '_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        use samueldb_storage_api::{RelocationPhase, RelocationRecord};
        authority.recheck_effect_root(&self.platform, g)?;
        self.recheck(g)?;
        let record = RelocationRecord::decode(authority.bytes(), g)?;
        let plan = match record.phase() {
            RelocationPhase::FrozenSource(plan)
            | RelocationPhase::NoWriter(plan)
            | RelocationPhase::TargetPrepared(plan, _) => plan,
            _ => return Err(crate::refused()),
        };
        let cut = plan.cut;
        let old = crate::verify_manifest(self.selected, self.manifest_bytes(), g)?;
        let PhysicalScan::Complete { frames, .. } = self.active_scan else {
            return Err(crate::indeterminate());
        };
        if record.generation() != authority.generation()
            || record.store().0 != self.media.store
            || !authority.matches_source(self.platform.root_witness())
            || plan.source.root.0 != self.platform.relocation_root_identity()
            || plan.target.root.0 != authority.target_identity()
            || plan.source.provider != self.media.provider
            || plan.source.writer.0 != self.active_pair.writer
            || cut.manifest_generation != self.selected.generation
            || cut.manifest_digest != self.selected.digest
            || cut.frontier < old.checkpoint_position()
            || cut.catalog_epoch != old.catalog_epoch()
            || cut.policy_epoch != old.policy_epoch()
            || cut.coverage_writer.0 != self.active_pair.writer
            || cut.coverage_object != self.active_pair.object
            || cut.coverage_ordinal.checked_add(1) != Some(frames)
            || crate::checksum::digest(
                samueldb_encoding::DigestPurpose::WalObject,
                self.active_bytes(),
                g,
            )? != cut.sealed_tail
        {
            return Err(crate::refused());
        }
        check_seal_shape(
            self.active_bytes(),
            frames,
            cut.frontier,
            old.active_previous(),
            g,
        )?;
        self.recheck(g)?;
        authority.recheck_effect_root(&self.platform, g)
    }
    /// Create exactly one fixed private fixture archive member under the
    /// retained original cooperative fence, never adopting an existing
    /// path. Actual bytes and read handle become part of this inspection.
    /// The independent Backup owner must still validate H1 and its B1 binding.
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    pub fn enroll_h1_archive_fixture(
        &mut self,
        original_bytes: &[u8],
        expected_raw: [u8; 32],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.recheck(g)?;
        if self.h1_archive.is_some() || original_bytes.is_empty() {
            return Err(crate::refused());
        }
        let length = u64::try_from(original_bytes.len()).map_err(|_| crate::overflow())?;
        if crate::checksum::digest(samueldb_encoding::DigestPurpose::Raw, original_bytes, g)?
            != expected_raw
        {
            return Err(crate::refused());
        }
        let name = samueldb_platform::Name::immutable(
            samueldb_platform::Parent::Data,
            "fixture-h1-archive",
        )?;
        // Existing source material is never admitted simply because equal
        // bytes exist at the fixed name; a new exclusive creation is required.
        if let Some(existing) = self.platform.inspect_existing(name, g)? {
            existing.release_checked()?;
            return Err(crate::refused());
        }
        let mut member = None;
        let checked = (|| {
            let receipt = self.platform.create_immutable(name, original_bytes, g)?;
            self.platform.observe(&receipt, g)?;
            member = Some(required_member(&mut self.platform, name, g)?);
            let held = member.as_ref().ok_or_else(crate::indeterminate)?;
            let actual = held.bytes();
            g.consume_work(length)?;
            if actual != original_bytes
                || u64::try_from(actual.len()).map_err(|_| crate::overflow())? != length
                || crate::checksum::digest(samueldb_encoding::DigestPurpose::Raw, actual, g)?
                    != expected_raw
            {
                return Err(crate::refused());
            }
            self.recheck(g)?;
            self.platform.recheck_existing(held, g)
        })();
        if let Err(e) = checked {
            self.platform.fence_unresolved();
            if let Some(member) = member {
                member.release_checked()?;
            }
            return Err(e);
        }
        let Some(member) = member else {
            self.platform.fence_unresolved();
            return Err(crate::indeterminate());
        };
        self.h1_archive = Some(FixtureH1Member {
            member,
            raw_digest: expected_raw,
            length,
        });
        Ok(())
    }
    /// Borrow the exact retained physical fixture member only after original
    /// full source recheck. No archive semantic evidence is minted here.
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    pub fn h1_archive_bytes(&self, g: &mut RequestGrant<'a>) -> Result<&[u8]> {
        self.recheck(g)?;
        Ok(self
            .h1_archive
            .as_ref()
            .ok_or_else(crate::indeterminate)?
            .member
            .bytes())
    }
    /// Validate every exact selected B1 role, derived from the actual
    /// retained source's verified manifest and physical owner bytes. The
    /// caller's roster order is preserved for Backup's canonical B1 order;
    /// Native checks its exact bijection and never interprets archive paths.
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    fn check_readonly_b1_roster(
        &self,
        roster: &[samueldb_platform::RestoreLayoutMember<'_>],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        use samueldb_platform::RestoreLayoutName as Role;
        self.recheck(g)?;
        if self.active.bytes().len() != 64
            || !matches!(
                self.active_scan,
                PhysicalScan::Complete {
                    bytes: 64,
                    frames: 0
                }
            )
        {
            return Err(crate::refused());
        }
        let manifest = crate::verify_manifest(self.selected, self.selected_manifest.bytes(), g)?;
        let count = manifest
            .object_count()
            .checked_add(4)
            .ok_or_else(crate::overflow)?;
        if roster.len() != count || self.required.as_slice().len() != manifest.object_count() {
            return Err(crate::refused());
        }
        let selected_slot = self.selected.slot();
        let slot_index = if selected_slot == samueldb_platform::Slot::A {
            0
        } else {
            1
        };
        let current = self.slots[slot_index]
            .as_ref()
            .ok_or_else(crate::indeterminate)?;
        let manifest_name = crate::PhysicalName::manifest(self.selected.generation);
        let active_name = crate::PhysicalName::wal(self.active_pair)?;
        let fixed = [
            (0, Role::StoreMeta, self.meta_member.bytes()),
            (1, Role::Current(selected_slot), current.bytes()),
            (
                2,
                Role::Member(manifest_name.name()?),
                self.selected_manifest.bytes(),
            ),
            (
                count - 1,
                Role::Member(active_name.name()?),
                self.active.bytes(),
            ),
        ];
        for (index, name, bytes) in fixed {
            let expected = roster.get(index).ok_or_else(crate::refused)?;
            g.consume_work(u64::try_from(bytes.len()).map_err(|_| crate::overflow())?)?;
            if expected.name != name || expected.bytes != bytes {
                return Err(crate::refused());
            }
        }
        // The B1 archive owner orders roles separately. Each manifest object
        // must match exactly one roster entry by provider-generated name.
        let middle = &roster[3..count - 1];
        for (object, observed) in manifest.objects().zip(self.required.as_slice()) {
            let name = member_name(object)?;
            let mut found = false;
            for candidate in middle {
                g.consume_work(1)?;
                if candidate.name == Role::Member(name.name()?) {
                    if found {
                        return Err(crate::refused());
                    }
                    let actual = observed.bytes();
                    g.consume_work(u64::try_from(actual.len()).map_err(|_| crate::overflow())?)?;
                    if candidate.bytes != actual {
                        return Err(crate::refused());
                    }
                    found = true;
                }
            }
            if !found {
                return Err(crate::refused());
            }
        }
        self.recheck(g)
    }
    /// Build a fresh actual read-only database-shaped selected B1 fixture.
    /// No opposite parity slot or predecessor manifest is invented: the
    /// ordinary Native reopen path is deliberately not used for this target.
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    pub fn materialize_readonly_b1_fixture<'s>(
        &'s self,
        path: &'s std::path::Path,
        roster: &'s [samueldb_platform::RestoreLayoutMember<'s>],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeReadonlyB1Layout<'s, 'r, 'p, 'a>> {
        if !lineage.matches_grant(g) {
            return Err(crate::refused());
        }
        self.check_readonly_b1_roster(roster, g)?;
        let target = self
            .platform
            .materialize_readonly_layout(path, roster, lineage, g)?;
        let layout = NativeReadonlyB1Layout {
            source: self,
            roster,
            target,
            lineage,
            failed: AtomicBool::new(false),
        };
        if let Err(e) = layout.recheck(g) {
            layout.release_checked(g)?;
            return Err(e);
        }
        Ok(layout)
    }

    /// Narrow fixture-only forwarding to the actual original Platform fence.
    /// The isolated destination stage borrows this exact inspection; it cannot
    /// adopt an existing path, publish CURRENT, or grant writable restore.
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    pub fn stage_fresh_destination<'s>(
        &'s self,
        path: &'s std::path::Path,
        expected_members: u64,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<samueldb_platform::LocalRestoreStage<'s, 'r, 'p, 'a>> {
        if !lineage.matches_grant(g) {
            return Err(crate::refused());
        }
        self.recheck(g)?;
        self.platform
            .stage_fresh_destination(path, expected_members, lineage, g)
    }
    pub fn capture_drain_identity(
        &self,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeReadDrainIdentity<'a>> {
        self.recheck(g)?;
        Ok(NativeReadDrainIdentity {
            root: self.platform.root_witness(),
            custody: self.required.custody(),
            media: self.media,
            selected: self.selected,
            #[cfg(feature = "historical-diagnostic-drain-fixture")]
            h1_identity: self.h1_archive.as_ref().map(|x| (x.raw_digest, x.length)),
        })
    }
    fn check_drain_identity(
        &self,
        original: &NativeReadDrainIdentity<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        #[cfg(feature = "historical-diagnostic-drain-fixture")]
        if original.h1_identity != self.h1_archive.as_ref().map(|x| (x.raw_digest, x.length)) {
            return Err(crate::refused());
        }
        if original.root != self.platform.root_witness()
            || original.media != self.media
            || original.selected != self.selected
            || !original.custody.matches(&self.required)
        {
            Err(crate::refused())
        } else {
            self.recheck(g)
        }
    }
    // Every independently retained member is explicitly disposed even when
    // another settlement fails. The original fence is returned separately.
    fn dispose_members(self) -> (samueldb_platform::Fence<'r, 'p>, Result<()>) {
        let Self {
            platform,
            meta_member,
            slots,
            older_manifest,
            selected_manifest,
            required,
            active,
            #[cfg(feature = "historical-diagnostic-drain-fixture")]
            h1_archive,
            ..
        } = self;
        let mut drained = meta_member.release_checked();
        for m in slots.into_iter().flatten() {
            drained = drained.and(m.release_checked());
        }
        if let Some(m) = older_manifest {
            drained = drained.and(m.release_checked());
        }
        drained = drained.and(selected_manifest.release_checked());
        drained = drained.and(active.release_checked());
        drained = drained.and(drain_members(required));
        #[cfg(feature = "historical-diagnostic-drain-fixture")]
        if let Some(archive) = h1_archive {
            drained = drained.and(archive.member.release_checked());
        }
        (platform, drained)
    }
    /// Consume the exact original retained inspection, settling every nested
    /// member before the owner fence. A mismatch or failed final source check
    /// still drains this actual consumed owner, but cannot issue success evidence.
    pub fn finish_read_checked<'i>(
        self,
        original: &'i NativeReadDrainIdentity<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<NativeReadDrained<'i, 'a>> {
        let checked = self.check_drain_identity(original, g);
        let (platform, drained) = self.dispose_members();
        let actual_root = platform.root_witness();
        // Dispose the exact actual fence even when the expected identity was
        // false or prior resource settlement failed. No positive evidence on
        // any failure. Platform alone checks original local unlock.
        let closed = platform.release_read_checked(actual_root, g);
        drained.and(closed)?;
        checked?;
        Ok(NativeReadDrained { original })
    }
    /// Local fixture marker settlement follows the actual concrete Native
    /// member and fence disposal. It cannot attest OS close or production drain.
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    pub fn finish_read_checked_with_charge<'i>(
        self,
        original: &'i NativeReadDrainIdentity<'a>,
        g: &mut RequestGrant<'a>,
        charge: samueldb_resource::DiagnosticDrainCharge<'a>,
    ) -> Result<(
        NativeReadDrained<'i, 'a>,
        samueldb_resource::DiagnosticDrainSettled<'a>,
    )> {
        let same_attempt = charge.matches_attempt(g);
        let drained = self.finish_read_checked(original, g)?;
        if !same_attempt {
            // Owned charge Drop retains unresolved custody. The actual Native
            // read owner was still disposed, but this was not its attempt.
            return Err(crate::refused());
        }
        let settled = charge.finish_local()?;
        Ok((drained, settled))
    }
    /// All original read members are disposed under the still-held original
    /// fence. Distinct provider and retention charges must match this attempt.
    /// A successful provider accounting marker is not a retention release.
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    pub fn drain_members_retaining_read<'i>(
        self,
        original: &'i NativeReadDrainIdentity<'a>,
        g: &mut RequestGrant<'a>,
        provider_charge: samueldb_resource::DiagnosticDrainCharge<'a>,
        retention_charge: samueldb_resource::DiagnosticDrainCharge<'a>,
    ) -> Result<(
        NativeRetainedRead<'r, 'p, 'i, 'a>,
        samueldb_resource::DiagnosticDrainSettled<'a>,
    )> {
        let checked = self.check_drain_identity(original, g);
        let matched = provider_charge.matches_attempt(g) && retention_charge.matches_attempt(g);
        let (platform, drained) = self.dispose_members();
        let actual_root = platform.root_witness();
        let checked = checked.and(drained).and(if matched {
            Ok(())
        } else {
            Err(crate::refused())
        });
        if let Err(e) = checked {
            platform.release_read_checked(actual_root, g)?;
            return Err(e);
        }
        let retained = platform.retain_read_checked(actual_root, g)?;
        let settled = match provider_charge.finish_local() {
            Ok(settled) => settled,
            Err(e) => {
                retained.release_checked(actual_root, g)?;
                return Err(e);
            }
        };
        Ok((
            NativeRetainedRead {
                platform: retained,
                original,
                retention_charge,
            },
            settled,
        ))
    }
    pub fn release_checked(self) -> Result<()> {
        let (platform, drained) = self.dispose_members();
        drop(platform);
        drained
    }
    // Shared structural candidate check: no physical effects or authority.
    fn verify_rotation_candidate<'b>(
        &self,
        descriptor: crate::CurrentDescriptor,
        bytes: &'b [u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<crate::ManifestView<'b>> {
        self.recheck(g)?;
        #[cfg(feature = "historical-diagnostic-drain-fixture")]
        if self.h1_archive.is_some() {
            return Err(crate::refused());
        }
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
        {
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
        Ok(candidate)
    }

    /// Reacquire an already prepared private relocation stage from actual
    /// retained target members. Only an exact independently expected candidate
    /// and current TargetPrepared journal qualify. Never creates or replaces a
    /// file, publishes CURRENT, issues authority or infers old inode continuity.
    #[cfg(feature = "relocation-authority-fixture")]
    pub fn reopen_relocation_prepared_fixture(
        mut self,
        descriptor: crate::CurrentDescriptor,
        expected_manifest: &[u8],
        source: &ReopenInspection<'_, '_, 'a>,
        authority: &samueldb_platform::LocalAuthorityGuard<'_, '_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<StagedRotation<'r, 'p, 'a>> {
        use samueldb_storage_api::{RelocationPhase, RelocationRecord};
        let mut stage = RotationReadStage::default();
        let checked = (|| {
            source.verify_relocation_closed_source_fixture(authority, g)?;
            authority.recheck_effect_root(&self.platform, g)?;
            let record = RelocationRecord::decode(authority.bytes(), g)?;
            let RelocationPhase::TargetPrepared(plan, layout) = record.phase() else {
                return Err(crate::refused());
            };
            if !authority.matches_target(self.platform.root_witness())
                || plan.target.root.0 != self.platform.relocation_root_identity()
                || record.store().0 != self.media.store
                || plan.target.provider != self.media.provider
                || layout.successor_generation != descriptor.generation
                || layout.successor_digest != descriptor.digest
            {
                return Err(crate::refused());
            }
            let candidate = self.verify_rotation_candidate(descriptor, expected_manifest, g)?;
            let next = candidate.active();
            if next.writer != layout.active_writer.0
                || next.object != layout.active_object
                || candidate.parent_digest() != layout.parent_digest
                || candidate.active_previous() != layout.active_predecessor
            {
                return Err(crate::refused());
            }
            let manifest_name = crate::PhysicalName::manifest(descriptor.generation);
            stage.new_manifest = Some(required_member(
                &mut self.platform,
                manifest_name.name()?,
                g,
            )?);
            let actual = stage
                .new_manifest
                .as_ref()
                .ok_or_else(crate::indeterminate)?;
            g.consume_work(u64::try_from(expected_manifest.len()).map_err(|_| crate::overflow())?)?;
            if actual.bytes() != expected_manifest {
                return Err(crate::refused());
            }
            let next_name = crate::PhysicalName::wal(next)?;
            stage.new_active = Some(required_member(&mut self.platform, next_name.name()?, g)?);
            let active = stage.new_active.as_ref().ok_or_else(crate::indeterminate)?;
            // Exact header only, no tolerated partial append or extra bytes.
            let header = samueldb_encoding::encode_f1_header(
                samueldb_encoding::F1Header {
                    kind: FileKind::Wal,
                    writer: next.writer,
                    object: next.object,
                },
                g,
                &AtomicBool::new(false),
            )?;
            if active.bytes() != header {
                return Err(crate::refused());
            }
            stage.inventory = Some(g.try_retained_vector(
                u64::try_from(candidate.object_count()).map_err(|_| crate::overflow())?,
            )?);
            let inventory = stage.inventory.as_mut().ok_or_else(crate::indeterminate)?;
            for obj in candidate.objects() {
                let name = member_name(obj)?;
                let member = required_member(&mut self.platform, name.name()?, g)?;
                if let Err(e) = crate::verify_immutable(obj, member.bytes(), g) {
                    member.release_checked()?;
                    return Err(e);
                }
                if let Err(member) = inventory.try_push_owned(member) {
                    member.release_checked()?;
                    return Err(crate::overflow());
                }
            }
            Ok(())
        })();
        if let Err(e) = checked {
            return self.refuse_rotation(stage, e, g);
        }
        match stage {
            RotationReadStage {
                inventory: Some(inventory),
                new_active: Some(new_active),
                new_manifest: Some(new_manifest),
                ..
            } => {
                let staged = StagedRotation {
                    original: self,
                    descriptor,
                    new_manifest,
                    new_active,
                    inventory,
                };
                if let Err(e) = staged.verify_relocation_prepared_fixture(source, authority, g) {
                    staged.release_checked()?;
                    return Err(e);
                }
                Ok(staged)
            }
            stage => self.refuse_rotation(stage, crate::indeterminate(), g),
        }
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
        let mut stage = RotationReadStage::default();
        let checked = (|| {
            let candidate = self.verify_rotation_candidate(descriptor, bytes, g)?;
            let next = candidate.active();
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
                        let checked = crate::verify_immutable(obj, m.bytes(), g);
                        m.release_checked()?;
                        checked?;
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
                let name = n.name()?;
                stage.possible_submission = true;
                let installed = self.platform.create_immutable(name, input.bytes, g)?;
                self.platform.observe(&installed, g)?;
            }
            stage.inventory = Some(g.try_retained_vector(
                u64::try_from(candidate.object_count()).map_err(|_| crate::overflow())?,
            )?);
            let inventory = stage.inventory.as_mut().ok_or_else(crate::indeterminate)?;
            for obj in candidate.objects() {
                let n = member_name(obj)?;
                let m = required_member(&mut self.platform, n.name()?, g)?;
                if let Err(e) = crate::verify_immutable(obj, m.bytes(), g) {
                    m.release_checked()?;
                    return Err(e);
                }
                if let Err(m) = inventory.try_push_owned(m) {
                    m.release_checked()?;
                    return Err(crate::overflow());
                }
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
            let next = next_name.name()?;
            stage.possible_submission = true;
            let installed = self.platform.create_immutable(next, &h, g)?;
            self.platform.observe(&installed, g)?;
            stage.new_active = Some(required_member(&mut self.platform, next_name.name()?, g)?);
            let new_active = stage.new_active.as_ref().ok_or_else(crate::indeterminate)?;
            if new_active.bytes() != h {
                return Err(crate::refused());
            }
            let name = manifest_name.name()?;
            stage.possible_submission = true;
            let installed = self.platform.create_immutable(name, bytes, g)?;
            self.platform.observe(&installed, g)?;
            stage.new_manifest = Some(required_member(
                &mut self.platform,
                manifest_name.name()?,
                g,
            )?);
            let new_manifest = stage
                .new_manifest
                .as_ref()
                .ok_or_else(crate::indeterminate)?;
            crate::verify_manifest(descriptor, new_manifest.bytes(), g)?;
            self.recheck(g)?;
            self.platform.recheck_existing(new_active, g)?;
            self.platform.recheck_existing(new_manifest, g)?;
            for m in inventory.as_slice() {
                self.platform.recheck_existing(m, g)?
            }
            Ok(())
        })();
        if let Err(e) = checked {
            return self.refuse_rotation(stage, e, g);
        }
        match stage {
            RotationReadStage {
                inventory: Some(inventory),
                new_active: Some(new_active),
                new_manifest: Some(new_manifest),
                ..
            } => Ok(StagedRotation {
                original: self,
                descriptor,
                new_manifest,
                new_active,
                inventory,
            }),
            stage => self.refuse_rotation(stage, crate::indeterminate(), g),
        }
    }

    // No candidate or publication is returned after any stage failure.
    // Immutable objects already submitted remain untouched and unresolved;
    // do not retry or unlink them simply because checked readback failed.
    fn refuse_rotation(
        self,
        stage: RotationReadStage<'a>,
        error: samueldb_error::G1vError,
        g: &mut RequestGrant<'a>,
    ) -> Result<StagedRotation<'r, 'p, 'a>> {
        let submitted = stage.possible_submission;
        let staged = stage.release_checked();
        let (mut platform, original) = self.dispose_members();
        let released = staged.and(original);
        if submitted || released.is_err() {
            platform.fence_unresolved();
            drop(platform);
            released?;
            return Err(crate::indeterminate());
        }
        let actual_root = platform.root_witness();
        platform.release_read_checked(actual_root, g)?;
        released?;
        Err(error)
    }
}
impl samueldb_storage_api::ReopenedMaterialization for ReopenInspection<'_, '_, '_> {
    fn media(&self) -> samueldb_storage_api::MediaTuple {
        ReopenInspection::media(self)
    }
    fn selected_manifest(&self) -> &[u8] {
        self.manifest_bytes()
    }
    fn store_meta_bytes(&self) -> Option<&[u8]> {
        Some(self.meta_member.bytes())
    }
    fn current_descriptor_bytes(&self) -> Option<&[u8]> {
        let index = if self.selected.slot() == samueldb_platform::Slot::A {
            0
        } else {
            1
        };
        self.slots[index].as_ref().map(|m| m.bytes())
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

impl<'a> StagedRotation<'_, '_, 'a> {
    /// A physical target-preparation check, not authority to publish CURRENT.
    /// Both original source and copied target base remain independently
    /// retained under cooperative local fences, with no writer admitted.
    #[cfg(feature = "relocation-authority-fixture")]
    pub fn verify_relocation_prepared_fixture(
        &self,
        source: &ReopenInspection<'_, '_, 'a>,
        authority: &samueldb_platform::LocalAuthorityGuard<'_, '_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        use samueldb_storage_api::{RelocationPhase, RelocationRecord};
        source.verify_relocation_closed_source_fixture(authority, g)?;
        authority.recheck_effect_root(&self.original.platform, g)?;
        self.original.recheck(g)?;
        let record = RelocationRecord::decode(authority.bytes(), g)?;
        let RelocationPhase::TargetPrepared(plan, layout) = record.phase() else {
            return Err(crate::refused());
        };
        if !authority.matches_target(self.original.platform.root_witness())
            || plan.target.root.0 != self.original.platform.relocation_root_identity()
            || record.store().0 != self.original.media.store
            || plan.target.provider != self.original.media.provider
            || source.selected != self.original.selected
            || source.meta != self.original.meta
            || source.required_count() != self.original.required_count()
            || layout.successor_generation != self.descriptor.generation
            || layout.successor_digest != self.descriptor.digest
            || layout.active_ordinal != 0
        {
            return Err(crate::refused());
        }
        // Compare full retained physical base, not only claimed digest/cut.
        let mut equal = |left: &[u8], right: &[u8]| -> Result<()> {
            g.consume_work(u64::try_from(left.len()).map_err(|_| crate::overflow())?)?;
            if left != right {
                return Err(crate::refused());
            }
            Ok(())
        };
        equal(source.manifest_bytes(), self.original.manifest_bytes())?;
        equal(source.active_bytes(), self.original.active_bytes())?;
        equal(
            source.meta_member.bytes(),
            self.original.meta_member.bytes(),
        )?;
        for (left, right) in source
            .slots
            .iter()
            .zip(&self.original.slots)
            .chain(core::iter::once((
                &source.older_manifest,
                &self.original.older_manifest,
            )))
        {
            match (left, right) {
                (Some(l), Some(r)) => equal(l.bytes(), r.bytes())?,
                (None, None) => {}
                _ => return Err(crate::refused()),
            }
        }
        for (left, right) in source
            .required
            .as_slice()
            .iter()
            .zip(self.original.required.as_slice())
        {
            equal(left.bytes(), right.bytes())?;
        }
        let old = crate::verify_manifest(source.selected, source.manifest_bytes(), g)?;
        let candidate = crate::verify_manifest(self.descriptor, self.new_manifest.bytes(), g)?;
        // Relocation preserves the original outcome pointer and exact object
        // inventory; the only additional reference is the original sealed tail.
        if candidate.outcome() != old.outcome()
            || old.object_count().checked_add(1) != Some(candidate.object_count())
        {
            return Err(crate::refused());
        }
        let mut old_objects = old.objects();
        for object in candidate.objects() {
            g.consume_work(1)?;
            if object.pair() == source.active_pair {
                if object.kind() != 5 {
                    return Err(crate::refused());
                }
            } else if old_objects.next() != Some(object) {
                return Err(crate::refused());
            }
        }
        if old_objects.next().is_some() {
            return Err(crate::refused());
        }
        let active = candidate.active();
        if candidate.parent_digest() != layout.parent_digest
            || candidate.active_previous() != layout.active_predecessor
            || active.writer != layout.active_writer.0
            || active.object != layout.active_object
            || self.new_active.bytes().len() != 64
        {
            return Err(crate::refused());
        }
        let header = samueldb_encoding::verify_f1_header(
            FileKind::Wal,
            self.new_active.bytes(),
            g,
            &AtomicBool::new(false),
        )?;
        if header.writer != active.writer || header.object != active.object {
            return Err(crate::refused());
        }
        self.original
            .platform
            .recheck_existing(&self.new_manifest, g)?;
        self.original
            .platform
            .recheck_existing(&self.new_active, g)?;
        for member in self.inventory.as_slice() {
            self.original.platform.recheck_existing(member, g)?;
        }
        self.original.recheck(g)?;
        source.verify_relocation_closed_source_fixture(authority, g)?;
        authority.recheck_effect_root(&self.original.platform, g)
    }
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
                .platform_mut()
                .unwrap()
                .append_wal(&wal.wal, 64, frame.as_slice(), g)
                .unwrap()
            else {
                panic!("append")
            };
            let _barrier = native
                .platform_mut()
                .unwrap()
                .barrier_append(&wal.wal, a, g)
                .unwrap();
            frame.release_checked().unwrap();
        }
        drop(wal);
        drop(native);
        (root, descriptor, active, m)
    }
    #[test]
    fn concrete_read_drain_matches_exact_source_and_unlocks_original_root() {
        let p = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, descriptor, _, _) = setup(&p, &mut g, false);
        let first =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let expected = first.capture_drain_identity(&mut g).unwrap();
        let duplicate = first.capture_drain_identity(&mut g).unwrap();
        let drained = first.finish_read_checked(&expected, &mut g).unwrap();
        assert!(drained.matches(&expected));
        assert!(!drained.matches(&duplicate));
        // Actual original lock acquisition succeeds after explicit checked
        // terminal disposal; numerically identical descriptor is not same owner.
        let second =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(3), meta(), &mut g)
                .unwrap();
        assert_eq!(second.selected(), descriptor);
        assert!(second.finish_read_checked(&expected, &mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn concrete_read_drain_refuses_foreign_ledger_and_actual_member_change() {
        for changed in [false, true] {
            let p = Temp::new();
            let ledger = ResourceLedger::new(q());
            let mut g = ledger.admit(Estimate::known(q())).unwrap();
            let (mut root, _, active, _) = setup(&p, &mut g, false);
            let inspected =
                ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                    .unwrap();
            let expected = inspected.capture_drain_identity(&mut g).unwrap();
            let foreign = ResourceLedger::new(q());
            let mut f = foreign.admit(Estimate::known(q())).unwrap();
            assert!(inspected.recheck(&mut f).is_err());
            assert!(inspected.capture_drain_identity(&mut f).is_err());
            if changed {
                // Same length, same inode but changed member content.
                let path =
                    p.0.join("wal")
                        .join(PhysicalName::wal(active).unwrap().text());
                let mut bytes = std::fs::read(&path).unwrap();
                bytes[0] ^= 1;
                std::fs::write(&path, &bytes).unwrap();
                assert!(inspected.recheck(&mut g).is_err());
                assert!(inspected.finish_read_checked(&expected, &mut g).is_err());
                assert_eq!(std::fs::read(path).unwrap(), bytes);
            } else {
                assert!(inspected.finish_read_checked(&expected, &mut f).is_err());
            }
            f.release_checked().unwrap();
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn concrete_read_drain_budget_refusal_still_settles_all_actual_members() {
        let p = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, _, _, _) = setup(&p, &mut g, false);
        let inspected =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let expected = inspected.capture_drain_identity(&mut g).unwrap();
        let mut short = g.split(Quantities::ZERO).unwrap();
        assert!(inspected
            .finish_read_checked(&expected, &mut short)
            .is_err());
        short.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn concrete_marker_settlement_requires_original_attempt_lineage() {
        for mismatch in [false, true] {
            let p = Temp::new();
            let ledger = ResourceLedger::new(q());
            let mut g = ledger.admit(Estimate::known(q())).unwrap();
            let (mut root, _, _, _) = setup(&p, &mut g, false);
            let inspected =
                ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                    .unwrap();
            let identity = inspected.capture_drain_identity(&mut g).unwrap();
            let bound = Quantities::ZERO
                .with(Dimension::MemoryBytes, 10000)
                .with(Dimension::RetainedBytes, 10000)
                .with(Dimension::InputBytes, 10000)
                .with(Dimension::WorkUnits, 100000);
            let (mut work, _) = g.split_attempt(bound).unwrap();
            let (mut sibling, _) = g.split_attempt(bound).unwrap();
            let (charge, expected) = if mismatch {
                sibling.diagnostic_drain_charge().unwrap()
            } else {
                work.diagnostic_drain_charge().unwrap()
            };
            let terminal = inspected.finish_read_checked_with_charge(&identity, &mut work, charge);
            if mismatch {
                assert!(terminal.is_err());
            } else {
                let (drained, settled) = terminal.unwrap();
                assert!(drained.matches(&identity));
                assert!(expected.matches(&settled));
            }
            // Actual original fence is closed even for marker mismatch, but
            // a mismatched marker has no positive settlement and retains debt.
            if mismatch {
                // The Resource ledger is deliberately fenced by unresolved
                // original marker custody; use a separate fixture-only budget
                // solely to observe that the actual lock was disposed.
                assert!(root.acquire(&mut g).is_err());
                let observe = ResourceLedger::new(q());
                let mut observed = observe.admit(Estimate::known(q())).unwrap();
                drop(root.acquire(&mut observed).unwrap());
                observed.release_checked().unwrap();
                assert_eq!(observe.snapshot().unwrap().held(), Quantities::ZERO);
            } else {
                drop(root.acquire(&mut g).unwrap());
            }
            work.release_checked().unwrap();
            sibling.release_checked().unwrap();
            g.release_checked().unwrap();
            if mismatch {
                assert!(ledger.snapshot().is_err());
                assert!(ledger.admit(Estimate::known(Quantities::ZERO)).is_err());
            } else {
                assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            }
        }
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn drained_members_keep_exact_original_lock_and_abandonment_refuses() {
        for replace_anchor in [false, true] {
            let p = Temp::new();
            let ledger = ResourceLedger::new(q());
            let mut g = ledger.admit(Estimate::known(q())).unwrap();
            let (mut root, _, _, _) = setup(&p, &mut g, false);
            let inspected =
                ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                    .unwrap();
            let identity = inspected.capture_drain_identity(&mut g).unwrap();
            let duplicate = inspected.capture_drain_identity(&mut g).unwrap();
            let bound = Quantities::ZERO
                .with(Dimension::MemoryBytes, 10000)
                .with(Dimension::RetainedBytes, 10000)
                .with(Dimension::InputBytes, 10000)
                .with(Dimension::WorkUnits, 100000);
            let (mut work, _) = g.split_attempt(bound).unwrap();
            let (provider_charge, provider_expected) = work.diagnostic_drain_charge().unwrap();
            let (retention_charge, _) = work.diagnostic_drain_charge().unwrap();
            let (retained, provider_settled) = inspected
                .drain_members_retaining_read(
                    &identity,
                    &mut work,
                    provider_charge,
                    retention_charge,
                )
                .unwrap();
            assert!(provider_expected.matches(&provider_settled));
            assert!(retained.matches(&identity));
            assert!(!retained.matches(&duplicate));
            assert!(retained.recheck(&duplicate, &mut work).is_err());
            retained.recheck(&identity, &mut work).unwrap();
            let lock_path = p.0.join("lock");
            let contender = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&lock_path)
                .unwrap();
            assert!(matches!(
                contender.try_lock(),
                Err(std::fs::TryLockError::WouldBlock)
            ));
            let (mut sibling, _) = g.split_attempt(bound).unwrap();
            assert!(retained.recheck(&identity, &mut sibling).is_err());
            sibling.release_checked().unwrap();
            if replace_anchor {
                std::fs::rename(&lock_path, p.0.join("lock.displaced")).unwrap();
                std::fs::File::create(&lock_path).unwrap();
                assert!(retained.recheck(&identity, &mut work).is_err());
            }
            // Abandonment is not a positive terminal: original lock is
            // disposed by Drop, original fixture and retention debt fenced.
            drop(retained);
            contender.try_lock().unwrap();
            contender.unlock().unwrap();
            let other = ResourceLedger::new(q());
            let mut diagnostic = other.admit(Estimate::known(q())).unwrap();
            assert!(root.acquire(&mut diagnostic).is_err());
            diagnostic.release_checked().unwrap();
            work.release_checked().unwrap();
            g.release_checked().unwrap();
            assert!(ledger.snapshot().is_err());
        }
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn retained_drain_refuses_changed_original_member_before_releasing_any_owner() {
        let p = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, _, active, _) = setup(&p, &mut g, false);
        let inspected =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let identity = inspected.capture_drain_identity(&mut g).unwrap();
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::WorkUnits, 100000);
        let (mut work, _) = g.split_attempt(bound).unwrap();
        let (provider_charge, _) = work.diagnostic_drain_charge().unwrap();
        let (retention_charge, _) = work.diagnostic_drain_charge().unwrap();
        let path =
            p.0.join("wal")
                .join(PhysicalName::wal(active).unwrap().text());
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[0] ^= 1;
        std::fs::write(&path, &bytes).unwrap();
        assert!(inspected
            .drain_members_retaining_read(&identity, &mut work, provider_charge, retention_charge)
            .is_err());
        let contender = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        assert_eq!(std::fs::read(path).unwrap(), bytes);
        work.release_checked().unwrap();
        g.release_checked().unwrap();
        assert!(ledger.snapshot().is_err());
    }

    #[test]
    fn equal_logical_reopened_roots_cannot_substitute_physical_drain_identity() {
        let lpath = Temp::new();
        let rpath = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut lroot, ld, _, _) = setup(&lpath, &mut g, false);
        let (mut rroot, rd, _, _) = setup(&rpath, &mut g, false);
        assert_eq!(ld, rd);
        // Identical logical media metadata is intentional. Native identity
        // MUST compare actual original root witness and unique retained ticket.
        let left =
            ReopenInspection::inspect(lroot.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let right =
            ReopenInspection::inspect(rroot.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        assert_eq!(left.media(), right.media());
        assert_eq!(left.manifest_bytes(), right.manifest_bytes());
        assert_eq!(left.active_bytes(), right.active_bytes());
        let li = left.capture_drain_identity(&mut g).unwrap();
        let ri = right.capture_drain_identity(&mut g).unwrap();
        let contender = |p: &Temp| {
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(p.0.join("lock"))
                .unwrap()
        };
        let lc = contender(&lpath);
        let rc = contender(&rpath);
        assert!(matches!(
            lc.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        assert!(matches!(
            rc.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        assert!(left.finish_read_checked(&ri, &mut g).is_err());
        // Wrong-root disposal does not release the right original owner.
        lc.try_lock().unwrap();
        lc.unlock().unwrap();
        assert!(matches!(
            rc.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        right.recheck(&mut g).unwrap();
        let drained = right.finish_read_checked(&ri, &mut g).unwrap();
        assert!(drained.matches(&ri));
        assert!(!drained.matches(&li));
        rc.try_lock().unwrap();
        rc.unlock().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn paired_independent_native_roots_keep_both_locks_after_member_drain() {
        let lpath = Temp::new();
        let rpath = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut lroot, _, _, _) = setup(&lpath, &mut g, false);
        let (mut rroot, _, _, _) = setup(&rpath, &mut g, false);
        let left =
            ReopenInspection::inspect(lroot.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let right =
            ReopenInspection::inspect(rroot.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let li = left.capture_drain_identity(&mut g).unwrap();
        let ri = right.capture_drain_identity(&mut g).unwrap();
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::WorkUnits, 100000);
        let (mut left_work, _) = g.split_attempt(bound).unwrap();
        let (mut right_work, _) = g.split_attempt(bound).unwrap();
        let (lp, lpe) = left_work.diagnostic_drain_charge().unwrap();
        let (lr, _) = left_work.diagnostic_drain_charge().unwrap();
        let (rp, rpe) = right_work.diagnostic_drain_charge().unwrap();
        let (rr, _) = right_work.diagnostic_drain_charge().unwrap();
        let (left, ld) = left
            .drain_members_retaining_read(&li, &mut left_work, lp, lr)
            .unwrap();
        let (right, rd) = right
            .drain_members_retaining_read(&ri, &mut right_work, rp, rr)
            .unwrap();
        assert!(lpe.matches(&ld) && rpe.matches(&rd));
        assert!(!lpe.matches(&rd) && !rpe.matches(&ld));
        assert!(left.retention_charge().matches_attempt(&left_work));
        assert!(!left.retention_charge().matches_attempt(&right_work));
        assert!(right.retention_charge().matches_attempt(&right_work));
        assert!(!right.retention_charge().matches_attempt(&left_work));
        left.recheck(&li, &mut left_work).unwrap();
        right.recheck(&ri, &mut right_work).unwrap();
        assert!(left.recheck(&ri, &mut left_work).is_err());
        assert!(right.recheck(&li, &mut right_work).is_err());
        assert!(left.recheck(&li, &mut right_work).is_err());
        assert!(right.recheck(&ri, &mut left_work).is_err());
        let contender = |p: &Temp| {
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(p.0.join("lock"))
                .unwrap()
        };
        let lc = contender(&lpath);
        let rc = contender(&rpath);
        assert!(matches!(
            lc.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        assert!(matches!(
            rc.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        // No fake Core terminal permit: explicitly test unqualified
        // abandonment, not positive paired release. Original right lock
        // remains held although the shared Resource ledger is now fenced.
        drop(left);
        lc.try_lock().unwrap();
        lc.unlock().unwrap();
        assert!(matches!(
            rc.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        drop(right);
        rc.try_lock().unwrap();
        rc.unlock().unwrap();
        let observer = ResourceLedger::new(q());
        let mut o = observer.admit(Estimate::known(q())).unwrap();
        assert!(lroot.acquire(&mut o).is_err());
        assert!(rroot.acquire(&mut o).is_err());
        o.release_checked().unwrap();
        left_work.release_checked().unwrap();
        right_work.release_checked().unwrap();
        g.release_checked().unwrap();
        assert!(ledger.snapshot().is_err());
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn fixed_h1_fixture_enrollment_retains_actual_original_bytes_and_refuses_adoption() {
        // Native verifies opaque fixture bytes only; Backup separately owns
        // archive semantics. Independent raw digest is pinned below.
        let payload = b"fixture H1 physical member";
        let raw = [
            0x35, 0x28, 0x47, 0xa6, 0xa2, 0x90, 0xb4, 0xf4, 0x0d, 0xdb, 0x2b, 0xc7, 0x5a, 0xaa,
            0x15, 0x5d, 0xa3, 0x5a, 0xfb, 0xfb, 0xf9, 0x38, 0xbf, 0x85, 0x6c, 0x29, 0xbc, 0xb9,
            0x6d, 0x19, 0x20, 0x5d,
        ];
        let p = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, _, _, _) = setup(&p, &mut g, false);
        let mut inspected =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let before = inspected.capture_drain_identity(&mut g).unwrap();
        let path = p.0.join("data").join("fixture-h1-archive");
        assert!(inspected.h1_archive_bytes(&mut g).is_err());
        assert!(inspected
            .enroll_h1_archive_fixture(payload, [0; 32], &mut g)
            .is_err());
        assert!(!path.exists());
        let foreign = ResourceLedger::new(q());
        let mut f = foreign.admit(Estimate::known(q())).unwrap();
        assert!(inspected
            .enroll_h1_archive_fixture(payload, raw, &mut f)
            .is_err());
        assert!(!path.exists());
        inspected
            .enroll_h1_archive_fixture(payload, raw, &mut g)
            .unwrap();
        assert_eq!(inspected.h1_archive_bytes(&mut g).unwrap(), payload);
        assert_eq!(std::fs::read(&path).unwrap(), payload);
        assert!(inspected.h1_archive_bytes(&mut f).is_err());
        assert!(inspected
            .enroll_h1_archive_fixture(payload, raw, &mut g)
            .is_err());
        assert!(inspected.check_drain_identity(&before, &mut g).is_err());
        let after = inspected.capture_drain_identity(&mut g).unwrap();
        let completed = inspected.finish_read_checked(&after, &mut g).unwrap();
        assert!(completed.matches(&after));
        assert!(!completed.matches(&before));
        let mut reopened =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(3), meta(), &mut g)
                .unwrap();
        assert!(reopened.h1_archive_bytes(&mut g).is_err());
        // Existing identical bytes are not provider enrollment under this
        // independently acquired owner. No automatic orphan adoption.
        assert!(reopened
            .enroll_h1_archive_fixture(payload, raw, &mut g)
            .is_err());
        reopened.release_checked().unwrap();
        assert_eq!(std::fs::read(path).unwrap(), payload);
        f.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn actual_enrolled_h1_member_mutation_refuses_original_drain_marker() {
        let payload = b"fixture H1 physical member";
        let p = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, _, _, _) = setup(&p, &mut g, false);
        let mut inspected =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let raw = crate::checksum::digest(DigestPurpose::Raw, payload, &mut g).unwrap();
        inspected
            .enroll_h1_archive_fixture(payload, raw, &mut g)
            .unwrap();
        let identity = inspected.capture_drain_identity(&mut g).unwrap();
        let path = p.0.join("data").join("fixture-h1-archive");
        let mut changed = payload.to_vec();
        changed[0] ^= 1;
        std::fs::write(&path, &changed).unwrap();
        assert!(inspected.h1_archive_bytes(&mut g).is_err());
        assert!(inspected.recheck(&mut g).is_err());
        assert!(inspected.finish_read_checked(&identity, &mut g).is_err());
        assert_eq!(std::fs::read(path).unwrap(), changed);
        let contender = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    fn setup_sealed_tail_fixture<'p>(
        p: &'p Temp,
        g: &mut RequestGrant<'_>,
        torn: bool,
    ) -> (FixtureRoot<'p>, Vec<u8>, NativeSealedTailExpected) {
        let active = pair(3, 1);
        let (descriptor, manifest_bytes) = genesis(active, g);
        let cancel = AtomicBool::new(false);
        let header = encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: active.writer,
                object: active.object,
            },
            g,
            &cancel,
        )
        .unwrap();
        // Physical framing only; native does NOT qualify the reservation or
        // End as semantic truth. A fixture closed file is installed whole,
        // not End appended by a live old writer.
        let frame = encode_f1_frame(
            FileKind::Wal,
            0x0016,
            0,
            b"opaque reservation fixture",
            g,
            &cancel,
        )
        .unwrap();
        let mut wal = header.to_vec();
        wal.extend_from_slice(frame.as_slice());
        frame.release_checked().unwrap();
        let prefix = crate::checksum::digest(DigestPurpose::WalPrefix, &wal, g).unwrap();
        let mut end_body = [0u8; 80];
        end_body[48..].copy_from_slice(&prefix);
        let end = encode_f1_frame(FileKind::Wal, 0x0014, 1, &end_body, g, &cancel).unwrap();
        wal.extend_from_slice(end.as_slice());
        end.release_checked().unwrap();
        let sealed_digest = crate::checksum::digest(DigestPurpose::WalObject, &wal, g).unwrap();
        let mut root = FixtureRoot::provision(&p.0, scope(), g).unwrap();
        let physical = PhysicalName::wal(active).unwrap();
        let manifest_name = PhysicalName::manifest(0);
        let meta_bytes = meta().encode(g).unwrap();
        let current = descriptor.encode(g).unwrap();
        {
            let mut fence = root.acquire(g).unwrap();
            for (name, bytes) in [
                (Name::store_meta(), meta_bytes.as_slice()),
                (manifest_name.name().unwrap(), manifest_bytes.as_slice()),
                (
                    physical.name().unwrap(),
                    if torn {
                        &wal[..wal.len() - 5]
                    } else {
                        wal.as_slice()
                    },
                ),
            ] {
                let receipt = fence.create_immutable(name, bytes, g).unwrap();
                fence.observe(&receipt, g).unwrap();
            }
            let prepared = fence
                .prepare_replace(
                    Name::immutable(Parent::Root, "tail-stage").unwrap(),
                    samueldb_platform::Slot::A,
                    &current,
                    g,
                )
                .unwrap();
            let receipt = fence.execute_replace(prepared, g).unwrap();
            fence.observe(&receipt, g).unwrap();
            let witness = fence.root_witness();
            fence.release_read_checked(witness, g).unwrap();
        }
        (
            root,
            wal,
            NativeSealedTailExpected {
                pair: active,
                previous_digest: [0; 32],
                last_commit: 0,
                sealed_digest,
            },
        )
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn actual_closed_source_tail_matches_only_original_sealed_member_under_exclusive_lock() {
        let p = Temp::new();
        let second = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, expected, scope) = setup_sealed_tail_fixture(&p, &mut g, false);
        let (mut other, equal, other_scope) = setup_sealed_tail_fixture(&second, &mut g, false);
        assert_eq!(expected, equal);
        assert_eq!(scope, other_scope);
        let original =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let other_source =
            ReopenInspection::inspect(other.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let tail = original
            .capture_sealed_active_fixture(&expected, scope, &mut g)
            .unwrap();
        assert_eq!(tail.bytes(&mut g).unwrap(), expected);
        assert!(tail.check_exact_source(&other_source, &mut g).is_err());
        assert!(original
            .capture_sealed_active_fixture(
                &expected,
                NativeSealedTailExpected {
                    last_commit: 1,
                    ..scope
                },
                &mut g
            )
            .is_err());
        assert!(original
            .capture_sealed_active_fixture(
                &expected,
                NativeSealedTailExpected {
                    previous_digest: [7; 32],
                    ..scope
                },
                &mut g
            )
            .is_err());
        assert!(original
            .capture_sealed_active_fixture(
                &expected,
                NativeSealedTailExpected {
                    sealed_digest: [8; 32],
                    ..scope
                },
                &mut g
            )
            .is_err());
        assert!(original
            .capture_sealed_active_fixture(
                &expected,
                NativeSealedTailExpected {
                    pair: pair(4, 1),
                    ..scope
                },
                &mut g
            )
            .is_err());
        assert!(original
            .capture_sealed_active_fixture(&expected[..64], scope, &mut g)
            .is_err());
        let foreign = ResourceLedger::new(q());
        let mut f = foreign.admit(Estimate::known(q())).unwrap();
        assert!(tail.bytes(&mut f).is_err());
        let contender = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        let mut changed = expected.clone();
        changed[64] ^= 1;
        let path =
            p.0.join("wal")
                .join(PhysicalName::wal(scope.pair).unwrap().text());
        std::fs::write(&path, &changed).unwrap();
        assert!(tail.bytes(&mut g).is_err());
        // Candidate borrow ended. Known local cleanup, not positive seal or
        // terminal proof after an observed physical mismatch.
        original.release_checked().unwrap();
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        other_source.release_checked().unwrap();
        f.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn header_only_or_torn_original_never_qualifies_complete_sealed_tail() {
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let torn = Temp::new();
        let (mut root, expected, scope) = setup_sealed_tail_fixture(&torn, &mut g, true);
        let actual =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        assert!(actual
            .capture_sealed_active_fixture(&expected, scope, &mut g)
            .is_err());
        actual.release_checked().unwrap();
        let clean = Temp::new();
        let (mut root, _, _, _) = setup(&clean, &mut g, false);
        let actual =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let raw = crate::checksum::digest(DigestPurpose::WalObject, actual.active_bytes(), &mut g)
            .unwrap();
        assert!(actual
            .capture_sealed_active_fixture(
                actual.active_bytes(),
                NativeSealedTailExpected {
                    sealed_digest: raw,
                    ..scope
                },
                &mut g
            )
            .is_err());
        actual.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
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
    fn reopened_read_only_admission_releases_each_failed_observation() {
        use samueldb_storage_api::ReopenedMaterialization;
        let p = Temp::new();
        let ledger = ResourceLedger::new(q().with(Dimension::WorkUnits, 20_000_000));
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, descriptor, active, manifest) = setup(&p, &mut g, true);
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let meta_path = p.0.join("Store.meta");
        let current_path = p.0.join("CURRENT.A");
        let manifest_path = p.0.join("manifests").join(PhysicalName::manifest(0).text());
        let active_path =
            p.0.join("wal")
                .join(PhysicalName::wal(active).unwrap().text());
        let original = [
            std::fs::read(&meta_path).unwrap(),
            std::fs::read(&current_path).unwrap(),
            manifest,
            std::fs::read(&active_path).unwrap(),
        ];
        let paths = [&meta_path, &current_path, &manifest_path, &active_path];
        let mut generation = 2;
        for (index, path) in paths.iter().enumerate() {
            let mut bytes = original[index].clone();
            let last = bytes.len() - 1;
            bytes[last] ^= 1;
            std::fs::write(path, &bytes).unwrap();
            let mut grant = ledger.admit(Estimate::known(q())).unwrap();
            let actual = ReopenInspection::inspect(
                root.acquire(&mut grant).unwrap(),
                media(generation),
                meta(),
                &mut grant,
            );
            assert!(actual.is_err(), "malformed member {index} must fail");
            drop(actual);
            grant.release_checked().unwrap();
            assert_eq!(
                ledger.snapshot().unwrap().held(),
                Quantities::ZERO,
                "member refusal {index}"
            );
            assert_eq!(std::fs::read(path).unwrap(), bytes);
            std::fs::write(path, &original[index]).unwrap();
            generation += 1;
        }
        let mut grant = ledger.admit(Estimate::known(q())).unwrap();
        let inspected = ReopenInspection::inspect(
            root.acquire(&mut grant).unwrap(),
            media(generation),
            meta(),
            &mut grant,
        )
        .unwrap();
        assert_eq!(inspected.selected(), descriptor);
        assert_eq!(inspected.store_meta_bytes(), Some(original[0].as_slice()));
        assert_eq!(
            inspected.current_descriptor_bytes(),
            Some(original[1].as_slice())
        );
        assert_eq!(inspected.manifest_bytes(), original[2]);
        assert_eq!(inspected.active_bytes(), original[3]);
        assert!(!inspected.writable_admitted());
        inspected.release_checked().unwrap();
        grant.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn reopened_budget_refusals_settle_and_never_change_original_members() {
        let mut success = 0;
        let mut refused = 0;
        // Varied admitted work and retention budgets force pre-read, member,
        // later manifest/active and final recheck outcomes on actual file IO.
        for (work, memory) in [
            (0, 100000),
            (100, 100000),
            (500, 100000),
            (1200, 100000),
            (2500, 100000),
            (5000, 100000),
            (20000, 100000),
            (20000, 0),
            (20000, 100),
            (20000, 350),
            (20000, 1000),
        ]
        .into_iter()
        {
            let p = Temp::new();
            let setup_ledger = ResourceLedger::new(q());
            let mut setup_grant = setup_ledger.admit(Estimate::known(q())).unwrap();
            let (mut root, descriptor, active, manifest) = setup(&p, &mut setup_grant, true);
            setup_grant.release_checked().unwrap();
            assert_eq!(setup_ledger.snapshot().unwrap().held(), Quantities::ZERO);
            let active_path =
                p.0.join("wal")
                    .join(PhysicalName::wal(active).unwrap().text());
            let exact = std::fs::read(&active_path).unwrap();
            let current = std::fs::read(p.0.join("CURRENT.A")).unwrap();
            let ledger = ResourceLedger::new(q().with(Dimension::WorkUnits, 4_000_000));
            let mut acquisition = ledger.admit(Estimate::known(q())).unwrap();
            let platform = root.acquire(&mut acquisition).unwrap();
            acquisition.release_checked().unwrap();
            let mut grant = ledger
                .admit(Estimate::known(
                    q().with(Dimension::WorkUnits, work)
                        .with(Dimension::MemoryBytes, memory)
                        .with(Dimension::RetainedBytes, memory),
                ))
                .unwrap();
            match ReopenInspection::inspect(platform, media(2), meta(), &mut grant) {
                Ok(inspection) => {
                    assert_eq!(inspection.selected(), descriptor);
                    assert_eq!(inspection.manifest_bytes(), manifest);
                    assert_eq!(inspection.active_bytes(), exact);
                    assert!(!inspection.writable_admitted());
                    inspection.release_checked().unwrap();
                    success += 1;
                }
                Err(_) => refused += 1,
            }
            grant.release_checked().unwrap();
            assert_eq!(
                ledger.snapshot().unwrap().held(),
                Quantities::ZERO,
                "{work} work/{memory} memory"
            );
            assert_eq!(std::fs::read(&active_path).unwrap(), exact);
            assert_eq!(std::fs::read(p.0.join("CURRENT.A")).unwrap(), current);
        }
        assert!(success > 0 && refused > 0);
    }
    fn rotation_candidate(
        descriptor: CurrentDescriptor,
        g: &mut RequestGrant<'_>,
    ) -> (CurrentDescriptor, Vec<u8>, FilePair, FilePair, Vec<u8>) {
        let new_active = pair(9, 1);
        let outcome = pair(8, 1);
        let outcome_bytes = f1(
            FileKind::Outcome,
            outcome,
            6,
            b"structural only: semantic recovery remains held",
            g,
        );
        let outcome_digest =
            crate::checksum::digest(DigestPurpose::OutcomeObject, &outcome_bytes, g).unwrap();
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
        let (new_descriptor, new_manifest) = manifest(&payload, 1, pair(6, 3), g);
        (
            new_descriptor,
            new_manifest,
            new_active,
            outcome,
            outcome_bytes,
        )
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn native_destination_fixture_borrows_exact_original_source_and_lineage() {
        let p = Temp::new();
        let dest = Temp::new();
        let unused = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, _, _, _) = setup(&p, &mut g, false);
        let inspected =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::OutputBytes, 10000)
            .with(Dimension::WorkUnits, 100000);
        let (mut work, lineage) = g.split_attempt(bound).unwrap();
        let (mut sibling, foreign) = g.split_attempt(bound).unwrap();
        assert!(inspected
            .stage_fresh_destination(&unused.0, 1, foreign, &mut work)
            .is_err());
        assert!(!unused.0.exists());
        let nested = p.0.join("nested");
        assert!(inspected
            .stage_fresh_destination(&nested, 1, lineage, &mut work)
            .is_err());
        assert!(!nested.exists());
        let mut stage = inspected
            .stage_fresh_destination(&dest.0, 1, lineage, &mut work)
            .unwrap();
        let expected = inspected.manifest_bytes();
        assert!(stage.write_member(0, expected, &mut sibling).is_err());
        stage.write_member(0, expected, &mut work).unwrap();
        let actual = stage.read_member(0, &mut work).unwrap();
        assert_eq!(actual.as_slice(), expected);
        actual.into_charged().release_checked().unwrap();
        let contender = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        stage.verify_complete(&mut work).unwrap();
        stage.release_checked(&mut work).unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        assert_eq!(
            std::fs::read(dest.0.join("member-00000000000000000000")).unwrap(),
            expected
        );
        inspected.release_checked().unwrap();
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        work.release_checked().unwrap();
        sibling.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn rotation_preflight_refusal_drains_original_and_temporary_member() {
        // Invalid generation, corrupt existing required member and proposed
        // collision: no create call is admissible for these cases.
        for case in 0..3 {
            let p = Temp::new();
            let ledger = ResourceLedger::new(q());
            let mut g = ledger.admit(Estimate::known(q())).unwrap();
            let (mut root, descriptor, _, _) = setup(&p, &mut g, false);
            let (mut next, manifest, next_active, outcome, bytes) =
                rotation_candidate(descriptor, &mut g);
            let outcome_path =
                p.0.join("data")
                    .join(PhysicalName::object(outcome).unwrap().text());
            let new_wal_path =
                p.0.join("wal")
                    .join(PhysicalName::wal(next_active).unwrap().text());
            let current = std::fs::read(p.0.join("CURRENT.A")).unwrap();
            if case == 0 {
                next.generation = 2;
            } else {
                let mut existing = bytes.clone();
                if case == 1 {
                    existing[0] ^= 1;
                }
                // Only fixture setup, not publication.
                let mut fence = root.acquire(&mut g).unwrap();
                let name = PhysicalName::object(outcome).unwrap();
                let receipt = fence
                    .create_immutable(name.name().unwrap(), &existing, &mut g)
                    .unwrap();
                fence.observe(&receipt, &mut g).unwrap();
                let witness = fence.root_witness();
                fence.release_read_checked(witness, &mut g).unwrap();
            }
            let actual = ReopenInspection::inspect(
                root.acquire(&mut g).unwrap(),
                media(if case == 0 { 2 } else { 3 }),
                meta(),
                &mut g,
            )
            .unwrap();
            let supplied = [StagedInput {
                pair: outcome,
                bytes: &bytes,
            }];
            let inputs = if case == 1 { &[][..] } else { &supplied[..] };
            assert!(actual
                .stage_rotation(next, &manifest, inputs, &mut g)
                .is_err());
            assert_eq!(std::fs::read(p.0.join("CURRENT.A")).unwrap(), current);
            assert!(!p.0.join("CURRENT.B").exists());
            assert!(!new_wal_path.exists());
            assert!(!p
                .0
                .join("manifests")
                .join(PhysicalName::manifest(1).text())
                .exists());
            if case == 0 {
                assert!(!outcome_path.exists());
            } else {
                let existing = std::fs::read(outcome_path).unwrap();
                if case == 1 {
                    assert_ne!(existing, bytes);
                } else {
                    assert_eq!(existing, bytes);
                }
            }
            // Pre-submit refusal with adequate checked cleanup is not a
            // write uncertainty. Actual original exclusive fence release.
            drop(root.acquire(&mut g).unwrap());
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn rotation_every_partial_readback_budget_boundary_settles_and_preserves_original() {
        let mut before_create = 0;
        let mut failed_after_member = 0;
        let mut failed_after_active = 0;
        let mut failed_after_manifest = 0;
        let mut success = 0;
        // Actual bounded work input probes the independent stage cut points;
        // no internal synthetic failure flags or mocked fence outcomes.
        for (work, memory) in [
            (0, 30000),
            (1000, 30000),
            (2500, 30000),
            (4000, 30000),
            (4500, 30000),
            (5000, 30000),
            (5500, 30000),
            (6000, 30000),
            (6500, 30000),
            (7000, 30000),
            (7500, 30000),
            (8000, 30000),
            (8500, 30000),
            (9000, 30000),
            (9500, 30000),
            (10000, 30000),
            (10500, 30000),
            (11000, 30000),
            (20000, 30000),
            (20000, 0),
            (20000, 100),
            (20000, 350),
            (20000, 1000),
        ] {
            let p = Temp::new();
            let ledger = ResourceLedger::new(q());
            let mut g = ledger.admit(Estimate::known(q())).unwrap();
            let (mut root, descriptor, old_active, old_manifest) = setup(&p, &mut g, false);
            let (next, manifest, next_active, outcome, bytes) =
                rotation_candidate(descriptor, &mut g);
            let current = std::fs::read(p.0.join("CURRENT.A")).unwrap();
            let old_path =
                p.0.join("wal")
                    .join(PhysicalName::wal(old_active).unwrap().text());
            let old_bytes = std::fs::read(&old_path).unwrap();
            let outcome_path =
                p.0.join("data")
                    .join(PhysicalName::object(outcome).unwrap().text());
            let new_wal =
                p.0.join("wal")
                    .join(PhysicalName::wal(next_active).unwrap().text());
            let new_manifest = p.0.join("manifests").join(PhysicalName::manifest(1).text());
            let inspection =
                ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                    .unwrap();
            let mut short = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, memory)
                        .with(Dimension::RetainedBytes, memory)
                        .with(Dimension::InputBytes, 10000)
                        .with(Dimension::OutputBytes, 10000)
                        .with(Dimension::WorkUnits, work),
                )
                .unwrap();
            let failed = match inspection.stage_rotation(
                next,
                &manifest,
                &[StagedInput {
                    pair: outcome,
                    bytes: &bytes,
                }],
                &mut short,
            ) {
                Ok(stage) => {
                    assert!(!stage.successor_published());
                    stage.release_checked().unwrap();
                    success += 1;
                    false
                }
                Err(_) => true,
            };
            if failed {
                if new_manifest.exists() {
                    failed_after_manifest += 1;
                } else if new_wal.exists() {
                    failed_after_active += 1;
                } else if outcome_path.exists() {
                    failed_after_member += 1;
                } else {
                    before_create += 1;
                }
                if outcome_path.exists() || new_wal.exists() || new_manifest.exists() {
                    // A possibly submitted immutable stage is retained and
                    // original fixture fenced; no retry or rollback claim.
                    assert!(root.acquire(&mut g).is_err());
                }
            }
            let lock = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(p.0.join("lock"))
                .unwrap();
            lock.try_lock().unwrap();
            lock.unlock().unwrap();
            assert_eq!(std::fs::read(p.0.join("CURRENT.A")).unwrap(), current);
            assert!(!p.0.join("CURRENT.B").exists());
            assert_eq!(std::fs::read(old_path).unwrap(), old_bytes);
            assert_eq!(
                std::fs::read(p.0.join("manifests").join(PhysicalName::manifest(0).text()))
                    .unwrap(),
                old_manifest
            );
            short.release_checked().unwrap();
            g.release_checked().unwrap();
            assert_eq!(
                ledger.snapshot().unwrap().held(),
                Quantities::ZERO,
                "work {work} memory {memory}"
            );
        }
        eprintln!("rotation boundary sweep: before={before_create}, member={failed_after_member}, active={failed_after_active}, manifest={failed_after_manifest}, success={success}");
        assert!(before_create>0 && failed_after_member>0 && failed_after_active>0 && failed_after_manifest>0 && success>0,
            "observed before={before_create}, member={failed_after_member}, active={failed_after_active}, manifest={failed_after_manifest}, success={success}");
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn detached_retained_archive_keeps_original_lock_and_bound_charge() {
        let p = Temp::new();
        let total = q()
            .with(Dimension::WorkUnits, 20_000_000)
            .with(Dimension::MemoryBytes, 2_000_000)
            .with(Dimension::RetainedBytes, 2_000_000);
        let ledger = ResourceLedger::new(total);
        let mut g = ledger.admit(Estimate::known(total)).unwrap();
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 500_000)
            .with(Dimension::RetainedBytes, 500_000)
            .with(Dimension::InputBytes, 20000)
            .with(Dimension::WorkUnits, 8_000_000);
        let (mut work, lineage) = g.split_attempt(bound).unwrap();
        let (mut sibling, _) = g.split_attempt(bound).unwrap();
        let bytes = b"independently pinned detached fixture bytes";
        let digest = crate::checksum::digest(DigestPurpose::Raw, bytes, &mut g).unwrap();
        let archive = NativeDetachedB1::provision(&p.0, bytes, digest, lineage, &mut work).unwrap();
        assert_eq!(archive.archive_bytes(&mut work).unwrap(), bytes);
        let (provider, expected) = work.diagnostic_drain_charge().unwrap();
        let (retention, _) = work.diagnostic_drain_charge().unwrap();
        let (held, marker) = archive
            .retain_after_transient_read(&mut work, provider, retention)
            .unwrap();
        assert!(expected.matches(&marker));
        assert!(held.retention_charge().matches_attempt(&work));
        assert!(!held.retention_charge().matches_attempt(&sibling));
        assert!(held.recheck(&mut sibling).is_err());
        held.recheck(&mut work).unwrap();
        let contender = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        // Original mutation must refuse, including restoration. There is
        // deliberately no Core terminal permit in this owner unit fixture.
        use std::os::unix::fs::PermissionsExt;
        let path = p.0.join("archive-b1");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        let mut changed = bytes.to_vec();
        changed[0] ^= 1;
        std::fs::write(&path, &changed).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o400)).unwrap();
        assert!(held.recheck(&mut work).is_err());
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::write(&path, bytes).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o400)).unwrap();
        assert!(held.recheck(&mut work).is_err());
        sibling.release_checked().unwrap();
        drop(held);
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        // Abandoning the original retained charge cannot qualify known
        // cleanup; the original ledger remains fenced/unresolved.
        let _ = work.release_checked();
        let _ = g.release_checked();
        assert!(ledger.snapshot().is_err());
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn detached_native_roles_bind_actual_original_archive_and_checked_target_disposition() {
        use samueldb_platform::{RestoreLayoutMember as M, RestoreLayoutName as R, Slot};
        let archive_path = Temp::new();
        let destination = Temp::new();
        let invalid = Temp::new();
        let other_path = Temp::new();
        let total = q()
            .with(Dimension::WorkUnits, 30_000_000)
            .with(Dimension::MemoryBytes, 2_000_000)
            .with(Dimension::RetainedBytes, 2_000_000);
        let ledger = ResourceLedger::new(total);
        let mut g = ledger.admit(Estimate::known(total)).unwrap();
        // Native-only role fixture, not a B1 wire oracle: no live DB exists.
        // Backup independently tests canonical actual B1 parsing and replay.
        let (old, _) = genesis(pair(3, 1), &mut g);
        let (selected, man, active, object, object_bytes) = rotation_candidate(old, &mut g);
        let boot = meta().encode(&mut g).unwrap();
        let cur = selected.encode(&mut g).unwrap();
        let hdr = encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: active.writer,
                object: active.object,
            },
            &mut g,
            &AtomicBool::new(false),
        )
        .unwrap();
        let pieces: [&[u8]; 5] = [&boot, &cur, &man, &object_bytes, &hdr];
        let mut expected = Vec::new();
        let mut spans = [(0, 0); 5];
        for (i, piece) in pieces.iter().enumerate() {
            let at = expected.len();
            expected.extend_from_slice(piece);
            spans[i] = (at, expected.len());
        }
        let digest = crate::checksum::digest(DigestPurpose::Raw, &expected, &mut g).unwrap();
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 500_000)
            .with(Dimension::RetainedBytes, 500_000)
            .with(Dimension::InputBytes, 20000)
            .with(Dimension::WorkUnits, 10_000_000);
        let (mut work, lineage) = g.split_attempt(bound).unwrap();
        let (mut sibling, foreign) = g.split_attempt(bound).unwrap();
        assert!(
            NativeDetachedB1::provision(&invalid.0, &expected, [0; 32], lineage, &mut work)
                .is_err()
        );
        assert!(!invalid.0.exists());
        let source =
            NativeDetachedB1::provision(&archive_path.0, &expected, digest, lineage, &mut work)
                .unwrap();
        let other =
            NativeDetachedB1::provision(&other_path.0, &expected, digest, foreign, &mut sibling)
                .unwrap();
        let original = source.archive_bytes(&mut work).unwrap();
        let alternative = other.archive_bytes(&mut sibling).unwrap();
        assert_eq!(original, alternative);
        let mn = PhysicalName::manifest(1);
        let on = PhysicalName::object(object).unwrap();
        let an = PhysicalName::wal(active).unwrap();
        let names = [
            R::StoreMeta,
            R::Current(Slot::B),
            R::Member(mn.name().unwrap()),
            R::Member(on.name().unwrap()),
            R::Member(an.name().unwrap()),
        ];
        let roster = core::array::from_fn::<_, 5, _>(|i| M {
            name: names[i],
            bytes: &original[spans[i].0..spans[i].1],
        });
        let copied = core::array::from_fn::<_, 5, _>(|i| M {
            name: names[i],
            bytes: &alternative[spans[i].0..spans[i].1],
        });
        assert!(source
            .materialize_readonly_layout(&invalid.0, &copied, meta(), selected, lineage, &mut work)
            .is_err());
        assert!(!invalid.0.exists());
        assert!(source
            .materialize_readonly_layout(&invalid.0, &roster, meta(), selected, foreign, &mut work)
            .is_err());
        assert!(!invalid.0.exists());
        let mut wrong = core::array::from_fn::<_, 5, _>(|i| M {
            name: roster[i].name,
            bytes: roster[i].bytes,
        });
        wrong[1].name = R::Current(Slot::A);
        assert!(source
            .materialize_readonly_layout(&invalid.0, &wrong, meta(), selected, lineage, &mut work)
            .is_err());
        assert!(!invalid.0.exists());
        let target = source
            .materialize_readonly_layout(
                &destination.0,
                &roster,
                meta(),
                selected,
                lineage,
                &mut work,
            )
            .unwrap();
        assert!(!archive_path.0.join("Store.meta").exists());
        assert!(!destination.0.join("CURRENT.A").exists());
        assert!(destination.0.join("CURRENT.B").exists());
        for (i, m) in roster.iter().enumerate() {
            let a = target.read_member(i as u64, &mut work).unwrap();
            let b = target.read_member(i as u64, &mut work).unwrap();
            assert_eq!(a.as_slice(), m.bytes);
            assert_eq!(b.as_slice(), m.bytes);
            assert_ne!(a.as_slice().as_ptr(), b.as_slice().as_ptr());
            a.into_charged().release_checked().unwrap();
            b.into_charged().release_checked().unwrap();
        }
        let source_lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(archive_path.0.join("lock"))
            .unwrap();
        let target_lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(destination.0.join("lock"))
            .unwrap();
        assert!(matches!(
            source_lock.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        assert!(matches!(
            target_lock.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        target.release_checked(&mut work).unwrap();
        target_lock.try_lock().unwrap();
        target_lock.unlock().unwrap();
        assert!(matches!(
            source_lock.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        source.release_checked(&mut work).unwrap();
        source_lock.try_lock().unwrap();
        source_lock.unlock().unwrap();
        // Failed original archive identity/content is sticky even if bytes
        // are restored; known read custody can still be disposed.
        use std::os::unix::fs::PermissionsExt;
        let archive_file = other_path.0.join("archive-b1");
        let mut mutated = expected.clone();
        mutated[0] ^= 1;
        std::fs::set_permissions(&archive_file, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::write(&archive_file, mutated).unwrap();
        std::fs::set_permissions(&archive_file, std::fs::Permissions::from_mode(0o400)).unwrap();
        assert!(other.archive_bytes(&mut sibling).is_err());
        std::fs::set_permissions(&archive_file, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::write(&archive_file, &expected).unwrap();
        std::fs::set_permissions(&archive_file, std::fs::Permissions::from_mode(0o400)).unwrap();
        assert!(other.archive_bytes(&mut sibling).is_err());
        assert!(other.release_checked(&mut sibling).is_err());
        sibling.release_checked().unwrap();
        work.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn actual_nonempty_selected_only_layout_preserves_source_and_distinct_readbacks() {
        use samueldb_platform::{RestoreLayoutMember as M, RestoreLayoutName as R, Slot};
        let p = Temp::new();
        let destination = Temp::new();
        let invalid = Temp::new();
        let total = q()
            .with(Dimension::WorkUnits, 10_000_000)
            .with(Dimension::MemoryBytes, 2_000_000)
            .with(Dimension::RetainedBytes, 2_000_000);
        let ledger = ResourceLedger::new(total);
        let mut g = ledger.admit(Estimate::known(total)).unwrap();
        let (mut root, descriptor, _, _) = setup(&p, &mut g, false);
        let (next, manifest, next_active, outcome, outcome_bytes) =
            rotation_candidate(descriptor, &mut g);
        let original =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let staged = original
            .stage_rotation(
                next,
                &manifest,
                &[StagedInput {
                    pair: outcome,
                    bytes: &outcome_bytes,
                }],
                &mut g,
            )
            .unwrap();
        staged.release_checked().unwrap();
        // Test-only physical source fixture setup; no ordinary writer or
        // authority promotion from a staged rotation is implemented.
        {
            let mut fence = root.acquire(&mut g).unwrap();
            let current = next.encode(&mut g).unwrap();
            let prep = fence
                .prepare_replace(
                    Name::immutable(Parent::Root, "test-source-slot").unwrap(),
                    Slot::B,
                    &current,
                    &mut g,
                )
                .unwrap();
            let receipt = fence.execute_replace(prep, &mut g).unwrap();
            fence.observe(&receipt, &mut g).unwrap();
            let witness = fence.root_witness();
            fence.release_read_checked(witness, &mut g).unwrap();
        }
        let source =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(4), meta(), &mut g)
                .unwrap();
        assert_eq!(source.selected(), next);
        let manifest_name = PhysicalName::manifest(1);
        let object_name = PhysicalName::object(outcome).unwrap();
        let wal_name = PhysicalName::wal(next_active).unwrap();
        let meta_bytes = source.meta_member.bytes();
        let current = source.slots[1].as_ref().unwrap().bytes();
        let required = source.required_bytes(0).unwrap();
        let roster = [
            M {
                name: R::StoreMeta,
                bytes: meta_bytes,
            },
            M {
                name: R::Current(Slot::B),
                bytes: current,
            },
            M {
                name: R::Member(manifest_name.name().unwrap()),
                bytes: source.manifest_bytes(),
            },
            M {
                name: R::Member(object_name.name().unwrap()),
                bytes: required,
            },
            M {
                name: R::Member(wal_name.name().unwrap()),
                bytes: source.active_bytes(),
            },
        ];
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 500_000)
            .with(Dimension::RetainedBytes, 500_000)
            .with(Dimension::InputBytes, 20000)
            .with(Dimension::WorkUnits, 3_000_000);
        let (mut work, lineage) = g.split_attempt(bound).unwrap();
        let (mut sibling, foreign) = g.split_attempt(bound).unwrap();
        let wrong = [
            M {
                name: R::StoreMeta,
                bytes: meta_bytes,
            },
            M {
                name: R::Current(Slot::A),
                bytes: current,
            },
            M {
                name: R::Member(manifest_name.name().unwrap()),
                bytes: source.manifest_bytes(),
            },
            M {
                name: R::Member(object_name.name().unwrap()),
                bytes: required,
            },
            M {
                name: R::Member(wal_name.name().unwrap()),
                bytes: source.active_bytes(),
            },
        ];
        assert!(source
            .materialize_readonly_b1_fixture(&invalid.0, &wrong, lineage, &mut work)
            .is_err());
        assert!(!invalid.0.exists());
        assert!(source
            .materialize_readonly_b1_fixture(&invalid.0, &roster, foreign, &mut work)
            .is_err());
        assert!(!invalid.0.exists());
        let layout = source
            .materialize_readonly_b1_fixture(&destination.0, &roster, lineage, &mut work)
            .unwrap();
        assert_eq!(layout.member_count(), 5);
        assert!(destination.0.join("CURRENT.B").exists());
        assert!(!destination.0.join("CURRENT.A").exists());
        assert!(!destination.0.join("manifests").join("man-0").exists());
        // Ordinary FixtureRoot requires fresh exclusive creation, so an
        // existing read-only shaped destination cannot be adopted as writer.
        assert!(FixtureRoot::provision(&destination.0, scope(), &mut g).is_err());
        let source_lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        let target_lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(destination.0.join("lock"))
            .unwrap();
        assert!(matches!(
            source_lock.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        assert!(matches!(
            target_lock.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        for (index, expected) in roster.iter().enumerate() {
            let index = index as u64;
            assert_eq!(layout.name(index), Some(expected.name));
            let a = layout.read_member(index, &mut work).unwrap();
            let b = layout.read_member(index, &mut work).unwrap();
            assert_eq!(a.as_slice(), expected.bytes);
            assert_eq!(b.as_slice(), expected.bytes);
            assert_ne!(a.as_slice().as_ptr(), b.as_slice().as_ptr());
            a.into_charged().release_checked().unwrap();
            b.into_charged().release_checked().unwrap();
        }
        let layout = match layout.try_release_checked(&mut sibling) {
            Err(original) => original,
            Ok(_) => panic!("foreign"),
        };
        layout.recheck(&mut work).unwrap();
        layout.release_checked(&mut work).unwrap();
        target_lock.try_lock().unwrap();
        target_lock.unlock().unwrap();
        assert!(matches!(
            source_lock.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        assert_eq!(
            std::fs::read(destination.0.join("CURRENT.B")).unwrap(),
            current
        );
        source.release_checked().unwrap();
        source_lock.try_lock().unwrap();
        source_lock.unlock().unwrap();
        sibling.release_checked().unwrap();
        work.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "historical-diagnostic-drain-fixture")]
    #[test]
    fn readonly_layout_source_or_target_mutation_latches_refusal_even_if_restored() {
        use samueldb_platform::{RestoreLayoutMember as M, RestoreLayoutName as R, Slot};
        for mutate_source in [false, true] {
            let p = Temp::new();
            let dest = Temp::new();
            let ledger = ResourceLedger::new(q());
            let mut g = ledger.admit(Estimate::known(q())).unwrap();
            let (mut root, _, active, _) = setup(&p, &mut g, false);
            let source =
                ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                    .unwrap();
            let manifest = PhysicalName::manifest(0);
            let wal = PhysicalName::wal(active).unwrap();
            let roster = [
                M {
                    name: R::StoreMeta,
                    bytes: source.meta_member.bytes(),
                },
                M {
                    name: R::Current(Slot::A),
                    bytes: source.slots[0].as_ref().unwrap().bytes(),
                },
                M {
                    name: R::Member(manifest.name().unwrap()),
                    bytes: source.manifest_bytes(),
                },
                M {
                    name: R::Member(wal.name().unwrap()),
                    bytes: source.active_bytes(),
                },
            ];
            let bound = Quantities::ZERO
                .with(Dimension::MemoryBytes, 20000)
                .with(Dimension::RetainedBytes, 20000)
                .with(Dimension::InputBytes, 20000)
                .with(Dimension::WorkUnits, 500000);
            let (mut work, lineage) = g.split_attempt(bound).unwrap();
            let layout = source
                .materialize_readonly_b1_fixture(&dest.0, &roster, lineage, &mut work)
                .unwrap();
            let path = (if mutate_source { &p.0 } else { &dest.0 })
                .join("wal")
                .join(wal.text());
            let original = std::fs::read(&path).unwrap();
            let mut changed = original.clone();
            changed[0] ^= 1;
            std::fs::write(&path, &changed).unwrap();
            assert!(layout.recheck(&mut work).is_err());
            std::fs::write(&path, &original).unwrap();
            assert!(layout.recheck(&mut work).is_err());
            assert!(layout.read_member(0, &mut work).is_err());
            assert!(layout.release_checked(&mut work).is_err());
            let contender = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(dest.0.join("lock"))
                .unwrap();
            contender.try_lock().unwrap();
            contender.unlock().unwrap();
            source.release_checked().unwrap();
            work.release_checked().unwrap();
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn actual_header_only_rotation_stages_but_does_not_publish() {
        let p = Temp::new();
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let (mut root, descriptor, old_active, _) = setup(&p, &mut g, false);
        let current = std::fs::read(p.0.join("CURRENT.A")).unwrap();
        let (new_descriptor, new_manifest, new_active, outcome, outcome_bytes) =
            rotation_candidate(descriptor, &mut g);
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
    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn actual_relocation_sealed_source_and_staged_target_match_physical_cut_without_publication() {
        use samueldb_platform::LocalAuthorityJournal;
        let p = Temp::new();
        let t = Temp::new();
        let j = Temp::new();
        let bound = q()
            .with(Dimension::WorkUnits, 20_000_000)
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::InputBytes, 1_000_000)
            .with(Dimension::OutputBytes, 1_000_000);
        let ledger = ResourceLedger::new(bound);
        let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
        let (old, old_manifest) = genesis(pair(3, 1), &mut owner);
        let (base, base_manifest, active, outcome, outcome_bytes) =
            rotation_candidate(old, &mut owner);
        let cancel = AtomicBool::new(false);
        let mut sealed = f1(
            FileKind::Wal,
            active,
            0x0016,
            b"physical-only reservation",
            &mut owner,
        );
        let prefix =
            crate::checksum::digest(DigestPurpose::WalPrefix, &sealed, &mut owner).unwrap();
        let mut end = [0_u8; 80];
        end[48..].copy_from_slice(&prefix);
        let frame = encode_f1_frame(FileKind::Wal, 0x0014, 1, &end, &mut owner, &cancel).unwrap();
        sealed.extend_from_slice(frame.as_slice());
        frame.release_checked().unwrap();
        let sealed_digest =
            crate::checksum::digest(DigestPurpose::WalObject, &sealed, &mut owner).unwrap();
        let mut source = FixtureRoot::provision(&p.0, scope(), &mut owner).unwrap();
        let mut target = FixtureRoot::provision(&t.0, scope(), &mut owner).unwrap();
        for root in [&mut source, &mut target] {
            let mut fence = root.acquire(&mut owner).unwrap();
            for (name, data) in [
                (
                    Name::store_meta(),
                    meta().encode(&mut owner).unwrap().as_slice(),
                ),
                (
                    PhysicalName::manifest(0).name().unwrap(),
                    old_manifest.as_slice(),
                ),
                (
                    PhysicalName::manifest(1).name().unwrap(),
                    base_manifest.as_slice(),
                ),
                (
                    PhysicalName::object(outcome).unwrap().name().unwrap(),
                    outcome_bytes.as_slice(),
                ),
                (
                    PhysicalName::wal(active).unwrap().name().unwrap(),
                    sealed.as_slice(),
                ),
            ] {
                let created = fence.create_immutable(name, data, &mut owner).unwrap();
                fence.observe(&created, &mut owner).unwrap();
            }
            for (desc, stage) in [(old, "stage-a"), (base, "stage-b")] {
                let encoded = desc.encode(&mut owner).unwrap();
                let prepared = fence
                    .prepare_replace(
                        Name::immutable(Parent::Root, stage).unwrap(),
                        desc.slot(),
                        &encoded,
                        &mut owner,
                    )
                    .unwrap();
                let installed = fence.execute_replace(prepared, &mut owner).unwrap();
                fence.observe(&installed, &mut owner).unwrap();
            }
            let witness = fence.root_witness();
            fence.release_read_checked(witness, &mut owner).unwrap();
        }
        let next_active = pair(10, 1);
        let outcome_digest =
            crate::checksum::digest(DigestPurpose::OutcomeObject, &outcome_bytes, &mut owner)
                .unwrap();
        let descriptor_bytes = |pair: FilePair, kind: u16, len: usize, digest: [u8; 32]| {
            let mut b = Vec::new();
            b.extend_from_slice(&pair.writer);
            b.extend_from_slice(&pair.object.to_le_bytes());
            b.extend_from_slice(&kind.to_le_bytes());
            b.extend_from_slice(&(len as u64).to_le_bytes());
            b.extend_from_slice(&digest);
            b
        };
        let outcome_desc = descriptor_bytes(outcome, 4, outcome_bytes.len(), outcome_digest);
        let sealed_desc = descriptor_bytes(active, 5, sealed.len(), sealed_digest);
        let mut payload = Vec::new();
        payload.extend_from_slice(&[1; 16]);
        payload.extend_from_slice(&2_u64.to_le_bytes());
        payload.extend_from_slice(&base.digest);
        payload.extend_from_slice(&[0; 24]);
        payload.push(1);
        payload.extend_from_slice(&outcome.writer);
        payload.extend_from_slice(&outcome.object.to_le_bytes());
        payload.extend_from_slice(&2_u32.to_le_bytes());
        payload.extend_from_slice(&outcome_desc);
        payload.extend_from_slice(&sealed_desc);
        payload.extend_from_slice(&1_u32.to_le_bytes());
        payload.extend_from_slice(&sealed_desc);
        payload.extend_from_slice(&[0; 48]);
        payload.extend_from_slice(&next_active.writer);
        payload.extend_from_slice(&next_active.object.to_le_bytes());
        payload.extend_from_slice(&0_u64.to_le_bytes());
        payload.extend_from_slice(&sealed_digest);
        let (candidate, candidate_bytes) = manifest(&payload, 2, pair(6, 4), &mut owner);
        let src_endpoint = source.authority_endpoint(&mut owner).unwrap();
        let dst_endpoint = target.authority_endpoint(&mut owner).unwrap();
        let mut cut = Vec::new();
        cut.extend_from_slice(&1_u64.to_le_bytes());
        cut.extend_from_slice(&base.digest);
        cut.extend_from_slice(&[0; 24]);
        cut.extend_from_slice(&[11; 32]);
        cut.extend_from_slice(&[12; 32]);
        cut.extend_from_slice(&2_u128.to_be_bytes());
        cut.extend_from_slice(&active.writer);
        cut.extend_from_slice(&active.object.to_le_bytes());
        cut.extend_from_slice(&1_u64.to_le_bytes());
        cut.extend_from_slice(&sealed_digest);
        let make_record = |tag: u8, generation: u64| {
            let mut bytes = b"SDBRLR01".to_vec();
            bytes.push(tag);
            bytes.extend_from_slice(&[1; 16]);
            bytes.extend_from_slice(&generation.to_le_bytes());
            bytes.extend_from_slice(&[1; 16]);
            bytes.extend_from_slice(&[2; 16]);
            bytes.extend_from_slice(&[3; 32]);
            bytes.extend_from_slice(&src_endpoint.root_identity());
            bytes.extend_from_slice(&active.writer);
            bytes.extend_from_slice(&media(2).provider);
            bytes.extend_from_slice(&dst_endpoint.root_identity());
            bytes.extend_from_slice(&next_active.writer);
            bytes.extend_from_slice(&media(2).provider);
            bytes.extend_from_slice(&cut);
            if tag == 4 {
                bytes.extend_from_slice(&cut);
                bytes.extend_from_slice(&2_u64.to_le_bytes());
                bytes.extend_from_slice(&base.digest);
                bytes.extend_from_slice(&candidate.digest);
                bytes.extend_from_slice(&next_active.writer);
                bytes.extend_from_slice(&next_active.object.to_le_bytes());
                bytes.extend_from_slice(&sealed_digest);
                bytes.extend_from_slice(&0_u64.to_le_bytes());
            }
            bytes
        };
        let frozen = make_record(2, 9);
        let no_writer = make_record(3, 10);
        let prepared = make_record(4, 11);
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let journal = LocalAuthorityJournal::provision(
            &j.0,
            src_endpoint,
            dst_endpoint,
            9,
            &frozen,
            lineage,
            &mut g,
        )
        .unwrap();
        let guard = journal.acquire(9, &frozen, &mut g).unwrap();
        let original =
            ReopenInspection::inspect(source.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        let copied =
            ReopenInspection::inspect(target.acquire(&mut g).unwrap(), media(2), meta(), &mut g)
                .unwrap();
        original
            .verify_relocation_closed_source_fixture(&guard, &mut g)
            .unwrap();
        assert!(copied
            .verify_relocation_closed_source_fixture(&guard, &mut g)
            .is_err());
        // Use a fresh guard: refusal of foreign endpoints does not grant authority.
        guard.release_checked(&mut g).unwrap();
        let mut guard = journal.acquire(9, &frozen, &mut g).unwrap();
        guard
            .compare_append(9, &frozen, 10, &no_writer, &mut g)
            .unwrap();
        guard.release_checked(&mut g).unwrap();
        assert!(journal.acquire(9, &frozen, &mut g).is_err());
        let mut guard = journal.acquire(10, &no_writer, &mut g).unwrap();
        original
            .verify_relocation_closed_source_fixture(&guard, &mut g)
            .unwrap();
        let staged = copied
            .stage_rotation(candidate, &candidate_bytes, &[], &mut g)
            .unwrap();
        assert!(staged
            .verify_relocation_prepared_fixture(&original, &guard, &mut g)
            .is_err());
        guard
            .compare_append(10, &no_writer, 11, &prepared, &mut g)
            .unwrap();
        staged
            .verify_relocation_prepared_fixture(&original, &guard, &mut g)
            .unwrap();
        assert!(!staged.successor_published());
        assert_eq!(
            std::fs::read(t.0.join("CURRENT.B")).unwrap(),
            base.encode(&mut g).unwrap()
        );
        // Release both original handles and the current journal guard, then
        // reopen independently from exact expected bytes under fresh local
        // root fences. Neither CURRENT nor the successor bytes are rewritten.
        staged.release_checked().unwrap();
        original.release_checked().unwrap();
        guard.release_checked(&mut g).unwrap();
        let guard = journal.acquire(11, &prepared, &mut g).unwrap();
        let original =
            ReopenInspection::inspect(source.acquire(&mut g).unwrap(), media(3), meta(), &mut g)
                .unwrap();
        let reopened =
            ReopenInspection::inspect(target.acquire(&mut g).unwrap(), media(3), meta(), &mut g)
                .unwrap();
        let mut wrong_manifest = candidate_bytes.clone();
        wrong_manifest[0] ^= 1;
        assert!(reopened
            .reopen_relocation_prepared_fixture(
                candidate,
                &wrong_manifest,
                &original,
                &guard,
                &mut g
            )
            .is_err());
        let reopened =
            ReopenInspection::inspect(target.acquire(&mut g).unwrap(), media(4), meta(), &mut g)
                .unwrap();
        let staged = reopened
            .reopen_relocation_prepared_fixture(
                candidate,
                &candidate_bytes,
                &original,
                &guard,
                &mut g,
            )
            .unwrap();
        assert_eq!(staged.candidate_manifest_bytes(), candidate_bytes);
        assert_eq!(staged.successor_header_bytes().len(), 64);
        assert!(!staged.successor_published());
        assert_eq!(
            std::fs::read(t.0.join("CURRENT.B")).unwrap(),
            base.encode(&mut g).unwrap()
        );
        let path =
            t.0.join("wal")
                .join(PhysicalName::wal(next_active).unwrap().text());
        let mut changed = std::fs::read(&path).unwrap();
        changed[0] ^= 1;
        std::fs::write(&path, &changed).unwrap();
        assert!(staged
            .verify_relocation_prepared_fixture(&original, &guard, &mut g)
            .is_err());
        staged.release_checked().unwrap();
        let reopened =
            ReopenInspection::inspect(target.acquire(&mut g).unwrap(), media(5), meta(), &mut g)
                .unwrap();
        assert!(reopened
            .reopen_relocation_prepared_fixture(
                candidate,
                &candidate_bytes,
                &original,
                &guard,
                &mut g
            )
            .is_err());
        assert_eq!(std::fs::read(&path).unwrap(), changed);
        std::fs::remove_file(&path).unwrap();
        let reopened =
            ReopenInspection::inspect(target.acquire(&mut g).unwrap(), media(6), meta(), &mut g)
                .unwrap();
        assert!(reopened
            .reopen_relocation_prepared_fixture(
                candidate,
                &candidate_bytes,
                &original,
                &guard,
                &mut g
            )
            .is_err());
        assert!(!path.exists());
        assert_eq!(
            std::fs::read(t.0.join("CURRENT.B")).unwrap(),
            base.encode(&mut g).unwrap()
        );
        original.release_checked().unwrap();
        guard.release_checked(&mut g).unwrap();
        journal.release_checked(&mut g).unwrap();
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    fn actual_reacquired_drained_owner_rejects_equal_foreign_root_and_changed_prefix() {
        use samueldb_platform::DisposableReadParent;
        let p = Temp::new();
        let foreign = Temp::new();
        let bound = q()
            .with(Dimension::WorkUnits, 10_000_000)
            .with(Dimension::InputBytes, 1_000_000)
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000);
        let ledger = ResourceLedger::new(bound);
        let mut g = ledger.admit(Estimate::known(bound)).unwrap();
        let parent = DisposableReadParent::create(&p.0, scope(), &mut g).unwrap();
        let other_parent = DisposableReadParent::create(&foreign.0, scope(), &mut g).unwrap();
        let path = p.0.join("store");
        let other_path = foreign.0.join("store");
        let mut root = FixtureRoot::provision(&path, scope(), &mut g).unwrap();
        let mut other = FixtureRoot::provision(&other_path, scope(), &mut g).unwrap();
        let active = pair(3, 1);
        let physical = PhysicalName::wal(active).unwrap();
        let (descriptor, manifest) = genesis(active, &mut g);
        let header = encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: active.writer,
                object: active.object,
            },
            &mut g,
            &AtomicBool::new(false),
        )
        .unwrap();
        let mut native =
            NativeFence::fresh(root.acquire(&mut g).unwrap(), media(1), meta(), &mut g).unwrap();
        let mut other_native =
            NativeFence::fresh(other.acquire(&mut g).unwrap(), media(1), meta(), &mut g).unwrap();
        let object = native
            .create_active_wal([8; 16], active, &physical, &mut g)
            .unwrap();
        let other_object = other_native
            .create_active_wal([8; 16], active, &physical, &mut g)
            .unwrap();
        native
            .publish_clean_genesis(
                &object,
                &manifest,
                descriptor,
                Name::immutable(Parent::Root, "drain-stage").unwrap(),
                &mut g,
            )
            .unwrap();
        other_native
            .publish_clean_genesis(
                &other_object,
                &manifest,
                descriptor,
                Name::immutable(Parent::Root, "drain-stage").unwrap(),
                &mut g,
            )
            .unwrap();
        let captured = parent.capture_live(&mut g).unwrap();
        let other_captured = other_parent.capture_live(&mut g).unwrap();
        let names = ReadOnlyGenesisCapture::capture(&captured, active, &mut g).unwrap();
        let replacement_names = ReadOnlyGenesisCapture::capture(&captured, active, &mut g).unwrap();
        let other_names = ReadOnlyGenesisCapture::capture(&other_captured, active, &mut g).unwrap();
        assert!(captured.acquire_read(&mut g).is_err());
        let drained = native
            .drain_private_staging_fixture(object, &header, &mut g)
            .unwrap();
        let other_drained = other_native
            .drain_private_staging_fixture(other_object, &header, &mut g)
            .unwrap();
        let inspected = ReadOnlyGenesisInspection::inspect(
            captured.acquire_read(&mut g).unwrap(),
            names,
            meta(),
            &mut g,
        )
        .unwrap();
        let other_inspected = ReadOnlyGenesisInspection::inspect(
            other_captured.acquire_read(&mut g).unwrap(),
            other_names,
            meta(),
            &mut g,
        )
        .unwrap();
        inspected
            .verify_drained_fixture(&drained, &header, &mut g)
            .unwrap();
        other_inspected
            .verify_drained_fixture(&other_drained, &header, &mut g)
            .unwrap();
        assert!(other_inspected
            .verify_drained_fixture(&drained, &header, &mut g)
            .is_err());
        assert!(inspected
            .verify_drained_fixture(&other_drained, &header, &mut g)
            .is_err());
        let mut wrong = header;
        wrong[0] ^= 1;
        assert!(inspected
            .verify_drained_fixture(&drained, &wrong, &mut g)
            .is_err());
        let proof = inspected
            .capture_drained_fixture(&drained, &header, &mut g)
            .unwrap();
        proof
            .check_exact_source(&inspected, &drained, &mut g)
            .unwrap();
        let bytes = proof.read(&mut g).unwrap();
        assert_eq!(bytes.store_meta_bytes(), meta().encode(&mut g).unwrap());
        assert_eq!(
            bytes.current_descriptor_bytes(),
            descriptor.encode(&mut g).unwrap()
        );
        assert_eq!(bytes.manifest_bytes(), manifest);
        assert_eq!(bytes.active_bytes(), header);
        assert!(proof
            .check_exact_source(&other_inspected, &other_drained, &mut g)
            .is_err());
        assert!(proof
            .check_exact_source(&inspected, &other_drained, &mut g)
            .is_err());
        proof.recheck(&mut g).unwrap();
        let file = path.join("wal").join(physical.text());
        std::fs::write(&file, wrong).unwrap();
        assert!(proof.recheck(&mut g).is_err());
        std::fs::write(&file, header).unwrap();
        assert!(proof.read(&mut g).is_err());
        assert!(inspected
            .capture_drained_fixture(&drained, &header, &mut g)
            .is_err());
        inspected.release_checked().unwrap();
        // Original held capture prevents inode reuse; a byte-identical newly
        // created physical file under the original name cannot replace it.
        std::fs::rename(&file, path.join("old-wal-fixture")).unwrap();
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut replacement = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&file)
            .unwrap();
        replacement.write_all(&header).unwrap();
        drop(replacement);
        assert!(ReadOnlyGenesisInspection::inspect(
            captured.acquire_read(&mut g).unwrap(),
            replacement_names,
            meta(),
            &mut g
        )
        .is_err());
        let other_proof = other_inspected
            .capture_drained_fixture(&other_drained, &header, &mut g)
            .unwrap();
        other_proof.recheck(&mut g).unwrap();
        let foreign_ledger = ResourceLedger::new(bound);
        let mut wrong_grant = foreign_ledger.admit(Estimate::known(bound)).unwrap();
        assert!(other_proof.read(&mut wrong_grant).is_err());
        wrong_grant.release_checked().unwrap();
        assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert!(other_proof.read(&mut g).is_err());
        other_inspected.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    fn actual_private_complete_inventory_disposition_and_exclusive_recheck_refuse_extra_members() {
        use samueldb_platform::DisposableReadParent;
        let bound = q()
            .with(Dimension::WorkUnits, 50_000_000)
            .with(Dimension::InputBytes, 2_000_000)
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000);
        let mut known: Option<NativePrivateReadDisposed> = None;
        for mode in 0..7 {
            let ledger = ResourceLedger::new(bound);
            let mut g = ledger.admit(Estimate::known(bound)).unwrap();
            let p = Temp::new();
            let parent = DisposableReadParent::create(&p.0, scope(), &mut g).unwrap();
            let path = p.0.join("store");
            let mut root = FixtureRoot::provision(&path, scope(), &mut g).unwrap();
            let active = pair(3, 1);
            let physical = PhysicalName::wal(active).unwrap();
            let (descriptor, manifest) = genesis(active, &mut g);
            let header = encode_f1_header(
                F1Header {
                    kind: FileKind::Wal,
                    writer: active.writer,
                    object: active.object,
                },
                &mut g,
                &AtomicBool::new(false),
            )
            .unwrap();
            let mut native =
                NativeFence::fresh(root.acquire(&mut g).unwrap(), media(1), meta(), &mut g)
                    .unwrap();
            let object = native
                .create_active_wal([8; 16], active, &physical, &mut g)
                .unwrap();
            native
                .publish_clean_genesis(
                    &object,
                    &manifest,
                    descriptor,
                    Name::immutable(Parent::Root, "drain-stage").unwrap(),
                    &mut g,
                )
                .unwrap();
            let captured = parent.capture_live(&mut g).unwrap();
            let shared_names = ReadOnlyGenesisCapture::capture(&captured, active, &mut g).unwrap();
            let exclusive_names =
                ReadOnlyGenesisCapture::capture(&captured, active, &mut g).unwrap();
            let drained = native
                .drain_private_staging_fixture(object, &header, &mut g)
                .unwrap();
            let read = ReadOnlyGenesisInspection::inspect(
                captured.acquire_read(&mut g).unwrap(),
                shared_names,
                meta(),
                &mut g,
            )
            .unwrap();
            let existing = path.join("data").join("unexpected-fixture");
            if mode == 1 {
                // Complete captured known roster is exact; a physical extra
                // is not silently skipped despite unchanged known bytes.
                let proof = read
                    .capture_drained_fixture(&drained, &header, &mut g)
                    .unwrap();
                proof.recheck_complete_inventory(&mut g).unwrap();
                std::fs::write(&existing, b"extra").unwrap();
                assert!(proof.recheck_complete_inventory(&mut g).is_err());
                std::fs::remove_file(&existing).unwrap();
                assert!(proof.read_complete_inventory(&mut g).is_err());
                assert!(read
                    .dispose_private_settlement_fixture(&drained, &header, &mut g)
                    .is_err());
                exclusive_names.release_checked().unwrap();
                let contender = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(path.join("lock"))
                    .unwrap();
                contender.try_lock().unwrap();
                contender.unlock().unwrap();
                g.release_checked().unwrap();
                assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
                continue;
            }
            let proof = read
                .capture_drained_fixture(&drained, &header, &mut g)
                .unwrap();
            assert_eq!(
                proof
                    .read_complete_inventory(&mut g)
                    .unwrap()
                    .active_bytes(),
                header
            );
            assert!(captured.acquire_exclusive_observation(&mut g).is_err());
            proof.recheck_complete_inventory(&mut g).unwrap();
            let disposed = read
                .dispose_private_settlement_fixture(&drained, &header, &mut g)
                .unwrap();
            assert!(disposed.matches_drained(&drained));
            if let Some(prior) = &known {
                assert!(!prior.matches_drained(&drained));
            }
            let contender = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(path.join("lock"))
                .unwrap();
            contender.try_lock().unwrap();
            assert!(captured.acquire_exclusive_observation(&mut g).is_err());
            contender.unlock().unwrap();
            let exclusive = ReadOnlyGenesisInspection::inspect(
                captured.acquire_exclusive_observation(&mut g).unwrap(),
                exclusive_names,
                meta(),
                &mut g,
            )
            .unwrap();
            assert!(matches!(
                contender.try_lock(),
                Err(std::fs::TryLockError::WouldBlock)
            ));
            exclusive
                .verify_private_exclusive_fixture(&disposed, &drained, &header, &mut g)
                .unwrap();
            if mode >= 2 {
                let mut wrong = header;
                wrong[0] ^= 1;
                if mode == 4 {
                    assert!(exclusive
                        .qualify_private_successor_fixture(disposed, drained, &wrong, &mut g)
                        .is_err());
                    contender.try_lock().unwrap();
                    contender.unlock().unwrap();
                    g.release_checked().unwrap();
                    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
                    continue;
                }
                let custody = exclusive
                    .qualify_private_successor_fixture(disposed, drained, &header, &mut g)
                    .unwrap();
                assert!(matches!(
                    contender.try_lock(),
                    Err(std::fs::TryLockError::WouldBlock)
                ));
                assert!(custody
                    .original_disposition()
                    .matches_drained(custody.original_drain()));
                custody.check_exact_expected(&header, &mut g).unwrap();
                let observed = custody.read(&mut g).unwrap();
                assert_eq!(observed.store_meta_bytes(), meta().encode(&mut g).unwrap());
                assert_eq!(
                    observed.current_descriptor_bytes(),
                    descriptor.encode(&mut g).unwrap()
                );
                assert_eq!(observed.manifest_bytes(), manifest);
                assert_eq!(observed.active_bytes(), header);
                if mode == 2 {
                    std::fs::write(&existing, b"unexpected-custody-member").unwrap();
                    assert!(custody.recheck(&mut g).is_err());
                    std::fs::remove_file(&existing).unwrap();
                } else if mode == 3 {
                    assert!(custody.check_exact_expected(&wrong, &mut g).is_err());
                } else if mode == 6 {
                    let active_path = path.join("wal").join(physical.text());
                    std::fs::write(&active_path, wrong).unwrap();
                    assert!(custody.recheck(&mut g).is_err());
                    std::fs::write(&active_path, header).unwrap();
                }
                if mode == 5 {
                    custody.recheck(&mut g).unwrap();
                } else {
                    assert!(custody.read(&mut g).is_err());
                }
                assert!(matches!(
                    contender.try_lock(),
                    Err(std::fs::TryLockError::WouldBlock)
                ));
                if mode == 5 {
                    custody.release_checked(&mut g).unwrap();
                } else {
                    assert!(custody.release_checked(&mut g).is_err());
                }
                contender.try_lock().unwrap();
                contender.unlock().unwrap();
                assert_eq!(
                    std::fs::read(path.join("CURRENT.A")).unwrap(),
                    descriptor.encode(&mut g).unwrap()
                );
                assert_eq!(
                    std::fs::read(path.join("wal").join(physical.text())).unwrap(),
                    header
                );
                g.release_checked().unwrap();
                assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
                continue;
            }
            // Check fresh actual complete namespace under exclusive custody.
            std::fs::write(&existing, b"unexpected-current-member").unwrap();
            assert!(exclusive
                .verify_private_exclusive_fixture(&disposed, &drained, &header, &mut g)
                .is_err());
            std::fs::remove_file(&existing).unwrap();
            assert!(exclusive
                .verify_private_exclusive_fixture(&disposed, &drained, &header, &mut g)
                .is_err());
            exclusive.release_read_observation_checked(&mut g).unwrap();
            contender.try_lock().unwrap();
            contender.unlock().unwrap();
            assert_eq!(
                std::fs::read(path.join("CURRENT.A")).unwrap(),
                descriptor.encode(&mut g).unwrap()
            );
            assert_eq!(
                std::fs::read(path.join("wal").join(physical.text())).unwrap(),
                header
            );
            known = Some(disposed);
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }
    #[cfg(feature = "private-staging-dispatch-fixture")]
    #[test]
    fn continued_private_suffix_requires_exact_physical_ordinal_begin_mutations_commit() {
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let c = AtomicBool::new(false);
        let make = |kind, ordinal, g: &mut RequestGrant<'_>| {
            let frame = encode_f1_frame(
                FileKind::Wal,
                kind,
                ordinal,
                b"physical-only opaque fixture",
                g,
                &c,
            )
            .unwrap();
            let bytes = frame.as_slice().to_vec();
            frame.release_checked().unwrap();
            bytes
        };
        let begin = make(0x0010, 7, &mut g);
        let mutation = make(0x0011, 8, &mut g);
        let commit = make(0x0013, 9, &mut g);
        let mut suffix = begin.clone();
        suffix.extend_from_slice(&mutation);
        suffix.extend_from_slice(&commit);
        verify_private_suffix(&suffix, 7, 9, &mut g).unwrap();
        assert!(verify_private_suffix(&suffix, 6, 9, &mut g).is_err());
        assert!(verify_private_suffix(&suffix, 7, 10, &mut g).is_err());
        assert!(verify_private_suffix(&suffix[..suffix.len() - 1], 7, 9, &mut g).is_err());
        let mut wrong = begin.clone();
        wrong.extend_from_slice(&make(0x0014, 8, &mut g));
        assert!(verify_private_suffix(&wrong, 7, 8, &mut g).is_err());
        let mut empty = begin;
        empty.extend_from_slice(&make(0x0013, 8, &mut g));
        assert!(verify_private_suffix(&empty, 7, 8, &mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    #[test]
    fn next_read_requires_complete_original_pair_digest_and_terminal_ordinal() {
        let ledger = ResourceLedger::new(q());
        let mut g = ledger.admit(Estimate::known(q())).unwrap();
        let original = pair(4, 9);
        let c = AtomicBool::new(false);
        let mut full = f1(FileKind::Wal, original, 0x0010, b"begin", &mut g);
        for (kind, ordinal, payload) in [
            (0x0011, 1, b"mutation".as_slice()),
            (0x0013, 2, b"commit".as_slice()),
        ] {
            let frame = encode_f1_frame(FileKind::Wal, kind, ordinal, payload, &mut g, &c).unwrap();
            full.extend_from_slice(frame.as_slice());
            frame.release_checked().unwrap();
        }
        let length = u64::try_from(full.len()).unwrap();
        let digest =
            crate::checksum::digest(samueldb_encoding::DigestPurpose::WalObject, &full, &mut g)
                .unwrap();
        let terminal = samueldb_storage_api::PrivateDispatchCommitCoordinates {
            transaction: [2; 16],
            position: 2,
            wal_writer: original.writer,
            wal_object: original.object,
            wal_ordinal: 2,
            effect_count: 1,
        };
        verify_retired_row_prefix(&full, &full, original, length, digest, terminal, &mut g)
            .unwrap();
        assert!(verify_retired_row_prefix(
            &full,
            &full,
            original,
            length,
            digest,
            samueldb_storage_api::PrivateDispatchCommitCoordinates {
                wal_ordinal: 1,
                ..terminal
            },
            &mut g
        )
        .is_err());
        assert!(verify_retired_row_prefix(
            &full,
            &full,
            pair(5, 9),
            length,
            digest,
            terminal,
            &mut g
        )
        .is_err());
        assert!(verify_retired_row_prefix(
            &full, &full, original, length, [0; 32], terminal, &mut g
        )
        .is_err());
        let mut changed = full.clone();
        changed[64] ^= 1;
        assert!(verify_retired_row_prefix(
            &full, &changed, original, length, digest, terminal, &mut g
        )
        .is_err());
        assert!(verify_retired_row_prefix(
            &full[..full.len() - 1],
            &full[..full.len() - 1],
            original,
            length,
            digest,
            terminal,
            &mut g
        )
        .is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
