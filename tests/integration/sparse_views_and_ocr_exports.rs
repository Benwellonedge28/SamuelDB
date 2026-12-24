use crate::fixture_verification::with_fixture;
use samueldb_core::RequestGrant;
use samueldb_numeric::BigInt;
use samueldb_types::{TypeDescriptor, Value};
use std::sync::atomic::AtomicBool;
fn val<'a>(n: i64, g: &mut RequestGrant<'a>) -> Value<'a> {
    Value::Integer(BigInt::from_i64(n, g).unwrap())
}
fn num(v: &Value<'_>, n: i64) {
    let Value::Integer(v) = v else { panic!() };
    if n == 0 {
        assert!(v.is_zero());
    } else {
        assert_eq!(v.limbs(), &[n.unsigned_abs() as u32]);
    }
}
fn test(g: &mut RequestGrant<'_>, c: &AtomicBool, d: TypeDescriptor) {
    use crate::tensor::*;
    let z = val(0, g);
    let a = val(2, g);
    let b = val(3, g);
    let fill = val(7, g);
    let nine = val(9, g);
    let neg = val(-1, g);
    let p = [val(0, g), val(1, g)];
    let q = [val(1, g), val(2, g)];
    let missing = [val(1, g), val(0, g)];
    let bad = [val(2, g), val(0, g)];
    let axes = [
        ExactAxis {
            label: [5; 16],
            extent: &a,
        },
        ExactAxis {
            label: [5; 16],
            extent: &b,
        },
    ];
    let entries = [
        Entry {
            coordinate: &p,
            value: &nine,
        },
        Entry {
            coordinate: &q,
            value: &neg,
        },
    ];
    let f = CooFixture {
        provenance: [9; 16],
        shape: ExactShape {
            axes: &axes,
            descriptor: d,
            zero: &z,
        },
        fill: &fill,
        entries: &entries,
        complete: true,
    };
    num(lookup_sparse(&f, &missing, g, c).unwrap(), 7);
    num(lookup_sparse(&f, &p, g, c).unwrap(), 9);
    assert!(lookup_sparse(&f, &bad, g, c).is_err());
    let duplicates = [
        Entry {
            coordinate: &p,
            value: &nine,
        },
        Entry {
            coordinate: &p,
            value: &neg,
        },
    ];
    let duplicate = CooFixture {
        provenance: f.provenance,
        shape: ExactShape {
            axes: &axes,
            descriptor: d,
            zero: &z,
        },
        fill: &fill,
        entries: &duplicates,
        complete: true,
    };
    assert!(lookup_sparse(&duplicate, &p, g, c).is_err());
    let stored_fill = [Entry {
        coordinate: &p,
        value: &fill,
    }];
    let wrong = CooFixture {
        provenance: f.provenance,
        shape: ExactShape {
            axes: &axes,
            descriptor: d,
            zero: &z,
        },
        fill: &fill,
        entries: &stored_fill,
        complete: true,
    };
    assert!(lookup_sparse(&wrong, &p, g, c).is_err());
    let huge = Value::Integer(
        BigInt::from_limbs(samueldb_numeric::Sign::Positive, &[0, 0, 0, 0, 1], g).unwrap(),
    );
    let big_axes = [
        ExactAxis {
            label: [5; 16],
            extent: &huge,
        },
        ExactAxis {
            label: [6; 16],
            extent: &huge,
        },
    ];
    let huge_f = CooFixture {
        provenance: [9; 16],
        shape: ExactShape {
            axes: &big_axes,
            descriptor: d,
            zero: &z,
        },
        fill: &fill,
        entries: &entries[..1],
        complete: true,
    };
    num(lookup_sparse(&huge_f, &missing, g, c).unwrap(), 7);
    for x in p
        .into_iter()
        .chain(q)
        .chain(missing)
        .chain(bad)
        .chain([z, a, b, fill, nine, neg, huge])
    {
        x.release_checked().unwrap();
    }
    println!("PASS exact sparse explicit/fill, duplicate/stored-fill/out-of-range refusal, >128-bit axis without dense product");
}
#[test]
fn actual_registered_model_fixture() {
    with_fixture(test);
}
