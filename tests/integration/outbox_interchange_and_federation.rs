//! Private source page fixture, no outbox or durable effect dispatch.
use super::{Page, PageObservation, SourceScope, SourceState};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn exact_projection_and_complete_terminal_are_both_required() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 1024);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let c = SourceScope {
        adapter: [4; 16],
        incarnation: 1,
        cut: 20,
        projection: [7; 32],
    };
    let after = SourceState::start(c)
        .page(
            Page {
                source: c,
                ordinal: 0,
                terminal: false,
                complete: false,
            },
            &mut g,
        )
        .unwrap()
        .0;
    let p = Page {
        source: c,
        ordinal: 1,
        terminal: true,
        complete: true,
    };
    for (page, expect) in [
        (p, PageObservation::CompleteCloseCandidate),
        (
            Page {
                source: SourceScope {
                    projection: [9; 32],
                    ..c
                },
                ..p
            },
            PageObservation::GapCloseCandidate,
        ),
        (
            Page {
                complete: false,
                ..p
            },
            PageObservation::IncompleteCloseCandidate,
        ),
        (Page { ordinal: 2, ..p }, PageObservation::GapCloseCandidate),
    ] {
        let (closed, verdict) = after.page(page, &mut g).unwrap();
        assert_eq!(verdict, expect);
        assert_eq!(closed.next(), 1);
        assert_eq!(closed.page(p, &mut g).unwrap().1, PageObservation::Closed);
    }
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
