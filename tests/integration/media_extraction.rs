use crate::fixture_verification::with_fixture;
use samueldb_core::RequestGrant;
use samueldb_numeric::BigInt;
use samueldb_types::{TypeDescriptor, Value};
use std::sync::atomic::AtomicBool;
fn val<'a>(n: i64, g: &mut RequestGrant<'a>) -> Value<'a> {
    Value::Integer(BigInt::from_i64(n, g).unwrap())
}
fn id(x: u8) -> [u8; 16] {
    [x; 16]
}
fn media_ranges(
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> (
    crate::media::Scope,
    crate::media::CheckedRange,
    crate::media::CheckedRange,
) {
    use crate::media::*;
    let scope = Scope {
        fixture: id(1),
        provenance: id(2),
        generation: 1,
    };
    let r = Revision {
        scope,
        asset: id(3),
        id: id(4),
        original_length: 5,
        original_digest: [8; 32],
        coordinate: id(6),
    };
    let r2 = Revision {
        id: id(5),
        original_length: 6,
        ..r
    };
    let revisions = [r, r2];
    let asset = validate_asset(
        Asset {
            scope,
            id: id(3),
            revisions: &revisions,
            current: Some(id(5)),
        },
        g,
        c,
    )
    .unwrap();
    assert_eq!(asset.current(), Some(id(5)));
    let r = asset.revision(id(4), g, c).unwrap();
    let r2 = asset.revision(id(5), g, c).unwrap();
    assert_eq!((r.length(), r2.length()), (5, 6));
    let input = RangeInput {
        scope,
        asset: id(3),
        revision: id(4),
        coordinate: id(6),
        start: 1,
        end: 4,
    };
    let checked = validate_range(r, input, g, c).unwrap();
    assert_eq!(checked.length(), 3);
    assert_eq!(
        validate_range(
            r,
            RangeInput {
                start: 5,
                end: 5,
                ..input
            },
            g,
            c
        )
        .unwrap()
        .length(),
        0
    );
    assert!(validate_range(
        r,
        RangeInput {
            start: 4,
            end: 6,
            ..input
        },
        g,
        c
    )
    .is_err());
    assert!(validate_range(r2, input, g, c).is_err());
    let checked2 = validate_range(
        r2,
        RangeInput {
            revision: id(5),
            ..input
        },
        g,
        c,
    )
    .unwrap();
    let duplicate = [revisions[0], revisions[0]];
    assert!(validate_asset(
        Asset {
            scope,
            id: id(3),
            revisions: &duplicate,
            current: None
        },
        g,
        c
    )
    .is_err());
    let neg = [Revision {
        original_length: -1,
        ..revisions[0]
    }];
    assert!(validate_asset(
        Asset {
            scope,
            id: id(3),
            revisions: &neg,
            current: None
        },
        g,
        c
    )
    .is_err());
    (scope, checked, checked2)
}
fn test(g: &mut RequestGrant<'_>, c: &AtomicBool, d: TypeDescriptor) {
    use crate::media::*;
    use samueldb_numeric::BigRational;
    let (scope, range, range2) = media_ranges(g, c);
    let di = DerivationInput {
        scope,
        source: range,
        output: id(9),
        processor: id(10),
        config: id(11),
        attempt: id(12),
        profile: id(13),
        output_digest: [7; 32],
    };
    let derivation = derive_candidate(di, di, g, c).unwrap();
    assert!(derive_candidate(
        di,
        DerivationInput {
            source: range2,
            ..di
        },
        g,
        c
    )
    .is_err());
    let raster = Raster {
        scope,
        asset: id(3),
        revision: id(4),
        page: id(14),
        width: 10,
        height: 10,
        orientation: id(15),
        raster_profile: id(16),
    };
    let zero = val(0, g);
    let numerator = BigInt::from_u64(1, g).unwrap();
    let denominator = BigInt::from_u64(2, g).unwrap();
    let confidence = Value::Rational(BigRational::new(&numerator, &denominator, g).unwrap());
    numerator.release_checked().unwrap();
    denominator.release_checked().unwrap();
    let segments = [
        Segment {
            ordinal: 1,
            page: id(14),
            text_start: 0,
            text_end: 1,
            x0: 1,
            x1: 3,
            y0: 2,
            y1: 4,
            confidence: Some(Confidence {
                calibration: id(19),
                value: &confidence,
            }),
        },
        Segment {
            ordinal: 2,
            page: id(14),
            text_start: 1,
            text_end: 2,
            x0: 1,
            x1: 3,
            y0: 2,
            y1: 4,
            confidence: None,
        },
    ];
    let input = || ExtractionInput {
        derivation,
        raster,
        text_identity: id(17),
        text_version: 1,
        literal_utf8_profile: id(18),
        text: "éa",
        coverage: Coverage::Observed,
        segments: &segments,
    };
    let context = ConfidenceContext {
        calibration: id(19),
        integer_descriptor: d,
        zero: &zero,
    };
    let x = validate_extraction(
        derivation,
        raster,
        id(17),
        1,
        id(18),
        Some(context),
        input(),
        g,
        c,
    )
    .unwrap();
    assert_eq!(x.scalar_count(), 2);
    assert_eq!(x.input().segments.len(), 2);
    let bad = [Segment {
        ordinal: 1,
        page: id(14),
        text_start: 0,
        text_end: 3,
        x0: 1,
        x1: 3,
        y0: 2,
        y1: 4,
        confidence: None,
    }];
    assert!(validate_extraction(
        derivation,
        raster,
        id(17),
        1,
        id(18),
        Some(context),
        ExtractionInput {
            segments: &bad,
            ..input()
        },
        g,
        c
    )
    .is_err());
    assert!(validate_extraction(
        derivation,
        raster,
        id(17),
        1,
        id(18),
        Some(context),
        ExtractionInput {
            coverage: Coverage::Unsupported,
            ..input()
        },
        g,
        c
    )
    .is_err());
    confidence.release_checked().unwrap();
    zero.release_checked().unwrap();
    println!("PASS exact original derivation, two scalar éa, overlapping ordinal boxes, 1/2 exact confidence, bad scalar span/coverage, review retarget/retract proposal");
}
#[test]
fn actual_registered_model_fixture() {
    with_fixture(test);
}
