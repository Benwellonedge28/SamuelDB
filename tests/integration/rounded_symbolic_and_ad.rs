//! Exact private DAG-AD-LOCAL1 selected fixture child.
use super::*;
use crate::{symbolic::canonicalize, Sign};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
fn frac<'a>(n: i64, d: i64, g: &mut RequestGrant<'a>) -> Rat<'a> {
    let n = BigInt::from_i64(n, g).unwrap();
    let d = BigInt::from_i64(d, g).unwrap();
    let v = Rat::new(&n, &d, g).unwrap();
    n.release_checked().unwrap();
    d.release_checked().unwrap();
    v
}
fn check(v: &Rat<'_>, n: i64, d: u32) {
    assert_eq!(
        v.numerator().sign(),
        if n < 0 {
            Sign::Negative
        } else if n == 0 {
            Sign::Zero
        } else {
            Sign::Positive
        }
    );
    if n != 0 {
        assert_eq!(v.numerator().limbs(), &[n.unsigned_abs() as u32])
    }
    assert_eq!(v.denominator().limbs(), &[d]);
}
fn graph<'s, 'a>(nodes: &'s [Node<'s, 'a>]) -> Graph<'s, 'a> {
    Graph {
        source: [9; 16],
        edition: 1,
        nodes,
        root: nodes.len() - 1,
    }
}
fn ck() -> Result<()> {
    Ok(())
}
#[test]
fn dag01_canonical_identity_and_ad01_exact_original_edges() {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 1000000)
        .with(Dimension::RetainedBytes, 1000000)
        .with(Dimension::WorkUnits, 10000000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let x = frac(1, 3, &mut g);
    let y = frac(2, 1, &mut g);
    let one = frac(1, 1, &mut g);
    let zero = frac(0, 1, &mut g);
    let xid = [1; 16];
    let yid = [2; 16];
    let env = [Binding {
        source: [9; 16],
        edition: 1,
        id: xid,
        value: &x,
    }];
    let env2 = [
        Binding {
            source: [9; 16],
            edition: 1,
            id: xid,
            value: &x,
        },
        Binding {
            source: [9; 16],
            edition: 1,
            id: yid,
            value: &y,
        },
    ];
    let mul = [Node::Symbol(xid), Node::Operator(Op::Multiply, &[0, 0])];
    let gr = graph(&mul);
    let result = evaluate(&gr, &env, xid, &mut g, &mut ck).unwrap();
    check(&result.pair.value, 1, 9);
    check(&result.pair.tangent, 2, 3);
    assert_eq!(result.source, [9; 16]);
    assert_eq!(result.edition, 1);
    assert_eq!(result.variable, xid);
    assert!(std::ptr::eq(result.graph, &gr));
    result.release_checked().unwrap();
    let a = [
        Node::Symbol(xid),
        Node::Symbol(yid),
        Node::Operator(Op::Add, &[0, 1]),
    ];
    let b = [
        Node::Symbol(yid),
        Node::Symbol(xid),
        Node::Operator(Op::Add, &[0, 1]),
    ];
    let ca = canonicalize(&graph(&a), &env2, &mut g, &mut ck).unwrap();
    let cb = canonicalize(&graph(&b), &env2, &mut g, &mut ck).unwrap();
    let mut expected = vec![2, 2, 17, 1];
    expected.extend([1; 16]);
    expected.extend([17, 1]);
    expected.extend([2; 16]);
    assert_eq!(ca.root_key(), &expected);
    assert_eq!(ca.root_key(), cb.root_key());
    let again = ca
        .recanonicalize([9; 16], 1, &env2, &mut g, &mut ck)
        .unwrap();
    assert_eq!(ca.root_key(), again.root_key());
    again.release_checked().unwrap();
    ca.release_checked().unwrap();
    cb.release_checked().unwrap();
    let repeat = [Node::Symbol(xid), Node::Operator(Op::Add, &[0, 0])];
    let c = canonicalize(&graph(&repeat), &env, &mut g, &mut ck).unwrap();
    assert_eq!(&c.root_key()[..2], &[2, 2]);
    c.release_checked().unwrap();
    let nested = [
        Node::Symbol(xid),
        Node::Symbol(yid),
        Node::Operator(Op::Add, &[0, 1]),
        Node::Operator(Op::Add, &[2, 0]),
    ];
    let flat = [
        Node::Symbol(xid),
        Node::Symbol(yid),
        Node::Operator(Op::Add, &[0, 0, 1]),
    ];
    let a = canonicalize(&graph(&nested), &env2, &mut g, &mut ck).unwrap();
    let b = canonicalize(&graph(&flat), &env2, &mut g, &mut ck).unwrap();
    assert_eq!(a.root_key(), b.root_key());
    assert_eq!(&a.root_key()[..2], &[2, 3]);
    a.release_checked().unwrap();
    b.release_checked().unwrap();
    let inert = [
        Node::Literal(&zero),
        Node::Literal(&one),
        Node::Operator(Op::Divide, &[1, 0]),
        Node::Operator(Op::Multiply, &[0, 2]),
    ];
    let c = canonicalize(&graph(&inert), &[], &mut g, &mut ck).unwrap();
    assert_eq!(c.root_key()[0], 4);
    c.release_checked().unwrap();
    let div = [
        Node::Literal(&one),
        Node::Symbol(yid),
        Node::Operator(Op::Divide, &[0, 1]),
    ];
    let gr = graph(&div);
    let result = evaluate(
        &gr,
        &[Binding {
            source: [9; 16],
            edition: 1,
            id: yid,
            value: &y,
        }],
        yid,
        &mut g,
        &mut ck,
    )
    .unwrap();
    check(&result.pair.value, 1, 2);
    check(&result.pair.tangent, -1, 4);
    result.release_checked().unwrap();
    assert!(evaluate(
        &gr,
        &[Binding {
            source: [9; 16],
            edition: 1,
            id: yid,
            value: &zero
        }],
        yid,
        &mut g,
        &mut ck
    )
    .is_err());
    let three = frac(3, 1, &mut g);
    let repeated = [
        Node::Symbol(xid),
        Node::Symbol(yid),
        Node::Operator(Op::Multiply, &[0, 1]),
        Node::Operator(Op::Add, &[2, 0]),
    ];
    let gr = graph(&repeated);
    let values = [
        Binding {
            source: [9; 16],
            edition: 1,
            id: xid,
            value: &three,
        },
        Binding {
            source: [9; 16],
            edition: 1,
            id: yid,
            value: &y,
        },
    ];
    let ad = evaluate(&gr, &values, xid, &mut g, &mut ck).unwrap();
    check(&ad.pair.value, 9, 1);
    check(&ad.pair.tangent, 3, 1);
    ad.release_checked().unwrap();
    let selfdiv = [Node::Symbol(xid), Node::Operator(Op::Divide, &[0, 0])];
    let c = canonicalize(&graph(&selfdiv), &env, &mut g, &mut ck).unwrap();
    assert_eq!(c.root_key()[0], 5);
    c.release_checked().unwrap();
    let sub = [
        Node::Symbol(xid),
        Node::Symbol(yid),
        Node::Operator(Op::Subtract, &[0, 1]),
    ];
    let reverse = [
        Node::Symbol(yid),
        Node::Symbol(xid),
        Node::Operator(Op::Subtract, &[0, 1]),
    ];
    let a = canonicalize(&graph(&sub), &env2, &mut g, &mut ck).unwrap();
    let b = canonicalize(&graph(&reverse), &env2, &mut g, &mut ck).unwrap();
    assert_ne!(a.root_key(), b.root_key());
    a.release_checked().unwrap();
    b.release_checked().unwrap();
    three.release_checked().unwrap();
    let cycle = [Node::Operator(Op::Add, &[0, 0])];
    assert!(canonicalize(&graph(&cycle), &[], &mut g, &mut ck).is_err());
    let unreachable = [Node::Literal(&one), Node::Symbol(xid)];
    assert!(canonicalize(&graph(&unreachable), &env, &mut g, &mut ck).is_err());
    let wrong = [
        Binding {
            source: [9; 16],
            edition: 1,
            id: xid,
            value: &x,
        },
        Binding {
            source: [9; 16],
            edition: 1,
            id: xid,
            value: &y,
        },
    ];
    assert!(canonicalize(&graph(&repeat), &wrong, &mut g, &mut ck).is_err());
    for v in [x, y, one, zero] {
        v.release_checked().unwrap()
    }
    assert_eq!(l.snapshot().unwrap().held(), g.held());
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn dag_ad_incomplete_work_or_cancel_never_returns_graph_or_pair() {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 100000)
        .with(Dimension::RetainedBytes, 100000)
        .with(Dimension::WorkUnits, 100000);
    let total = q
        .with(Dimension::MemoryBytes, 500000)
        .with(Dimension::RetainedBytes, 500000)
        .with(Dimension::WorkUnits, 500000);
    let l = ResourceLedger::new(total);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let x = frac(3, 1, &mut g);
    let y = frac(2, 1, &mut g);
    let nodes = [
        Node::Symbol([1; 16]),
        Node::Symbol([2; 16]),
        Node::Operator(Op::Multiply, &[0, 1]),
        Node::Operator(Op::Add, &[2, 0]),
    ];
    let gr = graph(&nodes);
    let env = [
        Binding {
            source: [9; 16],
            edition: 1,
            id: [1; 16],
            value: &x,
        },
        Binding {
            source: [9; 16],
            edition: 1,
            id: [2; 16],
            value: &y,
        },
    ];
    let mut measure = l.admit(Estimate::known(q)).unwrap();
    let v = evaluate(&gr, &env, [1; 16], &mut measure, &mut ck).unwrap();
    let used = q.get(Dimension::WorkUnits) - measure.held().get(Dimension::WorkUnits);
    v.release_checked().unwrap();
    measure.release_checked().unwrap();
    let limited = q.with(Dimension::WorkUnits, used - 1);
    let mut denied = l.admit(Estimate::known(limited)).unwrap();
    assert!(evaluate(&gr, &env, [1; 16], &mut denied, &mut ck).is_err());
    denied.release_checked().unwrap();
    let mut measure = l.admit(Estimate::known(q)).unwrap();
    let v = canonicalize(&gr, &env, &mut measure, &mut ck).unwrap();
    let used = q.get(Dimension::WorkUnits) - measure.held().get(Dimension::WorkUnits);
    v.release_checked().unwrap();
    measure.release_checked().unwrap();
    let limited = q.with(Dimension::WorkUnits, used - 1);
    let mut denied = l.admit(Estimate::known(limited)).unwrap();
    assert!(canonicalize(&gr, &env, &mut denied, &mut ck).is_err());
    denied.release_checked().unwrap();
    let mut calls = 0;
    assert!(evaluate(&gr, &env, [1; 16], &mut g, &mut || {
        calls += 1;
        if calls == 12 {
            Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Cancelled,
                samueldb_error::OperationPhase::Validation,
            ))
        } else {
            Ok(())
        }
    })
    .is_err());
    x.release_checked().unwrap();
    y.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), g.held());
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
