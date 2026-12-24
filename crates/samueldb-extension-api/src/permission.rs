//! Inert current execution/release proposal checks. Separate evidence, no
//! callable handles, authorized publication, private bytes or actual grant.
use crate::{ArtifactIdentity, ArtifactState, LifecycleRecord};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvocationScope {
    pub principal: u128,
    pub purpose: u64,
    pub scope: u128,
    pub recipient: u128,
    pub epoch: u64,
}
impl InvocationScope {
    fn valid(self) -> bool {
        self.principal != 0 && self.scope != 0 && self.recipient != 0
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivateResultIdentity {
    pub identity: u128,
    pub artifact: ArtifactIdentity,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecisionFact {
    Allowed,
    Denied,
    Unknown,
}

/// Separate inert owner-observations. Neither variant is actual permission.
/// A release fact also binds exact staged result identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthorizationFact {
    Execution {
        artifact: ArtifactIdentity,
        scope: InvocationScope,
        decision: DecisionFact,
    },
    Release {
        result: PrivateResultIdentity,
        scope: InvocationScope,
        decision: DecisionFact,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PermissionError {
    Denied,
    Unknown,
}

/// The exact candidate invocation binding, externally unconstructible. It is
/// not a capability and conveys no authority to execute or publish.
/// ```compile_fail
/// use samueldb_extension_api::ExecutionProposal;
/// let _ = ExecutionProposal { artifact: unreachable!(), scope: unreachable!() };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExecutionProposal {
    artifact: ArtifactIdentity,
    scope: InvocationScope,
}
impl ExecutionProposal {
    pub const fn artifact(&self) -> ArtifactIdentity {
        self.artifact
    }
    pub const fn scope(&self) -> InvocationScope {
        self.scope
    }
}
/// Release eligibility proposal alone, not even a private result container.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReleaseProposal {
    invocation: ExecutionProposal,
    result: PrivateResultIdentity,
}
impl ReleaseProposal {
    pub const fn invocation(&self) -> &ExecutionProposal {
        &self.invocation
    }
    pub const fn result(&self) -> PrivateResultIdentity {
        self.result
    }
}

fn check_active(
    current: &LifecycleRecord,
    expected: ArtifactIdentity,
    scope: InvocationScope,
) -> Result<(), PermissionError> {
    if !expected.valid()
        || !scope.valid()
        || expected != current.identity
        || current.identity.state != ArtifactState::Active
        || !current.qualified
    {
        return Err(PermissionError::Denied);
    }
    Ok(())
}
fn check_decision(decision: DecisionFact) -> Result<(), PermissionError> {
    match decision {
        DecisionFact::Allowed => Ok(()),
        DecisionFact::Denied => Err(PermissionError::Denied),
        DecisionFact::Unknown => Err(PermissionError::Unknown),
    }
}

/// Exact Active artifact and independently observed execution scope. The
/// lifecycle authorization flag is not an execution/release fact.
pub fn plan_execution(
    current: &LifecycleRecord,
    expected: ArtifactIdentity,
    scope: InvocationScope,
    fact: Option<AuthorizationFact>,
) -> Result<ExecutionProposal, PermissionError> {
    check_active(current, expected, scope)?;
    match fact.ok_or(PermissionError::Unknown)? {
        AuthorizationFact::Execution {
            artifact,
            scope: observed_scope,
            decision,
        } if artifact == expected && observed_scope == scope => check_decision(decision)?,
        _ => return Err(PermissionError::Denied),
    }
    Ok(ExecutionProposal {
        artifact: expected,
        scope,
    })
}
/// Require original complete scope, same Active artifact generation, exact
/// private result identity, and independent current release fact.
pub fn plan_release(
    current: &LifecycleRecord,
    original: &ExecutionProposal,
    result: PrivateResultIdentity,
    fact: Option<AuthorizationFact>,
) -> Result<ReleaseProposal, PermissionError> {
    check_active(current, original.artifact, original.scope)?;
    if result.identity == 0 || result.artifact != original.artifact {
        return Err(PermissionError::Denied);
    }
    match fact.ok_or(PermissionError::Unknown)? {
        AuthorizationFact::Release {
            result: observed_result,
            scope,
            decision,
        } if result == observed_result && original.scope == scope => check_decision(decision)?,
        _ => return Err(PermissionError::Denied),
    }
    Ok(ReleaseProposal {
        invocation: *original,
        result,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_execution_and_independent_release_proposals() {
        let current = LifecycleRecord {
            identity: ArtifactIdentity {
                namespace: 1,
                artifact: 2,
                version: 3,
                digest: [4; 32],
                generation: 7,
                state: ArtifactState::Active,
            },
            qualified: true,
            authorized: true,
            dependency_count: None,
            pinned_count: None,
        };
        let scope = InvocationScope {
            principal: 5,
            purpose: 6,
            scope: 7,
            recipient: 8,
            epoch: 9,
        };
        let exec = AuthorizationFact::Execution {
            artifact: current.identity,
            scope,
            decision: DecisionFact::Allowed,
        };
        let original = plan_execution(&current, current.identity, scope, Some(exec)).unwrap();
        let result = PrivateResultIdentity {
            identity: 10,
            artifact: current.identity,
        };
        let release = AuthorizationFact::Release {
            result,
            scope,
            decision: DecisionFact::Allowed,
        };
        assert_eq!(
            plan_release(&current, &original, result, Some(exec)),
            Err(PermissionError::Denied)
        );
        assert_eq!(
            plan_release(&current, &original, result, None),
            Err(PermissionError::Unknown)
        );
        assert_eq!(
            plan_release(
                &current,
                &original,
                result,
                Some(AuthorizationFact::Release {
                    result,
                    scope: InvocationScope {
                        recipient: 99,
                        ..scope
                    },
                    decision: DecisionFact::Allowed
                })
            ),
            Err(PermissionError::Denied)
        );
        assert_eq!(
            plan_release(
                &current,
                &original,
                PrivateResultIdentity {
                    identity: 11,
                    ..result
                },
                Some(release)
            ),
            Err(PermissionError::Denied)
        );
        let drained = LifecycleRecord {
            identity: ArtifactIdentity {
                state: ArtifactState::Draining,
                generation: 8,
                ..current.identity
            },
            ..current
        };
        assert_eq!(
            plan_release(&drained, &original, result, Some(release)),
            Err(PermissionError::Denied)
        );
        let proposal = plan_release(&current, &original, result, Some(release)).unwrap();
        assert_eq!(proposal.invocation(), &original);
        assert_eq!(proposal.result(), result);
    }
}
