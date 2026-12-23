//! Pure immutable connection-local synthetic state transition. No transport,
//! credentials, cryptographic policy or actual dispatch.
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    AwaitHello,
    NegotiatedUnauthenticated,
    SessionBoundCandidate,
    Closing,
    Closed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Binding {
    pub generation: u64,
    pub transport: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixtureContext {
    pub binding: Binding,
    pub tenant: [u8; 16],
    pub principal: [u8; 16],
    pub policy_epoch: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerifierMarker {
    PositiveFixture,
    Refused,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    HelloAccepted {
        binding: Binding,
        transcript: [u8; 32],
    },
    Authenticate {
        binding: Binding,
        transcript: [u8; 32],
        nonce: u64,
    },
    AuthResult {
        binding: Binding,
        transcript: [u8; 32],
        nonce: u64,
        tenant: [u8; 16],
        principal: [u8; 16],
        policy_epoch: u64,
        marker: VerifierMarker,
    },
    Request {
        binding: Binding,
    },
    Cancel {
        binding: Binding,
    },
    Close {
        binding: Binding,
    },
    CloseComplete {
        generation: u64,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observation {
    AcceptedFixture,
    Refused,
    EligibleObservation,
    CloseCompleted,
}
/// Fixed synthetic state; direct phase fabrication is not exposed.
/// ```compile_fail
/// fn alter(state: &mut samueldb_protocol::FixtureState) {
///     state.phase = samueldb_protocol::Phase::SessionBoundCandidate;
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixtureState {
    context: FixtureContext,
    phase: Phase,
    transcript: Option<[u8; 32]>,
    nonce: Option<u64>,
}
impl FixtureState {
    pub fn start(context: FixtureContext) -> Self {
        Self {
            context,
            phase: Phase::AwaitHello,
            transcript: None,
            nonce: None,
        }
    }
    pub fn phase(self) -> Phase {
        self.phase
    }
    pub fn transcript(self) -> Option<[u8; 32]> {
        self.transcript
    }
    pub fn pending_nonce(self) -> Option<u64> {
        self.nonce
    }
    pub fn context(self) -> FixtureContext {
        self.context
    }
    fn closing(self) -> Self {
        Self {
            phase: Phase::Closing,
            nonce: None,
            ..self
        }
    }
}
fn cmp<T: PartialEq>(a: T, b: T, g: &mut RequestGrant<'_>) -> Result<bool> {
    g.consume_work(1)?;
    Ok(a == b)
}
fn binding_matches(state: &FixtureState, b: Binding, g: &mut RequestGrant<'_>) -> Result<bool> {
    Ok(cmp(state.context.binding.generation, b.generation, g)?
        && cmp(state.context.binding.transport, b.transport, g)?)
}
/// Input is never mutated. On exhausted grant no successor state or partial
/// candidate escapes. A positive marker is a test value, not permission.
pub fn step_fixture(
    state: &FixtureState,
    event: Event,
    g: &mut RequestGrant<'_>,
) -> Result<(FixtureState, Observation)> {
    g.consume_work(1)?;
    let mut candidate = *state;
    let observation = match event {
        Event::HelloAccepted {
            binding,
            transcript,
        } => {
            if cmp(state.phase, Phase::Closing, g)? || cmp(state.phase, Phase::Closed, g)? {
                Observation::Refused
            } else if !cmp(state.phase, Phase::AwaitHello, g)?
                || !binding_matches(state, binding, g)?
            {
                candidate = state.closing();
                Observation::Refused
            } else {
                candidate.phase = Phase::NegotiatedUnauthenticated;
                candidate.transcript = Some(transcript);
                Observation::AcceptedFixture
            }
        }
        Event::Authenticate {
            binding,
            transcript,
            nonce,
        } => {
            if cmp(state.phase, Phase::Closing, g)? || cmp(state.phase, Phase::Closed, g)? {
                Observation::Refused
            } else if !cmp(state.phase, Phase::NegotiatedUnauthenticated, g)?
                || !binding_matches(state, binding, g)?
                || !cmp(state.transcript, Some(transcript), g)?
                || !cmp(state.nonce, None, g)?
            {
                candidate = state.closing();
                Observation::Refused
            } else {
                candidate.nonce = Some(nonce);
                Observation::AcceptedFixture
            }
        }
        Event::AuthResult {
            binding,
            transcript,
            nonce,
            tenant,
            principal,
            policy_epoch,
            marker,
        } => {
            if !cmp(state.phase, Phase::NegotiatedUnauthenticated, g)? {
                Observation::Refused
            } else if !binding_matches(state, binding, g)?
                || !cmp(state.transcript, Some(transcript), g)?
                || !cmp(state.nonce, Some(nonce), g)?
                || !cmp(state.context.tenant, tenant, g)?
                || !cmp(state.context.principal, principal, g)?
                || !cmp(state.context.policy_epoch, policy_epoch, g)?
                || !cmp(marker, VerifierMarker::PositiveFixture, g)?
            {
                candidate = state.closing();
                Observation::Refused
            } else {
                candidate.phase = Phase::SessionBoundCandidate;
                candidate.nonce = None;
                Observation::AcceptedFixture
            }
        }
        Event::Request { binding } => {
            if cmp(state.phase, Phase::SessionBoundCandidate, g)?
                && binding_matches(state, binding, g)?
            {
                Observation::EligibleObservation
            } else {
                Observation::Refused
            }
        }
        Event::Cancel { binding } | Event::Close { binding } => {
            if !cmp(state.phase, Phase::Closed, g)? && binding_matches(state, binding, g)? {
                candidate = state.closing();
                Observation::AcceptedFixture
            } else {
                Observation::Refused
            }
        }
        Event::CloseComplete { generation } => {
            if cmp(state.phase, Phase::Closing, g)?
                && cmp(state.context.binding.generation, generation, g)?
            {
                candidate.phase = Phase::Closed;
                Observation::CloseCompleted
            } else {
                Observation::Refused
            }
        }
    };
    g.consume_work(1)?;
    Ok((candidate, observation))
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const B: Binding = Binding {
        generation: 1,
        transport: [3; 32],
    };
    const CTX: FixtureContext = FixtureContext {
        binding: B,
        tenant: [1; 16],
        principal: [2; 16],
        policy_epoch: 4,
    };
    const H: Event = Event::HelloAccepted {
        binding: B,
        transcript: [5; 32],
    };
    const A: Event = Event::Authenticate {
        binding: B,
        transcript: [5; 32],
        nonce: 7,
    };
    const R: Event = Event::AuthResult {
        binding: B,
        transcript: [5; 32],
        nonce: 7,
        tenant: [1; 16],
        principal: [2; 16],
        policy_epoch: 4,
        marker: VerifierMarker::PositiveFixture,
    };
    fn step(s: &FixtureState, e: Event) -> (FixtureState, Observation) {
        let q = Quantities::ZERO.with(Dimension::WorkUnits, 100);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let x = step_fixture(s, e, &mut g).unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
        x
    }
    #[test]
    fn hs01_exact_fixture_only() {
        let s = FixtureState::start(CTX);
        assert_eq!(
            step(&s, Event::Request { binding: B }),
            (s, Observation::Refused)
        );
        let (s, o) = step(&s, H);
        assert_eq!(o, Observation::AcceptedFixture);
        assert_eq!(s.phase(), Phase::NegotiatedUnauthenticated);
        let (s, _) = step(&s, A);
        assert_eq!(s.pending_nonce(), Some(7));
        let (s, o) = step(&s, R);
        assert_eq!(o, Observation::AcceptedFixture);
        assert_eq!(s.phase(), Phase::SessionBoundCandidate);
        assert_eq!(s.pending_nonce(), None);
        assert_eq!(
            step(&s, Event::Request { binding: B }),
            (s, Observation::EligibleObservation)
        );
        assert_eq!(step(&s, R), (s, Observation::Refused));
    }
    #[test]
    fn hs02_03_04_foreign_duplicate_unknown_and_closed() {
        let (s, _) = step(&FixtureState::start(CTX), H);
        assert_eq!(step(&s, H).0.phase(), Phase::Closing);
        let (s, _) = step(&s, A);
        for e in [
            Event::AuthResult {
                binding: Binding {
                    transport: [4; 32],
                    ..B
                },
                transcript: [5; 32],
                nonce: 7,
                tenant: [1; 16],
                principal: [2; 16],
                policy_epoch: 4,
                marker: VerifierMarker::PositiveFixture,
            },
            Event::AuthResult {
                binding: B,
                transcript: [5; 32],
                nonce: 8,
                tenant: [1; 16],
                principal: [2; 16],
                policy_epoch: 4,
                marker: VerifierMarker::PositiveFixture,
            },
            Event::AuthResult {
                binding: B,
                transcript: [5; 32],
                nonce: 7,
                tenant: [1; 16],
                principal: [2; 16],
                policy_epoch: 4,
                marker: VerifierMarker::Unknown,
            },
        ] {
            let (c, o) = step(&s, e);
            assert_eq!(o, Observation::Refused);
            assert_eq!(c.phase(), Phase::Closing);
            assert_eq!(c.pending_nonce(), None);
            assert_eq!(step(&c, R), (c, Observation::Refused));
            assert_eq!(
                step(&c, Event::CloseComplete { generation: 2 }),
                (c, Observation::Refused)
            );
            let (closed, o) = step(&c, Event::CloseComplete { generation: 1 });
            assert_eq!(o, Observation::CloseCompleted);
            assert_eq!(closed.phase(), Phase::Closed);
            assert_eq!(step(&closed, R), (closed, Observation::Refused));
        }
    }
    #[test]
    fn exact_auth_fields_refusal_and_cancel() {
        let (s, _) = step(&FixtureState::start(CTX), H);
        assert_eq!(step(&s, R).0.phase(), Phase::Closing); // no original nonce
        let (s, _) = step(&s, A);
        assert_eq!(step(&s, A).0.phase(), Phase::Closing); // no repeated nonce issuance
        for (transcript, tenant, principal, policy_epoch, marker) in [
            (
                [6; 32],
                [1; 16],
                [2; 16],
                4,
                VerifierMarker::PositiveFixture,
            ),
            (
                [5; 32],
                [9; 16],
                [2; 16],
                4,
                VerifierMarker::PositiveFixture,
            ),
            (
                [5; 32],
                [1; 16],
                [9; 16],
                4,
                VerifierMarker::PositiveFixture,
            ),
            (
                [5; 32],
                [1; 16],
                [2; 16],
                5,
                VerifierMarker::PositiveFixture,
            ),
            ([5; 32], [1; 16], [2; 16], 4, VerifierMarker::Refused),
        ] {
            let (c, o) = step(
                &s,
                Event::AuthResult {
                    binding: B,
                    transcript,
                    nonce: 7,
                    tenant,
                    principal,
                    policy_epoch,
                    marker,
                },
            );
            assert_eq!((c.phase(), o), (Phase::Closing, Observation::Refused));
        }
        let (c, o) = step(&s, Event::Cancel { binding: B });
        assert_eq!(
            (c.phase(), o, c.pending_nonce()),
            (Phase::Closing, Observation::AcceptedFixture, None)
        );
        assert_eq!(step(&c, R), (c, Observation::Refused));
    }
    #[test]
    fn exhausted_grant_does_not_return_candidate() {
        let q = Quantities::ZERO.with(Dimension::WorkUnits, 1);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = FixtureState::start(CTX);
        assert!(step_fixture(&s, H, &mut g).is_err());
        assert_eq!(s.phase(), Phase::AwaitHello);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
