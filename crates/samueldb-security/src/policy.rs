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

/// Inert source coordinates for a prospective historical read policy. A byte
/// match does not prove a live provider, physical lease or trusted Registry
/// root. Those exact original owner witnesses are separately required.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct HistoricalSourceCoordinates {
    pub store: samueldb_core::database_id::StoreId,
    pub scope: samueldb_core::context::DurableScope,
    pub provider: [u8; 32],
    pub provider_generation: u64,
    pub source_digest: [u8; 32],
    pub extent_digest: [u8; 32],
    pub base_frontier: u64,
}

/// Inert policy input, exact source/object/key/cut and separately listed
/// immutable projected-field rights. No owner gate or lease can be minted
/// from these coordinates. Policy revision is metadata, not a Core epoch.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub struct HistoricalReadPolicy<'s> {
    source: HistoricalSourceCoordinates,
    principal: [u8; 16],
    policy_revision: u64,
    first: u64,
    last: u64,
    object: [u8; 16],
    key: &'s [u8],
    fields: &'s [[u8; 16]],
    rights: crate::HistoricalPointRights,
}

/// Inert statically selected request metadata. The real source/Types owner
/// must separately verify canonical key and descriptor identity; this owner
/// never reads data or proves historical presence.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub struct HistoricalReadRequest<'s> {
    pub source: HistoricalSourceCoordinates,
    pub policy_revision: u64,
    pub commit: u64,
    pub catalog_epoch: u64,
    pub object: [u8; 16],
    pub key: &'s [u8],
    pub projection: &'s [[u8; 16]],
}

#[cfg(feature = "d1c-id1")]
impl<'s> HistoricalReadPolicy<'s> {
    /// Reviewed metadata constructor. No implicit live actions, source
    /// activation, policy enrollment, or serialized authorization token.
    #[allow(clippy::too_many_arguments)] // exact borrowed policy coordinates
    pub fn new(
        source: HistoricalSourceCoordinates,
        principal: [u8; 16],
        policy_revision: u64,
        first: u64,
        last: u64,
        object: [u8; 16],
        key: &'s [u8],
        fields: &'s [[u8; 16]],
        rights: crate::HistoricalPointRights,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<Self> {
        if source.provider == [0; 32]
            || source.source_digest == [0; 32]
            || source.extent_digest == [0; 32]
            || principal == [0; 16]
            || first <= source.base_frontier
            || first > last
            || u128::from_be_bytes(object) < 2
            || key.is_empty()
            || fields.is_empty()
        {
            return Err(denied());
        }
        Self::charge_extent(key, fields, g)?;
        let mut valid = true;
        for (i, f) in fields.iter().enumerate() {
            valid &= *f != [0; 16];
            for prior in &fields[..i] {
                g.consume_work(1)?;
                valid &= prior != f;
            }
        }
        if !valid {
            return Err(denied());
        }
        Ok(Self {
            source,
            principal,
            policy_revision,
            first,
            last,
            object,
            key,
            fields,
            rights,
        })
    }

    fn charge_extent(
        key: &[u8],
        fields: &[[u8; 16]],
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        let n = crate::units(fields.len())?
            .checked_mul(16)
            .and_then(|x| x.checked_add(crate::units(key.len()).ok()?))
            .ok_or_else(denied)?;
        g.check_input_bytes(n)?;
        g.consume_work(n)
    }

    pub(crate) const fn source(self) -> HistoricalSourceCoordinates {
        self.source
    }

    pub(crate) const fn principal(self) -> [u8; 16] {
        self.principal
    }

    /// Inert complete metadata compatibility only. No actual source
    /// observation, authenticated principal, current lease, or release.
    /// A separate original current gate/lease integration is mandatory.
    pub fn check_scope(
        self,
        request: HistoricalReadRequest<'_>,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        // Work depends only on caller-known policy/request list sizes, not
        // hidden/missing objects, keys or fields. No provider lookup occurs.
        Self::charge_extent(self.key, self.fields, g)?;
        Self::charge_extent(request.key, request.projection, g)?;
        let mut allowed = self.rights.complete()
            && self.source == request.source
            && self.policy_revision == request.policy_revision
            && self.first <= request.commit
            && request.commit <= self.last
            && request.catalog_epoch <= request.commit
            && self.object == request.object
            && self.key == request.key
            && !request.projection.is_empty();
        for (i, f) in request.projection.iter().enumerate() {
            let mut matched = false;
            for granted in self.fields {
                g.consume_work(1)?;
                matched |= granted == f;
            }
            let mut duplicate = false;
            for prior in &request.projection[..i] {
                g.consume_work(1)?;
                duplicate |= prior == f;
            }
            allowed &= matched && !duplicate && *f != [0; 16];
        }
        if allowed {
            Ok(())
        } else {
            Err(denied())
        }
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod history_metadata_tests {
    use super::*;
    use crate::{HistoricalPointRight as R, HistoricalPointRights};
    use samueldb_core::{context::DurableScope, database_id::StoreId};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const OBJECT: [u8; 16] = [2; 16];
    const KEY: &[u8] = b"typed-key";
    const FIELDS: [[u8; 16]; 2] = [[1; 16], [2; 16]];
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, n)
            .with(Dimension::WorkUnits, n)
    }
    fn source() -> HistoricalSourceCoordinates {
        HistoricalSourceCoordinates {
            store: StoreId::new([1; 16]).unwrap(),
            scope: DurableScope::new([2; 16], [3; 16], 4).unwrap(),
            provider: [4; 32],
            provider_generation: 1,
            source_digest: [5; 32],
            extent_digest: [6; 32],
            base_frontier: 3,
        }
    }
    fn rights() -> HistoricalPointRights {
        HistoricalPointRights::empty()
            .with(R::Source)
            .with(R::KeyUse)
            .with(R::Presence)
    }
    fn request() -> HistoricalReadRequest<'static> {
        HistoricalReadRequest {
            source: source(),
            policy_revision: 7,
            commit: 5,
            catalog_epoch: 2,
            object: OBJECT,
            key: KEY,
            projection: &FIELDS,
        }
    }
    fn make<'s>(
        fields: &'s [[u8; 16]],
        rights: HistoricalPointRights,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<HistoricalReadPolicy<'s>> {
        HistoricalReadPolicy::new(source(), [7; 16], 7, 4, 8, OBJECT, KEY, fields, rights, g)
    }
    #[test]
    fn historical_metadata_requires_independent_rights_and_exact_source_scope() {
        let ledger = ResourceLedger::new(budget(100_000));
        let mut g = ledger.admit(Estimate::known(budget(100_000))).unwrap();
        for mask in 0..8 {
            let mut r = HistoricalPointRights::empty();
            for (bit, right) in [(1, R::Source), (2, R::KeyUse), (4, R::Presence)] {
                if mask & bit != 0 {
                    r = r.with(right);
                }
            }
            assert_eq!(
                make(&FIELDS, r, &mut g)
                    .unwrap()
                    .check_scope(request(), &mut g)
                    .is_ok(),
                mask == 7
            );
        }
        let p = make(&FIELDS, rights(), &mut g).unwrap();
        let r = request();
        assert!(p.check_scope(r, &mut g).is_ok());
        for wrong in [
            HistoricalSourceCoordinates {
                store: StoreId::new([8; 16]).unwrap(),
                ..r.source
            },
            HistoricalSourceCoordinates {
                scope: DurableScope::new([2; 16], [3; 16], 5).unwrap(),
                ..r.source
            },
            HistoricalSourceCoordinates {
                provider: [8; 32],
                ..r.source
            },
            HistoricalSourceCoordinates {
                provider_generation: 2,
                ..r.source
            },
            HistoricalSourceCoordinates {
                source_digest: [8; 32],
                ..r.source
            },
            HistoricalSourceCoordinates {
                extent_digest: [8; 32],
                ..r.source
            },
            HistoricalSourceCoordinates {
                base_frontier: 4,
                ..r.source
            },
        ] {
            assert!(p
                .check_scope(HistoricalReadRequest { source: wrong, ..r }, &mut g)
                .is_err());
        }
        for wrong in [
            HistoricalReadRequest {
                policy_revision: 8,
                ..r
            },
            HistoricalReadRequest { commit: 3, ..r },
            HistoricalReadRequest { commit: 9, ..r },
            HistoricalReadRequest {
                catalog_epoch: 6,
                ..r
            },
            HistoricalReadRequest {
                object: [3; 16],
                ..r
            },
            HistoricalReadRequest {
                key: b"typed-kez",
                ..r
            },
            HistoricalReadRequest {
                projection: &[[3; 16]],
                ..r
            },
            HistoricalReadRequest {
                projection: &[[1; 16], [1; 16]],
                ..r
            },
            HistoricalReadRequest {
                projection: &[[0; 16]],
                ..r
            },
            HistoricalReadRequest {
                projection: &[],
                ..r
            },
        ] {
            assert!(p.check_scope(wrong, &mut g).is_err());
        }
        assert!(p
            .check_scope(
                HistoricalReadRequest {
                    projection: &[[2; 16]],
                    ..r
                },
                &mut g
            )
            .is_ok());
        assert!(p
            .check_scope(
                HistoricalReadRequest {
                    projection: &[[2; 16], [1; 16]],
                    ..r
                },
                &mut g
            )
            .is_ok());
        let no_key_project = make(&[[2; 16]], rights(), &mut g).unwrap();
        assert!(no_key_project
            .check_scope(
                HistoricalReadRequest {
                    projection: &[[1; 16]],
                    ..r
                },
                &mut g
            )
            .is_err());
        assert!(make(&[[1; 16], [1; 16]], rights(), &mut g).is_err());
        assert!(make(&[[0; 16]], rights(), &mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn denied_metadata_equal_extent_has_no_hidden_absent_work_or_error_oracle() {
        let l = ResourceLedger::new(budget(1000));
        let mut init = l.admit(Estimate::known(budget(1000))).unwrap();
        let p = make(&FIELDS, rights(), &mut init).unwrap();
        init.release_checked().unwrap();
        for n in 0..=100 {
            let run = |f| {
                let ledger = ResourceLedger::new(budget(n));
                let mut g = ledger.admit(Estimate::known(budget(n))).unwrap();
                let r = HistoricalReadRequest {
                    projection: &[f],
                    ..request()
                };
                let e = p.check_scope(r, &mut g).unwrap_err();
                g.release_checked().unwrap();
                let s = ledger.snapshot().unwrap();
                assert_eq!(s.held(), Quantities::ZERO);
                (e, s.consumed())
            };
            assert_eq!(run([3; 16]), run([4; 16]));
        }
    }
}

/// Exact externally described cut metadata. Archived policy epoch is a
/// contextual historical value, never current authorization. Optional
/// extent/sealed coverage is explicit absence, not an all-zero substitute.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct RestoreCutCoordinates {
    pub manifest_generation: u64,
    pub manifest_digest: [u8; 32],
    pub frontier: u64,
    pub catalog_epoch: u64,
    pub archived_policy_epoch: u64,
    pub outcome_digest: [u8; 32],
    pub allocation_high_water: u128,
    pub coverage_digest: [u8; 32],
    pub sealed_tail_digest: Option<[u8; 32]>,
}

/// Inert source metadata, not actual original physical identity or lease.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct RestoreSourceCoordinates {
    pub store: samueldb_core::database_id::StoreId,
    pub scope: samueldb_core::context::DurableScope,
    pub provider: [u8; 32],
    pub provider_generation: u64,
    pub root: [u8; 32],
    pub writer: [u8; 16],
    pub archive_digest: [u8; 32],
    pub extent_digest: Option<[u8; 32]>,
    pub cut: RestoreCutCoordinates,
}

/// Proposed target coordinates only. Actual new identity issuance, physical
/// disjointness, new writer and provider exclusion are separate owners.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct RestoreTargetCoordinates {
    pub store: samueldb_core::database_id::StoreId,
    pub scope: samueldb_core::context::DurableScope,
    pub provider: [u8; 32],
    pub provider_generation: u64,
    pub root: [u8; 32],
    pub writer: Option<[u8; 16]>,
}

/// Explicitly different restore intents. A predecessor digest names only
/// expected complete record bytes; it is not a CAS result or proof of old
/// writer exclusion. Mapping digest is externally pinned, never computed or
/// interpreted by Security.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum RestoreIntent {
    InspectArchive,
    ImportNewStore {
        target: RestoreTargetCoordinates,
        expected_target_catalog_epoch: u64,
        mapping_digest: [u8; 32],
    },
    RelocateSameStore {
        target: RestoreTargetCoordinates,
        predecessor_generation: u64,
        predecessor_record_digest: [u8; 32],
    },
}

/// Independently governed coordinates expected for this operation; metadata
/// match is not current independently rooted hold, route or fence authority.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct RestoreGovernanceCoordinates {
    pub generation: u64,
    pub retention_fence: [u8; 32],
    pub erasure_fence: [u8; 32],
    pub lineage_digest: [u8; 32],
    pub hold_coverage_digest: [u8; 32],
    pub route_digest: [u8; 32],
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct RestorePolicyScope {
    pub operation: [u8; 16],
    pub intent_digest: [u8; 32],
    pub source: RestoreSourceCoordinates,
    pub intent: RestoreIntent,
    pub governance: RestoreGovernanceCoordinates,
}
#[cfg(feature = "d1c-id1")]
impl RestorePolicyScope {
    /// Structural metadata validation only. Freshness/disjointness may not
    /// be concluded from unequal labels; actual owners independently check.
    pub fn validate(self) -> Result<()> {
        let s = self.source;
        let c = s.cut;
        let b = self.governance;
        if self.operation == [0; 16]
            || self.intent_digest == [0; 32]
            || s.provider == [0; 32]
            || s.root == [0; 32]
            || s.writer == [0; 16]
            || s.archive_digest == [0; 32]
            || s.extent_digest == Some([0; 32])
            || c.manifest_digest == [0; 32]
            || c.catalog_epoch > c.frontier
            || c.allocation_high_water < 2
            || c.outcome_digest == [0; 32]
            || c.coverage_digest == [0; 32]
            || c.sealed_tail_digest == Some([0; 32])
            || b.retention_fence == [0; 32]
            || b.erasure_fence == [0; 32]
            || b.lineage_digest == [0; 32]
            || b.hold_coverage_digest == [0; 32]
            || b.route_digest == [0; 32]
        {
            return Err(denied());
        }
        let check_target = |t: RestoreTargetCoordinates| {
            if t.root == [0; 32]
                || t.root == s.root
                || t.provider == [0; 32]
                || t.writer == Some([0; 16])
                || t.writer == Some(s.writer)
            {
                Err(denied())
            } else {
                Ok(())
            }
        };
        match self.intent {
            RestoreIntent::InspectArchive => Ok(()),
            RestoreIntent::ImportNewStore {
                target,
                mapping_digest,
                ..
            } => {
                check_target(target)?;
                if target.store == s.store || mapping_digest == [0; 32] {
                    Err(denied())
                } else {
                    Ok(())
                }
            }
            RestoreIntent::RelocateSameStore {
                target,
                predecessor_generation,
                predecessor_record_digest,
            } => {
                check_target(target)?;
                if target.store!=s.store || target.provider!=s.provider
                    || target.writer.is_none() || predecessor_record_digest==[0;32]
                    // A monotonic successor is required; no generation wrap.
                    || predecessor_generation.checked_add(1).is_none()
                {
                    Err(denied())
                } else {
                    Ok(())
                }
            }
        }
    }
}

/// Inert independent source owner facts for an exact original operation.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub struct RestoreSourcePolicy {
    scope: RestorePolicyScope,
    principal: [u8; 16],
    current_revision: u64,
    rights: crate::RestoreSourceRights,
}
/// Inert independent destination owner facts for the same exact original
/// operation. A policy value is not a creation handle or writer claim.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub struct RestoreTargetPolicy {
    scope: RestorePolicyScope,
    principal: [u8; 16],
    current_revision: u64,
    rights: crate::RestoreTargetRights,
}
/// Expected current role-specific policy revisions and actors; archived
/// policy epoch inside the source cut is never used for this comparison.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub struct RestorePolicyRequest {
    pub scope: RestorePolicyScope,
    pub source_principal: [u8; 16],
    pub source_revision: u64,
    pub target: Option<RestoreTargetPolicyRequest>,
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub struct RestoreTargetPolicyRequest {
    pub principal: [u8; 16],
    pub revision: u64,
}

#[cfg(feature = "d1c-id1")]
impl RestoreSourcePolicy {
    pub fn new(
        scope: RestorePolicyScope,
        principal: [u8; 16],
        current_revision: u64,
        rights: crate::RestoreSourceRights,
    ) -> Result<Self> {
        scope.validate()?;
        if principal == [0; 16] {
            return Err(denied());
        }
        Ok(Self {
            scope,
            principal,
            current_revision,
            rights,
        })
    }
    pub(crate) const fn source(self) -> RestoreSourceCoordinates {
        self.scope.source
    }
    pub(crate) const fn principal(self) -> [u8; 16] {
        self.principal
    }
    /// Inert exact metadata compatibility, not current source authority.
    pub fn check_scope(
        self,
        request: RestorePolicyRequest,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        use crate::RestoreSourceRight as R;
        g.consume_work(1)?;
        request.scope.validate()?;
        let mode_rights = match request.scope.intent {
            RestoreIntent::InspectArchive => request.target.is_none(),
            RestoreIntent::ImportNewStore { .. } => {
                request.target.is_some() && self.rights.contains(R::Export)
            }
            RestoreIntent::RelocateSameStore { .. } => {
                request.target.is_some() && self.rights.contains(R::RelocateOut)
            }
        };
        if self.scope != request.scope
            || self.principal != request.source_principal
            || self.current_revision != request.source_revision
            || !self.rights.contains(R::Read)
            || !mode_rights
        {
            Err(denied())
        } else {
            Ok(())
        }
    }
}
#[cfg(feature = "d1c-id1")]
impl RestoreTargetPolicy {
    pub fn new(
        scope: RestorePolicyScope,
        principal: [u8; 16],
        current_revision: u64,
        rights: crate::RestoreTargetRights,
    ) -> Result<Self> {
        scope.validate()?;
        if principal == [0; 16] || matches!(scope.intent, RestoreIntent::InspectArchive) {
            return Err(denied());
        }
        Ok(Self {
            scope,
            principal,
            current_revision,
            rights,
        })
    }
    /// Inert destination-specific role metadata. Actual fresh target
    /// enrollment/current authority must be proven elsewhere before I/O.
    pub fn check_scope(
        self,
        request: RestorePolicyRequest,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        use crate::RestoreTargetRight as R;
        g.consume_work(1)?;
        request.scope.validate()?;
        let actor = request.target.ok_or_else(denied)?;
        let mode_rights = match request.scope.intent {
            RestoreIntent::InspectArchive => false,
            RestoreIntent::ImportNewStore { .. } => self.rights.contains(R::Import),
            RestoreIntent::RelocateSameStore { .. } => self.rights.contains(R::RelocateIn),
        };
        if self.scope != request.scope
            || self.principal != actor.principal
            || self.current_revision != actor.revision
            || !self.rights.contains(R::Create)
            || !self.rights.contains(R::Write)
            || !mode_rights
        {
            Err(denied())
        } else {
            Ok(())
        }
    }
}

/// Combined inert review of independent current-role metadata. Positive
/// compatibility confers no operation, staging/export or writer authority.
/// In actual integration each role must have independent current owner
/// authority; these caller-funded metadata checks are not lineage witnesses.
#[cfg(feature = "d1c-id1")]
pub fn check_restore_scope(
    request: RestorePolicyRequest,
    source: RestoreSourcePolicy,
    source_work: &mut samueldb_resource::RequestGrant<'_>,
    target: Option<(
        RestoreTargetPolicy,
        &mut samueldb_resource::RequestGrant<'_>,
    )>,
) -> Result<()> {
    source.check_scope(request, source_work)?;
    match (request.scope.intent, target) {
        (RestoreIntent::InspectArchive, None) => Ok(()),
        (
            RestoreIntent::ImportNewStore { .. } | RestoreIntent::RelocateSameStore { .. },
            Some((policy, work)),
        ) => policy.check_scope(request, work),
        _ => Err(denied()),
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod restore_scope_tests {
    use super::*;
    use crate::{
        RestoreSourceRight as S, RestoreSourceRights, RestoreTargetRight as T, RestoreTargetRights,
    };
    use samueldb_core::{context::DurableScope, database_id::StoreId};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn basis() -> RestorePolicyScope {
        let scope = DurableScope::new([1; 16], [2; 16], 7).unwrap();
        RestorePolicyScope {
            operation: [3; 16],
            intent_digest: [4; 32],
            source: RestoreSourceCoordinates {
                store: StoreId::new([5; 16]).unwrap(),
                scope,
                provider: [6; 32],
                provider_generation: 3,
                root: [7; 32],
                writer: [8; 16],
                archive_digest: [9; 32],
                extent_digest: Some([10; 32]),
                cut: RestoreCutCoordinates {
                    manifest_generation: 2,
                    manifest_digest: [11; 32],
                    frontier: 8,
                    catalog_epoch: 4,
                    archived_policy_epoch: 1,
                    outcome_digest: [12; 32],
                    allocation_high_water: 20,
                    coverage_digest: [13; 32],
                    sealed_tail_digest: Some([14; 32]),
                },
            },
            intent: RestoreIntent::ImportNewStore {
                target: RestoreTargetCoordinates {
                    store: StoreId::new([15; 16]).unwrap(),
                    scope,
                    provider: [6; 32],
                    provider_generation: 4,
                    root: [16; 32],
                    writer: Some([17; 16]),
                },
                expected_target_catalog_epoch: 2,
                mapping_digest: [18; 32],
            },
            governance: RestoreGovernanceCoordinates {
                generation: 9,
                retention_fence: [19; 32],
                erasure_fence: [20; 32],
                lineage_digest: [21; 32],
                hold_coverage_digest: [22; 32],
                route_digest: [23; 32],
            },
        }
    }
    fn request(scope: RestorePolicyScope) -> RestorePolicyRequest {
        RestorePolicyRequest {
            scope,
            source_principal: [24; 16],
            source_revision: 8,
            target: if matches!(scope.intent, RestoreIntent::InspectArchive) {
                None
            } else {
                Some(RestoreTargetPolicyRequest {
                    principal: [25; 16],
                    revision: 9,
                })
            },
        }
    }
    fn target(scope: RestorePolicyScope) -> RestoreTargetCoordinates {
        match scope.intent {
            RestoreIntent::ImportNewStore { target, .. }
            | RestoreIntent::RelocateSameStore { target, .. } => target,
            _ => panic!("writer candidate"),
        }
    }
    fn source_rights(mask: u8) -> RestoreSourceRights {
        let mut rights = RestoreSourceRights::empty();
        for (bit, r) in [(1, S::Read), (2, S::Export), (4, S::RelocateOut)] {
            if mask & bit != 0 {
                rights = rights.with(r);
            }
        }
        rights
    }
    fn target_rights(mask: u8) -> RestoreTargetRights {
        let mut rights = RestoreTargetRights::empty();
        for (bit, r) in [
            (1, T::Create),
            (2, T::Write),
            (4, T::Import),
            (8, T::RelocateIn),
        ] {
            if mask & bit != 0 {
                rights = rights.with(r);
            }
        }
        rights
    }
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO.with(Dimension::WorkUnits, n)
    }
    #[test]
    fn explicit_modes_each_require_independent_role_rights() {
        let import = basis();
        let relocation = RestorePolicyScope {
            intent: RestoreIntent::RelocateSameStore {
                target: RestoreTargetCoordinates {
                    store: import.source.store,
                    ..target(import)
                },
                predecessor_generation: 4,
                predecessor_record_digest: [26; 32],
            },
            ..import
        };
        let inspection = RestorePolicyScope {
            intent: RestoreIntent::InspectArchive,
            ..import
        };
        let l = ResourceLedger::new(budget(2000));
        let mut sg = l.admit(Estimate::known(budget(1000))).unwrap();
        let mut tg = l.admit(Estimate::known(budget(1000))).unwrap();
        for scope in [import, relocation] {
            let (src_mask, dst_mask) = if scope == import { (3, 7) } else { (5, 11) };
            let r = request(scope);
            for sm in 0..8 {
                for tm in 0..16 {
                    let src = RestoreSourcePolicy::new(
                        scope,
                        r.source_principal,
                        r.source_revision,
                        source_rights(sm),
                    )
                    .unwrap();
                    let actor = r.target.unwrap();
                    let dst = RestoreTargetPolicy::new(
                        scope,
                        actor.principal,
                        actor.revision,
                        target_rights(tm),
                    )
                    .unwrap();
                    let got = check_restore_scope(r, src, &mut sg, Some((dst, &mut tg)));
                    assert_eq!(
                        got.is_ok(),
                        sm & src_mask == src_mask && tm & dst_mask == dst_mask
                    );
                }
            }
        }
        let r = request(inspection);
        for mask in 0..8 {
            let src = RestoreSourcePolicy::new(
                inspection,
                r.source_principal,
                r.source_revision,
                source_rights(mask),
            )
            .unwrap();
            assert_eq!(
                check_restore_scope(r, src, &mut sg, None).is_ok(),
                mask & 1 == 1
            );
            assert!(RestoreTargetPolicy::new(inspection, [25; 16], 9, target_rights(15)).is_err());
        }
        sg.release_checked().unwrap();
        tg.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn original_restore_scope_rejects_mode_source_target_governance_and_revision_substitution() {
        let b = basis();
        let r = request(b);
        let dst_actor = r.target.unwrap();
        let source =
            RestoreSourcePolicy::new(b, r.source_principal, r.source_revision, source_rights(7))
                .unwrap();
        let destination = RestoreTargetPolicy::new(
            b,
            dst_actor.principal,
            dst_actor.revision,
            target_rights(15),
        )
        .unwrap();
        let l = ResourceLedger::new(budget(1000));
        let mut sg = l.admit(Estimate::known(budget(500))).unwrap();
        let mut tg = l.admit(Estimate::known(budget(500))).unwrap();
        assert!(check_restore_scope(r, source, &mut sg, Some((destination, &mut tg))).is_ok());
        for wrong in [
            RestorePolicyScope {
                operation: [27; 16],
                ..b
            },
            RestorePolicyScope {
                intent_digest: [27; 32],
                ..b
            },
            RestorePolicyScope {
                source: RestoreSourceCoordinates {
                    root: [28; 32],
                    ..b.source
                },
                ..b
            },
            RestorePolicyScope {
                source: RestoreSourceCoordinates {
                    archive_digest: [28; 32],
                    ..b.source
                },
                ..b
            },
            RestorePolicyScope {
                source: RestoreSourceCoordinates {
                    extent_digest: None,
                    ..b.source
                },
                ..b
            },
            RestorePolicyScope {
                source: RestoreSourceCoordinates {
                    cut: RestoreCutCoordinates {
                        frontier: 9,
                        ..b.source.cut
                    },
                    ..b.source
                },
                ..b
            },
            RestorePolicyScope {
                source: RestoreSourceCoordinates {
                    cut: RestoreCutCoordinates {
                        archived_policy_epoch: 8,
                        ..b.source.cut
                    },
                    ..b.source
                },
                ..b
            },
            RestorePolicyScope {
                intent: RestoreIntent::ImportNewStore {
                    target: RestoreTargetCoordinates {
                        root: [28; 32],
                        ..target(b)
                    },
                    expected_target_catalog_epoch: 2,
                    mapping_digest: [18; 32],
                },
                ..b
            },
            RestorePolicyScope {
                intent: RestoreIntent::ImportNewStore {
                    target: target(b),
                    expected_target_catalog_epoch: 2,
                    mapping_digest: [28; 32],
                },
                ..b
            },
            RestorePolicyScope {
                intent: RestoreIntent::ImportNewStore {
                    target: target(b),
                    expected_target_catalog_epoch: 3,
                    mapping_digest: [18; 32],
                },
                ..b
            },
            RestorePolicyScope {
                governance: RestoreGovernanceCoordinates {
                    generation: 10,
                    ..b.governance
                },
                ..b
            },
            RestorePolicyScope {
                governance: RestoreGovernanceCoordinates {
                    erasure_fence: [29; 32],
                    ..b.governance
                },
                ..b
            },
            RestorePolicyScope {
                governance: RestoreGovernanceCoordinates {
                    hold_coverage_digest: [29; 32],
                    ..b.governance
                },
                ..b
            },
            RestorePolicyScope {
                governance: RestoreGovernanceCoordinates {
                    route_digest: [29; 32],
                    ..b.governance
                },
                ..b
            },
            RestorePolicyScope {
                intent: RestoreIntent::InspectArchive,
                ..b
            },
        ] {
            let before = tg.held();
            assert!(check_restore_scope(
                request(wrong),
                source,
                &mut sg,
                Some((destination, &mut tg))
            )
            .is_err());
            assert_eq!(tg.held(), before); // source mismatch stops before target
        }
        for wrong in [
            RestorePolicyRequest {
                source_principal: [29; 16],
                ..r
            },
            RestorePolicyRequest {
                source_revision: b.source.cut.archived_policy_epoch,
                ..r
            },
            RestorePolicyRequest {
                target: Some(RestoreTargetPolicyRequest {
                    principal: [29; 16],
                    ..dst_actor
                }),
                ..r
            },
            RestorePolicyRequest {
                target: Some(RestoreTargetPolicyRequest {
                    revision: 8,
                    ..dst_actor
                }),
                ..r
            },
            RestorePolicyRequest { target: None, ..r },
        ] {
            assert!(
                check_restore_scope(wrong, source, &mut sg, Some((destination, &mut tg))).is_err()
            );
        }
        assert!(check_restore_scope(r, source, &mut sg, None).is_err());
        assert!(RestorePolicyScope {
            intent: RestoreIntent::ImportNewStore {
                target: RestoreTargetCoordinates {
                    store: b.source.store,
                    ..target(b)
                },
                expected_target_catalog_epoch: 2,
                mapping_digest: [18; 32]
            },
            ..b
        }
        .validate()
        .is_err());
        assert!(RestorePolicyScope {
            intent: RestoreIntent::ImportNewStore {
                target: RestoreTargetCoordinates {
                    root: b.source.root,
                    ..target(b)
                },
                expected_target_catalog_epoch: 2,
                mapping_digest: [18; 32]
            },
            ..b
        }
        .validate()
        .is_err());
        assert!(RestorePolicyScope {
            intent: RestoreIntent::ImportNewStore {
                target: RestoreTargetCoordinates {
                    writer: Some(b.source.writer),
                    ..target(b)
                },
                expected_target_catalog_epoch: 2,
                mapping_digest: [18; 32]
            },
            ..b
        }
        .validate()
        .is_err());
        assert!(RestorePolicyScope {
            intent: RestoreIntent::RelocateSameStore {
                target: RestoreTargetCoordinates {
                    store: b.source.store,
                    ..target(b)
                },
                predecessor_generation: u64::MAX,
                predecessor_record_digest: [26; 32]
            },
            ..b
        }
        .validate()
        .is_err());
        let wrong_destination = RestoreTargetPolicy::new(
            RestorePolicyScope {
                intent_digest: [27; 32],
                ..b
            },
            dst_actor.principal,
            dst_actor.revision,
            target_rights(15),
        )
        .unwrap();
        assert!(
            check_restore_scope(r, source, &mut sg, Some((wrong_destination, &mut tg))).is_err()
        );
        sg.release_checked().unwrap();
        tg.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

/// Inert exact independently reviewed private import policy scope. Complete
/// original and proposed operation identities remain borrowed, canonical plan
/// bytes are compared in full; Security neither derives nor executes them.
#[cfg(feature = "private-staging-settlement-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PrivateSettlementScope<'s> {
    pub source_store: samueldb_core::database_id::StoreId,
    pub original: samueldb_core::context::OriginalOperation<'s>,
    pub import_id: [u8; 16],
    pub settlement_id: [u8; 16],
    pub successor: samueldb_core::context::OriginalOperation<'s>,
    pub successor_owner: [u8; 32],
    pub successor_generation: u64,
    pub plan: &'s [u8],
    pub plan_digest: [u8; 32],
    pub principal: [u8; 16],
    pub policy_revision: u64,
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl PrivateSettlementScope<'_> {
    fn validate(&self, g: &mut samueldb_resource::RequestGrant<'_>) -> Result<()> {
        let lengths = [
            self.original.kind().len(),
            self.original.key().len(),
            self.successor.kind().len(),
            self.successor.key().len(),
            self.plan.len(),
        ];
        let n = lengths.into_iter().try_fold(0u64, |total, len| {
            total.checked_add(crate::units(len)?).ok_or_else(denied)
        })?;
        g.check_input_bytes(n)?;
        g.consume_work(n.checked_add(1).ok_or_else(denied)?)?;
        if self.source_store == self.original.store_id()
            || self.original.store_id() != self.successor.store_id()
            || self.original.scope() != self.successor.scope()
            || (self.original.window() == self.successor.window()
                && self.original.kind() == self.successor.kind()
                && self.original.key() == self.successor.key())
            || self.original.digest() == [0; 32]
            || self.successor.digest() == [0; 32]
            || self.import_id == [0; 16]
            || self.settlement_id == [0; 16]
            || self.successor_owner == [0; 32]
            || self.plan.is_empty()
            || self.plan_digest == [0; 32]
            || self.principal == [0; 16]
        {
            return Err(denied());
        }
        Ok(())
    }
}

/// Owner-provisioned selected policy with independent one-way revocation.
/// Construction gives metadata only: a real current original Core invocation
/// and its exact original principal binding are additionally mandatory.
#[cfg(feature = "private-staging-settlement-fixture")]
pub struct PrivateSettlementPolicy<'s> {
    scope: PrivateSettlementScope<'s>,
    rights: crate::PrivateSettlementRights,
    revoked: std::sync::atomic::AtomicBool,
    bound: std::sync::atomic::AtomicBool,
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl<'s> PrivateSettlementPolicy<'s> {
    pub fn new(
        scope: PrivateSettlementScope<'s>,
        rights: crate::PrivateSettlementRights,
        grant: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<Self> {
        scope.validate(grant)?;
        Ok(Self {
            scope,
            rights,
            revoked: std::sync::atomic::AtomicBool::new(false),
            bound: std::sync::atomic::AtomicBool::new(false),
        })
    }
    pub fn revoke(&self) {
        self.revoked
            .store(true, std::sync::atomic::Ordering::Release);
    }
    pub(crate) fn current(&self) -> Result<()> {
        if self.revoked.load(std::sync::atomic::Ordering::Acquire) || !self.rights.permits_handoff()
        {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub(crate) fn bind_once(&self) -> Result<()> {
        self.current()?;
        self.bound
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current()
    }
    pub(crate) fn check_scope(
        &self,
        observed: PrivateSettlementScope<'_>,
        grant: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        self.current()?;
        observed.validate(grant)?;
        if self.scope != observed {
            return Err(denied());
        }
        self.current()
    }
}

#[cfg(all(test, feature = "private-staging-settlement-fixture"))]
mod private_settlement_policy_tests {
    use super::*;
    use crate::PrivateSettlementRights;
    use samueldb_core::{
        context::{DurableScope, OriginalOperation},
        database_id::StoreId,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn scope() -> PrivateSettlementScope<'static> {
        let store = StoreId::new([1; 16]).unwrap();
        let scope = DurableScope::new([2; 16], [3; 16], 4).unwrap();
        PrivateSettlementScope {
            source_store: StoreId::new([7; 16]).unwrap(),
            original: OriginalOperation::new(store, scope, 1, "d1c.create", b"old", [5; 32])
                .unwrap(),
            import_id: [6; 16],
            settlement_id: [8; 16],
            successor: OriginalOperation::new(store, scope, 2, "d1c.row", b"new", [9; 32]).unwrap(),
            successor_owner: [10; 32],
            successor_generation: 2,
            plan: b"complete plan and preimage",
            plan_digest: [11; 32],
            principal: [12; 16],
            policy_revision: 4,
        }
    }
    fn limit(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, n)
            .with(Dimension::WorkUnits, n)
    }
    #[test]
    fn private_authorization_requires_both_explicit_rights_and_one_binding() {
        let l = ResourceLedger::new(limit(10000));
        let mut g = l.admit(Estimate::known(limit(10000))).unwrap();
        for (s, n) in [(false, false), (true, false), (false, true), (true, true)] {
            let p =
                PrivateSettlementPolicy::new(scope(), PrivateSettlementRights::new(s, n), &mut g)
                    .unwrap();
            assert_eq!(p.check_scope(scope(), &mut g).is_ok(), s && n);
            assert_eq!(p.bind_once().is_ok(), s && n);
            assert!(p.bind_once().is_err());
            p.revoke();
            assert!(p.check_scope(scope(), &mut g).is_err());
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_scope_refuses_foreign_changed_stale_or_replayed_labels() {
        let l = ResourceLedger::new(limit(10000));
        let mut g = l.admit(Estimate::known(limit(10000))).unwrap();
        let s = scope();
        let p = PrivateSettlementPolicy::new(s, PrivateSettlementRights::new(true, true), &mut g)
            .unwrap();
        for bad in [
            PrivateSettlementScope {
                source_store: StoreId::new([13; 16]).unwrap(),
                ..s
            },
            PrivateSettlementScope {
                import_id: [13; 16],
                ..s
            },
            PrivateSettlementScope {
                settlement_id: [13; 16],
                ..s
            },
            PrivateSettlementScope {
                principal: [13; 16],
                ..s
            },
            PrivateSettlementScope {
                policy_revision: 3,
                ..s
            },
            PrivateSettlementScope {
                successor_owner: [13; 32],
                ..s
            },
            PrivateSettlementScope {
                successor_generation: 3,
                ..s
            },
            PrivateSettlementScope {
                plan: b"complete plan and PREIMAGE",
                ..s
            },
            PrivateSettlementScope {
                plan_digest: [13; 32],
                ..s
            },
            PrivateSettlementScope {
                original: OriginalOperation::new(
                    s.original.store_id(),
                    s.original.scope(),
                    1,
                    "d1c.create",
                    b"OLD",
                    s.original.digest(),
                )
                .unwrap(),
                ..s
            },
            PrivateSettlementScope {
                successor: OriginalOperation::new(
                    s.original.store_id(),
                    s.original.scope(),
                    2,
                    "d1c.row",
                    b"new",
                    [13; 32],
                )
                .unwrap(),
                ..s
            },
            PrivateSettlementScope {
                original: OriginalOperation::new(
                    s.original.store_id(),
                    DurableScope::new([2; 16], [3; 16], 3).unwrap(),
                    1,
                    "d1c.create",
                    b"old",
                    s.original.digest(),
                )
                .unwrap(),
                ..s
            },
        ] {
            assert!(p.check_scope(bad, &mut g).is_err());
        }
        assert!(p.check_scope(s, &mut g).is_ok());
        p.revoke();
        assert!(p.check_scope(s, &mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn no_source_identity_alias_or_retry_of_original_and_work_refusal() {
        let l = ResourceLedger::new(limit(10000));
        let mut g = l.admit(Estimate::known(limit(10000))).unwrap();
        let s = scope();
        let rights = PrivateSettlementRights::new(true, true);
        for bad in [
            PrivateSettlementScope {
                source_store: s.original.store_id(),
                ..s
            },
            PrivateSettlementScope {
                settlement_id: [0; 16],
                ..s
            },
            PrivateSettlementScope {
                import_id: [0; 16],
                ..s
            },
            PrivateSettlementScope { plan: b"", ..s },
            PrivateSettlementScope {
                plan_digest: [0; 32],
                ..s
            },
            PrivateSettlementScope {
                successor: OriginalOperation::new(
                    s.original.store_id(),
                    s.original.scope(),
                    1,
                    "d1c.create",
                    b"old",
                    [13; 32],
                )
                .unwrap(),
                ..s
            },
        ] {
            assert!(PrivateSettlementPolicy::new(bad, rights, &mut g).is_err());
        }
        let p = PrivateSettlementPolicy::new(s, rights, &mut g).unwrap();
        let small = ResourceLedger::new(limit(1));
        let mut sg = small.admit(Estimate::known(limit(1))).unwrap();
        assert!(p.check_scope(s, &mut sg).is_err());
        sg.release_checked().unwrap();
        assert_eq!(small.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

/// Exact independently reviewed target successor scope. Reuses the inert
/// earlier settlement coordinates (not its policy or authority) and the exact
/// full owner-record bytes. A separate successor subject/revision and exact
/// fresh lease incarnation are mandatory. No ordinary action or receipt.
#[cfg(feature = "private-staging-successor-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PrivateExecutionScope<'s> {
    pub handoff: PrivateSettlementScope<'s>,
    pub record: &'s [u8],
    pub original_provider: [u8; 32],
    pub original_generation: u64,
    pub successor_incarnation: u64,
    pub successor_principal: [u8; 16],
    pub successor_policy_revision: u64,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl PrivateExecutionScope<'_> {
    fn validate(&self, g: &mut samueldb_resource::RequestGrant<'_>) -> Result<()> {
        self.handoff.validate(g)?;
        let n = crate::units(self.record.len())?;
        g.check_input_bytes(n)?;
        g.consume_work(n.checked_add(1).ok_or_else(denied)?)?;
        let old = u64::from_be_bytes(
            self.handoff.settlement_id[..8]
                .try_into()
                .map_err(|_| denied())?,
        );
        let child = u64::from_be_bytes(
            self.handoff.settlement_id[8..]
                .try_into()
                .map_err(|_| denied())?,
        );
        if old == 0
            || child == 0
            || self.successor_incarnation <= old
            || self.successor_principal == [0; 16]
            || self.original_provider == [0; 32]
            || self.original_generation >= self.handoff.successor_generation
            || self.record.is_empty()
        {
            return Err(denied());
        }
        Ok(())
    }
}

/// Independently provisioned successor-only policy. Exact policy scope alone
/// is inert before genuine selected S5 authority binds it. Revocation is
/// independent from original settlement and ordinary/archived credentials.
#[cfg(feature = "private-staging-successor-fixture")]
pub struct PrivateExecutionPolicy<'s> {
    scope: PrivateExecutionScope<'s>,
    rights: crate::PrivateExecutionRights,
    revoked: std::sync::atomic::AtomicBool,
    bound: std::sync::atomic::AtomicBool,
    #[cfg(feature = "private-staging-dispatch-fixture")]
    dispatch_bound: std::sync::atomic::AtomicBool,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl<'s> PrivateExecutionPolicy<'s> {
    pub fn new(
        scope: PrivateExecutionScope<'s>,
        rights: crate::PrivateExecutionRights,
        grant: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<Self> {
        scope.validate(grant)?;
        Ok(Self {
            scope,
            rights,
            revoked: std::sync::atomic::AtomicBool::new(false),
            bound: std::sync::atomic::AtomicBool::new(false),
            #[cfg(feature = "private-staging-dispatch-fixture")]
            dispatch_bound: std::sync::atomic::AtomicBool::new(false),
        })
    }
    pub fn revoke(&self) {
        self.revoked
            .store(true, std::sync::atomic::Ordering::Release);
    }
    pub(crate) fn current(&self, dispatch: bool) -> Result<()> {
        if self.revoked.load(std::sync::atomic::Ordering::Acquire)
            || (dispatch && !self.rights.permits_dispatch())
            || (!dispatch && !self.rights.permits_admission())
        {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub(crate) fn bind_once(&self) -> Result<()> {
        self.current(false)?;
        self.bound
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current(false)
    }
    #[cfg(feature = "private-staging-dispatch-fixture")]
    pub(crate) fn bind_dispatch_once(&self) -> Result<()> {
        self.current(true)?;
        if !self.bound.load(std::sync::atomic::Ordering::Acquire) {
            return Err(denied());
        }
        self.dispatch_bound
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current(true)
    }
    #[cfg(feature = "private-staging-dispatch-fixture")]
    pub(crate) const fn exact_scope(&self) -> PrivateExecutionScope<'s> {
        self.scope
    }
    pub(crate) fn check_scope(
        &self,
        observed: PrivateExecutionScope<'_>,
        dispatch: bool,
        grant: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        self.current(dispatch)?;
        observed.validate(grant)?;
        if self.scope != observed {
            return Err(denied());
        }
        self.current(dispatch)
    }
}

#[cfg(all(test, feature = "private-staging-successor-fixture"))]
mod private_execution_policy_tests {
    use super::*;
    use crate::PrivateExecutionRights;
    use samueldb_core::{
        context::{DurableScope, OriginalOperation},
        database_id::StoreId,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn scope() -> PrivateExecutionScope<'static> {
        let store = StoreId::new([1; 16]).unwrap();
        let d = DurableScope::new([2; 16], [3; 16], 4).unwrap();
        let mut settlement = [0; 16];
        settlement[..8].copy_from_slice(&1u64.to_be_bytes());
        settlement[8..].copy_from_slice(&2u64.to_be_bytes());
        PrivateExecutionScope {
            handoff: PrivateSettlementScope {
                source_store: StoreId::new([4; 16]).unwrap(),
                original: OriginalOperation::new(store, d, 1, "d1c.create", b"old", [5; 32])
                    .unwrap(),
                import_id: [6; 16],
                settlement_id: settlement,
                successor: OriginalOperation::new(store, d, 2, "d1c.write", b"new", [7; 32])
                    .unwrap(),
                successor_owner: [8; 32],
                successor_generation: 3,
                plan: b"complete reviewed plan",
                plan_digest: [9; 32],
                principal: [10; 16],
                policy_revision: 2,
            },
            record: b"full prior original settlement record",
            original_provider: [11; 32],
            original_generation: 1,
            successor_incarnation: 2,
            successor_principal: [12; 16],
            successor_policy_revision: 3,
        }
    }
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, n)
            .with(Dimension::WorkUnits, n)
    }
    #[test]
    fn separate_admission_dispatch_rights_no_ordinary_conversion_one_bind_and_revoke() {
        let l = ResourceLedger::new(budget(10000));
        let mut g = l.admit(Estimate::known(budget(10000))).unwrap();
        for (a, d) in [(false, false), (true, false), (false, true), (true, true)] {
            let p = PrivateExecutionPolicy::new(scope(), PrivateExecutionRights::new(a, d), &mut g)
                .unwrap();
            assert_eq!(p.check_scope(scope(), false, &mut g).is_ok(), a);
            assert_eq!(p.check_scope(scope(), true, &mut g).is_ok(), d);
            assert_eq!(p.bind_once().is_ok(), a);
            assert!(p.bind_once().is_err());
            p.revoke();
            assert!(p.check_scope(scope(), false, &mut g).is_err());
            assert!(p.check_scope(scope(), true, &mut g).is_err());
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_s5_scope_refuses_old_identity_source_alias_and_changed_record() {
        let l = ResourceLedger::new(budget(10000));
        let mut g = l.admit(Estimate::known(budget(10000))).unwrap();
        let s = scope();
        let h = s.handoff;
        let rights = PrivateExecutionRights::new(true, true);
        let p = PrivateExecutionPolicy::new(s, rights, &mut g).unwrap();
        for changed in [
            PrivateExecutionScope {
                successor_principal: h.principal,
                ..s
            },
            PrivateExecutionScope {
                successor_policy_revision: 2,
                ..s
            },
            PrivateExecutionScope {
                successor_incarnation: 3,
                ..s
            },
            PrivateExecutionScope {
                successor_incarnation: 1,
                ..s
            },
            PrivateExecutionScope {
                original_provider: [13; 32],
                ..s
            },
            PrivateExecutionScope {
                original_generation: 2,
                ..s
            },
            PrivateExecutionScope {
                record: b"full prior original settlement recorD",
                ..s
            },
            PrivateExecutionScope {
                handoff: PrivateSettlementScope {
                    source_store: h.original.store_id(),
                    ..h
                },
                ..s
            },
            PrivateExecutionScope {
                handoff: PrivateSettlementScope {
                    plan: b"complete reviewed plaN",
                    ..h
                },
                ..s
            },
            PrivateExecutionScope {
                handoff: PrivateSettlementScope {
                    plan_digest: [13; 32],
                    ..h
                },
                ..s
            },
            PrivateExecutionScope {
                handoff: PrivateSettlementScope {
                    settlement_id: [13; 16],
                    ..h
                },
                ..s
            },
            PrivateExecutionScope {
                handoff: PrivateSettlementScope {
                    successor: h.original,
                    ..h
                },
                ..s
            },
            PrivateExecutionScope {
                handoff: PrivateSettlementScope {
                    successor: OriginalOperation::new(
                        h.successor.store_id(),
                        h.successor.scope(),
                        2,
                        "d1c.write",
                        b"NEW",
                        h.successor.digest(),
                    )
                    .unwrap(),
                    ..h
                },
                ..s
            },
        ] {
            assert!(p.check_scope(changed, false, &mut g).is_err());
            assert!(p.check_scope(changed, true, &mut g).is_err());
        }
        assert!(PrivateExecutionPolicy::new(
            PrivateExecutionScope { record: b"", ..s },
            rights,
            &mut g
        )
        .is_err());
        assert!(p.check_scope(s, false, &mut g).is_ok());
        let small = ResourceLedger::new(budget(1));
        let mut sg = small.admit(Estimate::known(budget(1))).unwrap();
        assert!(p.check_scope(s, false, &mut sg).is_err());
        sg.release_checked().unwrap();
        assert_eq!(small.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "private-staging-dispatch-fixture")]
    #[test]
    fn actual_dispatch_marker_requires_prior_binding_and_separate_current_right_once() {
        let l = ResourceLedger::new(budget(10000));
        let mut g = l.admit(Estimate::known(budget(10000))).unwrap();
        for (a, d) in [(false, false), (true, false), (false, true), (true, true)] {
            let p = PrivateExecutionPolicy::new(scope(), PrivateExecutionRights::new(a, d), &mut g)
                .unwrap();
            assert!(p.bind_dispatch_once().is_err());
            assert_eq!(p.bind_once().is_ok(), a);
            assert_eq!(p.bind_dispatch_once().is_ok(), a && d);
            assert!(p.bind_dispatch_once().is_err());
            p.revoke();
            assert!(p.bind_dispatch_once().is_err());
        }
        let p =
            PrivateExecutionPolicy::new(scope(), PrivateExecutionRights::new(true, true), &mut g)
                .unwrap();
        p.bind_once().unwrap();
        p.revoke();
        assert!(p.bind_dispatch_once().is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "private-staging-row-recovery-fixture")]
    #[test]
    fn independent_postterminal_recovery_and_retirement_rights_exact_one_use() {
        let l = ResourceLedger::new(budget(100000));
        let mut g = l.admit(Estimate::known(budget(100000))).unwrap();
        let s = PrivatePostterminalScope {
            stage: scope(),
            committed: samueldb_core::PrivateDispatchCommitCoordinates {
                transaction: [22; 16],
                position: 2,
                wal_writer: [23; 16],
                wal_object: 1,
                wal_ordinal: 6,
                effect_count: 1,
            },
            recovered_basis: b"independently reviewed actual committed postimage",
            recovery_principal: [24; 16],
            recovery_policy_revision: 4,
        };
        for (recover, retire) in [(false, false), (true, false), (false, true), (true, true)] {
            let p = PrivatePostterminalPolicy::new(
                s,
                crate::PrivatePostterminalRights::new(recover, retire),
                &mut g,
            )
            .unwrap();
            assert_eq!(p.check_scope(s, false, &mut g).is_ok(), recover);
            assert_eq!(p.check_scope(s, true, &mut g).is_ok(), recover && retire);
            assert!(p.bind_retirement_once().is_err());
            assert_eq!(p.bind_once().is_ok(), recover);
            assert!(p.bind_once().is_err());
            assert_eq!(p.bind_retirement_once().is_ok(), recover && retire);
            assert_eq!(p.retirement_bound(), recover && retire);
            assert!(p.bind_retirement_once().is_err());
            p.revoke();
            assert!(p.check_scope(s, false, &mut g).is_err());
            assert!(p.check_scope(s, true, &mut g).is_err());
        }
        let p = PrivatePostterminalPolicy::new(
            s,
            crate::PrivatePostterminalRights::new(true, true),
            &mut g,
        )
        .unwrap();
        for changed in [
            PrivatePostterminalScope {
                recovery_principal: [25; 16],
                ..s
            },
            PrivatePostterminalScope {
                recovery_policy_revision: 5,
                ..s
            },
            PrivatePostterminalScope {
                recovered_basis: b"substitute bytes",
                ..s
            },
            PrivatePostterminalScope {
                committed: samueldb_core::PrivateDispatchCommitCoordinates {
                    position: 3,
                    ..s.committed
                },
                ..s
            },
            PrivatePostterminalScope {
                committed: samueldb_core::PrivateDispatchCommitCoordinates {
                    effect_count: 2,
                    ..s.committed
                },
                ..s
            },
            PrivatePostterminalScope {
                stage: PrivateExecutionScope {
                    successor_policy_revision: 8,
                    ..s.stage
                },
                ..s
            },
            PrivatePostterminalScope {
                stage: PrivateExecutionScope {
                    record: b"changed record",
                    ..s.stage
                },
                ..s
            },
        ] {
            assert!(p.check_scope(changed, false, &mut g).is_err());
        }
        let small = ResourceLedger::new(budget(1));
        let mut sg = small.admit(Estimate::known(budget(1))).unwrap();
        assert!(p.check_scope(s, false, &mut sg).is_err());
        sg.release_checked().unwrap();
        assert_eq!(small.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    #[test]
    fn exact_independent_complete_and_remaining_rights_and_scope() {
        let ledger = ResourceLedger::new(budget(200000));
        let mut g = ledger.admit(Estimate::known(budget(200000))).unwrap();
        let prior = PrivatePostterminalScope {
            stage: scope(),
            committed: samueldb_core::PrivateDispatchCommitCoordinates {
                transaction: [21; 16],
                position: 2,
                wal_writer: [23; 16],
                wal_object: 1,
                wal_ordinal: 6,
                effect_count: 1,
            },
            recovered_basis: b"exact independently reviewed committed bytes",
            recovery_principal: [24; 16],
            recovery_policy_revision: 4,
        };
        let complete = PrivatePlanReviewScope {
            prior,
            committed: 1,
            total: 1,
            next: None,
            review_principal: [25; 16],
            review_policy_revision: 5,
        };
        let next = PrivatePlannedReview {
            operation: OriginalOperation::new(
                prior.stage.handoff.successor.store_id(),
                prior.stage.handoff.successor.scope(),
                3,
                "d1c.write",
                b"later exact op",
                [26; 32],
            )
            .unwrap(),
            transaction: [27; 16],
            request: b"canonical next request",
            position: 3,
            first_ordinal: 7,
            terminal_ordinal: 9,
        };
        let remaining = PrivatePlanReviewScope {
            total: 2,
            next: Some(next),
            ..complete
        };
        for (a, b) in [(false, false), (true, false), (false, true), (true, true)] {
            for (s, allowed) in [(complete, a), (remaining, b)] {
                let p = PrivatePlanReviewPolicy::new(
                    s,
                    crate::PrivatePlanReviewRights::new(a, b),
                    &mut g,
                )
                .unwrap();
                assert_eq!(p.check_scope(s, &mut g).is_ok(), allowed);
                assert_eq!(p.bind_once().is_ok(), allowed);
                assert!(p.bind_once().is_err());
                p.revoke();
                assert!(p.check_scope(s, &mut g).is_err());
            }
        }
        let rights = crate::PrivatePlanReviewRights::new(true, true);
        let p = PrivatePlanReviewPolicy::new(remaining, rights, &mut g).unwrap();
        for changed in [
            complete,
            PrivatePlanReviewScope {
                review_policy_revision: 9,
                ..remaining
            },
            PrivatePlanReviewScope {
                review_principal: [29; 16],
                ..remaining
            },
            PrivatePlanReviewScope {
                total: 3,
                ..remaining
            },
            PrivatePlanReviewScope {
                prior: PrivatePostterminalScope {
                    recovered_basis: b"changed postimage",
                    ..prior
                },
                ..remaining
            },
            PrivatePlanReviewScope {
                next: Some(PrivatePlannedReview {
                    request: b"changed future canonical request",
                    ..next
                }),
                ..remaining
            },
            PrivatePlanReviewScope {
                next: Some(PrivatePlannedReview {
                    transaction: [28; 16],
                    ..next
                }),
                ..remaining
            },
            PrivatePlanReviewScope {
                next: Some(PrivatePlannedReview {
                    terminal_ordinal: 10,
                    ..next
                }),
                ..remaining
            },
        ] {
            assert!(p.check_scope(changed, &mut g).is_err());
        }
        for bad in [
            PrivatePlanReviewScope {
                committed: 0,
                ..complete
            },
            PrivatePlanReviewScope {
                committed: 2,
                ..complete
            },
            PrivatePlanReviewScope {
                next: None,
                ..remaining
            },
            PrivatePlanReviewScope {
                next: Some(next),
                ..complete
            },
            PrivatePlanReviewScope {
                next: Some(PrivatePlannedReview {
                    position: 4,
                    ..next
                }),
                ..remaining
            },
            PrivatePlanReviewScope {
                next: Some(PrivatePlannedReview {
                    first_ordinal: 8,
                    ..next
                }),
                ..remaining
            },
            PrivatePlanReviewScope {
                next: Some(PrivatePlannedReview {
                    operation: prior.stage.handoff.successor,
                    ..next
                }),
                ..remaining
            },
            PrivatePlanReviewScope {
                next: Some(PrivatePlannedReview {
                    transaction: prior.committed.transaction,
                    ..next
                }),
                ..remaining
            },
        ] {
            assert!(PrivatePlanReviewPolicy::new(bad, rights, &mut g).is_err());
        }
        let small = ResourceLedger::new(budget(1));
        let mut sg = small.admit(Estimate::known(budget(1))).unwrap();
        assert!(p.check_scope(remaining, &mut sg).is_err());
        sg.release_checked().unwrap();
        assert_eq!(small.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "private-staging-next-owner-fixture")]
    #[test]
    fn exact_independent_fresh_next_qualification_no_review_conversion() {
        let l = ResourceLedger::new(budget(200000));
        let mut g = l.admit(Estimate::known(budget(200000))).unwrap();
        let stage = scope();
        let prior = PrivatePostterminalScope {
            stage,
            committed: samueldb_core::PrivateDispatchCommitCoordinates {
                transaction: [21; 16],
                position: 2,
                wal_writer: [23; 16],
                wal_object: 1,
                wal_ordinal: 6,
                effect_count: 1,
            },
            recovered_basis: b"exact previous physically observed full postimage",
            recovery_principal: [24; 16],
            recovery_policy_revision: 4,
        };
        let next = PrivatePlannedReview {
            operation: OriginalOperation::new(
                stage.handoff.successor.store_id(),
                stage.handoff.successor.scope(),
                3,
                "d1c.write",
                b"later exact op",
                [26; 32],
            )
            .unwrap(),
            transaction: [27; 16],
            request: b"canonical retained next request",
            position: 3,
            first_ordinal: 7,
            terminal_ordinal: 9,
        };
        let reviewed = PrivatePlanReviewScope {
            prior,
            committed: 1,
            total: 2,
            next: Some(next),
            review_principal: [25; 16],
            review_policy_revision: 5,
        };
        let s = PrivateNextOwnerScope {
            prior: reviewed,
            next_record: b"exact previously reviewed Core next record",
            owner_provider: stage.handoff.successor_owner,
            owner_generation: stage.handoff.successor_generation + 1,
            owner_incarnation: stage.successor_incarnation + 1,
            admission_principal: [28; 16],
            admission_policy_revision: 6,
        };
        for allowed in [false, true] {
            let p =
                PrivateNextOwnerPolicy::new(s, crate::PrivateNextOwnerRights::new(allowed), &mut g)
                    .unwrap();
            assert_eq!(p.check_scope(s, &mut g).is_ok(), allowed);
            assert_eq!(p.bind_once().is_ok(), allowed);
            assert!(p.bind_once().is_err());
            p.revoke();
            assert!(p.check_scope(s, &mut g).is_err());
        }
        let rights = crate::PrivateNextOwnerRights::new(true);
        let p = PrivateNextOwnerPolicy::new(s, rights, &mut g).unwrap();
        for changed in [
            PrivateNextOwnerScope {
                admission_principal: [29; 16],
                ..s
            },
            PrivateNextOwnerScope {
                admission_policy_revision: 7,
                ..s
            },
            PrivateNextOwnerScope {
                owner_generation: s.owner_generation + 1,
                ..s
            },
            PrivateNextOwnerScope {
                owner_incarnation: s.owner_incarnation + 1,
                ..s
            },
            PrivateNextOwnerScope {
                owner_provider: [29; 32],
                ..s
            },
            PrivateNextOwnerScope {
                next_record: b"changed record",
                ..s
            },
            PrivateNextOwnerScope {
                prior: PrivatePlanReviewScope {
                    total: 3,
                    ..reviewed
                },
                ..s
            },
            PrivateNextOwnerScope {
                prior: PrivatePlanReviewScope {
                    next: Some(PrivatePlannedReview {
                        request: b"changed canonical request",
                        ..next
                    }),
                    ..reviewed
                },
                ..s
            },
            PrivateNextOwnerScope {
                prior: PrivatePlanReviewScope {
                    prior: PrivatePostterminalScope {
                        recovered_basis: b"wrong physical postimage",
                        ..prior
                    },
                    ..reviewed
                },
                ..s
            },
        ] {
            assert!(p.check_scope(changed, &mut g).is_err());
        }
        for invalid in [
            PrivateNextOwnerScope {
                owner_generation: stage.handoff.successor_generation,
                ..s
            },
            PrivateNextOwnerScope {
                owner_incarnation: stage.successor_incarnation,
                ..s
            },
            PrivateNextOwnerScope {
                prior: PrivatePlanReviewScope {
                    next: None,
                    total: 1,
                    ..reviewed
                },
                ..s
            },
            PrivateNextOwnerScope {
                next_record: b"",
                ..s
            },
            PrivateNextOwnerScope {
                admission_principal: [0; 16],
                ..s
            },
        ] {
            assert!(PrivateNextOwnerPolicy::new(invalid, rights, &mut g).is_err());
        }
        let small = ResourceLedger::new(budget(1));
        let mut sg = small.admit(Estimate::known(budget(1))).unwrap();
        assert!(p.check_scope(s, &mut sg).is_err());
        sg.release_checked().unwrap();
        assert_eq!(small.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    #[test]
    fn exact_independent_second_dispatch_scope_and_revocation() {
        let l = ResourceLedger::new(budget(200000));
        let mut g = l.admit(Estimate::known(budget(200000))).unwrap();
        let stage = scope();
        let prior = PrivatePostterminalScope {
            stage,
            committed: samueldb_core::PrivateDispatchCommitCoordinates {
                transaction: [21; 16],
                position: 2,
                wal_writer: [23; 16],
                wal_object: 1,
                wal_ordinal: 6,
                effect_count: 1,
            },
            recovered_basis: b"exact previous physically observed full postimage",
            recovery_principal: [24; 16],
            recovery_policy_revision: 4,
        };
        let next = PrivatePlannedReview {
            operation: OriginalOperation::new(
                stage.handoff.successor.store_id(),
                stage.handoff.successor.scope(),
                3,
                "d1c.write",
                b"later exact op",
                [26; 32],
            )
            .unwrap(),
            transaction: [27; 16],
            request: b"canonical retained next request",
            position: 3,
            first_ordinal: 7,
            terminal_ordinal: 9,
        };
        let reviewed = PrivatePlanReviewScope {
            prior,
            committed: 1,
            total: 2,
            next: Some(next),
            review_principal: [25; 16],
            review_policy_revision: 5,
        };
        let owner = PrivateNextOwnerScope {
            prior: reviewed,
            next_record: b"exact previously reviewed Core next record",
            owner_provider: stage.handoff.successor_owner,
            owner_generation: stage.handoff.successor_generation + 1,
            owner_incarnation: stage.successor_incarnation + 1,
            admission_principal: [28; 16],
            admission_policy_revision: 6,
        };
        let s = PrivateNextDispatchScope {
            owner,
            dispatch_principal: [30; 16],
            dispatch_policy_revision: 7,
        };
        for allowed in [false, true] {
            let policy = PrivateNextDispatchPolicy::new(
                s,
                crate::PrivateNextDispatchRights::new(allowed),
                &mut g,
            )
            .unwrap();
            assert_eq!(policy.check_scope(s, &mut g).is_ok(), allowed);
            assert_eq!(policy.bind_once().is_ok(), allowed);
            assert!(policy.bind_once().is_err());
            assert_eq!(policy.dispatch_once().is_ok(), allowed);
            assert!(policy.dispatch_once().is_err());
            policy.revoke();
            assert!(policy.check_scope(s, &mut g).is_err());
        }
        let p =
            PrivateNextDispatchPolicy::new(s, crate::PrivateNextDispatchRights::new(true), &mut g)
                .unwrap();
        for changed in [
            PrivateNextDispatchScope {
                dispatch_principal: [31; 16],
                ..s
            },
            PrivateNextDispatchScope {
                dispatch_policy_revision: 8,
                ..s
            },
            PrivateNextDispatchScope {
                owner: PrivateNextOwnerScope {
                    owner_incarnation: owner.owner_incarnation + 1,
                    ..owner
                },
                ..s
            },
            PrivateNextDispatchScope {
                owner: PrivateNextOwnerScope {
                    next_record: b"changed exact record",
                    ..owner
                },
                ..s
            },
            PrivateNextDispatchScope {
                owner: PrivateNextOwnerScope {
                    prior: PrivatePlanReviewScope {
                        next: Some(PrivatePlannedReview {
                            request: b"different exact request",
                            ..next
                        }),
                        ..reviewed
                    },
                    ..owner
                },
                ..s
            },
            PrivateNextDispatchScope {
                owner: PrivateNextOwnerScope {
                    prior: PrivatePlanReviewScope {
                        prior: PrivatePostterminalScope {
                            recovered_basis: b"different physical prefix",
                            ..prior
                        },
                        ..reviewed
                    },
                    ..owner
                },
                ..s
            },
        ] {
            assert!(p.check_scope(changed, &mut g).is_err());
        }
        assert!(PrivateNextDispatchPolicy::new(
            PrivateNextDispatchScope {
                dispatch_principal: [0; 16],
                ..s
            },
            crate::PrivateNextDispatchRights::new(true),
            &mut g
        )
        .is_err());
        let small = ResourceLedger::new(budget(1));
        let mut sg = small.admit(Estimate::known(budget(1))).unwrap();
        assert!(p.check_scope(s, &mut sg).is_err());
        sg.release_checked().unwrap();
        assert_eq!(small.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

/// Independently reviewed postterminal target scope. Prior execution metadata
/// is retained as inert identity only: neither its one-use authorization nor
/// its policy revocation state grants or retroactively denies a known commit.
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PrivatePostterminalScope<'s> {
    pub stage: PrivateExecutionScope<'s>,
    pub committed: samueldb_core::PrivateDispatchCommitCoordinates,
    pub recovered_basis: &'s [u8],
    pub recovery_principal: [u8; 16],
    pub recovery_policy_revision: u64,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl PrivatePostterminalScope<'_> {
    fn validate(&self, grant: &mut samueldb_resource::RequestGrant<'_>) -> Result<()> {
        self.stage.validate(grant)?;
        let n = crate::units(self.recovered_basis.len())?;
        grant.check_input_bytes(n)?;
        grant.consume_work(n.checked_add(1).ok_or_else(denied)?)?;
        let c = self.committed;
        if c.transaction == [0; 16]
            || c.position == 0
            || c.wal_writer == [0; 16]
            || c.wal_object == 0
            || c.effect_count == 0
            || c.effect_count
                .checked_add(2)
                .is_none_or(|v| c.wal_ordinal < v)
            || self.recovered_basis.is_empty()
            || self.recovery_principal == [0; 16]
        {
            return Err(denied());
        }
        Ok(())
    }
}

/// Current independent selected target recovery/retirement policy. A
/// structural scope is not authority until genuine exact current private
/// ownership permits bind it. No general Model publication.
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct PrivatePostterminalPolicy<'s> {
    scope: PrivatePostterminalScope<'s>,
    rights: crate::PrivatePostterminalRights,
    revoked: std::sync::atomic::AtomicBool,
    bound: std::sync::atomic::AtomicBool,
    retirement_bound: std::sync::atomic::AtomicBool,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'s> PrivatePostterminalPolicy<'s> {
    pub fn new(
        scope: PrivatePostterminalScope<'s>,
        rights: crate::PrivatePostterminalRights,
        grant: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<Self> {
        scope.validate(grant)?;
        Ok(Self {
            scope,
            rights,
            revoked: std::sync::atomic::AtomicBool::new(false),
            bound: std::sync::atomic::AtomicBool::new(false),
            retirement_bound: std::sync::atomic::AtomicBool::new(false),
        })
    }
    pub fn revoke(&self) {
        self.revoked
            .store(true, std::sync::atomic::Ordering::Release);
    }
    pub(crate) fn current(&self, retiring: bool) -> Result<()> {
        if self.revoked.load(std::sync::atomic::Ordering::Acquire)
            || (retiring && !self.rights.permits_retirement())
            || (!retiring && !self.rights.permits_recovery())
        {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub(crate) fn bind_once(&self) -> Result<()> {
        self.current(false)?;
        self.bound
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current(false)
    }
    pub(crate) fn bind_retirement_once(&self) -> Result<()> {
        self.current(true)?;
        if !self.bound.load(std::sync::atomic::Ordering::Acquire) {
            return Err(denied());
        }
        self.retirement_bound
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current(true)
    }
    pub(crate) fn retirement_bound(&self) -> bool {
        self.retirement_bound
            .load(std::sync::atomic::Ordering::Acquire)
    }
    pub(crate) fn check_scope(
        &self,
        observed: PrivatePostterminalScope<'_>,
        retiring: bool,
        grant: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        self.current(retiring)?;
        observed.validate(grant)?;
        let n = crate::units(self.scope.recovered_basis.len())?
            .checked_add(crate::units(self.scope.stage.handoff.plan.len())?)
            .and_then(|v| v.checked_add(u64::try_from(self.scope.stage.record.len()).ok()?))
            .ok_or_else(denied)?;
        grant.check_input_bytes(n)?;
        grant.consume_work(n)?;
        if self.scope != observed {
            return Err(denied());
        }
        self.current(retiring)
    }
}

/// Inert independently reviewed first remaining operation. The actual
/// retained Transaction roster supplies an independently observed comparison;
/// Security does not generate canonical requests, attest completeness, or
/// authorize this prospective operation's execution.
#[cfg(feature = "private-staging-plan-disposition-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PrivatePlannedReview<'s> {
    pub operation: samueldb_core::context::OriginalOperation<'s>,
    pub transaction: [u8; 16],
    pub request: &'s [u8],
    pub position: u64,
    pub first_ordinal: u64,
    pub terminal_ordinal: u64,
}
/// Exact independently reviewed whole-plan classification scope. Retired
/// prior status and prior policies are inert provenance, never current rights.
#[cfg(feature = "private-staging-plan-disposition-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PrivatePlanReviewScope<'s> {
    pub prior: PrivatePostterminalScope<'s>,
    pub committed: u64,
    pub total: u64,
    pub next: Option<PrivatePlannedReview<'s>>,
    pub review_principal: [u8; 16],
    pub review_policy_revision: u64,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl PrivatePlanReviewScope<'_> {
    fn validate(&self, grant: &mut samueldb_resource::RequestGrant<'_>) -> Result<()> {
        self.prior.validate(grant)?;
        grant.consume_work(1)?;
        if self.committed == 0
            || self.committed > self.total
            || self.next.is_some() != (self.committed < self.total)
            || self.review_principal == [0; 16]
        {
            return Err(denied());
        }
        if let Some(next) = self.next {
            let op = next.operation;
            let prev = self.prior.stage.handoff.successor;
            let create = self.prior.stage.handoff.original;
            let c = self.prior.committed;
            let n = crate::units(op.key().len())?
                .checked_add(crate::units(op.kind().len())?)
                .and_then(|v| v.checked_add(u64::try_from(next.request.len()).ok()?))
                .ok_or_else(denied)?;
            grant.check_input_bytes(n)?;
            grant.consume_work(n)?;
            let same_key = |a: samueldb_core::context::OriginalOperation<'_>| {
                a.window() == op.window() && a.kind() == op.kind() && a.key() == op.key()
            };
            if op.store_id() != prev.store_id()
                || op.scope() != prev.scope()
                || same_key(prev)
                || same_key(create)
                || op.digest() == [0; 32]
                || next.transaction == [0; 16]
                || next.transaction == c.transaction
                || next.request.is_empty()
                || c.position.checked_add(1) != Some(next.position)
                || c.wal_ordinal.checked_add(1) != Some(next.first_ordinal)
                || next
                    .first_ordinal
                    .checked_add(2)
                    .is_none_or(|v| next.terminal_ordinal < v)
            {
                return Err(denied());
            }
        }
        Ok(())
    }
}
/// Current independent whole-plan classification policy. Exact scope and
/// right are inert until bound to the actual genuine post-retirement permit.
/// Revocation/refusal never overwrites already known earlier commit.
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub struct PrivatePlanReviewPolicy<'s> {
    scope: PrivatePlanReviewScope<'s>,
    rights: crate::PrivatePlanReviewRights,
    revoked: std::sync::atomic::AtomicBool,
    bound: std::sync::atomic::AtomicBool,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'s> PrivatePlanReviewPolicy<'s> {
    pub fn new(
        scope: PrivatePlanReviewScope<'s>,
        rights: crate::PrivatePlanReviewRights,
        grant: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<Self> {
        scope.validate(grant)?;
        Ok(Self {
            scope,
            rights,
            revoked: std::sync::atomic::AtomicBool::new(false),
            bound: std::sync::atomic::AtomicBool::new(false),
        })
    }
    pub fn revoke(&self) {
        self.revoked
            .store(true, std::sync::atomic::Ordering::Release)
    }
    pub(crate) fn current(&self) -> Result<()> {
        if self.revoked.load(std::sync::atomic::Ordering::Acquire)
            || !self.rights.permits(self.scope.next.is_some())
        {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub(crate) fn bind_once(&self) -> Result<()> {
        self.current()?;
        self.bound
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current()
    }
    pub(crate) fn check_scope(
        &self,
        observed: PrivatePlanReviewScope<'_>,
        grant: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        self.current()?;
        // Bound actual byte-comparison work for both complete expectations
        // and independent owner observations; no arbitrary roster cap.
        self.scope.validate(grant)?;
        observed.validate(grant)?;
        if self.scope != observed {
            return Err(denied());
        }
        self.current()
    }
}

/// Exact independently reviewed next nonserving owner scope. The previous
/// Remaining classification is required as inert whole-plan provenance,
/// not a transferable policy. Complete cannot mint a next owner.
#[cfg(feature = "private-staging-next-owner-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PrivateNextOwnerScope<'s> {
    pub prior: PrivatePlanReviewScope<'s>,
    pub next_record: &'s [u8],
    pub owner_provider: [u8; 32],
    pub owner_generation: u64,
    pub owner_incarnation: u64,
    pub admission_principal: [u8; 16],
    pub admission_policy_revision: u64,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl PrivateNextOwnerScope<'_> {
    fn validate(&self, g: &mut samueldb_resource::RequestGrant<'_>) -> Result<()> {
        self.prior.validate(g)?;
        let n = crate::units(self.next_record.len())?;
        g.check_input_bytes(n)?;
        g.consume_work(n.checked_add(1).ok_or_else(denied)?)?;
        let previous = self.prior.prior.stage;
        if self.prior.next.is_none()
            || self.prior.committed >= self.prior.total
            || self.next_record.is_empty()
            || self.owner_provider == [0; 32]
            || self.owner_generation <= previous.handoff.successor_generation
            || self.owner_incarnation <= previous.successor_incarnation
            || self.admission_principal == [0; 16]
        {
            return Err(denied());
        }
        Ok(())
    }
}
/// Current independent selected next-owner qualification policy. Even an
/// exact policy is inert before genuine actual current Core owner binding;
/// no effect, dispatch, writer conversion, receipt or publication.
#[cfg(feature = "private-staging-next-owner-fixture")]
pub struct PrivateNextOwnerPolicy<'s> {
    scope: PrivateNextOwnerScope<'s>,
    rights: crate::PrivateNextOwnerRights,
    revoked: std::sync::atomic::AtomicBool,
    bound: std::sync::atomic::AtomicBool,
}
#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'s> PrivateNextOwnerPolicy<'s> {
    pub fn new(
        scope: PrivateNextOwnerScope<'s>,
        rights: crate::PrivateNextOwnerRights,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<Self> {
        scope.validate(g)?;
        Ok(Self {
            scope,
            rights,
            revoked: std::sync::atomic::AtomicBool::new(false),
            bound: std::sync::atomic::AtomicBool::new(false),
        })
    }
    pub fn revoke(&self) {
        self.revoked
            .store(true, std::sync::atomic::Ordering::Release);
    }
    pub(crate) fn current(&self) -> Result<()> {
        if self.revoked.load(std::sync::atomic::Ordering::Acquire) || !self.rights.permits() {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub(crate) fn bind_once(&self) -> Result<()> {
        self.current()?;
        self.bound
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current()
    }
    pub(crate) fn check_scope(
        &self,
        observed: PrivateNextOwnerScope<'_>,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        self.current()?;
        // Full comparison costs are charged for both exact immutable
        // expectation and independently observed physical and typed basis.
        self.scope.validate(g)?;
        observed.validate(g)?;
        if self.scope != observed {
            return Err(denied());
        }
        self.current()
    }
}

/// Exact independently reviewed current dispatch actor and revision; prior owner
/// qualification remains inert provenance, never an authority for this action.
#[cfg(feature = "private-staging-next-dispatch-fixture")]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PrivateNextDispatchScope<'s> {
    pub owner: PrivateNextOwnerScope<'s>,
    pub dispatch_principal: [u8; 16],
    pub dispatch_policy_revision: u64,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl PrivateNextDispatchScope<'_> {
    fn validate(&self, g: &mut samueldb_resource::RequestGrant<'_>) -> Result<()> {
        self.owner.validate(g)?;
        g.consume_work(1)?;
        if self.dispatch_principal == [0; 16] {
            return Err(denied());
        }
        Ok(())
    }
}
/// Current independent selected next-stage physical dispatch policy. Even an
/// exact policy is inert before the genuine separate current attempt.
/// Authorization is not a receipt or publication.
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub struct PrivateNextDispatchPolicy<'s> {
    scope: PrivateNextDispatchScope<'s>,
    rights: crate::PrivateNextDispatchRights,
    revoked: std::sync::atomic::AtomicBool,
    bound: std::sync::atomic::AtomicBool,
    dispatched: std::sync::atomic::AtomicBool,
}
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'s> PrivateNextDispatchPolicy<'s> {
    pub fn new(
        scope: PrivateNextDispatchScope<'s>,
        rights: crate::PrivateNextDispatchRights,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<Self> {
        scope.validate(g)?;
        Ok(Self {
            scope,
            rights,
            revoked: std::sync::atomic::AtomicBool::new(false),
            bound: std::sync::atomic::AtomicBool::new(false),
            dispatched: std::sync::atomic::AtomicBool::new(false),
        })
    }
    pub fn revoke(&self) {
        self.revoked
            .store(true, std::sync::atomic::Ordering::Release);
    }
    pub(crate) fn current(&self) -> Result<()> {
        if self.revoked.load(std::sync::atomic::Ordering::Acquire) || !self.rights.permits() {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub(crate) fn bind_once(&self) -> Result<()> {
        self.current()?;
        self.bound
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current()
    }
    pub(crate) fn check_scope(
        &self,
        observed: PrivateNextDispatchScope<'_>,
        g: &mut samueldb_resource::RequestGrant<'_>,
    ) -> Result<()> {
        self.current()?;
        // Full comparison costs are charged for both exact immutable
        // expectation and independently observed physical and typed basis.
        self.scope.validate(g)?;
        observed.validate(g)?;
        if self.scope != observed {
            return Err(denied());
        }
        self.current()
    }

    pub(crate) fn exact_scope(&self) -> PrivateNextDispatchScope<'s> {
        self.scope
    }
    pub(crate) fn dispatch_once(&self) -> Result<()> {
        self.current()?;
        self.dispatched
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .map_err(|_| denied())?;
        self.current()
    }
}
