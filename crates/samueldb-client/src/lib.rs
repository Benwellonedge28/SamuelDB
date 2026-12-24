//! Local scalar fixture correlation, pooling and retry; no network or live authority.
#![forbid(unsafe_code)]
#[cfg(feature = "client-exchange0-reference")]
mod client;
#[cfg(feature = "client-exchange0-reference")]
mod connection;
#[cfg(feature = "client-exchange0-reference")]
mod error;
#[cfg(feature = "client-exchange0-reference")]
mod foreign_source;
#[cfg(feature = "client-exchange0-reference")]
mod pool;
#[cfg(feature = "client-exchange0-reference")]
mod transaction;
#[cfg(feature = "client-exchange0-reference")]
pub use client::*;
#[cfg(feature = "client-exchange0-reference")]
pub use connection::*;
#[cfg(feature = "client-exchange0-reference")]
pub use foreign_source::*;
#[cfg(feature = "client-exchange0-reference")]
pub use transaction::*;

#[cfg(all(test, feature = "client-exchange0-reference"))]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    const R: Route = Route {
        kind: RouteKind::Direct,
        profile: [1; 32],
        scope: [2; 16],
        endpoint: [3; 16],
    };
    const K: Original = Original {
        scope: [2; 16],
        key: [4; 16],
        digest: [5; 32],
        owner: [6; 16],
    };
    fn run(s: &Connection, e: Event, g: &mut RequestGrant<'_>) -> (Connection, Observation) {
        step_exchange(s, e, g).unwrap()
    }
    fn setup() -> Quantities {
        Quantities::ZERO.with(Dimension::WorkUnits, 1000)
    }
    #[test]
    fn ce01_02_exact_route_and_original_correlation() {
        let q = setup();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let remote = Route {
            kind: RouteKind::Remote,
            ..R
        };
        assert_eq!(
            choose_route(
                R,
                RouteCandidate {
                    route: remote,
                    permitted: true
                },
                &mut g
            )
            .unwrap(),
            None
        );
        assert_eq!(
            choose_route(
                remote,
                RouteCandidate {
                    route: remote,
                    permitted: true
                },
                &mut g
            )
            .unwrap(),
            Some(remote)
        );
        let s = Connection::start(R, 7, 1, u64::MAX);
        let (s, o) = run(
            &s,
            Event::Checkout {
                route: R,
                generation: 7,
                session_epoch: 1,
            },
            &mut g,
        );
        assert_eq!(o, Observation::Lease(1));
        let (s, o) = run(
            &s,
            Event::Register {
                lease: 1,
                original: K,
            },
            &mut g,
        );
        assert_eq!(o, Observation::Registered(u64::MAX));
        let (s, o) = run(
            &s,
            Event::Cancel {
                generation: 7,
                id: u64::MAX,
            },
            &mut g,
        );
        assert_eq!(o, Observation::NoDispatch);
        assert_eq!(
            run(
                &s,
                Event::Register {
                    lease: 1,
                    original: K
                },
                &mut g
            )
            .1,
            Observation::Exhausted
        );
        let s = Connection::start(R, 7, 1, 7);
        let (s, _) = run(
            &s,
            Event::Checkout {
                route: R,
                generation: 7,
                session_epoch: 1,
            },
            &mut g,
        );
        let (s, _) = run(
            &s,
            Event::Register {
                lease: 1,
                original: K,
            },
            &mut g,
        );
        let (s, _) = run(
            &s,
            Event::Handoff {
                generation: 7,
                id: 7,
            },
            &mut g,
        );
        let (s, o) = run(&s, Event::Disconnect { generation: 7 }, &mut g);
        assert_eq!(o, Observation::Outcome(Outcome::Unknown));
        assert_eq!(s.pending().unwrap().original, K);
        let (s, unknown) = s.reopen(8, 2, 7, &mut g).unwrap().unwrap();
        assert_eq!(unknown, Some(K));
        let (s, _) = run(
            &s,
            Event::Checkout {
                route: R,
                generation: 8,
                session_epoch: 2,
            },
            &mut g,
        );
        let (s, _) = run(
            &s,
            Event::Register {
                lease: 1,
                original: K,
            },
            &mut g,
        );
        let (s, _) = run(
            &s,
            Event::Handoff {
                generation: 8,
                id: 7,
            },
            &mut g,
        );
        assert_eq!(
            run(
                &s,
                Event::Response {
                    generation: 7,
                    id: 7,
                    outcome: Outcome::Known(Decision::Committed)
                },
                &mut g
            ),
            (s, Observation::Refused)
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn ce03_04_pool_and_resolution() {
        let q = setup();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = Connection::start(R, 7, 1, 1);
        let (s, _) = run(
            &s,
            Event::Checkout {
                route: R,
                generation: 7,
                session_epoch: 1,
            },
            &mut g,
        );
        let (s, _) = run(
            &s,
            Event::Register {
                lease: 1,
                original: K,
            },
            &mut g,
        );
        let (s, _) = run(
            &s,
            Event::Return {
                generation: 7,
                lease: 1,
                drained: false,
            },
            &mut g,
        );
        assert_eq!(s.phase(), PoolPhase::Quarantined);
        let (s, _) = run(
            &s,
            Event::Cancel {
                generation: 7,
                id: 1,
            },
            &mut g,
        );
        assert_eq!(s.phase(), PoolPhase::Quarantined);
        assert_eq!(
            run(
                &s,
                Event::Return {
                    generation: 6,
                    lease: 1,
                    drained: true
                },
                &mut g
            )
            .0,
            s
        );
        let (s, _) = run(
            &s,
            Event::Return {
                generation: 7,
                lease: 1,
                drained: true,
            },
            &mut g,
        );
        assert_eq!(s.phase(), PoolPhase::Idle);
        let e = ResolutionEvidence {
            original: K,
            permitted: true,
            outcome: Outcome::Known(Decision::Committed),
        };
        assert_eq!(
            resolve_original(K, e, &mut g).unwrap(),
            Resolution::Known(Decision::Committed)
        );
        assert_eq!(
            resolve_original(
                K,
                ResolutionEvidence {
                    original: Original {
                        digest: [9; 32],
                        ..K
                    },
                    ..e
                },
                &mut g
            )
            .unwrap(),
            Resolution::Conflict
        );
        assert_eq!(
            resolve_original(
                K,
                ResolutionEvidence {
                    permitted: false,
                    ..e
                },
                &mut g
            )
            .unwrap(),
            Resolution::Nondisclosing
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn ce05_exact_foreign_page_boundary_and_undergrant() {
        let q = setup();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let source = SourceScope {
            adapter: [1; 16],
            incarnation: 2,
            cut: 3,
            projection: [4; 32],
        };
        let s = SourceState::start(source);
        let (s, o) = s
            .page(
                Page {
                    source,
                    ordinal: 0,
                    terminal: false,
                    complete: false,
                },
                &mut g,
            )
            .unwrap();
        assert_eq!(o, PageObservation::Accepted);
        let (closed, o) = s
            .page(
                Page {
                    source: SourceScope { cut: 4, ..source },
                    ordinal: 1,
                    terminal: true,
                    complete: true,
                },
                &mut g,
            )
            .unwrap();
        assert_eq!(o, PageObservation::GapCloseCandidate);
        assert_eq!(
            closed
                .page(
                    Page {
                        source,
                        ordinal: 1,
                        terminal: true,
                        complete: true
                    },
                    &mut g
                )
                .unwrap()
                .1,
            PageObservation::Closed
        );
        assert_eq!(
            s.page(
                Page {
                    source,
                    ordinal: 1,
                    terminal: true,
                    complete: true
                },
                &mut g
            )
            .unwrap()
            .1,
            PageObservation::CompleteCloseCandidate
        );
        let mut low = g
            .split(Quantities::ZERO.with(Dimension::WorkUnits, 1))
            .unwrap();
        assert!(s
            .page(
                Page {
                    source,
                    ordinal: 1,
                    terminal: true,
                    complete: true
                },
                &mut low
            )
            .is_err());
        low.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
