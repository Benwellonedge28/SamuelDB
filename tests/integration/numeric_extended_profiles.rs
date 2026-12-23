//! CRAT-LOCAL1 private fixture attachment; never a Cargo integration target.
use super::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
fn bounds(bytes: u64, work: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, bytes)
        .with(Dimension::RetainedBytes, bytes)
        .with(Dimension::WorkUnits, work)
}
fn rat<'a>(n: i64, d: i64, g: &mut RequestGrant<'a>) -> Rat<'a> {
    let a = BigInt::from_i64(n, g).unwrap();
    let b = BigInt::from_i64(d, g).unwrap();
    let r = Rat::new(&a, &b, g).unwrap();
    a.release_checked().unwrap();
    b.release_checked().unwrap();
    r
}
fn pair<'a>(a: (i64, i64), b: (i64, i64), g: &mut RequestGrant<'a>) -> ComplexPair<'a> {
    let x = rat(a.0, a.1, g);
    let y = rat(b.0, b.1, g);
    let z = ComplexPair::make(&x, &y, g, &mut || Ok(())).unwrap();
    x.release_checked().unwrap();
    y.release_checked().unwrap();
    z
}
fn check(x: &Rat<'_>, n: i64, d: u32) {
    if n == 0 {
        assert!(x.numerator().limbs().is_empty());
    } else {
        assert_eq!(x.numerator().limbs(), &[n.unsigned_abs() as u32]);
    }
    assert_eq!(x.denominator().limbs(), &[d]);
    assert_eq!(
        x.numerator().sign(),
        if n == 0 {
            crate::Sign::Zero
        } else if n < 0 {
            crate::Sign::Negative
        } else {
            crate::Sign::Positive
        }
    );
}
fn check_pair(x: ComplexPair<'_>, a: (i64, u32), b: (i64, u32)) {
    check(&x.re, a.0, a.1);
    check(&x.im, b.0, b.1);
    x.release_checked().unwrap();
}
#[test]
fn cr01_05_exact_cartesian_oracle_and_refusal() {
    let q = bounds(1000000, 10000000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let mut ck = || Ok(());
    let a = pair((3, 2), (-3, 4), &mut g);
    let b = pair((1, 2), (1, 4), &mut g);
    check_pair(a.add(&b, &mut g, &mut ck).unwrap(), (2, 1), (-1, 2));
    check_pair(a.subtract(&b, &mut g, &mut ck).unwrap(), (1, 1), (-1, 1));
    check_pair(a.multiply(&b, &mut g, &mut ck).unwrap(), (15, 16), (0, 1));
    check_pair(a.divide(&b, &mut g, &mut ck).unwrap(), (9, 5), (-12, 5));
    check_pair(a.conjugate(&mut g, &mut ck).unwrap(), (3, 2), (3, 4));
    let norm = a.norm_squared(&mut g, &mut ck).unwrap();
    check(&norm, 45, 16);
    norm.release_checked().unwrap();
    let seven = rat(7, 11, &mut g);
    let embed = ComplexPair::embed(&seven, &mut g, &mut ck).unwrap();
    let narrowed = embed.narrow(&mut g, &mut ck).unwrap();
    check(&narrowed, 7, 11);
    narrowed.release_checked().unwrap();
    assert!(embed.equal(&embed, &mut g, &mut ck).unwrap());
    assert!(!a.equal(&b, &mut g, &mut ck).unwrap());
    assert_eq!(
        a.narrow(&mut g, &mut ck).unwrap_err().code(),
        ErrorCode::Inexact
    );
    let empty = pair((0, 1), (0, 1), &mut g);
    assert_eq!(
        a.divide(&empty, &mut g, &mut ck).err().unwrap().code(),
        ErrorCode::InvalidValue
    );
    let mut calls = 0;
    let stop = a.add(&b, &mut g, &mut || {
        calls += 1;
        if calls == 2 {
            Err(G1vError::refusal(
                ErrorCode::Cancelled,
                OperationPhase::Validation,
            ))
        } else {
            Ok(())
        }
    });
    assert_eq!(stop.err().unwrap().code(), ErrorCode::Cancelled);
    for v in [a, b, embed, empty] {
        v.release_checked().unwrap();
    }
    seven.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), g.held());
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}

#[test]
fn cr_late_second_component_hold_and_signed_division() {
    let q = bounds(100000, 1000000);
    let owner = ResourceLedger::new(q);
    let restricted = ResourceLedger::new(bounds(4, 1000));
    let mut g = owner.admit(Estimate::known(q)).unwrap();
    let zero = rat(0, 1, &mut g);
    let one = rat(1, 1, &mut g);
    let mut small = restricted.admit(Estimate::known(bounds(4, 1000))).unwrap();
    assert_eq!(
        ComplexPair::make(&zero, &one, &mut small, &mut || Ok(()))
            .err()
            .unwrap()
            .code(),
        ErrorCode::ResourceExhausted
    );
    assert_eq!(restricted.snapshot().unwrap().held(), small.held());
    small.release_checked().unwrap();
    let a = pair((3, 1), (-2, 1), &mut g);
    let b = pair((1, 1), (2, 1), &mut g);
    check_pair(
        a.divide(&b, &mut g, &mut || Ok(())).unwrap(),
        (-1, 5),
        (-8, 5),
    );
    zero.release_checked().unwrap();
    one.release_checked().unwrap();
    a.release_checked().unwrap();
    b.release_checked().unwrap();
    assert_eq!(owner.snapshot().unwrap().held(), g.held());
    g.release_checked().unwrap();
    assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
}
