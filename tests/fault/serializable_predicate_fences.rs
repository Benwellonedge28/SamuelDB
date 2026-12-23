//! Independent directed finite oracle; no actual writer or retry authority.
#![forbid(unsafe_code)]
use samueldb_error::ErrorCode;
use samueldb_mvcc::{
    evaluate_predicate_fences, ChangedRow, JournalCommit, PredicateCandidate, PredicateScope,
    ReadFootprint, SealedFootprints,
};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
const SCOPE: PredicateScope = PredicateScope {
    tenant: [1; 16],
    object: [2; 16],
    schema_generation: 3,
    comparator_generation: 4,
};
fn run(
    read: &SealedFootprints<'_>,
    head: u64,
    journal: &[JournalCommit<'_>],
    units: u64,
) -> Result<PredicateCandidate, ErrorCode> {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, units);
    let ledger = ResourceLedger::new(q);
    let mut grant = ledger.admit(Estimate::known(q)).unwrap();
    let outcome = evaluate_predicate_fences(read, head, journal, &mut grant).map_err(|e| e.code());
    grant.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    outcome
}
fn read(f: &[ReadFootprint]) -> SealedFootprints<'_> {
    SealedFootprints {
        scope: SCOPE,
        snapshot: 10,
        complete: true,
        metadata_dependency: false,
        footprints: f,
    }
}
fn commit(frontier: u64, rows: &[ChangedRow]) -> JournalCommit<'_> {
    JournalCommit {
        scope: SCOPE,
        frontier,
        complete: true,
        complete_no_row_effect: rows.is_empty(),
        metadata_changed: false,
        changed: rows,
    }
}
const YES: Result<PredicateCandidate, ErrorCode> = Ok(PredicateCandidate::EligibleCandidate);
const HIT: Result<PredicateCandidate, ErrorCode> = Ok(PredicateCandidate::Conflict);
#[test]
fn pfv01_ranges_and_absent_points_are_complete_domains() {
    let r = read(&[ReadFootprint::Range {
        lower: 20,
        upper: 30,
    }]);
    for (key, expected) in [(25, HIT), (30, YES), (19, YES), (20, HIT), (29, HIT)] {
        assert_eq!(
            run(
                &r,
                11,
                &[commit(
                    11,
                    &[ChangedRow {
                        old: None,
                        new: Some(key)
                    }]
                )],
                100
            ),
            expected
        );
    }
    let p = read(&[ReadFootprint::Point(15)]);
    assert_eq!(
        run(
            &p,
            11,
            &[commit(
                11,
                &[ChangedRow {
                    old: None,
                    new: Some(15)
                }]
            )],
            100
        ),
        HIT
    );
    let empty = read(&[ReadFootprint::Range {
        lower: 20,
        upper: 20,
    }]);
    assert_eq!(
        run(
            &empty,
            11,
            &[commit(
                11,
                &[ChangedRow {
                    old: None,
                    new: Some(20)
                }]
            )],
            100
        ),
        YES
    );
    let reversed = read(&[ReadFootprint::Range {
        lower: 30,
        upper: 20,
    }]);
    assert_eq!(run(&reversed, 10, &[], 100), Err(ErrorCode::InvalidValue));
}
#[test]
fn pfv02_old_or_new_and_metadata_including_equal_keys() {
    let r = read(&[ReadFootprint::Range {
        lower: 20,
        upper: 30,
    }]);
    for (old, new, expected) in [(19, 21, HIT), (29, 30, HIT), (25, 25, HIT), (19, 30, YES)] {
        assert_eq!(
            run(
                &r,
                11,
                &[commit(
                    11,
                    &[ChangedRow {
                        old: Some(old),
                        new: Some(new)
                    }]
                )],
                100
            ),
            expected
        );
    }
    let mut meta = commit(11, &[]);
    meta.metadata_changed = true;
    assert_eq!(run(&r, 11, &[meta], 100), HIT);
    let whole = read(&[ReadFootprint::WholeObject]);
    assert_eq!(
        run(
            &whole,
            11,
            &[commit(
                11,
                &[ChangedRow {
                    old: Some(i64::MIN),
                    new: None
                }]
            )],
            100
        ),
        HIT
    );
}
#[test]
fn pfv03_aba_and_complete_inventory_before_any_conclusion() {
    let r = read(&[ReadFootprint::Range {
        lower: 20,
        upper: 30,
    }]);
    let a = [ChangedRow {
        old: None,
        new: Some(25),
    }];
    let b = [ChangedRow {
        old: Some(25),
        new: None,
    }];
    let a = commit(11, &a);
    let b = commit(12, &b);
    assert_eq!(run(&r, 12, &[a, b], 100), HIT);
    for sequence in [&[b][..], &[a, a][..], &[a][..], &[commit(10, &[])][..]] {
        assert_eq!(run(&r, 12, sequence, 100), Err(ErrorCode::Unavailable));
    }
    let mut wrong = b;
    wrong.scope.comparator_generation += 1;
    assert_eq!(run(&r, 12, &[a, wrong], 100), Err(ErrorCode::Unavailable));
    let mut unsealed = r;
    unsealed.complete = false;
    assert_eq!(run(&unsealed, 10, &[], 100), Err(ErrorCode::Unavailable));
    let mut incomplete = b;
    incomplete.complete = false;
    assert_eq!(
        run(&r, 12, &[a, incomplete], 100),
        Err(ErrorCode::Unavailable)
    );
    assert_eq!(run(&r, 10, &[], 100), YES);
    let mut max = r;
    max.snapshot = u64::MAX - 1;
    assert_eq!(run(&max, u64::MAX, &[commit(u64::MAX, &[])], 100), YES);
    let mut missing_no_effect = commit(11, &[]);
    missing_no_effect.complete_no_row_effect = false;
    assert_eq!(
        run(&r, 11, &[missing_no_effect], 100),
        Err(ErrorCode::Unavailable)
    );
    let impossible = [ChangedRow {
        old: None,
        new: None,
    }];
    assert_eq!(
        run(&r, 11, &[commit(11, &impossible)], 100),
        Err(ErrorCode::Unavailable)
    );
}
#[test]
fn pfv04_two_ordered_fixture_validations_never_claim_a_commit() {
    let a = read(&[ReadFootprint::Point(2)]);
    let b = read(&[ReadFootprint::Point(1)]);
    assert_eq!(run(&a, 10, &[], 100), YES);
    assert_eq!(
        run(
            &b,
            11,
            &[commit(
                11,
                &[ChangedRow {
                    old: Some(1),
                    new: Some(1)
                }]
            )],
            100
        ),
        HIT
    );
    assert_eq!(run(&b, 10, &[], 100), YES);
    assert_eq!(
        run(
            &a,
            11,
            &[commit(
                11,
                &[ChangedRow {
                    old: Some(2),
                    new: Some(2)
                }]
            )],
            100
        ),
        HIT
    );
}
#[test]
fn pfv05_exhausted_after_first_hit_refuses_even_if_no_later_hit() {
    let r = read(&[ReadFootprint::Point(25)]);
    let row = [ChangedRow {
        old: None,
        new: Some(25),
    }];
    let entries = [commit(11, &row), commit(12, &[])];
    assert_eq!(run(&r, 12, &entries, 9), Err(ErrorCode::ResourceExhausted));
    assert_eq!(run(&r, 12, &entries, 100), HIT);
    assert_eq!(run(&r, 12, &entries, 0), Err(ErrorCode::ResourceExhausted));
}

#[test]
fn independently_enumerated_small_signed_domain_matches_every_intersection() {
    // Independent oracle uses the literal finite set of permitted keys.
    let universe = [-2i64, -1, 0, 1, 2];
    let endpoint = [None, Some(-2), Some(-1), Some(0), Some(1), Some(2)];
    let mut observed = 0;
    for (i, &lo) in universe.iter().enumerate() {
        for (j, &hi) in universe.iter().enumerate().skip(i) {
            let allowed = &universe[i..j];
            let footprint = [ReadFootprint::Range {
                lower: lo,
                upper: hi,
            }];
            let r = read(&footprint);
            for old in endpoint {
                for new in endpoint {
                    if old.is_none() && new.is_none() {
                        continue;
                    }
                    let expected = if old.is_some_and(|k| allowed.contains(&k))
                        || new.is_some_and(|k| allowed.contains(&k))
                    {
                        HIT
                    } else {
                        YES
                    };
                    assert_eq!(
                        run(&r, 11, &[commit(11, &[ChangedRow { old, new }])], 100),
                        expected
                    );
                    observed += 1;
                }
            }
        }
    }
    assert_eq!(observed, 525);
}
