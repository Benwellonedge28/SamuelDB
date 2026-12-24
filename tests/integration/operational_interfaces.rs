//! Private OBS0-SCALAR attachment. No actual provider.
use crate::*;
#[test]
fn exact_count_redaction_generation() {
    use Signal::*;
    let e = |generation, id, signal, eligible| Event {
        generation,
        id,
        signal,
        eligible,
    };
    let mut es = [
        e(7, 1, TerminalAttempt, true),
        e(7, 1, TerminalAttempt, true),
        e(7, 2, TerminalAttempt, true),
        e(1, 3, TerminalAttempt, false),
        e(7, 1, StreamDisconnect, true),
        e(7, 4, TelemetryDrop, true),
    ];
    fn req(es: &[Event]) -> Request<'_> {
        Request::Counters {
            generation: 7,
            events: es,
        }
    }
    assert_eq!(
        observe(req(&es), Projection::Summary, 21),
        Ok(Some(Fact::Counters([2, 1, 1])))
    );
    assert_eq!(
        observe(req(&es), Projection::Summary, 20),
        Err(Refusal::WorkExhausted)
    );
    assert_eq!(observe(req(&es), Projection::None, 21), Ok(None));
    es[0].generation = 6;
    assert_eq!(
        observe(req(&es), Projection::None, 21),
        Err(Refusal::WrongScope)
    );
    let hidden = [e(0, 0, TerminalAttempt, false); 100];
    assert_eq!(
        observe(req(&hidden), Projection::Summary, 5050),
        observe(req(&[]), Projection::Summary, 0)
    );
    assert_eq!(
        observe(req(&[]), Projection::Summary, 0),
        Ok(Some(Fact::Counters([0; 3])))
    );
}
#[test]
fn independent_health_and_diagnostics() {
    let mut h = HealthFact {
        generation: 1,
        liveness: Known::Known(true),
        recovery: Known::Known(true),
        policy: Known::Known(true),
        readiness: Known::Known(true),
    };
    let req = |fact| Request::Health {
        generation: 2,
        fact,
    };
    assert_eq!(
        observe(req(h), Projection::Summary, 1),
        Ok(Some(Fact::Health(HealthObservation::Stale)))
    );
    h.generation = 2;
    h.recovery = Known::Unknown;
    assert_eq!(
        observe(req(h), Projection::Summary, 1),
        Ok(Some(Fact::Health(HealthObservation::Unresolved)))
    );
    h.recovery = Known::Known(true);
    assert_eq!(
        observe(req(h), Projection::Summary, 1),
        Ok(Some(Fact::Health(HealthObservation::ObservedReady)))
    );
    let d = DiagnosticObservation {
        terminal: Terminal::Committed,
        latency: None,
        delivery: Delivery::Failed,
    };
    assert_eq!(
        observe(Request::Diagnostics(d), Projection::Summary, 1),
        Ok(Some(Fact::Diagnostics(d)))
    );
    assert_ne!(
        observe(Request::Diagnostics(d), Projection::Summary, 1),
        observe(
            Request::Diagnostics(DiagnosticObservation {
                latency: Some(0),
                ..d
            }),
            Projection::Summary,
            1
        )
    );
    let log = LogFact {
        outcome: d.terminal,
        phase: Phase::Running,
        delivery: d.delivery,
    };
    assert_eq!(
        observe(Request::Log(log), Projection::None, 1),
        Err(Refusal::InvalidObservation)
    );
    let log = LogFact {
        phase: Phase::Terminal,
        ..log
    };
    assert_eq!(
        observe(Request::Log(log), Projection::Summary, 1),
        Ok(Some(Fact::Log(log)))
    );
}
#[test]
fn exact_close_count_and_stale() {
    let span = SpanObservation {
        generation: 7,
        id: 1,
        close: true,
        eligible: true,
    };
    let mut spans = [
        span,
        span,
        SpanObservation {
            id: 2,
            close: false,
            ..span
        },
    ];
    fn req(spans: &[SpanObservation]) -> Request<'_> {
        Request::TraceCloses {
            generation: 7,
            spans,
        }
    }
    assert_eq!(
        observe(req(&spans), Projection::Summary, 6),
        Ok(Some(Fact::TraceCloses(1)))
    );
    spans[0].generation = 6;
    assert_eq!(
        observe(req(&spans), Projection::None, 6),
        Err(Refusal::WrongScope)
    );
    spans[0].eligible = false;
    assert_eq!(
        observe(req(&spans), Projection::Summary, 6),
        Ok(Some(Fact::TraceCloses(1)))
    );
}
