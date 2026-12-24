#![forbid(unsafe_code)]
//! Actual selected private mode3 fixture admission, not writable reopen.
use samueldb_platform::{FixtureRoot, FixtureScope, Name, Parent, Slot};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
use samueldb_storage_api::MediaTuple;
use samueldb_storage_native::{
    verify_manifest, CurrentDescriptor, FilePair, NativeFence, PhysicalName, ReopenInspection,
    StoreMeta,
};
use samueldb_transaction::ReplayState;
use samueldb_wal::{scan_segment, WalContext};
use std::os::unix::fs::DirBuilderExt;
use std::{path::PathBuf, sync::atomic::AtomicBool};
const STORE: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const WRITER: [u8; 16] = [
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
];
const A: &[u8] = &[
    83, 68, 66, 77, 69, 84, 65, 49, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15, 16, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 7, 0, 0, 0, 0,
    0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 138, 42, 134, 47,
];
const E: &[u8] = &[
    83, 68, 66, 87, 65, 76, 48, 49, 1, 0, 0, 0, 64, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 7, 0, 0, 0, 0, 0,
    0, 0, 22, 150, 140, 238, 0, 0, 0, 0,
];
const J: &[u8] = &[
    83, 68, 66, 77, 65, 78, 48, 49, 1, 0, 0, 0, 64, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 1, 0, 0, 0, 0, 0,
    0, 0, 35, 76, 191, 146, 0, 0, 0, 0, 1, 0, 0, 0, 153, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3,
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 17, 18, 19, 20,
    21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    28, 211, 210, 242,
];
const K: &[u8] = &[
    83, 68, 66, 67, 85, 82, 48, 49, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15, 16, 0, 0, 0, 0, 0, 0, 0, 0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
    30, 31, 1, 0, 0, 0, 0, 0, 0, 0, 230, 130, 195, 111, 134, 231, 170, 2, 233, 205, 79, 88, 249,
    187, 250, 229, 38, 152, 147, 238, 163, 149, 250, 209, 231, 64, 248, 255, 75, 141, 104, 187,
    125, 228, 75, 241,
];
// Doc74 V1, untouched historical mode2 bootstrap including its original CRC.
const V1: &[u8] = &[
    83, 68, 66, 77, 69, 84, 65, 49, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15, 16, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 7, 0, 0, 0, 0,
    0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 173, 87, 186, 102,
];
fn budget(n: u64) -> Quantities {
    [
        Dimension::MemoryBytes,
        Dimension::RetainedBytes,
        Dimension::WorkUnits,
        Dimension::InputBytes,
        Dimension::OutputBytes,
    ]
    .into_iter()
    .fold(Quantities::ZERO, |q, d| q.with(d, n))
}
struct Cleanup(PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn run_case(mode2: bool) {
    let ledger = ResourceLedger::new(budget(2_000_000));
    let mut g = ledger.admit(Estimate::known(budget(1_000_000))).unwrap();
    let parent = std::env::temp_dir().join(format!(
        "sdb-storage-format-{}-{}",
        std::process::id(),
        mode2
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&parent)
        .unwrap();
    let _cleanup = Cleanup(parent.clone());
    let path = parent.join("store");
    let meta = StoreMeta {
        store: STORE,
        provider16: [0x20; 16],
    };
    let media = MediaTuple {
        store: STORE,
        incarnation: 1,
        provider: [4; 32],
        generation: 1,
        fence: 1,
        namespace: 1,
    };
    let scope = FixtureScope {
        provider: meta.provider16,
        qualification_generation: 1,
        closed_private_parent: true,
        all_writers_cooperative: true,
        stable_mount: true,
    };
    let mut root = FixtureRoot::provision(&path, scope, &mut g).unwrap();
    let pair = FilePair {
        writer: WRITER,
        object: 7,
    };
    let name = PhysicalName::wal(pair).unwrap();
    {
        let mut fence =
            NativeFence::fresh(root.acquire(&mut g).unwrap(), media, meta, &mut g).unwrap();
        let wal = fence
            .create_active_wal([7; 16], pair, &name, &mut g)
            .unwrap();
        let desc = CurrentDescriptor::verify(STORE, Slot::A, K, &mut g).unwrap();
        fence
            .publish_clean_genesis(
                &wal,
                J,
                desc,
                Name::immutable(Parent::Root, "stage").unwrap(),
                &mut g,
            )
            .unwrap();
    }
    let store = path.join("Store.meta");
    let current = path.join("CURRENT.A");
    let wal = path.join("wal").join(name.text());
    assert_eq!(std::fs::read(&store).unwrap(), A);
    assert_eq!(meta.encode(&mut g).unwrap(), A);
    assert_eq!(std::fs::read(&current).unwrap(), K);
    assert_eq!(std::fs::read(&wal).unwrap(), E);
    assert!(StoreMeta::verify(
        StoreMeta {
            store: [99; 16],
            ..meta
        },
        A,
        &mut g
    )
    .is_err());
    assert!(StoreMeta::verify(
        StoreMeta {
            provider16: [99; 16],
            ..meta
        },
        A,
        &mut g
    )
    .is_err());
    let media = MediaTuple { fence: 2, ..media };
    if mode2 {
        std::fs::write(&store, V1).unwrap(); // explicitly owned fault fixture; never a real store.
        assert!(StoreMeta::verify(meta, V1, &mut g).is_err());
        assert!(
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media, meta, &mut g).is_err()
        );
        assert_eq!(std::fs::read(&store).unwrap(), V1);
        assert_eq!(std::fs::read(&current).unwrap(), K);
        assert_eq!(std::fs::read(&wal).unwrap(), E);
        // Read-only refused bootstrap has no unresolved write or retained result.
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    } else {
        let reopened =
            ReopenInspection::inspect(root.acquire(&mut g).unwrap(), media, meta, &mut g).unwrap();
        assert_eq!(reopened.selected().generation, 0);
        assert_eq!(reopened.required_count(), 0);
        assert_eq!(reopened.active_bytes(), E);
        assert_eq!(reopened.manifest_bytes(), J);
        let view = verify_manifest(reopened.selected(), reopened.manifest_bytes(), &mut g).unwrap();
        assert!(view.clean_genesis_shape());
        assert_eq!(view.checkpoint_position(), 0);
        assert_eq!(view.catalog_epoch(), 0);
        let scan = scan_segment(
            reopened.active_bytes(),
            WalContext {
                store: STORE,
                writer: WRITER,
                object: 7,
                preceding_sealed_digest: [0; 32],
                previous_commit: 0,
            },
            &mut g,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(scan.complete());
        assert!(scan.records().is_empty());
        let mut candidate = ReplayState::from_seed(STORE, 0, 0, 1, None, 2, &mut g).unwrap();
        candidate.finish_seed().unwrap();
        assert_eq!(
            (
                candidate.high_water(),
                candidate.frontier(),
                candidate.catalog_epoch()
            ),
            (1, 0, 0)
        );
        assert!(candidate.entries().is_empty());
        candidate.release_checked().unwrap();
        scan.release_checked().unwrap();
        reopened.recheck(&mut g).unwrap();
        reopened.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
#[test]
fn exact_mode3_fresh_header_genesis_and_empty_candidate() {
    run_case(false)
}
#[test]
fn original_mode2_refused_and_not_rewritten() {
    run_case(true)
}
