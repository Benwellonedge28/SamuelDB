//! Exact private U01 fixture, selected as units.rs test child.
use super::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
fn rat<'a>(n: i64, g: &mut RequestGrant<'a>) -> Rat<'a> {
    let a = BigInt::from_i64(n, g).unwrap();
    let b = BigInt::from_u64(1, g).unwrap();
    Rat::from_canonical_parts(a, b, g).unwrap()
}
fn descriptor<'a>(
    id: u8,
    reference: u8,
    role: UnitRole,
    s: i64,
    o: i64,
    g: &mut RequestGrant<'a>,
) -> Descriptor<'a> {
    let mut dim = g.try_retained_vector(1).unwrap();
    dim.try_push_owned(BigInt::from_i64(1, g).unwrap())
        .ok()
        .unwrap();
    let s = rat(s, g);
    let o = rat(o, g);
    Descriptor::make(
        Identity {
            scope: [1; 16],
            reference: [reference; 16],
            basis: [3; 16],
            unit: [id; 16],
            revision: 1,
            version: 1,
        },
        role,
        dim,
        1,
        (s, o),
        g,
        &mut || Ok(()),
    )
    .unwrap()
}
fn check(v: &Rat<'_>, n: u32, d: u32) {
    assert_eq!(v.numerator().limbs(), &[n]);
    assert_eq!(v.denominator().limbs(), &[d]);
}
#[test]
fn u01_affine_exact_and_role_refusal() {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 1000000)
        .with(Dimension::RetainedBytes, 1000000)
        .with(Dimension::WorkUnits, 10000000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let mut ck = || Ok(());
    let ds = [
        descriptor(1, 2, UnitRole::Point, 3, 2, &mut g),
        descriptor(2, 2, UnitRole::Point, 2, 5, &mut g),
        descriptor(3, 2, UnitRole::Linear, 1, 0, &mut g),
        descriptor(4, 5, UnitRole::Point, 1, 0, &mut g),
    ];
    let b = Bundle::admit(&ds, &mut g, &mut ck).unwrap();
    let x = rat(4, &mut g);
    let p = convert(&x, &b, 0, 1, QuantityRole::Point, &mut g, &mut ck).unwrap();
    check(&p.value, 9, 2);
    assert_eq!(p.source.identity().unit, [1; 16]);
    assert_eq!(p.target.identity().unit, [2; 16]);
    p.release_checked().unwrap();
    let p = convert(&x, &b, 0, 1, QuantityRole::Displacement, &mut g, &mut ck).unwrap();
    check(&p.value, 6, 1);
    p.release_checked().unwrap();
    let seven = rat(7, &mut g);
    let two = rat(2, &mut g);
    let (r, _) = affine(
        &seven,
        &two,
        &b,
        [0, 0, 2],
        AffineOp::Difference,
        &mut g,
        &mut ck,
    )
    .unwrap();
    check(&r, 15, 1);
    r.release_checked().unwrap();
    let (r, _) = affine(
        &x,
        &two,
        &b,
        [0, 2, 1],
        AffineOp::PlusDisplacement,
        &mut g,
        &mut ck,
    )
    .unwrap();
    check(&r, 11, 2);
    r.release_checked().unwrap();
    assert_eq!(
        convert(&x, &b, 0, 3, QuantityRole::Point, &mut g, &mut ck)
            .err()
            .unwrap()
            .code(),
        ErrorCode::Unsupported
    );
    assert_eq!(
        affine(
            &x,
            &two,
            &b,
            [0, 0, 1],
            AffineOp::PlusPoint,
            &mut g,
            &mut ck
        )
        .err()
        .unwrap()
        .code(),
        ErrorCode::Unsupported
    );
    for d in ds {
        d.release_checked().unwrap()
    }
    for v in [x, seven, two] {
        v.release_checked().unwrap()
    }
    assert_eq!(l.snapshot().unwrap().held(), g.held());
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
