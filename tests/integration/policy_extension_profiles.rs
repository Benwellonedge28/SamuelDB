//! Private EXT0 Boolean fixture only; no actual policy authority or registry.
use crate::*;

#[test]
fn boolean_fact_is_not_a_policy_grant() {
    let descriptor = ExtBoolDescR1::effect_free(0, 1);
    let mut memo = [MemoSlot::empty(); 1];
    let mut frames = [FrameSlot::empty(); 1];
    for boolean in [false, true] {
        let mut budget = LocalBudget::new(1, 1);
        assert_eq!(
            evaluate_local(
                &descriptor,
                &[Node::Const(boolean)],
                &[],
                &mut budget,
                &mut memo,
                &mut frames
            ),
            Ok(boolean)
        );
        assert_eq!(budget.validation_remaining(), 0);
        assert_eq!(budget.fuel_remaining(), 0);
    }
    let mut budget = LocalBudget::new(1, 1);
    let bad = ExtBoolDescR1 {
        effects: DeclaredEffects::Other,
        ..descriptor
    };
    assert_eq!(
        evaluate_local(
            &bad,
            &[Node::Const(true)],
            &[],
            &mut budget,
            &mut memo,
            &mut frames
        ),
        Err(LocalError::UnsupportedEffect)
    );
    assert_eq!(budget, LocalBudget::new(1, 1));
}
