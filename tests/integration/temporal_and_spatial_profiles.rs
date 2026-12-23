use crate::fixture_verification::with_fixture;
use samueldb_core::RequestGrant;
use samueldb_numeric::BigInt;
use samueldb_types::{TypeDescriptor, Value};
use std::sync::atomic::AtomicBool;
fn val<'a>(n: i64, g: &mut RequestGrant<'a>) -> Value<'a> {
    Value::Integer(BigInt::from_i64(n, g).unwrap())
}
fn test(g: &mut RequestGrant<'_>, c: &AtomicBool, d: TypeDescriptor) {
    use crate::spatial::*;
    let s = Space {
        id: [1; 16],
        provenance: [2; 16],
        version: 1,
        x_axis: [3; 16],
        y_axis: [4; 16],
        unit: [5; 16],
        descriptor: d,
    };
    let z = val(0, g);
    let five = val(5, g);
    let ten = val(10, g);
    let outside = val(11, g);
    let point = |x, y| Point { space: s, x, y };
    let q = Rectangle {
        lower: point(&z, &z),
        upper: point(&five, &five),
    };
    let p = point(&five, &five);
    assert!(intersects(&Geometry::Point(&p), &q, g, c).unwrap());
    assert!(contained(&Geometry::Point(&p), &q, g, c).unwrap());
    let r = Rectangle {
        lower: point(&five, &five),
        upper: point(&ten, &ten),
    };
    assert!(intersects(&Geometry::Rectangle(&r), &q, g, c).unwrap());
    assert!(!contained(&Geometry::Rectangle(&r), &q, g, c).unwrap());
    let t = point(&outside, &outside);
    assert!(!intersects(&Geometry::Point(&t), &q, g, c).unwrap());
    let invalid = Rectangle {
        lower: point(&five, &five),
        upper: point(&five, &five),
    };
    assert!(intersects(&Geometry::Rectangle(&invalid), &q, g, c).is_err());
    for x in [z, five, ten, outside] {
        x.release_checked().unwrap();
    }
    println!(
        "PASS exact SP1 closed boundaries, rectangle touch, containment, outside, invalid geometry"
    );
}
#[test]
fn actual_registered_model_fixture() {
    with_fixture(test);
}
