//! TIME-RESOLVE1 exact synthetic local coordinate/UTC candidate resolution.
//! No ambient clock, zone, actual tzdb import, recurrence or public Instant.
use core::cmp::Ordering;
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
use samueldb_numeric::{integer_cmp, integer_sub, BigInt};
type Id = [u8; 16];
#[derive(Clone, Copy, PartialEq, Eq)]
struct RuleIdentity {
    source: Id,
    zone: Id,
    chronology: Id,
    epoch: Id,
    precision: Id,
    edition: u64,
}
struct Row<'s, 'a> {
    start: &'s BigInt<'a>,
    end: &'s BigInt<'a>,
    offset: &'s BigInt<'a>,
}
struct Table<'s, 'a> {
    identity: RuleIdentity,
    rows: &'s [Row<'s, 'a>],
    min: &'s BigInt<'a>,
    max: &'s BigInt<'a>,
}
struct Candidate<'a> {
    utc: BigInt<'a>,
    offset: BigInt<'a>,
}
impl Candidate<'_> {
    fn release_checked(self) -> Result<()> {
        self.utc
            .release_checked()
            .and(self.offset.release_checked())
    }
}
type Candidates<'a> = ChargedBuffer<'a, Vec<Candidate<'a>>>;
fn dispose(mut v: Candidates<'_>) -> Result<()> {
    let mut r = Ok(());
    while let Some(c) = v.swap_remove_owned(0) {
        r = r.and(c.release_checked())
    }
    r.and(v.release_checked())
}
#[allow(clippy::large_enum_variant)] // exact inline private result; no uncharged Box
enum Resolution<'s, 'a> {
    IncompleteRules,
    Gap,
    Ambiguous(Candidates<'a>),
    Resolved {
        identity: RuleIdentity,
        local: BigInt<'a>,
        chosen: usize,
        evidence: Candidates<'a>,
        table: &'s Table<'s, 'a>,
    },
}
impl Resolution<'_, '_> {
    fn release_checked(self) -> Result<()> {
        match self {
            Self::IncompleteRules | Self::Gap => Ok(()),
            Self::Ambiguous(c) => dispose(c),
            Self::Resolved {
                local, evidence, ..
            } => local.release_checked().and(dispose(evidence)),
        }
    }
}
fn resolve<'s, 'a>(
    table: &'s Table<'s, 'a>,
    expected: RuleIdentity,
    local: &BigInt<'_>,
    choice: Option<&BigInt<'_>>,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<Resolution<'s, 'a>> {
    ck()?;
    g.consume_work(1)?;
    if table.identity != expected
        || expected.edition == 0
        || [
            expected.source,
            expected.zone,
            expected.chronology,
            expected.epoch,
            expected.precision,
        ]
        .contains(&[0; 16])
    {
        return Err(crate::invalid());
    }
    if table.rows.is_empty() || integer_cmp(table.min, table.max, g)? == Ordering::Greater {
        return Err(crate::invalid());
    }
    for (i, row) in table.rows.iter().enumerate() {
        ck()?;
        if integer_cmp(row.start, row.end, g)? != Ordering::Less
            || integer_cmp(row.offset, table.min, g)? == Ordering::Less
            || integer_cmp(row.offset, table.max, g)? == Ordering::Greater
            || (i > 0 && integer_cmp(table.rows[i - 1].end, row.start, g)? != Ordering::Equal)
        {
            return Err(crate::invalid());
        }
    }
    let lower = integer_sub(local, table.max, g)?;
    let upper = match integer_sub(local, table.min, g) {
        Ok(v) => v,
        Err(e) => {
            lower.release_checked()?;
            return Err(e);
        }
    };
    let coverage = (|| {
        Ok(
            integer_cmp(&lower, table.rows[0].start, g)? != Ordering::Less
                && integer_cmp(&upper, table.rows.last().ok_or_else(crate::invalid)?.end, g)?
                    == Ordering::Less,
        )
    })();
    lower.release_checked().and(upper.release_checked())?;
    if !coverage? {
        ck()?;
        return Ok(Resolution::IncompleteRules);
    }
    let mut candidates = g.try_retained_vector::<Candidate<'a>>(crate::units(table.rows.len())?)?;
    let staging = (|| {
        for row in table.rows {
            ck()?;
            let u = integer_sub(local, row.offset, g)?;
            let included = (|| {
                Ok(integer_cmp(&u, row.start, g)? != Ordering::Less
                    && integer_cmp(&u, row.end, g)? == Ordering::Less)
            })();
            let included = match included {
                Ok(v) => v,
                Err(e) => {
                    u.release_checked()?;
                    return Err(e);
                }
            };
            if !included {
                u.release_checked()?;
                continue;
            }
            let offset = match row.offset.copy_charged(g) {
                Ok(v) => v,
                Err(e) => {
                    u.release_checked()?;
                    return Err(e);
                }
            };
            // Complete rows are disjoint ordered UTC intervals, so candidate UTC
            // order is strictly increasing without an additional arbitrary cap/sort.
            if let Some(last) = candidates.as_slice().last() {
                if integer_cmp(&last.utc, &u, g)? != Ordering::Less {
                    u.release_checked().and(offset.release_checked())?;
                    return Err(crate::invalid());
                }
            }
            if let Err(v) = candidates.try_push_owned(Candidate { utc: u, offset }) {
                v.release_checked()?;
                return Err(crate::exhausted());
            }
        }
        ck()
    })();
    if let Err(e) = staging {
        dispose(candidates)?;
        return Err(e);
    }
    if candidates.as_slice().is_empty() {
        dispose(candidates)?;
        return Ok(Resolution::Gap);
    }
    let chosen = if let Some(choice) = choice {
        let mut found = None;
        for (i, c) in candidates.as_slice().iter().enumerate() {
            if integer_cmp(&c.utc, choice, g)? == Ordering::Equal {
                found = Some(i)
            }
        }
        match found {
            Some(i) => i,
            None => {
                dispose(candidates)?;
                return Err(crate::invalid());
            }
        }
    } else if candidates.as_slice().len() == 1 {
        0
    } else {
        return Ok(Resolution::Ambiguous(candidates));
    };
    let local = match local.copy_charged(g) {
        Ok(v) => v,
        Err(e) => {
            dispose(candidates)?;
            return Err(e);
        }
    };
    if let Err(e) = ck() {
        local.release_checked().and(dispose(candidates))?;
        return Err(e);
    }
    Ok(Resolution::Resolved {
        identity: expected,
        local,
        chosen,
        evidence: candidates,
        table,
    })
}
