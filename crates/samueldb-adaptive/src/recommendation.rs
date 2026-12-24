//! Immutable advice result separates measured and projected quantities; no effect.
use crate::{denied, invalid, Context, Eligibility, Evidence, Id, Scope};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Index,
    Cache,
    Compression,
    Storage,
    Partition,
    Canary,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Measurement {
    pub scope: Scope,
    pub basis: Id,
    pub value: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Candidate {
    Measured(Measurement),
    Estimated(Measurement),
}
#[derive(Clone, Copy)]
pub(crate) struct Validation {
    pub scope: Scope,
    pub basis: Id,
    pub complete: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Advisory {
    pub id: Id,
    pub kind: Kind,
    pub baseline: Measurement,
    pub candidate: Candidate,
    pub delta: i128,
    pub eligibility: Eligibility,
    pub no_change: u64,
}
pub(crate) fn form<'a>(
    c: &Context<'_, 'a>,
    id: Id,
    kind: Kind,
    baseline: Measurement,
    candidate: Candidate,
    validation: Validation,
    g: &mut RequestGrant<'a>,
) -> Result<Evidence<Advisory>> {
    c.advice(g)?;
    c.check(baseline.scope, g)?;
    let m = match candidate {
        Candidate::Measured(v) | Candidate::Estimated(v) => v,
    };
    c.check(m.scope, g)?;
    c.check(validation.scope, g)?;
    if id == [0; 16] || baseline.basis == [0; 16] {
        return Err(invalid());
    }
    if m.basis != baseline.basis || validation.basis != baseline.basis {
        return Err(denied());
    }
    if !validation.complete {
        c.advice(g)?;
        return Ok(Evidence::Unknown);
    }
    let delta = i128::from(baseline.value) - i128::from(m.value);
    c.advice(g)?;
    Ok(Evidence::Qualified(Advisory {
        id,
        kind,
        baseline,
        candidate,
        delta,
        eligibility: if delta > 0 {
            Eligibility::Eligible
        } else {
            Eligibility::Retain
        },
        no_change: baseline.value,
    }))
}
impl Advisory {
    pub(crate) fn revalidate<'a>(
        &self,
        c: &Context<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        c.advice(g)?;
        c.check(self.baseline.scope, g)
    }
}
#[cfg(test)]
#[test]
fn al06_estimate_never_relabels_actual() {
    let a = crate::fixture::run(1, |c, g| {
        let b = Measurement {
            scope: c.scope(),
            basis: crate::fixture::id(8),
            value: 100,
        };
        let Evidence::Qualified(a) = form(
            c,
            crate::fixture::id(9),
            Kind::Storage,
            b,
            Candidate::Estimated(Measurement { value: 80, ..b }),
            Validation {
                scope: c.scope(),
                basis: b.basis,
                complete: true,
            },
            g,
        )
        .unwrap() else {
            panic!()
        };
        assert_eq!(a.delta, 20);
        assert_eq!(a.baseline.value, 100);
        a
    });
    crate::fixture::run(2, |c, g| assert!(a.revalidate(c, g).is_err()));
}
