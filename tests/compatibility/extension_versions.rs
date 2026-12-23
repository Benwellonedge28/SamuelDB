//! Private exact EXT0 unit attachment. Descriptor shape is not program identity.
use crate::*;

#[test]
fn same_scope_distinct_programs_and_incompatible_arity() {
    let descriptor = ExtBoolDescR1::effect_free(0, 1);
    assert_eq!(
        compare_descriptors(&descriptor, &descriptor),
        Ok(Compatibility::SameScope)
    );
    for expected in [false, true] {
        let mut budget = LocalBudget::new(1, 1);
        let mut memo = [MemoSlot::empty(); 1];
        let mut frames = [FrameSlot::empty(); 1];
        assert_eq!(
            evaluate_local(
                &descriptor,
                &[Node::Const(expected)],
                &[],
                &mut budget,
                &mut memo,
                &mut frames
            ),
            Ok(expected)
        );
        assert_eq!(budget.fuel_remaining(), 0);
    }
    assert_eq!(
        compare_descriptors(&descriptor, &ExtBoolDescR1::effect_free(1, 1)),
        Ok(Compatibility::Incompatible)
    );
    assert_eq!(
        compare_descriptors(
            &descriptor,
            &ExtBoolDescR1 {
                effects: DeclaredEffects::Other,
                ..descriptor
            }
        ),
        Err(LocalError::UnsupportedEffect)
    );
    assert_eq!(
        compare_descriptors(
            &descriptor,
            &ExtBoolDescR1 {
                version: VersionTuple {
                    cost: 2,
                    ..descriptor.version
                },
                ..descriptor
            }
        ),
        Err(LocalError::UnsupportedVersion)
    );
}
