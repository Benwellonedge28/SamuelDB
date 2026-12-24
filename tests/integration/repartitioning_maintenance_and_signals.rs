//! Approved private partition and joint resource advisory child.
use crate::{fixture, intelligence as i, partition_advisor as p, Eligibility};
#[test]
fn al11_complete_partition_coverage() {
    fixture::run(1, |c, g| {
        let cmp = fixture::id(8);
        let old = p::Extent { start: 0, end: 10 };
        let a = p::Placement {
            scope: c.scope(),
            extent: p::Extent { start: 0, end: 4 },
            owner: fixture::id(9),
            comparator: cmp,
            residency: Some(true),
            durability: Some(true),
            peak: Some(3),
        };
        let mut b = p::Placement {
            extent: p::Extent { start: 4, end: 10 },
            owner: fixture::id(10),
            ..a
        };
        assert_eq!(
            p::advise(c, old, cmp, &[a, b], true, Some(6), g).unwrap(),
            Eligibility::Eligible
        );
        b.extent.start = 5;
        assert!(p::advise(c, old, cmp, &[a, b], true, Some(6), g).is_err());
        b.extent.start = 3;
        assert!(p::advise(c, old, cmp, &[a, b], true, Some(6), g).is_err());
        b.extent.start = 4;
        b.residency = Some(false);
        assert_eq!(
            p::advise(c, old, cmp, &[a, b], true, Some(6), g).unwrap(),
            Eligibility::Retain
        );
    });
}
#[test]
fn al14_exact_joint_peak_and_duplicates() {
    fixture::run(1, |c, g| {
        let a = i::Member {
            scope: c.scope(),
            id: fixture::id(10),
            basis: fixture::id(8),
            claim: fixture::id(12),
            peak: Some(7),
            eligibility: Eligibility::Eligible,
            no_change: 100,
        };
        let mut b = i::Member {
            id: fixture::id(9),
            claim: fixture::id(13),
            peak: Some(6),
            ..a
        };
        let result = i::combine(c, &[a, b, a], Some(10), g).unwrap();
        assert_eq!(result.joint, Eligibility::Retain);
        assert_eq!(result.members.as_slice(), &[b, a]);
        result.release_checked().unwrap();
        let result = i::combine(c, &[a, b], Some(13), g).unwrap();
        assert_eq!(result.joint, Eligibility::Eligible);
        result.release_checked().unwrap();
        b.id = a.id;
        assert!(i::combine(c, &[a, b], Some(13), g).is_err());
    });
}
