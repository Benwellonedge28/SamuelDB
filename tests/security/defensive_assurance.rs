//! Private exact descriptor admission; no provider/registry security claim.
use crate::*;
#[test]
fn effect_and_lengths_are_checked_before_structure_or_evaluation() {
    let descriptor = ExtBoolDescR1::effect_free(0, 1);
    assert!(descriptor.check_lengths(0, 1).is_ok());
    let wrong = ExtBoolDescR1::effect_free(0, 4);
    assert!(matches!(
        wrong.check_lengths(0, 3),
        Err(LocalError::InvalidShape)
    ));
    let effect = ExtBoolDescR1 {
        effects: DeclaredEffects::Other,
        ..descriptor
    };
    assert!(matches!(
        effect.check_lengths(0, 1),
        Err(LocalError::UnsupportedEffect)
    ));
    let mut memo = [MemoSlot::empty(); 1];
    let mut frames = [FrameSlot::empty(); 1];
    let mut budget = LocalBudget::new(1, 1);
    assert_eq!(
        evaluate_local(
            &effect,
            &[Node::Const(false)],
            &[],
            &mut budget,
            &mut memo,
            &mut frames
        ),
        Err(LocalError::UnsupportedEffect)
    );
    assert_eq!(budget, LocalBudget::new(1, 1));
    let changed = ExtBoolDescR1 {
        version: VersionTuple {
            cost: 2,
            ..descriptor.version
        },
        ..descriptor
    };
    assert_eq!(
        evaluate_local(
            &changed,
            &[Node::Const(false)],
            &[],
            &mut budget,
            &mut memo,
            &mut frames
        ),
        Err(LocalError::UnsupportedVersion)
    );
}
