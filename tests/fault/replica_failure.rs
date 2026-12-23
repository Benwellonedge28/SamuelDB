//! Private REPL-MODEL0 scalar fixture evidence, not real replica repair.
use crate::*;
#[test]
fn exact_ack_apply_and_predecessor() {
    let key = ProbeKey {
        group: [1; 16],
        leader: 1,
        config: 1,
        term: 1,
        peer: 1,
        nonce: 2,
    };
    let p = Probe {
        key,
        previous: 40,
        highest_sent: 49,
        verified_match: 41,
    };
    let ack = Ack {
        key,
        index: 52,
        positive: true,
        durable_marker: true,
    };
    assert_eq!(
        observe_ack(
            p,
            Ack {
                key: ProbeKey { nonce: 1, ..key },
                ..ack
            }
        ),
        (p, AckStatus::Ignored)
    );
    assert_eq!(observe_ack(p, ack), (p, AckStatus::Invalid));
    let (next, status) = observe_ack(p, Ack { index: 49, ..ack });
    assert_eq!((next.verified_match, status), (49, AckStatus::Observed));
    assert_eq!(
        observe_ack(
            next,
            Ack {
                index: 30,
                positive: false,
                ..ack
            }
        )
        .0,
        next
    );
    assert_eq!(predecessor(39, 40, false), Predecessor::StageSnapshot);
    assert_eq!(predecessor(39, 40, true), Predecessor::IntegrityFault);
    let a = Applied {
        group: [1; 16],
        incarnation: 1,
        cursor: 8,
        digest: [1; 32],
    };
    let st = Stamp {
        group: a.group,
        incarnation: 1,
        index: 9,
        digest: [2; 32],
        committed: true,
    };
    assert_eq!(apply(a, st, None), (a, ApplyStatus::CandidateApply));
    let (next, status) = apply(
        a,
        st,
        Some(ApplyEvent {
            stamp: st,
            completed: true,
        }),
    );
    assert_eq!((next.cursor, status), (9, ApplyStatus::ObservedApplied));
    assert_eq!(apply(next, st, None), (next, ApplyStatus::Existing));
    assert_eq!(
        apply(
            next,
            Stamp {
                digest: [3; 32],
                ..st
            },
            None
        ),
        (next, ApplyStatus::IntegrityFault)
    );
    assert_eq!(
        apply(next, Stamp { index: 11, ..st }, None),
        (next, ApplyStatus::Gap)
    );
}
#[test]
fn exact_comparison_rejoin_and_vote() {
    let f = Frontier {
        group: [1; 16],
        config: 1,
        incarnation: 1,
        durable: 50,
        commit: 50,
        applied: 50,
    };
    assert_eq!(
        lag(f, Frontier { applied: 48, ..f }),
        Some(Lag {
            durable_gap: 0,
            applied_gap: 2
        })
    );
    assert_eq!(
        lag(
            f,
            Frontier {
                incarnation: 2,
                ..f
            }
        ),
        None
    );
    let ch = Challenge {
        group: f.group,
        scope: [2; 16],
        incarnation: 1,
        config: 1,
        profile: [3; 16],
        cut: 40,
        coverage: [1; 32],
        challenge: [2; 32],
    };
    let a = RootObservation {
        challenge: ch,
        logical: [3; 32],
        physical: [4; 32],
        complete: true,
        authenticated_fixture: true,
    };
    assert_eq!(
        compare_roots(
            a,
            RootObservation {
                physical: [5; 32],
                ..a
            }
        ),
        Comparison::LogicalMatch
    );
    assert_eq!(
        compare_roots(
            a,
            RootObservation {
                logical: [6; 32],
                ..a
            }
        ),
        Comparison::LogicalMismatch
    );
    assert_eq!(
        compare_roots(
            a,
            RootObservation {
                challenge: Challenge { cut: 41, ..ch },
                ..a
            }
        ),
        Comparison::NotComparable
    );
    let at = Attempt {
        group: f.group,
        config: 1,
        attempt: 7,
    };
    let staged = repair(
        Repair::Quarantined {
            group: f.group,
            config: 1,
        },
        f.group,
        1,
        RepairEvent::Stage(at),
    );
    assert_eq!(staged, Repair::Staged(at));
    assert_eq!(
        repair(
            staged,
            f.group,
            2,
            RepairEvent::Installed {
                attempt: at,
                complete: true
            }
        ),
        staged
    );
    assert_eq!(
        repair(
            staged,
            f.group,
            1,
            RepairEvent::Installed {
                attempt: at,
                complete: true
            }
        ),
        Repair::CatchUpVerified(at)
    );
    let v = VoteState {
        group: f.group,
        config: 1,
        term: 9,
        voted: Some([1; 16]),
        fenced: false,
    };
    let r = VoteRequest {
        group: f.group,
        config: 1,
        term: 9,
        candidate: [2; 16],
        log_eligible: true,
    };
    assert_eq!(vote(v, r, None), (v, VoteStatus::Refused));
    let r = VoteRequest { term: 10, ..r };
    assert_eq!(vote(v, r, None).1, VoteStatus::Fenced);
    assert_eq!(
        vote(
            v,
            r,
            Some(VoteProof {
                request: r,
                term_update: true,
                vote_barrier: true
            })
        )
        .0
        .voted,
        Some([2; 16])
    );
}
