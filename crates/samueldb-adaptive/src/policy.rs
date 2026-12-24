//! Synthetic scoped report disclosure and read-only advisory permission only.
use crate::{denied, invalid, Context, Eligibility, Id, Scope};
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub(crate) struct Snapshot {
    scope: Scope,
    pub(crate) report: bool,
    pub(crate) advice: bool,
    revoked: AtomicBool,
}
impl Snapshot {
    pub(crate) fn new(scope: Scope, report: bool, advice: bool) -> Self {
        Self {
            scope,
            report,
            advice,
            revoked: AtomicBool::new(false),
        }
    }
    pub(crate) fn current(&self, scope: Scope) -> bool {
        self.scope == scope && (self.report || self.advice) && !self.revoked.load(Ordering::Acquire)
    }
    pub(crate) fn revoke(&self) {
        self.revoked.store(true, Ordering::Release);
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Population {
    pub bucket: Id,
    pub count: Option<u64>,
    pub complete: bool,
}
pub(crate) fn report<'a>(
    c: &Context<'_, 'a>,
    expected: &[Id],
    populations: &[Population],
    floor: u64,
    g: &mut RequestGrant<'a>,
) -> Result<Eligibility> {
    c.check(c.scope(), g)?;
    if !c.report() {
        return Err(denied());
    }
    crate::input_total(
        &[
            crate::input_bytes::<Id>(expected.len())?,
            crate::input_bytes::<Population>(populations.len())?,
        ],
        g,
    )?;
    if floor == 0 {
        return Err(invalid());
    }
    let mut allowed = !expected.is_empty() && expected.len() == populations.len();
    for (i, e) in expected.iter().enumerate() {
        c.check(c.scope(), g)?;
        for prior in &expected[..i] {
            g.consume_work(1)?;
            if prior == e {
                return Err(invalid());
            }
        }
        let mut count = 0;
        for p in populations {
            c.check(c.scope(), g)?;
            if p.bucket == *e {
                count += 1;
                allowed &= p.complete && p.count.is_some_and(|n| n >= floor);
            }
        }
        allowed &= count == 1;
    }
    c.check(c.scope(), g)?;
    Ok(if allowed {
        Eligibility::Eligible
    } else {
        Eligibility::Unknown
    })
}
#[cfg(test)]
#[test]
fn al05_suppression_indistinguishable() {
    crate::fixture::run(1, |c, g| {
        let ids = [crate::fixture::id(8), crate::fixture::id(9)];
        let mut p = [
            Population {
                bucket: ids[0],
                count: Some(20),
                complete: true,
            },
            Population {
                bucket: ids[1],
                count: Some(2),
                complete: true,
            },
        ];
        assert_eq!(report(c, &ids, &p, 5, g).unwrap(), Eligibility::Unknown);
        p[1].count = Some(3);
        assert_eq!(report(c, &ids, &p, 5, g).unwrap(), Eligibility::Unknown);
        p[1].count = Some(5);
        assert_eq!(report(c, &ids, &p, 5, g).unwrap(), Eligibility::Eligible);
    });
}
