//! Isolated, passive synthetic observation reducers. No collector or service authority.
#![forbid(unsafe_code)]
#![no_std]
#[cfg(all(feature = "obs0-scalar", feature = "rec-slo-f1"))]
compile_error!("select exactly one private observability profile");

#[cfg(feature = "obs0-scalar")]
mod diagnostics;
#[cfg(feature = "obs0-scalar")]
mod health;
#[cfg(feature = "obs0-scalar")]
mod logging;
#[cfg(any(feature = "obs0-scalar", feature = "rec-slo-f1"))]
mod metrics;
#[cfg(feature = "obs0-scalar")]
mod redaction;
#[cfg(any(feature = "obs0-scalar", feature = "rec-slo-f1"))]
mod tracing;

#[cfg(feature = "obs0-scalar")]
pub use diagnostics::{Delivery, DiagnosticObservation, Terminal};
#[cfg(feature = "obs0-scalar")]
pub use health::{HealthFact, HealthObservation, Known};
#[cfg(feature = "obs0-scalar")]
pub use logging::{LogFact, Phase};
#[cfg(feature = "obs0-scalar")]
pub use metrics::{Event, Signal};
#[cfg(feature = "obs0-scalar")]
pub use redaction::Projection;
#[cfg(feature = "obs0-scalar")]
pub use tracing::SpanObservation;

#[cfg(any(feature = "obs0-scalar", feature = "rec-slo-f1"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    InvalidObservation,
    WorkExhausted,
    Overflow,
    WrongScope,
    Stopped,
}

#[cfg(feature = "obs0-scalar")]
fn triangular_work(n: usize, allowance: u64) -> Result<(), Refusal> {
    let n = u64::try_from(n).map_err(|_| Refusal::Overflow)?;
    let previous = n.saturating_sub(1);
    let pairs = if n % 2 == 0 {
        (n / 2).checked_mul(previous)
    } else {
        n.checked_mul(previous / 2)
    }
    .ok_or(Refusal::Overflow)?;
    if n.checked_add(pairs).ok_or(Refusal::Overflow)? > allowance {
        return Err(Refusal::WorkExhausted);
    }
    Ok(())
}

#[cfg(feature = "obs0-scalar")]
#[derive(Clone, Copy)]
pub enum Request<'a> {
    Counters {
        generation: u64,
        events: &'a [Event],
    },
    Diagnostics(DiagnosticObservation),
    Health {
        generation: u64,
        fact: HealthFact,
    },
    Log(LogFact),
    TraceCloses {
        generation: u64,
        spans: &'a [SpanObservation],
    },
}

#[cfg(feature = "obs0-scalar")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    Counters([u64; 3]),
    Diagnostics(DiagnosticObservation),
    Health(HealthObservation),
    Log(LogFact),
    TraceCloses(u64),
}

/// Validate even when output is omitted. The supplied projection is fixture
/// input, not authorization; no identifiers enter the fixed response.
#[cfg(feature = "obs0-scalar")]
pub fn observe(
    request: Request<'_>,
    projection: Projection,
    work: u64,
) -> Result<Option<Fact>, Refusal> {
    let fact = match request {
        Request::Counters { generation, events } => {
            Fact::Counters(metrics::count(generation, events, work)?)
        }
        Request::TraceCloses { generation, spans } => {
            Fact::TraceCloses(tracing::close_count(generation, spans, work)?)
        }
        scalar => {
            if work == 0 {
                return Err(Refusal::WorkExhausted);
            }
            match scalar {
                Request::Diagnostics(d) => Fact::Diagnostics(diagnostics::validate(d)),
                Request::Health { generation, fact } => {
                    Fact::Health(health::observe(generation, fact))
                }
                Request::Log(log) => Fact::Log(logging::validate(log)?),
                Request::Counters { .. } | Request::TraceCloses { .. } => {
                    return Err(Refusal::InvalidObservation)
                }
            }
        }
    };
    Ok(redaction::project(projection, fact))
}

#[cfg(feature = "rec-slo-f1")]
pub use metrics::{Ack, AckEvidence, ExpectedAck, Member, Restored};
#[cfg(feature = "rec-slo-f1")]
pub use tracing::{ExpectedInterval, Interval, IntervalFact, ServiceEvidence};
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureScope {
    drill: [u8; 16],
    authority: [u8; 16],
    source: [u8; 16],
    clock: [u8; 16],
    tick_unit: u64,
}
#[cfg(feature = "rec-slo-f1")]
impl FixtureScope {
    pub fn checked(
        drill: [u8; 16],
        authority: [u8; 16],
        source: [u8; 16],
        clock: [u8; 16],
        tick_unit: u64,
    ) -> Result<Self, Refusal> {
        if [drill, authority, source, clock].contains(&[0; 16]) || tick_unit == 0 {
            return Err(Refusal::InvalidObservation);
        }
        Ok(Self {
            drill,
            authority,
            source,
            clock,
            tick_unit,
        })
    }
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub scope: FixtureScope,
    pub edition: u64,
    pub fault: u64,
    pub horizon: u64,
    pub stability: u64,
    pub rpo_threshold: u64,
    pub rto_threshold: u64,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Threshold {
    Within,
    Breach,
    Unknown,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rpo {
    Measured {
        count: u64,
        elapsed: u64,
        threshold: Threshold,
    },
    Unmeasurable,
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rto {
    Measured { elapsed: u64, threshold: Threshold },
    Unmeasurable { threshold: Threshold },
}
#[cfg(feature = "rec-slo-f1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    pub rpo: Rpo,
    pub rto: Rto,
}

#[cfg(feature = "rec-slo-f1")]
fn threshold(elapsed: u64, limit: u64) -> Threshold {
    if elapsed <= limit {
        Threshold::Within
    } else {
        Threshold::Breach
    }
}
#[cfg(feature = "rec-slo-f1")]
fn work_product(a: usize, b: usize) -> Result<u64, Refusal> {
    let a = u64::try_from(a).map_err(|_| Refusal::Overflow)?;
    let b = u64::try_from(b).map_err(|_| Refusal::Overflow)?;
    a.checked_mul(b).ok_or(Refusal::Overflow)
}
#[cfg(feature = "rec-slo-f1")]
fn total_work(lengths: &[usize]) -> Result<u64, Refusal> {
    // Conservative complete ordered roster, duplicate and coverage comparison bound.
    let n = lengths
        .iter()
        .try_fold(1usize, |n, x| n.checked_add(*x).ok_or(Refusal::Overflow))?;
    work_product(n, n)
}
/// Exact synthetic fixture request. All observed facts are untrusted synthetic
/// inputs; even a successful report establishes no authentication or recovery.
#[cfg(feature = "rec-slo-f1")]
#[allow(clippy::too_many_arguments)] // Distinct request scope, fixture and caller-held limits.
pub fn recovery_report(
    expected_scope: FixtureScope,
    expected_edition: u64,
    settings: Settings,
    ack: AckEvidence<'_>,
    service: ServiceEvidence<'_>,
    work: u64,
    output_available: bool,
    stopped: &core::sync::atomic::AtomicBool,
) -> Result<Report, Refusal> {
    use core::sync::atomic::Ordering;
    if stopped.load(Ordering::Acquire) {
        return Err(Refusal::Stopped);
    }
    if settings.scope != expected_scope || settings.edition != expected_edition {
        return Err(Refusal::WrongScope);
    }
    if settings.edition == 0 || settings.fault > settings.horizon || settings.stability == 0 {
        return Err(Refusal::InvalidObservation);
    }
    if !output_available
        || total_work(&[
            ack.expected.len(),
            ack.acknowledgments.len(),
            ack.restored.len(),
            service.expected.len(),
            service.observed.len(),
        ])? > work
    {
        return Err(Refusal::WorkExhausted);
    }
    let rpo = metrics::rpo(settings, ack);
    let rto = tracing::rto(settings, service);
    if stopped.load(Ordering::Acquire) {
        return Err(Refusal::Stopped);
    }
    Ok(Report { rpo, rto })
}

#[cfg(all(test, feature = "rec-slo-f1", not(feature = "obs0-scalar")))]
#[path = "../../../tests/integration/hardware_recovery.rs"]
mod hardware_recovery;
#[cfg(all(test, feature = "obs0-scalar", not(feature = "rec-slo-f1")))]
#[path = "../../../tests/integration/operational_interfaces.rs"]
mod operational_interfaces;
