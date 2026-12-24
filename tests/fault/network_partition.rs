//! Selected private JOINT-COUNT0 fixture; no network or election.
use crate::{joint_count, Binding, Counts, NodeKey, Vote};
use core::sync::atomic::AtomicBool;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

#[test]
fn both_majorities_and_incarnation_are_independent() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 10000);
    let ledger = ResourceLedger::new(q);
    let mut g = ledger.admit(Estimate::known(q)).unwrap();
    let s = AtomicBool::new(false);
    let binding = Binding {
        group: [11; 16],
        epoch: 8,
        term: 4,
    };
    let key = |id| NodeKey {
        id: [id; 16],
        incarnation: 1,
    };
    let old = [key(1), key(2), key(3)];
    let new = [key(3), key(4), key(5)];
    let vote = |id| Vote {
        binding,
        key: key(id),
        yes: true,
    };
    for (v, expected) in [
        (
            [vote(1), vote(2), vote(4)],
            Counts {
                old_yes: 2,
                old_count: 3,
                new_yes: 1,
                new_count: 3,
                both: false,
            },
        ),
        (
            [vote(1), vote(3), vote(4)],
            Counts {
                old_yes: 2,
                old_count: 3,
                new_yes: 2,
                new_count: 3,
                both: true,
            },
        ),
        (
            [
                vote(1),
                Vote {
                    key: NodeKey {
                        incarnation: 0,
                        ..key(3)
                    },
                    ..vote(3)
                },
                vote(4),
            ],
            Counts {
                old_yes: 1,
                old_count: 3,
                new_yes: 1,
                new_count: 3,
                both: false,
            },
        ),
    ] {
        assert_eq!(
            joint_count(binding, &old, &new, &v, &mut g, &s).unwrap(),
            expected
        );
    }
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
