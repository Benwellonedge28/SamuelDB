//! Offline whole-row synthetic compatibility worksheet, never a driver session.
#![forbid(unsafe_code)]
use samueldb_error::{ErrorCode, Result};
use samueldb_protocol::{choose_fixture_bundle, Bundle, FeatureKey, Offer, Selection, Version};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

const V0: Version = Version { major: 1, minor: 0 };
const V1: Version = Version { major: 1, minor: 1 };
const V2: Version = Version { major: 1, minor: 2 };
const F7: FeatureKey = FeatureKey(7);
const F8: FeatureKey = FeatureKey(8);
const F9: FeatureKey = FeatureKey(9);
const LOCAL: Offer<'static> = Offer {
    lo: V0,
    hi: V2,
    max_payload: 80,
    required: &[F7],
    optional: &[F8, F9],
};
const PEER: Offer<'static> = Offer {
    lo: V0,
    hi: V2,
    max_payload: 64,
    required: &[F8],
    optional: &[F7, F9],
};
const ROWS: [Bundle<'static>; 3] = [
    Bundle {
        version: V0,
        features: &[F7, F8],
        max_payload: 96,
    },
    Bundle {
        version: V1,
        features: &[F7, F8, F9],
        max_payload: 40,
    },
    Bundle {
        version: V2,
        features: &[F7],
        max_payload: 128,
    },
];

fn observe<'a>(rows: &'a [Bundle<'a>], work: u64) -> (Result<Selection<'a>>, u64) {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, work);
    let ledger = ResourceLedger::new(q);
    let mut grant = ledger.admit(Estimate::known(q)).unwrap();
    let result = choose_fixture_bundle(&LOCAL, &PEER, rows, 48, &mut grant);
    grant.release_checked().unwrap();
    let snap = ledger.snapshot().unwrap();
    assert_eq!(snap.held(), Quantities::ZERO);
    (result, snap.consumed().get(Dimension::WorkUnits))
}

#[test]
fn wi04_exact_eligible_whole_row_and_independent_work() {
    // Independent frozen worksheet: row 0 eligible cap48, row 1 eligible
    // cap40, row 2 lacks required feature 8. Greatest eligible version is 1.1.
    let (result, work) = observe(&ROWS, 68);
    let chosen = result.unwrap();
    assert_eq!(
        (chosen.index(), chosen.version(), chosen.payload_cap()),
        (1, V1, 40)
    );
    assert_eq!(chosen.features(), &[F7, F8, F9]);
    assert!(core::ptr::eq(
        chosen.features().as_ptr(),
        ROWS[1].features.as_ptr()
    ));
    assert_eq!(work, 68);
    let (result, work) = observe(&ROWS, 58);
    assert_eq!(result.unwrap_err().code(), ErrorCode::ResourceExhausted);
    assert_eq!(work, 58);
    let separate = [
        Bundle {
            features: &[F7],
            ..ROWS[0]
        },
        Bundle {
            features: &[F8],
            ..ROWS[1]
        },
    ];
    assert_eq!(
        observe(&separate, 100).0.unwrap_err().code(),
        ErrorCode::Unsupported
    );
    assert_eq!(
        observe(&[ROWS[1], ROWS[0]], 100).0.unwrap_err().code(),
        ErrorCode::InvalidValue
    );
}
