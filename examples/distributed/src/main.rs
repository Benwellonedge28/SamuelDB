//! Exact DT1-LEDGER0 demonstration using actual immutable reference owner.
//! All participants, commits and arithmetic are explicitly synthetic; no network.
#![forbid(unsafe_code)]
use core::sync::atomic::AtomicBool;
use samueldb_distributed::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
use std::process::ExitCode;

fn demonstration() -> Option<()> {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 10000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).ok()?;
    let stop = AtomicBool::new(false);
    let op = Operation {
        scope: [1; 16],
        tx: [2; 16],
        request: [3; 32],
        home: [4; 16],
        home_incarnation: 1,
        participants: [5; 32],
        epoch: 8,
    };
    let p = Participant {
        id: [1; 16],
        incarnation: 1,
        range_generation: 8,
        effect: [6; 32],
    };
    let q_part = Participant {
        id: [2; 16],
        effect: [7; 32],
        ..p
    };
    let members = [p, q_part];
    let enrolled = Enrolled::checked(op, &members, &mut g, &stop).ok()?;
    let receipts = members.map(|participant| Prepare {
        operation: op,
        participant,
        durable_marker: true,
    });
    if enrolled
        .prepare_status(&receipts[..1], true, true, &mut g, &stop)
        .ok()?
        != PrepareStatus::Incomplete
    {
        return None;
    }
    println!("one fixture prepare: incomplete");
    if enrolled
        .prepare_status(&receipts, true, true, &mut g, &stop)
        .ok()?
        != PrepareStatus::CommitCandidate
    {
        return None;
    }
    println!("two matching fixture prepares: commit candidate only");
    let auth = Authority {
        home: op.home,
        incarnation: op.home_incarnation,
        term: 2,
        config: 3,
    };
    let event = TerminalEvent {
        operation: op,
        decision: Decision::Commit,
        authority: auth,
        committed_log_marker: true,
    };
    if decide(
        &enrolled, &receipts, true, true, auth, None, event, &mut g, &stop,
    )
    .ok()?
        != DecisionStatus::Observed(event)
    {
        return None;
    }
    if apply_terminal(op, q_part, LocalState::Unseen, Some(event), &mut g, &stop).ok()?
        != ApplyStatus::IntegrityFault
    {
        return None;
    }
    if apply_terminal(
        op,
        p,
        LocalState::Prepared(receipts[0]),
        Some(event),
        &mut g,
        &stop,
    )
    .ok()?
        != ApplyStatus::Observed(LocalState::Applied(p, event))
    {
        return None;
    }
    if apply_terminal(
        op,
        q_part,
        LocalState::Prepared(receipts[1]),
        Some(event),
        &mut g,
        &stop,
    )
    .ok()?
        != ApplyStatus::Observed(LocalState::Applied(q_part, event))
    {
        return None;
    }
    let apps = members.map(|participant| Application {
        participant,
        terminal: event,
        applied_marker: true,
    });
    let one = application_coverage(&enrolled, event, &apps[..1], &mut g, &stop).ok()?;
    let all = application_coverage(&enrolled, event, &apps, &mut g, &stop).ok()?;
    if one.applied != 1 || one.complete || all.applied != 2 || !all.complete {
        return None;
    }
    if decide(
        &enrolled,
        &receipts,
        true,
        true,
        auth,
        Some(event),
        event,
        &mut g,
        &stop,
    )
    .ok()?
        != DecisionStatus::Existing
    {
        return None;
    }
    let wrong = TerminalEvent {
        operation: Operation {
            request: [99; 32],
            ..op
        },
        ..event
    };
    if decide(
        &enrolled,
        &receipts,
        true,
        true,
        auth,
        Some(event),
        wrong,
        &mut g,
        &stop,
    )
    .ok()?
        != DecisionStatus::Unresolved
    {
        return None;
    }
    let other = TerminalEvent {
        decision: Decision::Abort,
        ..event
    };
    if decide(
        &enrolled,
        &receipts,
        true,
        true,
        auth,
        Some(event),
        other,
        &mut g,
        &stop,
    )
    .ok()?
        != DecisionStatus::IntegrityFault
    {
        return None;
    }
    g.release_checked().ok()?;
    let snap = l.snapshot().ok()?;
    if snap.held() != Quantities::ZERO || snap.consumed().get(Dimension::WorkUnits) == 0 {
        return None;
    }
    println!("both fixture participants applied");
    println!("fixture arithmetic: {}", 4u64.checked_add(6)?);
    Some(())
}
fn main() -> ExitCode {
    if demonstration().is_some() {
        ExitCode::SUCCESS
    } else {
        eprintln!("DT1 fixture incomplete or mismatched");
        ExitCode::FAILURE
    }
}
#[test]
fn original_fixture_demo() {
    assert!(demonstration().is_some());
}
