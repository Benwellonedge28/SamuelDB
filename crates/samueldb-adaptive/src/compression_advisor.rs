//! Exact measured payload/framing/dictionary total and independent parity evidence.
use crate::{exhausted, invalid, Context, Eligibility, Evidence, Id, Scope};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Dictionary {
    pub id: Id,
    pub bytes: u64,
    pub retained: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct Sample<'p> {
    pub scope: Scope,
    pub id: Id,
    pub stratum: Id,
    pub payload: u64,
    pub frame: u64,
    pub dictionary: Option<Dictionary>,
    pub decoded: Option<&'p [u8]>,
    pub retained_reader: Option<&'p [u8]>,
    pub completed: bool,
    pub work: u64,
    pub peak: u64,
}
#[derive(Clone, Copy)]
pub(crate) struct Expected<'p> {
    pub id: Id,
    pub stratum: Id,
    pub logical: &'p [u8],
}
#[derive(Clone, Copy)]
pub(crate) struct Constraints {
    pub scope: Scope,
    pub max_work: u128,
    pub max_peak: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Saving {
    pub baseline: u128,
    pub candidate: u128,
    pub saving: Option<u128>,
    pub eligibility: Eligibility,
}
fn totals<'a>(
    c: &Context<'_, 'a>,
    expected: &[Expected<'_>],
    samples: &[Sample<'_>],
    limit: Constraints,
    input: &mut u64,
    g: &mut RequestGrant<'a>,
) -> Result<Evidence<(u128, bool)>> {
    if samples.len() != expected.len() || expected.is_empty() {
        c.advice(g)?;
        return Ok(Evidence::Unknown);
    }
    let mut total = 0u128;
    let mut work = 0u128;
    let mut within = true;
    let mut complete = true;
    for (i, (e, s)) in expected.iter().zip(samples).enumerate() {
        c.check(s.scope, g)?;
        if e.id == [0; 16] || e.stratum == [0; 16] || e.id != s.id || e.stratum != s.stratum {
            return Err(invalid());
        }
        for prev in &expected[..i] {
            c.check(c.scope(), g)?;
            if prev.id == e.id {
                return Err(invalid());
            }
        }
        complete &= s.completed;
        *input = crate::input_total(&[*input, crate::units(e.logical.len())?], g)?;
        for observed in [s.decoded, s.retained_reader] {
            if let Some(bytes) = observed {
                *input = crate::input_total(&[*input, crate::units(bytes.len())?], g)?;
                g.consume_work(crate::units(bytes.len().min(e.logical.len()))?)?;
                complete &= bytes == e.logical;
            } else {
                complete = false;
            }
        }
        within &= s.peak <= limit.max_peak;
        work = work.checked_add(u128::from(s.work)).ok_or_else(exhausted)?;
        total = total
            .checked_add(u128::from(s.payload) + u128::from(s.frame))
            .ok_or_else(exhausted)?;
        if let Some(dict) = s.dictionary {
            if dict.id == [0; 16] {
                return Err(invalid());
            }
            complete &= dict.retained;
            let mut seen = false;
            for old in &samples[..i] {
                c.check(old.scope, g)?;
                if let Some(d) = old.dictionary {
                    if d.id == dict.id {
                        if d != dict {
                            return Err(invalid());
                        }
                        seen = true;
                    }
                }
            }
            if !seen {
                total = total
                    .checked_add(u128::from(dict.bytes))
                    .ok_or_else(exhausted)?;
            }
        }
    }
    c.advice(g)?;
    Ok(if complete {
        Evidence::Qualified((total, within && work <= limit.max_work))
    } else {
        Evidence::Unknown
    })
}
pub(crate) fn advise<'a>(
    c: &Context<'_, 'a>,
    expected: &[Expected<'_>],
    base: &[Sample<'_>],
    candidate: &[Sample<'_>],
    limit: Constraints,
    g: &mut RequestGrant<'a>,
) -> Result<Evidence<Saving>> {
    c.advice(g)?;
    c.check(limit.scope, g)?;
    let mut input = crate::input_total(
        &[
            crate::input_bytes::<Expected<'_>>(expected.len())?,
            crate::input_bytes::<Sample<'_>>(base.len())?,
            crate::input_bytes::<Sample<'_>>(candidate.len())?,
        ],
        g,
    )?;
    let b = totals(c, expected, base, limit, &mut input, g)?;
    let a = totals(c, expected, candidate, limit, &mut input, g)?;
    let (Evidence::Qualified((baseline, b_ok)), Evidence::Qualified((candidate, c_ok))) = (b, a)
    else {
        c.advice(g)?;
        return Ok(Evidence::Unknown);
    };
    c.advice(g)?;
    Ok(Evidence::Qualified(Saving {
        baseline,
        candidate,
        saving: baseline.checked_sub(candidate).filter(|v| *v > 0),
        eligibility: if b_ok && c_ok && baseline > candidate {
            Eligibility::Eligible
        } else {
            Eligibility::Retain
        },
    }))
}
