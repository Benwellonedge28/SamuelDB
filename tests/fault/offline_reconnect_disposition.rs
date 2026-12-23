//! Pure original offline settlement fixture, no actual mutation.
use crate::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn exact_original_settlement_and_checkpoint_gap() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 1000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let s = AtomicBool::new(false);
    let scope = Scope {
        tenant: [1; 16],
        device: [2; 16],
        incarnation: 1,
    };
    let key = GroupKey {
        scope,
        id: [3; 16],
        sealed: [4; 32],
    };
    let op = |sequence, key| Operation {
        scope,
        sequence,
        key: [key; 16],
        request: [key; 32],
        historical_schema: [5; 32],
        base: 1,
        semantic: Semantic::General,
    };
    let members = [op(8, 1), op(9, 2)];
    let group = Group::checked(key, &members, &mut g, &s).unwrap();
    let submitted = transfer(
        key,
        State::Provisional,
        key,
        Transfer::Acknowledged,
        &mut g,
        &s,
    )
    .unwrap();
    assert_eq!(submitted, State::Submitted);
    let unknown = transfer(key, submitted, key, Transfer::LostResult, &mut g, &s).unwrap();
    assert_eq!(unknown, State::Unknown);
    assert_eq!(
        next_action(key, unknown, key, true, &mut g, &s).unwrap(),
        Next::ResolveOriginal(key)
    );
    let t = Terminal {
        group: key,
        decision: Decision::Accepted,
        identity: [6; 32],
        complete_owner_marker: true,
    };
    let c = Checkpoint {
        scope,
        sequence: 7,
        earlier_complete: true,
    };
    assert_eq!(
        settle(&group, unknown, &members[..1], t, c, &mut g, &s).unwrap(),
        Settlement::Incomplete
    );
    assert_eq!(
        settle(
            &group,
            unknown,
            &members,
            t,
            Checkpoint { sequence: 6, ..c },
            &mut g,
            &s
        )
        .unwrap(),
        Settlement::Gap
    );
    let terminal = State::Terminal(t);
    assert_eq!(
        settle(&group, unknown, &members, t, c, &mut g, &s).unwrap(),
        Settlement::Candidate {
            state: terminal,
            remove_entire_overlay: true,
            checkpoint: Some(9)
        }
    );
    assert_eq!(
        settle(&group, terminal, &members, t, c, &mut g, &s).unwrap(),
        Settlement::Existing
    );
    let rejected = Terminal {
        decision: Decision::Rejected,
        ..t
    };
    assert_eq!(
        settle(&group, unknown, &members, rejected, c, &mut g, &s).unwrap(),
        Settlement::Candidate {
            state: State::Terminal(rejected),
            remove_entire_overlay: false,
            checkpoint: None
        }
    );
    assert_eq!(
        settle(&group, unknown, &[op(8, 1), op(9, 3)], t, c, &mut g, &s).unwrap(),
        Settlement::ConflictEvidence
    );
    g.release_checked().unwrap();
}
