//! Independent Doc168 literal fixtures only; no cipher, key or provider.
use super::*;
use samueldb_resource::{Estimate, ResourceLedger};
const HEADER:&str="5344425345473031010000006400000001010000000000000000000000000000111111111111111111111111111111110900000000000000c95b423300000000010024002222222222222222222222222222222233333333333333333333333333333333";
const FRAME: &str =
    "020000001500000000000000000000001fbb2353ce29357249a957987bb90c093015d79d00ee2a6d6a";
const RECHECK: &str =
    "020000001500000000000000000000001fbb2353ce29357249a957987bb90c093015d79d01eda90698";
const HASH: &str = "0e42166767e309a35d8e5232bb81be05fbbc94e79f1e9e70520b1dd1a17e3cd1";
const AAD:&str="5344422d46312d50315231000e42166767e309a35d8e5232bb81be05fbbc94e79f1e9e70520b1dd1a17e3cd12222222222222222222222222222222202000000150000000000000000000000";
fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn scope() -> Expected {
    Expected {
        store: [0x11; 16],
        object: 9,
        scope: [0x22; 16],
        slot: [0x33; 16],
        ordinal: 0,
        complete: true,
    }
}
fn check(
    h: &[u8],
    f: &[u8],
    e: Expected,
    work: u64,
    mem: u64,
    cancel: bool,
) -> Result<StructuralFrameMetadata> {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, mem)
        .with(Dimension::RetainedBytes, mem)
        .with(Dimension::InputBytes, 1000)
        .with(Dimension::WorkUnits, work);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let mut header = g
        .try_retained_vector(u64::try_from(h.len()).unwrap())
        .unwrap();
    let mut frame = g
        .try_retained_vector(u64::try_from(f.len()).unwrap())
        .unwrap();
    for x in h {
        header.try_push_owned(*x).unwrap()
    }
    for x in f {
        frame.try_push_owned(*x).unwrap()
    }
    let result = verify(header, frame, e, &mut g, &AtomicBool::new(cancel));
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    result
}
#[test]
fn literal_independent_structural_metadata_and_changed_tag() {
    for (frame, crc) in [(FRAME, 0x6a6d2aee), (RECHECK, 0x9806a9ed)] {
        let m = check(&hex(HEADER), &hex(frame), scope(), 10000, 10000, false).unwrap();
        assert_eq!(
            m,
            StructuralFrameMetadata {
                ordinal: 0,
                stored: 21,
                ciphertext: 5,
                header_crc: 0x33425bc9,
                frame_crc: crc,
                header_hash: hex(HASH).try_into().unwrap(),
                aad: hex(AAD).try_into().unwrap(),
                nonce: [0; 12]
            }
        );
    }
}
#[test]
fn foreign_binding_and_malformed_extent_refuse() {
    let h = hex(HEADER);
    let f = hex(FRAME);
    for e in [
        Expected {
            object: 10,
            ..scope()
        },
        Expected {
            ordinal: 1,
            ..scope()
        },
        Expected {
            scope: [9; 16],
            ..scope()
        },
        Expected {
            slot: [9; 16],
            ..scope()
        },
        Expected {
            complete: false,
            ..scope()
        },
    ] {
        assert!(check(&h, &f, e, 10000, 10000, false).is_err());
    }
    assert!(check(&h, &f[..40], scope(), 10000, 10000, false).is_err());
    let mut bad = f.clone();
    bad[40] ^= 1;
    assert!(check(&h, &bad, scope(), 10000, 10000, false).is_err());
    let mut bad = h.clone();
    bad[56] ^= 1;
    assert!(check(&bad, &f, scope(), 10000, 10000, false).is_err());
}
#[test]
fn stopped_work_result_and_cancel_no_positive_metadata() {
    let h = hex(HEADER);
    let f = hex(FRAME);
    assert!(check(&h, &f, scope(), 130, 10000, false).is_err());
    assert!(check(&h, &f, scope(), 10000, 141, false).is_err());
    assert!(check(&h, &f, scope(), 10000, 10000, true).is_err());
}
