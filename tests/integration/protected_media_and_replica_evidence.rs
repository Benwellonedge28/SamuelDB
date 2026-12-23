//! Private exact backup cold-custody fixture, no encryption or actual restore.
use super::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn independent_cold_members_and_context() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 100);
    let ledger = ResourceLedger::new(q);
    let mut g = ledger.admit(Estimate::known(q)).unwrap();
    let c = AtomicBool::new(false);
    let context = ProtectedContext {
        source: [1; 16],
        cut: [2; 16],
        outcome: [3; 16],
        destination: [4; 16],
        epoch: 2,
        admitted: true,
        outcome_resolved: true,
    };
    let members = [
        MemberProof {
            member: [1; 16],
            wrapper: [5; 16],
        },
        MemberProof {
            member: [2; 16],
            wrapper: [6; 16],
        },
    ];
    let cold = |context, observed| ColdEvidence {
        context,
        observed,
        independent_authority: true,
        isolated_read_only: true,
        complete: true,
    };
    let v = compare_protected(context, &members, cold(context, &members), &mut g, &c).unwrap();
    assert_eq!(v.context(), context);
    assert_eq!(v.count(), 2);
    assert!(compare_protected(
        context,
        &members,
        cold(
            ProtectedContext {
                epoch: 3,
                ..context
            },
            &members
        ),
        &mut g,
        &c
    )
    .is_err());
    assert!(
        compare_protected(context, &members, cold(context, &members[..1]), &mut g, &c).is_err()
    );
    assert!(compare_protected(
        context,
        &members,
        ColdEvidence {
            independent_authority: false,
            ..cold(context, &members)
        },
        &mut g,
        &c
    )
    .is_err());
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
