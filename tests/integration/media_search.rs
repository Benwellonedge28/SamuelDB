use super::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn literal_boundaries_and_stable_pair() {
    let q = Quantities::ZERO
        .with(Dimension::WorkUnits, 100000)
        .with(Dimension::MemoryBytes, 100000)
        .with(Dimension::RetainedBytes, 100000)
        .with(Dimension::InputBytes, 100000);
    let ledger = ResourceLedger::new(q);
    let mut g = ledger.admit(Estimate::known(q)).unwrap();
    let c = AtomicBool::new(false);
    let pair = |n| Pair {
        asset: [n; 16],
        revision: [1; 16],
    };
    let rows = [
        Candidate {
            pair: pair(2),
            text: Slot::Eligible(&["ab"]),
            vector: Slot::Absent,
        },
        Candidate {
            pair: pair(3),
            text: Slot::Eligible(&["a", "b"]),
            vector: Slot::Absent,
        },
        Candidate {
            pair: pair(1),
            text: Slot::Eligible(&["ab", "xy"]),
            vector: Slot::Absent,
        },
    ];
    let lanes = || Lanes {
        terms: Some(&["ab", "xy"]),
        vector: None,
        text_allowed: true,
        vector_allowed: false,
        rank_allowed: true,
    };
    let zero = Value::Integer(BigInt::zero());
    let out = search(
        lanes(),
        &rows,
        &[pair(2), pair(3), pair(1)],
        3,
        &zero,
        &mut g,
        &c,
    )
    .unwrap();
    assert_eq!(out.as_slice(), &[pair(1), pair(2)]);
    out.release_checked().unwrap();
    assert!(search(lanes(), &rows, &[pair(2), pair(3)], 1, &zero, &mut g, &c).is_err());
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
