//! Private CLIENT-EXCHANGE0 fixture continuity only; no remote provider.
use super::{Page, PageObservation, SourceScope, SourceState};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn foreign_cut_never_splices_complete_candidate() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 1024);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let c = SourceScope {
        adapter: [1; 16],
        incarnation: 2,
        cut: 10,
        projection: [3; 32],
    };
    let start = SourceState::start(c);
    let (after, obs) = start
        .page(
            Page {
                source: c,
                ordinal: 0,
                terminal: false,
                complete: false,
            },
            &mut g,
        )
        .unwrap();
    assert_eq!(obs, PageObservation::Accepted);
    assert_eq!(after.next(), 1);
    let final_page = Page {
        source: c,
        ordinal: 1,
        terminal: true,
        complete: true,
    };
    let (wrong, o) = after
        .page(
            Page {
                source: SourceScope { cut: 11, ..c },
                ..final_page
            },
            &mut g,
        )
        .unwrap();
    assert_eq!(o, PageObservation::GapCloseCandidate);
    assert_eq!(
        wrong.page(final_page, &mut g).unwrap().1,
        PageObservation::Closed
    );
    assert_eq!(
        after.page(final_page, &mut g).unwrap().1,
        PageObservation::CompleteCloseCandidate
    );
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
