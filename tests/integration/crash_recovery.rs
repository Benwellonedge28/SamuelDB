//! Selected private Native owner fixture and exact retained-root recovery verification.
#![forbid(unsafe_code)]
#[cfg(all(
    feature = "d1c-crash-recovery-verify",
    feature = "d1c-process-crash-verify"
))]
compile_error!("select one exact D1C process or recovery test fixture");
// Exact reviewed ID1 golden bytes frozen independently from the observed store.
pub(crate) mod bytes {
    pub const A: &[u8] = &[
        83, 68, 66, 77, 69, 84, 65, 49, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
        12, 13, 14, 15, 16, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 7, 0,
        0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 138, 42, 134, 47,
    ];
    pub const B: &[u8] = &[
        8, 104, 3, 2, 1, 1, 3, 2, 1, 1, 3, 2, 1, 1, 6, 5, 105, 116, 101, 109, 115, 8, 83, 7, 16, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 8, 63, 8, 28, 7, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 1, 6, 2, 105, 100, 3, 2, 1, 1, 1, 0, 8, 31, 7, 16, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 6, 5, 112, 114, 105, 99, 101, 3, 2, 1, 2, 2, 0,
    ];
    pub const D: &[u8] = &[
        213, 49, 101, 116, 26, 204, 112, 195, 35, 150, 37, 217, 100, 224, 98, 70, 0, 40, 128, 178,
        255, 254, 239, 197, 242, 220, 62, 105, 189, 151, 181, 197,
    ];
    pub const E: &[u8] = &[
        83, 68, 66, 87, 65, 76, 48, 49, 1, 0, 0, 0, 64, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 7, 0, 0, 0,
        0, 0, 0, 0, 22, 150, 140, 238, 0, 0, 0, 0,
    ];
    pub const H: &[u8] = &[
        83, 68, 66, 87, 65, 76, 48, 49, 1, 0, 0, 0, 64, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 7, 0, 0, 0,
        0, 0, 0, 0, 22, 150, 140, 238, 0, 0, 0, 0, 22, 0, 0, 0, 143, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 48, 48, 48, 48, 48, 48, 48, 48,
        48, 48, 48, 48, 48, 48, 48, 48, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0,
        0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 12, 0, 0, 0, 6, 10, 100,
        49, 99, 46, 99, 114, 101, 97, 116, 101, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80,
        80, 80, 80, 3, 0, 0, 0, 7, 1, 65, 213, 49, 101, 116, 26, 204, 112, 195, 35, 150, 37, 217,
        100, 224, 98, 70, 0, 40, 128, 178, 255, 254, 239, 197, 242, 220, 62, 105, 189, 151, 181,
        197, 123, 103, 185, 114,
    ];
    pub const J: &[u8] = &[
        83, 68, 66, 77, 65, 78, 48, 49, 1, 0, 0, 0, 64, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 1, 0, 0, 0,
        0, 0, 0, 0, 35, 76, 191, 146, 0, 0, 0, 0, 1, 0, 0, 0, 153, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 7, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 28, 211, 210, 242,
    ];
    pub const K: &[u8] = &[
        83, 68, 66, 67, 85, 82, 48, 49, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
        12, 13, 14, 15, 16, 0, 0, 0, 0, 0, 0, 0, 0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
        28, 29, 30, 31, 1, 0, 0, 0, 0, 0, 0, 0, 230, 130, 195, 111, 134, 231, 170, 2, 233, 205, 79,
        88, 249, 187, 250, 229, 38, 152, 147, 238, 163, 149, 250, 209, 231, 64, 248, 255, 75, 141,
        104, 187, 125, 228, 75, 241,
    ];
}
use core::{
    cell::{Cell, RefCell},
    sync::atomic::AtomicBool,
};
use samueldb_catalog::{
    CreationSpec, DurableCatalogCandidate, DurableCatalogScope, DurableCreateBasis,
};
use samueldb_checkpoint::{
    parse_manifest, prepare_mixed_checkpoint, CoherentCut, CutObservation, ObservedMaterialization,
    SelectedAllocationOutcome,
};
use samueldb_core::{
    context::*,
    database_builder::DurableOpenRequest,
    database_id::{HostRootIdentity, StoreId},
    version::DurableVersion,
    *,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_platform::{Fence, FixtureRoot, FixtureScope, Name, Parent, ReadOutcome, Slot};
use samueldb_recovery::{replay_reopened_candidate, PhysicalCoordinate, RecoveryCut};
use samueldb_registry::{
    D1cConformanceEvidence, Descriptor, LocalScope, Registry, ReviewedD1cStaticRecord, Role,
};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_schema::FieldDeclaration;
use samueldb_security::{
    DurableAction, DurableActionSet, DurablePolicy, DurablePrincipal, ObjectScope,
};
use samueldb_storage_api::{DurableConfig, MediaFacts, MediaReview, MediaTuple};
use samueldb_storage_native::{
    CurrentDescriptor, FilePair, NativeFence, NativeInstance, NativeObject, NativePort,
    PhysicalName, ReopenInspection, StoreMeta,
};
use samueldb_transaction::{
    DurableCreateStage, LocalCreateCoordinator, LocalCreateProgress, LocalWalTarget, ReplayState,
};
use samueldb_types::DeclaredType;
use samueldb_wal::{scan_segment, Record, WalContext};
use std::{
    io::Write,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
};
const STORE: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const WRITER: [u8; 16] = [
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
];
const TX: [u8; 16] = [48; 16];
const PHYSICAL: [u8; 16] = [7; 16];
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
pub(crate) fn budget(n: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, n)
        .with(Dimension::RetainedBytes, n)
        .with(Dimension::WorkUnits, n)
        .with(Dimension::InputBytes, n)
        .with(Dimension::OutputBytes, n)
        .with(Dimension::BufferedRows, n)
        .with(Dimension::NestingDepth, n)
        .with(Dimension::DurationTicks, n)
}
pub(crate) fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
    l.admit(Estimate::known(budget(5_000_000))).unwrap()
}
fn context() -> WalContext {
    WalContext {
        store: STORE,
        writer: WRITER,
        object: 7,
        preceding_sealed_digest: [0; 32],
        previous_commit: 0,
    }
}
pub(crate) fn pair() -> FilePair {
    FilePair {
        writer: WRITER,
        object: 7,
    }
}
pub(crate) fn meta() -> StoreMeta {
    StoreMeta {
        store: STORE,
        provider16: [0x20; 16],
    }
}
pub(crate) fn scope() -> FixtureScope {
    FixtureScope {
        provider: [0x20; 16],
        qualification_generation: 1,
        closed_private_parent: true,
        all_writers_cooperative: true,
        stable_mount: true,
    }
}
type Coordinator<'h, 'r, 'p, 'n, 'a> =
    LocalCreateCoordinator<'h, 'a, NativePort<'r, 'p, 'n, 'h, 'a>>;
struct Inner<'h, 'r, 'p, 'n, 'a, 's> {
    cat: DurableCatalogScope<'h, 'a>,
    principal: DurablePrincipal<'h, 'a, 's>,
    initial: RefCell<Option<(NativeInstance<'h, 'a>, NativeObject<'n>)>>,
    native: RefCell<NativeFence<'r, 'p, 'a>>,
    coordinator: RefCell<Option<Coordinator<'h, 'r, 'p, 'n, 'a>>>,
    config: DurableConfig,
    review: MediaReview,
}
struct Owner<'h, 'r, 'p, 'n, 'a, 's> {
    host: HostRootIdentity<'h, 'a>,
    policy: &'s DurablePolicy<'s>,
    platform: RefCell<Option<Fence<'r, 'p>>>,
    name: &'n PhysicalName,
    observed_media: &'n Cell<Option<MediaTuple>>,
    #[cfg(feature = "d1c-process-crash-verify")]
    cut: Cut,
    #[cfg(feature = "d1c-process-crash-verify")]
    pause: fn(samueldb_storage_native::ProcessCrashFixtureCut),
}
impl<'h, 'r, 'p: 'r, 'n, 'a: 'h, 's> DurableEnginePort<'a> for Owner<'h, 'r, 'p, 'n, 'a, 's> {
    type InstanceToken = Inner<'h, 'r, 'p, 'n, 'a, 's>;
    type RecoveryProof = ();
    type ReadRequest = ();
    type ReadResult = ();
    type WriteRequest = u8;
    type WriteResult = ();
    type ReservationRequest = ();
    type ReservationResult = ();
    type ResolveResult = ();
    fn initialize<'x>(
        &self,
        p: &'x DurableOpenPermit<'x, 'a>,
        mut g: RequestGrant<'a>,
    ) -> Result<(Self::InstanceToken, DurableOpenObservation<'x, 'a, ()>)> {
        let cat = DurableCatalogScope::from_open(p, &self.host, &mut g)?;
        let principal = DurablePrincipal::bind_open(self.policy, p, &self.host, &mut g)?;
        let id = p.identity();
        let media = MediaTuple {
            store: id.store_id().bytes(),
            incarnation: id.incarnation(),
            provider: id.provider(),
            generation: id.generation(),
            fence: 1,
            namespace: 1,
        };
        self.observed_media.set(Some(media));
        let platform = self.platform.borrow_mut().take().ok_or_else(denied)?;
        let mut native = NativeFence::fresh(platform, media, meta(), &mut g)?;
        let object = native.create_active_wal(PHYSICAL, pair(), self.name, &mut g)?;
        let d = CurrentDescriptor::verify(STORE, Slot::A, bytes::K, &mut g)?;
        let _published = native.publish_clean_genesis(
            &object,
            bytes::J,
            d,
            Name::immutable(Parent::Root, "current-stage")?,
            &mut g,
        )?;
        let instance = native.bind_open_for_host(p, &self.host, &g)?;
        let review = MediaReview::compare(
            media,
            MediaFacts {
                file: Some(media),
                parent: Some(media),
                writer: Some(media),
                replacement: Some(media),
            },
        )?;
        let config = DurableConfig::mode3(media, 3)?;
        g.release_checked()?;
        Ok((
            Inner {
                cat,
                principal,
                initial: RefCell::new(Some((instance, object))),
                native: RefCell::new(native),
                coordinator: RefCell::new(None),
                config,
                review,
            },
            DurableOpenObservation::from_owner(p, 0, 0, ()),
        ))
    }
    fn verify_recovered(
        &self,
        p: &DurableOpenPermit<'_, 'a>,
        _: &Self::InstanceToken,
        _: &DurableOpenObservation<'_, 'a, ()>,
    ) -> Result<()> {
        let m = self.observed_media.get().ok_or_else(denied)?;
        if m.store != p.identity().store_id().bytes() || m.incarnation != p.identity().incarnation()
        {
            return Err(denied());
        }
        Ok(())
    }
    fn read<'x>(
        &self,
        p: &'x DurableAttempt<'x, 'a>,
        _: &Self::InstanceToken,
        _: (),
        g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'x, 'a, ()>> {
        g.release_checked()?;
        Ok(DurableObservation::from_owner(
            p,
            DurableDisposition::Refused(denied()),
        ))
    }
    fn write<'x>(
        &self,
        p: &'x DurableAttempt<'x, 'a>,
        i: &Self::InstanceToken,
        case: u8,
        mut g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'x, 'a, ()>> {
        let c = AtomicBool::new(false);
        if case == 0 {
            let mut state = ReplayState::from_seed(STORE, 0, 0, 1, None, 4, &mut g)?;
            state.finish_seed()?;
            let fields = [
                FieldDeclaration::new("id", DeclaredType::Integer, false, true)?,
                FieldDeclaration::new("price", DeclaredType::Decimal, true, false)?,
            ];
            let creation = CreationSpec::Relation {
                name: "items",
                fields: &fields,
            };
            let basis = DurableCreateBasis {
                expected_epoch: 0,
                current_epoch: 0,
                current_frontier: 0,
                allocation_h: 1,
                stage_empty: true,
                committed: &[],
                complete_inventory: true,
            };
            let stage = DurableCreateStage::prepare(
                &state,
                &i.cat,
                &i.principal,
                p,
                &creation,
                basis,
                &mut g,
                &c,
            )?;
            assert_eq!(stage.canonical_descriptor(), bytes::B);
            let root = DurableCatalogCandidate::empty_private(&i.cat, p, 4, &mut g)?;
            let (instance, object) = i.initial.borrow_mut().take().ok_or_else(denied)?;
            #[cfg(feature = "d1c-process-crash-verify")]
            let port = match self.cut {
                Cut::Partial => NativePort::for_process_crash_fixture(
                    samueldb_storage_native::ProcessCrashFixtureCut::PartialAppend {
                        prefix_bytes: PARTIAL_RESERVE_BYTES,
                    },
                    self.pause,
                ),
                Cut::LostBarrier => NativePort::for_process_crash_fixture(
                    samueldb_storage_native::ProcessCrashFixtureCut::BeforeFileBarrier,
                    self.pause,
                ),
                _ => NativePort::new(),
            };
            #[cfg(not(feature = "d1c-process-crash-verify"))]
            let port = NativePort::new();
            let coordinator =
                LocalCreateCoordinator::new(stage, state, root, port, instance, object)?;
            assert_eq!(coordinator.coordinates(), (0, 0, 1));
            assert!(coordinator.catalog_candidate().is_none());
            *i.coordinator.borrow_mut() = Some(coordinator);
            g.release_checked()?;
            return Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Refused(denied()),
            ));
        }
        if case != 1 {
            return Err(denied());
        }
        let mut keep = i.coordinator.borrow_mut();
        let owner = keep.as_mut().ok_or_else(denied)?;
        let reserved = owner.reserved_prefix_len().ok_or_else(denied)?;
        assert_eq!(reserved, 227);
        let mut fence = i.native.borrow_mut();
        let prefix = match fence.read_wal(owner.object(), 0, reserved as u64, &mut g)? {
            ReadOutcome::Complete(b) => b,
            _ => panic!("missing exact reservation"),
        };
        let target = LocalWalTarget {
            attempt: p,
            config: &i.config,
            review: &i.review,
            physical_id: PHYSICAL,
            sequence: 2,
            context: context(),
        };
        assert_eq!(
            owner.commit(
                &i.principal,
                target,
                prefix.as_slice(),
                &mut fence,
                &mut g,
                &c
            )?,
            LocalCreateProgress::InstalledPrivate
        );
        assert_eq!(owner.coordinates(), (1, 1, 2));
        assert_eq!(owner.catalog_candidate().unwrap().coordinates(), (1, 1, 2));
        prefix.into_charged().release_checked()?;
        g.release_checked()?;
        // Deliberately do not publish public terminal receipt even after exact private owner commit.
        Ok(DurableObservation::from_owner(
            p,
            DurableDisposition::DecidedUnpublished,
        ))
    }
    fn reserve<'x>(
        &self,
        p: &'x DurableAttempt<'x, 'a>,
        i: &Self::InstanceToken,
        _: (),
        mut g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'x, 'a, ()>> {
        let mut keep = i.coordinator.borrow_mut();
        let owner = keep.as_mut().ok_or_else(denied)?;
        let mut fence = i.native.borrow_mut();
        let prefix = match fence.read_wal(owner.object(), 0, 64, &mut g)? {
            ReadOutcome::Complete(b) => b,
            _ => panic!("missing actual genesis header"),
        };
        let target = LocalWalTarget {
            attempt: p,
            config: &i.config,
            review: &i.review,
            physical_id: PHYSICAL,
            sequence: 1,
            context: context(),
        };
        let progress = owner.reserve(
            &i.principal,
            target,
            TX,
            prefix.as_slice(),
            &mut fence,
            &mut g,
            &AtomicBool::new(false),
        )?;
        #[cfg(feature = "d1c-process-crash-verify")]
        if matches!(self.cut, Cut::Partial | Cut::LostBarrier) {
            // Only reached when the selected private fixture pause returned.
            // The original uncertain owner remains retained/fenced; independent
            // known scratch/grant cleanup still settles.
            assert_eq!(progress, LocalCreateProgress::Uncertain);
            assert_eq!(owner.coordinates(), (0, 0, 1));
            assert!(owner.catalog_candidate().is_none());
            assert!(owner.reserved_prefix_len().is_none());
            prefix.into_charged().release_checked()?;
            g.release_checked()?;
            return Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Unresolved,
            ));
        }
        assert_eq!(progress, LocalCreateProgress::ReservedPrivate);
        assert_eq!(owner.coordinates(), (0, 0, 2));
        assert!(owner.catalog_candidate().is_none());
        prefix.into_charged().release_checked()?;
        g.release_checked()?;
        Ok(DurableObservation::from_owner(
            p,
            DurableDisposition::Completed(()),
        ))
    }
    fn resolve<'x>(
        &self,
        p: &'x DurableAttempt<'x, 'a>,
        _: &Self::InstanceToken,
        g: RequestGrant<'a>,
    ) -> Result<DurableObservation<'x, 'a, DurableResolveResult<()>>> {
        g.release_checked()?;
        Ok(DurableObservation::from_owner(
            p,
            DurableDisposition::Completed(DurableResolveResult::Unknown),
        ))
    }
    fn failed_initialize_drain<'x>(
        &self,
        p: &'x DurableCleanupPermit<'x, 'a>,
    ) -> Result<DurableDrainObservation<'x, 'a>> {
        Ok(DurableDrainObservation::from_owner(p, false))
    }
    fn close_admission(
        &self,
        _: &DurableCleanupPermit<'_, 'a>,
        _: &Self::InstanceToken,
    ) -> Result<()> {
        Ok(())
    }
    fn retire<'x>(
        &self,
        p: &'x DurableCleanupPermit<'x, 'a>,
        _: &Self::InstanceToken,
    ) -> Result<DurableDrainObservation<'x, 'a>> {
        Ok(DurableDrainObservation::from_owner(p, false))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    Before,
    Reserve,
    Commit,
    #[cfg(feature = "d1c-process-crash-verify")]
    Partial,
    #[cfg(feature = "d1c-process-crash-verify")]
    LostBarrier,
}
impl Cut {
    pub(crate) fn arg(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::Reserve => "reserve",
            Self::Commit => "commit",
            #[cfg(feature = "d1c-process-crash-verify")]
            Self::Partial => "partial",
            #[cfg(feature = "d1c-process-crash-verify")]
            Self::LostBarrier => "lost-barrier",
        }
    }
    fn coords(self) -> (u64, u64, u128) {
        match self {
            Self::Before => (0, 0, 1),
            Self::Reserve => (0, 0, 2),
            Self::Commit => (1, 1, 2),
            #[cfg(feature = "d1c-process-crash-verify")]
            Self::Partial | Self::LostBarrier => {
                panic!("unconfirmed submission has no authoritative cut")
            }
        }
    }
}
#[cfg(feature = "d1c-process-crash-verify")]
const PARTIAL_RESERVE_BYTES: usize = 80;
#[cfg(feature = "d1c-process-crash-verify")]
fn pause_original_process(boundary: samueldb_storage_native::ProcessCrashFixtureCut) {
    use samueldb_storage_native::ProcessCrashFixtureCut;
    let cut = match boundary {
        ProcessCrashFixtureCut::PartialAppend { prefix_bytes } => {
            assert_eq!(prefix_bytes, PARTIAL_RESERVE_BYTES);
            Cut::Partial
        }
        ProcessCrashFixtureCut::BeforeFileBarrier => Cut::LostBarrier,
    };
    let parent =
        PathBuf::from(std::env::var_os("SDB238_CRASH_PARENT").expect("private process parent"));
    assert_eq!(std::env::var("SDB238_CRASH_CUT").unwrap(), cut.arg());
    assert_eq!(parent.parent(), Some(std::env::temp_dir().as_path()));
    assert!(parent
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("sdb238-crash-"));
    // The marker is outside the store. Do not issue a WAL sync or even a
    // marker sync at this interruption boundary. The parent tests exact physical
    // readback and SIGKILL, not power loss or cache survival.
    let mut marker = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(parent.join("reached"))
        .unwrap();
    writeln!(marker, "{}", cut.arg()).unwrap();
    drop(marker);
    loop {
        std::thread::park();
    }
}
pub(crate) fn build_fixture(parent: &Path, cut: Cut, crash: bool, fault: Option<u64>) {
    let path = parent.join("store");
    let ledger = ResourceLedger::new(budget(200_000_000));
    let mut registry = Registry::new(grant(&ledger), 4).unwrap();
    let mut authority = registry.bootstrap().unwrap();
    let store = StoreId::new(STORE).unwrap();
    let durable_scope = DurableScope::new(STORE, [0x50; 16], 1).unwrap();
    let actions = DurableActionSet::empty()
        .with(DurableAction::Open)
        .with(DurableAction::CreateRelation)
        .with(DurableAction::Reserve)
        .with(DurableAction::Commit);
    let policy =
        DurablePolicy::new(store, durable_scope, [5; 16], actions, ObjectScope::AllMain).unwrap();
    let host = HostRootIdentity::from_registry_view(&authority.view().unwrap());
    let mut g = grant(&ledger);
    let mut root = FixtureRoot::provision(&path, scope(), &mut g).unwrap();
    let name = PhysicalName::wal(pair()).unwrap();
    let observed_media = Cell::new(None);
    {
        let owner = Owner {
            host,
            policy: &policy,
            platform: RefCell::new(Some(root.acquire(&mut g).unwrap())),
            name: &name,
            observed_media: &observed_media,
            #[cfg(feature = "d1c-process-crash-verify")]
            cut,
            #[cfg(feature = "d1c-process-crash-verify")]
            pause: if crash {
                pause_original_process
            } else {
                |_| {}
            },
        };
        g.release_checked().unwrap();
        let d = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
        let local = LocalScope::from_reviewed_label([1; 16]);
        // Exact previous reviewed private fixture descriptor, never production qualification.
        let facts = D1cConformanceEvidence {
            provider_qualification: [4; 32],
            exact_identity: true,
            fenced_writer: true,
            recovery: true,
            durable_barrier: true,
            exact_cleanup: true,
        };
        let record = ReviewedD1cStaticRecord::new(&owner, d, local, facts);
        let approved = authority
            .prepare_d1c_static(&owner, d, local, record)
            .unwrap();
        let binding = authority.bind_approved_static(approved, 0).unwrap();
        let request = DurableOpenRequest {
            descriptor: d,
            expected_store: store,
            scope: durable_scope,
            local_scope: local,
            version: DurableVersion::mode3(),
            ceiling: budget(5_000_000),
            child_capacity: 4,
        };
        let mut g = grant(&ledger);
        let expected = MediaTuple {
            store: STORE,
            incarnation: 1,
            provider: d.provider_qualification(),
            generation: authority.view().unwrap().generation(),
            fence: 1,
            namespace: 1,
        };
        let cfg = DurableConfig::mode3(expected, 3).unwrap();
        let review = MediaReview::compare(
            expected,
            MediaFacts {
                file: Some(expected),
                parent: Some(expected),
                writer: Some(expected),
                replacement: Some(expected),
            },
        )
        .unwrap();
        let profile = samueldb_composition::ProfileRequest {
            profile: samueldb_registry::RequestedProfile::D1cId1,
            open: request,
            config_generation: 17,
        };
        let prepared = samueldb_composition::prepare_bootstrap_assembly(
            &authority, profile, &cfg, &review, &mut g,
        )
        .unwrap();
        assert!(!prepared.report().ordinary_ready());
        let ctx = prepared
            .into_bootstrap_context(&authority, profile, &cfg, &review, &mut g)
            .unwrap();
        let port = binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        let mut db = open_durable(ctx, port, g).unwrap();
        let original = OriginalOperation::new(
            store,
            durable_scope,
            1,
            "d1c.create",
            b"A",
            bytes::D.try_into().unwrap(),
        )
        .unwrap();
        assert!(matches!(
            db.write(0, Some(original), grant(&ledger)).unwrap(),
            DurableDisposition::Refused(_)
        ));
        assert_eq!(
            std::fs::read(path.join("wal").join(name.text())).unwrap(),
            bytes::E
        );
        assert_eq!(std::fs::read(path.join("Store.meta")).unwrap(), bytes::A);
        if cut != Cut::Before {
            let result = db.reserve((), original, grant(&ledger));
            #[cfg(feature = "d1c-process-crash-verify")]
            if matches!(cut, Cut::Partial | Cut::LostBarrier) {
                assert!(
                    !crash,
                    "original private process boundary returned instead of pausing"
                );
                assert!(matches!(
                    result,
                    Ok(DurableDisposition::Unresolved) | Err(_)
                ));
                assert!(
                    ledger.snapshot().is_err(),
                    "unresolved original charge remains fenced"
                );
                let bytes = std::fs::read(path.join("wal").join(name.text())).unwrap();
                let observer = ResourceLedger::new(budget(200_000_000));
                let mut observation_grant = grant(&observer);
                assert_process_observation(bytes::J, &bytes, cut, &mut observation_grant);
                observation_grant.release_checked().unwrap();
                assert_eq!(observer.snapshot().unwrap().held(), Quantities::ZERO);
                // The owner still retains original root/fence until scope
                // retirement. Its poisoned root cannot reacquire below.
            } else {
                assert!(matches!(result.unwrap(), DurableDisposition::Completed(())));
                assert_eq!(
                    std::fs::read(path.join("wal").join(name.text())).unwrap(),
                    &bytes::H[..227]
                );
            }
            #[cfg(not(feature = "d1c-process-crash-verify"))]
            {
                assert!(matches!(result.unwrap(), DurableDisposition::Completed(())));
                assert_eq!(
                    std::fs::read(path.join("wal").join(name.text())).unwrap(),
                    &bytes::H[..227]
                );
            }
        }
        if cut == Cut::Commit {
            let result = db.write(1, Some(original), grant(&ledger)).unwrap();
            assert!(matches!(
                result,
                DurableDisposition::DecidedUnpublished | DurableDisposition::Unresolved
            ));
        }
        if crash {
            let mut marker = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(parent.join("reached"))
                .unwrap();
            writeln!(marker, "{}", cut.arg()).unwrap();
            marker.sync_all().unwrap();
            drop(marker);
            loop {
                std::thread::park();
            }
        }
        drop(db);
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    if matches!(cut, Cut::Partial | Cut::LostBarrier) {
        let observer = ResourceLedger::new(budget(200_000_000));
        let mut observation_grant = grant(&observer);
        assert!(root.acquire(&mut observation_grant).is_err());
        observation_grant.release_checked().unwrap();
        assert_eq!(observer.snapshot().unwrap().held(), Quantities::ZERO);
        return;
    }
    if let Some(len) = fault {
        assert_eq!(cut, Cut::Reserve);
        let f = std::fs::OpenOptions::new()
            .write(true)
            .open(path.join("wal").join(name.text()))
            .unwrap();
        f.set_len(len).unwrap();
        f.sync_all().unwrap();
        drop(f);
    }
    let independent = ResourceLedger::new(budget(200_000_000));
    let mut g = grant(&independent);
    let media = MediaTuple {
        fence: 2,
        ..observed_media.get().unwrap()
    };
    let actual =
        ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media, meta(), &mut g).unwrap();
    assert!(!actual.writable_admitted());
    if let Some(len) = fault {
        assert_faulted_reserve(&actual, media, len, &mut g)
    } else {
        assert_original(
            actual.manifest_bytes(),
            actual.active_bytes(),
            cut,
            Some((&actual, media)),
            &mut g,
        );
    }

    actual.release_checked().unwrap();
    g.release_checked().unwrap();
    assert_eq!(independent.snapshot().unwrap().held(), Quantities::ZERO);
}
#[cfg(feature = "d1c-process-crash-verify")]
pub(crate) fn assert_process_observation<'a>(
    manifest: &[u8],
    wal: &[u8],
    cut: Cut,
    g: &mut RequestGrant<'a>,
) {
    match cut {
        Cut::Partial => {
            assert_eq!(manifest, bytes::J);
            assert_eq!(wal, &bytes::H[..64 + PARTIAL_RESERVE_BYTES]);
            let cancel = AtomicBool::new(false);
            let scan = scan_segment(wal, context(), g, &cancel).unwrap();
            assert!(!scan.complete(), "actual required frame remains partial");
            assert!(scan.records().is_empty());
            assert_eq!(scan.last_commit(), 0);
            let base = scan_segment(bytes::E, context(), g, &cancel).unwrap();
            let obs = CutObservation {
                store: STORE,
                root: [9; 16],
                position: 0,
                catalog_epoch: 0,
                policy_epoch: 0,
            };
            let coherent = CoherentCut {
                data: obs,
                catalog: obs,
                pinned_complete: true,
            };
            let prepared = prepare_mixed_checkpoint(
                parse_manifest(manifest, g, &cancel).unwrap(),
                None,
                None,
                coherent,
                &[],
                &base,
                &[],
                g,
                &cancel,
            )
            .unwrap();
            assert!(prepared
                .qualify_materialization(
                    ObservedMaterialization {
                        cut: coherent,
                        selected_manifest: manifest,
                        selected_outcome: None,
                        sealed: &[],
                        active: &scan,
                        objects: &[],
                    },
                    g,
                    &cancel
                )
                .is_err());
            prepared.release_checked().unwrap();
            base.release_checked().unwrap();
            scan.release_checked().unwrap();
            // No inference of H1, ID reuse, original abort, or writable state
            // from this incomplete observed frame and missing barrier.
        }
        Cut::LostBarrier => {
            // Full original bytes are now readable and the selected history
            // structurally describes ID2 unknown. This is NOT a prior successful
            // file barrier or acknowledged burn: the owner was interrupted before
            // sync and no supported cross-process provider requalification exists.
            assert_original(manifest, wal, Cut::Reserve, None, g);
        }
        _ => assert_original(manifest, wal, cut, None, g),
    }
}
pub(crate) fn assert_original<'a>(
    manifest: &[u8],
    wal: &[u8],
    cut: Cut,
    actual: Option<(&ReopenInspection<'_, '_, 'a>, MediaTuple)>,
    g: &mut RequestGrant<'a>,
) {
    let c = AtomicBool::new(false);
    assert_eq!(manifest, bytes::J);
    let scan = scan_segment(wal, context(), g, &c).unwrap();
    assert!(scan.complete());
    assert!(!scan.has_open_batch());
    match cut {
        Cut::Before => assert_eq!(wal, bytes::E),
        Cut::Reserve => assert_eq!(wal, &bytes::H[..227]),
        Cut::Commit => assert!(wal.starts_with(&bytes::H[..227])),
        #[cfg(feature = "d1c-process-crash-verify")]
        Cut::Partial | Cut::LostBarrier => {
            panic!("unconfirmed submission is not an authoritative cut")
        }
    }
    let (ef, ee, eh) = cut.coords();
    assert_eq!(scan.last_commit(), ef);
    let genesis = scan_segment(bytes::E, context(), g, &c).unwrap();
    let cut_obs = CutObservation {
        store: STORE,
        root: [9; 16],
        position: 0,
        catalog_epoch: 0,
        policy_epoch: 0,
    };
    let coherent = CoherentCut {
        data: cut_obs,
        catalog: cut_obs,
        pinned_complete: true,
    };
    let prepared = prepare_mixed_checkpoint(
        parse_manifest(manifest, g, &c).unwrap(),
        None,
        None,
        coherent,
        &[],
        &genesis,
        &[],
        g,
        &c,
    )
    .unwrap();
    let proof = prepared
        .qualify_materialization(
            ObservedMaterialization {
                cut: coherent,
                selected_manifest: manifest,
                selected_outcome: None,
                sealed: &[],
                active: &scan,
                objects: &[],
            },
            g,
            &c,
        )
        .unwrap();
    let history = proof.verify_selected_create_history(g, &c).unwrap();
    assert_eq!(
        (
            history.frontier(),
            history.catalog_epoch(),
            history.high_water()
        ),
        (ef, ee, eh)
    );
    assert_eq!(history.allocations().len(), usize::from(cut != Cut::Before));
    assert_eq!(
        (history.committed(), history.aborted(), history.unknown()),
        (
            u64::from(cut == Cut::Commit),
            0,
            u64::from(cut == Cut::Reserve)
        )
    );
    if cut != Cut::Before {
        let allocation = &history.allocations()[0];
        assert_eq!(allocation.object(), 2u128.to_be_bytes());
        let Record::Reservation(r) = scan.records()[0].record() else {
            panic!()
        };
        assert_eq!(r.tx, TX);
        assert_eq!(r.digest.as_slice(), bytes::D);
        assert_eq!(r.key.key, b"A");
        match (cut, allocation.outcome()) {
            (Cut::Reserve, SelectedAllocationOutcome::Unknown) => {}
            (
                Cut::Commit,
                SelectedAllocationOutcome::Committed {
                    position,
                    descriptor,
                },
            ) => {
                assert_eq!(position, 1);
                assert_eq!(descriptor, bytes::B)
            }
            _ => panic!("wrong original decision"),
        }
    }
    if let Some((native, media)) = actual {
        proof.compare_reopened(native, media, g, &c).unwrap();
        let ordinal = scan.records().last().map(|r| PhysicalCoordinate {
            writer: WRITER,
            object: 7,
            ordinal: r.ordinal(),
        });
        let required = RecoveryCut {
            frontier: ef,
            catalog_epoch: ee,
            high_water: eh,
            physical: ordinal,
        };
        if cut == Cut::Reserve {
            assert!(replay_reopened_candidate(
                &prepared, &proof, native, media, required, 4, g, &c
            )
            .is_err());
        }
    }
    history.release_checked().unwrap();
    prepared.release_checked().unwrap();
    genesis.release_checked().unwrap();
    scan.release_checked().unwrap();
}
fn assert_faulted_reserve<'a>(
    native: &ReopenInspection<'_, '_, 'a>,
    media: MediaTuple,
    len: u64,
    g: &mut RequestGrant<'a>,
) {
    let c = AtomicBool::new(false);
    assert_eq!(native.manifest_bytes(), bytes::J);
    assert_eq!(native.active_bytes().len() as u64, len);
    assert!(!native.writable_admitted());
    let scan = scan_segment(native.active_bytes(), context(), g, &c).unwrap();
    let base = scan_segment(bytes::E, context(), g, &c).unwrap();
    let obs = CutObservation {
        store: STORE,
        root: [9; 16],
        position: 0,
        catalog_epoch: 0,
        policy_epoch: 0,
    };
    let coherent = CoherentCut {
        data: obs,
        catalog: obs,
        pinned_complete: true,
    };
    let prepared = prepare_mixed_checkpoint(
        parse_manifest(native.manifest_bytes(), g, &c).unwrap(),
        None,
        None,
        coherent,
        &[],
        &base,
        &[],
        g,
        &c,
    )
    .unwrap();
    let required = RecoveryCut {
        frontier: 0,
        catalog_epoch: 0,
        high_water: 2,
        physical: Some(PhysicalCoordinate {
            writer: WRITER,
            object: 7,
            ordinal: 0,
        }),
    };
    let proof = prepared.qualify_materialization(
        ObservedMaterialization {
            cut: coherent,
            selected_manifest: native.manifest_bytes(),
            selected_outcome: None,
            sealed: &[],
            active: &scan,
            objects: &[],
        },
        g,
        &c,
    );
    match proof {
        Ok(proof) => {
            assert!(replay_reopened_candidate(
                &prepared, &proof, native, media, required, 4, g, &c
            )
            .is_err());
            match proof.verify_selected_create_history(g, &c) {
                Ok(h) => {
                    assert_ne!(h.high_water(), 2);
                    assert_eq!(h.aborted(), 0);
                    h.release_checked().unwrap()
                }
                Err(_) => assert!(!scan.complete()),
            }
        }
        Err(_) => assert!(
            !scan.complete(),
            "missing complete reserve must fail against independently required H2"
        ),
    }
    assert!(!native.writable_admitted());
    prepared.release_checked().unwrap();
    base.release_checked().unwrap();
    scan.release_checked().unwrap();
}
#[cfg(feature = "d1c-crash-recovery-verify")]
#[test]
fn actual_missing_or_partial_reservation_rejects_independent_required_cut() {
    for n in [64, 226] {
        let p = SandboxParent::new("faulted");
        build_fixture(&p.0, Cut::Reserve, false, Some(n));
    }
}
pub(crate) struct SandboxParent(pub(crate) PathBuf);
impl SandboxParent {
    pub(crate) fn fresh_path(label: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "sdb238-crash-{}-{}-{label}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }
    pub(crate) fn new(label: &str) -> Self {
        let p = Self::fresh_path(label);
        std::fs::DirBuilder::new().mode(0o700).create(&p).unwrap();
        Self(p)
    }
}
impl Drop for SandboxParent {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("own exclusive fixture root cleanup")
    }
}
#[cfg(feature = "d1c-crash-recovery-verify")]
#[test]
fn actual_reserve_only_native_reinspection() {
    let p = SandboxParent::new("native");
    build_fixture(&p.0, Cut::Reserve, false, None);
}
