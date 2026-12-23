//! Independent document 204 P011 literal metadata; never authenticated data.
use super::bootstrap::*;
use samueldb_error::ErrorCode;
const HEX:&str="534442424f4f5431010000007d00000001000100040000005031523102000100100000000102030405060708090a0b0c0d0e0f100300010008000000020000000000000004000100010000000005000100200000001111111111111111111111111111111111111111111111111111111111111111060001001000000022222222222222222222222222222222";
fn bytes() -> Vec<u8> {
    (0..HEX.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&HEX[i..i + 2], 16).unwrap())
        .collect()
}
fn expected() -> Expected {
    Expected {
        store: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
        generation: 2,
        slot: 0,
        digest: [0x11; 32],
        context: [0x22; 16],
    }
}
fn work() -> Work {
    Work {
        remaining: 1000,
        stop: false,
    }
}
#[test]
fn exact_literal_and_borrowed_metadata() {
    let b = bytes();
    let v = parse(&b, true, true, &mut work()).unwrap();
    assert!(std::ptr::eq(v.original(), b.as_slice()));
    assert_eq!(
        v.metadata(),
        (b"P1R1", &expected().store, 2, 0, &[0x11; 32], &[0x22; 16])
    );
    assert_eq!(
        v.matches(expected(), &mut work()).unwrap(),
        StructuralMatch::Match
    );
    for e in [
        Expected {
            context: [0x23; 16],
            ..expected()
        },
        Expected {
            generation: 3,
            slot: 1,
            ..expected()
        },
    ] {
        assert_eq!(
            v.matches(e, &mut work()).unwrap(),
            StructuralMatch::Mismatch
        )
    }
    let mut new = b.clone();
    new[60] = 3;
    new[76] = 1;
    let v = parse(&new, true, true, &mut work()).unwrap();
    assert_eq!(
        v.matches(
            Expected {
                generation: 3,
                slot: 1,
                ..expected()
            },
            &mut work()
        )
        .unwrap(),
        StructuralMatch::Match
    );
}
#[test]
fn exact_extent_and_record_errors() {
    let b = bytes();
    for (i, x) in [(76, 1), (18, 0), (28, 1)] {
        let mut f = b.clone();
        f[i] = x;
        assert_eq!(
            parse(&f, true, true, &mut work()).unwrap_err().code(),
            ErrorCode::InvalidValue
        );
    }
    assert!(parse(&b[..140], true, true, &mut work()).is_err());
    let mut f = b.clone();
    f.push(0);
    assert_eq!(
        parse(&f, true, true, &mut work()).unwrap_err().code(),
        ErrorCode::InvalidValue
    );
    let mut f = b.clone();
    f[10] = 1;
    assert_eq!(
        parse(&f, true, true, &mut work()).unwrap_err().code(),
        ErrorCode::Unsupported
    );
    // Foreign minor frame has not spent any field-inspection allowance.
    let mut allowance = Work {
        remaining: 18,
        stop: false,
    };
    assert_eq!(
        parse(&f, true, true, &mut allowance).unwrap_err().code(),
        ErrorCode::Unsupported
    );
    assert_eq!(allowance.remaining, 0);
}
#[test]
fn refused_admission_stop_or_too_small_work_has_no_view() {
    let b = bytes();
    assert!(parse(&b, false, true, &mut work()).is_err());
    assert!(parse(&b, true, false, &mut work()).is_err());
    let mut stop = Work {
        remaining: 1000,
        stop: true,
    };
    assert!(parse(&b, true, true, &mut stop).is_err());
    assert_eq!(stop.remaining, 1000);
    let mut short = Work {
        remaining: 18,
        stop: false,
    };
    assert_eq!(
        parse(&b, true, true, &mut short).unwrap_err().code(),
        ErrorCode::ResourceExhausted
    );
    let v = parse(&b, true, true, &mut work()).unwrap();
    assert!(v
        .matches(
            expected(),
            &mut Work {
                remaining: 1,
                stop: false
            }
        )
        .is_err());
}
