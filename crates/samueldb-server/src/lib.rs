//! Fixed scalar server lifecycle fixture, not a listener or running server.
#![forbid(unsafe_code)]
#[cfg(any(
    feature = "server-life0-reference",
    feature = "server-local1-reference"
))]
mod admission;
#[cfg(feature = "server-life0-reference")]
mod connection;
#[cfg(feature = "server-life0-reference")]
mod listener;
#[cfg(any(
    feature = "server-life0-reference",
    feature = "server-local1-reference"
))]
mod request;
#[cfg(any(
    feature = "server-life0-reference",
    feature = "server-local1-reference"
))]
mod server;
#[cfg(feature = "server-life0-reference")]
mod session;
#[cfg(feature = "server-life0-reference")]
mod session_manager;
#[cfg(any(
    feature = "server-life0-reference",
    feature = "server-local1-reference"
))]
mod shutdown;
#[cfg(feature = "server-life0-reference")]
pub use connection::ConnectionToken;
#[cfg(feature = "server-life0-reference")]
pub use listener::Endpoint;
#[cfg(feature = "server-life0-reference")]
pub use request::*;
#[cfg(any(
    feature = "server-life0-reference",
    feature = "server-local1-reference"
))]
pub use server::*;
#[cfg(feature = "server-life0-reference")]
pub use session::*;

#[cfg(all(test, feature = "server-life0-reference"))]
mod tests {
    use super::*;
    const ID: StartupIdentity = StartupIdentity {
        configuration: [1; 32],
        store: [2; 16],
    };
    fn ready() -> ServerState {
        let s = ServerState::cold(7, 4, 1, 1);
        let (s, _) = step_lifecycle(
            &s,
            Event::Begin {
                generation: 8,
                identity: ID,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::Readiness {
                generation: 8,
                recovered: true,
                provider: true,
                auth: true,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::Bind {
                generation: 8,
                endpoint: Endpoint::A,
                success: true,
            },
        );
        let (s, o) = step_lifecycle(
            &s,
            Event::Bind {
                generation: 8,
                endpoint: Endpoint::B,
                success: true,
            },
        );
        assert_eq!(o, Observation::ReadyCandidate);
        s
    }
    fn active() -> (ServerState, SessionIdentity) {
        let s = ready();
        let c = ConnectionToken {
            startup: 8,
            generation: 4,
            id: [3; 16],
        };
        let (s, _) = step_lifecycle(
            &s,
            Event::Accept {
                generation: 8,
                endpoint: Endpoint::A,
                connection: c,
            },
        );
        let id = SessionIdentity {
            parent: c,
            generation: 1,
            principal: [4; 16],
            tenant: [5; 16],
            audience: [6; 16],
            policy_epoch: 1,
        };
        let (s, o) = step_lifecycle(
            &s,
            Event::BindSession {
                session: Session {
                    identity: id,
                    rights: Rights {
                        read: true,
                        write: true,
                    },
                },
            },
        );
        assert_eq!(o, Observation::Accepted);
        (s, id)
    }
    #[test]
    fn sl01_exact_start_and_failed_endpoint_cleanup() {
        let s = ServerState::cold(6, 4, 1, 1);
        let (s, _) = step_lifecycle(
            &s,
            Event::Begin {
                generation: 7,
                identity: ID,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::Readiness {
                generation: 7,
                recovered: true,
                provider: true,
                auth: true,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::Bind {
                generation: 7,
                endpoint: Endpoint::A,
                success: true,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::Bind {
                generation: 7,
                endpoint: Endpoint::B,
                success: false,
            },
        );
        assert_eq!(s.phase(), Phase::NeedsRecovery);
        assert_eq!(
            step_lifecycle(
                &s,
                Event::Begin {
                    generation: 8,
                    identity: ID
                }
            )
            .1,
            Observation::Refused
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::CleanupEndpoint {
                generation: 7,
                endpoint: Endpoint::A,
                settled: false,
            },
        );
        assert_eq!(s.phase(), Phase::NeedsRecovery);
        let (s, _) = step_lifecycle(
            &s,
            Event::CleanupEndpoint {
                generation: 7,
                endpoint: Endpoint::A,
                settled: true,
            },
        );
        let (s, o) = step_lifecycle(
            &s,
            Event::FinishDrain {
                generation: 7,
                deadline_or_unresolved: false,
            },
        );
        assert_eq!(o, Observation::Stopped);
        let (s, _) = step_lifecycle(
            &s,
            Event::Begin {
                generation: 8,
                identity: ID,
            },
        );
        assert_eq!(
            step_lifecycle(
                &s,
                Event::Bind {
                    generation: 7,
                    endpoint: Endpoint::A,
                    success: true
                }
            )
            .1,
            Observation::Refused
        );
        assert_eq!(s.phase(), Phase::Staging);
    }
    #[test]
    fn sl02_03_exact_session_exchange_and_known_output_withholding() {
        let (s, id) = active();
        let (s, _) = step_lifecycle(
            &s,
            Event::Narrow {
                identity: id,
                rights: Rights {
                    read: true,
                    write: false,
                },
            },
        );
        let mut r = RequestIdentity {
            session: id,
            id: 1,
            owner_key: [8; 16],
            capability: Capability::Write,
        };
        assert_eq!(
            step_lifecycle(
                &s,
                Event::Admit {
                    identity: r,
                    authorized: true,
                    resource_eligible: true
                }
            )
            .1,
            Observation::Refused
        );
        r.capability = Capability::Read;
        let (s, o) = step_lifecycle(
            &s,
            Event::Admit {
                identity: r,
                authorized: true,
                resource_eligible: true,
            },
        );
        assert_eq!(o, Observation::AdmittedCandidate);
        let (s, o) = step_lifecycle(&s, Event::Revoke { identity: r });
        assert_eq!(o, Observation::NoDispatch);
        r.id = 2;
        let (s, _) = step_lifecycle(
            &s,
            Event::Admit {
                identity: r,
                authorized: true,
                resource_eligible: true,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::Handoff {
                identity: r,
                authorized: true,
            },
        );
        let (s, o) = step_lifecycle(&s, Event::Revoke { identity: r });
        assert_eq!(o, Observation::Unknown);
        let (s, o) = step_lifecycle(
            &s,
            Event::OwnerTerminal {
                identity: r,
                decision: TerminalDecision::Committed,
            },
        );
        assert_eq!(o, Observation::Known(TerminalDecision::Committed));
        assert_eq!(
            step_lifecycle(
                &s,
                Event::ReleaseOutput {
                    identity: r,
                    authorized: false,
                    resource_eligible: true
                }
            ),
            (s, Observation::WithheldOutput)
        );
        assert_eq!(
            s.exchange().unwrap().phase,
            ExchangePhase::Known(TerminalDecision::Committed)
        );
        let (s, _) = step_lifecycle(&s, Event::SettleKnown { identity: r });
        let (s, _) = step_lifecycle(
            &s,
            Event::Disconnect {
                connection: id.parent,
            },
        );
        let (s, _) = step_lifecycle(&s, Event::RetireSession { identity: id });
        let (s, _) = step_lifecycle(
            &s,
            Event::CleanupConnection {
                connection: id.parent,
            },
        );
        let replacement = ConnectionToken {
            startup: 8,
            generation: 5,
            id: [9; 16],
        };
        let (s, _) = step_lifecycle(
            &s,
            Event::Accept {
                generation: 8,
                endpoint: Endpoint::A,
                connection: replacement,
            },
        );
        assert_eq!(
            step_lifecycle(
                &s,
                Event::OwnerTerminal {
                    identity: r,
                    decision: TerminalDecision::Aborted
                }
            ),
            (s, Observation::Refused)
        );
    }
    #[test]
    fn sl04_drain_refusal_and_unknown_cleanup() {
        let (s, id) = active();
        let r = RequestIdentity {
            session: id,
            id: 1,
            owner_key: [8; 16],
            capability: Capability::Read,
        };
        let (s, _) = step_lifecycle(
            &s,
            Event::Admit {
                identity: r,
                authorized: true,
                resource_eligible: true,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::Handoff {
                identity: r,
                authorized: true,
            },
        );
        let (s, _) = step_lifecycle(&s, Event::Drain { generation: 8 });
        assert!(!s.can_accept(8, Endpoint::A));
        assert_eq!(
            step_lifecycle(
                &s,
                Event::Admit {
                    identity: r,
                    authorized: true,
                    resource_eligible: true
                }
            )
            .1,
            Observation::Refused
        );
        let (s, o) = step_lifecycle(
            &s,
            Event::Disconnect {
                connection: id.parent,
            },
        );
        assert_eq!(o, Observation::Unknown);
        let (s, o) = step_lifecycle(
            &s,
            Event::FinishDrain {
                generation: 8,
                deadline_or_unresolved: false,
            },
        );
        assert_eq!(o, Observation::Unknown);
        assert_eq!(s.phase(), Phase::NeedsRecovery);
        assert_eq!(
            step_lifecycle(
                &s,
                Event::FinishDrain {
                    generation: 7,
                    deadline_or_unresolved: false
                }
            ),
            (s, Observation::Refused)
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::OwnerTerminal {
                identity: r,
                decision: TerminalDecision::Committed,
            },
        );
        let (s, _) = step_lifecycle(&s, Event::SettleKnown { identity: r });
        let (s, _) = step_lifecycle(&s, Event::RetireSession { identity: id });
        let (s, _) = step_lifecycle(
            &s,
            Event::CleanupConnection {
                connection: id.parent,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::CleanupEndpoint {
                generation: 8,
                endpoint: Endpoint::A,
                settled: true,
            },
        );
        let (s, _) = step_lifecycle(
            &s,
            Event::CleanupEndpoint {
                generation: 8,
                endpoint: Endpoint::B,
                settled: true,
            },
        );
        let (s, o) = step_lifecycle(
            &s,
            Event::FinishDrain {
                generation: 8,
                deadline_or_unresolved: false,
            },
        );
        assert_eq!(o, Observation::Stopped);
        assert_eq!(s.phase(), Phase::Stopped);
    }
}

#[cfg(all(
    feature = "server-life0-reference",
    feature = "server-local1-reference"
))]
compile_error!("Select exactly one server reference profile");
