//! W1-INERT0 verification: exact extent, not a live session or dispatch.
#![forbid(unsafe_code)]
use samueldb_error::ErrorCode;
use samueldb_protocol::{inspect_exact_frame, FrameKind};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

const HELLO: [u8; 23] = *b"SDB1\x01\x01\0\0\0\0\0\x03\x01\x02\x03\x04\x05\x06\x07\x08abc";
const CHOSEN: [u8; 20] = *b"SDB1\x01\x02\0\0\0\0\0\0\x01\x02\x03\x04\x05\x06\x07\x08";

fn observe(
    bytes: &[u8],
    cap: u32,
    work: u64,
    expected: Result<FrameKind, ErrorCode>,
    consumed: u64,
) {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, work);
    let ledger = ResourceLedger::new(q);
    let mut grant = ledger.admit(Estimate::known(q)).unwrap();
    let result = inspect_exact_frame(bytes, 1, cap, &mut grant);
    match expected {
        Ok(kind) => {
            let view = result.unwrap();
            assert_eq!(view.kind(), kind);
            assert_eq!(view.major(), 1);
            assert_eq!(view.correlation(), 0x0102030405060708);
            let expected_payload = if kind == FrameKind::HelloShape {
                &b"abc"[..]
            } else {
                &[]
            };
            assert_eq!(view.payload(), expected_payload);
            assert!(core::ptr::eq(view.payload().as_ptr(), bytes[20..].as_ptr()));
        }
        Err(code) => assert_eq!(result.unwrap_err().code(), code),
    }
    grant.release_checked().unwrap();
    let snap = ledger.snapshot().unwrap();
    assert_eq!(snap.held(), Quantities::ZERO);
    assert_eq!(snap.consumed().get(Dimension::WorkUnits), consumed);
}

#[test]
fn wi01_02_borrowed_exact_shape_requires_complete_extent() {
    observe(&HELLO, 3, 21, Ok(FrameKind::HelloShape), 21);
    observe(&CHOSEN, 0, 21, Ok(FrameKind::ChosenShape), 21);
    for valid in [&HELLO[..], &CHOSEN[..]] {
        for n in 0..valid.len() {
            observe(
                &valid[..n],
                3,
                21,
                Err(ErrorCode::InvalidValue),
                if n < 20 { 1 } else { 21 },
            );
        }
        let mut trailing = [0u8; 24];
        trailing[..valid.len()].copy_from_slice(valid);
        observe(
            &trailing[..valid.len() + 1],
            3,
            21,
            Err(ErrorCode::InvalidValue),
            21,
        );
    }
    observe(&HELLO, 2, 21, Err(ErrorCode::ResourceExhausted), 21);
    observe(&HELLO, 3, 20, Err(ErrorCode::ResourceExhausted), 1);
    assert_eq!(&HELLO[20..], b"abc");
}
