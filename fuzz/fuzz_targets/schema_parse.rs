//! Synthetic deterministic exact mode3 descriptor corpus (Doc67 ID1-B).
//! Private Encoding unit-test child only, no provider or Catalog authority.
use crate::{structural_digest, verify_d1c_descriptor, DigestPurpose};
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
const ORIGINAL: &[u8] = &[
    8, 104, 3, 2, 1, 1, 3, 2, 1, 1, 3, 2, 1, 1, 6, 5, 105, 116, 101, 109, 115, 8, 83, 7, 16, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 8, 63, 8, 28, 7, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 1, 6, 2, 105, 100, 3, 2, 1, 1, 1, 0, 8, 31, 7, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 2, 6, 5, 112, 114, 105, 99, 101, 3, 2, 1, 2, 2, 0,
];
#[test]
fn exact_id1_b_framing_corpus() {
    let budget = Quantities::ZERO
        .with(Dimension::InputBytes, 4096)
        .with(Dimension::WorkUnits, 100_000)
        .with(Dimension::MemoryBytes, 4096)
        .with(Dimension::RetainedBytes, 4096);
    let ledger = ResourceLedger::new(budget);
    let mut g = ledger.admit(Estimate::known(budget)).unwrap();
    let c = AtomicBool::new(false);
    assert_eq!(ORIGINAL.len(), 106);
    assert_eq!(
        structural_digest(DigestPurpose::Raw, 106, &[ORIGINAL], &mut g, &c).unwrap(),
        [
            204, 54, 84, 241, 250, 2, 253, 166, 51, 254, 217, 154, 116, 220, 118, 76, 249, 251,
            164, 33, 213, 159, 101, 21, 38, 47, 211, 3, 22, 175, 251, 252
        ]
    );
    assert_eq!(verify_d1c_descriptor(ORIGINAL, &mut g, &c).unwrap(), 1);
    for n in 0..ORIGINAL.len() {
        assert!(
            verify_d1c_descriptor(&ORIGINAL[..n], &mut g, &c).is_err(),
            "strict prefix {n}"
        );
    }
    let mut data = ORIGINAL.to_vec();
    data.push(0);
    assert!(verify_d1c_descriptor(&data, &mut g, &c).is_err());
    let mut overlong = vec![8, 0xe8, 0];
    overlong.extend_from_slice(&ORIGINAL[2..]);
    assert!(verify_d1c_descriptor(&overlong, &mut g, &c).is_err());
    let mut corrupt = ORIGINAL.to_vec();
    corrupt[2] = 0xff;
    assert!(verify_d1c_descriptor(&corrupt, &mut g, &c).is_err());
    c.store(true, Ordering::Release);
    assert!(verify_d1c_descriptor(ORIGINAL, &mut g, &c).is_err());
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
