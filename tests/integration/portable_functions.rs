//! Private local function attachment; no actual PEX1 artifact invocation.
use crate::*;
#[test]
fn exact_arity_and_scalar_truth_table() {
    let descriptor = ExtBoolDescR1::effect_free(1, 1);
    let mut memo = [MemoSlot::empty(); 1];
    let mut frames = [FrameSlot::empty(); 1];
    for boolean in [false, true] {
        let mut budget = LocalBudget::new(1, 1);
        assert_eq!(
            evaluate_local(
                &descriptor,
                &[Node::Argument(0)],
                &[boolean],
                &mut budget,
                &mut memo,
                &mut frames
            ),
            Ok(boolean)
        );
    }
    let mut budget = LocalBudget::new(1, 1);
    assert_eq!(
        evaluate_local(
            &descriptor,
            &[Node::Argument(0)],
            &[],
            &mut budget,
            &mut memo,
            &mut frames
        ),
        Err(LocalError::InvalidShape)
    );
    assert_eq!(budget, LocalBudget::new(1, 1));
}
