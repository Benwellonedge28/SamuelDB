//! Bounded deterministic W1 structural framing campaign. No payload decoder.
#![forbid(unsafe_code)]
#[cfg(any(
    feature = "fuzz-g1v-cv1",
    feature = "fuzz-g1v-numeric",
    feature = "fuzz-sdl0"
))]
compile_error!("Select exactly one reference fuzz cell");
use samueldb_error::ErrorCode;
use samueldb_protocol::{inspect_exact_frame, FrameKind};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
const FRAME: [u8; 23] = *b"SDB1\x01\x01\x00\x00\x00\x00\x00\x03\x01\x02\x03\x04\x05\x06\x07\x08abc";

fn oracle(bytes: &[u8], cap: u32) -> Result<(FrameKind, u64), ErrorCode> {
    if bytes.len() < 20 || &bytes[..4] != b"SDB1" {
        return Err(ErrorCode::InvalidValue);
    }
    if bytes[4] != 1 {
        return Err(ErrorCode::Unsupported);
    }
    let kind = match bytes[5] {
        1 => FrameKind::HelloShape,
        2 => FrameKind::ChosenShape,
        _ => return Err(ErrorCode::Unsupported),
    };
    if bytes[6] != 0 || bytes[7] != 0 {
        return Err(ErrorCode::InvalidValue);
    }
    let mut length = 0u64;
    for &b in &bytes[8..12] {
        length = length * 256 + u64::from(b);
    }
    if length + 20 != bytes.len() as u64 {
        return Err(ErrorCode::InvalidValue);
    }
    if length > u64::from(cap) {
        return Err(ErrorCode::ResourceExhausted);
    }
    let mut corr = 0u64;
    for &b in &bytes[12..20] {
        corr = corr * 256 + u64::from(b);
    }
    Ok((kind, corr))
}
fn check(bytes: &[u8], cap: u32) {
    // Separate finite fixture/oracle grant, not counted as protocol work.
    let budget = Quantities::ZERO
        .with(Dimension::InputBytes, 24)
        .with(Dimension::MemoryBytes, 24)
        .with(Dimension::WorkUnits, 64);
    let fixture = ResourceLedger::new(budget);
    let mut f = fixture.admit(Estimate::known(budget)).unwrap();
    f.check_input_bytes(bytes.len() as u64).unwrap();
    f.consume_work(bytes.len() as u64 + 20).unwrap();
    let expected = oracle(bytes, cap);
    f.release_checked().unwrap();
    assert_eq!(fixture.snapshot().unwrap().held(), Quantities::ZERO);
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 21);
    let ledger = ResourceLedger::new(q);
    let mut g = ledger.admit(Estimate::known(q)).unwrap();
    let actual = inspect_exact_frame(bytes, 1, cap, &mut g);
    match expected {
        Ok((kind, correlation)) => {
            let frame = actual.unwrap();
            assert_eq!(frame.kind(), kind);
            assert_eq!(frame.major(), 1);
            assert_eq!(frame.correlation(), correlation);
            assert_eq!(frame.payload(), &bytes[20..]);
        }
        Err(code) => assert_eq!(actual.unwrap_err().code(), code),
    }
    g.release_checked().unwrap();
    let snap = ledger.snapshot().unwrap();
    assert_eq!(snap.held(), Quantities::ZERO);
    assert_eq!(
        snap.consumed().get(Dimension::WorkUnits),
        if bytes.len() < 20 { 1 } else { 21 }
    );
}

#[test]
fn complete_extent_and_mutations() {
    check(&FRAME, 3);
    check(&FRAME, 2);
    for n in 0..FRAME.len() {
        check(&FRAME[..n], 3);
    }
    let mut suffix = [0u8; 24];
    suffix[..23].copy_from_slice(&FRAME);
    check(&suffix, 3);
    for i in 0..FRAME.len() {
        for bit in 0..8 {
            let mut changed = FRAME;
            changed[i] ^= 1 << bit;
            check(&changed, 3);
        }
    }
    let mut chosen = FRAME;
    chosen[5] = 2;
    chosen[11] = 0;
    check(&chosen[..20], 0);
    let mut extreme = FRAME;
    extreme[8..12].fill(0xff);
    check(&extreme, u32::MAX);
    let mut unsupported = FRAME;
    unsupported[4] = 2;
    unsupported[6] = 1;
    check(&unsupported, 3);
}

#[test]
fn work_refusal_is_not_malformed() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 20);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    assert_eq!(
        inspect_exact_frame(&FRAME, 1, 3, &mut g)
            .unwrap_err()
            .code(),
        ErrorCode::ResourceExhausted
    );
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
