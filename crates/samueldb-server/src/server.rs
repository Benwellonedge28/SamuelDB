#[cfg(feature = "server-life0-reference")]
mod fixture {
    use crate::{
        admission, session_manager, shutdown, ConnectionToken, Endpoint, Exchange, ExchangePhase,
        RequestIdentity, Rights, Session, SessionIdentity, TerminalDecision,
    };
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Phase {
        Cold,
        Staging,
        Ready,
        Draining,
        Stopped,
        NeedsRecovery,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct StartupIdentity {
        pub configuration: [u8; 32],
        pub store: [u8; 16],
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Observation {
        Refused,
        Exhausted,
        Accepted,
        ReadyCandidate,
        ConnectionCandidate,
        AdmittedCandidate,
        NoDispatch,
        Unknown,
        Known(TerminalDecision),
        EligibleOutputObservation,
        WithheldOutput,
        Stopped,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Event {
        Begin {
            generation: u64,
            identity: StartupIdentity,
        },
        Readiness {
            generation: u64,
            recovered: bool,
            provider: bool,
            auth: bool,
        },
        Bind {
            generation: u64,
            endpoint: Endpoint,
            success: bool,
        },
        CleanupEndpoint {
            generation: u64,
            endpoint: Endpoint,
            settled: bool,
        },
        Accept {
            generation: u64,
            endpoint: Endpoint,
            connection: ConnectionToken,
        },
        BindSession {
            session: Session,
        },
        Narrow {
            identity: SessionIdentity,
            rights: Rights,
        },
        RetireSession {
            identity: SessionIdentity,
        },
        Admit {
            identity: RequestIdentity,
            authorized: bool,
            resource_eligible: bool,
        },
        Handoff {
            identity: RequestIdentity,
            authorized: bool,
        },
        Revoke {
            identity: RequestIdentity,
        },
        OwnerTerminal {
            identity: RequestIdentity,
            decision: TerminalDecision,
        },
        ReleaseOutput {
            identity: RequestIdentity,
            authorized: bool,
            resource_eligible: bool,
        },
        SettleKnown {
            identity: RequestIdentity,
        },
        Disconnect {
            connection: ConnectionToken,
        },
        CleanupConnection {
            connection: ConnectionToken,
        },
        Drain {
            generation: u64,
        },
        FinishDrain {
            generation: u64,
            deadline_or_unresolved: bool,
        },
    }
    /// Private fixed fixture lifecycle, never an actual Ready server.
    /// ```compile_fail
    /// fn fake(s: &mut samueldb_server::ServerState) { s.phase = samueldb_server::Phase::Ready; }
    /// ```
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct ServerState {
        pub(crate) phase: Phase,
        generation: u64,
        identity: Option<StartupIdentity>,
        pub(crate) endpoints: u8,
        failed: bool,
        recovered: bool,
        provider: bool,
        auth: bool,
        pub(crate) connection: Option<ConnectionToken>,
        pub(crate) connected: bool,
        pub(crate) session: Option<Session>,
        pub(crate) exchange: Option<Exchange>,
        next_connection: Option<u64>,
        pub(crate) next_session: Option<u64>,
        pub(crate) next_request: Option<u64>,
    }
    impl ServerState {
        pub fn cold(
            previous_generation: u64,
            first_connection: u64,
            first_session: u64,
            first_request: u64,
        ) -> Self {
            Self {
                phase: Phase::Cold,
                generation: previous_generation,
                identity: None,
                endpoints: 0,
                failed: false,
                recovered: false,
                provider: false,
                auth: false,
                connection: None,
                connected: false,
                session: None,
                exchange: None,
                next_connection: Some(first_connection),
                next_session: Some(first_session),
                next_request: Some(first_request),
            }
        }
        pub fn phase(self) -> Phase {
            self.phase
        }
        pub fn generation(self) -> u64 {
            self.generation
        }
        pub fn connection(self) -> Option<ConnectionToken> {
            self.connection
        }
        pub fn session(self) -> Option<Session> {
            self.session
        }
        pub fn exchange(self) -> Option<Exchange> {
            self.exchange
        }
        pub fn can_accept(self, generation: u64, endpoint: Endpoint) -> bool {
            self.phase == Phase::Ready
                && self.generation == generation
                && self.endpoints == 3
                && (self.endpoints & endpoint.mask()) != 0
        }
        fn qualify(&mut self) -> Observation {
            if self.phase == Phase::Staging
                && !self.failed
                && self.endpoints == 3
                && self.recovered
                && self.provider
                && self.auth
            {
                self.phase = Phase::Ready;
                Observation::ReadyCandidate
            } else {
                Observation::Accepted
            }
        }
    }
    pub fn step_lifecycle(state: &ServerState, event: Event) -> (ServerState, Observation) {
        let mut s = *state;
        let o = match event {
            Event::Begin {
                generation,
                identity,
            } => {
                if !matches!(s.phase, Phase::Cold | Phase::Stopped)
                    || s.endpoints != 0
                    || s.connection.is_some()
                    || s.session.is_some()
                    || s.exchange.is_some()
                {
                    Observation::Refused
                } else if let Some(next) = s.generation.checked_add(1) {
                    if generation != next {
                        Observation::Refused
                    } else {
                        s.generation = generation;
                        s.identity = Some(identity);
                        s.phase = Phase::Staging;
                        s.failed = false;
                        s.recovered = false;
                        s.provider = false;
                        s.auth = false;
                        Observation::Accepted
                    }
                } else {
                    Observation::Exhausted
                }
            }
            Event::Readiness {
                generation,
                recovered,
                provider,
                auth,
            } if generation == s.generation && s.phase == Phase::Staging => {
                s.recovered = recovered;
                s.provider = provider;
                s.auth = auth;
                s.qualify()
            }
            Event::Bind {
                generation,
                endpoint,
                success,
            } if generation == s.generation && s.phase == Phase::Staging => {
                if !success {
                    s.failed = true;
                    s.phase = Phase::NeedsRecovery;
                    Observation::Refused
                } else if s.failed {
                    Observation::Refused
                } else {
                    s.endpoints |= endpoint.mask();
                    s.qualify()
                }
            }
            Event::Bind {
                generation,
                endpoint,
                success: true,
            } if generation == s.generation
                && s.phase == Phase::Ready
                && s.endpoints & endpoint.mask() != 0 =>
            {
                Observation::ReadyCandidate
            }
            Event::CleanupEndpoint {
                generation,
                endpoint,
                settled,
            } if generation == s.generation
                && matches!(s.phase, Phase::Draining | Phase::NeedsRecovery) =>
            {
                if settled {
                    s.endpoints &= !endpoint.mask();
                    Observation::Accepted
                } else {
                    s.phase = Phase::NeedsRecovery;
                    Observation::Unknown
                }
            }
            Event::Accept {
                generation,
                endpoint,
                connection,
            } => {
                if !s.can_accept(generation, endpoint)
                    || s.connection.is_some()
                    || connection.startup != generation
                    || s.next_connection != Some(connection.generation)
                {
                    Observation::Refused
                } else {
                    s.next_connection = connection.generation.checked_add(1);
                    s.connection = Some(connection);
                    s.connected = true;
                    Observation::ConnectionCandidate
                }
            }
            Event::BindSession { session } => {
                if s.phase == Phase::Ready && s.connected && session_manager::bind(&mut s, session)
                {
                    Observation::Accepted
                } else {
                    Observation::Refused
                }
            }
            Event::Narrow { identity, rights } => {
                if session_manager::narrow(&mut s, identity, rights) {
                    Observation::Accepted
                } else {
                    Observation::Refused
                }
            }
            Event::RetireSession { identity } => {
                if session_manager::retire(&mut s, identity) {
                    Observation::Accepted
                } else {
                    Observation::Refused
                }
            }
            Event::Admit {
                identity,
                authorized,
                resource_eligible,
            } => {
                if admission::admit(&mut s, identity, authorized, resource_eligible) {
                    Observation::AdmittedCandidate
                } else {
                    Observation::Refused
                }
            }
            Event::Handoff {
                identity,
                authorized,
            } => {
                if let Some(x) = s.exchange.as_mut() {
                    if x.identity == identity && x.phase == ExchangePhase::Prepared {
                        let still_right = s.session.is_some_and(|ss| {
                            ss.identity == identity.session
                                && ss.rights.includes(identity.capability)
                        });
                        if !authorized || !still_right || !s.connected || s.phase != Phase::Ready {
                            s.exchange = None;
                            Observation::NoDispatch
                        } else {
                            x.phase = ExchangePhase::HandedOff;
                            Observation::Accepted
                        }
                    } else {
                        Observation::Refused
                    }
                } else {
                    Observation::Refused
                }
            }
            Event::Revoke { identity } => {
                if let Some(x) = s.exchange.as_mut() {
                    if x.identity == identity {
                        match x.phase {
                            ExchangePhase::Prepared => {
                                s.exchange = None;
                                Observation::NoDispatch
                            }
                            ExchangePhase::HandedOff => {
                                x.phase = ExchangePhase::Unknown;
                                Observation::Unknown
                            }
                            ExchangePhase::Unknown => Observation::Unknown,
                            ExchangePhase::Known(d) => Observation::Known(d),
                        }
                    } else {
                        Observation::Refused
                    }
                } else {
                    Observation::Refused
                }
            }
            Event::OwnerTerminal { identity, decision } => {
                if let Some(x) = s.exchange.as_mut() {
                    if x.identity == identity
                        && matches!(x.phase, ExchangePhase::HandedOff | ExchangePhase::Unknown)
                    {
                        x.phase = ExchangePhase::Known(decision);
                        Observation::Known(decision)
                    } else {
                        Observation::Refused
                    }
                } else {
                    Observation::Refused
                }
            }
            Event::ReleaseOutput {
                identity,
                authorized,
                resource_eligible,
            } => {
                if let Some(x) = s.exchange {
                    if x.identity == identity && matches!(x.phase, ExchangePhase::Known(_)) {
                        if authorized
                            && resource_eligible
                            && s.connected
                            && s.session.is_some_and(|ss| {
                                ss.identity == identity.session
                                    && ss.rights.includes(identity.capability)
                            })
                        {
                            Observation::EligibleOutputObservation
                        } else {
                            Observation::WithheldOutput
                        }
                    } else {
                        Observation::Refused
                    }
                } else {
                    Observation::Refused
                }
            }
            Event::SettleKnown { identity } => {
                if s.exchange.is_some_and(|x| {
                    x.identity == identity && matches!(x.phase, ExchangePhase::Known(_))
                }) {
                    s.exchange = None;
                    Observation::Accepted
                } else {
                    Observation::Refused
                }
            }
            Event::Disconnect { connection } if s.connection == Some(connection) && s.connected => {
                s.connected = false;
                if let Some(x) = s.exchange.as_mut() {
                    match x.phase {
                        ExchangePhase::Prepared => {
                            s.exchange = None;
                            Observation::NoDispatch
                        }
                        ExchangePhase::HandedOff => {
                            x.phase = ExchangePhase::Unknown;
                            Observation::Unknown
                        }
                        ExchangePhase::Unknown => Observation::Unknown,
                        ExchangePhase::Known(d) => Observation::Known(d),
                    }
                } else {
                    Observation::Accepted
                }
            }
            Event::CleanupConnection { connection }
                if s.connection == Some(connection)
                    && !s.connected
                    && s.exchange.is_none()
                    && s.session.is_none() =>
            {
                s.connection = None;
                Observation::Accepted
            }
            Event::Drain { generation }
                if generation == s.generation && s.phase == Phase::Ready =>
            {
                s.phase = Phase::Draining;
                Observation::Accepted
            }
            Event::FinishDrain {
                generation,
                deadline_or_unresolved,
            } => {
                if shutdown::settle(&mut s, generation, deadline_or_unresolved) {
                    if s.phase == Phase::Stopped {
                        Observation::Stopped
                    } else {
                        Observation::Unknown
                    }
                } else {
                    Observation::Refused
                }
            }
            _ => Observation::Refused,
        };
        (s, o)
    }
}
#[cfg(feature = "server-life0-reference")]
pub use fixture::*;

#[cfg(feature = "server-local1-reference")]
pub use local_service::*;
#[cfg(feature = "server-local1-reference")]
mod local_service {
    use samueldb_core::{DatabaseHandle, EnginePort, ReadMode, RequestGrant};
    use samueldb_error::Result;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum LocalServicePhase {
        ReadyLocal,
        Draining,
        Closed,
        NeedsRecovery,
    }
    pub struct LocalService<'h, 'a, 'c, P: EnginePort<'a>> {
        pub(crate) owner: DatabaseHandle<'h, 'a, 'c, P>,
        pub(crate) phase: LocalServicePhase,
        // Withheld original owner result if End is unconfirmed. No exposed accessor.
        pub(crate) withheld: Option<P::ReadResult>,
    }
    impl<'h, 'a, 'c, P: EnginePort<'a>> LocalService<'h, 'a, 'c, P> {
        pub fn start_local(
            owner: DatabaseHandle<'h, 'a, 'c, P>,
            grant: RequestGrant<'a>,
        ) -> Result<Self> {
            crate::admission::check_local(&owner)?;
            owner.begin_read(ReadMode::Snapshot, grant)?.end()?;
            Ok(Self {
                owner,
                phase: LocalServicePhase::ReadyLocal,
                withheld: None,
            })
        }
        pub fn phase(&self) -> LocalServicePhase {
            if self.phase == LocalServicePhase::ReadyLocal
                && self.owner.lifecycle() != samueldb_core::LifecycleState::Ready
            {
                LocalServicePhase::NeedsRecovery
            } else {
                self.phase
            }
        }
    }
}
