//! Pure nonfinancial exact sorted-set union fixture.
use crate::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn exact_union_and_shape_controls() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 1000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let s = AtomicBool::new(false);
    let scope = Scope {
        tenant: [1; 16],
        device: [2; 16],
        incarnation: 1,
    };
    let original = Operation {
        scope,
        sequence: 8,
        key: [3; 16],
        request: [4; 32],
        historical_schema: [5; 32],
        base: 1,
        semantic: Semantic::NonfinancialGrowOnly,
    };
    let f = FieldShape {
        object: [1; 16],
        field: [2; 16],
        typ: [3; 32],
        key: [4; 32],
        default: [5; 32],
        constraint: [6; 32],
        comparator: [7; 32],
        policy: [8; 32],
        effect: [9; 32],
        live: true,
    };
    let p = UnionProof {
        original,
        historical: f,
        current: f,
        grow_only: true,
        add_only: true,
        base_proved: true,
        original_effect: f.effect,
        derived_effect: f.effect,
    };
    for (i, want) in [Some([1; 16]), Some([2; 16]), Some([3; 16]), None]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            union_nth(
                p,
                &[[1; 16], [3; 16]],
                &[[2; 16], [3; 16]],
                i as u64,
                &mut g,
                &s
            )
            .unwrap(),
            Union::Candidate {
                count: 3,
                nth: want
            }
        );
    }
    assert_eq!(
        union_nth(
            UnionProof {
                original: Operation {
                    semantic: Semantic::Financial,
                    ..original
                },
                ..p
            },
            &[],
            &[],
            0,
            &mut g,
            &s
        )
        .unwrap(),
        Union::Denied
    );
    assert_eq!(
        compare_schema(
            f,
            FieldShape {
                default: [0; 32],
                ..f
            },
            &mut g,
            &s
        )
        .unwrap(),
        Compatibility::ReviewRequired
    );
    assert_eq!(
        union_nth(
            p,
            &[[1; 16], [2; 16], [3; 16]],
            &[[2; 16], [3; 16]],
            1,
            &mut g,
            &s
        )
        .unwrap(),
        Union::Candidate {
            count: 3,
            nth: Some([2; 16])
        }
    );
    g.release_checked().unwrap();
}
