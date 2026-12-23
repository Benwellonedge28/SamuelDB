//! Private REC-SLO-F1 synthetic fixture; no actual hardware or clock.
use crate::*;
use core::sync::atomic::AtomicBool;
fn scope(seed: u8) -> FixtureScope {
    FixtureScope::checked([seed; 16], [2; 16], [3; 16], [4; 16], 1).unwrap()
}
fn config(s: FixtureScope) -> Settings {
    Settings {
        scope: s,
        edition: 1,
        fault: 100,
        horizon: 117,
        stability: 5,
        rpo_threshold: 6,
        rto_threshold: 12,
    }
}
fn empty_ack() -> AckEvidence<'static> {
    AckEvidence {
        scope: scope(1),
        edition: 1,
        ledger_complete: true,
        inventory_sealed_complete: true,
        clock_continuity: true,
        expected: &[],
        acknowledgments: &[],
        restored: &[],
    }
}
fn unknown_service() -> ServiceEvidence<'static> {
    ServiceEvidence {
        scope: scope(1),
        edition: 1,
        clock_continuity: false,
        expected: &[],
        observed: &[],
    }
}
fn report(s: Settings, a: AckEvidence<'_>, v: ServiceEvidence<'_>) -> Report {
    recovery_report(s.scope, 1, s, a, v, 10_000, true, &AtomicBool::new(false)).unwrap()
}
#[test]
fn exact_rpo_interior_hole_and_duplicates() {
    let s = scope(1);
    let settings = Settings {
        fault: 110,
        horizon: 130,
        ..config(s)
    };
    let expected = [
        ExpectedAck {
            scope: s,
            edition: 1,
            id: 1,
        },
        ExpectedAck {
            scope: s,
            edition: 1,
            id: 2,
        },
        ExpectedAck {
            scope: s,
            edition: 1,
            id: 3,
        },
    ];
    let mut ack = [
        Ack {
            scope: s,
            edition: 1,
            id: 1,
            timestamp: 101,
        },
        Ack {
            scope: s,
            edition: 1,
            id: 2,
            timestamp: 104,
        },
        Ack {
            scope: s,
            edition: 1,
            id: 3,
            timestamp: 108,
        },
        Ack {
            scope: s,
            edition: 1,
            id: 3,
            timestamp: 108,
        },
    ];
    let mut restored = [
        Member {
            scope: s,
            edition: 1,
            id: 1,
            status: Restored::Present,
        },
        Member {
            scope: s,
            edition: 1,
            id: 2,
            status: Restored::ProvedAbsent,
        },
        Member {
            scope: s,
            edition: 1,
            id: 3,
            status: Restored::Present,
        },
    ];
    fn evidence<'a>(
        expected: &'a [ExpectedAck],
        ack: &'a [Ack],
        restored: &'a [Member],
    ) -> AckEvidence<'a> {
        AckEvidence {
            expected,
            acknowledgments: ack,
            restored,
            ..empty_ack()
        }
    }
    assert_eq!(
        report(
            settings,
            evidence(&expected, &ack, &restored),
            unknown_service()
        )
        .rpo,
        Rpo::Measured {
            count: 1,
            elapsed: 6,
            threshold: Threshold::Within
        }
    );
    assert_eq!(
        report(
            Settings {
                rpo_threshold: 5,
                ..settings
            },
            evidence(&expected, &ack, &restored),
            unknown_service()
        )
        .rpo,
        Rpo::Measured {
            count: 1,
            elapsed: 6,
            threshold: Threshold::Breach
        }
    );
    restored[1].status = Restored::Present;
    assert_eq!(
        report(
            settings,
            evidence(&expected, &ack, &restored),
            unknown_service()
        )
        .rpo,
        Rpo::Measured {
            count: 0,
            elapsed: 0,
            threshold: Threshold::Within
        }
    );
    restored[1].status = Restored::Unknown;
    assert_eq!(
        report(
            settings,
            evidence(&expected, &ack, &restored),
            unknown_service()
        )
        .rpo,
        Rpo::Unmeasurable
    );
    restored[1].status = Restored::Present;
    ack[3].timestamp = 109;
    assert_eq!(
        report(
            settings,
            evidence(&expected, &ack, &restored),
            unknown_service()
        )
        .rpo,
        Rpo::Unmeasurable
    );
    ack[3].timestamp = 108;
    assert_eq!(
        report(
            settings,
            AckEvidence {
                ledger_complete: false,
                ..evidence(&expected, &ack, &restored)
            },
            unknown_service()
        )
        .rpo,
        Rpo::Unmeasurable
    );
}
#[test]
fn exact_first_stable_rto_and_unknown() {
    let s = scope(1);
    let settings = config(s);
    let expected = [
        ExpectedInterval {
            scope: s,
            edition: 1,
            id: 1,
            start: 100,
            end: 112,
        },
        ExpectedInterval {
            scope: s,
            edition: 1,
            id: 2,
            start: 112,
            end: 115,
        },
        ExpectedInterval {
            scope: s,
            edition: 1,
            id: 3,
            start: 115,
            end: 117,
        },
    ];
    let healthy = IntervalFact::Healthy {
        authorized_read: true,
        authorized_write: true,
        same_guarantees: true,
    };
    let mut obs = [
        Interval {
            scope: s,
            edition: 1,
            id: 1,
            start: 100,
            end: 112,
            fact: IntervalFact::Failed,
        },
        Interval {
            scope: s,
            edition: 1,
            id: 2,
            start: 112,
            end: 115,
            fact: healthy,
        },
        Interval {
            scope: s,
            edition: 1,
            id: 3,
            start: 115,
            end: 117,
            fact: healthy,
        },
    ];
    fn v<'a>(expected: &'a [ExpectedInterval], observed: &'a [Interval]) -> ServiceEvidence<'a> {
        ServiceEvidence {
            scope: scope(1),
            edition: 1,
            expected,
            observed,
            clock_continuity: true,
        }
    }
    assert_eq!(
        report(settings, empty_ack(), v(&expected, &obs)).rto,
        Rto::Measured {
            elapsed: 12,
            threshold: Threshold::Within
        }
    );
    assert_eq!(
        report(
            Settings {
                rto_threshold: 11,
                ..settings
            },
            empty_ack(),
            v(&expected, &obs)
        )
        .rto,
        Rto::Measured {
            elapsed: 12,
            threshold: Threshold::Breach
        }
    );
    obs[1].fact = IntervalFact::Healthy {
        authorized_read: true,
        authorized_write: false,
        same_guarantees: true,
    };
    assert_eq!(
        report(settings, empty_ack(), v(&expected, &obs)).rto,
        Rto::Unmeasurable {
            threshold: Threshold::Unknown
        }
    );
    obs[1].fact = healthy;
    obs[0].fact = IntervalFact::Unknown;
    assert_eq!(
        report(settings, empty_ack(), v(&expected, &obs)).rto,
        Rto::Unmeasurable {
            threshold: Threshold::Unknown
        }
    );
    for o in &mut obs {
        o.fact = IntervalFact::Failed;
    }
    assert_eq!(
        report(settings, empty_ack(), v(&expected, &obs)).rto,
        Rto::Unmeasurable {
            threshold: Threshold::Breach
        }
    );
    obs[0].scope = scope(9);
    let r = report(settings, empty_ack(), v(&expected, &obs));
    assert_eq!(
        r.rto,
        Rto::Unmeasurable {
            threshold: Threshold::Unknown
        }
    );
    assert_eq!(
        r.rpo,
        Rpo::Measured {
            count: 0,
            elapsed: 0,
            threshold: Threshold::Within
        }
    );
}
#[test]
fn scope_budget_stop_and_overflow() {
    let s = scope(1);
    let settings = config(s);
    let stopped = AtomicBool::new(true);
    let running = AtomicBool::new(false);
    assert_eq!(
        recovery_report(
            s,
            1,
            settings,
            empty_ack(),
            unknown_service(),
            100,
            true,
            &stopped
        ),
        Err(Refusal::Stopped)
    );
    assert_eq!(
        recovery_report(
            scope(9),
            1,
            settings,
            empty_ack(),
            unknown_service(),
            100,
            true,
            &running
        ),
        Err(Refusal::WrongScope)
    );
    assert_eq!(
        recovery_report(
            s,
            1,
            settings,
            empty_ack(),
            unknown_service(),
            0,
            true,
            &running
        ),
        Err(Refusal::WorkExhausted)
    );
    assert_eq!(
        recovery_report(
            s,
            1,
            settings,
            empty_ack(),
            unknown_service(),
            100,
            false,
            &running
        ),
        Err(Refusal::WorkExhausted)
    );
    assert_eq!(9007199254740993u64.checked_add(1), Some(9007199254740994));
    let near = Settings {
        fault: u64::MAX - 2,
        horizon: u64::MAX,
        rto_threshold: 2,
        stability: 2,
        ..settings
    };
    let exp = [ExpectedInterval {
        scope: s,
        edition: 1,
        id: 1,
        start: near.fault,
        end: near.horizon,
    }];
    let obs = [Interval {
        scope: s,
        edition: 1,
        id: 1,
        start: near.fault,
        end: near.horizon,
        fact: IntervalFact::Failed,
    }];
    assert_eq!(
        report(
            near,
            empty_ack(),
            ServiceEvidence {
                scope: scope(1),
                edition: 1,
                clock_continuity: true,
                expected: &exp,
                observed: &obs
            }
        )
        .rto,
        Rto::Unmeasurable {
            threshold: Threshold::Unknown
        }
    );
}

#[test]
fn independent_wrong_edition_and_missing_roster() {
    let s = scope(1);
    let settings = config(s);
    let empty = empty_ack();
    let wrong = AckEvidence {
        edition: 2,
        ..empty
    };
    assert_eq!(
        report(settings, wrong, unknown_service()).rpo,
        Rpo::Unmeasurable
    );
    let expected = [ExpectedAck {
        scope: s,
        edition: 1,
        id: 1,
    }];
    let a = [Ack {
        scope: s,
        edition: 2,
        id: 1,
        timestamp: 100,
    }];
    let m = [Member {
        scope: s,
        edition: 1,
        id: 1,
        status: Restored::Present,
    }];
    assert_eq!(
        report(
            settings,
            AckEvidence {
                expected: &expected,
                acknowledgments: &a,
                restored: &m,
                ..empty
            },
            unknown_service()
        )
        .rpo,
        Rpo::Unmeasurable
    );
    let a = [Ack {
        scope: s,
        edition: 1,
        id: 1,
        timestamp: 100,
    }];
    assert_eq!(
        report(
            settings,
            AckEvidence {
                expected: &expected,
                acknowledgments: &a,
                restored: &[],
                ..empty
            },
            unknown_service()
        )
        .rpo,
        Rpo::Unmeasurable
    );
    let interval = [ExpectedInterval {
        scope: s,
        edition: 1,
        id: 1,
        start: 100,
        end: 117,
    }];
    let observed = [Interval {
        scope: s,
        edition: 2,
        id: 1,
        start: 100,
        end: 117,
        fact: IntervalFact::Failed,
    }];
    assert_eq!(
        report(
            settings,
            empty,
            ServiceEvidence {
                scope: s,
                edition: 1,
                clock_continuity: true,
                expected: &interval,
                observed: &observed
            }
        )
        .rto,
        Rto::Unmeasurable {
            threshold: Threshold::Unknown
        }
    );
}
