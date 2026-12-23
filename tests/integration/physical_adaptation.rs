//! Approved private physical advisory fixture; no cache/codec mutation.
use crate::{cache_advisor as cache, compression_advisor as codec, fixture, Eligibility, Evidence};
#[test]
fn al08_exact_reuse_and_pinned_footprint() {
    fixture::run(1, |c, g| {
        let a = fixture::id(8);
        let b = fixture::id(9);
        let mut trace = [a, b, a].map(|id| cache::Touch {
            scope: c.scope(),
            id,
        });
        let Evidence::Qualified(r) = cache::locality(c, &trace, &[0, 1], true, g).unwrap() else {
            panic!()
        };
        assert_eq!((r.unknown, r.counts.as_slice()), (2, &[0, 1, 0][..]));
        r.release_checked().unwrap();
        trace[1].scope.tenant = fixture::id(10);
        assert!(cache::locality(c, &trace, &[0, 1], true, g).is_err());
        let base = cache::Cohort {
            scope: c.scope(),
            complete: true,
            hits: 3,
            misses: 7,
            bypass: 2,
        };
        let candidate = cache::Cohort {
            hits: 6,
            misses: 4,
            ..base
        };
        let plan = cache::Resize {
            scope: c.scope(),
            pinned: Some(80),
            target: Some(70),
            peak: Some(90),
            available: Some(100),
        };
        assert_eq!(
            cache::resize(c, base, candidate, plan, g).unwrap(),
            Eligibility::Retain
        );
        assert_eq!(
            cache::resize(
                c,
                base,
                candidate,
                cache::Resize {
                    target: Some(90),
                    ..plan
                },
                g
            )
            .unwrap(),
            Eligibility::Eligible
        );
    });
}
#[test]
fn al09_complete_codec_totals() {
    fixture::run(1, |c, g| {
        let id = fixture::id(8);
        let stratum = fixture::id(9);
        let expected = [codec::Expected {
            id,
            stratum,
            logical: b"exact",
        }];
        let b = codec::Sample {
            scope: c.scope(),
            id,
            stratum,
            payload: 100,
            frame: 10,
            dictionary: None,
            decoded: Some(b"exact"),
            retained_reader: Some(b"exact"),
            completed: true,
            work: 5,
            peak: 4,
        };
        let mut a = codec::Sample {
            payload: 60,
            frame: 25,
            dictionary: Some(codec::Dictionary {
                id: fixture::id(10),
                bytes: 20,
                retained: true,
            }),
            ..b
        };
        let limit = codec::Constraints {
            scope: c.scope(),
            max_work: 10,
            max_peak: 10,
        };
        let Evidence::Qualified(r) = codec::advise(c, &expected, &[b], &[a], limit, g).unwrap()
        else {
            panic!()
        };
        assert_eq!(
            (r.baseline, r.candidate, r.saving, r.eligibility),
            (110, 105, Some(5), Eligibility::Eligible)
        );
        a.dictionary.as_mut().unwrap().bytes = 30;
        let Evidence::Qualified(r) = codec::advise(c, &expected, &[b], &[a], limit, g).unwrap()
        else {
            panic!()
        };
        assert_eq!(
            (r.candidate, r.saving, r.eligibility),
            (115, None, Eligibility::Retain)
        );
        a.decoded = Some(b"wrong");
        assert_eq!(
            codec::advise(c, &expected, &[b], &[a], limit, g).unwrap(),
            Evidence::Unknown
        );
        assert_eq!(
            codec::advise(c, &expected, &[b], &[], limit, g).unwrap(),
            Evidence::Unknown
        );
    });
}
