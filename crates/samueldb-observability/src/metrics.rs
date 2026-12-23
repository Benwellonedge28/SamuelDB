//! Scoped scalar counts or independent synthetic RPO evidence.
#[cfg(feature = "obs0-scalar")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    TerminalAttempt,
    StreamDisconnect,
    TelemetryDrop,
}
#[cfg(feature = "obs0-scalar")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub generation: u64,
    pub id: u64,
    pub signal: Signal,
    pub eligible: bool,
}
#[cfg(feature = "obs0-scalar")]
pub(crate) fn count(
    generation: u64,
    events: &[Event],
    work: u64,
) -> Result<[u64; 3], crate::Refusal> {
    use crate::Refusal;
    crate::triangular_work(events.len(), work)?;
    let mut result = [0u64; 3];
    for (i, e) in events.iter().enumerate() {
        if !e.eligible {
            continue;
        }
        if e.generation != generation {
            return Err(Refusal::WrongScope);
        }
        if events[..i]
            .iter()
            .any(|p| p.eligible && p.signal == e.signal && p.id == e.id)
        {
            continue;
        }
        let n = match e.signal {
            Signal::TerminalAttempt => 0,
            Signal::StreamDisconnect => 1,
            Signal::TelemetryDrop => 2,
        };
        result[n] = result[n].checked_add(1).ok_or(Refusal::Overflow)?;
    }
    Ok(result)
}

#[cfg(feature = "rec-slo-f1")]
use crate::{FixtureScope, Rpo, Settings};
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedAck {
    pub scope: FixtureScope,
    pub edition: u64,
    pub id: u64,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ack {
    pub scope: FixtureScope,
    pub edition: u64,
    pub id: u64,
    pub timestamp: u64,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restored {
    Present,
    ProvedAbsent,
    Unknown,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub scope: FixtureScope,
    pub edition: u64,
    pub id: u64,
    pub status: Restored,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy)]
pub struct AckEvidence<'a> {
    pub scope: FixtureScope,
    pub edition: u64,
    pub ledger_complete: bool,
    pub inventory_sealed_complete: bool,
    pub clock_continuity: bool,
    pub expected: &'a [ExpectedAck],
    pub acknowledgments: &'a [Ack],
    pub restored: &'a [Member],
}
#[cfg(feature = "rec-slo-f1")]
pub(crate) fn rpo(s: Settings, e: AckEvidence<'_>) -> Rpo {
    use Rpo::Unmeasurable;
    if e.scope != s.scope
        || e.edition != s.edition
        || !e.ledger_complete
        || !e.inventory_sealed_complete
        || !e.clock_continuity
    {
        return Unmeasurable;
    }
    let mut ack_count = 0usize;
    for (i, a) in e.acknowledgments.iter().enumerate() {
        if a.scope != s.scope || a.edition != s.edition || a.timestamp > s.fault {
            return Unmeasurable;
        }
        if let Some(prior) = e.acknowledgments[..i].iter().find(|p| p.id == a.id) {
            if prior != a {
                return Unmeasurable;
            }
        } else {
            if e.expected
                .get(ack_count)
                .is_none_or(|p| p.id != a.id || (p.scope != s.scope || p.edition != s.edition))
            {
                return Unmeasurable;
            }
            ack_count += 1;
        }
    }
    let mut member_count = 0usize;
    for (i, m) in e.restored.iter().enumerate() {
        if m.scope != s.scope || m.edition != s.edition || m.status == Restored::Unknown {
            return Unmeasurable;
        }
        if let Some(prior) = e.restored[..i].iter().find(|p| p.id == m.id) {
            if prior != m {
                return Unmeasurable;
            }
        } else {
            if e.expected
                .get(member_count)
                .is_none_or(|p| p.id != m.id || (p.scope != s.scope || p.edition != s.edition))
            {
                return Unmeasurable;
            }
            member_count += 1;
        }
    }
    if ack_count != e.expected.len() || member_count != e.expected.len() {
        return Unmeasurable;
    }
    let mut count = 0u64;
    let mut oldest = None;
    for (i, p) in e.expected.iter().enumerate() {
        if (p.scope != s.scope || p.edition != s.edition)
            || e.expected[..i].iter().any(|x| x.id == p.id)
        {
            return Unmeasurable;
        }
        let Some(a) = e.acknowledgments.iter().find(|a| a.id == p.id) else {
            return Unmeasurable;
        };
        let Some(m) = e.restored.iter().find(|m| m.id == p.id) else {
            return Unmeasurable;
        };
        if m.status == Restored::ProvedAbsent {
            let Some(next) = count.checked_add(1) else {
                return Unmeasurable;
            };
            count = next;
            oldest = Some(oldest.map_or(a.timestamp, |t: u64| t.min(a.timestamp)));
        }
    }
    let elapsed = oldest.map_or(0, |t| s.fault - t);
    Rpo::Measured {
        count,
        elapsed,
        threshold: crate::threshold(elapsed, s.rpo_threshold),
    }
}
