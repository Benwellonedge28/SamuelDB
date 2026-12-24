#![forbid(unsafe_code)]
// Independently published Doc67 mode3 literal fixture vectors.
mod bytes {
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
        197, 123, 103, 185, 114, 20, 0, 0, 0, 80, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 227, 22, 69, 131, 199, 165, 254, 120, 175, 53, 134,
        218, 94, 9, 171, 53, 47, 123, 240, 245, 105, 172, 136, 8, 65, 140, 54, 150, 36, 239, 137,
        246, 202, 207, 40, 177,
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
use samueldb_core::{
    context::*,
    database_builder::{DurableOpenContext, DurableOpenRequest},
    database_id::{HostRootIdentity, StoreId},
    version::DurableVersion,
    *,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_platform::{Fence, FixtureRoot, FixtureScope, Name, Parent, ReadOutcome, Slot};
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
    PhysicalName, StoreMeta,
};
use samueldb_transaction::{
    DurableCreateStage, LocalCreateCoordinator, LocalCreateProgress, LocalWalTarget, ReplayState,
};
use samueldb_types::DeclaredType;
use samueldb_wal::{scan_segment, WalContext};

const STORE: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const WRITER: [u8; 16] = [
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
];
const TX: [u8; 16] = [48; 16];
const PHYSICAL: [u8; 16] = [7; 16];
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
fn budget(n: u64) -> Quantities {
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
#[track_caller]
fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
    l.admit(Estimate::known(budget(250000))).unwrap()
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
fn pair() -> FilePair {
    FilePair {
        writer: WRITER,
        object: 7,
    }
}
struct Inner<'h, 'r, 'p, 'n, 'a, 's> {
    cat: DurableCatalogScope<'h, 'a>,
    principal: DurablePrincipal<'h, 'a, 's>,
    initial: RefCell<Option<(NativeInstance<'h, 'a>, NativeObject<'n>)>>,
    native: RefCell<NativeFence<'r, 'p, 'a>>,
    coordinator: RefCell<Option<LocalCreateCoordinator<'h, 'a, NativePort<'r, 'p, 'n, 'h, 'a>>>>,
    config: DurableConfig,
    review: MediaReview,
}
struct Owner<'h, 'r, 'p, 'n, 'a, 's> {
    host: HostRootIdentity<'h, 'a>,
    policy: &'s DurablePolicy<'s>,
    platform: RefCell<Option<Fence<'r, 'p>>>,
    name: &'n PhysicalName,
    observed_media: &'n Cell<Option<MediaTuple>>,
}
impl<'h, 'r, 'p: 'r, 'n, 'a: 'h, 's> DurableEnginePort<'a> for Owner<'h, 'r, 'p, 'n, 'a, 's> {
    type InstanceToken = Inner<'h, 'r, 'p, 'n, 'a, 's>;
    type RecoveryProof = samueldb_platform::OperationReceipt<'static>;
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
    ) -> Result<(
        Self::InstanceToken,
        DurableOpenObservation<'x, 'a, Self::RecoveryProof>,
    )> {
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
        let mut native = NativeFence::fresh(
            platform,
            media,
            StoreMeta {
                store: STORE,
                provider16: [0x20; 16],
            },
            &mut g,
        )?;
        let object = native.create_active_wal(PHYSICAL, pair(), self.name, &mut g)?;
        let d = CurrentDescriptor::verify(STORE, Slot::A, bytes::K, &mut g)?;
        let physical_receipt = native.publish_clean_genesis(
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
            DurableOpenObservation::from_owner(p, 0, 0, physical_receipt),
        ))
    }
    fn verify_recovered(
        &self,
        p: &DurableOpenPermit<'_, 'a>,
        i: &Self::InstanceToken,
        o: &DurableOpenObservation<'_, 'a, Self::RecoveryProof>,
    ) -> Result<()> {
        let receipt = o.allocation();
        // Fresh actual native fixture genesis only; existing recovery is not admitted.
        if p.identity().store_id().bytes() != STORE
            || self.observed_media.get().is_none()
            || receipt.content_length() != bytes::K.len() as u64
            || receipt.fence_generation() != 1
            || i.initial.borrow().is_none()
            || o.frontier() != 0
            || o.catalog_epoch() != 0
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
            let stage = match DurableCreateStage::prepare(
                &state,
                &i.cat,
                &i.principal,
                p,
                &creation,
                basis,
                &mut g,
                &c,
            ) {
                Ok(stage) => stage,
                Err(error) => {
                    state.release_checked()?;
                    g.release_checked()?;
                    return Ok(DurableObservation::from_owner(
                        p,
                        DurableDisposition::Refused(error),
                    ));
                }
            };
            assert_eq!(stage.canonical_descriptor(), bytes::B);
            let root = DurableCatalogCandidate::empty_private(&i.cat, p, 4, &mut g)?;
            let (instance, object) = i.initial.borrow_mut().take().ok_or_else(denied)?;
            let coordinator = LocalCreateCoordinator::new(
                stage,
                state,
                root,
                NativePort::new(),
                instance,
                object,
            )?;
            assert_eq!(coordinator.coordinates(), (0, 0, 1));
            assert!(coordinator.catalog_candidate().is_none());
            *i.coordinator.borrow_mut() = Some(coordinator);
            g.release_checked()?;
            return Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Refused(denied()),
            ));
        }
        g.release_checked()?;
        Ok(DurableObservation::from_owner(
            p,
            DurableDisposition::Refused(denied()),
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
            _ => panic!("missing initial header"),
        };
        assert_eq!(prefix.as_slice(), bytes::E);
        let target = LocalWalTarget {
            attempt: p,
            config: &i.config,
            review: &i.review,
            physical_id: PHYSICAL,
            sequence: 1,
            context: context(),
        };
        let c = AtomicBool::new(false);
        let outcome = owner.reserve(
            &i.principal,
            target,
            TX,
            prefix.as_slice(),
            &mut fence,
            &mut g,
            &c,
        )?;
        assert_eq!(outcome, LocalCreateProgress::ReservedPrivate);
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
            DurableDisposition::Refused(denied()),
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
#[test]
fn actual_reserve_only_boundary_recovers_original_candidate_not_receipt() {
    let ledger = ResourceLedger::new(budget(10_000_000));
    let mut registry = Registry::new(grant(&ledger), 4).unwrap();
    let mut authority = registry.bootstrap().unwrap();
    let store = StoreId::new(STORE).unwrap();
    let scope = DurableScope::new(STORE, [0x50; 16], 1).unwrap();
    let policy = DurablePolicy::new(
        store,
        scope,
        [5; 16],
        DurableActionSet::empty()
            .with(DurableAction::Open)
            .with(DurableAction::CreateRelation)
            .with(DurableAction::Reserve)
            .with(DurableAction::Commit),
        ObjectScope::AllMain,
    )
    .unwrap();
    let host = HostRootIdentity::from_registry_view(&authority.view().unwrap());
    let parent = std::env::temp_dir().join(format!(
        "sdb238-reservation-boundary-{}",
        std::process::id()
    ));
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&parent)
        .unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let cleanup = Cleanup(parent.clone());
    let path = parent.join("store");
    let mut g = grant(&ledger);
    let mut root = FixtureRoot::provision(
        &path,
        FixtureScope {
            provider: [0x20; 16],
            qualification_generation: 1,
            closed_private_parent: true,
            all_writers_cooperative: true,
            stable_mount: true,
        },
        &mut g,
    )
    .unwrap();
    let name = PhysicalName::wal(pair()).unwrap();
    let observed_media = Cell::new(None);
    {
        let owner = Owner {
            host,
            policy: &policy,
            platform: RefCell::new(Some(root.acquire(&mut g).unwrap())),
            name: &name,
            observed_media: &observed_media,
        };
        g.release_checked().unwrap();
        let d = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
        let local = LocalScope::from_reviewed_label([1; 16]);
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
            scope,
            local_scope: local,
            version: DurableVersion::mode3(),
            ceiling: budget(250000),
            child_capacity: 4,
        };
        let mut g = grant(&ledger);
        let ctx = DurableOpenContext::validate(authority.view().unwrap(), request, &mut g).unwrap();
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
        let bad = OriginalOperation::new(store, scope, 1, "d1c.create", b"A", [0x55; 32]).unwrap();
        assert!(matches!(
            db.write(0, Some(bad), grant(&ledger)).unwrap(),
            DurableDisposition::Refused(_)
        ));
        assert_eq!(
            std::fs::read(path.join("wal").join(name.text())).unwrap(),
            bytes::E
        );
        let original = OriginalOperation::new(
            store,
            scope,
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
        let raw = std::fs::read(path.join("wal").join(name.text())).unwrap();
        assert_eq!(raw, bytes::E);
        assert!(matches!(
            db.reserve((), original, grant(&ledger)).unwrap(),
            DurableDisposition::Completed(())
        ));
        let raw = std::fs::read(path.join("wal").join(name.text())).unwrap();
        assert_eq!(raw, &bytes::H[..227]);
        // No public Resolve or terminal attempted; discard private original process state.
        drop(db);
    }
    let raw = std::fs::read(path.join("wal").join(name.text())).unwrap();
    assert_eq!(raw, &bytes::H[..227]);
    let independent = ResourceLedger::new(budget(10_000_000));
    let mut g = grant(&independent);
    let cancel = AtomicBool::new(false);
    let media = MediaTuple {
        fence: 2,
        ..observed_media.get().unwrap()
    };
    let reopen = samueldb_storage_native::ReopenInspection::inspect(
        root.acquire(&mut g).unwrap(),
        media,
        StoreMeta {
            store: STORE,
            provider16: [0x20; 16],
        },
        &mut g,
    )
    .unwrap();
    assert_eq!(reopen.active_bytes(), raw);
    assert!(!reopen.writable_admitted());
    let scan = scan_segment(reopen.active_bytes(), context(), &mut g, &cancel).unwrap();
    assert!(scan.complete());
    assert_eq!(scan.last_commit(), 0);
    assert_eq!(scan.records().len(), 1);
    let mut state = ReplayState::from_seed(STORE, 0, 0, 1, None, 4, &mut g).unwrap();
    state.finish_seed().unwrap();
    state
        .observe_scanned_create_record(&scan, 0, &mut g, &cancel)
        .unwrap();
    assert!(state.complete_candidate());
    assert_eq!(
        (state.frontier(), state.catalog_epoch(), state.high_water()),
        (0, 0, 2)
    );
    use samueldb_transaction::{ReplayKey, ReplayLookup};
    let entry = &state.entries()[0];
    let binding = entry.binding();
    let original = ReplayKey {
        store: STORE,
        tenant: STORE,
        client: [0x50; 16],
        window: 1,
        kind: "d1c.create",
        key: b"A",
    };
    assert!(binding.key == original);
    assert_eq!(binding.digest.as_slice(), bytes::D);
    assert_eq!(binding.object, 2u128.to_be_bytes());
    assert_eq!(binding.tx, TX);
    assert!(entry.terminal().is_none());
    assert!(matches!(
        state
            .inspect_candidate(original, Some(bytes::D.try_into().unwrap()), &mut g)
            .unwrap(),
        ReplayLookup::ReserveOnly
    ));
    assert!(matches!(
        state
            .inspect_candidate(original, Some([0x55; 32]), &mut g)
            .unwrap(),
        ReplayLookup::Conflict
    ));
    assert!(state
        .inspect_candidate(
            ReplayKey {
                store: [0x55; 16],
                ..original
            },
            None,
            &mut g
        )
        .is_err());
    assert!(state.plan_next(original, &mut g).is_err());
    assert_eq!(
        state
            .plan_next(
                ReplayKey {
                    key: b"B",
                    ..original
                },
                &mut g
            )
            .unwrap()
            .bytes(),
        3u128.to_be_bytes()
    );

    use samueldb_testkit::recovery::{
        compare_recovery, AllocationObservation, ExpectedRecovery, FixtureCut, FixtureLocator,
        FixtureTerminal, RecoveryObservation, RecoveryVerdict,
    };
    let loc = FixtureLocator {
        writer: WRITER,
        object: 7,
        ordinal: 0,
    };
    let expected_cut = FixtureCut {
        store: STORE,
        frontier: 0,
        epoch: 0,
        high_water: 2,
        coverage: Some(loc),
    };
    let expected_alloc = AllocationObservation {
        id: 2u128.to_be_bytes(),
        tenant: STORE,
        client: [0x50; 16],
        window: 1,
        kind: "d1c.create",
        key: b"A",
        tx: TX,
        request_digest: bytes::D.try_into().unwrap(),
        reservation: loc,
        terminal: FixtureTerminal::Unknown,
    };
    let coverage = |v: samueldb_transaction::ReservationLocation| FixtureLocator {
        writer: v.writer,
        object: v.object,
        ordinal: v.ordinal,
    };
    let observed_cut = FixtureCut {
        store: state.store(),
        frontier: state.frontier(),
        epoch: state.catalog_epoch(),
        high_water: state.high_water(),
        coverage: state.coverage().map(coverage),
    };
    let observed_alloc = AllocationObservation {
        id: binding.object,
        tenant: binding.key.tenant,
        client: binding.key.client,
        window: binding.key.window,
        kind: binding.key.kind,
        key: binding.key.key,
        tx: binding.tx,
        request_digest: binding.digest,
        reservation: coverage(entry.reservation()),
        terminal: FixtureTerminal::Unknown,
    };
    let expected = ExpectedRecovery {
        cut: expected_cut,
        logical_bytes: b"",
        allocations: &[expected_alloc],
    };
    let observation = RecoveryObservation {
        cut: observed_cut,
        logical_bytes: Some(b""),
        allocations: Some(&[observed_alloc]),
        coverage_observed: scan.complete(),
        ordinary_ready: reopen.writable_admitted(),
        reclaimed: false,
    };
    assert_eq!(
        compare_recovery(&expected, Some(&observation), &mut g).unwrap(),
        RecoveryVerdict::MatchedCandidate
    );
    let missing = RecoveryObservation {
        allocations: Some(&[]),
        ..observation
    };
    assert!(matches!(
        compare_recovery(&expected, Some(&missing), &mut g).unwrap(),
        RecoveryVerdict::Wrong(_)
    ));
    state.release_checked().unwrap();

    // Ordinary reopened materialization refuses an unknown terminal.
    use samueldb_checkpoint::{
        parse_manifest, prepare_checkpoint, CoherentCut, CutObservation, ObservedMaterialization,
    };
    use samueldb_recovery::{replay_reopened_candidate, PhysicalCoordinate, RecoveryCut};
    let genesis = scan_segment(bytes::E, context(), &mut g, &cancel).unwrap();
    let cut = CutObservation {
        store: STORE,
        root: [9; 16],
        position: 0,
        catalog_epoch: 0,
        policy_epoch: 0,
    };
    let cut = CoherentCut {
        data: cut,
        catalog: cut,
        pinned_complete: true,
    };
    let prepared = prepare_checkpoint(
        parse_manifest(reopen.manifest_bytes(), &mut g, &cancel).unwrap(),
        None,
        None,
        cut,
        &[],
        &genesis,
        &[],
        &mut g,
        &cancel,
    )
    .unwrap();
    let proof = prepared
        .qualify_materialization(
            ObservedMaterialization {
                cut,
                selected_manifest: reopen.manifest_bytes(),
                selected_outcome: None,
                sealed: &[],
                active: &scan,
                objects: &[],
            },
            &mut g,
            &cancel,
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
    assert!(replay_reopened_candidate(
        &prepared, &proof, &reopen, media, required, 4, &mut g, &cancel
    )
    .is_err());
    prepared.release_checked().unwrap();
    genesis.release_checked().unwrap();
    scan.release_checked().unwrap();
    reopen.release_checked().unwrap();
    g.release_checked().unwrap();
    assert_eq!(independent.snapshot().unwrap().held(), Quantities::ZERO);
    assert_eq!(std::fs::read(path.join("CURRENT.A")).unwrap(), bytes::K);
    assert!(!path.join("CURRENT.B").exists());
    drop(cleanup);
}

mod current_security_root_fixture {
    // Independent external owner fixture, using actual selected Registry/Core/Security
    // but synthetic EnginePort proof. NO provider, historical data, or committed read.
    use core::cell::{Cell, RefCell};
    use samueldb_core::{
        context::*,
        database_builder::{DurableOpenContext, DurableOpenRequest},
        database_id::{HostRootIdentity, StoreId},
        version::DurableVersion,
        *,
    };
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_registry::{
        D1cConformanceEvidence, Descriptor, LocalScope, Registry, ReviewedD1cStaticRecord, Role,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    use samueldb_security::{
        DurableAction, DurableActionSet, DurablePolicy, DurablePrincipal, ObjectScope,
    };

    fn denied() -> G1vError {
        G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
    }
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::WorkUnits, n)
            .with(Dimension::InputBytes, n)
            .with(Dimension::OutputBytes, n)
            .with(Dimension::BufferedRows, n)
            .with(Dimension::DurationTicks, n)
    }
    fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
        l.admit(Estimate::known(budget(10000))).unwrap()
    }

    struct Owner<'h, 'a, 's> {
        host: HostRootIdentity<'h, 'a>,
        ledger: &'a ResourceLedger,
        policy: &'s DurablePolicy<'s>,
        principal: RefCell<Option<DurablePrincipal<'h, 'a, 's>>>,
        checked: Cell<u32>,
        foreign: Option<&'h RefCell<Option<DurablePrincipal<'h, 'a, 's>>>>,
    }
    impl<'h, 'a: 'h, 's> DurableEnginePort<'a> for Owner<'h, 'a, 's> {
        type InstanceToken = u64;
        type RecoveryProof = u64;
        type ReadRequest = ();
        type ReadResult = ();
        type WriteRequest = ();
        type WriteResult = ();
        type ReservationRequest = ();
        type ReservationResult = ();
        type ResolveResult = ();
        fn initialize<'p>(
            &self,
            p: &'p DurableOpenPermit<'p, 'a>,
            mut g: RequestGrant<'a>,
        ) -> Result<(u64, DurableOpenObservation<'p, 'a, u64>)> {
            let current = DurablePrincipal::bind_open(self.policy, p, &self.host, &mut g)?;
            *self.principal.borrow_mut() = Some(current);
            let seq = p.identity().incarnation();
            g.release_checked()?;
            Ok((seq, DurableOpenObservation::from_owner(p, 0, 0, seq)))
        }
        fn verify_recovered(
            &self,
            p: &DurableOpenPermit<'_, 'a>,
            i: &u64,
            o: &DurableOpenObservation<'_, 'a, u64>,
        ) -> Result<()> {
            if *i != p.identity().incarnation() || o.allocation() != i {
                return Err(denied());
            }
            Ok(())
        }
        fn read<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            i: &u64,
            _: (),
            mut g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, ()>> {
            assert_eq!(*i, p.identity().incarnation());
            let borrowed = self.principal.borrow();
            let principal = borrowed.as_ref().unwrap();
            let a = principal.authorize_lookup(p, DurableAction::Get, "items", &mut g)?;
            a.check_object(p, "items", 2u128.to_be_bytes(), &mut g)?;
            assert_eq!(
                a.check_object(p, "other", 2u128.to_be_bytes(), &mut g),
                Err(denied())
            );
            assert_eq!(
                principal
                    .authorize_lookup(p, DurableAction::Scan, "items", &mut g)
                    .err(),
                Some(denied())
            );
            let mut unrelated = grant(self.ledger);
            assert_eq!(a.revalidate(p, &unrelated), Err(denied()));
            assert_eq!(
                principal
                    .authorize_lookup(p, DurableAction::Get, "items", &mut unrelated)
                    .err(),
                Some(denied())
            );
            unrelated.release_checked()?;
            if let Some(foreign) = self.foreign {
                let held = foreign.borrow();
                let other = held.as_ref().unwrap();
                // Same store, scope, principal label, generation and incarnation;
                // only original actual Registry root identity distinguishes them.
                assert_eq!(
                    other
                        .authorize_lookup(p, DurableAction::Get, "items", &mut g)
                        .err(),
                    Some(denied())
                );
            }
            self.policy.revoke();
            assert_eq!(a.revalidate(p, &g), Err(denied()));
            assert_eq!(
                principal
                    .authorize_lookup(p, DurableAction::Get, "items", &mut g)
                    .err(),
                Some(denied())
            );
            self.checked.set(self.checked.get() + 1);
            g.release_checked()?;
            Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Refused(denied()),
            ))
        }
        fn write<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            _: &u64,
            _: (),
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, ()>> {
            g.release_checked()?;
            Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Refused(denied()),
            ))
        }
        fn reserve<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            _: &u64,
            _: (),
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, ()>> {
            g.release_checked()?;
            Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Refused(denied()),
            ))
        }
        fn resolve<'p>(
            &self,
            p: &'p DurableAttempt<'p, 'a>,
            _: &u64,
            g: RequestGrant<'a>,
        ) -> Result<DurableObservation<'p, 'a, DurableResolveResult<()>>> {
            g.release_checked()?;
            Ok(DurableObservation::from_owner(
                p,
                DurableDisposition::Refused(denied()),
            ))
        }
        fn failed_initialize_drain<'p>(
            &self,
            p: &'p DurableCleanupPermit<'p, 'a>,
        ) -> Result<DurableDrainObservation<'p, 'a>> {
            Ok(DurableDrainObservation::from_owner(p, true))
        }
        fn close_admission(&self, _: &DurableCleanupPermit<'_, 'a>, _: &u64) -> Result<()> {
            Ok(())
        }
        fn retire<'p>(
            &self,
            p: &'p DurableCleanupPermit<'p, 'a>,
            _: &u64,
        ) -> Result<DurableDrainObservation<'p, 'a>> {
            Ok(DurableDrainObservation::from_owner(p, true))
        }
    }

    #[test]
    fn actual_distinct_core_roots_current_security_identity_not_historical_authority() {
        let ledger = ResourceLedger::new(budget(2_000_000));
        let mut reg_a = Registry::new(grant(&ledger), 4).unwrap();
        let mut reg_b = Registry::new(grant(&ledger), 4).unwrap();
        let mut a = reg_a.bootstrap().unwrap();
        let mut b = reg_b.bootstrap().unwrap();
        let store = StoreId::new([1; 16]).unwrap();
        let scope = DurableScope::new([2; 16], [3; 16], 1).unwrap();
        let actions = DurableActionSet::empty()
            .with(DurableAction::Open)
            .with(DurableAction::Get);
        let policy_a =
            DurablePolicy::new(store, scope, [4; 16], actions, ObjectScope::AllMain).unwrap();
        let policy_b =
            DurablePolicy::new(store, scope, [4; 16], actions, ObjectScope::AllMain).unwrap();
        let d = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
        let local = LocalScope::from_reviewed_label([1; 16]);
        let facts = D1cConformanceEvidence {
            provider_qualification: [4; 32],
            exact_identity: true,
            fenced_writer: true,
            recovery: true,
            durable_barrier: true,
            exact_cleanup: true,
        };
        let request = DurableOpenRequest {
            descriptor: d,
            expected_store: store,
            scope,
            local_scope: local,
            version: DurableVersion::mode3(),
            ceiling: budget(10000),
            child_capacity: 4,
        };
        let own_a = Owner {
            host: HostRootIdentity::from_registry_view(&a.view().unwrap()),
            ledger: &ledger,
            policy: &policy_a,
            principal: RefCell::new(None),
            checked: Cell::new(0),
            foreign: None,
        };
        let approved = a
            .prepare_d1c_static(
                &own_a,
                d,
                local,
                ReviewedD1cStaticRecord::new(&own_a, d, local, facts),
            )
            .unwrap();
        let binding = a.bind_approved_static(approved, 0).unwrap();
        let mut g = grant(&ledger);
        let ctx = DurableOpenContext::validate(a.view().unwrap(), request, &mut g).unwrap();
        let port = binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        let mut db_a = open_durable(ctx, port, g).unwrap();
        let own_b = Owner {
            host: HostRootIdentity::from_registry_view(&b.view().unwrap()),
            ledger: &ledger,
            policy: &policy_b,
            principal: RefCell::new(None),
            checked: Cell::new(0),
            foreign: Some(&own_a.principal),
        };
        let approved = b
            .prepare_d1c_static(
                &own_b,
                d,
                local,
                ReviewedD1cStaticRecord::new(&own_b, d, local, facts),
            )
            .unwrap();
        let binding = b.bind_approved_static(approved, 0).unwrap();
        let mut g = grant(&ledger);
        let ctx = DurableOpenContext::validate(b.view().unwrap(), request, &mut g).unwrap();
        let port = binding
            .acquire(
                ctx.view(),
                ctx.offer(),
                Role::LocalDurableEnginePort,
                local,
                grant(&ledger),
            )
            .unwrap();
        let mut db_b = open_durable(ctx, port, g).unwrap();
        assert!(matches!(
            db_b.read((), grant(&ledger)).unwrap(),
            DurableDisposition::Refused(_)
        ));
        assert_eq!(own_b.checked.get(), 1);
        assert!(matches!(
            db_a.read((), grant(&ledger)).unwrap(),
            DurableDisposition::Refused(_)
        ));
        assert_eq!(own_a.checked.get(), 1);
        assert!(matches!(db_a.close().unwrap(), DrainObservation::Closed));
        assert!(matches!(db_b.close().unwrap(), DrainObservation::Closed));
    }
}
