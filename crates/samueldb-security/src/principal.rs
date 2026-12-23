//! Exact live-incarnation binding for the trusted synthetic host. Public raw
//! principal/scope labels are not authority and cannot reconstruct the binding.

use crate::{denied, Action, LocalPolicy};
use samueldb_core::context::{OpenPermit, OperationPermit};
use samueldb_core::database_id::{HostRootIdentity, InstanceIdentity};
use samueldb_core::ValidatedOpenContext;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use samueldb_types::TypeContext;

/// The owner-local bound synthetic principal is not Clone, Default, a public
/// raw-ID constructor, or a serialized credential. It retains the original
/// qualified host borrow. An actual operation additionally requires the exact
/// live current Core permit; an initialize candidate cannot use it before a
/// successful open.
/// ```compile_fail
/// use samueldb_security::LocalPrincipal;
/// let _forged = LocalPrincipal { identity: (), policy: () };
/// ```
pub struct LocalPrincipal<'host, 'owner, 'scope> {
    identity: InstanceIdentity<'host, 'owner>,
    policy: LocalPolicy<'scope>,
    q0_types: Option<TypeContext>,
}

impl<'host, 'owner, 'scope> LocalPrincipal<'host, 'owner, 'scope> {
    /// Called only by the independently selected local engine during its
    /// actual OpenPermit invocation. This is candidate custody of the checked
    /// binding, not proof of successful Ready or permission for a future call.
    /// The OpenPermit is temporary, so project only its inert same-instance
    /// identity onto the independently held original host registry view.
    pub fn bind_open(
        permit: &OpenPermit<'_, 'owner>,
        context: &ValidatedOpenContext<'host, 'owner, '_>,
        policy: LocalPolicy<'scope>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<Self> {
        if permit.local() != context.local() || permit.identity().scope() != context.local().scope()
        {
            return Err(denied());
        }
        policy.check_open_context(permit.local())?;
        let identity = permit.identity().project_for_host(context.view())?;
        // Meter immutable host policy facts using the already supplied
        // operation grant. No new reserve, provider call or quota authority.
        policy.permissions().validate(grant)?;
        policy.validate_q0_fields(grant)?;
        let q0_types = if policy.q0_fields().is_some() {
            Some(TypeContext::from_effective(
                context.capabilities().effective(),
            )?)
        } else {
            None
        };
        Ok(Self {
            identity,
            policy,
            q0_types,
        })
    }

    /// Long-lived embedded owner form for EnginePort::initialize's temporary
    /// ValidatedOpenContext. Check that context's original root before using
    /// the independently retained identity-only host root. Neither projection
    /// extends the OpenPermit lifetime or creates an operation grant.
    pub fn bind_open_for_host(
        permit: &OpenPermit<'_, 'owner>,
        context: &ValidatedOpenContext<'_, 'owner, '_>,
        host: &HostRootIdentity<'host, 'owner>,
        policy: LocalPolicy<'scope>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<Self> {
        if permit.local() != context.local() || permit.identity().scope() != context.local().scope()
        {
            return Err(denied());
        }
        policy.check_open_context(permit.local())?;
        permit.identity().project_for_host(context.view())?;
        let identity = permit.identity().project_to_host(host)?;
        policy.permissions().validate(grant)?;
        policy.validate_q0_fields(grant)?;
        let q0_types = if policy.q0_fields().is_some() {
            Some(TypeContext::from_effective(
                context.capabilities().effective(),
            )?)
        } else {
            None
        };
        Ok(Self {
            identity,
            policy,
            q0_types,
        })
    }

    pub(crate) fn check_current(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        action: Action,
    ) -> Result<()> {
        if !self.identity.same_instance(permit.identity()) {
            return Err(denied());
        }
        self.policy.check_current(permit, action)
    }

    pub(crate) const fn policy(&self) -> LocalPolicy<'scope> {
        self.policy
    }

    /// This exact admitted type context is captured at original open, never
    /// reconstructed from the caller's inert layout claim.
    pub(crate) const fn q0_types(&self) -> Option<TypeContext> {
        self.q0_types
    }

    /// Disposal-only identity check for the actual original Core cleanup
    /// permit. It does not establish a live operation or new publication.
    pub fn matches_cleanup(
        &self,
        permit: &samueldb_core::context::CleanupPermit<'_, 'owner>,
    ) -> bool {
        self.identity.same_instance(permit.identity()) && self.policy.context() == permit.local()
    }
}

/// Exact mode3 owner-bound policy, original root/incarnation, persisted store
/// and scope. Project only original host identity, never extend permit lifetime.
#[cfg(feature = "d1c-id1")]
pub struct DurablePrincipal<'h, 'a, 's> {
    identity: InstanceIdentity<'h, 'a>,
    provider: [u8; 32],
    generation: u64,
    policy: &'s crate::DurablePolicy<'s>,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a, 's> DurablePrincipal<'h, 'a, 's> {
    pub fn bind_open(
        policy: &'s crate::DurablePolicy<'s>,
        permit: &samueldb_core::context::DurableOpenPermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        policy.current()?;
        if policy.scope() != permit.scope()
            || policy.store() != permit.identity().store_id()
            || !permit.same_ledger(grant)
        {
            return Err(denied());
        }
        grant.consume_work(1)?;
        crate::PermissionSet::validate_objects(policy.objects(), grant)?;
        let identity = permit.identity().instance().project_to_host(host)?;
        policy.current()?;
        Ok(Self {
            identity,
            provider: permit.identity().provider(),
            generation: permit.identity().generation(),
            policy,
        })
    }
    pub(crate) fn check_current(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        action: crate::DurableAction,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current()?;
        attempt.validate_current()?;
        if !self.identity.same_instance(attempt.identity().instance())
            || self.provider != attempt.identity().provider()
            || self.generation != attempt.identity().generation()
            || self.policy.store() != attempt.identity().store_id()
            || self.policy.scope() != attempt.scope()
            || !attempt.same_ledger(grant)
            || !self.policy.actions().contains(action)
            || !action.permits_phase(attempt.phase())
        {
            return Err(denied());
        }
        if matches!(
            action,
            crate::DurableAction::Reserve
                | crate::DurableAction::Commit
                | crate::DurableAction::Resolve
        ) {
            let original = attempt.original().ok_or_else(denied)?;
            if original.store_id() != self.policy.store()
                || original.scope().tenant() != self.policy.scope().tenant()
                || original.scope().client() != self.policy.scope().client()
                || (action != crate::DurableAction::Resolve
                    && original.scope() != self.policy.scope())
                || (action == crate::DurableAction::Reserve && original.kind() != "d1c.create")
            {
                return Err(denied());
            }
        }
        Ok(())
    }
    pub(crate) fn object_constraint(
        &self,
        name: &str,
        grant: &mut RequestGrant<'a>,
    ) -> Result<crate::permission::ObjectConstraint> {
        crate::PermissionSet::new(crate::ActionSet::empty(), self.policy.objects())
            .name_constraint(name, grant)
    }
}

#[cfg(feature = "historical-point-policy-fixture")]
impl<'a> DurablePrincipal<'_, 'a, '_> {
    // Exact original instance, not the copied labels alone. Ordinary
    // DurableAction bits are deliberately not projected into history rights.
    pub(crate) fn check_historical_fixture_identity(
        &self,
        identity: &samueldb_core::database_id::DurableIdentity<'_, 'a>,
        scope: samueldb_core::context::DurableScope,
    ) -> Result<()> {
        if !self.identity.same_instance(identity.instance())
            || self.provider != identity.provider()
            || self.generation != identity.generation()
            || self.policy.store() != identity.store_id()
            || self.policy.scope() != scope
        {
            return Err(denied());
        }
        Ok(())
    }
    /// Separate mutable current-owner status from immutable identity. The
    /// historical fixture gate can mirror an observed exact-owner refusal
    /// only after it independently verifies original registration/lineage.
    pub(crate) fn historical_fixture_owner_current(&self) -> Result<()> {
        self.policy.current()
    }
}

#[cfg(feature = "d1c-id1")]
impl<'a> DurablePrincipal<'_, 'a, '_> {
    /// Validate inert historical policy metadata against the actual original
    /// current Core open invocation, exact grant lineage and ordinary policy
    /// owner. Same copied source/owner labels from another root cannot pass. This is a narrow
    /// prerequisite only; it neither proves a live historical lease nor
    /// grants a history action or release, and does not co-serialize ordinary
    /// policy revocation with any future historical gate.
    pub fn validate_historical_policy_basis(
        &self,
        permit: &samueldb_core::context::DurableOpenPermit<'_, 'a>,
        policy: crate::HistoricalReadPolicy<'_>,
        request: crate::HistoricalReadRequest<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current()?;
        let source = policy.source();
        let identity = permit.identity();
        let scope = permit.scope();
        if !permit.same_ledger(g)
            || !self.identity.same_instance(identity.instance())
            || self.provider != identity.provider()
            || self.generation != identity.generation()
            || self.policy.store() != identity.store_id()
            || self.policy.scope() != scope
            || policy.principal() != self.policy.principal()
            || source.store != identity.store_id()
            || source.scope != scope
            || source.provider != identity.provider()
            || source.provider_generation != identity.generation()
        {
            return Err(denied());
        }
        policy.check_scope(request, g)?;
        self.policy.current()
    }
}

#[cfg(feature = "d1c-id1")]
impl<'a> DurablePrincipal<'_, 'a, '_> {
    /// Narrow source metadata prerequisite when an actual original open
    /// invocation exists. Does not grant restore/export or target creation,
    /// prove archive lease, physical root or writer, or co-serialize policy
    /// revocation with publication. An offline archive still needs its own
    /// independently reviewed current Security authority; do not bootstrap
    /// it from old archive credentials.
    pub fn validate_restore_source_basis(
        &self,
        permit: &samueldb_core::context::DurableOpenPermit<'_, 'a>,
        policy: crate::RestoreSourcePolicy,
        request: crate::RestorePolicyRequest,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current()?;
        let source = policy.source();
        let identity = permit.identity();
        let scope = permit.scope();
        if !permit.same_ledger(g)
            || !self.identity.same_instance(identity.instance())
            || self.provider != identity.provider()
            || self.generation != identity.generation()
            || self.policy.store() != identity.store_id()
            || self.policy.scope() != scope
            || self.policy.principal() != policy.principal()
            || source.store != identity.store_id()
            || source.scope != scope
            || source.provider != identity.provider()
            || source.provider_generation != identity.generation()
        {
            return Err(denied());
        }
        policy.check_scope(request, g)?;
        self.policy.current()
    }
}
