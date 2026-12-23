//! Private MIG-PLAN-V1 branch merge verification attachment, never a Cargo target.
use super::*;
use core::sync::atomic::AtomicBool;
#[test]
fn independent_literal_three_way_decisions() {
    let context = BranchContext {
        scope: 1,
        ancestry: 2,
        schema: 3,
        complete: true,
        authorized: true,
    };
    let ids = [1, 2, 3, 4, 5];
    let mk = |states: [RowState; 5]| {
        core::array::from_fn::<_, 5, _>(|i| MergeRow {
            id: ids[i],
            state: states[i],
        })
    };
    use RowState::{Deleted as D, Present as P};
    let base = mk([P(Some(1)), P(Some(1)), P(Some(1)), P(Some(1)), P(None)]);
    let branch = mk([P(Some(2)), P(Some(1)), D, P(Some(2)), P(Some(0))]);
    let parent = mk([P(Some(1)), P(Some(3)), D, P(Some(3)), P(None)]);
    let mut out = [MergeOutput {
        id: 0,
        decision: MergeDecision::Conflict,
    }; 5];
    let c = AtomicBool::new(false);
    let mut w = Work::new(100, &c);
    let candidate = merge_rows(
        BranchInput {
            observed: context,
            affected: &ids,
            base: &base,
            branch: &branch,
            parent: &parent,
        },
        context,
        &mut out,
        &mut w,
    )
    .unwrap();
    assert_eq!(
        candidate
            .iter()
            .map(|x| x.decision)
            .collect::<std::vec::Vec<_>>(),
        [
            MergeDecision::Proposed(P(Some(2))),
            MergeDecision::Proposed(P(Some(3))),
            MergeDecision::Proposed(D),
            MergeDecision::Conflict,
            MergeDecision::Proposed(P(Some(0)))
        ]
    );
    assert!(merge_rows(
        BranchInput {
            observed: context,
            affected: &ids,
            base: &base,
            branch: &branch,
            parent: &parent[..4]
        },
        context,
        &mut out,
        &mut w
    )
    .is_err());
}
