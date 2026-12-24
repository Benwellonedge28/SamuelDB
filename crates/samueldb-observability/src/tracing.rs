//! Synthetic close identity and independent contiguous health-interval reducer.
#[cfg(feature = "obs0-scalar")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpanObservation {
    pub generation: u64,
    pub id: u64,
    pub close: bool,
    pub eligible: bool,
}
#[cfg(feature = "obs0-scalar")]
pub(crate) fn close_count(
    generation: u64,
    spans: &[SpanObservation],
    work: u64,
) -> Result<u64, crate::Refusal> {
    use crate::Refusal;
    crate::triangular_work(spans.len(), work)?;
    let mut count = 0u64;
    for (i, s) in spans.iter().enumerate() {
        if !s.eligible {
            continue;
        }
        if s.generation != generation {
            return Err(Refusal::WrongScope);
        }
        if s.close
            && !spans[..i]
                .iter()
                .any(|p| p.eligible && p.close && p.id == s.id)
        {
            count = count.checked_add(1).ok_or(Refusal::Overflow)?;
        }
    }
    Ok(count)
}

#[cfg(feature = "rec-slo-f1")]
use crate::{FixtureScope, Rto, Settings, Threshold};
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedInterval {
    pub scope: FixtureScope,
    pub edition: u64,
    pub id: u64,
    pub start: u64,
    pub end: u64,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalFact {
    Healthy {
        authorized_read: bool,
        authorized_write: bool,
        same_guarantees: bool,
    },
    Failed,
    Unknown,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    pub scope: FixtureScope,
    pub edition: u64,
    pub id: u64,
    pub start: u64,
    pub end: u64,
    pub fact: IntervalFact,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy)]
pub struct ServiceEvidence<'a> {
    pub scope: FixtureScope,
    pub edition: u64,
    pub clock_continuity: bool,
    pub expected: &'a [ExpectedInterval],
    pub observed: &'a [Interval],
}
#[cfg(feature = "rec-slo-f1")]
pub(crate) fn rto(s: Settings, e: ServiceEvidence<'_>) -> Rto {
    let unknown = Rto::Unmeasurable {
        threshold: Threshold::Unknown,
    };
    if e.scope != s.scope || e.edition != s.edition || !e.clock_continuity {
        return unknown;
    }
    let mut count = 0usize;
    for (i, v) in e.observed.iter().enumerate() {
        if v.scope != s.scope || v.edition != s.edition {
            return unknown;
        }
        if let Some(prior) = e.observed[..i].iter().find(|p| p.id == v.id) {
            if prior != v {
                return unknown;
            }
        } else {
            if e.expected.get(count).is_none_or(|p| {
                (p.scope != s.scope || p.edition != s.edition)
                    || p.id != v.id
                    || p.start != v.start
                    || p.end != v.end
            }) {
                return unknown;
            }
            count += 1;
        }
    }
    if count != e.expected.len() {
        return unknown;
    }
    let mut at = s.fault;
    let mut streak = None;
    let mut any_unknown = false;
    let mut possible_streak = None;
    let mut possible_first = None;
    let mut first = None;
    for (i, p) in e.expected.iter().enumerate() {
        if (p.scope != s.scope || p.edition != s.edition)
            || p.start != at
            || p.end <= p.start
            || p.end > s.horizon
            || e.expected[..i].iter().any(|x| x.id == p.id)
        {
            return unknown;
        }
        let Some(o) = e.observed.iter().find(|o| o.id == p.id) else {
            return unknown;
        };
        at = p.end;
        match o.fact {
            IntervalFact::Healthy {
                authorized_read: true,
                authorized_write: true,
                same_guarantees: true,
            } => {
                let start = *streak.get_or_insert(p.start);
                if first.is_none() && p.end - start >= s.stability {
                    first = Some(start);
                }
                let candidate = *possible_streak.get_or_insert(p.start);
                if possible_first.is_none() && p.end - candidate >= s.stability {
                    possible_first = Some(candidate);
                }
            }
            IntervalFact::Failed => {
                streak = None;
                possible_streak = None;
            }
            _ => {
                streak = None;
                any_unknown = true;
                let candidate = *possible_streak.get_or_insert(p.start);
                if possible_first.is_none() && p.end - candidate >= s.stability {
                    possible_first = Some(candidate);
                }
            }
        }
    }
    if at != s.horizon {
        return unknown;
    }
    if let Some(start) = first {
        if possible_first != Some(start) {
            return unknown;
        }
        let elapsed = start - s.fault;
        return Rto::Measured {
            elapsed,
            threshold: crate::threshold(elapsed, s.rto_threshold),
        };
    }
    if any_unknown {
        return unknown;
    }
    let Some(deadline) = s
        .fault
        .checked_add(s.rto_threshold)
        .and_then(|d| d.checked_add(s.stability))
    else {
        return unknown;
    };
    if at >= deadline {
        Rto::Unmeasurable {
            threshold: Threshold::Breach,
        }
    } else {
        unknown
    }
}
