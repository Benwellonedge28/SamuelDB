//! Private DIST-CUT0 geometry and progression fixture only.
use super::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn exact_geometry_and_per_source_frontiers() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 1000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let s = AtomicBool::new(false);
    let old = Shape {
        id: [1; 16],
        object: [2; 16],
        class: [3; 32],
        lo: 0,
        hi: 100,
    };
    let (left, right) = split(old, 50, [2; 16], [3; 16], true, &mut g, &s)
        .unwrap()
        .unwrap();
    assert_eq!((left.lo, left.hi, right.lo, right.hi), (0, 50, 50, 100));
    assert!(split(old, 0, [2; 16], [3; 16], true, &mut g, &s).is_err());
    assert_eq!(
        merge(left, right, [4; 16], true, true, &mut g, &s)
            .unwrap()
            .unwrap()
            .hi,
        100
    );
    let plan = Plan {
        id: [1; 32],
        epoch: 8,
        phase: Phase::CatchingUp,
    };
    let expected = [
        SourceFrontier {
            source: [1; 16],
            frontier: 40,
        },
        SourceFrontier {
            source: [2; 16],
            frontier: 60,
        },
    ];
    let bad = [
        expected[0],
        SourceFrontier {
            frontier: 59,
            ..expected[1]
        },
    ];
    let e = MoveEvidence {
        id: plan.id,
        epoch: 8,
        target_epoch: 9,
        expected: &expected,
        observed: &bad,
        target_complete: true,
        drained: true,
        fence: true,
        placement: true,
        committed_map: true,
        cleanup: false,
        retention_release: false,
        definitely_no_publication: false,
        uncertain: false,
        cancel: false,
    };
    assert_eq!(advance(plan, e, &mut g, &s).unwrap(), plan);
    let e = MoveEvidence {
        observed: &expected,
        ..e
    };
    let fenced = advance(plan, e, &mut g, &s).unwrap();
    assert_eq!(fenced.phase, Phase::Fenced);
    let published = advance(fenced, e, &mut g, &s).unwrap();
    assert_eq!(published.phase, Phase::Published);
    assert_eq!(
        advance(published, MoveEvidence { cancel: true, ..e }, &mut g, &s).unwrap(),
        published
    );
    g.release_checked().unwrap();
}
