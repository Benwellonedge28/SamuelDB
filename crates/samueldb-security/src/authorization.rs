//! Current same-instance operation narrowing, then name/owner-object check.
//! A lookup decision is not a permit for an unchecked resolved object; this
//! crate has no catalog or provider dependencies.

use crate::permission::ObjectConstraint;
use crate::{denied, units, Action, LocalPrincipal};
use samueldb_core::context::{OperationPermit, PortPhase};
#[cfg(feature = "q0-read-extension")]
use samueldb_core::context::{Q0AttemptIdentity, Q0AttemptPermit};
use samueldb_core::database_id::InstanceIdentity;
use samueldb_core::SnapshotStamp;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use samueldb_types::{FieldSpec, LayoutIdentity, RecordLayout, TypeContext};

/// Narrow local action evidence borrowing the original opaque invocation.
/// This is neither a transaction grant, public credential, result publication
/// nor an externally serializable token. Its borrow cannot outlive the
/// original principal/permit invocation.
#[must_use]
pub struct AuthorizedUse<'operation, 'permit, 'owner> {
    permit: &'operation OperationPermit<'permit, 'owner>,
    action: Action,
    target: UseTarget<'operation>,
}

enum UseTarget<'scope> {
    Namespace,
    // This intermediate variant is held only inside AuthorizedLookup.
    LookupOnly,
    Object { name: &'scope str, id: [u8; 16] },
}

impl<'owner> AuthorizedUse<'_, '_, 'owner> {
    pub const fn action(&self) -> Action {
        self.action
    }

    /// Check current Core lifecycle immediately at the next owner boundary.
    /// This alone is not an atomic external publication gate; the transaction
    /// or effect owner must independently recheck under its owning boundary.
    pub fn validate_current(&self) -> Result<()> {
        self.permit.validate_current()
    }

    /// Inert projection of the exact already-authorized target.
    pub fn object_binding(&self) -> Option<(&str, [u8; 16])> {
        match self.target {
            UseTarget::Object { name, id } => Some((name, id)),
            _ => None,
        }
    }

    /// Recheck the specific namespace operation, not merely an available token.
    pub fn check_namespace(&self, action: Action) -> Result<()> {
        if self.action != action || !matches!(self.target, UseTarget::Namespace) {
            return Err(denied());
        }
        self.validate_current()
    }

    /// Recheck the exact bound action/object at an owning operation boundary.
    /// This remains separate from the owner's atomic publication decision.
    pub fn check_object(
        &self,
        action: Action,
        observed_owner: &InstanceIdentity<'_, 'owner>,
        observed_name: &str,
        observed_id: [u8; 16],
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        if self.action != action || !self.permit.identity().same_instance(observed_owner) {
            return Err(denied());
        }
        self.validate_current()?;
        let UseTarget::Object { name, id } = self.target else {
            return Err(denied());
        };
        if id != observed_id {
            return Err(denied());
        }
        grant.consume_work(units(name.len().min(observed_name.len()))?)?;
        if name != observed_name {
            return Err(denied());
        }
        self.validate_current()
    }
}

/// Immutable exact field request prepared before any scan. Projection order
/// is preserved; predicate fields include all branches, not just those reached
/// by a particular row. The primary ordering field is taken from owner layout.
#[derive(Clone, Copy)]
pub struct Q0FieldRequest<'r> {
    pub projection: &'r [[u8; 16]],
    pub predicate: &'r [[u8; 16]],
}

/// Trusted coordinator's inert exact descriptor/cut observation. It does not
/// create pin, attempt, use authorization, or final transfer authority.
#[derive(Clone, Copy)]
pub struct Q0OwnerView<'r, 'identity, 'owner, 'layout, 'fields> {
    pub owner: &'r InstanceIdentity<'identity, 'owner>,
    pub name: &'r str,
    pub stamp: SnapshotStamp,
    pub layout: &'r RecordLayout<'layout, 'owner, 'fields>,
}

/// Scope-bound field preauthorization for the original current Read
/// invocation, not an Attempt/ReadPin/transfer witness. An eventual Q0
/// adapter must also bind exact registered attempt+pin before scanning and
/// revalidate the owner revision at Core's sole transfer gate.
///
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0Fields;
/// fn duplicate<'o,'p,'a>(grant: AuthorizedQ0Fields<'o,'p,'a>) {
///     let _ = grant.clone();
/// }
/// ```
#[must_use]
pub struct AuthorizedQ0Fields<'operation, 'permit, 'owner> {
    use_: AuthorizedUse<'operation, 'permit, 'owner>,
    stamp: SnapshotStamp,
    relation: [u8; 16],
    primary: [u8; 16],
    request: Q0FieldRequest<'operation>,
    fields: &'operation [FieldSpec],
    types: TypeContext,
}
impl<'owner> AuthorizedQ0Fields<'_, '_, 'owner> {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn relation(&self) -> [u8; 16] {
        self.relation
    }
    pub const fn primary_order_field(&self) -> [u8; 16] {
        self.primary
    }
    pub const fn request(&self) -> Q0FieldRequest<'_> {
        self.request
    }
    /// Whole exact current authorization check, using the original Core
    /// invocation and independently supplied coherent descriptor/cut. This
    /// method cannot admit another invocation, select a pin or release output.
    pub fn check_current(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        view: Q0OwnerView<'_, '_, 'owner, '_, '_>,
        request: Q0FieldRequest<'_>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        let Q0OwnerView {
            owner: observed_owner,
            name: observed_name,
            stamp,
            layout,
        } = view;
        if !core::ptr::eq(self.use_.permit, permit)
            || permit.phase() != PortPhase::Read
            || stamp != self.stamp
            || layout.identity().parent() != self.relation
            || layout.primary().field_id() != self.primary
        {
            return Err(denied());
        }
        self.use_.check_object(
            Action::Scan,
            observed_owner,
            observed_name,
            self.relation,
            grant,
        )?;
        check_q0_layout(permit, observed_owner, stamp, layout, self.types)?;
        if self.fields.len() != layout.fields().len() {
            return Err(denied());
        }
        grant.consume_work(units(self.fields.len())?)?;
        if self.fields != layout.fields() {
            return Err(denied());
        }
        // Compare complete ordered request roles before treating this
        // preauthorization as sufficient. Meter exact finite field lists.
        for (held, wanted) in [
            (self.request.projection, request.projection),
            (self.request.predicate, request.predicate),
        ] {
            if held.len() != wanted.len() {
                return Err(denied());
            }
            grant.consume_work(units(held.len())?)?;
            if held != wanted {
                return Err(denied());
            }
        }
        self.use_.validate_current()
    }
}
/// Complete field-use authorization for one exact owner-issued Q0 attempt.
/// The opaque identity projection cannot drive or complete that attempt. The
/// already admitted Transaction owner must verify its real provider pin and
/// inventory before every physical access. Neither this token nor its cutting
/// coordinates authorize final transfer, reconstruct a result, or replace the
/// owner's current gate.
///
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0AttemptFields;
/// fn duplicate<'o,'p,'a>(grant: AuthorizedQ0AttemptFields<'o,'p,'a>) {
///     let _ = grant.clone();
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct AuthorizedQ0AttemptFields<'operation, 'permit, 'owner> {
    fields: AuthorizedQ0Fields<'operation, 'permit, 'owner>,
    attempt: Q0AttemptIdentity<'permit, 'owner>,
}
#[cfg(feature = "q0-read-extension")]
impl<'owner> AuthorizedQ0AttemptFields<'_, '_, 'owner> {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.fields.stamp()
    }
    pub const fn relation(&self) -> [u8; 16] {
        self.fields.relation()
    }
    pub const fn primary_order_field(&self) -> [u8; 16] {
        self.fields.primary_order_field()
    }
    pub const fn request(&self) -> Q0FieldRequest<'_> {
        self.fields.request()
    }

    /// Verify the exact original attempt as well as the immutable field-use
    /// grant. A second attempt on the same child and historical cut cannot
    /// reuse this grant. Recheck live provider pin separately; this does not
    /// call a provider or attest physical access or final release.
    pub fn check_current_attempt(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        attempt: &Q0AttemptPermit<'_, 'owner>,
        view: Q0OwnerView<'_, '_, 'owner, '_, '_>,
        request: Q0FieldRequest<'_>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        if attempt.is_q0_join_reference()
            || attempt.is_k1_point_reference()
            || !attempt.matches_operation(permit)
            || !attempt.matches_identity(&self.attempt)
            || !attempt.lineage().matches_grant(grant)
            || attempt.stamp() != self.fields.stamp()
            || attempt.stamp() != view.stamp
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        self.fields.check_current(permit, view, request, grant)?;
        attempt.validate_current(permit)
    }
}

/// Immutable unique field operands for an AGG0 reduction. An empty list
/// means only COUNT(*) needs rows; it is not an ordinary empty projection.
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy)]
pub struct Q0AggregateFieldRequest<'r> {
    pub operands: &'r [[u8; 16]],
}

/// Complete, attempt-bound aggregate-only authorization. The private
/// witness cannot be borrowed as an ordinary projection proof, cloned,
/// converted to a pin, serialized, or used for result publication.
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0AggregateAttemptFields;
/// fn duplicate<'o,'p,'a>(grant: AuthorizedQ0AggregateAttemptFields<'o,'p,'a>) {
///     let _ = grant.clone();
/// }
/// ```
/// ```compile_fail
/// use samueldb_security::{AuthorizedQ0AggregateAttemptFields,AuthorizedQ0AttemptFields};
/// fn widen<'o,'p,'a>(grant: AuthorizedQ0AggregateAttemptFields<'o,'p,'a>)
///     -> AuthorizedQ0AttemptFields<'o,'p,'a> { grant }
/// ```
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0AggregateAttemptFields;
/// fn extract<'o,'p,'a>(grant: AuthorizedQ0AggregateAttemptFields<'o,'p,'a>) {
///     let _ = grant.attempt;
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct AuthorizedQ0AggregateAttemptFields<'operation, 'permit, 'owner> {
    use_: AuthorizedUse<'operation, 'permit, 'owner>,
    stamp: SnapshotStamp,
    relation: [u8; 16],
    primary: [u8; 16],
    request: Q0AggregateFieldRequest<'operation>,
    fields: &'operation [FieldSpec],
    types: TypeContext,
    attempt: Q0AttemptIdentity<'permit, 'owner>,
}
#[cfg(feature = "q0-read-extension")]
impl<'owner> AuthorizedQ0AggregateAttemptFields<'_, '_, 'owner> {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn relation(&self) -> [u8; 16] {
        self.relation
    }
    pub const fn primary_order_field(&self) -> [u8; 16] {
        self.primary
    }
    pub const fn request(&self) -> Q0AggregateFieldRequest<'_> {
        self.request
    }

    /// Recheck the same original operation, enrolled attempt, resource
    /// lineage, immutable descriptor and ordered aggregate-only role list.
    /// The scanner must independently retain its actual pinned inventory.
    pub fn check_current_attempt(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        attempt: &Q0AttemptPermit<'_, 'owner>,
        view: Q0OwnerView<'_, '_, 'owner, '_, '_>,
        request: Q0AggregateFieldRequest<'_>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        if attempt.is_q0_join_reference()
            || attempt.is_k1_point_reference()
            || !core::ptr::eq(self.use_.permit, permit)
            || !attempt.matches_operation(permit)
            || !attempt.matches_identity(&self.attempt)
            || !attempt.lineage().matches_grant(grant)
            || attempt.stamp() != self.stamp
            || attempt.stamp() != view.stamp
            || permit.phase() != PortPhase::Read
            || view.layout.identity().parent() != self.relation
            || view.layout.primary().field_id() != self.primary
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        self.use_
            .check_object(Action::Scan, view.owner, view.name, self.relation, grant)?;
        check_q0_layout(permit, view.owner, view.stamp, view.layout, self.types)?;
        if self.fields.len() != view.layout.fields().len() {
            return Err(denied());
        }
        grant.consume_work(units(self.fields.len())?)?;
        if self.fields != view.layout.fields() {
            return Err(denied());
        }
        if self.request.operands.len() != request.operands.len() {
            return Err(denied());
        }
        grant.consume_work(units(self.request.operands.len())?)?;
        if self.request.operands != request.operands {
            return Err(denied());
        }
        self.use_.validate_current()?;
        attempt.validate_current(permit)
    }
}

/// Immutable complete role request for GROUP0; inert IDs are not authority.
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy)]
pub struct Q0GroupedFieldRequest<'r> {
    pub group_key: [u8; 16],
    pub operands: &'r [[u8; 16]],
}

/// Complete, attempt-bound GROUP0 authorization. The private
/// witness cannot be borrowed as an ordinary projection proof, cloned,
/// converted to a pin, serialized, or used for result publication.
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0GroupedAttemptFields;
/// fn duplicate<'o,'p,'a>(grant: AuthorizedQ0GroupedAttemptFields<'o,'p,'a>) {
///     let _ = grant.clone();
/// }
/// ```
/// ```compile_fail
/// use samueldb_security::{AuthorizedQ0GroupedAttemptFields,AuthorizedQ0AttemptFields};
/// fn widen<'o,'p,'a>(grant: AuthorizedQ0GroupedAttemptFields<'o,'p,'a>)
///     -> AuthorizedQ0AttemptFields<'o,'p,'a> { grant }
/// ```
/// ```compile_fail
/// use samueldb_security::{AuthorizedQ0GroupedAttemptFields,AuthorizedQ0AggregateAttemptFields};
/// fn global<'o,'p,'a>(grant: AuthorizedQ0GroupedAttemptFields<'o,'p,'a>)
///     -> AuthorizedQ0AggregateAttemptFields<'o,'p,'a> { grant }
/// ```
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0GroupedAttemptFields;
/// fn extract<'o,'p,'a>(grant: AuthorizedQ0GroupedAttemptFields<'o,'p,'a>) {
///     let _ = grant.attempt;
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct AuthorizedQ0GroupedAttemptFields<'operation, 'permit, 'owner> {
    use_: AuthorizedUse<'operation, 'permit, 'owner>,
    stamp: SnapshotStamp,
    relation: [u8; 16],
    primary: [u8; 16],
    request: Q0GroupedFieldRequest<'operation>,
    fields: &'operation [FieldSpec],
    types: TypeContext,
    attempt: Q0AttemptIdentity<'permit, 'owner>,
}
#[cfg(feature = "q0-read-extension")]
impl<'owner> AuthorizedQ0GroupedAttemptFields<'_, '_, 'owner> {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn relation(&self) -> [u8; 16] {
        self.relation
    }
    pub const fn primary_order_field(&self) -> [u8; 16] {
        self.primary
    }
    pub const fn request(&self) -> Q0GroupedFieldRequest<'_> {
        self.request
    }

    /// Recheck the same original operation, enrolled attempt, resource
    /// lineage, immutable descriptor and ordered exact role list.
    /// The scanner must independently retain its actual pinned inventory.
    pub fn check_current_attempt(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        attempt: &Q0AttemptPermit<'_, 'owner>,
        view: Q0OwnerView<'_, '_, 'owner, '_, '_>,
        request: Q0GroupedFieldRequest<'_>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        if attempt.is_q0_join_reference()
            || attempt.is_k1_point_reference()
            || !core::ptr::eq(self.use_.permit, permit)
            || !attempt.matches_operation(permit)
            || !attempt.matches_identity(&self.attempt)
            || !attempt.lineage().matches_grant(grant)
            || attempt.stamp() != self.stamp
            || attempt.stamp() != view.stamp
            || permit.phase() != PortPhase::Read
            || view.layout.identity().parent() != self.relation
            || view.layout.primary().field_id() != self.primary
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        self.use_
            .check_object(Action::Scan, view.owner, view.name, self.relation, grant)?;
        check_q0_layout(permit, view.owner, view.stamp, view.layout, self.types)?;
        if self.fields.len() != view.layout.fields().len() {
            return Err(denied());
        }
        grant.consume_work(units(self.fields.len())?)?;
        if self.fields != view.layout.fields() {
            return Err(denied());
        }
        grant.consume_work(1)?;
        if self.request.group_key != request.group_key
            || self.request.operands.len() != request.operands.len()
        {
            return Err(denied());
        }
        grant.consume_work(units(self.request.operands.len())?)?;
        if self.request.operands != request.operands {
            return Err(denied());
        }
        self.use_.validate_current()?;
        attempt.validate_current(permit)
    }
}

/// Immutable complete role request for Q0-ORDER1; inert IDs are not authority.
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy)]
pub struct Q0OrderFieldRequest<'r> {
    pub projection: &'r [[u8; 16]],
    pub predicate: &'r [[u8; 16]],
    pub ranking_key: [u8; 16],
}

/// Complete, attempt-bound Q0-ORDER1 authorization. The private
/// witness cannot be borrowed as an ordinary projection proof, cloned,
/// converted to a pin, serialized, or used for result publication.
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0OrderAttemptFields;
/// fn duplicate<'o,'p,'a>(grant: AuthorizedQ0OrderAttemptFields<'o,'p,'a>) {
///     let _ = grant.clone();
/// }
/// ```
/// ```compile_fail
/// use samueldb_security::{AuthorizedQ0OrderAttemptFields,AuthorizedQ0AttemptFields};
/// fn widen<'o,'p,'a>(grant: AuthorizedQ0OrderAttemptFields<'o,'p,'a>)
///     -> AuthorizedQ0AttemptFields<'o,'p,'a> { grant }
/// ```
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0OrderAttemptFields;
/// fn extract<'o,'p,'a>(grant: AuthorizedQ0OrderAttemptFields<'o,'p,'a>) {
///     let _ = grant.attempt;
/// }
/// ```
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct AuthorizedQ0OrderAttemptFields<'operation, 'permit, 'owner> {
    use_: AuthorizedUse<'operation, 'permit, 'owner>,
    stamp: SnapshotStamp,
    relation: [u8; 16],
    primary: [u8; 16],
    request: Q0OrderFieldRequest<'operation>,
    fields: &'operation [FieldSpec],
    types: TypeContext,
    attempt: Q0AttemptIdentity<'permit, 'owner>,
}
#[cfg(feature = "q0-read-extension")]
impl<'owner> AuthorizedQ0OrderAttemptFields<'_, '_, 'owner> {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn relation(&self) -> [u8; 16] {
        self.relation
    }
    pub const fn primary_order_field(&self) -> [u8; 16] {
        self.primary
    }
    pub const fn request(&self) -> Q0OrderFieldRequest<'_> {
        self.request
    }

    /// Recheck the same original operation, enrolled attempt, resource
    /// lineage, immutable descriptor and ordered exact role list.
    /// The scanner must independently retain its actual pinned inventory.
    pub fn check_current_attempt(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        attempt: &Q0AttemptPermit<'_, 'owner>,
        view: Q0OwnerView<'_, '_, 'owner, '_, '_>,
        request: Q0OrderFieldRequest<'_>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        if attempt.is_q0_join_reference()
            || attempt.is_k1_point_reference()
            || !core::ptr::eq(self.use_.permit, permit)
            || !attempt.matches_operation(permit)
            || !attempt.matches_identity(&self.attempt)
            || !attempt.lineage().matches_grant(grant)
            || attempt.stamp() != self.stamp
            || attempt.stamp() != view.stamp
            || permit.phase() != PortPhase::Read
            || view.layout.identity().parent() != self.relation
            || view.layout.primary().field_id() != self.primary
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        self.use_
            .check_object(Action::Scan, view.owner, view.name, self.relation, grant)?;
        check_q0_layout(permit, view.owner, view.stamp, view.layout, self.types)?;
        if self.fields.len() != view.layout.fields().len() {
            return Err(denied());
        }
        grant.consume_work(units(self.fields.len())?)?;
        if self.fields != view.layout.fields() {
            return Err(denied());
        }
        grant.consume_work(1)?;
        if self.request.ranking_key != request.ranking_key {
            return Err(denied());
        }
        for (held, wanted) in [
            (self.request.projection, request.projection),
            (self.request.predicate, request.predicate),
        ] {
            if held.len() != wanted.len() {
                return Err(denied());
            }
            grant.consume_work(units(held.len())?)?;
            if held != wanted {
                return Err(denied());
            }
        }
        self.use_.validate_current()?;
        attempt.validate_current(permit)
    }
}

/// Exact role-specific field purposes, not raw row authority.
#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy)]
pub struct Q0JoinFieldRequest<'r> {
    pub role: crate::JoinRole,
    pub equality: [u8; 16],
    pub residual: &'r [[u8; 16]],
    pub predicate: &'r [[u8; 16]],
    pub projection: &'r [[u8; 16]],
    pub left_join: bool,
}

/// Scoped role occurrence proof; private original attempt and exact fields.
/// Distinct from the ordinary and aggregate proofs.
/// ```compile_fail
/// use samueldb_security::{AuthorizedQ0JoinAttemptFields, AuthorizedQ0AttemptFields};
/// fn convert<'o,'p,'a>(proof: AuthorizedQ0JoinAttemptFields<'o,'p,'a>) -> AuthorizedQ0AttemptFields<'o,'p,'a> { proof }
/// ```
/// ```compile_fail
/// use samueldb_security::AuthorizedQ0JoinAttemptFields;
/// fn forge(proof: AuthorizedQ0JoinAttemptFields<'_, '_, '_>) { let _ = proof.attempt; }
/// ```
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct AuthorizedQ0JoinAttemptFields<'operation, 'permit, 'owner> {
    use_: AuthorizedUse<'operation, 'permit, 'owner>,
    stamp: SnapshotStamp,
    relation: [u8; 16],
    primary: [u8; 16],
    request: Q0JoinFieldRequest<'operation>,
    fields: &'operation [FieldSpec],
    types: TypeContext,
    attempt: Q0AttemptIdentity<'permit, 'owner>,
}
#[cfg(feature = "q0-read-extension")]
impl<'owner> AuthorizedQ0JoinAttemptFields<'_, '_, 'owner> {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn relation(&self) -> [u8; 16] {
        self.relation
    }
    pub const fn primary_order_field(&self) -> [u8; 16] {
        self.primary
    }
    pub const fn request(&self) -> Q0JoinFieldRequest<'_> {
        self.request
    }

    /// Recheck the same original operation, enrolled attempt, resource
    /// lineage, immutable descriptor and ordered exact role list.
    /// The scanner must independently retain its actual pinned inventory.
    pub fn check_current_attempt(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        attempt: &Q0AttemptPermit<'_, 'owner>,
        view: Q0OwnerView<'_, '_, 'owner, '_, '_>,
        request: Q0JoinFieldRequest<'_>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        if !core::ptr::eq(self.use_.permit, permit)
            || !attempt.is_q0_join_reference()
            || !attempt.matches_operation(permit)
            || !attempt.matches_identity(&self.attempt)
            || !attempt.lineage().matches_grant(grant)
            || attempt.stamp() != self.stamp
            || attempt.stamp() != view.stamp
            || permit.phase() != PortPhase::Read
            || view.layout.identity().parent() != self.relation
            || view.layout.primary().field_id() != self.primary
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        self.use_
            .check_object(Action::Scan, view.owner, view.name, self.relation, grant)?;
        check_q0_layout(permit, view.owner, view.stamp, view.layout, self.types)?;
        if self.fields.len() != view.layout.fields().len() {
            return Err(denied());
        }
        grant.consume_work(units(self.fields.len())?)?;
        if self.fields != view.layout.fields() {
            return Err(denied());
        }
        grant.consume_work(1)?;
        if self.request.equality != request.equality
            || self.request.role != request.role
            || self.request.left_join != request.left_join
        {
            return Err(denied());
        }
        for (held, wanted) in [
            (self.request.projection, request.projection),
            (self.request.predicate, request.predicate),
            (self.request.residual, request.residual),
        ] {
            if held.len() != wanted.len() {
                return Err(denied());
            }
            grant.consume_work(units(held.len())?)?;
            if held != wanted {
                return Err(denied());
            }
        }
        self.use_.validate_current()?;
        attempt.validate_current(permit)
    }
}

/// Opaque borrowed K1-only authorization of a trusted coordinator's exact
/// owner-verified namespace. Never proves key resolution, absence or release.
/// ```compile_fail
/// use samueldb_security::AuthorizedK1Point;
/// fn forge(proof: AuthorizedK1Point<'_, '_, '_>) { let _ = proof.attempt; }
/// ```
/// ```compile_fail
/// use samueldb_security::{AuthorizedK1Point, AuthorizedQ0AttemptFields};
/// fn convert<'o,'p,'a>(proof: AuthorizedK1Point<'o,'p,'a>) -> AuthorizedQ0AttemptFields<'o,'p,'a> { proof }
/// ```
#[cfg(feature = "q0-read-extension")]
#[must_use]
pub struct AuthorizedK1Point<'operation, 'permit, 'owner> {
    use_: AuthorizedUse<'operation, 'permit, 'owner>,
    stamp: SnapshotStamp,
    namespace: [u8; 16],
    attempt: Q0AttemptIdentity<'permit, 'owner>,
}
#[cfg(feature = "q0-read-extension")]
impl<'owner> AuthorizedK1Point<'_, '_, 'owner> {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn namespace(&self) -> [u8; 16] {
        self.namespace
    }
    /// This borrow carries the original exact Get object capability only.
    /// The point proof still requires the enrolled immutable K1 attempt.
    pub const fn authorized_use(&self) -> &AuthorizedUse<'_, '_, 'owner> {
        &self.use_
    }
    #[allow(clippy::too_many_arguments)]
    pub fn check_current_attempt(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        attempt: &Q0AttemptPermit<'_, 'owner>,
        observed_owner: &InstanceIdentity<'_, 'owner>,
        name: &str,
        id: [u8; 16],
        stamp: SnapshotStamp,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        if !core::ptr::eq(self.use_.permit, permit)
            || !attempt.matches_operation(permit)
            || !attempt.matches_identity(&self.attempt)
            || !attempt.lineage().matches_grant(grant)
            || !attempt.is_k1_point_reference()
            || attempt.stamp() != self.stamp
            || stamp != self.stamp
            || id != self.namespace
            || permit.phase() != PortPhase::Read
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        self.use_
            .check_object(Action::Get, observed_owner, name, id, grant)?;
        attempt.validate_current(permit)
    }
}

fn check_q0_layout<'owner>(
    permit: &OperationPermit<'_, 'owner>,
    observed_owner: &InstanceIdentity<'_, 'owner>,
    stamp: SnapshotStamp,
    layout: &RecordLayout<'_, 'owner, '_>,
    types: TypeContext,
) -> Result<()> {
    if permit.phase() != PortPhase::Read
        || !permit.identity().same_instance(observed_owner)
        || stamp.database_id() != observed_owner.database_id()
        || stamp.scope_revision() != permit.local().scope_revision()
        || stamp.catalog_epoch() != layout.identity().catalog_epoch()
        || layout.identity().context() != types
    {
        return Err(denied());
    }
    let expected = LayoutIdentity::projected(
        observed_owner,
        types,
        layout.identity().parent(),
        stamp.catalog_epoch(),
    )
    .map_err(|_| denied())?;
    if !layout.identity().same_layout(&expected) {
        return Err(denied());
    }
    permit.validate_current()
}
fn check_q0_fields(
    layout: &RecordLayout<'_, '_, '_>,
    request: Q0FieldRequest<'_>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    if request.projection.is_empty() {
        return Err(crate::invalid());
    }
    // The trusted model owns a complete admitted relation layout. Unknown
    // field identity is nondisclosing refusal; never try a name/latest lookup.
    for ids in [request.projection, request.predicate] {
        for field in ids {
            grant.consume_work(1)?;
            let mut found = false;
            for spec in layout.fields() {
                grant.consume_work(1)?;
                if spec.field_id() == *field {
                    found = true;
                }
            }
            if !found {
                return Err(denied());
            }
        }
    }
    for (i, field) in request.projection.iter().enumerate() {
        for prior in &request.projection[..i] {
            grant.consume_work(1)?;
            if prior == field {
                return Err(crate::invalid());
            }
        }
    }
    Ok(())
}

/// Validate selected aggregate operands only after role preauthorization.
/// Missing and hidden fields refuse; duplicates are invalid after all roles
/// and presence are checked, never a permission bypass or extra reduction.
#[cfg(feature = "q0-read-extension")]
fn check_q0_aggregate_fields(
    layout: &RecordLayout<'_, '_, '_>,
    request: Q0AggregateFieldRequest<'_>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    for operand in request.operands {
        grant.consume_work(1)?;
        let mut found = false;
        for spec in layout.fields() {
            grant.consume_work(1)?;
            if spec.field_id() == *operand {
                found = true;
            }
        }
        if !found {
            return Err(denied());
        }
    }
    for (i, field) in request.operands.iter().enumerate() {
        for prior in &request.operands[..i] {
            grant.consume_work(1)?;
            if prior == field {
                return Err(crate::invalid());
            }
        }
    }
    Ok(())
}

/// Complete descriptor membership for an independently preauthorized key.
#[cfg(feature = "q0-read-extension")]
fn check_q0_single_field(
    layout: &RecordLayout<'_, '_, '_>,
    field: [u8; 16],
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    let mut found = false;
    for spec in layout.fields() {
        grant.consume_work(1)?;
        found |= spec.field_id() == field;
    }
    if found {
        Ok(())
    } else {
        Err(denied())
    }
}
/// Metadata/type shape is checked only after all policy roles authorize.
#[cfg(feature = "q0-read-extension")]
fn check_q0_grouped_fields(
    layout: &RecordLayout<'_, '_, '_>,
    request: Q0GroupedFieldRequest<'_>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    check_q0_single_field(layout, request.group_key, grant)?;
    check_q0_aggregate_fields(
        layout,
        Q0AggregateFieldRequest {
            operands: request.operands,
        },
        grant,
    )
}

/// Metadata/type shape is checked only after all policy roles authorize.
#[cfg(feature = "q0-read-extension")]
fn check_q0_order_fields(
    layout: &RecordLayout<'_, '_, '_>,
    request: Q0OrderFieldRequest<'_>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    check_q0_single_field(layout, request.ranking_key, grant)?;
    check_q0_fields(
        layout,
        Q0FieldRequest {
            projection: request.projection,
            predicate: request.predicate,
        },
        grant,
    )
}

/// Already authorized namespace/name lookup only. Before any typed row/key
/// or provider read, the owning adapter must supply its verified resolved
/// descriptor and same-incarnation observation for the second gate.
#[must_use]
pub struct AuthorizedLookup<'operation, 'permit, 'owner> {
    allowed: AuthorizedUse<'operation, 'permit, 'owner>,
    name: &'operation str,
    constraint: ObjectConstraint,
}

impl<'operation, 'permit, 'owner> AuthorizedLookup<'operation, 'permit, 'owner> {
    pub const fn name(&self) -> &str {
        self.name
    }

    /// Revalidate before a private name lookup or authorized absence return.
    /// This does not authorize any resolved object access by itself.
    pub fn validate_current(&self) -> Result<()> {
        self.allowed.validate_current()
    }

    /// Validate the inert expected stable ID against the already qualified
    /// exact policy-name selection before Catalog owner reference lookup.
    /// This does not authorize a descriptor or prove its existence.
    pub fn validate_expected_id(&self, expected: [u8; 16]) -> Result<()> {
        self.allowed.validate_current()?;
        if !self.constraint.accepts(expected) {
            return Err(denied());
        }
        self.allowed.validate_current()
    }

    /// Consumes lookup evidence and checks the private resolved observation
    /// from the existing catalog/model owner. The caller may not treat an
    /// arbitrary raw user ID as a verified descriptor; that authority stays
    /// with the owner. This function binds its exact observed name/id to the
    /// requested action and original same-incarnation opaque Core permit.
    pub fn authorize_resolved(
        self,
        observed_owner: &InstanceIdentity<'_, 'owner>,
        observed_name: &str,
        observed_id: [u8; 16],
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedUse<'operation, 'permit, 'owner>> {
        if !self.allowed.permit.identity().same_instance(observed_owner) {
            return Err(denied());
        }
        self.allowed.validate_current()?;
        grant.consume_work(units(self.name.len().min(observed_name.len()))?)?;
        if observed_name != self.name || !self.constraint.accepts(observed_id) {
            return Err(denied());
        }
        self.allowed.validate_current()?;
        let mut allowed = self.allowed;
        allowed.target = UseTarget::Object {
            name: self.name,
            id: observed_id,
        };
        Ok(allowed)
    }
}

/// Internal opaque full-root maintenance authorization: never a user data
/// read, result disclosure, or mutation permission. The selected first
/// local profile conservatively refuses restricted object policies here.
#[must_use]
pub struct AuthorizedMaintenance<'operation, 'permit, 'owner> {
    permit: &'operation OperationPermit<'permit, 'owner>,
}
impl AuthorizedMaintenance<'_, '_, '_> {
    pub fn validate_current(&self) -> Result<()> {
        self.permit.validate_current()
    }
}

impl<'host, 'owner, 'scope> LocalPrincipal<'host, 'owner, 'scope> {
    /// Independent Q0 relation-selection prerequisite before direct ID lookup.
    /// Checks current original permit and explicit relation membership without
    /// touching owner metadata. No field or scan authority is returned.
    pub fn precheck_q0_reference(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        expected: [u8; 16],
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        self.policy()
            .q0_fields()
            .ok_or_else(denied)?
            .require_relation(expected, grant)?;
        self.check_current(permit, Action::Scan)
    }
    /// Exact aggregate membership before a stable-ID lookup. This is an
    /// admission prerequisite only; no descriptor, field or result right
    /// is issued. Generic Scan and ordinary projection are not enough.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_q0_aggregate_reference(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        expected: [u8; 16],
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        self.policy()
            .q0_fields()
            .ok_or_else(denied)?
            .require_aggregate_relation(expected, grant)?;
        self.check_current(permit, Action::Scan)
    }

    /// Narrow an already permitted, policy-only name selection before the
    /// trusted Catalog lookup. An exact-name policy carries an internal
    /// expected ID; check its aggregate eligibility without projecting that
    /// ID publicly. AllMain has no exact ID, so check that at least one
    /// aggregate relation exists in the policy, then require the separately
    /// observed exact ID before detailed descriptor projection.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_q0_aggregate_lookup(
        &self,
        lookup: &AuthorizedLookup<'_, '_, 'owner>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        let permit = lookup.allowed.permit;
        if lookup.allowed.action != Action::Scan
            || !matches!(lookup.allowed.target, UseTarget::LookupOnly)
            || permit.phase() != PortPhase::Read
        {
            return Err(denied());
        }
        self.check_current(permit, Action::Scan)?;
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        match lookup.constraint {
            ObjectConstraint::Exact(id) => fields.require_aggregate_relation(id, grant)?,
            ObjectConstraint::AnyInCurrentMain => fields.require_any_aggregate_relation(grant)?,
        }
        self.check_current(permit, Action::Scan)
    }

    /// Exact grouped membership before a stable-ID lookup. This is an
    /// admission prerequisite only; no descriptor, field or result right
    /// is issued. Generic Scan and ordinary projection are not enough.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_q0_grouped_reference(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        expected: [u8; 16],
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        self.policy()
            .q0_fields()
            .ok_or_else(denied)?
            .require_grouped_relation(expected, grant)?;
        self.check_current(permit, Action::Scan)
    }

    /// Narrow an already permitted, policy-only name selection before the
    /// trusted Catalog lookup. An exact-name policy carries an internal
    /// expected ID; check its grouped eligibility without projecting that
    /// ID publicly. AllMain has no exact ID, so check that at least one
    /// grouped relation exists in the policy, then require the separately
    /// observed exact ID before detailed descriptor projection.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_q0_grouped_lookup(
        &self,
        lookup: &AuthorizedLookup<'_, '_, 'owner>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        let permit = lookup.allowed.permit;
        if lookup.allowed.action != Action::Scan
            || !matches!(lookup.allowed.target, UseTarget::LookupOnly)
            || permit.phase() != PortPhase::Read
        {
            return Err(denied());
        }
        self.check_current(permit, Action::Scan)?;
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        match lookup.constraint {
            ObjectConstraint::Exact(id) => fields.require_grouped_relation(id, grant)?,
            ObjectConstraint::AnyInCurrentMain => fields.require_any_grouped_relation(grant)?,
        }
        self.check_current(permit, Action::Scan)
    }

    /// Exact order membership before a stable-ID lookup. This is an
    /// admission prerequisite only; no descriptor, field or result right
    /// is issued. Generic Scan and ordinary projection are not enough.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_q0_order_reference(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        expected: [u8; 16],
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        self.policy()
            .q0_fields()
            .ok_or_else(denied)?
            .require_order_relation(expected, grant)?;
        self.check_current(permit, Action::Scan)
    }

    /// Narrow an already permitted, policy-only name selection before the
    /// trusted Catalog lookup. An exact-name policy carries an internal
    /// expected ID; check its order eligibility without projecting that
    /// ID publicly. AllMain has no exact ID, so check that at least one
    /// order relation exists in the policy, then require the separately
    /// observed exact ID before detailed descriptor projection.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_q0_order_lookup(
        &self,
        lookup: &AuthorizedLookup<'_, '_, 'owner>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        let permit = lookup.allowed.permit;
        if lookup.allowed.action != Action::Scan
            || !matches!(lookup.allowed.target, UseTarget::LookupOnly)
            || permit.phase() != PortPhase::Read
        {
            return Err(denied());
        }
        self.check_current(permit, Action::Scan)?;
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        match lookup.constraint {
            ObjectConstraint::Exact(id) => fields.require_order_relation(id, grant)?,
            ObjectConstraint::AnyInCurrentMain => fields.require_any_order_relation(grant)?,
        }
        self.check_current(permit, Action::Scan)
    }

    /// Exact join occurrence membership before a stable-ID lookup. This is an
    /// admission prerequisite only; no descriptor, field or result right
    /// is issued. Generic Scan and ordinary projection are not enough.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_q0_join_reference(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        expected: [u8; 16],
        role: crate::JoinRole,
        left_join: bool,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        self.policy()
            .q0_fields()
            .ok_or_else(denied)?
            .require_join_relation(expected, role, left_join, grant)?;
        self.check_current(permit, Action::Scan)
    }

    /// Narrow an already permitted, policy-only name selection before the
    /// trusted Catalog lookup. An exact-name policy carries an internal
    /// expected ID; check its join occurrence eligibility without projecting that
    /// ID publicly. AllMain has no exact ID, so check that at least one
    /// join occurrence relation exists in the policy, then require the separately
    /// observed exact ID before detailed descriptor projection.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_q0_join_lookup(
        &self,
        lookup: &AuthorizedLookup<'_, '_, 'owner>,
        role: crate::JoinRole,
        left_join: bool,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        let permit = lookup.allowed.permit;
        if lookup.allowed.action != Action::Scan
            || !matches!(lookup.allowed.target, UseTarget::LookupOnly)
            || permit.phase() != PortPhase::Read
        {
            return Err(denied());
        }
        self.check_current(permit, Action::Scan)?;
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        match lookup.constraint {
            ObjectConstraint::Exact(id) => {
                fields.require_join_relation(id, role, left_join, grant)?
            }
            ObjectConstraint::AnyInCurrentMain => {
                fields.require_any_join_relation(role, left_join, grant)?
            }
        }
        self.check_current(permit, Action::Scan)
    }

    /// No descriptor or native access before explicit K1 namespace rights.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_k1_reference(
        &self,
        permit: &OperationPermit<'_, 'owner>,
        expected: [u8; 16],
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        self.check_current(permit, Action::Get)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        self.policy()
            .q0_fields()
            .ok_or_else(denied)?
            .require_k1_namespace(expected, grant)?;
        self.check_current(permit, Action::Get)
    }
    /// Additional policy-only gate; a name lookup grant does not permit Get.
    #[cfg(feature = "q0-read-extension")]
    pub fn precheck_k1_lookup(
        &self,
        lookup: &AuthorizedLookup<'_, '_, 'owner>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<()> {
        let permit = lookup.allowed.permit;
        if lookup.allowed.action != Action::Get
            || !matches!(lookup.allowed.target, UseTarget::LookupOnly)
            || permit.phase() != PortPhase::Read
        {
            return Err(denied());
        }
        self.check_current(permit, Action::Get)?;
        let rights = self.policy().q0_fields().ok_or_else(denied)?;
        match lookup.constraint {
            ObjectConstraint::Exact(id) => rights.require_k1_namespace(id, grant)?,
            ObjectConstraint::AnyInCurrentMain => rights.require_any_k1_namespace(grant)?,
        }
        self.check_current(permit, Action::Get)
    }

    /// Binds only the trusted descriptor's exact opaque namespace and
    /// pinned cut to the originally registered K1 point attempt. Model
    /// owns key/value type/codec and native key resolution; Core owns final
    /// completion. A namespace authorization is not a reusable Get result.
    #[cfg(feature = "q0-read-extension")]
    #[allow(clippy::too_many_arguments)]
    pub fn authorize_k1_point<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        attempt: &Q0AttemptPermit<'permit, 'owner>,
        observed_owner: &InstanceIdentity<'_, 'owner>,
        name: &'operation str,
        id: [u8; 16],
        stamp: SnapshotStamp,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedK1Point<'operation, 'permit, 'owner>> {
        if !attempt.matches_operation(permit)
            || !attempt.is_k1_point_reference()
            || attempt.stamp() != stamp
            || attempt.local() != permit.local()
            || !attempt.lineage().matches_grant(grant)
            || !permit.identity().same_instance(observed_owner)
            || stamp.database_id() != observed_owner.database_id()
            || stamp.scope_revision() != permit.local().scope_revision()
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        self.precheck_k1_reference(permit, id, grant)?;
        let use_ =
            self.authorize_owner_object(permit, Action::Get, observed_owner, name, id, grant)?;
        use_.validate_current()?;
        attempt.validate_current(permit)?;
        Ok(AuthorizedK1Point {
            use_,
            stamp,
            namespace: id,
            attempt: attempt.identity_witness(),
        })
    }
    /// Complete independent Security field-use check. Trusted coordinator
    /// supplies the already-qualified owner relation and immutable pinned cut;
    /// the structural layout and raw IDs alone never create a grant. Existing
    /// LocalPolicy without explicit Q0 permission always refuses this call.
    pub fn authorize_q0_fields<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        view: Q0OwnerView<'operation, '_, 'owner, '_, '_>,
        request: Q0FieldRequest<'operation>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedQ0Fields<'operation, 'permit, 'owner>> {
        let Q0OwnerView {
            owner: observed_owner,
            name: observed_name,
            stamp,
            layout,
        } = view;
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        let relation = layout.identity().parent();
        let use_ = self.authorize_owner_object(
            permit,
            Action::Scan,
            observed_owner,
            observed_name,
            relation,
            grant,
        )?;
        let types = self.q0_types().ok_or_else(denied)?;
        check_q0_layout(permit, observed_owner, stamp, layout, types)?;
        let primary = layout.primary().field_id();
        // Authorize every requested field-use against inert host policy
        // before searching owner descriptor fields. Ungranted hidden fields
        // do not reveal existence or shape.
        fields.require(
            relation,
            primary,
            request.predicate,
            request.projection,
            grant,
        )?;
        check_q0_fields(layout, request, grant)?;
        use_.validate_current()?;
        Ok(AuthorizedQ0Fields {
            use_,
            stamp,
            relation,
            primary,
            request,
            fields: layout.fields(),
            types,
        })
    }

    /// Authorize complete field uses against an exact registered Q0 attempt.
    /// Registration comes from Core's static owner bridge; this function never
    /// obtains or mints a provider pin, begins a scan, or transfers output.
    #[cfg(feature = "q0-read-extension")]
    pub fn authorize_q0_attempt_fields<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        attempt: &Q0AttemptPermit<'permit, 'owner>,
        view: Q0OwnerView<'operation, '_, 'owner, '_, '_>,
        request: Q0FieldRequest<'operation>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedQ0AttemptFields<'operation, 'permit, 'owner>> {
        if attempt.is_q0_join_reference()
            || attempt.is_k1_point_reference()
            || !attempt.matches_operation(permit)
            || attempt.stamp() != view.stamp
            || attempt.local() != permit.local()
            || !attempt.lineage().matches_grant(grant)
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        let fields = self.authorize_q0_fields(permit, view, request, grant)?;
        attempt.validate_current(permit)?;
        Ok(AuthorizedQ0AttemptFields {
            fields,
            attempt: attempt.identity_witness(),
        })
    }

    /// Authorize the whole distinct aggregate operation before any physical
    /// member borrow. A projection grant, raw layout, matching ID or old
    /// ordinary attempt proof cannot produce this scoped token.
    #[cfg(feature = "q0-read-extension")]
    pub fn authorize_q0_aggregate_attempt_fields<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        attempt: &Q0AttemptPermit<'permit, 'owner>,
        view: Q0OwnerView<'operation, '_, 'owner, '_, '_>,
        request: Q0AggregateFieldRequest<'operation>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedQ0AggregateAttemptFields<'operation, 'permit, 'owner>> {
        if attempt.is_q0_join_reference()
            || attempt.is_k1_point_reference()
            || !attempt.matches_operation(permit)
            || attempt.stamp() != view.stamp
            || attempt.local() != permit.local()
            || !attempt.lineage().matches_grant(grant)
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        let Q0OwnerView {
            owner: observed_owner,
            name: observed_name,
            stamp,
            layout,
        } = view;
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        let relation = layout.identity().parent();
        let use_ = self.authorize_owner_object(
            permit,
            Action::Scan,
            observed_owner,
            observed_name,
            relation,
            grant,
        )?;
        let types = self.q0_types().ok_or_else(denied)?;
        check_q0_layout(permit, observed_owner, stamp, layout, types)?;
        let primary = layout.primary().field_id();
        fields.require_aggregate(relation, primary, request.operands, grant)?;
        check_q0_aggregate_fields(layout, request, grant)?;
        use_.validate_current()?;
        attempt.validate_current(permit)?;
        Ok(AuthorizedQ0AggregateAttemptFields {
            use_,
            stamp,
            relation,
            primary,
            request,
            fields: layout.fields(),
            types,
            attempt: attempt.identity_witness(),
        })
    }

    /// Authorize the whole distinct GROUP0 operation before any physical
    /// member borrow. A projection grant, raw layout, matching ID or old
    /// ordinary attempt proof cannot produce this scoped token.
    #[cfg(feature = "q0-read-extension")]
    pub fn authorize_q0_grouped_attempt_fields<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        attempt: &Q0AttemptPermit<'permit, 'owner>,
        view: Q0OwnerView<'operation, '_, 'owner, '_, '_>,
        request: Q0GroupedFieldRequest<'operation>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedQ0GroupedAttemptFields<'operation, 'permit, 'owner>> {
        if attempt.is_q0_join_reference()
            || attempt.is_k1_point_reference()
            || !attempt.matches_operation(permit)
            || attempt.stamp() != view.stamp
            || attempt.local() != permit.local()
            || !attempt.lineage().matches_grant(grant)
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        let Q0OwnerView {
            owner: observed_owner,
            name: observed_name,
            stamp,
            layout,
        } = view;
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        let relation = layout.identity().parent();
        let use_ = self.authorize_owner_object(
            permit,
            Action::Scan,
            observed_owner,
            observed_name,
            relation,
            grant,
        )?;
        let types = self.q0_types().ok_or_else(denied)?;
        check_q0_layout(permit, observed_owner, stamp, layout, types)?;
        let primary = layout.primary().field_id();
        fields.require_grouped(
            relation,
            primary,
            request.group_key,
            request.operands,
            grant,
        )?;
        check_q0_grouped_fields(layout, request, grant)?;
        use_.validate_current()?;
        attempt.validate_current(permit)?;
        Ok(AuthorizedQ0GroupedAttemptFields {
            use_,
            stamp,
            relation,
            primary,
            request,
            fields: layout.fields(),
            types,
            attempt: attempt.identity_witness(),
        })
    }

    /// Authorize the whole distinct Q0-ORDER1 operation before any physical
    /// member borrow. A projection grant, raw layout, matching ID or old
    /// ordinary attempt proof cannot produce this scoped token.
    #[cfg(feature = "q0-read-extension")]
    pub fn authorize_q0_order_attempt_fields<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        attempt: &Q0AttemptPermit<'permit, 'owner>,
        view: Q0OwnerView<'operation, '_, 'owner, '_, '_>,
        request: Q0OrderFieldRequest<'operation>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedQ0OrderAttemptFields<'operation, 'permit, 'owner>> {
        if attempt.is_q0_join_reference()
            || attempt.is_k1_point_reference()
            || !attempt.matches_operation(permit)
            || attempt.stamp() != view.stamp
            || attempt.local() != permit.local()
            || !attempt.lineage().matches_grant(grant)
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        let Q0OwnerView {
            owner: observed_owner,
            name: observed_name,
            stamp,
            layout,
        } = view;
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        let relation = layout.identity().parent();
        let use_ = self.authorize_owner_object(
            permit,
            Action::Scan,
            observed_owner,
            observed_name,
            relation,
            grant,
        )?;
        let types = self.q0_types().ok_or_else(denied)?;
        check_q0_layout(permit, observed_owner, stamp, layout, types)?;
        let primary = layout.primary().field_id();
        fields.require_order(
            relation,
            primary,
            request.predicate,
            request.projection,
            request.ranking_key,
            grant,
        )?;
        check_q0_order_fields(layout, request, grant)?;
        use_.validate_current()?;
        attempt.validate_current(permit)?;
        Ok(AuthorizedQ0OrderAttemptFields {
            use_,
            stamp,
            relation,
            primary,
            request,
            fields: layout.fields(),
            types,
            attempt: attempt.identity_witness(),
        })
    }

    /// Authorize the whole distinct SQL-J1 role operation before any physical
    /// member borrow. A projection grant, raw layout, matching ID or old
    /// ordinary attempt proof cannot produce this scoped token.
    #[cfg(feature = "q0-read-extension")]
    pub fn authorize_q0_join_attempt_fields<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        attempt: &Q0AttemptPermit<'permit, 'owner>,
        view: Q0OwnerView<'operation, '_, 'owner, '_, '_>,
        request: Q0JoinFieldRequest<'operation>,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedQ0JoinAttemptFields<'operation, 'permit, 'owner>> {
        if !attempt.is_q0_join_reference()
            || !attempt.matches_operation(permit)
            || attempt.stamp() != view.stamp
            || attempt.local() != permit.local()
            || !attempt.lineage().matches_grant(grant)
        {
            return Err(denied());
        }
        attempt.validate_current(permit)?;
        let Q0OwnerView {
            owner: observed_owner,
            name: observed_name,
            stamp,
            layout,
        } = view;
        self.check_current(permit, Action::Scan)?;
        if permit.phase() != PortPhase::Read {
            return Err(denied());
        }
        let fields = self.policy().q0_fields().ok_or_else(denied)?;
        let relation = layout.identity().parent();
        let use_ = self.authorize_owner_object(
            permit,
            Action::Scan,
            observed_owner,
            observed_name,
            relation,
            grant,
        )?;
        let types = self.q0_types().ok_or_else(denied)?;
        check_q0_layout(permit, observed_owner, stamp, layout, types)?;
        let primary = layout.primary().field_id();
        fields.require_join(relation, primary, request, grant)?;
        // Empty per-side projection is valid. Duplicates and type/equality
        // diagnostics belong to the whole two-role binder after both proofs.
        check_q0_single_field(layout, request.equality, grant)?;
        for field in [request.residual, request.predicate, request.projection]
            .into_iter()
            .flatten()
        {
            check_q0_single_field(layout, *field, grant)?;
        }
        use_.validate_current()?;
        attempt.validate_current(permit)?;
        Ok(AuthorizedQ0JoinAttemptFields {
            use_,
            stamp,
            relation,
            primary,
            request,
            fields: layout.fields(),
            types,
            attempt: attempt.identity_witness(),
        })
    }

    /// Explicitly authorize opaque maintenance-copy on this admitted Commit
    /// invocation. AllMain is independently checked; exact-subset policies
    /// remain unavailable for whole-root copying until separately qualified.
    pub fn authorize_maintenance_copy<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
    ) -> Result<AuthorizedMaintenance<'operation, 'permit, 'owner>> {
        self.check_current(permit, Action::CommitWrite)?;
        if !matches!(
            self.policy().permissions().objects(),
            crate::ObjectScope::AllMain
        ) {
            return Err(denied());
        }
        Ok(AuthorizedMaintenance { permit })
    }

    /// Namespace-only actions (including create-in-main, not an object that
    /// doesn't yet exist) require their own explicit permission.
    pub fn authorize_namespace<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        action: Action,
    ) -> Result<AuthorizedUse<'operation, 'permit, 'owner>> {
        if !action.namespace_action() {
            return Err(denied());
        }
        self.check_current(permit, action)?;
        Ok(AuthorizedUse {
            permit,
            action,
            target: UseTarget::Namespace,
        })
    }

    /// Gate the exact name/action before a catalog lookup. An outside-scope
    /// exact name and unknown foreign name both refuse with the same Denied.
    pub fn authorize_name_lookup<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        action: Action,
        name: &'operation str,
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedLookup<'operation, 'permit, 'owner>> {
        if !action.is_object_action() {
            return Err(denied());
        }
        self.check_current(permit, action)?;
        let constraint = self.policy().permissions().name_constraint(name, grant)?;
        self.check_current(permit, action)?;
        Ok(AuthorizedLookup {
            allowed: AuthorizedUse {
                permit,
                action,
                target: UseTarget::LookupOnly,
            },
            name,
            constraint,
        })
    }

    /// Entry for an opaque object handle after the existing catalog/model
    /// owner has verified that handle's incarnation, kind and object identity.
    /// No constructor from raw user ID, handle validation, or lookup here.
    /// Compare the independently verified immutable observation against this
    /// exact current policy and Core permit before provider data access.
    pub fn authorize_owner_object<'operation, 'permit>(
        &'operation self,
        permit: &'operation OperationPermit<'permit, 'owner>,
        action: Action,
        observed_owner: &InstanceIdentity<'_, 'owner>,
        observed_name: &'operation str,
        observed_id: [u8; 16],
        grant: &mut RequestGrant<'owner>,
    ) -> Result<AuthorizedUse<'operation, 'permit, 'owner>> {
        if !action.is_object_action() {
            return Err(denied());
        }
        self.check_current(permit, action)?;
        if !permit.identity().same_instance(observed_owner) {
            return Err(denied());
        }
        let constraint = self
            .policy()
            .permissions()
            .name_constraint(observed_name, grant)?;
        if !constraint.accepts(observed_id) {
            return Err(denied());
        }
        self.check_current(permit, action)?;
        Ok(AuthorizedUse {
            permit,
            action,
            target: UseTarget::Object {
                name: observed_name,
                id: observed_id,
            },
        })
    }
}

/// A current exact durable permission borrows both the original owner policy
/// and the unforgeable original operation. It cannot survive revoke/replay.
/// No catalog lookup or receipt disclosure is performed here.
#[cfg(feature = "d1c-id1")]
pub struct DurableAuthorization<'x, 'p, 'h, 'a, 's> {
    principal: &'x crate::DurablePrincipal<'h, 'a, 's>,
    attempt: &'x samueldb_core::context::DurableAttempt<'p, 'a>,
    action: crate::DurableAction,
    object: Option<(&'x str, crate::permission::ObjectConstraint)>,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a, 's> crate::DurablePrincipal<'h, 'a, 's> {
    pub fn authorize<'x, 'p>(
        &'x self,
        attempt: &'x samueldb_core::context::DurableAttempt<'p, 'a>,
        action: crate::DurableAction,
        grant: &mut RequestGrant<'a>,
    ) -> Result<DurableAuthorization<'x, 'p, 'h, 'a, 's>> {
        if action.object_action() {
            return Err(denied());
        }
        self.check_current(attempt, action, grant)?;
        grant.consume_work(1)?;
        Ok(DurableAuthorization {
            principal: self,
            attempt,
            action,
            object: None,
        })
    }
    pub fn authorize_lookup<'x, 'p>(
        &'x self,
        attempt: &'x samueldb_core::context::DurableAttempt<'p, 'a>,
        action: crate::DurableAction,
        name: &'x str,
        grant: &mut RequestGrant<'a>,
    ) -> Result<DurableAuthorization<'x, 'p, 'h, 'a, 's>> {
        if !action.object_action() {
            return Err(denied());
        }
        self.check_current(attempt, action, grant)?;
        let extent = u64::try_from(name.len()).map_err(|_| denied())?;
        grant.check_input_bytes(extent)?;
        grant.consume_work(extent)?;
        if name.is_empty() || name.as_bytes().contains(&0) {
            return Err(denied());
        }
        let constraint = self.object_constraint(name, grant)?;
        self.check_current(attempt, action, grant)?;
        Ok(DurableAuthorization {
            principal: self,
            attempt,
            action,
            object: Some((name, constraint)),
        })
    }
}
#[cfg(feature = "d1c-id1")]
impl<'a> DurableAuthorization<'_, '_, '_, 'a, '_> {
    pub fn revalidate(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        if !core::ptr::eq(self.attempt, attempt) {
            return Err(denied());
        }
        self.principal.check_current(attempt, self.action, grant)
    }
    /// Exact catalog owner supplies observed ID/name only after scoped name
    /// precheck. Matching raw labels alone do not qualify a different object.
    pub fn check_object(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        name: &str,
        id: [u8; 16],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.revalidate(attempt, grant)?;
        let (requested, constraint) = self.object.ok_or_else(denied)?;
        grant
            .consume_work(u64::try_from(requested.len().min(name.len())).map_err(|_| denied())?)?;
        if requested != name || u128::from_be_bytes(id) < 2 || !constraint.accepts(id) {
            return Err(denied());
        }
        self.revalidate(attempt, grant)
    }
}

// Independent policy-conformance fixture, deliberately not compiled into the
// ordinary library or exposed as an actual historical authorization API.
#[cfg(all(test, feature = "historical-point-policy-fixture"))]
mod historical_policy_fixture {
    use super::*;
    use samueldb_resource::{AttemptLineage, Dimension, Estimate, Quantities, ResourceLedger};
    use std::sync::atomic::{AtomicBool, Ordering};

    type Id = [u8; 16];
    struct Source {
        store: Id,
        tenant: Id,
        principal: Id,
        incarnation: u64,
        epoch: u64,
        base: u64,
        end: u64,
        base_digest: [u8; 32],
        extent_digest: [u8; 32],
        invalidated: AtomicBool,
    }
    impl Source {
        fn valid(&self) -> bool {
            [self.store, self.tenant, self.principal]
                .iter()
                .all(|v| *v != [0; 16])
                && self.incarnation != 0
                && self.epoch != 0
                && self.base < self.end
                && self.base_digest != [0; 32]
                && self.extent_digest != [0; 32]
                && !self.invalidated.load(Ordering::Acquire)
        }
    }
    #[derive(Clone, Copy)]
    struct Rights(u8);
    struct Policy<'s> {
        source: &'s Source,
        epoch: u64,
        object: Id,
        first: u64,
        last: u64,
        rights: Rights,
        fields: &'s [Id],
        revoked: AtomicBool,
    }
    struct Request<'s> {
        cut: u64,
        object: Id,
        canonical_key: &'s [u8],
        projection: &'s [Id],
    }
    // Resource lineage authenticates an actual original admission only; this
    // private fixture is not an independently registered Core attempt.
    struct Attempt<'s, 'a> {
        source: &'s Source,
        policy: &'s Policy<'s>,
        request: &'s Request<'s>,
        lineage: AttemptLineage<'a>,
        cancelled: AtomicBool,
    }
    struct Permit<'s, 'a> {
        attempt: &'s Attempt<'s, 'a>,
    }
    impl<'s, 'a> Attempt<'s, 'a> {
        fn current(&self, policy: &Policy<'_>, g: &RequestGrant<'a>) -> Result<()> {
            if !core::ptr::eq(self.policy, policy)
                || !core::ptr::eq(policy.source, self.source)
                || policy.epoch != self.source.epoch
                || !self.source.valid()
                || policy.revoked.load(Ordering::Acquire)
                || self.cancelled.load(Ordering::Acquire)
                || !self.lineage.matches_grant(g)
            {
                return Err(denied());
            }
            Ok(())
        }
        fn authorize(
            &'s self,
            policy: &Policy<'_>,
            g: &mut RequestGrant<'a>,
        ) -> Result<Permit<'s, 'a>> {
            self.current(policy, g)?;
            let r = self.request;
            if !(self.source.base < r.cut && r.cut <= self.source.end) {
                return Err(denied());
            }
            check_fixture_point_policy(
                HistoricalFixturePolicy {
                    object: policy.object,
                    first: policy.first,
                    last: policy.last,
                    rights: {
                        let mut rights = HistoricalFixtureRights::empty();
                        for (bit, right) in [
                            (1, HistoricalFixtureRight::Source),
                            (2, HistoricalFixtureRight::KeyUse),
                            (4, HistoricalFixtureRight::Presence),
                        ] {
                            if policy.rights.0 & bit != 0 {
                                rights = rights.with(right);
                            }
                        }
                        rights
                    },
                    fields: policy.fields,
                },
                r.cut,
                r.object,
                r.canonical_key,
                r.projection,
                g,
            )?;
            self.current(policy, g)?;
            Ok(Permit { attempt: self })
        }
    }
    impl<'a> Permit<'_, 'a> {
        fn revalidate(&self, attempt: &Attempt<'_, 'a>, g: &RequestGrant<'a>) -> Result<()> {
            if !core::ptr::eq(self.attempt, attempt) {
                return Err(denied());
            }
            attempt.current(attempt.policy, g)
        }
    }
    fn source() -> Source {
        Source {
            store: [1; 16],
            tenant: [2; 16],
            principal: [3; 16],
            incarnation: 7,
            epoch: 13,
            base: 0,
            end: 8,
            base_digest: [4; 32],
            extent_digest: [5; 32],
            invalidated: AtomicBool::new(false),
        }
    }
    const OBJECT: Id = [2; 16];
    const PRIMARY: Id = [7; 16];
    const OTHER: Id = [8; 16];
    fn policy<'s>(s: &'s Source, rights: u8, fields: &'s [Id]) -> Policy<'s> {
        Policy {
            source: s,
            epoch: s.epoch,
            object: OBJECT,
            first: 2,
            last: 5,
            rights: Rights(rights),
            fields,
            revoked: AtomicBool::new(false),
        }
    }
    fn request(fields: &[Id]) -> Request<'_> {
        Request {
            cut: 4,
            object: OBJECT,
            canonical_key: &[1, 2, 3],
            projection: fields,
        }
    }
    fn attempt<'s, 'a>(
        s: &'s Source,
        p: &'s Policy<'s>,
        request: &'s Request<'s>,
        lineage: AttemptLineage<'a>,
    ) -> Attempt<'s, 'a> {
        Attempt {
            source: s,
            policy: p,
            request,
            lineage,
            cancelled: AtomicBool::new(false),
        }
    }
    fn budget(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::WorkUnits, work)
            .with(Dimension::InputBytes, 64)
    }
    fn with_attempt_budget(
        work: u64,
        action: impl for<'a> FnOnce(&mut RequestGrant<'a>, AttemptLineage<'a>),
    ) -> Quantities {
        let q = budget(work);
        let ledger = ResourceLedger::new(q);
        let mut parent = ledger.admit(Estimate::known(q)).unwrap();
        let (mut grant, marker) = parent.split_attempt(q).unwrap();
        action(&mut grant, marker);
        grant.release_checked().unwrap();
        parent.release_checked().unwrap();
        let snap = ledger.snapshot().unwrap();
        assert_eq!(snap.held(), Quantities::ZERO);
        snap.consumed()
    }
    #[test]
    fn independent_permissions_and_projection_do_not_follow_key_access() {
        let s = source();
        for mask in 0..=7 {
            let p = policy(&s, mask, &[OTHER]);
            let r = request(&[OTHER]);
            let hidden = request(&[PRIMARY]);
            with_attempt_budget(100, |g, l| {
                let a = attempt(&s, &p, &r, l);
                assert_eq!(a.authorize(&p, g).is_ok(), mask == 7);
                let a = attempt(&s, &p, &hidden, l);
                assert_eq!(a.authorize(&p, g).err(), Some(denied()));
            });
        }
        let p = policy(&s, 7, &[PRIMARY, OTHER]);
        let r = request(&[OTHER, PRIMARY]);
        with_attempt_budget(100, |g, l| {
            let a = attempt(&s, &p, &r, l);
            a.authorize(&p, g).unwrap().revalidate(&a, g).unwrap();
        });
    }
    #[test]
    fn hidden_absent_nondisclosing_for_every_budget() {
        let s = source();
        let p = policy(&s, 7, &[OTHER]);
        for n in 0..=12 {
            let probe = |object, field| {
                let r = Request {
                    object,
                    ..request(core::slice::from_ref(&field))
                };
                let mut error = None;
                let used = with_attempt_budget(n, |g, l| {
                    let a = attempt(&s, &p, &r, l);
                    error = a.authorize(&p, g).err();
                    assert!(error.is_some());
                });
                (error, used)
            };
            assert_eq!(probe(OBJECT, PRIMARY), probe(OBJECT, [9; 16]));
            assert_eq!(probe([10; 16], OTHER), probe([11; 16], OTHER));
        }
    }
    #[test]
    fn exact_source_policy_attempt_and_grant_identity() {
        let s = source();
        let foreign = source();
        let p = policy(&s, 7, &[OTHER]);
        let same_labels = policy(&s, 7, &[OTHER]);
        let r = request(&[OTHER]);
        let q = budget(100);
        let ledger = ResourceLedger::new(q.checked_add(q).unwrap());
        let mut parent = ledger
            .admit(Estimate::known(q.checked_add(q).unwrap()))
            .unwrap();
        let (mut g, l) = parent.split_attempt(q).unwrap();
        let (mut g2, l2) = parent.split_attempt(q).unwrap();
        let a = attempt(&s, &p, &r, l);
        let foreign_attempt = attempt(&foreign, &p, &r, l);
        let other = attempt(&s, &p, &r, l2);
        let permit = a.authorize(&p, &mut g).unwrap();
        assert_eq!(a.authorize(&same_labels, &mut g).err(), Some(denied()));
        assert_eq!(foreign_attempt.authorize(&p, &mut g).err(), Some(denied()));
        assert_eq!(permit.revalidate(&a, &g2), Err(denied()));
        assert_eq!(permit.revalidate(&other, &g2), Err(denied()));
        assert_eq!(other.authorize(&p, &mut g).err(), Some(denied()));
        assert!(other.authorize(&p, &mut g2).is_ok());
        g.release_checked().unwrap();
        g2.release_checked().unwrap();
        parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn malformed_request_and_forged_equivalent_request_refuse() {
        let s = source();
        let p = policy(&s, 7, &[OTHER, PRIMARY]);
        let r = request(&[OTHER]);
        let same_request = request(&[OTHER]);
        with_attempt_budget(100, |g, l| {
            let a = attempt(&s, &p, &r, l);
            let permit = a.authorize(&p, g).unwrap();
            let other = attempt(&s, &p, &same_request, l);
            assert_eq!(permit.revalidate(&other, g), Err(denied()));
            for fields in [&[][..], &[OTHER, OTHER], &[[0; 16]]] {
                let bad = request(fields);
                assert_eq!(
                    attempt(&s, &p, &bad, l).authorize(&p, g).err(),
                    Some(denied())
                );
            }
            let bad = Request {
                canonical_key: &[],
                ..request(&[OTHER])
            };
            assert_eq!(
                attempt(&s, &p, &bad, l).authorize(&p, g).err(),
                Some(denied())
            );
        });
    }
    #[test]
    fn revocation_cancellation_invalidated_source_and_bad_cut_refuse() {
        let s = source();
        let p = policy(&s, 7, &[OTHER]);
        let r = request(&[OTHER]);
        with_attempt_budget(100, |g, l| {
            let a = attempt(&s, &p, &r, l);
            let permit = a.authorize(&p, g).unwrap();
            p.revoked.store(true, Ordering::Release);
            assert_eq!(permit.revalidate(&a, g), Err(denied()));
        });
        let p = policy(&s, 7, &[OTHER]);
        with_attempt_budget(100, |g, l| {
            let a = attempt(&s, &p, &r, l);
            let permit = a.authorize(&p, g).unwrap();
            a.cancelled.store(true, Ordering::Release);
            assert_eq!(permit.revalidate(&a, g), Err(denied()));
        });
        for cut in [0, 1, 6, 9] {
            let q = Request {
                cut,
                ..request(&[OTHER])
            };
            with_attempt_budget(100, |g, l| {
                assert_eq!(
                    attempt(&s, &p, &q, l).authorize(&p, g).err(),
                    Some(denied())
                )
            });
        }
        let stale = Policy {
            epoch: s.epoch - 1,
            ..policy(&s, 7, &[OTHER])
        };
        with_attempt_budget(100, |g, l| {
            assert_eq!(
                attempt(&s, &stale, &r, l).authorize(&stale, g).err(),
                Some(denied())
            );
            let a = attempt(&s, &p, &r, l);
            let permit = a.authorize(&p, g).unwrap();
            s.invalidated.store(true, Ordering::Release);
            assert_eq!(permit.revalidate(&a, g), Err(denied()));
        });
    }
}

// Legacy fixture names intentionally alias the single inert historical point
// rights vocabulary. They do not admit ordinary runtime history authority.
#[cfg(feature = "historical-point-policy-fixture")]
pub use crate::permission::{
    HistoricalPointRight as HistoricalFixtureRight,
    HistoricalPointRights as HistoricalFixtureRights,
};
#[cfg(feature = "historical-point-policy-fixture")]
#[derive(Clone, Copy)]
pub struct HistoricalFixturePolicy<'s> {
    pub object: [u8; 16],
    pub first: u64,
    pub last: u64,
    pub rights: HistoricalFixtureRights,
    pub fields: &'s [[u8; 16]],
}

/// Single inert declarative field-policy evaluator used by both the local
/// fixture oracle and actual counted fixture precheck. No provider lookup.
#[cfg(feature = "historical-point-policy-fixture")]
fn check_fixture_point_policy(
    policy: HistoricalFixturePolicy<'_>,
    commit: u64,
    object: [u8; 16],
    key: &[u8],
    projection: &[[u8; 16]],
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    if !policy.rights.complete()
        || commit < policy.first
        || commit > policy.last
        || u128::from_be_bytes(object) < 2
        || key.is_empty()
        || projection.is_empty()
    {
        return Err(denied());
    }
    let input = units(projection.len())?
        .checked_mul(16)
        .and_then(|n| n.checked_add(units(key.len()).ok()?))
        .ok_or_else(denied)?;
    g.check_input_bytes(input)?;
    g.consume_work(units(key.len())?)?;
    let mut allowed = policy.object == object;
    // Policy and request lists are checked at complete finite extent;
    // failed matching does not change work based on hidden/absent data.
    for (i, f) in policy.fields.iter().enumerate() {
        let mut duplicate = false;
        for prior in &policy.fields[..i] {
            g.consume_work(1)?;
            duplicate |= prior == f;
        }
        allowed &= !duplicate && *f != [0; 16];
    }
    for (i, f) in projection.iter().enumerate() {
        let mut matched = false;
        for granted in policy.fields {
            g.consume_work(1)?;
            matched |= granted == f;
        }
        let mut duplicate = false;
        for prior in &projection[..i] {
            g.consume_work(1)?;
            duplicate |= prior == f;
        }
        allowed &= matched && !duplicate && *f != [0; 16];
    }
    if !allowed {
        return Err(denied());
    }
    Ok(())
}

/// Independent expected exact B1 checkpoint scope for the separately
/// selected diagnostic policy owner. Labels are not physical proof.
#[cfg(feature = "historical-point-policy-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoricalB1FixtureSourcePolicy {
    pub store: [u8; 16],
    pub footer: [u8; 32],
    pub commit: u64,
    pub catalog_epoch: u64,
}

#[cfg(feature = "historical-point-policy-fixture")]
impl HistoricalB1FixtureSourcePolicy {
    fn matches(self, point: &samueldb_core::HistoryFixturePoint<'_>) -> bool {
        self.store != [0; 16]
            && self.footer != [0; 32]
            && self.commit > 0
            && self.catalog_epoch > 0
            && self.catalog_epoch <= self.commit
            && self.store == point.store
            && self.footer == point.source_digest
            && self.commit == point.commit
            && self.catalog_epoch == point.catalog_epoch
            && point.extent_digest == [0; 32]
            && point.base_frontier == point.commit
    }
}

/// Diagnostic historical policy authority only. It consumes the exact original
/// Core fixture policy slot; it never qualifies an actual history provider,
/// live policy, current Core Ready history operation or ordinary result.
/// A live DurablePrincipal supplies only its original identity binding.
/// ```compile_fail
/// use samueldb_security::HistoricalPointFixtureAuthority;
/// let _ = HistoricalPointFixtureAuthority { principal: unreachable!(), slot: unreachable!(), policy: unreachable!() };
/// ```
#[cfg(feature = "historical-point-policy-fixture")]
#[must_use]
pub struct HistoricalPointFixtureAuthority<'o, 'r, 'p, 'h, 'a, 's> {
    principal: &'o crate::DurablePrincipal<'h, 'a, 's>,
    slot: samueldb_core::HistoryFixturePolicySlot<'r, 'p, 'a>,
    policy: HistoricalFixturePolicy<'o>,
    b1_scope: Option<HistoricalB1FixtureSourcePolicy>,
    issued: std::sync::OnceLock<samueldb_resource::AttemptLineage<'a>>,
    projection: std::sync::OnceLock<samueldb_resource::BufferCustody<'a>>,
    projection_final_checked: core::sync::atomic::AtomicBool,
}
#[cfg(feature = "historical-point-policy-fixture")]
impl<'o, 'r, 'p, 'h, 'a, 's> HistoricalPointFixtureAuthority<'o, 'r, 'p, 'h, 'a, 's> {
    pub fn bind(
        principal: &'o crate::DurablePrincipal<'h, 'a, 's>,
        slot: samueldb_core::HistoryFixturePolicySlot<'r, 'p, 'a>,
        policy: HistoricalFixturePolicy<'o>,
    ) -> Result<Self> {
        Self::bind_selected(principal, slot, policy, None)
    }

    /// Detached B1 checkpoint requires distinct explicit selected policy
    /// configuration and independent exact expected source coordinates.
    /// Ordinary H1 authority cannot be reused across this boundary.
    pub fn bind_b1(
        principal: &'o crate::DurablePrincipal<'h, 'a, 's>,
        slot: samueldb_core::HistoryFixturePolicySlot<'r, 'p, 'a>,
        source: HistoricalB1FixtureSourcePolicy,
        policy: HistoricalFixturePolicy<'o>,
    ) -> Result<Self> {
        Self::bind_selected(principal, slot, policy, Some(source))
    }

    fn bind_selected(
        principal: &'o crate::DurablePrincipal<'h, 'a, 's>,
        slot: samueldb_core::HistoryFixturePolicySlot<'r, 'p, 'a>,
        policy: HistoricalFixturePolicy<'o>,
        b1_scope: Option<HistoricalB1FixtureSourcePolicy>,
    ) -> Result<Self> {
        use samueldb_core::HistoryFixturePointKind;
        let scope_matches = match (slot.point_kind(), b1_scope) {
            (HistoryFixturePointKind::B1, Some(expected)) => expected.matches(slot.point()),
            (HistoryFixturePointKind::H1, None) => {
                slot.point().extent_digest != [0; 32]
                    && slot.point().base_frontier < slot.point().commit
            }
            _ => false,
        };
        if !scope_matches {
            return Err(denied());
        }
        principal.check_historical_fixture_identity(slot.identity(), slot.scope())?;
        slot.validate_current()?;
        principal.historical_fixture_owner_current()?;
        if u128::from_be_bytes(policy.object) < 2 || policy.first == 0 || policy.first > policy.last
        {
            return Err(denied());
        }
        Ok(Self {
            principal,
            slot,
            policy,
            b1_scope,
            issued: std::sync::OnceLock::new(),
            projection: std::sync::OnceLock::new(),
            projection_final_checked: core::sync::atomic::AtomicBool::new(false),
        })
    }

    fn current(
        &self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'_, '_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if !attempt.matches_policy_slot(&self.slot) {
            return Err(denied());
        }
        // Do not let a wrong grant/attempt revoke a legitimate slot. Only
        // after the exact original lineage and immutable principal identity
        // have qualified can we mirror its observed old-owner revocation.
        attempt.validate_current(g)?;
        self.check_original_slot(g.held().get(samueldb_resource::Dimension::WorkUnits) != 0)?;
        attempt.validate_current(g)
    }

    fn check_original_slot(&self, may_mirror: bool) -> Result<()> {
        self.slot.validate_current()?;
        self.principal
            .check_historical_fixture_identity(self.slot.identity(), self.slot.scope())?;
        if let Err(error) = self.principal.historical_fixture_owner_current() {
            if may_mirror {
                self.slot.revoke()?;
            }
            return Err(error);
        }
        self.slot.validate_current()
    }

    /// Optional final local fixture observation after a successful issuance,
    /// including after the Core attempt object has moved into diagnostic
    /// preparation. Uses the original stored opaque lineage and moved slot;
    /// no caller-provided success, source fact or permission is accepted.
    /// An observed revocation invalidates that same slot before refusal.
    /// This is not an atomic shared ordinary-policy release gate.
    pub fn recheck_current_owner(
        &self,
        prepared: &samueldb_core::HistoryFixturePrepared<'_, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.issued.get().is_some_and(|lineage| {
            if self.projection.get().is_some() {
                lineage.matches_root_grant(g)
            } else {
                lineage.matches_grant(g)
            }
        }) {
            return Err(denied());
        }
        // A moved, foreign prepared candidate cannot cause invalidation
        // of the original slot even when paired with its genuine grant.
        self.slot.recheck_prepared(prepared, g)?;
        // Charge a current ledger check before allowing an observation to
        // mutate the slot. Unfunded or fenced grants cannot mirror revocation.
        g.consume_work(1)?;
        self.check_original_slot(true)?;
        self.slot.recheck_prepared(prepared, g)?;
        if self.projection.get().is_some() {
            self.projection_final_checked
                .store(true, core::sync::atomic::Ordering::Release);
        }
        Ok(())
    }

    /// Bind one privately produced selected projection backing to the
    /// already-issued original point and exact attempt-root grant. The
    /// semantic owner validates field IDs, values, and presence/tombstone
    /// shape; this owner observes only the length and opaque charge identity.
    /// An empty vector is a possible private absence shape, never a proof
    /// that the point is absent. No storage type or content is interpreted.
    pub fn bind_projection_buffer<T>(
        &self,
        buffer: &samueldb_resource::ChargedBuffer<'a, Vec<T>>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let lineage = self.issued.get().ok_or_else(denied)?;
        let len = buffer.as_slice().len();
        if !lineage.matches_root_grant(g)
            || !lineage.matches_buffer(buffer)
            || (len != 0 && len != self.slot.point().projection.len())
            || self.projection.get().is_some()
        {
            return Err(denied());
        }
        self.slot.validate_current()?;
        g.consume_work(1)?;
        self.check_original_slot(true)?;
        self.projection
            .set(buffer.custody())
            .map_err(|_| denied())?;
        self.slot.validate_current()
    }

    /// Exact selected fixture policy slot, after original projection binding
    /// and an actual complete prepared-current-owner check. No result or
    /// ordinary history authority follows from this inert gate provenance.
    pub fn projection_slot(&self) -> Result<&samueldb_core::HistoryFixturePolicySlot<'r, 'p, 'a>> {
        if self.projection.get().is_none()
            || !self
                .projection_final_checked
                .load(core::sync::atomic::Ordering::Acquire)
        {
            return Err(denied());
        }
        // The original provenance remains usable for known terminal refusal
        // if revocation won after final current check. Core alone determines
        // the terminal disposition; this accessor does not re-authorize it.
        Ok(&self.slot)
    }

    /// Consume the true selected point terminal and verify the exact
    /// previously bound answer backing. Security returns no values. The
    /// trusted static host must separately prove actual postterminal source
    /// release and registration settlement before observing its own result.
    pub fn accept_projection_terminal<T>(
        &self,
        terminal: samueldb_core::HistoryFixturePointTerminal<'_, 'r, 'p, 'a>,
        buffer: &samueldb_resource::ChargedBuffer<'a, Vec<T>>,
    ) -> Result<()> {
        let lineage = self.issued.get().ok_or_else(denied)?;
        let len = buffer.as_slice().len();
        if !self
            .projection_final_checked
            .load(core::sync::atomic::Ordering::Acquire)
            || !terminal.matches(&self.slot)
            || !lineage.matches_buffer(buffer)
            || !self
                .projection
                .get()
                .is_some_and(|custody| custody.matches(buffer))
            || (len != 0 && len != self.slot.point().projection.len())
        {
            return Err(denied());
        }
        Ok(())
    }

    /// Independent complete history-source, key-use, presence and ordered
    /// field projection precheck on the original immutable Core fixture point.
    /// This makes no provider call and cannot mint a Core release witness.
    pub fn authorize<'u>(
        &'u self,
        attempt: &'u samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<HistoricalPointFixturePermit<'u, 'o, 'r, 'p, 'h, 'a, 's>> {
        self.current(attempt, g)?;
        if self.issued.get().is_some() {
            return Err(denied());
        }
        let p = attempt.point();
        use samueldb_core::HistoryFixturePointKind;
        let scope_matches = match (attempt.point_kind(), self.b1_scope) {
            (HistoryFixturePointKind::B1, Some(expected)) => expected.matches(p),
            (HistoryFixturePointKind::H1, None) => {
                p.extent_digest != [0; 32] && p.base_frontier < p.commit
            }
            _ => false,
        };
        if !scope_matches {
            return Err(denied());
        }
        check_fixture_point_policy(self.policy, p.commit, p.object, p.key, p.projection, g)?;
        self.current(attempt, g)?;
        // Exactly one positive permit may be issued for the consumed policy
        // slot. A failed precheck does not consume it. A losing racing
        // issuance never returns another permit for the original lease.
        self.issued.set(attempt.lineage()).map_err(|_| denied())?;
        // If a gate/current-owner refusal wins during issuance, conservatively
        // burn this slot's issuance rather than permit a substitute.
        self.current(attempt, g)?;
        Ok(HistoricalPointFixturePermit {
            authority: self,
            attempt,
        })
    }

    /// Original history fixture slot only; linearizes under the same Core
    /// gate. Existing DurablePolicy::revoke is not this operation.
    pub fn revoke(&self) -> Result<()> {
        self.slot.revoke()
    }
}

/// Noncloneable diagnostic permission proof for the same counted fixture
/// attempt; it never licenses live source access or an ordinary result.
/// ```compile_fail
/// use samueldb_security::HistoricalPointFixturePermit;
/// fn clone(p: HistoricalPointFixturePermit<'_, '_, '_, '_, '_, '_, '_>) {
///     let _ = p.clone();
/// }
/// ```
#[cfg(feature = "historical-point-policy-fixture")]
#[must_use]
pub struct HistoricalPointFixturePermit<'u, 'o, 'r, 'p, 'h, 'a, 's> {
    authority: &'u HistoricalPointFixtureAuthority<'o, 'r, 'p, 'h, 'a, 's>,
    attempt: &'u samueldb_core::HistoryFixtureAttempt<'r, 'p, 'a>,
}
#[cfg(feature = "historical-point-policy-fixture")]
impl<'a> HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_> {
    pub fn revalidate(
        &self,
        attempt: &samueldb_core::HistoryFixtureAttempt<'_, '_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if !core::ptr::eq(self.attempt, attempt) {
            return Err(denied());
        }
        self.authority.current(attempt, g)
    }

    /// Inert compatibility predicate for a *private* dual-cut fixture. Both
    /// requests independently require current original point permissions;
    /// matching points never confers comparison disclosure or result release.
    /// The caller MUST invoke this before observation of either source, and
    /// independently qualify actual descriptor creation/version/source
    /// completeness through the concrete source owners. There is no paired
    /// transfer gate and no public comparison authorization in this profile.
    pub fn check_comparison_pair(
        &self,
        earlier: &samueldb_core::HistoryFixtureAttempt<'_, '_, 'a>,
        earlier_grant: &mut RequestGrant<'a>,
        later_permission: &HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        later: &samueldb_core::HistoryFixtureAttempt<'_, '_, 'a>,
        later_grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        use samueldb_core::HistoryFixturePointKind;
        if earlier.point_kind() != HistoryFixturePointKind::H1
            || later.point_kind() != HistoryFixturePointKind::H1
        {
            return Err(denied());
        }
        self.revalidate(earlier, earlier_grant)?;
        later_permission.revalidate(later, later_grant)?;
        // Same actual current Security owner, not equal principal labels or
        // even equal immutable root coordinates. Separate counted attempts.
        if !core::ptr::eq(
            self.authority.principal,
            later_permission.authority.principal,
        ) || !earlier.identity().same_instance(later.identity())
            || earlier.scope() != later.scope()
            || earlier.lineage().matches_grant(later_grant)
            || later.lineage().matches_grant(earlier_grant)
        {
            return Err(denied());
        }
        let e = earlier.point();
        let l = later.point();
        // Both original requests are already independently preauthorized.
        // Charge complete comparison extent from each request's own grant.
        for (point, grant) in [(e, &mut *earlier_grant), (l, &mut *later_grant)] {
            let input = units(point.projection.len())?
                .checked_mul(16)
                .and_then(|n| n.checked_add(units(point.key.len()).ok()?))
                .ok_or_else(denied)?;
            grant.check_input_bytes(input)?;
            grant.consume_work(input)?;
        }
        if e.store != l.store
            || e.source_digest != l.source_digest
            || e.extent_digest != l.extent_digest
            || e.base_frontier != l.base_frontier
            || e.commit >= l.commit
            || e.object != l.object
            || e.key != l.key
            || e.projection != l.projection
        {
            return Err(denied());
        }
        self.revalidate(earlier, earlier_grant)?;
        later_permission.revalidate(later, later_grant)
    }
}

/// A derived fixture comparison right is not an ordinary point right.
#[cfg(feature = "historical-point-policy-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoricalComparisonFixtureRight {
    Equality,
}

/// Inert reviewed policy facts; empty is explicitly denied.
#[cfg(feature = "historical-point-policy-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoricalComparisonFixtureRights(u8);
#[cfg(feature = "historical-point-policy-fixture")]
impl HistoricalComparisonFixtureRights {
    pub const fn empty() -> Self {
        Self(0)
    }
    pub const fn with(self, right: HistoricalComparisonFixtureRight) -> Self {
        match right {
            HistoricalComparisonFixtureRight::Equality => Self(self.0 | 1),
        }
    }
}

/// Exact ordered pair scope. These values confer no positive authority on
/// their own; the static selected fixture requires original current permits.
#[cfg(feature = "historical-point-policy-fixture")]
#[derive(Clone, Copy)]
pub struct HistoricalComparisonFixturePolicy<'s> {
    pub object: [u8; 16],
    pub source_digest: [u8; 32],
    pub extent_digest: [u8; 32],
    pub base_frontier: u64,
    pub earlier_commit: u64,
    pub later_commit: u64,
    pub key: &'s [u8],
    pub fields: &'s [[u8; 16]],
    pub rights: HistoricalComparisonFixtureRights,
}

/// Selected static fixture permission for exactly one equality-only answer
/// backing, not for ordinary history access or production data disclosure.
/// The actual trusted host separately owns semantic comparison and both
/// exact postterminal source drains. This owner only checks entitlement,
/// original scope, charged custody and a genuine paired terminal marker.
/// ```compile_fail
/// use samueldb_security::HistoricalComparisonFixturePermission;
/// fn duplicate(p: HistoricalComparisonFixturePermission<'_, '_, '_, '_, '_>) {
///     let _ = p.clone();
/// }
/// ```
#[cfg(feature = "historical-point-policy-fixture")]
#[must_use]
pub struct HistoricalComparisonFixturePermission<'o, 'p, 'h, 'a, 's> {
    principal: &'o crate::DurablePrincipal<'h, 'a, 's>,
    slot: samueldb_core::HistoryFixtureComparisonSlot<'p, 'a>,
    left: samueldb_resource::AttemptLineage<'a>,
    right: samueldb_resource::AttemptLineage<'a>,
    answer: std::sync::OnceLock<samueldb_resource::BufferCustody<'a>>,
    final_checked: core::sync::atomic::AtomicBool,
}
#[cfg(feature = "historical-point-policy-fixture")]
impl<'o, 'p, 'h, 'a, 's> HistoricalComparisonFixturePermission<'o, 'p, 'h, 'a, 's> {
    /// A separately scoped equality right is required before either source
    /// observation. Both original point rights remain independently required.
    /// Failure consumes the original moved comparison slot, not its paired
    /// cleanup obligations. No alternate permission can reuse that slot.
    #[allow(clippy::too_many_arguments)] // two exact original roles and separate policy
    pub fn authorize(
        slot: samueldb_core::HistoryFixtureComparisonSlot<'p, 'a>,
        policy: HistoricalComparisonFixturePolicy<'_>,
        earlier_permission: &HistoricalPointFixturePermit<'_, 'o, '_, '_, 'h, 'a, 's>,
        earlier: &samueldb_core::HistoryFixtureAttempt<'_, '_, 'a>,
        lg: &mut RequestGrant<'a>,
        later_permission: &HistoricalPointFixturePermit<'_, '_, '_, '_, '_, 'a, '_>,
        later: &samueldb_core::HistoryFixtureAttempt<'_, '_, 'a>,
        rg: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let left = earlier.lineage();
        let right = later.lineage();
        if !left.matches_root_grant(lg)
            || !right.matches_root_grant(rg)
            || !slot.matches_attempts(earlier, later)
            || policy.rights
                != HistoricalComparisonFixtureRights::empty()
                    .with(HistoricalComparisonFixtureRight::Equality)
        {
            return Err(denied());
        }
        slot.validate_current()?;
        earlier_permission.check_comparison_pair(earlier, lg, later_permission, later, rg)?;
        let e = earlier.point();
        let l = later.point();
        // The compare-specific policy's complete key and field-list extent
        // is checked and charged independently of the underlying point facts.
        let extent = units(policy.fields.len())?
            .checked_mul(16)
            .and_then(|n| n.checked_add(units(policy.key.len()).ok()?))
            .ok_or_else(denied)?;
        for g in [&mut *lg, &mut *rg] {
            g.check_input_bytes(extent)?;
            g.consume_work(extent)?;
        }
        if policy.object != e.object
            || policy.source_digest != e.source_digest
            || policy.extent_digest != e.extent_digest
            || policy.base_frontier != e.base_frontier
            || policy.earlier_commit != e.commit
            || policy.later_commit != l.commit
            || policy.key != e.key
            || policy.fields != e.projection
        {
            return Err(denied());
        }
        earlier_permission.revalidate(earlier, lg)?;
        later_permission.revalidate(later, rg)?;
        slot.validate_current()?;
        Ok(Self {
            principal: earlier_permission.authority.principal,
            slot,
            left,
            right,
            answer: std::sync::OnceLock::new(),
            final_checked: core::sync::atomic::AtomicBool::new(false),
        })
    }

    /// Inert exact fixture gate provenance; never sufficient for disclosure.
    pub fn slot(&self) -> &samueldb_core::HistoryFixtureComparisonSlot<'p, 'a> {
        &self.slot
    }

    /// Bind the private semantic owner's exact retained answer backing after
    /// calculation, before joint terminal. Only its shape and resource
    /// identity are inspected, never its Boolean value. Same-lineage sibling
    /// grants or alternate backing cannot substitute for the original roots.
    pub fn bind_answer_buffer(
        &self,
        buffer: &samueldb_resource::ChargedBuffer<'a, Vec<bool>>,
        lg: &mut RequestGrant<'a>,
        rg: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.left.matches_root_grant(lg)
            || !self.right.matches_root_grant(rg)
            || !self.left.matches_buffer(buffer)
            || buffer.as_slice().len() != 1
            || self.answer.get().is_some()
        {
            return Err(denied());
        }
        self.slot.validate_current()?;
        lg.consume_work(1)?;
        rg.consume_work(1)?;
        if let Err(error) = self.principal.historical_fixture_owner_current() {
            self.slot.revoke()?;
            return Err(error);
        }
        self.slot.validate_current()?;
        // Only one exact retained answer identity; losing concurrent checks
        // never return a second authorization for a sibling allocation.
        self.answer.set(buffer.custody()).map_err(|_| denied())?;
        self.slot.validate_current()
    }

    /// Original two owner checks after attempts have moved into Prepared.
    /// Ordinary owner revocation observed at this exact funded check is
    /// mirrored by that owner into its own shared fixture slot. This is not
    /// an atomic co-revocation of the ordinary production policy.
    #[allow(clippy::too_many_arguments)] // each side retains its own exact role
    pub fn recheck_current_owners(
        &self,
        earlier_authority: &HistoricalPointFixtureAuthority<'_, '_, '_, '_, 'a, '_>,
        earlier: &samueldb_core::HistoryFixturePrepared<'_, '_, 'a>,
        lg: &mut RequestGrant<'a>,
        later_authority: &HistoricalPointFixtureAuthority<'_, '_, '_, '_, 'a, '_>,
        later: &samueldb_core::HistoryFixturePrepared<'_, '_, 'a>,
        rg: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if self.answer.get().is_none()
            || !self.left.matches_root_grant(lg)
            || !self.right.matches_root_grant(rg)
            || !core::ptr::eq(self.principal, earlier_authority.principal)
            || !core::ptr::eq(self.principal, later_authority.principal)
        {
            return Err(denied());
        }
        self.slot.recheck_prepared_pair(earlier, later, lg, rg)?;
        earlier_authority.recheck_current_owner(earlier, lg)?;
        later_authority.recheck_current_owner(later, rg)?;
        self.slot.recheck_prepared_pair(earlier, later, lg, rg)?;
        // Only an actually observed complete prepared-pair current-owner
        // check authorizes subsequent matching terminal provenance.
        self.final_checked
            .store(true, core::sync::atomic::Ordering::Release);
        Ok(())
    }

    /// Revoke only the original derived fixture slot under the shared pair
    /// gate. If the actual terminal won first, its marker remains decisive.
    pub fn revoke(&self) -> Result<()> {
        self.slot.revoke()
    }

    /// Consumes the genuine paired terminal marker and checks the exact
    /// pre-bound retained backing. A same-lineage sibling cannot substitute.
    /// This returns no value or buffer and says nothing about independently
    /// owed source/registration drains. The trusted host MUST verify both of
    /// those before observing its own Boolean result.
    pub fn accept_terminal(
        &self,
        terminal: samueldb_core::HistoryFixtureComparisonTerminal<'_, 'p, 'a>,
        buffer: &samueldb_resource::ChargedBuffer<'a, Vec<bool>>,
    ) -> Result<()> {
        if !self
            .final_checked
            .load(core::sync::atomic::Ordering::Acquire)
            || !terminal.matches(&self.slot)
            || !self.left.matches_buffer(buffer)
            || !self
                .answer
                .get()
                .is_some_and(|custody| custody.matches(buffer))
            || buffer.as_slice().len() != 1
        {
            return Err(denied());
        }
        Ok(())
    }
}
