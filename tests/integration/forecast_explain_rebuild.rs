//! Approved private prediction child; independent sorted residual oracle.
use super::*;
use crate::{fixture, Evidence, Ratio};
#[test]
fn al03_exact_residual_intervals_and_missing() {
    fixture::run(5, |c, g| {
        let mut buckets = core::array::from_fn::<_, 6, _>(|i| Bucket {
            scope: fixture::scope((i + 1) as u64),
            value: Some([10, 8, 7, 11, 20, 30][i]),
            complete: true,
        });
        let mut oracle = [-2i128, -1, 4, 9];
        oracle.sort_unstable();
        let lo = Ratio::probability(1, 4).unwrap();
        let hi = Ratio::probability(3, 4).unwrap();
        assert_eq!(
            forecast(c, &buckets, 1, 5, 1, 1, 4, lo, hi, g).unwrap(),
            Evidence::Qualified(Forecast {
                point: 20,
                interval: Some((20 + oracle[0], 20 + oracle[2])),
                cut: 5
            })
        );
        buckets[2].value = None;
        assert_eq!(
            forecast(c, &buckets, 1, 5, 1, 1, 4, lo, hi, g).unwrap(),
            Evidence::Unknown
        );
        buckets[2].value = Some(7);
        assert_eq!(
            forecast(c, &buckets, 1, 5, 1, 1, 5, lo, hi, g).unwrap(),
            Evidence::Qualified(Forecast {
                point: 20,
                interval: None,
                cut: 5
            })
        );
        assert!(forecast(c, &buckets, 1, 5, 1, 2, 4, lo, hi, g).is_err());
    });
}
