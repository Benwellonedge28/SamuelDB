//! Explicit finite G1-V action vocabulary and exact object/name restrictions.
//! Permission shapes are inert host facts. They cannot authorize without a
//! current opaque Core invocation and private incarnation-bound principal.

use crate::{denied, invalid, units};
use samueldb_core::context::PortPhase;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    OpenVolatile,
    BeginRead,
    BeginWrite,
    CreateRelation,
    CreateKV,
    Get,
    Scan,
    Put,
    Delete,
    CommitWrite,
}

impl Action {
    const fn bit(self) -> u16 {
        match self {
            Self::OpenVolatile => 1 << 0,
            Self::BeginRead => 1 << 1,
            Self::BeginWrite => 1 << 2,
            Self::CreateRelation => 1 << 3,
            Self::CreateKV => 1 << 4,
            Self::Get => 1 << 5,
            Self::Scan => 1 << 6,
            Self::Put => 1 << 7,
            Self::Delete => 1 << 8,
            Self::CommitWrite => 1 << 9,
        }
    }

    pub const fn is_object_action(self) -> bool {
        matches!(self, Self::Get | Self::Scan | Self::Put | Self::Delete)
    }

    pub(crate) const fn namespace_action(self) -> bool {
        matches!(
            self,
            Self::BeginRead
                | Self::BeginWrite
                | Self::CreateRelation
                | Self::CreateKV
                | Self::CommitWrite
        )
    }

    pub(crate) const fn permits_phase(self, phase: PortPhase) -> bool {
        match self {
            Self::OpenVolatile => matches!(phase, PortPhase::Open),
            Self::BeginRead => matches!(phase, PortPhase::BeginRead),
            Self::BeginWrite => matches!(phase, PortPhase::BeginWrite),
            // A writer may read its own overlay, but only with explicit Get /
            // Scan permission. A write-phase token alone grants neither.
            Self::Get | Self::Scan => matches!(phase, PortPhase::Read | PortPhase::Write),
            Self::CreateRelation | Self::CreateKV | Self::Put | Self::Delete => {
                matches!(phase, PortPhase::Write)
            }
            Self::CommitWrite => matches!(phase, PortPhase::Commit),
        }
    }
}

/// Fixed native action set, not a public format or a role union.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionSet(u16);

impl ActionSet {
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Declares an inert allowed action for the trusted host's policy input.
    /// This does not add an action to a bound principal.
    pub const fn with(self, action: Action) -> Self {
        Self(self.0 | action.bit())
    }

    pub const fn contains(self, action: Action) -> bool {
        self.0 & action.bit() != 0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

/// A policy-declared exact object restriction, not a catalog handle.
/// An instance-bound catalog/model observation is verified separately.
#[derive(Clone, Copy)]
pub struct ObjectScopeEntry<'scope> {
    name: &'scope str,
    id: [u8; 16],
}

impl<'scope> ObjectScopeEntry<'scope> {
    pub const fn new(name: &'scope str, id: [u8; 16]) -> Self {
        Self { name, id }
    }

    pub const fn name(self) -> &'scope str {
        self.name
    }

    pub const fn id(self) -> [u8; 16] {
        self.id
    }
}

#[derive(Clone, Copy)]
pub enum ObjectScope<'scope> {
    /// Explicitly authorized set of objects in the single admitted namespace.
    /// This is not a wildcard into another namespace/incarnation.
    AllMain,
    /// Exact UTF-8 names and immutable logical IDs in the same namespace.
    /// Empty means no object authority, not fallback to AllMain.
    Exact(&'scope [ObjectScopeEntry<'scope>]),
}

/// Inert immutable host policy description. A narrowed operation is exactly
/// one authorized action and namespace/object bound, not another root grant.
#[derive(Clone, Copy)]
pub struct PermissionSet<'scope> {
    actions: ActionSet,
    objects: ObjectScope<'scope>,
}

/// Exact constraint captured during permitted name lookup.
#[derive(Clone, Copy)]
pub(crate) enum ObjectConstraint {
    AnyInCurrentMain,
    Exact([u8; 16]),
}

impl ObjectConstraint {
    pub(crate) fn accepts(self, id: [u8; 16]) -> bool {
        id != [0; 16]
            && match self {
                Self::AnyInCurrentMain => true,
                Self::Exact(expected) => id == expected,
            }
    }
}

impl<'scope> PermissionSet<'scope> {
    pub const fn new(actions: ActionSet, objects: ObjectScope<'scope>) -> Self {
        Self { actions, objects }
    }

    pub const fn actions(self) -> ActionSet {
        self.actions
    }

    pub const fn objects(self) -> ObjectScope<'scope> {
        self.objects
    }

    pub(crate) fn check_action(self, phase: PortPhase, action: Action) -> Result<()> {
        if !action.permits_phase(phase) || !self.actions.contains(action) {
            return Err(denied());
        }
        Ok(())
    }

    /// Validate the trusted host's borrowed declarations without allocating.
    /// Every name/entry/duplicate comparison has checked work admission.
    pub(crate) fn validate(self, grant: &mut RequestGrant<'_>) -> Result<()> {
        if self.actions.is_empty() || !self.actions.contains(Action::OpenVolatile) {
            return Err(denied());
        }
        Self::validate_objects(self.objects, grant)
    }
    pub(crate) fn validate_objects(
        objects: ObjectScope<'_>,
        grant: &mut RequestGrant<'_>,
    ) -> Result<()> {
        if let ObjectScope::Exact(entries) = objects {
            grant.consume_work(units(entries.len())?)?;
            for (index, entry) in entries.iter().copied().enumerate() {
                grant.consume_work(units(entry.name.len())?)?;
                if entry.id == [0; 16]
                    || entry.name.is_empty()
                    || entry.name.as_bytes().contains(&0)
                {
                    return Err(invalid());
                }
                // Do not allow ambiguous same-name/different-id policy facts.
                // Catalog owns the actual mapping and uniqueness separately.
                for earlier in &entries[..index] {
                    let work = units(entry.name.len().min(earlier.name.len()))?
                        .checked_add(1)
                        .ok_or_else(|| {
                            samueldb_error::G1vError::checked_bound_overflow(
                                samueldb_error::OperationPhase::Admission,
                            )
                        })?;
                    grant.consume_work(work)?;
                    if entry.name == earlier.name || entry.id == earlier.id {
                        return Err(invalid());
                    }
                }
            }
        }
        Ok(())
    }

    /// Caller already passed exact current scope and action checks. Inspect
    /// only policy-name facts; never call or look up the catalog here.
    pub(crate) fn name_constraint(
        self,
        name: &str,
        grant: &mut RequestGrant<'_>,
    ) -> Result<ObjectConstraint> {
        match self.objects {
            ObjectScope::AllMain => Ok(ObjectConstraint::AnyInCurrentMain),
            ObjectScope::Exact(entries) => {
                // Walk the entire declared set, not a first-match lookup.
                // Admission depends only on the caller's known request and
                // pre-admitted policy structure; no protected catalog access.
                grant.consume_work(units(entries.len())?)?;
                let mut selected = None;
                for entry in entries {
                    grant.consume_work(units(name.len().min(entry.name.len()))?)?;
                    if name == entry.name {
                        // Validation already rejects duplicates. Fail closed
                        // rather than choosing arbitrary evidence if violated.
                        if selected.is_some() {
                            return Err(denied());
                        }
                        selected = Some(entry.id);
                    }
                }
                selected.map(ObjectConstraint::Exact).ok_or_else(denied)
            }
        }
    }
}

/// Exact declared purpose of one Q0 field use. A projected field grants
/// neither predicate access nor implicit primary ordering.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Q0FieldUse {
    PrimaryOrder,
    Predicate,
    Projection,
    /// Read a field only as an operand of the distinct AGG0 reducer.
    AggregateOperand,
    /// Distinct native GROUP0 field-use purpose.
    GroupingKey,
    /// Distinct native Q0-ORDER1 field-use purpose.
    RankingKey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Q0FieldUses(u8);
impl Q0FieldUses {
    pub const fn empty() -> Self {
        Self(0)
    }
    const fn bit(role: Q0FieldUse) -> u8 {
        match role {
            Q0FieldUse::PrimaryOrder => 1,
            Q0FieldUse::Predicate => 2,
            Q0FieldUse::Projection => 4,
            Q0FieldUse::AggregateOperand => 8,
            Q0FieldUse::GroupingKey => 16,
            Q0FieldUse::RankingKey => 32,
        }
    }
    pub const fn with(self, role: Q0FieldUse) -> Self {
        Self(self.0 | Self::bit(role))
    }
    pub const fn contains(self, role: Q0FieldUse) -> bool {
        self.0 & Self::bit(role) != 0
    }
}

/// Inert trusted host permission declaration; field identity is scoped to
/// the containing exact logical relation. No FieldID issuance occurs here.
#[derive(Clone, Copy)]
pub struct Q0FieldGrant {
    field: [u8; 16],
    uses: Q0FieldUses,
}
impl Q0FieldGrant {
    pub const fn new(field: [u8; 16], uses: Q0FieldUses) -> Self {
        Self { field, uses }
    }
}

/// Role occurrence is independent even when both inputs identify one object.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JoinRole {
    Left,
    Right,
}

/// Only a join-specific field purpose; ordinary Q0 usage never implies it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Q0JoinFieldUse {
    PrimaryOrder,
    Equality,
    Residual,
    Predicate,
    Projection,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Q0JoinFieldUses(u8);
impl Q0JoinFieldUses {
    pub const fn empty() -> Self {
        Self(0)
    }
    const fn bit(role: Q0JoinFieldUse) -> u8 {
        match role {
            Q0JoinFieldUse::PrimaryOrder => 1,
            Q0JoinFieldUse::Equality => 2,
            Q0JoinFieldUse::Residual => 4,
            Q0JoinFieldUse::Predicate => 8,
            Q0JoinFieldUse::Projection => 16,
        }
    }
    pub const fn with(self, role: Q0JoinFieldUse) -> Self {
        Self(self.0 | Self::bit(role))
    }
    pub const fn contains(self, role: Q0JoinFieldUse) -> bool {
        self.0 & Self::bit(role) != 0
    }
}
#[derive(Clone, Copy)]
pub struct Q0JoinFieldGrant {
    field: [u8; 16],
    uses: Q0JoinFieldUses,
}
impl Q0JoinFieldGrant {
    pub const fn new(field: [u8; 16], uses: Q0JoinFieldUses) -> Self {
        Self { field, uses }
    }
}
/// Independent role-specific grants and derived disclosures, inert until
/// checked against the original current operation. No default rights.
// Inert permissions remain validated in G1-V builds; the role bits
// are evaluated only when the independently registered query feature exists.
#[cfg_attr(not(feature = "q0-read-extension"), allow(dead_code))]
#[derive(Clone, Copy)]
pub struct Q0JoinRoleGrant<'scope> {
    enumerate_rows: bool,
    disclose_cardinality: bool,
    disclose_output: bool,
    null_extension: bool,
    fields: &'scope [Q0JoinFieldGrant],
}
impl<'scope> Q0JoinRoleGrant<'scope> {
    pub const fn new(
        enumerate_rows: bool,
        disclose_cardinality: bool,
        disclose_output: bool,
        null_extension: bool,
        fields: &'scope [Q0JoinFieldGrant],
    ) -> Self {
        Self {
            enumerate_rows,
            disclose_cardinality,
            disclose_output,
            null_extension,
            fields,
        }
    }
    #[cfg(feature = "q0-read-extension")]
    fn eligible(self, role: JoinRole, left_join: bool) -> bool {
        self.enumerate_rows
            && self.disclose_cardinality
            && self.disclose_output
            && (!left_join || role != JoinRole::Right || self.null_extension)
    }
    fn validate(self, g: &mut RequestGrant<'_>) -> Result<()> {
        for (i, field) in self.fields.iter().enumerate() {
            g.consume_work(1)?;
            if field.field == [0; 16] || field.uses == Q0JoinFieldUses::empty() {
                return Err(invalid());
            }
            for prior in &self.fields[..i] {
                g.consume_work(1)?;
                if prior.field == field.field {
                    return Err(invalid());
                }
            }
        }
        Ok(())
    }
    #[cfg(feature = "q0-read-extension")]
    fn require_field(
        self,
        id: [u8; 16],
        role: Q0JoinFieldUse,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let mut allowed = false;
        for f in self.fields {
            g.consume_work(1)?;
            allowed |= f.field == id && f.uses.contains(role);
        }
        if allowed {
            Ok(())
        } else {
            Err(denied())
        }
    }
}

/// One explicitly declared per-relation policy. The ordered filter/projection
/// request is separate input; no wildcard field grant follows from Scan.
#[derive(Clone, Copy)]
pub struct Q0RelationGrant<'scope> {
    relation: [u8; 16],
    enumerate_rows: bool,
    disclose_result: bool,
    aggregate_rows: bool,
    disclose_aggregate: bool,
    group_key_disclosure: bool,
    null_bucket_disclosure: bool,
    group_cardinality: bool,
    group_order: bool,
    group_output: bool,
    disclose_order: bool,
    k1_lookup: bool,
    k1_key_use: bool,
    k1_disclose_result: bool,
    join_left: Option<Q0JoinRoleGrant<'scope>>,
    join_right: Option<Q0JoinRoleGrant<'scope>>,
    fields: &'scope [Q0FieldGrant],
}
impl<'scope> Q0RelationGrant<'scope> {
    pub const fn new(
        relation: [u8; 16],
        enumerate_rows: bool,
        disclose_result: bool,
        fields: &'scope [Q0FieldGrant],
    ) -> Self {
        Self {
            relation,
            enumerate_rows,
            disclose_result,
            aggregate_rows: false,
            disclose_aggregate: false,
            group_key_disclosure: false,
            null_bucket_disclosure: false,
            group_cardinality: false,
            group_order: false,
            group_output: false,
            disclose_order: false,
            k1_lookup: false,
            k1_key_use: false,
            k1_disclose_result: false,
            join_left: None,
            join_right: None,
            fields,
        }
    }
    /// Explicit independent reviewed aggregate permissions. These facts do
    /// not grant ordinary row disclosure, create a permit or change fields.
    pub const fn with_aggregate_rights(
        mut self,
        aggregate_rows: bool,
        disclose_aggregate: bool,
    ) -> Self {
        self.aggregate_rows = aggregate_rows;
        self.disclose_aggregate = disclose_aggregate;
        self
    }
    /// GROUP0 explicit per-relation disclosure facts. Does not
    /// activate an operation, grant fields, or change original row rights.
    pub const fn with_grouped_rights(
        mut self,
        key_disclosure: bool,
        null_bucket_disclosure: bool,
        group_cardinality: bool,
        group_order: bool,
        group_output: bool,
    ) -> Self {
        self.group_key_disclosure = key_disclosure;
        self.null_bucket_disclosure = null_bucket_disclosure;
        self.group_cardinality = group_cardinality;
        self.group_order = group_order;
        self.group_output = group_output;
        self
    }
    /// Q0-ORDER1 explicit final order-disclosure permission. Does not
    /// activate an operation, grant fields, or change original row rights.
    pub const fn with_order_rights(mut self, disclose_order: bool) -> Self {
        self.disclose_order = disclose_order;
        self
    }
    pub const fn with_join_role(mut self, role: JoinRole, rights: Q0JoinRoleGrant<'scope>) -> Self {
        match role {
            JoinRole::Left => self.join_left = Some(rights),
            JoinRole::Right => self.join_right = Some(rights),
        }
        self
    }
    #[cfg(feature = "q0-read-extension")]
    fn join_role(self, role: JoinRole) -> Option<Q0JoinRoleGrant<'scope>> {
        match role {
            JoinRole::Left => self.join_left,
            JoinRole::Right => self.join_right,
        }
    }
    /// Namespace-specific K1 lookup, key-use and output (including absence)
    /// rights, independent from Scan and all row/aggregate purposes.
    pub const fn with_k1_rights(
        mut self,
        lookup: bool,
        key_use: bool,
        disclose_result: bool,
    ) -> Self {
        self.k1_lookup = lookup;
        self.k1_key_use = key_use;
        self.k1_disclose_result = disclose_result;
        self
    }
    #[cfg(feature = "q0-read-extension")]
    fn k1_eligible(self) -> bool {
        self.k1_lookup && self.k1_key_use && self.k1_disclose_result
    }
    fn validate(self, g: &mut RequestGrant<'_>) -> Result<()> {
        if self.relation == [0; 16] || self.relation == 1u128.to_be_bytes() {
            return Err(invalid());
        }
        for (i, entry) in self.fields.iter().enumerate() {
            g.consume_work(1)?;
            if entry.field == [0; 16] || entry.uses == Q0FieldUses::empty() {
                return Err(invalid());
            }
            for prior in &self.fields[..i] {
                g.consume_work(1)?;
                if prior.field == entry.field {
                    return Err(invalid());
                }
            }
        }
        for role in [self.join_left, self.join_right].into_iter().flatten() {
            role.validate(g)?;
        }
        Ok(())
    }
    fn require_field(
        self,
        field: [u8; 16],
        role: Q0FieldUse,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let mut allowed = false;
        for entry in self.fields {
            g.consume_work(1)?;
            if entry.field == field && entry.uses.contains(role) {
                allowed = true;
            }
        }
        if !allowed {
            return Err(denied());
        }
        Ok(())
    }
}

/// Explicit immutable host-supplied Q0 policy facts (additional narrowing,
/// never a substitute for original exact action/object authorization).
#[derive(Clone, Copy)]
pub struct Q0FieldPolicy<'scope> {
    relations: &'scope [Q0RelationGrant<'scope>],
}
impl<'scope> Q0FieldPolicy<'scope> {
    pub const fn new(relations: &'scope [Q0RelationGrant<'scope>]) -> Self {
        Self { relations }
    }
    pub(crate) fn validate(self, g: &mut RequestGrant<'_>) -> Result<()> {
        for (i, entry) in self.relations.iter().copied().enumerate() {
            g.consume_work(1)?;
            entry.validate(g)?;
            for prior in &self.relations[..i] {
                g.consume_work(1)?;
                if prior.relation == entry.relation {
                    return Err(invalid());
                }
            }
        }
        Ok(())
    }
    #[cfg(feature = "q0-read-extension")]
    fn select_join_relation(
        self,
        id: [u8; 16],
        role: JoinRole,
        left_join: bool,
        g: &mut RequestGrant<'_>,
    ) -> Result<Q0JoinRoleGrant<'scope>> {
        let selected = self
            .find_relation(id, g)?
            .join_role(role)
            .ok_or_else(denied)?;
        if selected.eligible(role, left_join) {
            Ok(selected)
        } else {
            Err(denied())
        }
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_join_relation(
        self,
        id: [u8; 16],
        role: JoinRole,
        left_join: bool,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.select_join_relation(id, role, left_join, g)
            .map(|_| ())
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_any_join_relation(
        self,
        role: JoinRole,
        left_join: bool,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let mut allowed = false;
        for rule in self.relations {
            g.consume_work(1)?;
            allowed |= rule
                .join_role(role)
                .is_some_and(|r| r.eligible(role, left_join));
        }
        if allowed {
            Ok(())
        } else {
            Err(denied())
        }
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_join(
        self,
        id: [u8; 16],
        primary: [u8; 16],
        req: crate::Q0JoinFieldRequest<'_>,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let r = self.select_join_relation(id, req.role, req.left_join, g)?;
        r.require_field(primary, Q0JoinFieldUse::PrimaryOrder, g)?;
        r.require_field(req.equality, Q0JoinFieldUse::Equality, g)?;
        for (fields, purpose) in [
            (req.residual, Q0JoinFieldUse::Residual),
            (req.predicate, Q0JoinFieldUse::Predicate),
            (req.projection, Q0JoinFieldUse::Projection),
        ] {
            for id in fields {
                r.require_field(*id, purpose, g)?;
            }
        }
        Ok(())
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_k1_namespace(self, id: [u8; 16], g: &mut RequestGrant<'_>) -> Result<()> {
        if self.find_relation(id, g)?.k1_eligible() {
            Ok(())
        } else {
            Err(denied())
        }
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_any_k1_namespace(self, g: &mut RequestGrant<'_>) -> Result<()> {
        let mut allowed = false;
        for rule in self.relations {
            g.consume_work(1)?;
            allowed |= rule.k1_eligible();
        }
        if allowed {
            Ok(())
        } else {
            Err(denied())
        }
    }
    /// Exact inert relation membership and row/result role prerequisite.
    /// Full policy walk, independent of any Catalog observation.
    pub(crate) fn require_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.select_relation(relation, g).map(|_| ())
    }
    fn select_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<Q0RelationGrant<'scope>> {
        let rule = self.find_relation(relation, g)?;
        if !rule.enumerate_rows || !rule.disclose_result {
            return Err(denied());
        }
        Ok(rule)
    }
    // Complete fixed-policy walk; no Catalog, descriptor, row or pin access.
    fn find_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<Q0RelationGrant<'scope>> {
        let mut selected = None;
        for rule in self.relations {
            g.consume_work(1)?;
            if rule.relation == relation {
                selected = Some(*rule);
            }
        }
        selected.ok_or_else(denied)
    }
    /// The AGG0 right is neither ordinary row disclosure nor projection.
    /// COUNT(*) needs no operand grant, but still needs enumeration, aggregate
    /// row permission, primary traversal permission, and derived disclosure.
    #[cfg(feature = "q0-read-extension")]
    fn select_aggregate_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<Q0RelationGrant<'scope>> {
        let rule = self.find_relation(relation, g)?;
        if !rule.enumerate_rows || !rule.aggregate_rows || !rule.disclose_aggregate {
            return Err(denied());
        }
        Ok(rule)
    }
    /// Name-selected AllMain policy has no exact prior relation ID. If
    /// there is no possible aggregate relation at all, refuse without
    /// touching Catalog. A positive result only means lookup may proceed.
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_any_aggregate_relation(self, g: &mut RequestGrant<'_>) -> Result<()> {
        let mut any = false;
        for rule in self.relations {
            g.consume_work(1)?;
            any |= rule.enumerate_rows && rule.aggregate_rows && rule.disclose_aggregate;
        }
        if !any {
            return Err(denied());
        }
        Ok(())
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_aggregate_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.select_aggregate_relation(relation, g).map(|_| ())
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_aggregate(
        self,
        relation: [u8; 16],
        primary: [u8; 16],
        operands: &[[u8; 16]],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let rule = self.select_aggregate_relation(relation, g)?;
        rule.require_field(primary, Q0FieldUse::PrimaryOrder, g)?;
        for field in operands {
            rule.require_field(*field, Q0FieldUse::AggregateOperand, g)?;
        }
        Ok(())
    }
    /// Distinct native GROUP0 policy. Complete fixed-policy walks before
    /// owner metadata access; no authority from ordinary result or labels.
    #[cfg(feature = "q0-read-extension")]
    fn select_grouped_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<Q0RelationGrant<'scope>> {
        let rule = self.find_relation(relation, g)?;
        if !(rule.enumerate_rows
            && rule.group_key_disclosure
            && rule.null_bucket_disclosure
            && rule.group_cardinality
            && rule.group_order
            && rule.group_output)
        {
            return Err(denied());
        }
        Ok(rule)
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_any_grouped_relation(self, g: &mut RequestGrant<'_>) -> Result<()> {
        let mut any = false;
        for rule in self.relations {
            g.consume_work(1)?;
            any |= rule.enumerate_rows
                && rule.group_key_disclosure
                && rule.null_bucket_disclosure
                && rule.group_cardinality
                && rule.group_order
                && rule.group_output;
        }
        if !any {
            return Err(denied());
        }
        Ok(())
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_grouped_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.select_grouped_relation(relation, g).map(|_| ())
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_grouped(
        self,
        relation: [u8; 16],
        primary: [u8; 16],
        group_key: [u8; 16],
        operands: &[[u8; 16]],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let rule = self.select_grouped_relation(relation, g)?;
        rule.require_field(primary, Q0FieldUse::PrimaryOrder, g)?;
        rule.require_field(group_key, Q0FieldUse::GroupingKey, g)?;
        for field in operands {
            rule.require_field(*field, Q0FieldUse::AggregateOperand, g)?;
        }
        Ok(())
    }
    /// Distinct native Q0-ORDER1 policy. Complete fixed-policy walks before
    /// owner metadata access; no authority from ordinary result or labels.
    #[cfg(feature = "q0-read-extension")]
    fn select_order_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<Q0RelationGrant<'scope>> {
        let rule = self.find_relation(relation, g)?;
        if !(rule.enumerate_rows && rule.disclose_result && rule.disclose_order) {
            return Err(denied());
        }
        Ok(rule)
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_any_order_relation(self, g: &mut RequestGrant<'_>) -> Result<()> {
        let mut any = false;
        for rule in self.relations {
            g.consume_work(1)?;
            any |= rule.enumerate_rows && rule.disclose_result && rule.disclose_order;
        }
        if !any {
            return Err(denied());
        }
        Ok(())
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_order_relation(
        self,
        relation: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.select_order_relation(relation, g).map(|_| ())
    }
    #[cfg(feature = "q0-read-extension")]
    pub(crate) fn require_order(
        self,
        relation: [u8; 16],
        primary: [u8; 16],
        predicate: &[[u8; 16]],
        projection: &[[u8; 16]],
        ranking_key: [u8; 16],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let rule = self.select_order_relation(relation, g)?;
        rule.require_field(primary, Q0FieldUse::PrimaryOrder, g)?;
        rule.require_field(ranking_key, Q0FieldUse::RankingKey, g)?;
        for field in predicate {
            rule.require_field(*field, Q0FieldUse::Predicate, g)?;
        }
        for field in projection {
            rule.require_field(*field, Q0FieldUse::Projection, g)?;
        }
        Ok(())
    }
    pub(crate) fn require(
        self,
        relation: [u8; 16],
        primary: [u8; 16],
        predicate: &[[u8; 16]],
        projection: &[[u8; 16]],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let rule = self.select_relation(relation, g)?;
        rule.require_field(primary, Q0FieldUse::PrimaryOrder, g)?;
        for field in predicate {
            rule.require_field(*field, Q0FieldUse::Predicate, g)?;
        }
        for field in projection {
            rule.require_field(*field, Q0FieldUse::Projection, g)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    #[test]
    fn action_set_and_phase_do_not_widen() {
        let parent = ActionSet::empty()
            .with(Action::OpenVolatile)
            .with(Action::Get)
            .with(Action::Scan);
        let wanted = ActionSet::empty().with(Action::Get).with(Action::Put);
        let child = parent.intersection(wanted);
        assert!(child.contains(Action::Get));
        assert!(!child.contains(Action::Put));
        assert!(!child.contains(Action::Scan));
        let p = PermissionSet::new(parent, ObjectScope::AllMain);
        assert!(p.check_action(PortPhase::Read, Action::Get).is_ok());
        assert!(p.check_action(PortPhase::Write, Action::Get).is_ok());
        assert_eq!(
            p.check_action(PortPhase::Write, Action::Put)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        assert!(p.check_action(PortPhase::Commit, Action::Get).is_err());
        let write = PermissionSet::new(
            ActionSet::empty()
                .with(Action::OpenVolatile)
                .with(Action::Put),
            ObjectScope::AllMain,
        );
        assert!(write.check_action(PortPhase::Read, Action::Put).is_err());
        assert!(write.check_action(PortPhase::Write, Action::Put).is_ok());
        assert!(write.check_action(PortPhase::Write, Action::Get).is_err());
    }

    #[test]
    fn complete_phase_matrix_never_authorizes_cleanup_or_wrong_action() {
        // Independent phase expectations for the exact closed G1-V action
        // vocabulary. In particular a Write context cannot confer Get/Scan
        // when its own action was omitted, and Cleanup is disposal-only.
        use Action::*;
        use PortPhase::*;
        let matrix: &[(Action, &[PortPhase])] = &[
            (OpenVolatile, &[Open]),
            (Action::BeginRead, &[PortPhase::BeginRead]),
            (Action::BeginWrite, &[PortPhase::BeginWrite]),
            (CreateRelation, &[Write]),
            (CreateKV, &[Write]),
            (Get, &[Read, Write]),
            (Scan, &[Read, Write]),
            (Put, &[Write]),
            (Delete, &[Write]),
            (CommitWrite, &[Commit]),
        ];
        let phases = [
            Open,
            PortPhase::BeginRead,
            PortPhase::BeginWrite,
            Read,
            Write,
            Commit,
            Cleanup,
        ];
        for &(held, allowed) in matrix {
            let p = PermissionSet::new(ActionSet::empty().with(held), ObjectScope::AllMain);
            for &(requested, _) in matrix {
                for phase in phases {
                    let observed = p.check_action(phase, requested);
                    if held == requested && allowed.contains(&phase) {
                        assert!(observed.is_ok());
                    } else {
                        assert!(matches!(observed,Err(e) if e.code()==ErrorCode::Denied));
                    }
                }
            }
        }
    }

    fn actions() -> ActionSet {
        ActionSet::empty()
            .with(Action::OpenVolatile)
            .with(Action::Get)
            .with(Action::CreateRelation)
    }

    #[test]
    fn exact_name_and_object_constraint_no_scope_escape() {
        let ledger = ResourceLedger::new(Quantities::ZERO.with(Dimension::WorkUnits, 100));
        let mut grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 100),
            ))
            .unwrap();
        let entries = [ObjectScopeEntry::new("A", [1; 16])];
        let p = PermissionSet::new(actions(), ObjectScope::Exact(&entries));
        p.validate(&mut grant).unwrap();
        let selected = p.name_constraint("A", &mut grant).unwrap();
        assert!(selected.accepts([1; 16]));
        assert!(!selected.accepts([2; 16]));
        for forbidden in ["a", "B", "unknown"] {
            assert!(matches!(p.name_constraint(forbidden, &mut grant),
                Err(e) if e.code() == ErrorCode::Denied));
        }
        assert!(p
            .check_action(PortPhase::Write, Action::CreateRelation)
            .is_ok());
        assert!(p.check_action(PortPhase::Write, Action::Put).is_err());
    }

    #[test]
    fn exact_policy_does_not_normalize_or_accept_ambiguous_identity() {
        let ledger = ResourceLedger::new(Quantities::ZERO.with(Dimension::WorkUnits, 256));
        let mut grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 256),
            ))
            .unwrap();
        let entries = [
            ObjectScopeEntry::new("é", [7; 16]),
            ObjectScopeEntry::new("e\u{301}", [8; 16]),
        ];
        let p = PermissionSet::new(actions(), ObjectScope::Exact(&entries));
        p.validate(&mut grant).unwrap();
        let composed = p.name_constraint("é", &mut grant).unwrap();
        let decomposed = p.name_constraint("e\u{301}", &mut grant).unwrap();
        assert!(composed.accepts([7; 16]));
        assert!(!composed.accepts([8; 16]));
        assert!(decomposed.accepts([8; 16]));
        assert!(!decomposed.accepts([7; 16]));
        assert!(matches!(p.name_constraint("É",&mut grant),Err(e) if e.code()==ErrorCode::Denied));
        for entries in [
            [
                ObjectScopeEntry::new("A", [7; 16]),
                ObjectScopeEntry::new("B", [7; 16]),
            ],
            [
                ObjectScopeEntry::new("A", [7; 16]),
                ObjectScopeEntry::new("B", [0; 16]),
            ],
            [
                ObjectScopeEntry::new("A", [7; 16]),
                ObjectScopeEntry::new("", [8; 16]),
            ],
            [
                ObjectScopeEntry::new("A", [7; 16]),
                ObjectScopeEntry::new("B\0", [8; 16]),
            ],
        ] {
            let p = PermissionSet::new(actions(), ObjectScope::Exact(&entries));
            assert!(matches!(p.validate(&mut grant),Err(e) if e.code()==ErrorCode::InvalidValue));
        }
        // AllMain is still not permission for an all-zero object identity.
        let all = PermissionSet::new(actions(), ObjectScope::AllMain);
        assert!(!all
            .name_constraint("A", &mut grant)
            .unwrap()
            .accepts([0; 16]));
    }

    #[test]
    fn duplicate_policy_and_unfunded_work_refuse_without_allocation() {
        let ledger = ResourceLedger::new(Quantities::ZERO.with(Dimension::WorkUnits, 50));
        let mut grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 40),
            ))
            .unwrap();
        let entries = [
            ObjectScopeEntry::new("A", [1; 16]),
            ObjectScopeEntry::new("A", [2; 16]),
        ];
        let p = PermissionSet::new(actions(), ObjectScope::Exact(&entries));
        assert!(matches!(p.validate(&mut grant), Err(e) if e.code() == ErrorCode::InvalidValue));
        let entries = [ObjectScopeEntry::new("A", [1; 16])];
        let p = PermissionSet::new(actions(), ObjectScope::Exact(&entries));
        let mut empty = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert!(
            matches!(p.name_constraint("A", &mut empty), Err(e) if e.code() == ErrorCode::ResourceExhausted)
        );
        let p = PermissionSet::new(actions(), ObjectScope::Exact(&[]));
        assert!(
            matches!(p.name_constraint("A", &mut grant), Err(e) if e.code() == ErrorCode::Denied)
        );
    }
}

#[cfg(test)]
mod q0_tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn explicit_field_roles_and_all_disclosure_requirements() {
        let fields = [
            Q0FieldGrant::new([1; 16], Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder)),
            Q0FieldGrant::new([2; 16], Q0FieldUses::empty().with(Q0FieldUse::Projection)),
            Q0FieldGrant::new([3; 16], Q0FieldUses::empty().with(Q0FieldUse::Predicate)),
        ];
        let grants = [Q0RelationGrant::new([7; 16], true, true, &fields)];
        let policy = Q0FieldPolicy::new(&grants);
        let limits = Quantities::ZERO.with(Dimension::WorkUnits, 500);
        let l = ResourceLedger::new(limits);
        let mut g = l.admit(Estimate::known(limits)).unwrap();
        policy.validate(&mut g).unwrap();
        policy
            .require([7; 16], [1; 16], &[[3; 16]], &[[2; 16]], &mut g)
            .unwrap();
        for (relation, primary, pred, proj) in [
            ([8; 16], [1; 16], [3; 16], [2; 16]),
            ([7; 16], [2; 16], [3; 16], [2; 16]),
            ([7; 16], [1; 16], [2; 16], [2; 16]),
            ([7; 16], [1; 16], [3; 16], [3; 16]),
        ] {
            assert_eq!(
                policy
                    .require(relation, primary, &[pred], &[proj], &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
        }
        let no_rows = [Q0RelationGrant::new([7; 16], false, true, &fields)];
        assert_eq!(
            Q0FieldPolicy::new(&no_rows)
                .require([7; 16], [1; 16], &[[3; 16]], &[[2; 16]], &mut g)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        let no_disclosure = [Q0RelationGrant::new([7; 16], true, false, &fields)];
        assert_eq!(
            Q0FieldPolicy::new(&no_disclosure)
                .require([7; 16], [1; 16], &[[3; 16]], &[[2; 16]], &mut g)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        let duplicates = [fields[0], fields[0]];
        let bad = [Q0RelationGrant::new([7; 16], true, true, &duplicates)];
        assert_eq!(
            Q0FieldPolicy::new(&bad)
                .validate(&mut g)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidValue
        );
        let duplicate_relation = [grants[0], grants[0]];
        assert_eq!(
            Q0FieldPolicy::new(&duplicate_relation)
                .validate(&mut g)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidValue
        );
    }
}

#[cfg(all(test, feature = "q0-read-extension"))]
mod aggregate_tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    const REL: [u8; 16] = [7; 16];
    const PK: [u8; 16] = [1; 16];
    const AGG: [u8; 16] = [2; 16];
    const PROJECT: [u8; 16] = [3; 16];

    fn budget(n: u64) -> Quantities {
        Quantities::ZERO.with(Dimension::WorkUnits, n)
    }

    #[test]
    fn aggregate_policy_role_bits_and_independent_disclosure_matrix() {
        assert_eq!(Q0FieldUses::bit(Q0FieldUse::PrimaryOrder), 1);
        assert_eq!(Q0FieldUses::bit(Q0FieldUse::Predicate), 2);
        assert_eq!(Q0FieldUses::bit(Q0FieldUse::Projection), 4);
        assert_eq!(Q0FieldUses::bit(Q0FieldUse::AggregateOperand), 8);
        let bounds = budget(100_000);
        let ledger = ResourceLedger::new(bounds);
        let mut grant = ledger.admit(Estimate::known(bounds)).unwrap();
        let fields = [
            Q0FieldGrant::new(PK, Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder)),
            Q0FieldGrant::new(AGG, Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand)),
            Q0FieldGrant::new(PROJECT, Q0FieldUses::empty().with(Q0FieldUse::Projection)),
        ];
        // All sixteen independent permission combinations. No default
        // aggregate permission from the original constructor, ordinary
        // disclosure, or generic enumeration/operand rights.
        for enumerate in [false, true] {
            for disclose in [false, true] {
                let legacy = [Q0RelationGrant::new(REL, enumerate, disclose, &fields)];
                let policy = Q0FieldPolicy::new(&legacy);
                assert_eq!(
                    policy
                        .require_aggregate(REL, PK, &[], &mut grant)
                        .unwrap_err()
                        .code(),
                    ErrorCode::Denied
                );
                for agg_rows in [false, true] {
                    for agg_disclose in [false, true] {
                        let rules = [legacy[0].with_aggregate_rights(agg_rows, agg_disclose)];
                        let policy = Q0FieldPolicy::new(&rules);
                        policy.validate(&mut grant).unwrap();
                        let agg = enumerate && agg_rows && agg_disclose;
                        assert_eq!(
                            policy.require_any_aggregate_relation(&mut grant).is_ok(),
                            agg
                        );
                        assert_eq!(
                            policy.require_aggregate_relation(REL, &mut grant).is_ok(),
                            agg
                        );
                        assert_eq!(
                            policy.require_aggregate(REL, PK, &[], &mut grant).is_ok(),
                            agg
                        );
                        assert_eq!(
                            policy
                                .require_aggregate(REL, PK, &[AGG], &mut grant)
                                .is_ok(),
                            agg
                        );
                        assert_eq!(
                            policy.require(REL, PK, &[], &[PROJECT], &mut grant).is_ok(),
                            enumerate && disclose
                        );
                        assert_eq!(
                            policy
                                .require_aggregate(REL, PK, &[PROJECT], &mut grant)
                                .unwrap_err()
                                .code(),
                            ErrorCode::Denied
                        );
                        assert_eq!(
                            policy
                                .require(REL, PK, &[], &[AGG], &mut grant)
                                .unwrap_err()
                                .code(),
                            ErrorCode::Denied
                        );
                        assert_eq!(
                            policy
                                .require_aggregate(REL, AGG, &[], &mut grant)
                                .unwrap_err()
                                .code(),
                            ErrorCode::Denied
                        );
                    }
                }
            }
        }
        grant.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn aggregate_policy_hidden_absent_exact_error_and_charged_work() {
        let fields = [
            Q0FieldGrant::new(PK, Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder)),
            Q0FieldGrant::new(AGG, Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand)),
            Q0FieldGrant::new(PROJECT, Q0FieldUses::empty().with(Q0FieldUse::Projection)),
        ];
        let rules = [
            Q0RelationGrant::new(REL, true, false, &fields).with_aggregate_rights(true, true),
            Q0RelationGrant::new([9; 16], true, true, &fields),
        ];
        let policy = Q0FieldPolicy::new(&rules);
        // The hidden projected-only field and unknown ID must not have
        // different ResourceExhausted/Denied boundaries or charged work.
        for n in 0..=32 {
            let probe = |relation, operands: &[[u8; 16]]| {
                let q = budget(n);
                let l = ResourceLedger::new(q);
                let mut g = l.admit(Estimate::known(q)).unwrap();
                let err = policy
                    .require_aggregate(relation, PK, operands, &mut g)
                    .unwrap_err();
                g.release_checked().unwrap();
                let snapshot = l.snapshot().unwrap();
                assert_eq!(snapshot.held(), Quantities::ZERO);
                (err, snapshot.consumed())
            };
            assert_eq!(
                probe(REL, &[PROJECT, AGG]),
                probe(REL, &[[8; 16], AGG]),
                "field work bound {n}"
            );
            assert_eq!(
                probe([9; 16], &[AGG]),
                probe([8; 16], &[AGG]),
                "relation work bound {n}"
            );
        }
    }
}

#[cfg(all(test, feature = "q0-read-extension"))]
mod grouped_tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const REL: [u8; 16] = [7; 16];
    const PK: [u8; 16] = [1; 16];
    const KEY: [u8; 16] = [2; 16];
    const OPERAND: [u8; 16] = [3; 16];
    const BOTH: [u8; 16] = [4; 16];
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO.with(Dimension::WorkUnits, n)
    }

    #[test]
    fn grouped_policy_complete_independent_rights_and_purposes() {
        assert_eq!(Q0FieldUses::bit(Q0FieldUse::GroupingKey), 16);
        assert_eq!(Q0FieldUses::bit(Q0FieldUse::AggregateOperand), 8);
        let q = budget(100_000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let fields = [
            Q0FieldGrant::new(PK, Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder)),
            Q0FieldGrant::new(KEY, Q0FieldUses::empty().with(Q0FieldUse::GroupingKey)),
            Q0FieldGrant::new(
                OPERAND,
                Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand),
            ),
            Q0FieldGrant::new(
                BOTH,
                Q0FieldUses::empty()
                    .with(Q0FieldUse::GroupingKey)
                    .with(Q0FieldUse::AggregateOperand),
            ),
        ];
        // All 64 combinations of enumeration and five group permissions.
        for mask in 0..64 {
            let enabled = |bit| mask & (1 << bit) != 0;
            let rules = [Q0RelationGrant::new(REL, enabled(0), false, &fields)
                .with_grouped_rights(enabled(1), enabled(2), enabled(3), enabled(4), enabled(5))];
            let p = Q0FieldPolicy::new(&rules);
            p.validate(&mut g).unwrap();
            let allowed = mask == 63;
            assert_eq!(p.require_any_grouped_relation(&mut g).is_ok(), allowed);
            assert_eq!(p.require_grouped_relation(REL, &mut g).is_ok(), allowed);
            assert_eq!(
                p.require_grouped(REL, PK, KEY, &[], &mut g).is_ok(),
                allowed
            );
            assert_eq!(
                p.require_grouped(REL, PK, KEY, &[OPERAND], &mut g).is_ok(),
                allowed
            );
            // Group key as reducer operand needs both roles.
            assert_eq!(
                p.require_grouped(REL, PK, BOTH, &[BOTH], &mut g).is_ok(),
                allowed
            );
            assert_eq!(
                p.require_grouped(REL, PK, KEY, &[KEY], &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(
                p.require_grouped(REL, PK, OPERAND, &[], &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(
                p.require_grouped(REL, OPERAND, KEY, &[], &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(
                p.require_aggregate(REL, PK, &[OPERAND], &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(
                p.require(REL, PK, &[], &[KEY], &mut g).unwrap_err().code(),
                ErrorCode::Denied
            );
        }
        let old =
            [Q0RelationGrant::new(REL, true, true, &fields).with_aggregate_rights(true, true)];
        let p = Q0FieldPolicy::new(&old);
        assert!(p.require_aggregate(REL, PK, &[OPERAND], &mut g).is_ok());
        assert_eq!(
            p.require_grouped(REL, PK, KEY, &[OPERAND], &mut g)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn grouped_policy_hidden_absent_work_and_error_equality() {
        let fields = [
            Q0FieldGrant::new(PK, Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder)),
            Q0FieldGrant::new(KEY, Q0FieldUses::empty().with(Q0FieldUse::GroupingKey)),
            Q0FieldGrant::new(
                OPERAND,
                Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand),
            ),
        ];
        let rules = [
            Q0RelationGrant::new(REL, true, false, &fields)
                .with_grouped_rights(true, true, true, true, true),
            Q0RelationGrant::new([9; 16], true, true, &fields).with_aggregate_rights(true, true),
        ];
        let p = Q0FieldPolicy::new(&rules);
        for n in 0..=32 {
            let probe = |relation, key, operands: &[[u8; 16]]| {
                let q = budget(n);
                let l = ResourceLedger::new(q);
                let mut g = l.admit(Estimate::known(q)).unwrap();
                let err = p
                    .require_grouped(relation, PK, key, operands, &mut g)
                    .unwrap_err();
                g.release_checked().unwrap();
                let s = l.snapshot().unwrap();
                assert_eq!(s.held(), Quantities::ZERO);
                (err, s.consumed())
            };
            assert_eq!(probe(REL, OPERAND, &[]), probe(REL, [8; 16], &[]));
            assert_eq!(probe(REL, KEY, &[KEY]), probe(REL, KEY, &[[8; 16]]));
            assert_eq!(probe([9; 16], KEY, &[]), probe([8; 16], KEY, &[]));
        }
    }
}

#[cfg(all(test, feature = "q0-read-extension"))]
mod order_tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const REL: [u8; 16] = [7; 16];
    const PK: [u8; 16] = [1; 16];
    const RANK: [u8; 16] = [2; 16];
    const PROJ: [u8; 16] = [3; 16];
    const PRED: [u8; 16] = [4; 16];
    const BOTH: [u8; 16] = [5; 16];
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO.with(Dimension::WorkUnits, n)
    }

    #[test]
    fn order_policy_separate_ranking_and_disclosure_matrix() {
        assert_eq!(Q0FieldUses::bit(Q0FieldUse::RankingKey), 32);
        assert_eq!(Q0FieldUses::bit(Q0FieldUse::AggregateOperand), 8);
        let q = budget(100_000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let fields = [
            Q0FieldGrant::new(PK, Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder)),
            Q0FieldGrant::new(RANK, Q0FieldUses::empty().with(Q0FieldUse::RankingKey)),
            Q0FieldGrant::new(PROJ, Q0FieldUses::empty().with(Q0FieldUse::Projection)),
            Q0FieldGrant::new(PRED, Q0FieldUses::empty().with(Q0FieldUse::Predicate)),
            Q0FieldGrant::new(
                BOTH,
                Q0FieldUses::empty()
                    .with(Q0FieldUse::RankingKey)
                    .with(Q0FieldUse::Projection),
            ),
        ];
        for mask in 0..8 {
            let enabled = |bit| mask & (1 << bit) != 0;
            let rules = [Q0RelationGrant::new(REL, enabled(0), enabled(1), &fields)
                .with_order_rights(enabled(2))];
            let p = Q0FieldPolicy::new(&rules);
            p.validate(&mut g).unwrap();
            let allowed = mask == 7;
            assert_eq!(p.require_any_order_relation(&mut g).is_ok(), allowed);
            assert_eq!(p.require_order_relation(REL, &mut g).is_ok(), allowed);
            assert_eq!(
                p.require_order(REL, PK, &[PRED], &[PROJ], RANK, &mut g)
                    .is_ok(),
                allowed
            );
            assert_eq!(
                p.require_order(REL, PK, &[], &[BOTH], BOTH, &mut g).is_ok(),
                allowed
            );
            assert_eq!(
                p.require_order(REL, PK, &[], &[PROJ], PROJ, &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(
                p.require_order(REL, PK, &[RANK], &[PROJ], RANK, &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(
                p.require_order(REL, PK, &[], &[RANK], RANK, &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(
                p.require_order(REL, RANK, &[], &[PROJ], RANK, &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(
                p.require(REL, PK, &[PRED], &[PROJ], &mut g).is_ok(),
                enabled(0) && enabled(1)
            );
        }
        let old = [Q0RelationGrant::new(REL, true, true, &fields)];
        let p = Q0FieldPolicy::new(&old);
        assert!(p.require(REL, PK, &[], &[PROJ], &mut g).is_ok());
        assert_eq!(
            p.require_order(REL, PK, &[], &[PROJ], RANK, &mut g)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn order_policy_hidden_absent_work_and_error_equality() {
        let fields = [
            Q0FieldGrant::new(PK, Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder)),
            Q0FieldGrant::new(RANK, Q0FieldUses::empty().with(Q0FieldUse::RankingKey)),
            Q0FieldGrant::new(PROJ, Q0FieldUses::empty().with(Q0FieldUse::Projection)),
            Q0FieldGrant::new(PRED, Q0FieldUses::empty().with(Q0FieldUse::Predicate)),
        ];
        let rules = [
            Q0RelationGrant::new(REL, true, true, &fields).with_order_rights(true),
            Q0RelationGrant::new([9; 16], true, true, &fields),
        ];
        let p = Q0FieldPolicy::new(&rules);
        for n in 0..=32 {
            let probe = |relation, pred: &[[u8; 16]], proj: &[[u8; 16]], rank| {
                let q = budget(n);
                let l = ResourceLedger::new(q);
                let mut g = l.admit(Estimate::known(q)).unwrap();
                let err = p
                    .require_order(relation, PK, pred, proj, rank, &mut g)
                    .unwrap_err();
                g.release_checked().unwrap();
                let s = l.snapshot().unwrap();
                assert_eq!(s.held(), Quantities::ZERO);
                (err, s.consumed())
            };
            assert_eq!(
                probe(REL, &[], &[PROJ], PROJ),
                probe(REL, &[], &[PROJ], [8; 16])
            );
            assert_eq!(
                probe(REL, &[], &[RANK], RANK),
                probe(REL, &[], &[[8; 16]], RANK)
            );
            assert_eq!(
                probe(REL, &[RANK], &[PROJ], RANK),
                probe(REL, &[[8; 16]], &[PROJ], RANK)
            );
            assert_eq!(
                probe([9; 16], &[], &[PROJ], RANK),
                probe([8; 16], &[], &[PROJ], RANK)
            );
        }
    }
}

#[cfg(all(test, feature = "q0-read-extension"))]
mod join_tests {
    use super::*;
    use crate::Q0JoinFieldRequest;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const ID: [u8; 16] = [7; 16];
    const PK: [u8; 16] = [1; 16];
    const EQ: [u8; 16] = [2; 16];
    const ON: [u8; 16] = [3; 16];
    const WHERE: [u8; 16] = [4; 16];
    const PROJ: [u8; 16] = [5; 16];
    const FIELDS: [Q0JoinFieldGrant; 5] = [
        Q0JoinFieldGrant::new(
            PK,
            Q0JoinFieldUses::empty().with(Q0JoinFieldUse::PrimaryOrder),
        ),
        Q0JoinFieldGrant::new(EQ, Q0JoinFieldUses::empty().with(Q0JoinFieldUse::Equality)),
        Q0JoinFieldGrant::new(ON, Q0JoinFieldUses::empty().with(Q0JoinFieldUse::Residual)),
        Q0JoinFieldGrant::new(
            WHERE,
            Q0JoinFieldUses::empty().with(Q0JoinFieldUse::Predicate),
        ),
        Q0JoinFieldGrant::new(
            PROJ,
            Q0JoinFieldUses::empty().with(Q0JoinFieldUse::Projection),
        ),
    ];
    const ON_REQ: [[u8; 16]; 1] = [ON];
    const WHERE_REQ: [[u8; 16]; 1] = [WHERE];
    const PROJ_REQ: [[u8; 16]; 1] = [PROJ];
    fn req(role: JoinRole, left_join: bool) -> Q0JoinFieldRequest<'static> {
        Q0JoinFieldRequest {
            role,
            equality: EQ,
            residual: &ON_REQ,
            predicate: &WHERE_REQ,
            projection: &PROJ_REQ,
            left_join,
        }
    }
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO.with(Dimension::WorkUnits, n)
    }
    #[test]
    fn join_role_occurrences_and_independent_disclosure_matrix() {
        let l = ResourceLedger::new(budget(100_000));
        let mut g = l.admit(Estimate::known(budget(100_000))).unwrap();
        for mask in 0..16 {
            let f = |bit| mask & (1 << bit) != 0;
            let left = Q0JoinRoleGrant::new(true, true, true, false, &FIELDS);
            let right = Q0JoinRoleGrant::new(f(0), f(1), f(2), f(3), &FIELDS);
            let rules = [Q0RelationGrant::new(ID, false, false, &[])
                .with_join_role(JoinRole::Left, left)
                .with_join_role(JoinRole::Right, right)];
            let p = Q0FieldPolicy::new(&rules);
            p.validate(&mut g).unwrap();
            assert!(p
                .require_join(ID, PK, req(JoinRole::Left, true), &mut g)
                .is_ok());
            assert_eq!(
                p.require_join(ID, PK, req(JoinRole::Right, false), &mut g)
                    .is_ok(),
                mask & 7 == 7
            );
            assert_eq!(
                p.require_join(ID, PK, req(JoinRole::Right, true), &mut g)
                    .is_ok(),
                mask == 15
            );
            assert_eq!(
                p.require(ID, PK, &[], &[PROJ], &mut g).unwrap_err().code(),
                ErrorCode::Denied
            );
        }
        let rules = [Q0RelationGrant::new(ID, true, true, &[]).with_join_role(
            JoinRole::Left,
            Q0JoinRoleGrant::new(true, true, true, true, &FIELDS),
        )];
        let p = Q0FieldPolicy::new(&rules);
        assert!(p
            .require_join(ID, PK, req(JoinRole::Left, true), &mut g)
            .is_ok());
        assert_eq!(
            p.require_join(ID, PK, req(JoinRole::Right, true), &mut g)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        let mut r = req(JoinRole::Left, false);
        r.equality = PROJ;
        assert_eq!(
            p.require_join(ID, PK, r, &mut g).unwrap_err().code(),
            ErrorCode::Denied
        );
        let mut r = req(JoinRole::Left, false);
        r.residual = &PROJ_REQ;
        assert_eq!(
            p.require_join(ID, PK, r, &mut g).unwrap_err().code(),
            ErrorCode::Denied
        );
        let mut r = req(JoinRole::Left, false);
        r.predicate = &ON_REQ;
        assert_eq!(
            p.require_join(ID, PK, r, &mut g).unwrap_err().code(),
            ErrorCode::Denied
        );
        let mut r = req(JoinRole::Left, false);
        r.projection = &WHERE_REQ;
        assert_eq!(
            p.require_join(ID, PK, r, &mut g).unwrap_err().code(),
            ErrorCode::Denied
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn join_hidden_absent_exact_error_and_work() {
        let rules = [
            Q0RelationGrant::new(ID, false, false, &[]).with_join_role(
                JoinRole::Left,
                Q0JoinRoleGrant::new(true, true, true, false, &FIELDS),
            ),
            Q0RelationGrant::new([9; 16], true, true, &[]),
        ];
        let p = Q0FieldPolicy::new(&rules);
        for n in 0..=32 {
            let probe = |id, req| {
                let q = budget(n);
                let l = ResourceLedger::new(q);
                let mut g = l.admit(Estimate::known(q)).unwrap();
                let e = p.require_join(id, PK, req, &mut g).unwrap_err();
                g.release_checked().unwrap();
                let s = l.snapshot().unwrap();
                assert_eq!(s.held(), Quantities::ZERO);
                (e, s.consumed())
            };
            let mut a = req(JoinRole::Left, false);
            a.equality = PROJ;
            let mut b = a;
            b.equality = [8; 16];
            assert_eq!(probe(ID, a), probe(ID, b));
            assert_eq!(
                probe([9; 16], req(JoinRole::Left, false)),
                probe([8; 16], req(JoinRole::Left, false))
            );
        }
    }
}

#[cfg(all(test, feature = "q0-read-extension"))]
mod k1_tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const ID: [u8; 16] = [7; 16];
    fn budget(n: u64) -> Quantities {
        Quantities::ZERO.with(Dimension::WorkUnits, n)
    }
    #[test]
    fn k1_namespace_requires_all_three_rights_and_not_scan() {
        let l = ResourceLedger::new(budget(1000));
        let mut g = l.admit(Estimate::known(budget(1000))).unwrap();
        for mask in 0..8 {
            let f = |bit| mask & (1 << bit) != 0;
            let rules =
                [Q0RelationGrant::new(ID, false, false, &[]).with_k1_rights(f(0), f(1), f(2))];
            let p = Q0FieldPolicy::new(&rules);
            p.validate(&mut g).unwrap();
            assert_eq!(p.require_k1_namespace(ID, &mut g).is_ok(), mask == 7);
            assert_eq!(p.require_any_k1_namespace(&mut g).is_ok(), mask == 7);
            assert_eq!(
                p.require_relation(ID, &mut g).unwrap_err().code(),
                ErrorCode::Denied
            );
        }
        let old = [Q0RelationGrant::new(ID, true, true, &[])];
        assert_eq!(
            Q0FieldPolicy::new(&old)
                .require_k1_namespace(ID, &mut g)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn k1_hidden_absent_exact_work_and_error() {
        let rules = [
            Q0RelationGrant::new(ID, false, false, &[]).with_k1_rights(true, true, true),
            Q0RelationGrant::new([9; 16], true, true, &[]),
        ];
        let p = Q0FieldPolicy::new(&rules);
        for n in 0..=32 {
            let probe = |id| {
                let q = budget(n);
                let l = ResourceLedger::new(q);
                let mut g = l.admit(Estimate::known(q)).unwrap();
                let e = p.require_k1_namespace(id, &mut g).unwrap_err();
                g.release_checked().unwrap();
                let s = l.snapshot().unwrap();
                assert_eq!(s.held(), Quantities::ZERO);
                (e, s.consumed())
            };
            assert_eq!(probe([9; 16]), probe([8; 16]));
        }
    }
}

/// Separate synthetic mode-3 policy vocabulary. A volatile action, stage
/// permission, raw key or old grant cannot stand in for another purpose.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DurableAction {
    Open,
    BeginRead,
    BeginWrite,
    CreateRelation,
    CreateKV,
    Get,
    Scan,
    Put,
    Delete,
    Reserve,
    Commit,
    Resolve,
}
#[cfg(feature = "d1c-id1")]
impl DurableAction {
    const fn bit(self) -> u16 {
        match self {
            Self::Open => 1,
            Self::BeginRead => 2,
            Self::BeginWrite => 4,
            Self::CreateRelation => 8,
            Self::CreateKV => 16,
            Self::Get => 32,
            Self::Scan => 64,
            Self::Put => 128,
            Self::Delete => 256,
            Self::Reserve => 512,
            Self::Commit => 1024,
            Self::Resolve => 2048,
        }
    }
    pub(crate) const fn permits_phase(self, p: samueldb_core::context::DurablePhase) -> bool {
        use samueldb_core::context::DurablePhase as P;
        match self {
            Self::Open => false,
            Self::BeginRead => matches!(p, P::BeginRead),
            Self::BeginWrite => matches!(p, P::BeginWrite),
            Self::Get | Self::Scan => matches!(p, P::Read | P::Stage),
            Self::CreateRelation | Self::CreateKV | Self::Put | Self::Delete => {
                matches!(p, P::Stage | P::Write)
            }
            Self::Reserve => matches!(p, P::Reserve),
            Self::Commit => matches!(p, P::Commit | P::Write),
            Self::Resolve => matches!(p, P::Resolve),
        }
    }
    pub(crate) const fn object_action(self) -> bool {
        matches!(self, Self::Get | Self::Scan | Self::Put | Self::Delete)
    }
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DurableActionSet(u16);
#[cfg(feature = "d1c-id1")]
impl DurableActionSet {
    pub const fn empty() -> Self {
        Self(0)
    }
    pub const fn with(self, a: DurableAction) -> Self {
        Self(self.0 | a.bit())
    }
    pub const fn contains(self, a: DurableAction) -> bool {
        self.0 & a.bit() != 0
    }
}

/// Separate historical point rights vocabulary. Neither an ordinary live
/// Get/Scan nor knowledge of a key implies any of these rights. Projection
/// membership is independently checked against immutable field identifiers.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoricalPointRight {
    Source,
    KeyUse,
    Presence,
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoricalPointRights(u8);
#[cfg(feature = "d1c-id1")]
impl HistoricalPointRights {
    pub const fn empty() -> Self {
        Self(0)
    }
    pub const fn with(self, right: HistoricalPointRight) -> Self {
        Self(
            self.0
                | match right {
                    HistoricalPointRight::Source => 1,
                    HistoricalPointRight::KeyUse => 2,
                    HistoricalPointRight::Presence => 4,
                },
        )
    }
    pub(crate) const fn complete(self) -> bool {
        self.0 == 7
    }
}

/// Inert prospective restore source permissions, separate from live actions,
/// point history rights, and independently scoped destination permissions.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestoreSourceRight {
    Read,
    Export,
    RelocateOut,
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RestoreSourceRights(u8);
#[cfg(feature = "d1c-id1")]
impl RestoreSourceRights {
    pub const fn empty() -> Self {
        Self(0)
    }
    pub const fn with(self, right: RestoreSourceRight) -> Self {
        Self(
            self.0
                | match right {
                    RestoreSourceRight::Read => 1,
                    RestoreSourceRight::Export => 2,
                    RestoreSourceRight::RelocateOut => 4,
                },
        )
    }
    pub(crate) const fn contains(self, right: RestoreSourceRight) -> bool {
        self.0 & Self::empty().with(right).0 != 0
    }
}
/// Independent destination purpose rights; Create/Write alone can neither
/// import nor relocate, and neither can be inherited from source permission.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestoreTargetRight {
    Create,
    Write,
    Import,
    RelocateIn,
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RestoreTargetRights(u8);
#[cfg(feature = "d1c-id1")]
impl RestoreTargetRights {
    pub const fn empty() -> Self {
        Self(0)
    }
    pub const fn with(self, right: RestoreTargetRight) -> Self {
        Self(
            self.0
                | match right {
                    RestoreTargetRight::Create => 1,
                    RestoreTargetRight::Write => 2,
                    RestoreTargetRight::Import => 4,
                    RestoreTargetRight::RelocateIn => 8,
                },
        )
    }
    pub(crate) const fn contains(self, right: RestoreTargetRight) -> bool {
        self.0 & Self::empty().with(right).0 != 0
    }
}

/// Separate selected private target rights. No conversion from ordinary,
/// archive, restore-import or historical rights is available.
#[cfg(feature = "private-staging-settlement-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivateSettlementRights {
    settlement: bool,
    successor: bool,
}
#[cfg(feature = "private-staging-settlement-fixture")]
impl PrivateSettlementRights {
    pub const fn new(settlement: bool, successor: bool) -> Self {
        Self {
            settlement,
            successor,
        }
    }
    pub(crate) const fn permits_handoff(self) -> bool {
        self.settlement && self.successor
    }
}

/// Separately provisioned private successor purpose rights. Neither original
/// settlement, ordinary action, restore/import nor source/archive rights
/// convert into these distinct selected admission and dispatch purposes.
#[cfg(feature = "private-staging-successor-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivateExecutionRights {
    admission: bool,
    dispatch: bool,
}
#[cfg(feature = "private-staging-successor-fixture")]
impl PrivateExecutionRights {
    pub const fn new(admission: bool, dispatch: bool) -> Self {
        Self {
            admission,
            dispatch,
        }
    }
    pub(crate) const fn permits_admission(self) -> bool {
        self.admission
    }
    pub(crate) const fn permits_dispatch(self) -> bool {
        self.dispatch
    }
}

/// Selected private recovered ownership purposes. Independently provisioned;
/// the dispatch grant and ordinary writer/import/read rights cannot convert.
/// ```compile_fail
/// use samueldb_security::{PrivateExecutionRights, PrivatePostterminalRights};
/// let recovery: PrivatePostterminalRights = PrivateExecutionRights::new(true, true).into();
/// ```
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivatePostterminalRights {
    recover: bool,
    retire: bool,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl PrivatePostterminalRights {
    pub const fn new(recover: bool, retire: bool) -> Self {
        Self { recover, retire }
    }
    pub(crate) const fn permits_recovery(self) -> bool {
        self.recover
    }
    pub(crate) const fn permits_retirement(self) -> bool {
        self.recover && self.retire
    }
}

/// Independently provisioned classification rights for the exact retired
/// private plan. Neither review authorizes admission, effect or publication.
/// ```compile_fail
/// use samueldb_security::{PrivatePostterminalRights, PrivatePlanReviewRights};
/// let review: PrivatePlanReviewRights=PrivatePostterminalRights::new(true,true).into();
/// ```
#[cfg(feature = "private-staging-plan-disposition-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivatePlanReviewRights {
    complete: bool,
    remaining: bool,
}
#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl PrivatePlanReviewRights {
    pub const fn new(complete: bool, remaining: bool) -> Self {
        Self {
            complete,
            remaining,
        }
    }
    pub(crate) const fn permits(self, remaining: bool) -> bool {
        if remaining {
            self.remaining
        } else {
            self.complete
        }
    }
}

/// Independently provisioned selected next-owner qualification right. No
/// conversion from review, retirement, prior execution or ordinary rights.
/// ```compile_fail
/// use samueldb_security::{PrivatePlanReviewRights,PrivateNextOwnerRights};
/// let right:PrivateNextOwnerRights=PrivatePlanReviewRights::new(true,true).into();
/// ```
#[cfg(feature = "private-staging-next-owner-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivateNextOwnerRights(bool);
#[cfg(feature = "private-staging-next-owner-fixture")]
impl PrivateNextOwnerRights {
    pub const fn new(qualify: bool) -> Self {
        Self(qualify)
    }
    pub(crate) const fn permits(self) -> bool {
        self.0
    }
}

/// Independently provisioned selected second private dispatch right. No
/// conversion from review, retirement, prior execution or ordinary rights.
/// ```compile_fail
/// use samueldb_security::{PrivateNextOwnerRights,PrivateNextDispatchRights};
/// let right:PrivateNextDispatchRights=PrivateNextOwnerRights::new(true).into();
/// ```
#[cfg(feature = "private-staging-next-dispatch-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivateNextDispatchRights(bool);
#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl PrivateNextDispatchRights {
    pub const fn new(dispatch: bool) -> Self {
        Self(dispatch)
    }
    pub(crate) const fn permits(self) -> bool {
        self.0
    }
}
