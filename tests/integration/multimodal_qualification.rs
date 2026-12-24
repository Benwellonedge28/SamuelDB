use crate::fixture_verification::with_fixture;
use samueldb_core::RequestGrant;
use std::sync::atomic::AtomicBool;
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
fn test(g: &mut RequestGrant<'_>, c: &AtomicBool) {
    use crate::media::*;
    let (scope, range, range2) = media_ranges(g, c);
    let prior = ReviewBasis {
        scope,
        decision: id(20),
        source: range,
        derived: id(9),
        generation: 1,
        state: ReviewState::Proposed,
    };
    assert_eq!(
        review_candidate(
            prior,
            ReviewInput {
                basis: prior,
                target: ReviewState::Accepted
            },
            g,
            c
        )
        .unwrap()
        .proposal()
        .target,
        ReviewState::Accepted
    );
    assert!(review_candidate(
        prior,
        ReviewInput {
            basis: ReviewBasis {
                source: range2,
                ..prior
            },
            target: ReviewState::Accepted
        },
        g,
        c
    )
    .is_err());
    let accepted = ReviewBasis {
        state: ReviewState::Accepted,
        ..prior
    };
    assert!(review_candidate(
        accepted,
        ReviewInput {
            basis: accepted,
            target: ReviewState::Retracted
        },
        g,
        c
    )
    .is_ok());
}
#[test]
fn actual_registered_model_fixture() {
    with_fixture(|g, c, _| test(g, c));
}
