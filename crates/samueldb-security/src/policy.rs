//! The restricted G1-V local policy branch. No AUTH1 evaluation, policy admin,
//! dynamic revision activation, issuer lookup or remote authorization.

use crate::{denied, Action, PermissionSet, Q0FieldPolicy};
use samueldb_core::context::{LocalContext, Namespace, OperationPermit, PortPhase};
use samueldb_error::Result;

/// Trusted embedding input shape (inert). Only an exact Core open invocation
/// can bind the same context to an instance, and only a live operation permits
/// checking the policy later. The policy is immutable for that instance.
#[derive(Clone, Copy)]
pub struct LocalPolicy<'scope> {
    context: LocalContext,
    permissions: PermissionSet<'scope>,
    q0: Option<Q0FieldPolicy<'scope>>,
}

impl<'scope> LocalPolicy<'scope> {
    pub const fn new(context: LocalContext, permissions: PermissionSet<'scope>) -> Self {
        Self {
            context,
            permissions,
            q0: None,
        }
    }

    /// Optional trusted host policy input. Merely declaring these facts
    /// does not select or activate any Q0 runtime, caller, or attempt.
    pub const fn with_q0_fields(mut self, policy: Q0FieldPolicy<'scope>) -> Self {
        self.q0 = Some(policy);
        self
    }
    pub(crate) const fn q0_fields(self) -> Option<Q0FieldPolicy<'scope>> {
        self.q0
    }
    pub(crate) fn validate_q0_fields(
        self,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        if let Some(policy) = self.q0 {
            policy.validate(g)?;
        }
        Ok(())
    }

    pub const fn context(self) -> LocalContext {
        self.context
    }

    pub(crate) const fn permissions(self) -> PermissionSet<'scope> {
        self.permissions
    }

    pub(crate) fn check_open_context(self, actual: LocalContext) -> Result<()> {
        if actual != self.context || actual.namespace() != Namespace::Main {
            return Err(denied());
        }
        self.permissions
            .check_action(PortPhase::Open, Action::OpenVolatile)
    }

    pub(crate) fn check_current(
        self,
        permit: &OperationPermit<'_, '_>,
        action: Action,
    ) -> Result<()> {
        // Exact local scope and action refusal are before observing the gate
        // or touching catalog, payload or provider work.
        if permit.local() != self.context || permit.local().namespace() != Namespace::Main {
            return Err(denied());
        }
        self.permissions.check_action(permit.phase(), action)?;
        permit.validate_current()
    }
}

/// Provisioned synthetic mode-3 policy0. Distinct from G1V and bound by the
/// owner to a single actual open. No credentials or live policy management.
/// One-way revocation prevents stale borrowed authorization from being used.
#[cfg(feature = "d1c-id1")]
pub struct DurablePolicy<'s> {
    store: samueldb_core::database_id::StoreId,
    scope: samueldb_core::context::DurableScope,
    principal: [u8; 16],
    actions: crate::DurableActionSet,
    objects: crate::ObjectScope<'s>,
    revoked: std::sync::atomic::AtomicBool,
}
#[cfg(feature = "d1c-id1")]
impl<'s> DurablePolicy<'s> {
    pub fn new(
        store: samueldb_core::database_id::StoreId,
        scope: samueldb_core::context::DurableScope,
        principal: [u8; 16],
        actions: crate::DurableActionSet,
        objects: crate::ObjectScope<'s>,
    ) -> Result<Self> {
        if principal == [0; 16] || !actions.contains(crate::DurableAction::Open) {
            return Err(denied());
        }
        Ok(Self {
            store,
            scope,
            principal,
            actions,
            objects,
            revoked: std::sync::atomic::AtomicBool::new(false),
        })
    }
    pub fn revoke(&self) {
        self.revoked
            .store(true, std::sync::atomic::Ordering::Release);
    }
    pub(crate) fn current(&self) -> Result<()> {
        if self.revoked.load(std::sync::atomic::Ordering::Acquire) {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub const fn scope(&self) -> samueldb_core::context::DurableScope {
        self.scope
    }
    pub const fn store(&self) -> samueldb_core::database_id::StoreId {
        self.store
    }
    pub const fn principal(&self) -> [u8; 16] {
        self.principal
    }
    pub(crate) const fn actions(&self) -> crate::DurableActionSet {
        self.actions
    }
    pub(crate) const fn objects(&self) -> crate::ObjectScope<'s> {
        self.objects
    }
}
