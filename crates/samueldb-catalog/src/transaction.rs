//! One-shot private create preparation; the allocation cursor survives abort.
//! No root install, receipt, row mutation or fallible publication is performed.
use crate::{
    catalog::CatalogRoot,
    object::{CreationSpec, Descriptor, Shape},
    object_id::IdSequence,
    validation::{self, Validated},
    version, ObjectId,
};
use samueldb_core::{
    context::{OpenPermit, OperationPermit, PortPhase},
    database_id::InstanceIdentity,
    RequestGrant,
};
use samueldb_error::{ErrorCode, Result};
use samueldb_schema::Schema;
use samueldb_types::{CheckedText, FieldSpec, LayoutIdentity, TypeContext};

/// The owner keeps exactly one allocator for its admitted instance, outside
/// the changing immutable root. Not Clone and no public raw ID constructor.
pub struct CatalogAllocator<'p, 'a> {
    instance: InstanceIdentity<'p, 'a>,
    ids: IdSequence,
}
/// Inert caller-supplied coordinator observation; not a write permit or
/// a claim that the named root is current. The original exclusive writer
/// and combined overlay owner must supply these exact coordinates.
#[derive(Clone, Copy, Debug)]
pub struct CreateBasis {
    pub expected_epoch: u64,
    pub current_frontier: u64,
    pub stage_empty: bool,
}
/// Candidate root is private, with exact creator/captured epoch metadata.
/// A coordinator MUST treat this as unpublished state, revalidate writer and
/// current root, and switch coherent root/frontier/epoch under its own gate.
pub struct PreparedCreate<'p, 'a> {
    root: CatalogRoot<'p, 'a>,
    id: ObjectId,
    expected_epoch: u64,
    expected_frontier: u64,
    writer: (u64, u64),
}
impl<'p, 'a> CatalogAllocator<'p, 'a> {
    pub fn open(
        permit: &OpenPermit<'p, 'a>,
        context: TypeContext,
        grant: &mut RequestGrant<'a>,
    ) -> Result<(Self, CatalogRoot<'p, 'a>)> {
        Self::open_for_host(permit, permit.identity(), context, grant)
    }
    /// The embedding coordinator can project the same instance onto its
    /// longer-lived original host Registry borrow through Core. The trusted
    /// adapter MUST call this exactly once per fresh instance and retain that
    /// allocator until close; this metadata constructor does not independently
    /// create a live instance. Compare the
    /// complete root, ordinal, scope rather than extending the permit lifetime.
    pub fn open_for_host(
        permit: &OpenPermit<'_, 'a>,
        host: &InstanceIdentity<'p, 'a>,
        context: TypeContext,
        grant: &mut RequestGrant<'a>,
    ) -> Result<(Self, CatalogRoot<'p, 'a>)> {
        if !context.is_volatile()
            || !permit.identity().same_instance(host)
            || permit.identity().scope() != context.effective().scope()
            || permit.local().scope() != context.effective().scope()
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        let root = CatalogRoot {
            instance: host.project_same_instance(),
            context,
            epoch: 0,
            objects: grant.try_retained_vector(0)?,
        };
        Ok((
            Self {
                instance: host.project_same_instance(),
                ids: IdSequence::new(),
            },
            root,
        ))
    }
    /// Caller supplies the owner-qualified exclusive writer and its current
    /// root/frontier. The catalog only prepares one create; the coordinator
    /// verifies the combined row/DDL stage really is empty.
    pub fn prepare_create(
        &mut self,
        root: &CatalogRoot<'p, 'a>,
        permit: &OperationPermit<'_, 'a>,
        basis: CreateBasis,
        creation: CreationSpec<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<PreparedCreate<'p, 'a>> {
        let CreateBasis {
            expected_epoch,
            current_frontier,
            stage_empty,
        } = basis;
        if permit.phase() != PortPhase::Write
            || !self.instance.same_instance(&root.instance)
            || !root.objects.same_ledger(grant)
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        root.validate_lookup(permit, expected_epoch, grant)?;
        if !stage_empty {
            return Err(crate::error(ErrorCode::Constraint));
        }
        let epoch = version::successor(root.epoch, expected_epoch, current_frontier)?;
        let validated = validation::preflight(&creation, root.context, grant)?;
        if root.by_name(creation.name(), grant)?.is_some() {
            return Err(crate::error(ErrorCode::DuplicateIdentity));
        }
        self.ids.available()?;
        let count = crate::units(root.objects.as_slice().len())?
            .checked_add(1)
            .ok_or_else(crate::overflow)?;
        let mut objects = grant.try_retained_vector(count)?;
        for prior in root.objects.as_slice() {
            grant.consume_work(1)?;
            objects
                .try_push_owned(prior.copy_charged(grant)?)
                .map_err(|_| crate::overflow())?;
        }
        let name = CheckedText::from_str(creation.name(), grant)?;
        // Pre-reserve outer field/name bookkeeping before issuing the ID;
        // any failure from here after issue irreversibly burns that ID.
        let (id, shape) = match validated {
            Validated::Kv(spec) => (self.ids.issue()?, Shape::Kv(spec)),
            Validated::Relation(spec) => {
                let count = crate::units(spec.fields().len())?;
                let mut names = grant.try_retained_vector(count)?;
                let mut fields = grant.try_retained_vector(count)?;
                let id = self.ids.issue()?;
                let mut field_id = 1u128;
                for (index, field) in spec.fields().iter().enumerate() {
                    grant.consume_work(1)?;
                    names
                        .try_push_owned(CheckedText::from_str(field.name(), grant)?)
                        .map_err(|_| crate::overflow())?;
                    fields.try_push(FieldSpec::projected(
                        field_id.to_be_bytes(),
                        field.declared(),
                        field.nullable(),
                        field.primary(),
                    )?)?;
                    // Exhaustion cannot yield a duplicate or wrapped field ID.
                    if index != spec.fields().len() - 1 {
                        field_id = field_id.checked_add(1).ok_or_else(crate::overflow)?;
                    }
                }
                let identity =
                    LayoutIdentity::projected(&root.instance, root.context, id.bytes(), epoch)?;
                Schema::validate_layout(&identity, fields.as_slice(), grant)?;
                (id, Shape::Relation { names, fields })
            }
        };
        objects
            .try_push_owned(Descriptor {
                id,
                name,
                creation_epoch: epoch,
                shape,
            })
            .map_err(|_| crate::overflow())?;
        permit.validate_current()?;
        Ok(PreparedCreate {
            root: CatalogRoot {
                instance: root.instance.project_same_instance(),
                context: root.context,
                epoch,
                objects,
            },
            id,
            expected_epoch,
            expected_frontier: current_frontier,
            writer: (permit.generation(), permit.child_sequence()),
        })
    }
}
impl<'p, 'a> PreparedCreate<'p, 'a> {
    /// Explicit disposal of this uninstalled candidate. Does not rewind the
    /// owning allocator or reverse any committed publication.
    pub fn release_checked(self) -> Result<()> {
        self.root.release_checked()
    }
    pub fn id(&self) -> ObjectId {
        self.id
    }
    pub fn expected_epoch(&self) -> u64 {
        self.expected_epoch
    }
    pub fn expected_frontier(&self) -> u64 {
        self.expected_frontier
    }
    pub fn successor_epoch(&self) -> u64 {
        self.root.epoch
    }
    /// Borrow only the newly prepared descriptor for this exact writer.
    /// The frontier is the coordinator's independently checked current cut,
    /// not an authoritative claim created by this metadata projection.
    pub fn descriptor_for_writer<'r>(
        &'r self,
        permit: &OperationPermit<'_, 'a>,
        current: &CatalogRoot<'p, 'a>,
        frontier: u64,
        grant: &mut RequestGrant<'a>,
    ) -> Result<crate::DescriptorView<'r, 'p, 'a>> {
        if !matches!(permit.phase(), PortPhase::Write | PortPhase::Commit)
            || self.writer != (permit.generation(), permit.child_sequence())
            || frontier != self.expected_frontier
            || !self.root.instance.same_instance(&current.instance)
            || self.root.context != current.context
            || !self.root.objects.same_ledger(grant)
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        if permit.phase() == PortPhase::Commit {
            current.validate_maintenance(permit, self.expected_epoch, grant)?;
        } else {
            current.validate_lookup(permit, self.expected_epoch, grant)?;
        }
        grant.consume_work(1)?;
        let descriptor = self
            .root
            .objects
            .as_slice()
            .last()
            .filter(|d| d.id == self.id && d.creation_epoch == self.root.epoch)
            .ok_or_else(|| crate::error(ErrorCode::Corrupt))?;
        Ok(crate::DescriptorView {
            instance: &self.root.instance,
            context: self.root.context,
            descriptor,
            epoch: self.root.epoch,
        })
    }
    /// Transfers only prepared metadata to the coordinator, never a public
    /// success. The coordinator checks current permit before entering its gate.
    pub fn into_unpublished_root(
        self,
        permit: &OperationPermit<'_, 'a>,
        current: &CatalogRoot<'p, 'a>,
        frontier: u64,
    ) -> Result<CatalogRoot<'p, 'a>> {
        // Check original creator/instance first, before the current epoch.
        // Consuming refusal disposes only the unpublished candidate; a failure
        // to settle that exact data fences the owner instead of pretending cleanup.
        let validated = if permit.phase() == PortPhase::Commit
            && self.writer == (permit.generation(), permit.child_sequence())
            && frontier == self.expected_frontier
            && self.root.instance.same_instance(&current.instance)
            && self.root.context == current.context
        {
            current.check(permit, self.expected_epoch, PortPhase::Commit)
        } else {
            Err(crate::error(ErrorCode::Denied))
        };
        if let Err(err) = validated {
            self.release_checked()?;
            return Err(err);
        }
        Ok(self.root)
    }
}

/// Durable owner binding projected onto the original host root. It is not an
/// allocator or a verified durable catalog; H and current cut remain owner
/// observations. No volatile allocator/rollbackable root can create this.
#[cfg(feature = "d1c-id1")]
pub struct DurableCatalogScope<'h, 'a> {
    identity: InstanceIdentity<'h, 'a>,
    store: samueldb_core::database_id::StoreId,
    scope: samueldb_core::context::DurableScope,
    provider: [u8; 32],
    generation: u64,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurableCatalogScope<'h, 'a> {
    pub fn from_open(
        permit: &samueldb_core::context::DurableOpenPermit<'_, 'a>,
        host: &samueldb_core::database_id::HostRootIdentity<'h, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !permit.same_ledger(grant) {
            return Err(crate::error(ErrorCode::Denied));
        }
        grant.consume_work(1)?;
        Ok(Self {
            identity: permit.identity().instance().project_to_host(host)?,
            store: permit.identity().store_id(),
            scope: permit.scope(),
            provider: permit.identity().provider(),
            generation: permit.identity().generation(),
        })
    }
    fn project(&self) -> Self {
        Self {
            identity: self.identity.project_same_instance(),
            store: self.store,
            scope: self.scope,
            provider: self.provider,
            generation: self.generation,
        }
    }
    pub fn revalidate(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        attempt.validate_current()?;
        if !self.identity.same_instance(attempt.identity().instance())
            || self.store != attempt.identity().store_id()
            || self.scope != attempt.scope()
            || self.provider != attempt.identity().provider()
            || self.generation != attempt.identity().generation()
            || !attempt.same_ledger(g)
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        Ok(())
    }
}

/// One current immutable descriptor name/ID at the captured cut, supplied by
/// the qualified transaction owner only after proving complete inventory.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub struct DurableCommittedName<'v> {
    pub id: [u8; 16],
    pub name: &'v str,
    pub creation_epoch: u64,
}
#[cfg(feature = "d1c-id1")]
pub struct DurableCreateBasis<'v> {
    pub expected_epoch: u64,
    pub current_epoch: u64,
    pub current_frontier: u64,
    pub allocation_h: u128,
    pub stage_empty: bool,
    /// Independently established complete current committed descriptor list.
    /// Missing coverage must not be converted to a name-absence observation.
    pub committed: &'v [DurableCommittedName<'v>],
    pub complete_inventory: bool,
}

/// Exact immutable private create shape. It retains original scoped request
/// identity and charged field names, not a durable burn or public descriptor.
#[cfg(feature = "d1c-id1")]
pub struct DurablePreparedField<'a> {
    name: CheckedText<'a>,
    spec: FieldSpec,
}
#[cfg(feature = "d1c-id1")]
impl DurablePreparedField<'_> {
    pub fn name_bytes(&self) -> &[u8] {
        self.name.as_bytes()
    }
    pub const fn spec(&self) -> FieldSpec {
        self.spec
    }
}
#[cfg(feature = "d1c-id1")]
pub enum DurablePreparedShape<'a> {
    Relation(samueldb_core::ChargedBuffer<'a, Vec<DurablePreparedField<'a>>>),
    Kv {
        key: samueldb_types::DeclaredType,
        value: samueldb_types::DeclaredType,
    },
}
#[cfg(feature = "d1c-id1")]
pub struct DurablePreparedCreate<'h, 'a> {
    binding: DurableCatalogScope<'h, 'a>,
    child: u64,
    dispatch: u64,
    stage_phase: samueldb_core::context::DurablePhase,
    window: u64,
    key: samueldb_types::CheckedBytes<'a>,
    digest: [u8; 32],
    name: CheckedText<'a>,
    shape: DurablePreparedShape<'a>,
    id: crate::Id1Candidate,
    prior_h: u128,
    prior_frontier: u64,
    prior_epoch: u64,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurableCatalogScope<'h, 'a> {
    pub fn prepare_id1_create(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        creation: &CreationSpec<'_>,
        basis: DurableCreateBasis<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<DurablePreparedCreate<'h, 'a>> {
        use samueldb_core::context::DurablePhase;
        self.revalidate(attempt, grant)?;
        let original = attempt
            .original()
            .ok_or_else(|| crate::error(ErrorCode::Denied))?;
        if !matches!(attempt.phase(), DurablePhase::Stage | DurablePhase::Write)
            || original.kind() != "d1c.create"
            || original.store_id() != self.store
            || original.scope() != self.scope
            || !basis.stage_empty
            || !basis.complete_inventory
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        version::successor(
            basis.current_epoch,
            basis.expected_epoch,
            basis.current_frontier,
        )?;
        if basis.current_epoch > basis.current_frontier {
            return Err(crate::error(ErrorCode::Corrupt));
        }
        let mut extent = crate::units(creation.name().len())?
            .checked_add(crate::units(original.key().len())?)
            .ok_or_else(crate::overflow)?;
        if let CreationSpec::Relation { fields, .. } = creation {
            grant.consume_work(crate::units(fields.len())?)?;
            for field in *fields {
                attempt.validate_current()?;
                extent = extent
                    .checked_add(crate::units(field.name().len())?)
                    .ok_or_else(crate::overflow)?;
            }
        }
        grant.check_input_bytes(extent)?;
        crate::namespace::validate(creation.name(), grant)?;
        // Full independent current committed inventory: only exact names and
        // logical IDs already installed at this cut are considered.
        for (i, item) in basis.committed.iter().enumerate() {
            attempt.validate_current()?;
            grant.consume_work(1)?;
            let id = u128::from_be_bytes(item.id);
            if id < 2
                || id > basis.allocation_h
                || item.creation_epoch == 0
                || item.creation_epoch > basis.current_epoch
            {
                return Err(crate::error(ErrorCode::Corrupt));
            }
            crate::namespace::validate(item.name, grant)?;
            if crate::namespace::matches(item.name.as_bytes(), creation.name().as_bytes(), grant)? {
                return Err(crate::error(ErrorCode::Constraint));
            }
            for previous in &basis.committed[..i] {
                attempt.validate_current()?;
                grant.consume_work(1)?;
                if previous.id == item.id
                    || crate::namespace::matches(
                        previous.name.as_bytes(),
                        item.name.as_bytes(),
                        grant,
                    )?
                {
                    return Err(crate::error(ErrorCode::Corrupt));
                }
            }
        }
        let shape = match creation {
            CreationSpec::Relation { name, fields } => {
                samueldb_schema::RelationSpec::check_input_extent(fields, name.len(), grant)?;
                crate::namespace::validate(name, grant)?;
                let spec = samueldb_schema::RelationSpec::validate(fields, grant)?;
                let mut out = grant.try_retained_vector(crate::units(spec.fields().len())?)?;
                for (index, field) in spec.fields().iter().enumerate() {
                    attempt.validate_current()?;
                    grant.consume_work(1)?;
                    let field_id = u128::try_from(index)
                        .map_err(|_| crate::overflow())?
                        .checked_add(1)
                        .ok_or_else(crate::overflow)?;
                    let owned = DurablePreparedField {
                        name: CheckedText::from_str(field.name(), grant)?,
                        spec: FieldSpec::projected(
                            field_id.to_be_bytes(),
                            field.declared(),
                            field.nullable(),
                            field.primary(),
                        )?,
                    };
                    if let Err(field) = out.try_push_owned(owned) {
                        field.name.release_checked()?;
                        return Err(crate::overflow());
                    }
                }
                DurablePreparedShape::Relation(out)
            }
            CreationSpec::Kv { name, key, value } => {
                crate::namespace::validate(name, grant)?;
                if !key.supports_key() {
                    return Err(crate::error(ErrorCode::Unsupported));
                }
                DurablePreparedShape::Kv {
                    key: *key,
                    value: *value,
                }
            }
        };
        // Compute checked private candidate only after exact declaration
        // validation. No persistent high-water changes on any refusal.
        let id = crate::plan_id1_candidate(basis.allocation_h)?;
        let key = samueldb_types::CheckedBytes::from_bytes(original.key(), grant)?;
        let name = CheckedText::from_str(creation.name(), grant)?;
        self.revalidate(attempt, grant)?;
        Ok(DurablePreparedCreate {
            binding: self.project(),
            child: attempt.sequence(),
            dispatch: attempt.dispatch_sequence(),
            stage_phase: attempt.phase(),
            window: original.window(),
            key,
            digest: original.digest(),
            name,
            shape,
            id,
            prior_h: basis.allocation_h,
            prior_frontier: basis.current_frontier,
            prior_epoch: basis.current_epoch,
        })
    }
}
/// Read-only canonical descriptor inputs obtained from a current private
/// create. The wire codec is owned by Encoding, not Catalog. No constructor
/// accepts raw bytes or grants a public ObjectID or committed descriptor.
#[cfg(feature = "d1c-id1")]
pub struct DurableDescriptorProjection<'p, 'a> {
    candidate: [u8; 16],
    epoch: u64,
    name: &'p [u8],
    shape: &'p DurablePreparedShape<'a>,
    primary: Option<[u8; 16]>,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> DurableDescriptorProjection<'p, 'a> {
    pub const fn candidate_id(&self) -> [u8; 16] {
        self.candidate
    }
    pub const fn epoch(&self) -> u64 {
        self.epoch
    }
    pub const fn name_bytes(&self) -> &'p [u8] {
        self.name
    }
    pub const fn shape(&self) -> &'p DurablePreparedShape<'a> {
        self.shape
    }
    pub const fn primary_field(&self) -> Option<[u8; 16]> {
        self.primary
    }
    pub const fn kind_code(&self) -> u64 {
        match self.shape {
            DurablePreparedShape::Relation(_) => 1,
            DurablePreparedShape::Kv { .. } => 2,
        }
    }
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurablePreparedCreate<'h, 'a> {
    /// Expose exact ordered descriptor inputs while the original Stage/Write
    /// attempt is current. Epoch is the *successor*, not the prior cut.
    /// Relation field IDs retain creation order, and primary is separately
    /// projected by exact identity. A KV shape has no primary field.
    pub fn descriptor_projection<'p>(
        &'p self,
        attempt: &'p samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<DurableDescriptorProjection<'p, 'a>> {
        use samueldb_core::context::DurablePhase;
        self.revalidate_original(attempt, g)?;
        if !matches!(attempt.phase(), DurablePhase::Stage | DurablePhase::Write) {
            return Err(crate::error(ErrorCode::Denied));
        }
        let epoch = self
            .prior_epoch
            .checked_add(1)
            .ok_or_else(crate::overflow)?;
        let primary = match &self.shape {
            DurablePreparedShape::Relation(fields) => {
                let mut primary = None;
                for (ordinal, field) in fields.as_slice().iter().enumerate() {
                    attempt.validate_current()?;
                    g.consume_work(1)?;
                    let expected = u128::try_from(ordinal)
                        .map_err(|_| crate::overflow())?
                        .checked_add(1)
                        .ok_or_else(crate::overflow)?
                        .to_be_bytes();
                    let spec = field.spec();
                    if spec.field_id() != expected || !field.name.same_ledger(g) {
                        return Err(crate::error(ErrorCode::Corrupt));
                    }
                    if spec.primary() {
                        if primary.is_some() || spec.nullable() || !spec.declared().supports_key() {
                            return Err(crate::error(ErrorCode::Corrupt));
                        }
                        primary = Some(expected);
                    }
                }
                Some(primary.ok_or_else(|| crate::error(ErrorCode::Corrupt))?)
            }
            DurablePreparedShape::Kv { key, .. } => {
                if !key.supports_key() {
                    return Err(crate::error(ErrorCode::Corrupt));
                }
                None
            }
        };
        self.revalidate_original(attempt, g)?;
        Ok(DurableDescriptorProjection {
            candidate: self.candidate_id(),
            epoch,
            name: self.name_bytes(),
            shape: &self.shape,
            primary,
        })
    }
    pub fn candidate_id(&self) -> [u8; 16] {
        self.id.bytes()
    }
    pub fn name_bytes(&self) -> &[u8] {
        self.name.as_bytes()
    }
    pub fn shape(&self) -> &DurablePreparedShape<'a> {
        &self.shape
    }
    pub const fn prior_h(&self) -> u128 {
        self.prior_h
    }
    pub const fn prior_frontier(&self) -> u64 {
        self.prior_frontier
    }
    pub const fn prior_epoch(&self) -> u64 {
        self.prior_epoch
    }
    pub const fn original_digest(&self) -> [u8; 32] {
        self.digest
    }
    pub const fn original_window(&self) -> u64 {
        self.window
    }
    pub fn original_key(&self) -> &[u8] {
        self.key.as_bytes()
    }
    pub fn revalidate_original(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if self.child != attempt.sequence()
            || self.dispatch != attempt.dispatch_sequence()
            || self.stage_phase != attempt.phase()
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.check_original_key(attempt, g)
    }

    /// Private coordinator handoff to a later original operation invocation.
    /// Exact original identity is necessary but not proof of an active stage
    /// token, a burned reservation, or a durable terminal. The coordinator
    /// alone retains and checks those independent owner observations.
    pub fn revalidate_for_original(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        use samueldb_core::context::DurablePhase;
        if !matches!(
            attempt.phase(),
            DurablePhase::Reserve | DurablePhase::Commit | DurablePhase::Write
        ) || attempt.sequence() < self.child
            || (attempt.sequence() == self.child && attempt.dispatch_sequence() <= self.dispatch)
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.check_original_key(attempt, g)
    }

    fn check_original_key(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.binding.revalidate(attempt, g)?;
        let o = attempt
            .original()
            .ok_or_else(|| crate::error(ErrorCode::Denied))?;
        if !self.key.same_ledger(g)
            || !self.name.same_ledger(g)
            || o.kind() != "d1c.create"
            || o.store_id() != self.binding.store
            || o.scope() != self.binding.scope
            || o.digest() != self.digest
            || o.window() != self.window
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        if !crate::namespace::matches(self.original_key(), o.key(), g)? {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.binding.revalidate(attempt, g)
    }
    /// Preserve every original nested charge on uncertain coordinator custody.
    pub fn retain_unresolved(&mut self) {
        self.key.retain_unresolved();
        self.name.retain_unresolved();
        if let DurablePreparedShape::Relation(fields) = &mut self.shape {
            for field in fields.as_mut_slice() {
                field.name.retain_unresolved();
            }
            fields.retain_unresolved();
        }
    }
    pub fn release_checked(self) -> Result<()> {
        let Self {
            key, name, shape, ..
        } = self;
        let mut status = key.release_checked().and(name.release_checked());
        if let DurablePreparedShape::Relation(mut fields) = shape {
            while let Some(field) = fields.swap_remove_owned(0) {
                status = status.and(field.name.release_checked());
            }
            status = status.and(fields.release_checked());
        }
        status
    }
}

/// Owner-local private immutable descriptor history, for the closed-create
/// synthetic lane only. Every accepted candidate is retained; old cuts do
/// not observe later candidates. It is not a recovered store, a durable
/// installed root, a logical ID issuer, or a user-facing read authority.
#[cfg(feature = "d1c-id1")]
pub struct DurableCatalogCandidate<'h, 'a> {
    binding: DurableCatalogScope<'h, 'a>,
    entries: samueldb_core::ChargedBuffer<'a, Vec<DurablePreparedCreate<'h, 'a>>>,
    frontier: u64,
    epoch: u64,
    high_water: u128,
    // Negative-only fence, independent of any resource-ledger observation.
    unresolved: bool,
}
/// Immutable borrowed historical candidate, not a committed descriptor.
#[cfg(feature = "d1c-id1")]
pub struct DurableHistoricalCandidate<'v, 'h, 'a> {
    prepared: &'v DurablePreparedCreate<'h, 'a>,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurableHistoricalCandidate<'_, 'h, 'a> {
    pub fn validate_private(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        self.prepared.binding.revalidate(attempt, g)?;
        if !self.prepared.name.same_ledger(g) {
            return Err(crate::error(ErrorCode::Denied));
        }
        Ok(())
    }
    pub fn candidate_id(&self) -> [u8; 16] {
        self.prepared.candidate_id()
    }
    pub fn name_bytes(&self) -> &[u8] {
        self.prepared.name_bytes()
    }
    pub fn shape(&self) -> &DurablePreparedShape<'a> {
        self.prepared.shape()
    }
    pub fn candidate_position(&self) -> u64 {
        // Every stored result was preflighted with checked successor.
        self.prepared.prior_frontier + 1
    }
    pub fn candidate_epoch(&self) -> u64 {
        self.prepared.prior_epoch + 1
    }
}

/// Prepaid exclusive private append token. No allocation, I/O, or destructor
/// runs on the successful private installation. The token itself is not a
/// terminal proof; coordinator must verify actual owner terminal and exact
/// current private root before exposing any separately qualified result.
#[cfg(feature = "d1c-id1")]
pub struct DurableCatalogAppend<'r, 'h, 'a> {
    root: &'r mut DurableCatalogCandidate<'h, 'a>,
    prepared: DurablePreparedCreate<'h, 'a>,
    frontier: u64,
    epoch: u64,
    high_water: u128,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurableCatalogAppend<'_, 'h, 'a> {
    pub fn candidate_id(&self) -> [u8; 16] {
        self.prepared.candidate_id()
    }
    pub fn into_prepared(self) -> DurablePreparedCreate<'h, 'a> {
        self.prepared
    }
    pub fn discard_before_submission(self) -> DurablePreparedCreate<'h, 'a> {
        self.prepared
    }
    /// Apply only the inert planned candidate. If its previously reserved
    /// physical slot somehow cannot accept it, return exact original custody
    /// with no coordinate change. Neither branch reports a logical commit.
    #[allow(clippy::result_large_err)] // Preserve exact prepaid ownership, no Box allocation.
    pub fn install_private(self) -> core::result::Result<(), DurablePreparedCreate<'h, 'a>> {
        if self.root.unresolved {
            return Err(self.prepared);
        }
        self.root.entries.try_push_owned(self.prepared)?;
        self.root.frontier = self.frontier;
        self.root.epoch = self.epoch;
        self.root.high_water = self.high_water;
        Ok(())
    }
}

#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurableCatalogCandidate<'h, 'a> {
    /// Deliberately only an inert genesis candidate, never recovered authority.
    pub fn empty_private(
        scope: &DurableCatalogScope<'h, 'a>,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        capacity: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        scope.revalidate(attempt, g)?;
        Ok(Self {
            binding: scope.project(),
            entries: g.try_retained_vector(capacity)?,
            frontier: 0,
            epoch: 0,
            high_water: 1,
            unresolved: false,
        })
    }
    /// Closed-create planned F/E/H; no reservation or commit evidence.
    /// Check exact owner scope and ledger without granting publication.
    pub fn validate_private(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if self.unresolved {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.binding.revalidate(attempt, g)?;
        if !self.entries.same_ledger(g) {
            return Err(crate::error(ErrorCode::Denied));
        }
        Ok(())
    }
    /// Match original private installed inventory to cleanup-only owner
    /// identity and exact last creation. Does not issue a cleanup permit,
    /// authorize writing, disclose a descriptor, or prove physical drainage.
    pub fn validate_retirement_owner(
        &self,
        cleanup: &samueldb_core::context::DurableCleanupPermit<'_, 'a>,
        original: samueldb_core::context::OriginalOperation<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let id = cleanup.identity();
        let last = self
            .entries
            .as_slice()
            .last()
            .ok_or_else(|| crate::error(ErrorCode::Denied))?;
        if self.unresolved
            || !self.binding.identity.same_instance(id.instance())
            || self.binding.store != id.store_id()
            || self.binding.scope != cleanup.scope()
            || self.binding.provider != id.provider()
            || self.binding.generation != id.generation()
            || !self.entries.same_ledger(g)
            || !last.key.same_ledger(g)
            || original.store_id() != self.binding.store
            || original.scope() != self.binding.scope
            || original.kind() != "d1c.create"
            || original.window() != last.window
            || original.digest() != last.digest
            || last.prior_frontier.checked_add(1) != Some(self.frontier)
            || last.prior_epoch.checked_add(1) != Some(self.epoch)
            || u128::from_be_bytes(last.candidate_id()) != self.high_water
            || !crate::namespace::matches(last.original_key(), original.key(), g)?
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        Ok(())
    }

    /// Project inert exact original root/lease identity only after the full
    /// private inventory cleanup comparison; does not retain Catalog state
    /// or grant any serving/settlement authority.
    pub fn retirement_identity(
        &self,
        cleanup: &samueldb_core::context::DurableCleanupPermit<'_, 'a>,
        original: samueldb_core::context::OriginalOperation<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<InstanceIdentity<'h, 'a>> {
        self.validate_retirement_owner(cleanup, original, g)?;
        Ok(self.binding.identity.project_same_instance())
    }

    /// Exact current capacity preflight for the coordinator before physical
    /// reservation; the actual append still checks the prepaid slot.
    pub fn validate_append_capacity(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        self.validate_private(attempt, g)?;
        if self.entries.as_slice().len() >= self.entries.capacity() {
            return Err(crate::error(ErrorCode::ResourceExhausted));
        }
        Ok(())
    }
    /// Exact scoped candidate inventory for the next create. These names are
    /// borrowed from all retained candidate entries, not caller-provided
    /// names or independently qualified durable committed evidence.
    pub fn committed_names<'v>(
        &'v self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<samueldb_core::ChargedBuffer<'a, Vec<DurableCommittedName<'v>>>> {
        self.validate_private(attempt, g)?;
        let mut result = g.try_retained_vector(crate::units(self.entries.as_slice().len())?)?;
        let checked = (|| -> Result<()> {
            for entry in self.entries.as_slice() {
                attempt.validate_current()?;
                g.consume_work(1)?;
                let name = entry.name.as_str(g)?;
                result.try_push(DurableCommittedName {
                    id: entry.candidate_id(),
                    name,
                    creation_epoch: entry
                        .prior_epoch
                        .checked_add(1)
                        .ok_or_else(crate::overflow)?,
                })?;
            }
            self.validate_private(attempt, g)?;
            Ok(())
        })();
        if let Err(e) = checked {
            result.release_checked()?;
            return Err(e);
        }
        Ok(result)
    }
    pub const fn coordinates(&self) -> (u64, u64, u128) {
        (self.frontier, self.epoch, self.high_water)
    }
    /// Preflight once under the actual current original operation, before any
    /// durable submission. This narrow model has no allocation holes, row
    /// effects, or imported history: those must refuse until reconciled.
    #[allow(clippy::result_large_err)] // Return charged original on refusal; no boxed allocation.
    pub fn prepare_append<'r>(
        &'r mut self,
        prepared: DurablePreparedCreate<'h, 'a>,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<
        DurableCatalogAppend<'r, 'h, 'a>,
        (samueldb_error::G1vError, DurablePreparedCreate<'h, 'a>),
    > {
        let check = (|| -> Result<(u64, u64, u128)> {
            self.validate_private(attempt, g)?;
            if prepared.child == attempt.sequence()
                && prepared.dispatch == attempt.dispatch_sequence()
            {
                prepared.revalidate_original(attempt, g)?;
            } else {
                prepared.revalidate_for_original(attempt, g)?;
            }
            if (
                prepared.prior_frontier,
                prepared.prior_epoch,
                prepared.prior_h,
            ) != self.coordinates()
            {
                return Err(crate::error(ErrorCode::Serialization));
            }
            if self.entries.as_slice().len() >= self.entries.capacity() {
                return Err(crate::error(ErrorCode::ResourceExhausted));
            }
            let frontier = self.frontier.checked_add(1).ok_or_else(crate::overflow)?;
            let epoch = self.epoch.checked_add(1).ok_or_else(crate::overflow)?;
            let h = self.high_water.checked_add(1).ok_or_else(crate::overflow)?;
            if prepared.candidate_id() != h.to_be_bytes() {
                return Err(crate::error(ErrorCode::Corrupt));
            }
            for old in self.entries.as_slice() {
                attempt.validate_current()?;
                g.consume_work(1)?;
                if old.candidate_id() == prepared.candidate_id()
                    || namespace_bytes_equal(old.name_bytes(), prepared.name_bytes(), g)?
                    || (old.original_window() == prepared.original_window()
                        && namespace_bytes_equal(old.original_key(), prepared.original_key(), g)?)
                {
                    return Err(crate::error(ErrorCode::Constraint));
                }
            }
            self.binding.revalidate(attempt, g)?;
            Ok((frontier, epoch, h))
        })();
        match check {
            Ok((frontier, epoch, high_water)) => Ok(DurableCatalogAppend {
                root: self,
                prepared,
                frontier,
                epoch,
                high_water,
            }),
            Err(e) => Err((e, prepared)),
        }
    }
    /// Historical private candidate at a checked exact synthetic position;
    /// no durable history or actual read permission is inferred.
    pub fn candidate_at<'v>(
        &'v self,
        attempt: &'v samueldb_core::context::DurableAttempt<'_, 'a>,
        cut: u64,
        id: [u8; 16],
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<DurableHistoricalCandidate<'v, 'h, 'a>>> {
        self.candidate_at_checked(attempt, cut, id, g, None)
    }
    /// Same exact scoped private lookup, with cancellation checkpoints before,
    /// during and after the retained descriptor walk. No public read authority.
    pub fn candidate_at_with_cancel<'v>(
        &'v self,
        attempt: &'v samueldb_core::context::DurableAttempt<'_, 'a>,
        cut: u64,
        id: [u8; 16],
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<Option<DurableHistoricalCandidate<'v, 'h, 'a>>> {
        self.candidate_at_checked(attempt, cut, id, g, Some(cancel))
    }
    fn candidate_at_checked<'v>(
        &'v self,
        attempt: &'v samueldb_core::context::DurableAttempt<'_, 'a>,
        cut: u64,
        id: [u8; 16],
        g: &mut RequestGrant<'a>,
        cancel: Option<&core::sync::atomic::AtomicBool>,
    ) -> Result<Option<DurableHistoricalCandidate<'v, 'h, 'a>>> {
        let current = |g: &RequestGrant<'a>| -> Result<()> {
            if cancel.is_some_and(|c| c.load(core::sync::atomic::Ordering::Acquire)) {
                return Err(crate::error(ErrorCode::Cancelled));
            }
            self.validate_private(attempt, g)
        };
        current(g)?;
        if cut > self.frontier || u128::from_be_bytes(id) < 2 {
            return Err(crate::error(ErrorCode::Denied));
        }
        let mut found = None;
        for entry in self.entries.as_slice() {
            current(g)?;
            g.consume_work(1)?;
            if entry.prior_frontier < cut && entry.candidate_id() == id {
                if found.is_some() {
                    return Err(crate::error(ErrorCode::Corrupt));
                }
                found = Some(DurableHistoricalCandidate { prepared: entry });
            }
        }
        current(g)?;
        Ok(found)
    }
    /// Fence the original candidate inventory and all nested retained charges.
    pub fn retain_unresolved(&mut self) {
        self.unresolved = true;
        for entry in self.entries.as_mut_slice() {
            entry.retain_unresolved();
        }
        self.entries.retain_unresolved();
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut status = Ok(());
        while let Some(entry) = self.entries.swap_remove_owned(0) {
            let settled = entry.release_checked();
            if status.is_ok() {
                status = settled;
            }
        }
        status.and(self.entries.release_checked())
    }
}
#[cfg(feature = "d1c-id1")]
fn namespace_bytes_equal(a: &[u8], b: &[u8], g: &mut RequestGrant<'_>) -> Result<bool> {
    crate::namespace::matches(a, b, g)
}

/// Neutral owner projection of one independently replayed descriptor field.
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct RecoveredPrivateFieldInput<'v> {
    pub name: &'v str,
    pub spec: FieldSpec,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub enum RecoveredPrivateShapeInput<'v> {
    Relation(&'v [RecoveredPrivateFieldInput<'v>]),
    Kv {
        key: samueldb_types::DeclaredType,
        value: samueldb_types::DeclaredType,
    },
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct RecoveredPrivateDescriptorInput<'v> {
    pub object: [u8; 16],
    pub position: u64,
    pub epoch: u64,
    pub transaction: [u8; 16],
    pub digest: [u8; 32],
    pub key: &'v [u8],
    pub name: &'v str,
    pub bytes: &'v [u8],
    pub shape: RecoveredPrivateShapeInput<'v>,
}
/// Private fixed descriptor owner. Input is a neutral projection from the
/// trusted Transaction replay owner; it never independently proves WAL or policy.
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct RecoveredPrivateDescriptor<'a> {
    object: [u8; 16],
    position: u64,
    epoch: u64,
    transaction: [u8; 16],
    digest: [u8; 32],
    key: samueldb_core::ChargedBuffer<'a, Vec<u8>>,
    name: CheckedText<'a>,
    bytes: samueldb_core::ChargedBuffer<'a, Vec<u8>>,
    shape: DurablePreparedShape<'a>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'a> RecoveredPrivateDescriptor<'a> {
    pub fn object(&self) -> [u8; 16] {
        self.object
    }
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub fn transaction(&self) -> [u8; 16] {
        self.transaction
    }
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn key(&self) -> &[u8] {
        self.key.as_slice()
    }
    pub fn name_bytes(&self) -> &[u8] {
        self.name.as_bytes()
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub fn shape(&self) -> &DurablePreparedShape<'a> {
        &self.shape
    }
    fn release_checked(self) -> Result<()> {
        let mut status = self
            .key
            .release_checked()
            .and(self.name.release_checked())
            .and(self.bytes.release_checked());
        if let DurablePreparedShape::Relation(mut fields) = self.shape {
            while let Some(field) = fields.swap_remove_owned(0) {
                status = status.and(field.name.release_checked());
            }
            status = status.and(fields.release_checked());
        }
        status
    }
}
/// Recovery-only builder retains no ordinary create or writer capability.
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct RecoveredPrivateCatalog<'h, 'a> {
    identity: InstanceIdentity<'h, 'a>,
    provider: [u8; 32],
    generation: u64,
    settlement: [u8; 16],
    child: u64,
    terminal: samueldb_core::PrivateDispatchCommitCoordinates,
    coordinates: (u64, u64, u128),
    entries: samueldb_core::ChargedBuffer<'a, Vec<RecoveredPrivateDescriptor<'a>>>,
    complete: bool,
    unresolved: bool,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn recovery_bytes<'a>(
    input: &[u8],
    g: &mut RequestGrant<'a>,
) -> Result<samueldb_core::ChargedBuffer<'a, Vec<u8>>> {
    let len = crate::units(input.len())?;
    g.check_input_bytes(len)?;
    let mut out = g.try_retained_vector(len)?;
    let copied = (|| {
        for chunk in input.chunks(64) {
            g.consume_work(crate::units(chunk.len())?)?;
            for &b in chunk {
                out.try_push(b)?;
            }
        }
        Ok(())
    })();
    if let Err(e) = copied {
        out.release_checked()?;
        return Err(e);
    }
    Ok(out)
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'h, 'a> RecoveredPrivateCatalog<'h, 'a> {
    /// Static owner must supply a complete actual typed census, not a
    /// prospective descriptor or caller-selected list.
    pub fn begin_recovery(
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        identity: &InstanceIdentity<'h, 'a>,
        coordinates: (u64, u64, u128),
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        p.validate_current()?;
        let (f, e, h) = coordinates;
        if p.phase() != samueldb_core::PrivatePostStagePhase::Recovery
            || !p.same_ledger(g)
            || !identity.same_instance(p.identity().instance())
            || f != p.terminal().position
            || e == 0
            || e != p.prior_terminal().position
            || e.checked_add(1) != Some(f)
            || u128::from(e).checked_add(1) != Some(h)
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        Ok(Self {
            identity: identity.project_same_instance(),
            provider: p.identity().provider(),
            generation: p.identity().generation(),
            settlement: p.settlement_id(),
            child: p.child_sequence(),
            terminal: p.terminal(),
            coordinates,
            entries: g.try_retained_vector(e)?,
            complete: false,
            unresolved: false,
        })
    }
    fn validate_scope(
        &self,
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        p.validate_current()?;
        if self.unresolved
            || !p.same_ledger(g)
            || !self.entries.same_ledger(g)
            || !self.identity.same_instance(p.identity().instance())
            || self.provider != p.identity().provider()
            || self.generation != p.identity().generation()
            || self.settlement != p.settlement_id()
            || self.child != p.child_sequence()
            || self.terminal != p.terminal()
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        Ok(())
    }
    pub fn push_replayed(
        &mut self,
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        input: RecoveredPrivateDescriptorInput<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.validate_scope(p, g)?;
        let position = crate::units(self.entries.as_slice().len())?
            .checked_add(1)
            .ok_or_else(crate::overflow)?;
        if self.complete
            || p.phase() != samueldb_core::PrivatePostStagePhase::Recovery
            || input.position != position
            || input.epoch != position
            || position > self.coordinates.1
            || u128::from_be_bytes(input.object) != u128::from(position) + 1
            || input.transaction == [0; 16]
            || input.bytes.is_empty()
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        crate::namespace::validate(input.name, g)?;
        for old in self.entries.as_slice() {
            if crate::namespace::matches(old.name_bytes(), input.name.as_bytes(), g)?
                || old.transaction == input.transaction
            {
                return Err(crate::error(ErrorCode::Corrupt));
            }
        }
        let key = recovery_bytes(input.key, g)?;
        let name = match CheckedText::from_str(input.name, g) {
            Ok(v) => v,
            Err(e) => {
                key.release_checked()?;
                return Err(e);
            }
        };
        let bytes = match recovery_bytes(input.bytes, g) {
            Ok(v) => v,
            Err(e) => {
                key.release_checked().and(name.release_checked())?;
                return Err(e);
            }
        };
        let shape = (|| match input.shape {
            RecoveredPrivateShapeInput::Kv { key, value } => {
                if key.supports_key() {
                    Ok(DurablePreparedShape::Kv { key, value })
                } else {
                    Err(crate::error(ErrorCode::Corrupt))
                }
            }
            RecoveredPrivateShapeInput::Relation(fields) => {
                let mut out =
                    g.try_retained_vector::<DurablePreparedField<'a>>(crate::units(fields.len())?)?;
                let build = (|| {
                    let mut primary = 0u64;
                    for (i, field) in fields.iter().enumerate() {
                        g.consume_work(1)?;
                        let id = u128::try_from(i)
                            .map_err(|_| crate::overflow())?
                            .checked_add(1)
                            .ok_or_else(crate::overflow)?;
                        if field.spec.field_id() != id.to_be_bytes() {
                            return Err(crate::error(ErrorCode::Corrupt));
                        }
                        crate::namespace::validate(field.name, g)?;
                        for f in out.as_slice() {
                            if crate::namespace::matches(
                                f.name.as_bytes(),
                                field.name.as_bytes(),
                                g,
                            )? {
                                return Err(crate::error(ErrorCode::Corrupt));
                            }
                        }
                        if field.spec.primary() {
                            primary = primary.checked_add(1).ok_or_else(crate::overflow)?;
                        }
                        let item = DurablePreparedField {
                            name: CheckedText::from_str(field.name, g)?,
                            spec: field.spec,
                        };
                        if let Err(item) = out.try_push_owned(item) {
                            item.name.release_checked()?;
                            return Err(crate::overflow());
                        }
                    }
                    if primary != 1 {
                        return Err(crate::error(ErrorCode::Corrupt));
                    }
                    Ok(())
                })();
                if let Err(e) = build {
                    let mut status = Ok(());
                    while let Some(item) = out.swap_remove_owned(0) {
                        status = status.and(item.name.release_checked())
                    }
                    status.and(out.release_checked())?;
                    return Err(e);
                }
                Ok(DurablePreparedShape::Relation(out))
            }
        })();
        let shape = match shape {
            Ok(v) => v,
            Err(e) => {
                key.release_checked()
                    .and(name.release_checked())
                    .and(bytes.release_checked())?;
                return Err(e);
            }
        };
        let descriptor = RecoveredPrivateDescriptor {
            object: input.object,
            position,
            epoch: input.epoch,
            transaction: input.transaction,
            digest: input.digest,
            key,
            name,
            bytes,
            shape,
        };
        if let Err(e) = p.validate_current() {
            descriptor.release_checked()?;
            return Err(e);
        }
        if let Err(item) = self.entries.try_push_owned(descriptor) {
            item.release_checked()?;
            return Err(crate::overflow());
        }
        Ok(())
    }
    pub fn finish_recovery(
        &mut self,
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.validate_scope(p, g)?;
        let last = self
            .entries
            .as_slice()
            .last()
            .ok_or_else(|| crate::error(ErrorCode::Denied))?;
        if self.complete
            || p.phase() != samueldb_core::PrivatePostStagePhase::Recovery
            || crate::units(self.entries.as_slice().len())? != self.coordinates.1
            || last.position != p.prior_terminal().position
            || last.object != p.prior_terminal().object
            || last.transaction != p.prior_terminal().transaction
            || last.digest != p.original().digest()
            || !crate::namespace::matches(last.key(), p.original().key(), g)?
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.complete = true;
        Ok(())
    }
    pub fn validate_private(
        &self,
        p: &samueldb_core::PrivateRowRecoveryPermit<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        self.validate_scope(p, g)?;
        if !self.complete {
            return Err(crate::error(ErrorCode::Denied));
        }
        Ok(())
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.coordinates
    }
    pub fn entries(&self) -> &[RecoveredPrivateDescriptor<'a>] {
        self.entries.as_slice()
    }
    pub fn retain_unresolved(&mut self) {
        self.unresolved = true;
        self.entries.retain_unresolved();
        for entry in self.entries.as_mut_slice() {
            entry.key.retain_unresolved();
            entry.bytes.retain_unresolved();
            entry.name.retain_unresolved();
            if let DurablePreparedShape::Relation(fields) = &mut entry.shape {
                fields.retain_unresolved();
                for field in fields.as_mut_slice() {
                    field.name.retain_unresolved();
                }
            }
        }
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut status = Ok(());
        while let Some(item) = self.entries.swap_remove_owned(0) {
            status = status.and(item.release_checked());
        }
        status.and(self.entries.release_checked())
    }
}
