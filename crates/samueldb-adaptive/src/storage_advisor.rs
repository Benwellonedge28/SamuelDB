//! Conservative exact single-unit tier cost comparison and independent peak.
use crate::{Context, Eligibility, Evidence, Scope};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
pub(crate) struct Costs {
    pub scope: Scope,
    pub baseline: Option<u64>,
    pub running: Option<u64>,
    pub migration: Option<u64>,
    pub verification: Option<u64>,
    pub overlap: Option<u64>,
}
#[derive(Clone, Copy)]
pub(crate) struct Headroom {
    pub scope: Scope,
    pub hard_gates: Option<bool>,
    pub peak: Option<u64>,
    pub available: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Savings,
    Cost,
    Tie,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TierAdvice {
    pub direction: Direction,
    pub magnitude: u128,
    pub eligibility: Eligibility,
}
pub(crate) fn advise<'a>(
    c: &Context<'_, 'a>,
    cost: Costs,
    head: Headroom,
    g: &mut RequestGrant<'a>,
) -> Result<Evidence<TierAdvice>> {
    c.advice(g)?;
    c.check(cost.scope, g)?;
    c.check(head.scope, g)?;
    let (Some(b), Some(r), Some(m), Some(v), Some(o), Some(gates), Some(peak), Some(available)) = (
        cost.baseline,
        cost.running,
        cost.migration,
        cost.verification,
        cost.overlap,
        head.hard_gates,
        head.peak,
        head.available,
    ) else {
        c.advice(g)?;
        return Ok(Evidence::Unknown);
    };
    let total = u128::from(r) + u128::from(m) + u128::from(v) + u128::from(o);
    let base = u128::from(b);
    let direction = match base.cmp(&total) {
        core::cmp::Ordering::Greater => Direction::Savings,
        core::cmp::Ordering::Less => Direction::Cost,
        core::cmp::Ordering::Equal => Direction::Tie,
    };
    c.advice(g)?;
    Ok(Evidence::Qualified(TierAdvice {
        direction,
        magnitude: base.abs_diff(total),
        eligibility: if direction == Direction::Savings && gates && peak <= available {
            Eligibility::Eligible
        } else {
            Eligibility::Retain
        },
    }))
}
#[cfg(test)]
#[test]
fn al10_conservative_tier() {
    crate::fixture::run(1, |c, g| {
        let mut cost = Costs {
            scope: c.scope(),
            baseline: Some(100),
            running: Some(65),
            migration: Some(25),
            verification: Some(0),
            overlap: Some(15),
        };
        let head = Headroom {
            scope: c.scope(),
            hard_gates: Some(true),
            peak: Some(9),
            available: Some(10),
        };
        assert_eq!(
            advise(c, cost, head, g).unwrap(),
            Evidence::Qualified(TierAdvice {
                direction: Direction::Cost,
                magnitude: 5,
                eligibility: Eligibility::Retain
            })
        );
        cost.baseline = Some(120);
        cost.verification = Some(5);
        assert_eq!(
            advise(c, cost, head, g).unwrap(),
            Evidence::Qualified(TierAdvice {
                direction: Direction::Savings,
                magnitude: 10,
                eligibility: Eligibility::Eligible
            })
        );
        cost.verification = None;
        assert_eq!(advise(c, cost, head, g).unwrap(), Evidence::Unknown);
    });
}
