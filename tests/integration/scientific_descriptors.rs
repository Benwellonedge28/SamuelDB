use crate::fixture_verification::with_fixture;
use samueldb_core::RequestGrant;
use samueldb_numeric::BigInt;
use samueldb_types::{DeclaredType, TypeDescriptor, TypeRole, Value};
use std::sync::atomic::AtomicBool;
fn id(x: u8) -> [u8; 16] {
    [x; 16]
}
fn test(g: &mut RequestGrant<'_>, c: &AtomicBool, d: TypeDescriptor) {
    use crate::scientific::*;
    use samueldb_numeric::BigRational;
    fn rat<'a>(n: i64, b: i64, g: &mut RequestGrant<'a>) -> Value<'a> {
        let n = BigInt::from_i64(n, g).unwrap();
        let b = BigInt::from_i64(b, g).unwrap();
        let v = Value::Rational(BigRational::new(&n, &b, g).unwrap());
        n.release_checked().unwrap();
        b.release_checked().unwrap();
        v
    }
    let v = rat(3, 2, g);
    let lo = rat(9, 8, g);
    let hi = rat(7, 4, g);
    let d = TypeDescriptor::bind(d.context(), DeclaredType::Rational, TypeRole::KvValue).unwrap();
    let context = QuantityContext {
        unit: id(1),
        dimension: id(2),
        calibration: id(3),
        version: 1,
        scalar: d,
    };
    let m = || QuantityInput {
        context,
        magnitude: &v,
        lower: &lo,
        upper: &hi,
    };
    assert!(validate_measurement(context, m(), g, c).is_ok());
    assert!(validate_measurement(context, QuantityInput { lower: &hi, ..m() }, g, c).is_err());
    let msrc = Source {
        scope: id(8),
        identity: id(9),
        epoch: 1,
        role: SourceRole::Measured,
        artifact: id(10),
    };
    let ssrc = Source {
        identity: id(11),
        role: SourceRole::Simulated,
        ..msrc
    };
    let src = [msrc, ssrc];
    let p = |source, observation, sequence| ProvenanceInput {
        source,
        observation,
        sequence,
        artifact_digest: [7; 32],
    };
    let rows = [
        Observation {
            identity: id(12),
            sequence: 1,
            quantity: m(),
            provenance: p(msrc, id(12), 1),
        },
        Observation {
            identity: id(13),
            sequence: 2,
            quantity: m(),
            provenance: p(ssrc, id(13), 2),
        },
    ];
    let desc = DatasetDescriptor {
        scope: id(8),
        identity: id(14),
        version: 1,
        quantity: context,
        count: 2,
    };
    let result = assemble(desc, desc, &src, &rows, g, c).unwrap();
    assert_ne!(
        result.rows()[0].provenance.input().source.role,
        result.rows()[1].provenance.input().source.role
    );
    result.release_checked().unwrap();
    assert!(assemble(desc, desc, &src[..1], &rows, g, c).is_err());
    for x in [v, lo, hi] {
        x.release_checked().unwrap()
    }
    println!(
        "PASS 3/2 in [9/8,7/4], reversed bounds, exact provenance role distinction, unknown source"
    );
}
#[test]
fn actual_registered_model_fixture() {
    with_fixture(test);
}
