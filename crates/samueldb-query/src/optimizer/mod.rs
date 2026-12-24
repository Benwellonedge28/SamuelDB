//! Compile-only exact OPT1 fixture helpers. No executor or provider activation.
mod cost;
mod plan_selection;
mod rules;
mod statistics;
use core::sync::atomic::{AtomicBool, Ordering};
pub use cost::{compare_cost, Cost};
pub use plan_selection::{choose, Alternative, Choice, ChoiceReason, PlanBasis};
pub use rules::{remove_true_conjunct, Conjunct, PredicateBasis, Rewrite, Truth};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;
pub use statistics::{observe_count, Cohort, Observation};
pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
pub(crate) fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
pub(crate) fn step(g: &mut RequestGrant<'_>, stop: &AtomicBool) -> Result<()> {
    if stop.load(Ordering::Acquire) {
        return Err(denied());
    }
    g.consume_work(1)
}
pub(crate) fn count(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| G1vError::checked_bound_overflow(OperationPhase::Admission))
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_numeric::{BigInt, Sign};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn exact_optimizer_selection_rule_and_explain() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::InputBytes, 100000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let cohort = Cohort {
            fixture: [1; 16],
            descriptor_epoch: 1,
            scope: [2; 16],
            units: [3; 16],
        };
        assert_eq!(
            observe_count(
                cohort,
                cohort,
                &[[1; 16], [2; 16], [3; 16]],
                true,
                true,
                &mut g,
                &s
            )
            .unwrap()
            .observed_count,
            3
        );
        assert!(
            observe_count(cohort, cohort, &[[1; 16], [1; 16]], true, true, &mut g, &s).is_err()
        );
        let a = BigInt::from_limbs(Sign::Positive, &[100], &mut g).unwrap();
        let b = BigInt::from_limbs(Sign::Positive, &[20], &mut g).unwrap();
        let c = BigInt::from_limbs(Sign::Positive, &[30], &mut g).unwrap();
        let basis = PlanBasis {
            fixture: cohort.fixture,
            scope: cohort.scope,
            profile: [4; 16],
            type_role: [1; 32],
            order: [2; 32],
            multiplicity: [3; 32],
            policy_use: [4; 32],
            coverage: [5; 32],
        };
        let cost = |v| Cost {
            model: [4; 16],
            version: 1,
            cohort,
            work: Some(v),
        };
        let alt = |id, exact, v| Alternative {
            id: [id; 16],
            basis,
            exact,
            permission: true,
            coverage_complete: true,
            fixture_qualified: true,
            cost: cost(v),
        };
        let mut candidates = [
            alt(1, true, &a),
            alt(2, false, &b),
            alt(3, true, &c),
            alt(4, true, &c),
        ];
        let choice = choose(basis, [1; 16], cost(&a), &candidates, &mut g, &s).unwrap();
        assert_eq!(choice.id, [3; 16]);
        let nodes = [
            crate::explain::Node {
                parent: None,
                operator: crate::explain::Operator::Projection,
                safe_operator: true,
                safe_cost_label: false,
                cost_label: Some(crate::explain::CostLabel::Observation),
            },
            crate::explain::Node {
                parent: Some(0),
                operator: crate::explain::Operator::ReferenceScan,
                safe_operator: true,
                safe_cost_label: true,
                cost_label: Some(crate::explain::CostLabel::Estimate),
            },
        ];
        let explanation =
            crate::explain::explain(basis, basis, choice, [3; 16], &nodes, true, &mut g, &s)
                .unwrap();
        assert_eq!(explanation.lines()[0].cost_label, None);
        assert_eq!(
            explanation.lines()[1].cost_label,
            Some(crate::explain::CostLabel::Estimate)
        );
        explanation.release_checked().unwrap();
        candidates[2].cost.cohort.descriptor_epoch = 2;
        assert_eq!(
            choose(basis, [1; 16], cost(&a), &candidates, &mut g, &s)
                .unwrap()
                .reason,
            ChoiceReason::ReferenceFallback
        );
        let p = PredicateBasis {
            scope: basis.scope,
            authorization: [1; 32],
            fields_complete: true,
            effects_known: true,
            left_first: true,
            bound_exact: true,
        };
        for t in [Truth::True, Truth::False, Truth::Unknown, Truth::TypedError] {
            let r = remove_true_conjunct(p, Conjunct::DirectLiteralTrue, t, &mut g, &s).unwrap();
            assert!(r.removed);
            assert_eq!(r.before, r.after);
        }
        assert!(
            !remove_true_conjunct(
                PredicateBasis {
                    fields_complete: false,
                    ..p
                },
                Conjunct::DirectLiteralTrue,
                Truth::True,
                &mut g,
                &s
            )
            .unwrap()
            .removed
        );
        a.release_checked().unwrap();
        b.release_checked().unwrap();
        c.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
