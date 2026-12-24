//! R197/R198 exact private WAL record test role, no independent fuzz target.
use super::*;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
const GOLD: [u8; 163] = [
    22, 0, 0, 0, 143, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13,
    14, 15, 16, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15, 16, 12, 0, 0, 0, 6, 10, 100, 49, 99, 46, 99, 114, 101, 97, 116, 101, 80, 80, 80,
    80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 3, 0, 0, 0, 7, 1, 65, 213, 49, 101, 116,
    26, 204, 112, 195, 35, 150, 37, 217, 100, 224, 98, 70, 0, 40, 128, 178, 255, 254, 239, 197,
    242, 220, 62, 105, 189, 151, 181, 197, 123, 103, 185, 114,
];
fn budget(work: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, 2000)
        .with(Dimension::RetainedBytes, 2000)
        .with(Dimension::InputBytes, 2000)
        .with(Dimension::OutputBytes, 2000)
        .with(Dimension::WorkUnits, work)
}
#[test]
fn id1_exact_record_every_truncation_and_corruption_refuses() {
    let l = ResourceLedger::new(budget(2000000));
    let baseline = l.snapshot().unwrap().held();
    let c = AtomicBool::new(false);
    let mut g = l.admit(Estimate::known(budget(1000000))).unwrap();
    let r = parse_frame(&GOLD, 0, 64, &mut g, &c).unwrap();
    assert!(matches!(r.record(),Record::Reservation(v) if u128::from_be_bytes(v.object)==2));
    for end in 0..GOLD.len() {
        assert!(parse_frame(&GOLD[..end], 0, 64, &mut g, &c).is_err());
    }
    let mut extra = GOLD.to_vec();
    extra.push(0);
    assert!(parse_frame(&extra, 0, 64, &mut g, &c).is_err());
    for i in 0..GOLD.len() {
        let mut bad = GOLD;
        bad[i] ^= 1;
        assert!(parse_frame(&bad, 0, 64, &mut g, &c).is_err());
    }
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), baseline);
    let mut g = l.admit(Estimate::known(budget(20))).unwrap();
    assert!(
        matches!(parse_frame(&GOLD,0,64,&mut g,&c),Err(e) if e.code()==samueldb_error::ErrorCode::ResourceExhausted)
    );
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), baseline);
}
