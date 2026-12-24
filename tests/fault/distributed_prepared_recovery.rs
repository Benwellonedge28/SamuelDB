//! Private exact DT1 fixture, no real authority.
use crate::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn exact_original_decision_and_application() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 100000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let s = AtomicBool::new(false);
    let k = Operation {
        scope: [1; 16],
        tx: [2; 16],
        request: [3; 32],
        home: [4; 16],
        home_incarnation: 1,
        participants: [5; 32],
        epoch: 8,
    };
    let p = |id| Participant {
        id: [id; 16],
        incarnation: 1,
        range_generation: 8,
        effect: [id; 32],
    };
    let ps = [p(1), p(2), p(3)];
    let enrolled = Enrolled::checked(k, &ps, &mut g, &s).unwrap();
    let r = |participant| Prepare {
        operation: k,
        participant,
        durable_marker: true,
    };
    let receipts = ps.map(r);
    assert_eq!(
        enrolled
            .prepare_status(&receipts[..2], true, true, &mut g, &s)
            .unwrap(),
        PrepareStatus::Incomplete
    );
    assert!(enrolled
        .prepare_status(&[r(p(1)), r(p(1))], true, true, &mut g, &s)
        .is_err());
    let auth = Authority {
        home: k.home,
        incarnation: 1,
        term: 1,
        config: 1,
    };
    let event = TerminalEvent {
        operation: k,
        decision: Decision::Commit,
        authority: auth,
        committed_log_marker: true,
    };
    assert_eq!(
        enrolled
            .prepare_status(&receipts, true, true, &mut g, &s)
            .unwrap(),
        PrepareStatus::CommitCandidate
    );
    assert_eq!(
        decide(&enrolled, &receipts, true, true, auth, None, event, &mut g, &s).unwrap(),
        DecisionStatus::Observed(event)
    );
    assert_eq!(
        decide(
            &enrolled,
            &receipts,
            true,
            true,
            auth,
            Some(event),
            event,
            &mut g,
            &s
        )
        .unwrap(),
        DecisionStatus::Existing
    );
    let abort = TerminalEvent {
        decision: Decision::Abort,
        ..event
    };
    assert_eq!(
        decide(
            &enrolled,
            &receipts,
            true,
            true,
            auth,
            Some(event),
            abort,
            &mut g,
            &s
        )
        .unwrap(),
        DecisionStatus::IntegrityFault
    );
    assert_eq!(
        apply_terminal(k, p(1), LocalState::Unseen, Some(event), &mut g, &s).unwrap(),
        ApplyStatus::IntegrityFault
    );
    let t = apply_terminal(k, p(1), LocalState::Unseen, Some(abort), &mut g, &s).unwrap();
    assert_eq!(t, ApplyStatus::Observed(LocalState::Aborted(p(1), abort)));
    assert_eq!(
        delayed_prepare(LocalState::Aborted(p(1), abort), r(p(1)), &mut g, &s).unwrap(),
        ApplyStatus::Existing
    );
    assert_eq!(
        application_coverage(
            &enrolled,
            event,
            &[Application {
                participant: p(1),
                terminal: event,
                applied_marker: true
            }],
            &mut g,
            &s
        )
        .unwrap(),
        ApplicationCoverage {
            decision: Decision::Commit,
            applied: 1,
            complete: false
        }
    );
    assert_eq!(
        recover(r(p(1)), None, Some(event), &mut g, &s).unwrap(),
        ApplyStatus::Unresolved
    );
    let route = Route {
        scope: k.scope,
        home: k.home,
        incarnation: 1,
        epoch: 8,
    };
    assert_eq!(
        recover(r(p(1)), Some(route), Some(event), &mut g, &s).unwrap(),
        ApplyStatus::Observed(LocalState::Applied(p(1), event))
    );
    let a = Range {
        id: [1; 16],
        scope: k.scope,
        group: [6; 16],
        generation: 8,
        lo: 0,
        hi: 100,
    };
    let b = Range {
        id: [2; 16],
        lo: 100,
        hi: 200,
        ..a
    };
    assert_eq!(
        cover(k.scope, 8, &[a, b], 99, 101, &mut g, &s).unwrap(),
        Coverage::Rows { first: 0, end: 2 }
    );
    assert!(cover(k.scope, 8, &[a, Range { lo: 99, ..b }], 99, 101, &mut g, &s).is_err());
    assert_eq!(
        cover(k.scope, 8, &[a, b], 200, 201, &mut g, &s).unwrap(),
        Coverage::NotCovered
    );
    assert!(!writer_candidate(
        a.group,
        8,
        WriterFact {
            group: a.group,
            epoch: 8,
            current_fence: true,
            stage_only: true
        },
        &mut g,
        &s
    )
    .unwrap());
    g.release_checked().unwrap();
}
