//! Exact counted population/metric coverage; no survivor denominator.
use crate::{
    exhausted, invalid,
    observation::{Observed, Slot, Window},
    units, Context, Ratio, Scope,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Summary {
    pub scope: Scope,
    pub expected: u64,
    pub observed: u64,
    pub success: u64,
    pub failure: u64,
    pub skipped: u64,
    pub missing: u64,
    pub metric_count: u64,
    pub metric_sum: u128,
    pub coverage: Option<Ratio>,
    pub success_rate: Option<Ratio>,
}
pub(crate) fn summarize<'a>(
    c: &Context<'_, 'a>,
    w: &Window<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<Summary> {
    w.current(c, g)?;
    let mut s = Summary {
        scope: w.scope,
        expected: units(w.slots().len())?,
        observed: 0,
        success: 0,
        failure: 0,
        skipped: 0,
        missing: 0,
        metric_count: 0,
        metric_sum: 0,
        coverage: None,
        success_rate: None,
    };
    fn inc(v: &mut u64) -> Result<()> {
        *v = v.checked_add(1).ok_or_else(exhausted)?;
        Ok(())
    }
    for v in w.slots() {
        w.current(c, g)?;
        match &v.state {
            Slot::Missing => inc(&mut s.missing)?,
            Slot::Received(Observed::Skipped { .. }) => inc(&mut s.skipped)?,
            Slot::Received(Observed::Terminal { success, metric }) => {
                inc(&mut s.observed)?;
                if *success {
                    inc(&mut s.success)?
                } else {
                    inc(&mut s.failure)?
                }
                if let Some(m) = metric {
                    inc(&mut s.metric_count)?;
                    s.metric_sum = s
                        .metric_sum
                        .checked_add(u128::from(*m))
                        .ok_or_else(exhausted)?;
                }
            }
        }
    }
    if u128::from(s.expected)
        != u128::from(s.observed) + u128::from(s.skipped) + u128::from(s.missing)
        || u128::from(s.observed) != u128::from(s.success) + u128::from(s.failure)
    {
        return Err(invalid());
    }
    if s.expected > 0 {
        s.coverage = Some(Ratio::probability(s.observed, s.expected)?);
        s.success_rate = Some(Ratio::probability(s.success, s.expected)?);
    }
    w.current(c, g)?;
    Ok(s)
}
#[cfg(test)]
#[test]
fn al02_counted_population() {
    crate::fixture::run(1, |c, g| {
        use crate::observation::*;
        let ids = [
            crate::fixture::id(7),
            crate::fixture::id(8),
            crate::fixture::id(9),
            crate::fixture::id(10),
            crate::fixture::id(11),
        ];
        let events = [
            Sample {
                scope: c.scope(),
                id: ids[0],
                status: Observed::Terminal {
                    success: true,
                    metric: Some(0),
                },
            },
            Sample {
                scope: c.scope(),
                id: ids[1],
                status: Observed::Terminal {
                    success: true,
                    metric: None,
                },
            },
            Sample {
                scope: c.scope(),
                id: ids[2],
                status: Observed::Terminal {
                    success: true,
                    metric: Some(4),
                },
            },
            Sample {
                scope: c.scope(),
                id: ids[3],
                status: Observed::Terminal {
                    success: false,
                    metric: Some(8),
                },
            },
        ];
        let crate::Evidence::Qualified(w) = seal(c, &ids, &events, true, g).unwrap() else {
            panic!()
        };
        let s = summarize(c, &w, g).unwrap();
        assert_eq!(s.coverage.unwrap().parts(), (4, 5));
        assert_eq!(s.success_rate.unwrap().parts(), (3, 5));
        assert_eq!((s.metric_count, s.metric_sum), (3, 12));
        w.release_checked().unwrap();
    });
}
