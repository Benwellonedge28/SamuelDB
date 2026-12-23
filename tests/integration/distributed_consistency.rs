//! Private exact coherent cut reference tests.
use crate::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn frozen_complete_cut_no_partial() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 1000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let s = AtomicBool::new(false);
    let c = |id| Cut {
        scope: [1; 16],
        descriptor: [2; 32],
        participant: [id; 16],
        epoch: 1,
        position: 40,
    };
    let expected = [c(1), c(2), c(3)];
    let mut observed = expected.map(|cut| Completion {
        cut,
        authorized: true,
        complete: true,
    });
    assert_eq!(
        query_coverage([1; 16], [2; 32], &expected, &observed[..2], &mut g, &s).unwrap(),
        QueryCoverage::Incomplete
    );
    observed[2].cut.position = 41;
    assert_eq!(
        query_coverage([1; 16], [2; 32], &expected, &observed, &mut g, &s).unwrap(),
        QueryCoverage::Gap
    );
    observed[2].cut.position = 40;
    assert_eq!(
        query_coverage([1; 16], [2; 32], &expected, &observed, &mut g, &s).unwrap(),
        QueryCoverage::WholeCoverageCandidate
    );
    g.release_checked().unwrap();
}
