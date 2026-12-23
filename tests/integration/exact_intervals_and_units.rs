//! Exact private U02 fixture, selected as measurement_context.rs test child.
use super::*;
use crate::{
    units::{Descriptor, Identity, UnitRole},
    BigInt,
};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
fn rat<'a>(n: i64, g: &mut RequestGrant<'a>) -> Rat<'a> {
    let a = BigInt::from_i64(n, g).unwrap();
    let b = BigInt::from_u64(1, g).unwrap();
    Rat::from_canonical_parts(a, b, g).unwrap()
}
fn descriptor<'a>(id: u8, s: i64, o: i64, g: &mut RequestGrant<'a>) -> Descriptor<'a> {
    let mut dim = g.try_retained_vector(1).unwrap();
    dim.try_push_owned(BigInt::zero()).ok().unwrap();
    let s = rat(s, g);
    let o = rat(o, g);
    Descriptor::make(
        Identity {
            scope: [1; 16],
            reference: [2; 16],
            basis: [3; 16],
            unit: [id; 16],
            revision: 1,
            version: 1,
        },
        UnitRole::Point,
        dim,
        1,
        (s, o),
        g,
        &mut || Ok(()),
    )
    .unwrap()
}
fn check(v: &Rat<'_>, n: u32) {
    assert_eq!(v.numerator().limbs(), &[n]);
    assert_eq!(v.denominator().limbs(), &[1]);
}
#[test]
fn u02_complete_affine_uncertainty() {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 1000000)
        .with(Dimension::RetainedBytes, 1000000)
        .with(Dimension::WorkUnits, 10000000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let mut ck = || Ok(());
    let ds = [descriptor(1, 3, 2, &mut g), descriptor(2, 1, 0, &mut g)];
    let b = Bundle::admit(&ds, &mut g, &mut ck).unwrap();
    let x = rat(4, &mut g);
    let lo = rat(3, &mut g);
    let hi = rat(5, &mut g);
    let uncertainty = Uncertainty::Absolute(
        FiniteInterval::make(&lo, &hi, true, false, &mut g, &mut ck).unwrap(),
    );
    let result = convert_measurement(
        &x,
        &uncertainty,
        &b,
        [0, 1],
        QuantityRole::Point,
        &mut g,
        &mut ck,
    )
    .unwrap();
    check(&result.point.value, 14);
    let Uncertainty::Absolute(FiniteInterval::Bounds(v)) = &result.uncertainty else {
        panic!("absolute")
    };
    check(&v.lower, 11);
    check(&v.upper, 17);
    assert!(v.include_lower && !v.include_upper);
    result.release_checked().unwrap();
    let radius = Uncertainty::Radius(rat(1, &mut g));
    let result = convert_measurement(
        &x,
        &radius,
        &b,
        [0, 1],
        QuantityRole::Point,
        &mut g,
        &mut ck,
    )
    .unwrap();
    let Uncertainty::Radius(v) = &result.uncertainty else {
        panic!("radius")
    };
    check(v, 3);
    result.release_checked().unwrap();
    let result = convert_measurement(
        &x,
        &Uncertainty::Unknown,
        &b,
        [0, 1],
        QuantityRole::Point,
        &mut g,
        &mut ck,
    )
    .unwrap();
    assert!(matches!(result.uncertainty, Uncertainty::Unknown));
    result.release_checked().unwrap();
    let excluded =
        Uncertainty::Absolute(FiniteInterval::make(&x, &hi, false, true, &mut g, &mut ck).unwrap());
    assert_eq!(
        convert_measurement(
            &x,
            &excluded,
            &b,
            [0, 1],
            QuantityRole::Point,
            &mut g,
            &mut ck
        )
        .err()
        .unwrap()
        .code(),
        ErrorCode::InvalidValue
    );
    let mut calls = 0;
    let stopped = convert_measurement(
        &x,
        &uncertainty,
        &b,
        [0, 1],
        QuantityRole::Point,
        &mut g,
        &mut || {
            calls += 1;
            if calls == 10 {
                Err(G1vError::refusal(
                    ErrorCode::Cancelled,
                    OperationPhase::Validation,
                ))
            } else {
                Ok(())
            }
        },
    );
    assert_eq!(stopped.err().unwrap().code(), ErrorCode::Cancelled);
    for v in [uncertainty, radius, excluded] {
        v.release_checked().unwrap()
    }
    for d in ds {
        d.release_checked().unwrap()
    }
    for v in [x, lo, hi] {
        v.release_checked().unwrap()
    }
    assert_eq!(l.snapshot().unwrap().held(), g.held());
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
