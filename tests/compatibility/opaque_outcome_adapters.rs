//! Private CLIENT-EXCHANGE0 original identity matching; no live receipt or submit.
use super::*;
use samueldb_error::ErrorCode;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

const ORIGINAL: Original = Original {
    scope: [0x11; 16],
    key: [0x22; 16],
    digest: [0x33; 32],
    owner: [0x44; 16],
};
const EVIDENCE: ResolutionEvidence = ResolutionEvidence {
    original: ORIGINAL,
    permitted: true,
    outcome: Outcome::Known(Decision::Committed),
};

fn observe(evidence: ResolutionEvidence, work: u64) -> Result<Resolution> {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, work);
    let ledger = ResourceLedger::new(q);
    let mut g = ledger.admit(Estimate::known(q)).unwrap();
    let response = resolve_original(ORIGINAL, evidence, &mut g);
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    response
}

#[test]
fn ce004_exact_original_only_non_disclosure_and_no_new_effect() {
    assert_eq!(
        observe(EVIDENCE, 100).unwrap(),
        Resolution::Known(Decision::Committed)
    );
    assert_eq!(
        observe(
            ResolutionEvidence {
                outcome: Outcome::Known(Decision::Aborted),
                ..EVIDENCE
            },
            100
        )
        .unwrap(),
        Resolution::Known(Decision::Aborted)
    );
    assert_eq!(
        observe(
            ResolutionEvidence {
                outcome: Outcome::Unknown,
                ..EVIDENCE
            },
            100
        )
        .unwrap(),
        Resolution::Unknown
    );
    let changed_digest = Original {
        digest: [0x34; 32],
        ..ORIGINAL
    };
    assert_eq!(
        observe(
            ResolutionEvidence {
                original: changed_digest,
                ..EVIDENCE
            },
            100
        )
        .unwrap(),
        Resolution::Conflict
    );
    for original in [
        Original {
            scope: [0x12; 16],
            ..changed_digest
        },
        Original {
            owner: [0x45; 16],
            ..changed_digest
        },
        Original {
            key: [0x23; 16],
            ..changed_digest
        },
    ] {
        assert_eq!(
            observe(
                ResolutionEvidence {
                    original,
                    ..EVIDENCE
                },
                100
            )
            .unwrap(),
            Resolution::Nondisclosing
        );
    }
    assert_eq!(
        observe(
            ResolutionEvidence {
                permitted: false,
                original: changed_digest,
                ..EVIDENCE
            },
            100
        )
        .unwrap(),
        Resolution::Nondisclosing
    );
    assert_eq!(
        observe(EVIDENCE, 0).unwrap_err().code(),
        ErrorCode::ResourceExhausted
    );
    // The selected owner entry is a pure comparison and returns only the four
    // original-resolution states. No submit or provider capability is passed.
    assert_eq!(EVIDENCE.original, ORIGINAL);
}
