//! Private JOINT-COUNT0 exact topology and voter observations.
use crate::{compare_topology, joint_count, Binding, NodeKey, Topology, TopologyComparison, Vote};
use core::sync::atomic::AtomicBool;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn exact_membership_is_not_takeover() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 10000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let s = AtomicBool::new(false);
    let b = Binding {
        group: [1; 16],
        epoch: 8,
        term: 5,
    };
    let k = |id| NodeKey {
        id: [id; 16],
        incarnation: 1,
    };
    let vote = |id| Vote {
        binding: b,
        key: k(id),
        yes: true,
    };
    let old = [k(1), k(2), k(3)];
    let new = [k(3), k(4), k(5)];
    let votes = [vote(1), vote(3), vote(4)];
    let c = joint_count(b, &old, &new, &votes, &mut g, &s).unwrap();
    assert_eq!((c.old_yes, c.new_yes, c.both), (2, 2, true));
    let stale = [
        vote(1),
        Vote {
            key: NodeKey {
                incarnation: 0,
                ..k(3)
            },
            ..vote(3)
        },
        vote(4),
    ];
    assert!(!joint_count(b, &old, &new, &stale, &mut g, &s).unwrap().both);
    assert!(joint_count(b, &old, &new, &[vote(1), vote(1)], &mut g, &s).is_err());
    let a = Topology {
        group: b.group,
        epoch: 8,
        complete: true,
        nodes: &old,
    };
    assert_eq!(
        compare_topology(a, a, &mut g, &s).unwrap(),
        TopologyComparison::Equal
    );
    assert_eq!(
        compare_topology(a, Topology { epoch: 9, ..a }, &mut g, &s).unwrap(),
        TopologyComparison::NotComparable
    );
    assert_eq!(
        compare_topology(
            a,
            Topology {
                complete: false,
                ..a
            },
            &mut g,
            &s
        )
        .unwrap(),
        TopologyComparison::NotComparable
    );
    assert_eq!(
        compare_topology(a, Topology { nodes: &new, ..a }, &mut g, &s).unwrap(),
        TopologyComparison::Different
    );
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
