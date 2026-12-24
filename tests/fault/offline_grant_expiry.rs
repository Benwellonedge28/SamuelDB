//! Exact OFF1-EXPIRY0 scalar fixtures; actual durable grant authority is excluded.
#![forbid(unsafe_code)]
use samueldb_sync::*;
fn u(operations: u64, bytes: u64, work: u64) -> Usage {
    Usage {
        operations,
        bytes,
        work,
    }
}
fn fixture() -> (Descriptor, SpendState, Observation, Operation) {
    let scope = Scope {
        tenant: [1; 16],
        device: [2; 16],
        grant: [3; 16],
        incarnation: 4,
        epoch: 5,
        class: 6,
    };
    (
        Descriptor {
            scope,
            validity: (100, 120),
            anchor: (104, 105),
            continuity: [7; 32],
            limits: u(2, 10, 20),
        },
        SpendState {
            scope,
            usage: u(0, 0, 0),
            prior: Prior::Absent,
        },
        Observation {
            current_scope: scope,
            current_authorization: true,
            current_disclosure: true,
            issuer_qualified_fixture: true,
            continuity: [7; 32],
            continuity_current: true,
            spend_current: true,
            anchor_current: true,
            elapsed: (8, 14),
        },
        Operation {
            scope,
            key: [8; 16],
            digest: [9; 32],
        },
    )
}
#[test]
fn strict_interval_all_or_none_and_existing_after_expiry() {
    let (d, s, o, k) = fixture();
    let Evaluation::Candidate(c) = evaluate(d, s, o, k, 4, 7) else {
        panic!("candidate")
    };
    assert_eq!(c.interval(), (112, 119));
    assert_eq!(c.after(), u(1, 4, 7));
    let m = Completion {
        operation: k,
        before: s.usage,
        after: c.after(),
        complete_atomic_fixture: true,
    };
    let CompleteResult::Known(known) = complete(s, c, m) else {
        panic!("known")
    };
    assert_eq!(known.usage, u(1, 4, 7));
    assert_eq!(known.prior, Prior::Known(k, u(1, 4, 7)));
    assert_eq!(complete(known, c, m), CompleteResult::Existing(known));
    let expired = Observation {
        elapsed: (8, 15),
        ..o
    };
    assert_eq!(evaluate(d, s, expired, k, 4, 7), Evaluation::Refused);
    assert_eq!(evaluate(d, known, expired, k, 4, 7), Evaluation::Existing);
    assert_eq!(
        evaluate(
            d,
            known,
            expired,
            Operation {
                digest: [3; 32],
                ..k
            },
            4,
            7
        ),
        Evaluation::Conflict
    );
    assert_eq!(
        evaluate(
            d,
            known,
            Observation {
                current_disclosure: false,
                ..expired
            },
            k,
            4,
            7
        ),
        Evaluation::Refused
    );
}
#[test]
fn unknown_and_limits_never_create_second_spend() {
    let (d, s, o, k) = fixture();
    let Evaluation::Candidate(c) = evaluate(d, s, o, k, 4, 7) else {
        panic!()
    };
    let m = Completion {
        operation: k,
        before: s.usage,
        after: c.after(),
        complete_atomic_fixture: false,
    };
    let CompleteResult::Unknown(unknown) = complete(s, c, m) else {
        panic!()
    };
    assert_eq!(unknown.usage, s.usage);
    let CompleteResult::Known(resolved) = complete(
        unknown,
        c,
        Completion {
            complete_atomic_fixture: true,
            ..m
        },
    ) else {
        panic!("original exact resolution")
    };
    assert_eq!(resolved.usage, u(1, 4, 7));
    assert_eq!(
        complete(
            resolved,
            c,
            Completion {
                complete_atomic_fixture: true,
                ..m
            }
        ),
        CompleteResult::Existing(resolved)
    );
    assert_eq!(
        evaluate(d, unknown, o, Operation { key: [10; 16], ..k }, 1, 1),
        Evaluation::HoldOriginal
    );
    assert_eq!(evaluate(d, unknown, o, k, 1, 1), Evaluation::HoldOriginal);
    let spent = SpendState {
        usage: u(1, 9, 19),
        ..s
    };
    assert_eq!(evaluate(d, spent, o, k, 2, 1), Evaluation::Refused);
    assert_eq!(spent.usage, u(1, 9, 19));
    let max = Descriptor {
        limits: u(u64::MAX, u64::MAX, u64::MAX),
        ..d
    };
    let saturated = SpendState {
        usage: u(u64::MAX, 0, 0),
        ..s
    };
    assert_eq!(evaluate(max, saturated, o, k, 1, 1), Evaluation::Refused);
    assert_eq!(
        evaluate(
            Descriptor {
                anchor: (u64::MAX, u64::MAX),
                ..d
            },
            s,
            o,
            k,
            1,
            1
        ),
        Evaluation::Refused
    );
}
#[test]
fn continuity_and_scope_precede_new_candidate() {
    let (d, s, o, k) = fixture();
    for obs in [
        Observation {
            continuity: [99; 32],
            ..o
        },
        Observation {
            continuity_current: false,
            ..o
        },
        Observation {
            spend_current: false,
            ..o
        },
        Observation {
            anchor_current: false,
            ..o
        },
        Observation {
            issuer_qualified_fixture: false,
            ..o
        },
        Observation {
            current_scope: Scope {
                incarnation: 2,
                ..o.current_scope
            },
            ..o
        },
    ] {
        assert_eq!(evaluate(d, s, obs, k, 4, 7), Evaluation::Refused);
    }
    let Evaluation::Candidate(c) = evaluate(d, s, o, k, 4, 7) else {
        panic!()
    };
    assert_eq!(
        complete(
            s,
            c,
            Completion {
                operation: k,
                before: s.usage,
                after: u(1, 5, 7),
                complete_atomic_fixture: true
            }
        ),
        CompleteResult::Refused
    );
}
