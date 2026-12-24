//! Approved private adaptive-local1 unit child (not a standalone target).
use crate::{controllers::*, fixture, rollback, Eligibility, Ratio};
#[test]
fn al12_exact_nearest_rank_and_independent_parity() {
    fixture::run(1, |c, g| {
        let stratum = fixture::id(50);
        let plan = core::array::from_fn::<_, 20, _>(|i| Pair {
            id: fixture::id(u8::try_from(i + 10).unwrap()),
            stratum,
            ordinal: i as u64,
            semantic: b"result",
            effects: b"none",
        });
        let base = plan.map(|p| Outcome {
            scope: c.scope(),
            id: p.id,
            stratum,
            side: Side::Baseline,
            first: p.ordinal % 2 == 0,
            time: Some(100),
            success: true,
            semantic: b"result",
            effects: b"none",
        });
        let mut candidate = base.map(|p| Outcome {
            side: Side::Candidate,
            first: !p.first,
            ..p
        });
        candidate[18].time = Some(106);
        candidate[19].time = Some(106);
        let t = Threshold {
            scope: c.scope(),
            percentile: 95,
            ratio: Ratio::new(105, 100).unwrap(),
            absolute_when_zero: None,
        };
        let mut oracle = [100u64; 20];
        oracle[18] = 106;
        oracle[19] = 106;
        oracle.sort_unstable();
        assert_eq!(oracle[18], 106);
        assert_eq!(
            evaluate(c, &[stratum], &plan, &base, &candidate, t, g).unwrap(),
            Eligibility::Retain
        );
        candidate[19].time = None;
        assert_eq!(
            evaluate(c, &[stratum], &plan, &base, &candidate, t, g).unwrap(),
            Eligibility::Unknown
        );
        for p in &mut candidate {
            p.time = Some(100);
        }
        assert_eq!(
            evaluate(c, &[stratum], &plan, &base, &candidate, t, g).unwrap(),
            Eligibility::Eligible
        );
        candidate[0].semantic = b"different";
        assert_eq!(
            evaluate(c, &[stratum], &plan, &base, &candidate, t, g).unwrap(),
            Eligibility::Retain
        );
    });
}
#[test]
fn al13_original_resolution_and_inverse_only() {
    fixture::run_generation(1, 2, |c, g| {
        let id = fixture::id(8);
        let mut e = rollback::Evidence {
            scope: c.scope(),
            predecessor: Some(1),
            newer_effects: Some(true),
            unsafe_pins: Some(false),
            dependents_complete: true,
            inverse: Some(rollback::Inverse {
                scope: c.scope(),
                operation: id,
                from: 2,
                to: 1,
                approved: true,
            }),
        };
        assert_eq!(
            rollback::evaluate(
                c,
                rollback::Original::Unresolved {
                    scope: c.scope(),
                    operation: id
                },
                e,
                g
            )
            .unwrap(),
            rollback::Decision::ResolveOriginal(id)
        );
        let applied = rollback::Original::Applied {
            scope: c.scope(),
            operation: id,
            from: 1,
            to: 2,
            confirmed: true,
        };
        assert_eq!(
            rollback::evaluate(c, applied, e, g).unwrap(),
            rollback::Decision::NeedsOperator
        );
        e.newer_effects = Some(false);
        assert_eq!(
            rollback::evaluate(c, applied, e, g).unwrap(),
            rollback::Decision::EligibleIntent(id)
        );
        e.inverse = None;
        assert_eq!(
            rollback::evaluate(c, applied, e, g).unwrap(),
            rollback::Decision::NeedsOperator
        );
    });
}
