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

/// Selected owner-bound private settlement authority. This is neither a
/// portable credential nor a public result. It binds to the exact original
/// actual Core open, original ordinary owner's current status, separately
/// provisioned private authorization, and original Registry root/incarnation.
/// ```compile_fail
/// use samueldb_security::BoundPrivateSettlementPolicy;
/// fn forge<'h,'a,'s,'v>() -> BoundPrivateSettlementPolicy<'h,'a,'s,'v> {
///     BoundPrivateSettlementPolicy { identity: todo!(), provider: todo!(), generation: todo!(), original_policy: todo!(), private_policy: todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-settlement-fixture")]
pub struct BoundPrivateSettlementPolicy<'h, 'a, 's, 'v> {
    identity: InstanceIdentity<'h, 'a>,
    provider: [u8; 32],
    generation: u64,
    original_policy: &'s crate::DurablePolicy<'s>,
    private_policy: &'v crate::PrivateSettlementPolicy<'v>,
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl<'h, 'a, 's> DurablePrincipal<'h, 'a, 's> {
    /// Independently reviewed explicit private policy is mandatory. Bind it
    /// once during the selected original Core settlement invocation, using
    /// the actual principal originally captured at open. No source/ordinary
    /// permission or raw copied identity can perform this binding.
    pub fn bind_private_settlement<'v>(
        &self,
        policy: &'v crate::PrivateSettlementPolicy<'v>,
        permit: &samueldb_core::PrivateSettlementPermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        observed: crate::PrivateSettlementScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<BoundPrivateSettlementPolicy<'h, 'a, 's, 'v>> {
        self.policy.current()?;
        policy.current()?;
        let id = permit.identity();
        if !permit.same_ledger(grant)
            || !self.identity.same_instance(id.instance())
            || self.provider != id.provider()
            || self.generation != id.generation()
            || self.policy.scope() != permit.original().scope()
            || self.policy.store() != id.store_id()
            || observed.successor_generation == id.generation()
        {
            return Err(denied());
        }
        let identity = id.instance().project_to_host(host)?;
        let bound = BoundPrivateSettlementPolicy {
            identity,
            provider: self.provider,
            generation: self.generation,
            original_policy: self.policy,
            private_policy: policy,
        };
        bound.authorize_handoff(permit, observed, grant)?;
        policy.bind_once()?;
        self.policy.current()?;
        permit.validate_current()?;
        Ok(bound)
    }
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl<'a> BoundPrivateSettlementPolicy<'_, 'a, '_, '_> {
    /// Re-evaluate live policy during exact selected owner callback, including
    /// original scope/operation, nonreused settlement ID, independent successor
    /// identity and complete plan/preimage bytes. This check is not durable
    /// settlement, physical exclusion or successor admission. The static owner
    /// must supply the correctly observed actual current policy scope, never
    /// reconstruct authority by copying untrusted request metadata. Repeat at
    /// each designated selected owner boundary; no portable permit is minted.
    pub fn authorize_handoff(
        &self,
        permit: &samueldb_core::PrivateSettlementPermit<'_, 'a>,
        observed: crate::PrivateSettlementScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.original_policy.current()?;
        permit.validate_current()?;
        let id = permit.identity();
        if !permit.same_ledger(grant)
            || !self.identity.same_instance(id.instance())
            || self.provider != id.provider()
            || self.generation != id.generation()
            || self.original_policy.store() != id.store_id()
            || self.original_policy.scope() != permit.original().scope()
            || self.original_policy.principal() != observed.principal
            || observed.original != permit.original()
            || observed.settlement_id != permit.settlement_id()
            || observed.successor_owner != permit.successor_provider()
            || observed.successor_generation != permit.successor_generation()
        {
            return Err(denied());
        }
        grant.check_input_bytes(crate::units(permit.basis().len())?)?;
        grant.consume_work(crate::units(permit.basis().len())?)?;
        if observed.plan != permit.basis() {
            return Err(denied());
        }
        self.private_policy.check_scope(observed, grant)?;
        self.original_policy.current()?;
        permit.validate_current()
    }
}

/// Opaque independently bound, currently revocable private successor policy.
/// It is deliberately not the old DurablePrincipal, settlement policy or a
/// portable credential; it cannot mint a writer or operation permit.
/// ```compile_fail
/// use samueldb_security::BoundPrivateExecutionPolicy;
/// fn forge<'h,'a,'s>() -> BoundPrivateExecutionPolicy<'h,'a,'s> {
///     BoundPrivateExecutionPolicy { successor: todo!(), original: todo!(), policy: todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-successor-fixture")]
pub struct BoundPrivateExecutionPolicy<'h, 'a, 's> {
    successor: InstanceIdentity<'h, 'a>,
    original: InstanceIdentity<'h, 'a>,
    policy: &'s crate::PrivateExecutionPolicy<'s>,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl<'h, 'a, 's> BoundPrivateExecutionPolicy<'h, 'a, 's> {
    /// Bind once to the exact genuine selected S5 Core invocation and its
    /// independently reviewed successor policy. Both original and successor
    /// identities must project onto this independently retained same root.
    pub fn bind(
        policy: &'s crate::PrivateExecutionPolicy<'s>,
        permit: &samueldb_core::PrivateSuccessorPermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        observed: crate::PrivateExecutionScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        policy.current(false)?;
        permit.validate_current()?;
        if !permit.same_ledger(grant) {
            return Err(denied());
        }
        let successor = permit.identity().instance().project_to_host(host)?;
        let original = permit
            .original_identity()
            .instance()
            .project_to_host(host)?;
        if successor.same_instance(&original) {
            return Err(denied());
        }
        let bound = Self {
            successor,
            original,
            policy,
        };
        bound.authorize_admission(permit, observed, grant)?;
        policy.bind_once()?;
        permit.validate_current()?;
        policy.current(false)?;
        Ok(bound)
    }
    fn check(
        &self,
        permit: &samueldb_core::PrivateSuccessorPermit<'_, 'a>,
        observed: crate::PrivateExecutionScope<'_>,
        dispatch: bool,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current(dispatch)?;
        permit.validate_current()?;
        let id = permit.identity();
        let old = permit.original_identity();
        let h = observed.handoff;
        if !permit.same_ledger(grant)
            || !self.successor.same_instance(id.instance())
            || !self.original.same_instance(old.instance())
            || self.successor.same_instance(&self.original)
            || id.store_id() != h.original.store_id()
            || old.store_id() != id.store_id()
            || id.incarnation() != observed.successor_incarnation
            || old.incarnation() >= id.incarnation()
            || old.provider() != observed.original_provider
            || old.generation() != observed.original_generation
            || id.provider() != h.successor_owner
            || id.generation() != h.successor_generation
            || h.original != permit.original()
            || h.successor != permit.next()
            || h.settlement_id != permit.settlement_id()
        {
            return Err(denied());
        }
        let n = crate::units(permit.basis().len())?
            .checked_add(crate::units(permit.record().len())?)
            .ok_or_else(denied)?;
        grant.check_input_bytes(n)?;
        grant.consume_work(n)?;
        if permit.basis() != h.plan || permit.record() != observed.record {
            return Err(denied());
        }
        self.policy.check_scope(observed, dispatch, grant)?;
        permit.validate_current()?;
        self.policy.current(dispatch)
    }
    /// Current exact S5 private qualification check. Repeat before the
    /// selected transition; local revocation observation is not atomic with
    /// future physical writes or any public result.
    pub fn authorize_admission(
        &self,
        permit: &samueldb_core::PrivateSuccessorPermit<'_, 'a>,
        observed: crate::PrivateExecutionScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check(permit, observed, false, grant)
    }
    /// Only a current selected S5 review of independent future dispatch
    /// entitlement. No actual next effect can be authorized by this S5
    /// permit; future dispatch requires own genuine current attempt and
    /// independent authorization recheck.
    pub fn check_dispatch_precondition(
        &self,
        permit: &samueldb_core::PrivateSuccessorPermit<'_, 'a>,
        observed: crate::PrivateExecutionScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check(permit, observed, true, grant)
    }
}

/// Selected actual private dispatch authorization. Holds the exact fresh
/// Core permit and independently bound current successor policy only. It is
/// not a receipt, durable outcome, or writable provider. Cannot be forged,
/// detached, serialized, copied, or used with a different dispatch.
/// ```compile_fail
/// use samueldb_security::PrivateDispatchAuthorization;
/// fn forge<'x,'p,'h,'a,'s>() -> PrivateDispatchAuthorization<'x,'p,'h,'a,'s> {
///     PrivateDispatchAuthorization { owner: todo!(), permit: todo!(), phase: todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-dispatch-fixture")]
#[must_use]
pub struct PrivateDispatchAuthorization<'x, 'p, 'h, 'a, 's> {
    owner: &'x BoundPrivateExecutionPolicy<'h, 'a, 's>,
    permit: &'x samueldb_core::PrivateDispatchPermit<'p, 'a>,
    phase: DispatchAuthorizationPhase,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
enum DispatchAuthorizationPhase {
    Ready,
    Armed,
    Observed,
    Refused,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'h, 'a, 's> BoundPrivateExecutionPolicy<'h, 'a, 's> {
    fn check_actual_dispatch(
        &self,
        permit: &samueldb_core::PrivateDispatchPermit<'_, 'a>,
        observed: crate::PrivateExecutionScope<'_>,
        expected: samueldb_core::PrivateDispatchPhase,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current(true)?;
        permit.validate_current()?;
        let id = permit.identity();
        let old = permit.original_identity();
        let h = observed.handoff;
        if permit.phase() != expected
            || !permit.same_ledger(grant)
            || !self.successor.same_instance(id.instance())
            || !self.original.same_instance(old.instance())
            || self.successor.same_instance(&self.original)
            || id.store_id() != h.original.store_id()
            || old.store_id() != id.store_id()
            || id.incarnation() != observed.successor_incarnation
            || old.incarnation() >= id.incarnation()
            || old.provider() != observed.original_provider
            || old.generation() != observed.original_generation
            || id.provider() != h.successor_owner
            || id.generation() != h.successor_generation
            || h.original != permit.original()
            || h.successor != permit.next()
            || h.settlement_id != permit.settlement_id()
            || permit.child_sequence() == 0
        {
            return Err(denied());
        }
        let n = crate::units(permit.basis().len())?
            .checked_add(crate::units(permit.record().len())?)
            .ok_or_else(denied)?;
        grant.check_input_bytes(n)?;
        grant.consume_work(n)?;
        if permit.basis() != h.plan || permit.record() != observed.record {
            return Err(denied());
        }
        self.policy.check_scope(observed, true, grant)?;
        permit.validate_current()?;
        if permit.phase() != expected {
            return Err(denied());
        }
        self.policy.current(true)
    }
    /// Exact current preflight only: validates separately reviewed dispatch
    /// right and physical plan identities during Prepared, without issuing
    /// any actual dispatch authorization or consuming the one-use marker.
    pub fn check_dispatch_preflight(
        &self,
        permit: &samueldb_core::PrivateDispatchPermit<'_, 'a>,
        observed: crate::PrivateExecutionScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_actual_dispatch(
            permit,
            observed,
            samueldb_core::PrivateDispatchPhase::Prepared,
            grant,
        )
    }
    /// One genuine fresh selected private dispatch, not the previous S5
    /// prospective rights check. Exact current original owner and successor
    /// root, independent dispatch rights, original S4 record, full plan and
    /// distinct exact fresh operation must match before one-use issuance.
    pub fn authorize_dispatch<'x, 'p>(
        &'x self,
        permit: &'x samueldb_core::PrivateDispatchPermit<'p, 'a>,
        observed: crate::PrivateExecutionScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PrivateDispatchAuthorization<'x, 'p, 'h, 'a, 's>> {
        self.check_actual_dispatch(
            permit,
            observed,
            samueldb_core::PrivateDispatchPhase::DispatchPending,
            grant,
        )?;
        self.policy.bind_dispatch_once()?;
        permit.validate_current()?;
        self.policy.current(true)?;
        Ok(PrivateDispatchAuthorization {
            owner: self,
            permit,
            phase: DispatchAuthorizationPhase::Ready,
        })
    }
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'a> PrivateDispatchAuthorization<'_, '_, '_, 'a, '_> {
    /// Arm once, immediately before the separately owned physical effect.
    /// Any error after entry is sticky refusal and no repeated arm is allowed.
    pub fn recheck_before_effect(&mut self, grant: &mut RequestGrant<'a>) -> Result<()> {
        if self.phase != DispatchAuthorizationPhase::Ready {
            return Err(denied());
        }
        self.phase = DispatchAuthorizationPhase::Refused;
        self.owner.check_actual_dispatch(
            self.permit,
            self.owner.policy.exact_scope(),
            samueldb_core::PrivateDispatchPhase::DispatchPending,
            grant,
        )?;
        self.phase = DispatchAuthorizationPhase::Armed;
        Ok(())
    }
    /// Recheck current original dispatch authorization after actual effect
    /// observations but before positive private terminal handling. Refusal
    /// after possible effect cannot imply abort, retry or resource release.
    /// Terminal actuality and accounting remain the other exact owners.
    pub fn recheck_outcome(&mut self, grant: &mut RequestGrant<'a>) -> Result<()> {
        if self.phase != DispatchAuthorizationPhase::Armed {
            return Err(denied());
        }
        self.phase = DispatchAuthorizationPhase::Refused;
        self.owner.check_actual_dispatch(
            self.permit,
            self.owner.policy.exact_scope(),
            samueldb_core::PrivateDispatchPhase::DispatchPending,
            grant,
        )?;
        self.phase = DispatchAuthorizationPhase::Observed;
        Ok(())
    }
}

/// Exact current selected post-row recovery policy, separately provisioned
/// and bound only to a genuine private known-commit owner. The earlier
/// dispatch right and authorization cannot be reused. No ordinary receipt
/// or general recovered model authority.
/// ```compile_fail
/// fn forge<'h,'a,'s>() -> samueldb_security::BoundPrivatePostterminalPolicy<'h,'a,'s> {
///   samueldb_security::BoundPrivatePostterminalPolicy { current: todo!(), original: todo!(), policy: todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct BoundPrivatePostterminalPolicy<'h, 'a, 's> {
    current: InstanceIdentity<'h, 'a>,
    original: InstanceIdentity<'h, 'a>,
    policy: &'s crate::PrivatePostterminalPolicy<'s>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'h, 'a, 's> BoundPrivatePostterminalPolicy<'h, 'a, 's> {
    /// Only a genuine selected Recovery phase may bind this independently
    /// reviewed scope. Full current physical bytes must be independently
    /// observed by the physical owner; Security checks only scope equality.
    pub fn bind(
        policy: &'s crate::PrivatePostterminalPolicy<'s>,
        permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        observed: crate::PrivatePostterminalScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        policy.current(false)?;
        permit.validate_current()?;
        if !permit.same_ledger(grant) {
            return Err(denied());
        }
        let current = permit.identity().instance().project_to_host(host)?;
        let original = permit
            .original_identity()
            .instance()
            .project_to_host(host)?;
        if current.same_instance(&original) {
            return Err(denied());
        }
        let bound = Self {
            current,
            original,
            policy,
        };
        bound.recheck_recovery(permit, observed, grant)?;
        policy.bind_once()?;
        permit.validate_current()?;
        policy.current(false)?;
        Ok(bound)
    }
    fn check(
        &self,
        permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
        observed: crate::PrivatePostterminalScope<'_>,
        retiring: bool,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current(retiring)?;
        permit.validate_current()?;
        let phase = if retiring {
            samueldb_core::PrivatePostStagePhase::Retirement
        } else {
            samueldb_core::PrivatePostStagePhase::Recovery
        };
        let id = permit.identity();
        let old = permit.original_identity();
        let stage = observed.stage;
        let h = stage.handoff;
        let prior = permit.prior_terminal();
        let c = observed.committed;
        if permit.phase() != phase
            || !permit.same_ledger(grant)
            || !self.current.same_instance(id.instance())
            || !self.original.same_instance(old.instance())
            || self.current.same_instance(&self.original)
            || id.store_id() != h.original.store_id()
            || id.store_id() != old.store_id()
            || id.incarnation() != stage.successor_incarnation
            || old.incarnation() >= id.incarnation()
            || old.provider() != stage.original_provider
            || old.generation() != stage.original_generation
            || id.provider() != h.successor_owner
            || id.generation() != h.successor_generation
            || permit.original() != h.original
            || permit.next() != h.successor
            || permit.settlement_id() != h.settlement_id
            || permit.terminal() != c
            || c.transaction == prior.transaction
            || c.wal_writer != prior.wal_writer
            || c.wal_object != prior.wal_object
            || prior.position.checked_add(1) != Some(c.position)
            || prior
                .wal_ordinal
                .checked_add(c.effect_count)
                .and_then(|v| v.checked_add(2))
                != Some(c.wal_ordinal)
            || permit.child_sequence() == 0
        {
            return Err(denied());
        }
        let n = crate::units(permit.basis().len())?
            .checked_add(crate::units(permit.record().len())?)
            .ok_or_else(denied)?;
        grant.check_input_bytes(n)?;
        grant.consume_work(n)?;
        if permit.basis() != h.plan || permit.record() != stage.record {
            return Err(denied());
        }
        self.policy.check_scope(observed, retiring, grant)?;
        permit.validate_current()?;
        if permit.phase() != phase {
            return Err(denied());
        }
        self.policy.current(retiring)
    }
    /// Current independent recovery/adoption authorization. Physical and
    /// logical checks remain owned by the actual selected static owner.
    pub fn recheck_recovery(
        &self,
        permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
        observed: crate::PrivatePostterminalScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check(permit, observed, false, grant)
    }
    /// Separately authorize one exact original dependency retirement only
    /// during actual selected Retirement, never while merely recovering.
    pub fn authorize_retirement(
        &self,
        permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
        observed: crate::PrivatePostterminalScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check(permit, observed, true, grant)?;
        self.policy.bind_retirement_once()?;
        permit.validate_current()?;
        self.policy.current(true)
    }
    /// Check the same original already selected retirement before and after
    /// owner effects. A refused recheck cannot infer cleanup or abort.
    pub fn recheck_retirement(
        &self,
        permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
        observed: crate::PrivatePostterminalScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.policy.retirement_bound() {
            return Err(denied());
        }
        self.check(permit, observed, true, grant)
    }
}

/// Opaque exact local whole-plan review policy binding. The original retired
/// root/claim, previous known row, canonical plan and actual independent
/// owner observations are required. No ordinary/public writer or receipt.
/// ```compile_fail
/// fn forge<'h,'a,'s>() -> samueldb_security::BoundPrivatePlanReviewPolicy<'h,'a,'s> {
///     samueldb_security::BoundPrivatePlanReviewPolicy { current:todo!(),original:todo!(),policy:todo!() }
/// }
/// ```
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub struct BoundPrivatePlanReviewPolicy<'h, 'a, 's> {
    current: InstanceIdentity<'h, 'a>,
    original: InstanceIdentity<'h, 'a>,
    policy: &'s crate::PrivatePlanReviewPolicy<'s>,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'h, 'a, 's> BoundPrivatePlanReviewPolicy<'h, 'a, 's> {
    /// Bind once to genuine exact post-retirement disposition. Both roots
    /// and complete independently observed owner scope must match.
    pub fn bind(
        policy: &'s crate::PrivatePlanReviewPolicy<'s>,
        permit: &samueldb_core::PrivatePlanDispositionPermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        observed: crate::PrivatePlanReviewScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        policy.current()?;
        permit.validate_current()?;
        if !permit.same_ledger(grant) {
            return Err(denied());
        }
        let current = permit.identity().instance().project_to_host(host)?;
        let original = permit
            .original_identity()
            .instance()
            .project_to_host(host)?;
        if current.same_instance(&original) {
            return Err(denied());
        }
        let b = Self {
            current,
            original,
            policy,
        };
        b.recheck(permit, observed, grant)?;
        policy.bind_once()?;
        permit.validate_current()?;
        policy.current()?;
        Ok(b)
    }
    /// Current exact review including after independent physical and
    /// semantic owner recheck; never authorize actual next dispatch.
    pub fn recheck(
        &self,
        permit: &samueldb_core::PrivatePlanDispositionPermit<'_, 'a>,
        observed: crate::PrivatePlanReviewScope<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current()?;
        permit.validate_current()?;
        let id = permit.identity();
        let old = permit.original_identity();
        let stage = observed.prior.stage;
        let h = stage.handoff;
        let c = observed.prior.committed;
        let prior = permit.prior_terminal();
        if !permit.same_ledger(grant)
            || !self.current.same_instance(id.instance())
            || !self.original.same_instance(old.instance())
            || self.current.same_instance(&self.original)
            || id.store_id() != h.original.store_id()
            || id.store_id() != old.store_id()
            || id.incarnation() != stage.successor_incarnation
            || old.incarnation() >= id.incarnation()
            || old.provider() != stage.original_provider
            || old.generation() != stage.original_generation
            || id.provider() != h.successor_owner
            || id.generation() != h.successor_generation
            || permit.original() != h.original
            || permit.next() != h.successor
            || permit.settlement_id() != h.settlement_id
            || permit.terminal() != c
            || c.transaction == prior.transaction
            || c.wal_writer != prior.wal_writer
            || c.wal_object != prior.wal_object
            || prior.position.checked_add(1) != Some(c.position)
            || prior
                .wal_ordinal
                .checked_add(c.effect_count)
                .and_then(|v| v.checked_add(2))
                != Some(c.wal_ordinal)
            || observed
                .next
                .is_some_and(|v| v.transaction == prior.transaction)
            || permit.child_sequence() == 0
        {
            return Err(denied());
        }
        let n = crate::units(permit.basis().len())?
            .checked_add(crate::units(permit.record().len())?)
            .ok_or_else(denied)?;
        grant.check_input_bytes(n)?;
        grant.consume_work(n)?;
        if permit.basis() != h.plan || permit.record() != stage.record {
            return Err(denied());
        }
        self.policy.check_scope(observed, grant)?;
        permit.validate_current()?;
        self.policy.current()
    }
}

/// Opaque independently current next-owner qualification binding. Exact
/// same-root original create, retired prior row and genuinely fresh runtime
/// owner identities are required; no ordinary/dispatch conversion.
/// ```compile_fail
/// fn forge<'h,'a,'s>()->samueldb_security::BoundPrivateNextOwnerPolicy<'h,'a,'s>{
///   samueldb_security::BoundPrivateNextOwnerPolicy{current:todo!(),predecessor:todo!(),original:todo!(),policy:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-next-owner-fixture")]
pub struct BoundPrivateNextOwnerPolicy<'h, 'a, 's> {
    current: InstanceIdentity<'h, 'a>,
    predecessor: InstanceIdentity<'h, 'a>,
    original: InstanceIdentity<'h, 'a>,
    policy: &'s crate::PrivateNextOwnerPolicy<'s>,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'h, 'a, 's> BoundPrivateNextOwnerPolicy<'h, 'a, 's> {
    /// Bind the independently provisioned policy once to genuine separately
    /// qualified fresh nonserving owner and exact actual independent evidence.
    pub fn bind(
        policy: &'s crate::PrivateNextOwnerPolicy<'s>,
        permit: &samueldb_core::PrivateNextOwnerPermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        observed: crate::PrivateNextOwnerScope<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        policy.current()?;
        permit.validate_current()?;
        if !permit.same_ledger(g) {
            return Err(denied());
        }
        let current = permit.identity().instance().project_to_host(host)?;
        let predecessor = permit
            .predecessor_identity()
            .instance()
            .project_to_host(host)?;
        let original = permit
            .original_identity()
            .instance()
            .project_to_host(host)?;
        if current.same_instance(&predecessor)
            || current.same_instance(&original)
            || predecessor.same_instance(&original)
        {
            return Err(denied());
        }
        let b = Self {
            current,
            predecessor,
            original,
            policy,
        };
        b.recheck(permit, observed, g)?;
        policy.bind_once()?;
        permit.validate_current()?;
        policy.current()?;
        Ok(b)
    }
    /// Recheck independently current exact owner, whole mapped plan and
    /// retained physical proof before positive private qualification only.
    /// Physical and typed owner evidence remain separately authoritative.
    pub fn recheck(
        &self,
        permit: &samueldb_core::PrivateNextOwnerPermit<'_, 'a>,
        observed: crate::PrivateNextOwnerScope<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current()?;
        permit.validate_current()?;
        let fresh = permit.identity();
        let previous = permit.predecessor_identity();
        let original = permit.original_identity();
        let stage = observed.prior.prior.stage;
        let h = stage.handoff;
        let c = observed.prior.prior.committed;
        let prior = permit.prior_terminal();
        let next = observed.prior.next.ok_or_else(denied)?;
        if !permit.same_ledger(g)
            || !self.current.same_instance(fresh.instance())
            || !self.predecessor.same_instance(previous.instance())
            || !self.original.same_instance(original.instance())
            || self.current.same_instance(&self.predecessor)
            || self.current.same_instance(&self.original)
            || self.predecessor.same_instance(&self.original)
            || fresh.store_id() != h.original.store_id()
            || fresh.store_id() != previous.store_id()
            || fresh.store_id() != original.store_id()
            || original.incarnation() >= previous.incarnation()
            || previous.incarnation() != stage.successor_incarnation
            || previous.incarnation() >= fresh.incarnation()
            || fresh.incarnation() != observed.owner_incarnation
            || original.provider() != stage.original_provider
            || original.generation() != stage.original_generation
            || previous.provider() != h.successor_owner
            || previous.generation() != h.successor_generation
            || fresh.provider() != observed.owner_provider
            || fresh.generation() != observed.owner_generation
            || permit.original() != h.original
            || permit.previous() != h.successor
            || permit.next() != next.operation
            || permit.settlement_id() != h.settlement_id
            || permit.terminal() != c
            || permit.committed_count() != observed.prior.committed
            || permit.total_count() != observed.prior.total
            || c.transaction == prior.transaction
            || c.wal_writer != prior.wal_writer
            || c.wal_object != prior.wal_object
            || prior.position.checked_add(1) != Some(c.position)
            || prior
                .wal_ordinal
                .checked_add(c.effect_count)
                .and_then(|v| v.checked_add(2))
                != Some(c.wal_ordinal)
            || next.transaction == prior.transaction
            || permit.child_sequence() != 1
        {
            return Err(denied());
        }
        let n = crate::units(permit.basis().len())?
            .checked_add(crate::units(permit.record().len())?)
            .and_then(|v| v.checked_add(u64::try_from(permit.next_record().len()).ok()?))
            .ok_or_else(denied)?;
        g.check_input_bytes(n)?;
        g.consume_work(n)?;
        if permit.basis() != h.plan
            || permit.record() != stage.record
            || permit.next_record() != observed.next_record
        {
            return Err(denied());
        }
        self.policy.check_scope(observed, g)?;
        permit.validate_current()?;
        self.policy.current()
    }
}

/// Opaque independently current second private dispatch binding. Exact
/// same-root original create, retired prior row and genuinely fresh runtime
/// owner identities are required; no ordinary/qualification conversion.
/// ```compile_fail
/// fn forge<'h,'a,'s>()->samueldb_security::BoundPrivateNextDispatchPolicy<'h,'a,'s>{
///   samueldb_security::BoundPrivateNextDispatchPolicy{current:todo!(),predecessor:todo!(),original:todo!(),policy:todo!(),lineage:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub struct BoundPrivateNextDispatchPolicy<'h, 'a, 's> {
    current: InstanceIdentity<'h, 'a>,
    predecessor: InstanceIdentity<'h, 'a>,
    original: InstanceIdentity<'h, 'a>,
    policy: &'s crate::PrivateNextDispatchPolicy<'s>,
    lineage: samueldb_resource::AttemptLineage<'a>,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'h, 'a, 's> BoundPrivateNextDispatchPolicy<'h, 'a, 's> {
    /// Bind the independently provisioned policy once to genuine separately
    /// qualified fresh nonserving owner, new attempt and independent evidence.
    pub fn bind(
        policy: &'s crate::PrivateNextDispatchPolicy<'s>,
        permit: &samueldb_core::PrivateNextDispatchPermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        observed: crate::PrivateNextDispatchScope<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        policy.current()?;
        permit.validate_current()?;
        if !permit.same_ledger(g) {
            return Err(denied());
        }
        let current = permit.identity().instance().project_to_host(host)?;
        let predecessor = permit
            .predecessor_identity()
            .instance()
            .project_to_host(host)?;
        let original = permit
            .original_identity()
            .instance()
            .project_to_host(host)?;
        if current.same_instance(&predecessor)
            || current.same_instance(&original)
            || predecessor.same_instance(&original)
        {
            return Err(denied());
        }
        let b = Self {
            current,
            predecessor,
            original,
            policy,
            lineage: permit.lineage(),
        };
        b.check(
            permit,
            observed,
            samueldb_core::PrivateNextDispatchPhase::Prepared,
            g,
        )?;
        policy.bind_once()?;
        permit.validate_current()?;
        policy.current()?;
        Ok(b)
    }
    /// Recheck independently current exact owner, whole mapped plan and
    /// retained physical proof before dispatch and positive terminal observation.
    /// Physical and typed owner evidence remain separately authoritative.
    fn check(
        &self,
        permit: &samueldb_core::PrivateNextDispatchPermit<'_, 'a>,
        observed: crate::PrivateNextDispatchScope<'_>,
        expected: samueldb_core::PrivateNextDispatchPhase,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.policy.current()?;
        permit.validate_current()?;
        let fresh = permit.identity();
        let previous = permit.predecessor_identity();
        let original = permit.original_identity();
        let owner = observed.owner;
        let stage = owner.prior.prior.stage;
        let h = stage.handoff;
        let c = owner.prior.prior.committed;
        let prior = permit.prior_terminal();
        let next = owner.prior.next.ok_or_else(denied)?;
        if permit.phase() != expected
            || !permit.same_ledger(g)
            || !self.lineage.matches_root_grant(g)
            || !self.current.same_instance(fresh.instance())
            || !self.predecessor.same_instance(previous.instance())
            || !self.original.same_instance(original.instance())
            || self.current.same_instance(&self.predecessor)
            || self.current.same_instance(&self.original)
            || self.predecessor.same_instance(&self.original)
            || fresh.store_id() != h.original.store_id()
            || fresh.store_id() != previous.store_id()
            || fresh.store_id() != original.store_id()
            || original.incarnation() >= previous.incarnation()
            || previous.incarnation() != stage.successor_incarnation
            || previous.incarnation() >= fresh.incarnation()
            || fresh.incarnation() != owner.owner_incarnation
            || original.provider() != stage.original_provider
            || original.generation() != stage.original_generation
            || previous.provider() != h.successor_owner
            || previous.generation() != h.successor_generation
            || fresh.provider() != owner.owner_provider
            || fresh.generation() != owner.owner_generation
            || permit.original() != h.original
            || permit.previous() != h.successor
            || permit.next() != next.operation
            || permit.settlement_id() != h.settlement_id
            || permit.terminal() != c
            || permit.committed_count() != owner.prior.committed
            || permit.total_count() != owner.prior.total
            || c.transaction == prior.transaction
            || c.wal_writer != prior.wal_writer
            || c.wal_object != prior.wal_object
            || prior.position.checked_add(1) != Some(c.position)
            || prior
                .wal_ordinal
                .checked_add(c.effect_count)
                .and_then(|v| v.checked_add(2))
                != Some(c.wal_ordinal)
            || next.transaction == prior.transaction
            || permit.child_sequence() != 1
        {
            return Err(denied());
        }
        let n = crate::units(permit.basis().len())?
            .checked_add(crate::units(permit.record().len())?)
            .and_then(|v| v.checked_add(u64::try_from(permit.next_record().len()).ok()?))
            .ok_or_else(denied)?;
        g.check_input_bytes(n)?;
        g.consume_work(n)?;
        if permit.basis() != h.plan
            || permit.record() != stage.record
            || permit.next_record() != owner.next_record
        {
            return Err(denied());
        }
        self.policy.check_scope(observed, g)?;
        permit.validate_current()?;
        if permit.phase() != expected {
            return Err(denied());
        }
        self.policy.current()
    }

    /// Authenticate exactly one selected new physical submission after selection.
    pub fn authorize_dispatch<'x, 'p>(
        &'x self,
        permit: &'x samueldb_core::PrivateNextDispatchPermit<'p, 'a>,
        observed: crate::PrivateNextDispatchScope<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<PrivateNextDispatchAuthorization<'x, 'p, 'h, 'a, 's>> {
        self.check(
            permit,
            observed,
            samueldb_core::PrivateNextDispatchPhase::DispatchPending,
            g,
        )?;
        self.policy.dispatch_once()?;
        permit.validate_current()?;
        self.policy.current()?;
        Ok(PrivateNextDispatchAuthorization {
            owner: self,
            permit,
            phase: DispatchAuthorizationPhase::Ready,
        })
    }
}
/// Opaque current authorization for the second exact selected physical attempt.
/// A refusing outcome check is sticky and cannot establish no-submission.
/// ```compile_fail
/// use samueldb_security::PrivateNextDispatchAuthorization;
/// fn forge<'x,'p,'h,'a,'s>()->PrivateNextDispatchAuthorization<'x,'p,'h,'a,'s>{
/// PrivateNextDispatchAuthorization{owner:todo!(),permit:todo!(),phase:todo!()}
/// }
/// ```
#[cfg(feature = "private-staging-next-dispatch-fixture")]
#[must_use]
pub struct PrivateNextDispatchAuthorization<'x, 'p, 'h, 'a, 's> {
    owner: &'x BoundPrivateNextDispatchPolicy<'h, 'a, 's>,
    permit: &'x samueldb_core::PrivateNextDispatchPermit<'p, 'a>,
    phase: DispatchAuthorizationPhase,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'a> PrivateNextDispatchAuthorization<'_, '_, '_, 'a, '_> {
    /// Arm once immediately before physical submission.
    pub fn recheck_before_effect(&mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        if self.phase != DispatchAuthorizationPhase::Ready {
            return Err(denied());
        }
        self.phase = DispatchAuthorizationPhase::Refused;
        self.owner.check(
            self.permit,
            self.owner.policy.exact_scope(),
            samueldb_core::PrivateNextDispatchPhase::DispatchPending,
            g,
        )?;
        self.phase = DispatchAuthorizationPhase::Armed;
        Ok(())
    }
    /// Authenticate current rights after independent actual physical/typed proof.
    /// No positive terminal, retry or abort may be inferred on refusal.
    pub fn recheck_outcome(&mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        if self.phase != DispatchAuthorizationPhase::Armed {
            return Err(denied());
        }
        self.phase = DispatchAuthorizationPhase::Refused;
        self.owner.check(
            self.permit,
            self.owner.policy.exact_scope(),
            samueldb_core::PrivateNextDispatchPhase::DispatchPending,
            g,
        )?;
        self.phase = DispatchAuthorizationPhase::Observed;
        Ok(())
    }
}
