//! Read-only exact paired canary eligibility; no trial or promotion dispatch.
use crate::{invalid, sort_exact, units, Context, Eligibility, Id, Ratio, Scope};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
pub(crate) struct Pair<'p> {
    pub id: Id,
    pub stratum: Id,
    pub ordinal: u64,
    pub semantic: &'p [u8],
    pub effects: &'p [u8],
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Baseline,
    Candidate,
}
#[derive(Clone, Copy)]
pub(crate) struct Outcome<'p> {
    pub scope: Scope,
    pub id: Id,
    pub stratum: Id,
    pub side: Side,
    pub first: bool,
    pub time: Option<u64>,
    pub success: bool,
    pub semantic: &'p [u8],
    pub effects: &'p [u8],
}
#[derive(Clone, Copy)]
pub(crate) struct Threshold {
    pub scope: Scope,
    pub percentile: u64,
    pub ratio: Ratio,
    pub absolute_when_zero: Option<u64>,
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn evaluate<'a>(
    c: &Context<'_, 'a>,
    strata: &[Id],
    expected: &[Pair<'_>],
    base: &[Outcome<'_>],
    candidate: &[Outcome<'_>],
    t: Threshold,
    g: &mut RequestGrant<'a>,
) -> Result<Eligibility> {
    c.advice(g)?;
    c.check(t.scope, g)?;
    let mut input = crate::input_total(
        &[
            crate::input_bytes::<Id>(strata.len())?,
            crate::input_bytes::<Pair<'_>>(expected.len())?,
            crate::input_bytes::<Outcome<'_>>(base.len())?,
            crate::input_bytes::<Outcome<'_>>(candidate.len())?,
        ],
        g,
    )?;
    if t.percentile == 0 || t.percentile > 100 {
        return Err(invalid());
    }
    if strata.is_empty()
        || expected.is_empty()
        || base.len() != expected.len()
        || candidate.len() != expected.len()
    {
        c.advice(g)?;
        return Ok(Eligibility::Unknown);
    }
    let mut eligible = true;
    let mut complete = true;
    for (i, p) in expected.iter().enumerate() {
        c.check(c.scope(), g)?;
        let mut found_stratum = false;
        for s in strata {
            c.check(c.scope(), g)?;
            found_stratum |= *s == p.stratum;
        }
        if !found_stratum || p.id == [0; 16] || p.stratum == [0; 16] {
            return Err(invalid());
        }
        let mut ordinal = 0u64;
        for prev in &expected[..i] {
            c.check(c.scope(), g)?;
            if prev.id == p.id {
                return Err(invalid());
            }
            if prev.stratum == p.stratum {
                ordinal = ordinal.checked_add(1).ok_or_else(crate::exhausted)?;
            }
        }
        if ordinal != p.ordinal {
            return Err(invalid());
        }
        let a = base[i];
        let b = candidate[i];
        c.check(a.scope, g)?;
        c.check(b.scope, g)?;
        if a.id != p.id
            || b.id != p.id
            || a.stratum != p.stratum
            || b.stratum != p.stratum
            || a.side != Side::Baseline
            || b.side != Side::Candidate
            || a.first != (p.ordinal % 2 == 0)
            || b.first == a.first
        {
            return Err(invalid());
        }
        for bytes in [
            a.semantic, b.semantic, a.effects, b.effects, p.semantic, p.effects,
        ] {
            input = crate::input_total(&[input, units(bytes.len())?], g)?;
            g.consume_work(units(bytes.len())?)?;
        }
        eligible &= a.semantic == p.semantic
            && b.semantic == p.semantic
            && a.effects == p.effects
            && b.effects == p.effects;
        complete &= a.success && b.success && a.time.is_some() && b.time.is_some();
    }
    if !complete {
        c.advice(g)?;
        return Ok(Eligibility::Unknown);
    }
    if !eligible {
        c.advice(g)?;
        return Ok(Eligibility::Retain);
    }
    for (i, s) in strata.iter().enumerate() {
        c.check(c.scope(), g)?;
        for old in &strata[..i] {
            c.check(c.scope(), g)?;
            if old == s {
                return Err(invalid());
            }
        }
        let mut n = 0u64;
        for p in expected {
            c.check(c.scope(), g)?;
            if p.stratum == *s {
                n = n.checked_add(1).ok_or_else(crate::exhausted)?;
            }
        }
        if n == 0 {
            c.advice(g)?;
            return Ok(Eligibility::Unknown);
        }
        let mut a = g.try_retained_vector::<u64>(n)?;
        let mut b = match g.try_retained_vector::<u64>(n) {
            Ok(v) => v,
            Err(e) => {
                a.release_checked()?;
                return Err(e);
            }
        };
        let result = (|| -> Result<bool> {
            for (j, p) in expected.iter().enumerate() {
                c.check(c.scope(), g)?;
                if p.stratum == *s {
                    a.try_push(base[j].time.ok_or_else(invalid)?)?;
                    b.try_push(candidate[j].time.ok_or_else(invalid)?)?;
                }
            }
            sort_exact(a.as_mut_slice(), c, g)?;
            sort_exact(b.as_mut_slice(), c, g)?;
            let rank = Ratio::probability(t.percentile, 100)?.rank(n)?;
            let x = a.as_slice()[rank];
            let y = b.as_slice()[rank];
            let (num, den) = t.ratio.parts();
            Ok(if x == 0 {
                y <= t.absolute_when_zero.unwrap_or(0)
            } else {
                u128::from(y) * u128::from(den) <= u128::from(x) * u128::from(num)
            })
        })();
        let release = a.release_checked().and(b.release_checked());
        eligible &= result.and_then(|v| release.map(|()| v))?;
    }
    c.advice(g)?;
    Ok(if eligible {
        Eligibility::Eligible
    } else {
        Eligibility::Retain
    })
}
