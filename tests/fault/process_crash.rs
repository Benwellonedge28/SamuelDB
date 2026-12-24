//! Actual abrupt OS process death at all five selected private Native boundaries.
#![forbid(unsafe_code)]
#[path = "../integration/crash_recovery.rs"]
mod owner_fixture;
use owner_fixture::{
    assert_process_observation, budget, build_fixture, bytes, grant, meta, pair, scope, Cut,
    SandboxParent,
};
use samueldb_error::ErrorCode;
use samueldb_platform::DisposableReadParent;
use samueldb_resource::{Quantities, ResourceLedger};
use samueldb_storage_native::{
    PhysicalName, PhysicalScan, ReadOnlyGenesisCapture, ReadOnlyGenesisInspection,
};
use std::{
    io::Write,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    os::unix::process::ExitStatusExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
// Serialize process-spawn and same-process fixture probes: another fork may
// transiently inherit an open advisory-lock description before exec closes it.
// These tests target independent crash boundaries, not concurrent fork locking.
static PROCESS_FIXTURE_GATE: std::sync::Mutex<()> = std::sync::Mutex::new(());
struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[test]
#[ignore = "private subprocess entry, invoked only by the actual parent test"]
fn child_entry() {
    let path = std::env::var_os("SDB238_CRASH_PARENT").expect("subprocess parent");
    let parent = PathBuf::from(path);
    assert!(parent.parent() == Some(std::env::temp_dir().as_path()));
    assert!(parent
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("sdb238-crash-"));
    let cut = match std::env::var("SDB238_CRASH_CUT").unwrap().as_str() {
        "before" => Cut::Before,
        "reserve" => Cut::Reserve,
        "commit" => Cut::Commit,
        "partial" => Cut::Partial,
        "lost-barrier" => Cut::LostBarrier,
        _ => panic!("invalid fixture cut"),
    };
    build_fixture(&parent, cut, true, None);
}
fn spawn_paused(parent: &Path, cut: Cut) -> ChildGuard {
    let mut child = ChildGuard(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "child_entry",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("SDB238_CRASH_PARENT", parent)
            .env("SDB238_CRASH_CUT", cut.arg())
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let start = Instant::now();
    loop {
        if let Ok(marker) = std::fs::read_to_string(parent.join("reached")) {
            if marker.trim() == cut.arg() {
                break;
            }
        }
        assert!(
            child.0.try_wait().unwrap().is_none(),
            "child failed before reached boundary"
        );
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "child failed to reach exact interruption boundary"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    child
}
fn kill_original(child: &mut ChildGuard) {
    child.0.kill().unwrap();
    assert_eq!(child.0.wait().unwrap().signal(), Some(9));
}
fn exact_file(path: &Path, bytes: &[u8]) {
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .unwrap();
    f.write_all(bytes).unwrap();
}
#[test]
fn actual_process_death_five_owner_boundaries() {
    let _serial = PROCESS_FIXTURE_GATE.lock().expect("fixture gate");
    for cut in [
        Cut::Before,
        Cut::Partial,
        Cut::LostBarrier,
        Cut::Reserve,
        Cut::Commit,
    ] {
        let candidate = SandboxParent::fresh_path(cut.arg());
        let ledger = ResourceLedger::new(budget(200_000_000));
        let mut g = grant(&ledger);
        let owned = DisposableReadParent::create(&candidate, scope(), &mut g).unwrap();
        let p = SandboxParent(candidate.clone());
        let mut child = spawn_paused(&p.0, cut);
        // Before actual process death, capture both exact root/anchor/directory
        // handles and the original named member identities. No bytes or sync.
        let captured = owned.capture_live(&mut g).unwrap();
        let genesis = ReadOnlyGenesisCapture::capture(&captured, pair(), &mut g).unwrap();
        let busy = captured
            .acquire_read(&mut g)
            .err()
            .expect("live exclusive writer refuses shared read");
        assert_eq!(busy.code(), ErrorCode::Busy);
        kill_original(&mut child);
        assert!(
            owned.capture_live(&mut g).is_err(),
            "late capture without live writer cannot adopt old root"
        );
        let observation = ReadOnlyGenesisInspection::inspect(
            captured.acquire_read(&mut g).unwrap(),
            genesis,
            meta(),
            &mut g,
        )
        .unwrap();
        assert_eq!(observation.store_meta_bytes(), bytes::A);
        assert_eq!(observation.current_descriptor_bytes(), bytes::K);
        assert_eq!(observation.manifest_bytes(), bytes::J);
        if cut == Cut::Partial {
            assert!(matches!(
                observation.active_scan(),
                PhysicalScan::Unresolved {
                    first_offset: 64,
                    verified_frames: 0
                }
            ));
        } else {
            assert!(matches!(
                observation.active_scan(),
                PhysicalScan::Complete { .. }
            ));
        }
        // Prove actual shared lock excludes a competing exclusive lock while
        // the original read-only observation and all member handles are live.
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("store/lock"))
            .unwrap();
        assert!(matches!(
            lock.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        assert_process_observation(
            observation.manifest_bytes(),
            observation.active_bytes(),
            cut,
            &mut g,
        );
        observation.recheck(&mut g).unwrap();
        assert_process_observation(
            observation.manifest_bytes(),
            observation.active_bytes(),
            cut,
            &mut g,
        );
        observation.recheck(&mut g).unwrap();
        observation.release_checked().unwrap();
        // No root/Writer was re-adopted; this raw lock probe is only a test
        // check that exact shared read custody was actually released.
        lock.try_lock().unwrap();
        lock.unlock().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        println!("actual SIGKILL and captured original read-only shared-lock inspection at {} (no Native re-adoption)",cut.arg());
    }
}
#[test]
fn captured_read_only_original_identity_refuses_replacements() {
    let _serial = PROCESS_FIXTURE_GATE.lock().expect("fixture gate");
    for case in [
        "anchor",
        "root",
        "member",
        "absent-slot",
        "hardlink",
        "wrong-meta",
        "changed-content",
    ] {
        let candidate = SandboxParent::fresh_path(case);
        let ledger = ResourceLedger::new(budget(200_000_000));
        let mut g = grant(&ledger);
        let owned = DisposableReadParent::create(&candidate, scope(), &mut g).unwrap();
        let p = SandboxParent(candidate.clone());
        let mut child = spawn_paused(&p.0, Cut::Before);
        let captured = owned.capture_live(&mut g).unwrap();
        let genesis = ReadOnlyGenesisCapture::capture(&captured, pair(), &mut g).unwrap();
        kill_original(&mut child);
        let root = p.0.join("store");
        let wal_path = root
            .join("wal")
            .join(PhysicalName::wal(pair()).unwrap().text());
        match case {
            "anchor" => {
                std::fs::rename(root.join("lock"), root.join("lock-old")).unwrap();
                exact_file(&root.join("lock"), b"");
                assert!(captured.acquire_read(&mut g).is_err());
                genesis.release_checked().unwrap();
            }
            "root" => {
                std::fs::rename(&root, p.0.join("store-old")).unwrap();
                std::fs::DirBuilder::new()
                    .mode(0o700)
                    .create(&root)
                    .unwrap();
                assert!(captured.acquire_read(&mut g).is_err());
                genesis.release_checked().unwrap();
            }
            "member" => {
                // Compare inode identity before first read, even for identical bytes.
                std::fs::rename(root.join("Store.meta"), root.join("meta-old")).unwrap();
                exact_file(&root.join("Store.meta"), bytes::A);
                assert!(ReadOnlyGenesisInspection::inspect(
                    captured.acquire_read(&mut g).unwrap(),
                    genesis,
                    meta(),
                    &mut g
                )
                .is_err());
            }
            "absent-slot" => {
                exact_file(&root.join("CURRENT.B"), bytes::K);
                assert!(ReadOnlyGenesisInspection::inspect(
                    captured.acquire_read(&mut g).unwrap(),
                    genesis,
                    meta(),
                    &mut g
                )
                .is_err());
            }
            "hardlink" => {
                std::fs::hard_link(&wal_path, root.join("wal/linked")).unwrap();
                assert!(ReadOnlyGenesisInspection::inspect(
                    captured.acquire_read(&mut g).unwrap(),
                    genesis,
                    meta(),
                    &mut g
                )
                .is_err());
            }
            "wrong-meta" => {
                let mut expected = meta();
                expected.store = [9; 16];
                assert!(ReadOnlyGenesisInspection::inspect(
                    captured.acquire_read(&mut g).unwrap(),
                    genesis,
                    expected,
                    &mut g
                )
                .is_err());
            }
            "changed-content" => {
                let observation = ReadOnlyGenesisInspection::inspect(
                    captured.acquire_read(&mut g).unwrap(),
                    genesis,
                    meta(),
                    &mut g,
                )
                .unwrap();
                let mut changed = observation.active_bytes().to_vec();
                changed[0] ^= 1;
                // Deliberate noncooperative same inode mutation of disposable
                // fixture only. A retained reader must fail revalidation.
                std::fs::write(&wal_path, changed).unwrap();
                assert!(observation.recheck(&mut g).is_err());
                observation.release_checked().unwrap();
            }
            _ => panic!("unknown negative fixture"),
        }
        g.release_checked().unwrap();
        assert_eq!(
            ledger.snapshot().unwrap().held(),
            Quantities::ZERO,
            "failed cleanup case {case}"
        );
    }
}

#[test]
fn selected_interruption_callback_return_fences_original() {
    let _serial = PROCESS_FIXTURE_GATE.lock().expect("fixture gate");
    for cut in [Cut::Partial, Cut::LostBarrier] {
        let p = SandboxParent::new("returned-pauses");
        build_fixture(&p.0, cut, false, None);
    }
}
