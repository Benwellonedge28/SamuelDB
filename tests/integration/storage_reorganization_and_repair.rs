//! Private isolated LSM-V1 verification, not actual reorganization.
use crate::*;
use core::sync::atomic::AtomicBool;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
fn budget(n: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::WorkUnits, n)
        .with(Dimension::MemoryBytes, n)
        .with(Dimension::RetainedBytes, n)
        .with(Dimension::InputBytes, n)
}
#[test]
fn exact_compaction_snapshot_oracle() {
    let ledger = ResourceLedger::new(budget(1_000_000));
    let mut g = ledger.admit(Estimate::known(budget(1_000_000))).unwrap();
    let c = AtomicBool::new(false);
    let row = |version, effect| Record {
        key: 1,
        version,
        effect,
    };
    let a = Run::encode(
        1,
        0,
        &[row(10, Effect::Put(100)), row(5, Effect::Put(50))],
        &mut g,
        &c,
    )
    .unwrap();
    let b = Run::encode(
        1,
        1,
        &[row(8, Effect::Delete), row(2, Effect::Put(20))],
        &mut g,
        &c,
    )
    .unwrap();
    let runs = [a, b];
    let scope = Scope {
        generation: 1,
        floor: 0,
        complete: true,
        retention_known: true,
    };
    let original = Manifest::verify(scope, &runs, &mut g, &c).unwrap();
    let result = compact(&original, 2, 6, &mut g, &c).unwrap();
    assert_eq!(result.len(), 3);
    let next = [result];
    assert!(Manifest::verify(
        Scope {
            generation: 2,
            ..scope
        },
        &next,
        &mut g,
        &c
    )
    .is_err());
    let m = Manifest::verify(
        Scope {
            generation: 2,
            floor: 6,
            ..scope
        },
        &next,
        &mut g,
        &c,
    )
    .unwrap();
    for (h, want) in [
        (6, Some(50)),
        (7, Some(50)),
        (8, None),
        (9, None),
        (10, Some(100)),
        (u64::MAX, Some(100)),
    ] {
        assert_eq!(lookup(&m, 1, h, None, &mut g, &c).unwrap(), want);
        assert_eq!(lookup(&original, 1, h, None, &mut g, &c).unwrap(), want);
    }
    let zero = compact(&original, 3, 0, &mut g, &c).unwrap();
    assert_eq!(zero.len(), 4);
    zero.release_checked().unwrap();
    m.release_checked().unwrap();
    original.release_checked().unwrap();
    let [r] = next;
    r.release_checked().unwrap();
    let [a, b] = runs;
    a.release_checked().unwrap();
    b.release_checked().unwrap();
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn exact_freeze_codec_filter_conflict() {
    let ledger = ResourceLedger::new(budget(100_000));
    let mut g = ledger.admit(Estimate::known(budget(100_000))).unwrap();
    let c = AtomicBool::new(false);
    let mut mem = Memtable::new(1, 5, &mut g).unwrap();
    let r = |key, version, effect| Record {
        key,
        version,
        effect,
    };
    for x in [
        r(9, 4, Effect::Put(7)),
        r(1, 2, Effect::Put(5)),
        r(1, 3, Effect::Delete),
        r(1, 2, Effect::Put(5)),
    ] {
        mem.push(x, &mut g).unwrap();
    }
    let run = mem.freeze(0, &mut g, &c).unwrap();
    assert_eq!(run.len(), 3);
    let f = Filter::build(&run, 8, &mut g, &c).unwrap();
    assert_eq!(f.bytes(), [2]);
    assert!(f.possible(&run, 17, &mut g).unwrap());
    assert!(!f.possible(&run, 2, &mut g).unwrap());
    f.release_checked().unwrap();
    let mut wrong = run.bytes().to_vec();
    wrong[63] = 1;
    assert!(Run::from_bytes(1, 0, &wrong, &mut g, &c).is_err());
    assert!(Run::from_bytes(2, 0, run.bytes(), &mut g, &c).is_err());
    mem.push(r(1, 2, Effect::Put(6)), &mut g).unwrap();
    assert!(mem.freeze(0, &mut g, &c).is_err());
    let b = Run::encode(1, 1, &[r(1, 3, Effect::Put(3))], &mut g, &c).unwrap();
    let runs = [run, b];
    assert!(Manifest::verify(
        Scope {
            generation: 1,
            floor: 0,
            complete: true,
            retention_known: true
        },
        &runs,
        &mut g,
        &c
    )
    .is_err());
    let [a, b] = runs;
    a.release_checked().unwrap();
    b.release_checked().unwrap();
    mem.release_checked().unwrap();
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}

#[test]
fn exact_empty_manifest_foreign_grant_refuses() {
    let l = ResourceLedger::new(budget(10000));
    let other = ResourceLedger::new(budget(10000));
    let mut g = l.admit(Estimate::known(budget(10000))).unwrap();
    let mut foreign = other.admit(Estimate::known(budget(10000))).unwrap();
    let c = AtomicBool::new(false);
    let m = Manifest::verify(
        Scope {
            generation: 1,
            floor: 0,
            complete: true,
            retention_known: true,
        },
        &[],
        &mut g,
        &c,
    )
    .unwrap();
    assert_eq!(lookup(&m, 8, 0, None, &mut g, &c).unwrap(), None);
    assert!(lookup(&m, 8, 0, None, &mut foreign, &c).is_err());
    assert!(compact(&m, 2, 0, &mut foreign, &c).is_err());
    m.release_checked().unwrap();
    g.release_checked().unwrap();
    foreign.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    assert_eq!(other.snapshot().unwrap().held(), Quantities::ZERO);
}
