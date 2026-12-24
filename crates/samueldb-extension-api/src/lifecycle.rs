//! Exact inert owner-input lifecycle proposal reducer. No registry CAS, actual
//! authorization, artifact installation, retirement or receipt occurs here.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArtifactState {
    Staged,
    Validated,
    Active,
    Draining,
    Retired,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArtifactIdentity {
    pub namespace: u128,
    pub artifact: u128,
    pub version: u64,
    pub digest: [u8; 32],
    pub generation: u64,
    pub state: ArtifactState,
}
impl ArtifactIdentity {
    pub(crate) fn valid(self) -> bool {
        self.namespace != 0 && self.artifact != 0
    }
}

/// Inert immutable owner-observation fixture, not authoritative registry state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LifecycleRecord {
    pub identity: ArtifactIdentity,
    pub qualified: bool,
    pub authorized: bool,
    pub dependency_count: Option<u64>,
    pub pinned_count: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Transition {
    Validate,
    Activate,
    Drain,
    Retire,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LifecycleError {
    Stale,
    UnsupportedTransition,
    NotQualified,
    Denied,
    DependenciesOpen,
    Exhausted,
}

/// Private fixed before/after proposal. The expected record includes the
/// exact observations; external owner must reverify/CAS independently.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LifecycleProposal {
    expected: LifecycleRecord,
    successor: LifecycleRecord,
}
impl LifecycleProposal {
    pub const fn expected(&self) -> &LifecycleRecord {
        &self.expected
    }
    pub const fn successor(&self) -> &LifecycleRecord {
        &self.successor
    }
}

pub fn plan_transition(
    current: &LifecycleRecord,
    expected: ArtifactIdentity,
    transition: Transition,
) -> Result<LifecycleProposal, LifecycleError> {
    use ArtifactState::*;
    if !current.identity.valid() || current.identity != expected {
        return Err(LifecycleError::Stale);
    }
    // Identity first, then state/transition, then evidence, then generation.
    let next = match (current.identity.state, transition) {
        (Staged, Transition::Validate) => {
            if !current.qualified {
                return Err(LifecycleError::NotQualified);
            }
            Validated
        }
        (Validated, Transition::Activate) => {
            if !current.qualified {
                return Err(LifecycleError::NotQualified);
            }
            if !current.authorized {
                return Err(LifecycleError::Denied);
            }
            Active
        }
        (Active, Transition::Drain) => {
            if !current.authorized {
                return Err(LifecycleError::Denied);
            }
            Draining
        }
        (Draining, Transition::Retire) => {
            if !current.authorized {
                return Err(LifecycleError::Denied);
            }
            if current.dependency_count != Some(0) || current.pinned_count != Some(0) {
                return Err(LifecycleError::DependenciesOpen);
            }
            Retired
        }
        _ => return Err(LifecycleError::UnsupportedTransition),
    };
    let generation = current
        .identity
        .generation
        .checked_add(1)
        .ok_or(LifecycleError::Exhausted)?;
    let successor = LifecycleRecord {
        identity: ArtifactIdentity {
            generation,
            state: next,
            ..current.identity
        },
        ..*current
    };
    Ok(LifecycleProposal {
        expected: *current,
        successor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn record(state: ArtifactState) -> LifecycleRecord {
        LifecycleRecord {
            identity: ArtifactIdentity {
                namespace: 1,
                artifact: 2,
                version: 3,
                digest: [4; 32],
                generation: 7,
                state,
            },
            qualified: true,
            authorized: true,
            dependency_count: Some(0),
            pinned_count: Some(0),
        }
    }
    #[test]
    fn exact_predecessor_and_transition_order() {
        let current = record(ArtifactState::Validated);
        let proposal = plan_transition(&current, current.identity, Transition::Activate).unwrap();
        assert_eq!(proposal.expected(), &current);
        assert_eq!(
            proposal.successor().identity,
            ArtifactIdentity {
                state: ArtifactState::Active,
                generation: 8,
                ..current.identity
            }
        );
        let stale = ArtifactIdentity {
            digest: [5; 32],
            ..current.identity
        };
        assert_eq!(
            plan_transition(&current, stale, Transition::Retire),
            Err(LifecycleError::Stale)
        );
        assert_eq!(
            plan_transition(&current, current.identity, Transition::Retire),
            Err(LifecycleError::UnsupportedTransition)
        );
        let mut draining = record(ArtifactState::Draining);
        draining.pinned_count = None;
        assert_eq!(
            plan_transition(&draining, draining.identity, Transition::Retire),
            Err(LifecycleError::DependenciesOpen)
        );
        draining.authorized = false;
        assert_eq!(
            plan_transition(&draining, draining.identity, Transition::Retire),
            Err(LifecycleError::Denied)
        );
        let mut max = current;
        max.identity.generation = u64::MAX;
        assert_eq!(
            plan_transition(&max, max.identity, Transition::Activate),
            Err(LifecycleError::Exhausted)
        );
        max.qualified = false;
        assert_eq!(
            plan_transition(&max, max.identity, Transition::Activate),
            Err(LifecycleError::NotQualified)
        );
    }
    #[test]
    fn full_state_transition_and_evidence_matrix() {
        use ArtifactState::*;
        let mut cases = 0;
        for state in [Staged, Validated, Active, Draining, Retired] {
            for transition in [
                Transition::Validate,
                Transition::Activate,
                Transition::Drain,
                Transition::Retire,
            ] {
                for qualified in [false, true] {
                    for authorized in [false, true] {
                        for dep in [None, Some(0), Some(1)] {
                            for pin in [None, Some(0), Some(1)] {
                                let mut r = record(state);
                                r.qualified = qualified;
                                r.authorized = authorized;
                                r.dependency_count = dep;
                                r.pinned_count = pin;
                                let expected = match (state, transition) {
                                    (Staged, Transition::Validate) if qualified => Ok(Validated),
                                    (Staged, Transition::Validate) => {
                                        Err(LifecycleError::NotQualified)
                                    }
                                    (Validated, Transition::Activate) if !qualified => {
                                        Err(LifecycleError::NotQualified)
                                    }
                                    (Validated, Transition::Activate) if authorized => Ok(Active),
                                    (Validated, Transition::Activate) => {
                                        Err(LifecycleError::Denied)
                                    }
                                    (Active, Transition::Drain) if authorized => Ok(Draining),
                                    (Active, Transition::Drain) => Err(LifecycleError::Denied),
                                    (Draining, Transition::Retire) if !authorized => {
                                        Err(LifecycleError::Denied)
                                    }
                                    (Draining, Transition::Retire)
                                        if dep == Some(0) && pin == Some(0) =>
                                    {
                                        Ok(Retired)
                                    }
                                    (Draining, Transition::Retire) => {
                                        Err(LifecycleError::DependenciesOpen)
                                    }
                                    _ => Err(LifecycleError::UnsupportedTransition),
                                };
                                let actual = plan_transition(&r, r.identity, transition);
                                assert_eq!(
                                    actual.map(|p| {
                                        assert_eq!(p.expected(), &r);
                                        assert_eq!(p.successor().identity.generation, 8);
                                        p.successor().identity.state
                                    }),
                                    expected
                                );
                                cases += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(cases, 720);
    }
}
