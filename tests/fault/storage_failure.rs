#![forbid(unsafe_code)]
//! Actual safe native append/barrier refusal and original replay diagnostics.
//! No public post-crash writer or Resolve authority is manufactured.
use samueldb_platform::{AppendProgress, FixtureRoot, FixtureScope, Name, Parent};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_storage_api::{encode_f1_frame, FileKind};
use samueldb_transaction::{ReplayKey, ReplayLookup, ReplayState, TerminalCandidate};
use samueldb_wal::{scan_segment, WalContext};
use std::os::unix::fs::DirBuilderExt;
use std::{path::PathBuf, sync::atomic::AtomicBool};
const STORE: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const WRITER: [u8; 16] = [
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
];
const DIGEST: [u8; 32] = [
    213, 49, 101, 116, 26, 204, 112, 195, 35, 150, 37, 217, 100, 224, 98, 70, 0, 40, 128, 178, 255,
    254, 239, 197, 242, 220, 62, 105, 189, 151, 181, 197,
];
const E: &[u8] = &[
    83, 68, 66, 87, 65, 76, 48, 49, 1, 0, 0, 0, 64, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 7, 0, 0, 0, 0, 0,
    0, 0, 22, 150, 140, 238, 0, 0, 0, 0,
];
const F: &[u8] = &[
    22, 0, 0, 0, 143, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13,
    14, 15, 16, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15, 16, 12, 0, 0, 0, 6, 10, 100, 49, 99, 46, 99, 114, 101, 97, 116, 101, 80, 80, 80,
    80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 3, 0, 0, 0, 7, 1, 65, 213, 49, 101, 116,
    26, 204, 112, 195, 35, 150, 37, 217, 100, 224, 98, 70, 0, 40, 128, 178, 255, 254, 239, 197,
    242, 220, 62, 105, 189, 151, 181, 197, 123, 103, 185, 114,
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
fn lp(out: &mut Vec<u8>, v: &[u8]) {
    out.extend_from_slice(&u32::try_from(v.len()).unwrap().to_le_bytes());
    out.extend_from_slice(v)
}
fn abort_frame<'a>(
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> samueldb_resource::ChargedBuffer<'a, Vec<u8>> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&[0x30; 16]);
    payload.extend_from_slice(&STORE);
    payload.extend_from_slice(&1_u64.to_le_bytes());
    lp(&mut payload, b"\x06\x0ad1c.create");
    payload.extend_from_slice(&[0x50; 16]);
    lp(&mut payload, b"\x07\x01A");
    payload.extend_from_slice(&DIGEST);
    payload.extend_from_slice(&[1, 0, 0]);
    encode_f1_frame(FileKind::Wal, 0x15, 1, &payload, g, c).unwrap()
}
fn inspect(bytes: &[u8], terminal: bool, g: &mut RequestGrant<'_>, c: &AtomicBool) {
    let scan = scan_segment(
        bytes,
        WalContext {
            store: STORE,
            writer: WRITER,
            object: 7,
            preceding_sealed_digest: [0; 32],
            previous_commit: 0,
        },
        g,
        c,
    )
    .unwrap();
    assert!(scan.complete());
    let mut candidate = ReplayState::from_seed(STORE, 0, 0, 1, None, 4, g).unwrap();
    candidate.finish_seed().unwrap();
    for i in 0..scan.records().len() {
        candidate
            .observe_scanned_create_record(&scan, i, g, c)
            .unwrap();
    }
    let key = ReplayKey {
        store: STORE,
        tenant: STORE,
        client: [0x50; 16],
        window: 1,
        kind: "d1c.create",
        key: b"A",
    };
    assert_eq!(
        (
            candidate.high_water(),
            candidate.frontier(),
            candidate.catalog_epoch()
        ),
        (2, 0, 0)
    );
    let a = candidate.inspect_candidate(key, Some(DIGEST), g).unwrap();
    let b = candidate.inspect_candidate(key, None, g).unwrap();
    assert!(a == b);
    if terminal {
        assert!(matches!(
            a,
            ReplayLookup::KnownDecision(TerminalCandidate::Aborted { reason: 1, .. })
        ));
    } else {
        assert!(matches!(a, ReplayLookup::ReserveOnly));
    }
    assert!(matches!(
        candidate.inspect_candidate(key, Some([8; 32]), g).unwrap(),
        ReplayLookup::Conflict
    ));
    assert_eq!(candidate.entries().len(), 1);
    assert!(candidate.plan_next(key, g).is_err());
    let distinct = ReplayKey { key: b"B", ..key };
    assert_eq!(
        candidate.plan_next(distinct, g).unwrap().bytes(),
        3_u128.to_be_bytes()
    );
    // Planning ID3 is inert, not issuing a new live reservation.
    assert_eq!(candidate.high_water(), 2);
    candidate.release_checked().unwrap();
    scan.release_checked().unwrap();
}
fn run(terminal: bool) {
    let ledger = ResourceLedger::new(budget(2_000_000));
    let mut g = ledger.admit(Estimate::known(budget(1_000_000))).unwrap();
    let c = AtomicBool::new(false);
    let parent = std::env::temp_dir().join(format!(
        "sdb-storage-failure-{}-{}",
        std::process::id(),
        terminal
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&parent)
        .unwrap();
    let _cleanup = Cleanup(parent.clone());
    let path = parent.join("store");
    let scope = FixtureScope {
        provider: [0x20; 16],
        qualification_generation: 1,
        closed_private_parent: true,
        all_writers_cooperative: true,
        stable_mount: true,
    };
    let mut root = FixtureRoot::provision(&path, scope, &mut g).unwrap();
    let file = path.join("wal").join("wal-seven");
    {
        let mut fence = root.acquire(&mut g).unwrap();
        let wal = fence
            .create_active_wal(
                Name::immutable(Parent::Wal, "wal-seven").unwrap(),
                E,
                &mut g,
            )
            .unwrap();
        let baseline = std::fs::read(&file).unwrap();
        assert_eq!(baseline, E);
        // A truly inadequate pre-submission input grant cannot alter any bytes.
        let mut empty = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert!(fence.append_wal(&wal, 64, F, &mut empty).is_err());
        empty.release_checked().unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), baseline);
        let AppendProgress::Complete(append) = fence.append_wal(&wal, 64, F, &mut g).unwrap()
        else {
            panic!("complete native reservation append")
        };
        let reserve = [E, F].concat();
        assert_eq!(std::fs::read(&file).unwrap(), reserve);
        if terminal {
            let proof = fence.barrier_append(&wal, append, &mut g).unwrap();
            assert!(fence.check_append_barrier(&wal, &proof));
            let abort = abort_frame(&mut g, &c);
            let AppendProgress::Complete(done) = fence
                .append_wal(
                    &wal,
                    u64::try_from(reserve.len()).unwrap(),
                    abort.as_slice(),
                    &mut g,
                )
                .unwrap()
            else {
                panic!("complete native terminal append")
            };
            let proof = fence.barrier_append(&wal, done, &mut g).unwrap();
            assert!(fence.check_append_barrier(&wal, &proof));
            let expected = [reserve.as_slice(), abort.as_slice()].concat();
            assert_eq!(std::fs::read(&file).unwrap(), expected);
            abort.release_checked().unwrap();
        // Lose the in-memory barrier/operation reply; independently inspect original files below.
        } else {
            let mut empty = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
            assert!(fence.barrier_append(&wal, append, &mut empty).is_err());
            empty.release_checked().unwrap();
            assert!(!fence.is_current());
            assert_eq!(std::fs::read(&file).unwrap(), reserve);
            assert!(fence
                .append_wal(&wal, u64::try_from(reserve.len()).unwrap(), F, &mut g)
                .is_err());
        }
    }
    let bytes = std::fs::read(&file).unwrap();
    if terminal {
        let next = root.acquire(&mut g).unwrap();
        assert!(next.is_current());
        drop(next);
    } else {
        assert!(root.acquire(&mut g).is_err());
    }
    inspect(&bytes, terminal, &mut g, &c);
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn readable_reservation_barrier_refusal_fences_writer() {
    run(false)
}
#[test]
fn confirmed_abort_lost_observation_keeps_exact_original_candidate() {
    run(true)
}
