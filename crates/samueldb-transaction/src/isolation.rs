//! G1-V exact typed reads over one original counted pinned provider view.
//! Transaction owns decoding, full relevant inventory verification and
//! read-your-write overlay. Catalog/model/security/MVCC retain their own roles.
//! No physical lookup or byte exposure before authorization, no raw byte key
//! comparisons, no hidden latest root fallback; provider borrow always drains.
#[cfg(feature = "g1-v")]
use core::cmp::Ordering;
#[cfg(feature = "g1-v")]
use samueldb_catalog::CatalogRoot;
#[cfg(feature = "g1-v")]
use samueldb_core::{context::OperationPermit, SnapshotStamp};
#[cfg(feature = "g1-v")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "g1-v")]
use samueldb_model::{
    self as model, compare_keys, Key, ModelDescriptor, ModelKind, ObjectRef, RowOrValue,
};
#[cfg(feature = "g1-v")]
use samueldb_resource::{ChargedBuffer, Quantities, RequestGrant};
#[cfg(feature = "g1-v")]
use samueldb_security::{Action, AuthorizedUse, LocalPrincipal};
#[cfg(feature = "g1-v")]
use samueldb_storage_api::{
    self as storage, CodecRequest, Direction, G1vTypedDecoder, MemberAccessScope,
    PhysicalMemberShape, ScopeStatus, VolatileStorePort,
};

#[cfg(feature = "g1-v")]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(feature = "g1-v")]
fn corrupt() -> G1vError {
    G1vError::refusal(ErrorCode::Corrupt, OperationPhase::Validation)
}
#[cfg(feature = "g1-v")]
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
#[cfg(feature = "g1-v")]
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
#[cfg(feature = "g1-v")]
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| exhausted())
}

#[cfg(feature = "g1-v")]
pub(crate) struct BaseEntry<'p, 'a> {
    pub(crate) key: Key<'a>,
    pub(crate) value: RowOrValue<'p, 'a>,
    pub(crate) position: u64,
}

/// Acquire exactly one counted provider member borrow; every normal Result
/// path, including decode/extent/work failure, ends that exact borrow once.
/// Failed provider settlement supersedes any successful typed candidate.
#[cfg(feature = "g1-v")]
pub(crate) fn with_members<'a, P: VolatileStorePort<'a>, R>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    pin: &P::ReadPin,
    scope: MemberAccessScope,
    budget: Quantities,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&P::ReadBorrow, &mut RequestGrant<'a>) -> Result<R>,
) -> Result<R> {
    let borrow = store.begin_members(permit, pin, scope, g.split(budget)?)?;
    let result = f(&borrow, g);
    match store.end_members(&permit.cleanup_projection(), borrow) {
        Ok(()) => result,
        Err(e) => {
            drop(result);
            Err(e)
        }
    }
}

/// Exact bounded private backing, no unchecked allocation or cursor offset.
/// The provider's charged output reservation is separate from this original
/// transaction scratch allocation and semantic input/work accounting.
#[cfg(feature = "g1-v")]
pub(crate) fn copy_member_owned<'a, P: VolatileStorePort<'a>>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    borrow: &P::ReadBorrow,
    ordinal: u64,
    shape: PhysicalMemberShape,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let extent = shape.extent()?;
    g.consume_work(extent)?;
    let mut out = g.try_retained_vector::<u8>(extent)?;
    for _ in 0..extent {
        out.try_push(0)?;
    }
    let observed = store.copy_member(permit, borrow, ordinal, 0, out.as_mut_slice())?;
    if observed.copied_bytes() != extent
        || observed.next_offset() != extent
        || observed.total_member_bytes() != extent
        || !observed.complete()
    {
        return Err(corrupt());
    }
    Ok(out)
}

/// Validate canonical key and complete row/KV scalar against exact pinned
/// shape. No cast, raw ordering or surrogate type identifiers.
#[cfg(feature = "g1-v")]
pub(crate) fn decode_data_member<'p, 'a>(
    shape: PhysicalMemberShape,
    bytes: &[u8],
    descriptor: &ModelDescriptor<'_, 'p, 'a>,
    stamp: SnapshotStamp,
    g: &mut RequestGrant<'a>,
) -> Result<BaseEntry<'p, 'a>> {
    let (id, pos, key_len, value_len) = match (descriptor.kind(), shape) {
        (
            ModelKind::Relation,
            PhysicalMemberShape::RelationRow {
                object_id,
                visible_commit_position,
                key_bytes,
                value_bytes,
            },
        )
        | (
            ModelKind::Kv,
            PhysicalMemberShape::KvEntry {
                object_id,
                visible_commit_position,
                key_bytes,
                value_bytes,
            },
        ) => (object_id, visible_commit_position, key_bytes, value_bytes),
        _ => return Err(corrupt()),
    };
    if id != descriptor.view().id().bytes()
        || shape.extent()? != units(bytes.len())?
        || key_len.checked_add(value_len) != Some(units(bytes.len())?)
        || descriptor.view().captured_epoch() != stamp.catalog_epoch()
    {
        return Err(corrupt());
    }
    let position = samueldb_mvcc::VersionPosition::observed(pos, stamp.frontier())?.get();
    let split = usize::try_from(key_len).map_err(|_| exhausted())?;
    let (key_bytes, value_bytes) = bytes.split_at_checked(split).ok_or_else(corrupt)?;
    let scalar = storage::admit(
        ScopeStatus::Admitted,
        CodecRequest::G1vScalar,
        Direction::Decode,
    )?;
    let key = G1vTypedDecoder::decode_scalar(&scalar, descriptor.key_descriptor()?, key_bytes, g)?
        .into_value();
    let value = if let Some(table) = descriptor.relation() {
        let row = storage::admit(
            ScopeStatus::Admitted,
            CodecRequest::G1vDescriptorRow,
            Direction::Decode,
        )?;
        RowOrValue::Row(
            G1vTypedDecoder::decode_row(&row, table.layout(), &key, value_bytes, g)?.into_value(),
        )
    } else {
        let namespace = descriptor.kv().ok_or_else(corrupt)?;
        RowOrValue::Value(
            G1vTypedDecoder::decode_scalar(&scalar, namespace.spec().value(), value_bytes, g)?
                .into_value(),
        )
    };
    descriptor.validate_value(&key, &value, g)?;
    Ok(BaseEntry {
        key,
        value,
        position,
    })
}

#[cfg(feature = "g1-v")]
fn descriptor_name<'r, 'p, 'a>(
    d: &'r ModelDescriptor<'_, 'p, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<&'r str> {
    let bytes = d.view().name_bytes();
    g.consume_work(units(bytes.len())?)?;
    core::str::from_utf8(bytes).map_err(|_| corrupt())
}

/// Authorize exact name lookup before catalog access. Opaque handle is
/// validated by private catalog/model before authorizing the resolved object.
/// Only the closure receives descriptor and the exact associated use witness.
#[allow(clippy::too_many_arguments)] // original owner/cut parameters stay explicit
#[cfg(feature = "g1-v")]
pub(crate) fn with_object<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    action: Action,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(
        Option<(&ModelDescriptor<'_, 'p, 'a>, &AuthorizedUse<'_, '_, 'a>)>,
        &mut RequestGrant<'a>,
    ) -> Result<T>,
) -> Result<T> {
    with_object_including_prepared(permit, principal, root, epoch, object, action, None, g, f)
}
#[allow(clippy::too_many_arguments)] // original owner/cut parameters stay explicit
#[cfg(feature = "g1-v")]
fn with_object_including_prepared<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    action: Action,
    prepared: Option<(&samueldb_catalog::PreparedCreate<'p, 'a>, u64)>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(
        Option<(&ModelDescriptor<'_, 'p, 'a>, &AuthorizedUse<'_, '_, 'a>)>,
        &mut RequestGrant<'a>,
    ) -> Result<T>,
) -> Result<T> {
    permit.validate_current()?;
    match object {
        ObjectRef::ExactName(text) => {
            if !text.same_ledger(g) {
                return Err(denied());
            }
            let name = text.as_str(g)?;
            let lookup = principal.authorize_name_lookup(permit, action, name, g)?;
            let d = match model::resolve_object(root, permit, epoch, object, g)? {
                Some(d) => d,
                None => match prepared {
                    Some((candidate, frontier)) => {
                        let d = ModelDescriptor::for_prepared_writer(
                            candidate, permit, root, frontier, g,
                        )?;
                        g.consume_work(units(d.view().name_bytes().len().min(name.len()))?)?;
                        if d.view().name_bytes() != name.as_bytes() {
                            lookup.validate_current()?;
                            return f(None, g);
                        }
                        d
                    }
                    None => {
                        lookup.validate_current()?;
                        return f(None, g);
                    }
                },
            };
            let observed = descriptor_name(&d, g)?;
            let authorized = lookup.authorize_resolved(
                d.view().instance_identity(),
                observed,
                d.view().id().bytes(),
                g,
            )?;
            f(Some((&d, &authorized)), g)
        }
        ObjectRef::Handle(_) => {
            let d = model::resolve_object(root, permit, epoch, object, g)?.ok_or_else(denied)?;
            let observed = descriptor_name(&d, g)?;
            let authorized = principal.authorize_owner_object(
                permit,
                action,
                d.view().instance_identity(),
                observed,
                d.view().id().bytes(),
                g,
            )?;
            f(Some((&d, &authorized)), g)
        }
    }
}

/// Narrow SQL bridge owner selection: the independent exact policy name
/// is used only for Security admission. The original pinned Catalog is
/// accessed by the independently supplied stable ID, never parsed SQL name.
/// Any mismatch or absence returns the same scoped refusal.
#[cfg(feature = "q0-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn with_q0_selected_relation<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    expected: Option<[u8; 16]>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(
        Option<(&ModelDescriptor<'_, 'p, 'a>, &AuthorizedUse<'_, '_, 'a>)>,
        &mut RequestGrant<'a>,
    ) -> Result<T>,
) -> Result<T> {
    let Some(id) = expected else {
        return with_object(permit, principal, root, epoch, object, Action::Scan, g, f);
    };
    principal.precheck_q0_reference(permit, id, g)?;
    match object {
        ObjectRef::Handle(h) => {
            if h.kind() != ModelKind::Relation || h.id().bytes() != id {
                return Err(denied());
            }
            with_object(permit, principal, root, epoch, object, Action::Scan, g, f)
        }
        ObjectRef::ExactName(text) => {
            if !text.same_ledger(g) {
                return Err(denied());
            }
            let name = text.as_str(g)?;
            let lookup = principal.authorize_name_lookup(permit, Action::Scan, name, g)?;
            lookup.validate_expected_id(id)?;
            let view = root
                .lookup_read_id_bytes(permit, epoch, id, g)?
                .ok_or_else(denied)?;
            let bytes = view.name_bytes();
            g.consume_work(units(bytes.len())?)?;
            let observed = core::str::from_utf8(bytes).map_err(|_| corrupt())?;
            let authorized = lookup.authorize_resolved(
                view.instance_identity(),
                observed,
                view.id().bytes(),
                g,
            )?;
            let d = model::project_read_reference(view, g)?;
            if d.kind() != ModelKind::Relation {
                return Err(denied());
            }
            f(Some((&d, &authorized)), g)
        }
    }
}

/// Exact stable-id join selection; original object access and role grant are
/// independently necessary. No SQL spelling is a namespace lookup.
#[cfg(feature = "join-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn with_q0_join_relation<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    id: [u8; 16],
    role: samueldb_security::JoinRole,
    left_join: bool,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&ModelDescriptor<'_, 'p, 'a>, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    principal.precheck_q0_join_reference(permit, id, role, left_join, g)?;
    match object {
        ObjectRef::Handle(h) => {
            if h.kind() != ModelKind::Relation || h.id().bytes() != id {
                return Err(denied());
            }
            // Authenticate exact observed object before projection and inert
            // handle revalidation through the existing Model authority.
            let view = root
                .lookup_read_id_bytes(permit, epoch, id, g)?
                .ok_or_else(denied)?;
            let name = core::str::from_utf8(view.name_bytes()).map_err(|_| corrupt())?;
            g.consume_work(units(name.len())?)?;
            let auth = principal.authorize_owner_object(
                permit,
                Action::Scan,
                view.instance_identity(),
                name,
                id,
                g,
            )?;
            let d = model::resolve_object(root, permit, epoch, object, g)?.ok_or_else(denied)?;
            auth.validate_current()?;
            f(&d, g)
        }
        ObjectRef::ExactName(text) => {
            if !text.same_ledger(g) {
                return Err(denied());
            }
            let name = text.as_str(g)?;
            let lookup = principal.authorize_name_lookup(permit, Action::Scan, name, g)?;
            lookup.validate_expected_id(id)?;
            principal.precheck_q0_join_lookup(&lookup, role, left_join, g)?;
            let view = root
                .lookup_read_id_bytes(permit, epoch, id, g)?
                .ok_or_else(denied)?;
            let observed = core::str::from_utf8(view.name_bytes()).map_err(|_| corrupt())?;
            g.consume_work(units(observed.len())?)?;
            let auth = lookup.authorize_resolved(view.instance_identity(), observed, id, g)?;
            let d = model::project_read_reference(view, g)?;
            if d.kind() != ModelKind::Relation {
                return Err(denied());
            }
            auth.validate_current()?;
            f(&d, g)
        }
    }
}

/// Typed aggregate relation selection. Original current object permission
/// and distinct aggregate relation membership precede detailed layout access.
/// Complete Catalog exact-name work avoids returning early on hidden matches;
/// reserved zero sentinel gets the same aggregate policy-refusal walk as an
/// ungranted actual relation. Neither names nor row counts leave this owner.
#[cfg(feature = "q0-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn with_q0_aggregate_object<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&ModelDescriptor<'_, 'p, 'a>, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    with_q0_prechecked_object(
        permit,
        principal,
        root,
        epoch,
        object,
        Q0PrecheckedPurpose::Aggregate,
        g,
        f,
    )
}

#[cfg(feature = "q0-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn with_q0_grouped_object<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&ModelDescriptor<'_, 'p, 'a>, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    with_q0_prechecked_object(
        permit,
        principal,
        root,
        epoch,
        object,
        Q0PrecheckedPurpose::Grouped,
        g,
        f,
    )
}

#[cfg(feature = "q0-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn with_q0_order_object<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&ModelDescriptor<'_, 'p, 'a>, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    with_q0_prechecked_object(
        permit,
        principal,
        root,
        epoch,
        object,
        Q0PrecheckedPurpose::Ordered,
        g,
        f,
    )
}

#[cfg(feature = "q0-read-extension")]
#[derive(Clone, Copy)]
#[cfg(feature = "g1-v")]
enum Q0PrecheckedPurpose {
    Aggregate,
    Grouped,
    Ordered,
}

#[cfg(feature = "q0-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
fn with_q0_prechecked_object<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    purpose: Q0PrecheckedPurpose,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&ModelDescriptor<'_, 'p, 'a>, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    match object {
        ObjectRef::Handle(h) => {
            if h.kind() != ModelKind::Relation {
                return Err(denied());
            }
            match purpose {
                Q0PrecheckedPurpose::Aggregate => {
                    principal.precheck_q0_aggregate_reference(permit, h.id().bytes(), g)?
                }
                Q0PrecheckedPurpose::Grouped => {
                    principal.precheck_q0_grouped_reference(permit, h.id().bytes(), g)?
                }
                Q0PrecheckedPurpose::Ordered => {
                    principal.precheck_q0_order_reference(permit, h.id().bytes(), g)?
                }
            }
            with_object(
                permit,
                principal,
                root,
                epoch,
                object,
                Action::Scan,
                g,
                |observed, g| {
                    let (d, _) = observed.ok_or_else(denied)?;
                    f(d, g)
                },
            )
        }
        ObjectRef::ExactName(text) => {
            if !text.same_ledger(g) {
                return Err(denied());
            }
            let name = text.as_str(g)?;
            let lookup = principal.authorize_name_lookup(permit, Action::Scan, name, g)?;
            match purpose {
                Q0PrecheckedPurpose::Aggregate => {
                    principal.precheck_q0_aggregate_lookup(&lookup, g)?
                }
                Q0PrecheckedPurpose::Grouped => principal.precheck_q0_grouped_lookup(&lookup, g)?,
                Q0PrecheckedPurpose::Ordered => principal.precheck_q0_order_lookup(&lookup, g)?,
            }
            let view = root.lookup_read_name_complete(permit, epoch, name, g)?;
            let observed_id = view.as_ref().map_or([0; 16], |v| v.id().bytes());
            match purpose {
                Q0PrecheckedPurpose::Aggregate => {
                    principal.precheck_q0_aggregate_reference(permit, observed_id, g)?
                }
                Q0PrecheckedPurpose::Grouped => {
                    principal.precheck_q0_grouped_reference(permit, observed_id, g)?
                }
                Q0PrecheckedPurpose::Ordered => {
                    principal.precheck_q0_order_reference(permit, observed_id, g)?
                }
            }
            let view = view.ok_or_else(denied)?;
            let bytes = view.name_bytes();
            g.consume_work(units(bytes.len())?)?;
            let observed = core::str::from_utf8(bytes).map_err(|_| corrupt())?;
            let authorized = lookup.authorize_resolved(
                view.instance_identity(),
                observed,
                view.id().bytes(),
                g,
            )?;
            let d = model::project_read_reference(view, g)?;
            if d.kind() != ModelKind::Relation {
                return Err(denied());
            }
            authorized.validate_current()?;
            f(&d, g)
        }
    }
}

/// Full relevant inventory, not global maintenance. No absence is returned
/// from an incomplete read, failed decode or unverified sorting. Every member
/// occupies one exact ordinal and committed position at this immutable cut.
#[allow(clippy::too_many_arguments)] // original owner/cut parameters stay explicit
#[cfg(feature = "g1-v")]
pub(crate) fn load_base<'p, 'a, P: VolatileStorePort<'a>>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    pin: &P::ReadPin,
    stamp: SnapshotStamp,
    descriptor: &ModelDescriptor<'_, 'p, 'a>,
    authorized: &AuthorizedUse<'_, '_, 'a>,
    action: Action,
    budget: Quantities,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<BaseEntry<'p, 'a>>>> {
    load_base_checked(
        store,
        permit,
        pin,
        stamp,
        descriptor,
        authorized,
        action,
        budget,
        g,
        || Ok(()),
    )
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
fn load_base_checked<'p, 'a, P: VolatileStorePort<'a>>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    pin: &P::ReadPin,
    stamp: SnapshotStamp,
    descriptor: &ModelDescriptor<'_, 'p, 'a>,
    authorized: &AuthorizedUse<'_, '_, 'a>,
    action: Action,
    budget: Quantities,
    g: &mut RequestGrant<'a>,
    mut checkpoint: impl FnMut() -> Result<()>,
) -> Result<ChargedBuffer<'a, Vec<BaseEntry<'p, 'a>>>> {
    if stamp.database_id() != permit.identity().database_id()
        || stamp.scope_revision() != permit.local().scope_revision()
        || stamp.catalog_epoch() != descriptor.view().captured_epoch()
        || stamp.catalog_epoch() > stamp.frontier()
    {
        return Err(denied());
    }
    let name = descriptor_name(descriptor, g)?;
    authorized.check_object(
        action,
        descriptor.view().instance_identity(),
        name,
        descriptor.view().id().bytes(),
        g,
    )?;
    checkpoint()?;
    let scope = MemberAccessScope::ObjectData(descriptor.view().id().bytes());
    let result = with_members(store, permit, pin, scope, budget, g, |borrow, g| {
        let view = samueldb_mvcc::SnapshotView::checked(
            permit,
            descriptor.view().instance_identity(),
            stamp,
            pin,
            borrow,
        )?;
        let count = store.inventory_len(permit, borrow)?;
        let mut rows: ChargedBuffer<'a, Vec<BaseEntry<'p, 'a>>> = g.try_retained_vector(count)?;
        for ordinal in 0..count {
            checkpoint()?;
            g.consume_work(1)?;
            let shape = store.member_shape(permit, borrow, ordinal)?;
            if !scope.includes(shape) {
                return Err(corrupt());
            }
            g.check_input_bytes(shape.extent()?)?;
            let bytes = copy_member_owned(store, permit, borrow, ordinal, shape, g)?;
            let row = decode_data_member(shape, bytes.as_slice(), descriptor, stamp, g)?;
            bytes.release_checked()?;
            if let Some(previous) = rows.as_slice().last() {
                if compare_keys(descriptor.key_descriptor()?, &previous.key, &row.key, g)?
                    != Ordering::Less
                {
                    return Err(corrupt());
                }
            }
            // Actual source position and original opaque read borrow compose with
            // MVCC's checked typed visibility before retaining the member.
            let observed = samueldb_mvcc::visible_candidate(
                &view,
                samueldb_mvcc::MembershipObservation::Present {
                    original_position: row.position,
                    value: &row,
                },
            )?;
            if !matches!(
                observed,
                samueldb_mvcc::VisibilityCandidate::Retained { .. }
            ) {
                return Err(corrupt());
            }
            rows.try_push_owned(row).map_err(|_| exhausted())?;
        }
        checkpoint()?;
        view.validate_current()?;
        Ok(rows)
    })?;
    authorized.validate_current()?;
    Ok(result)
}

#[cfg(feature = "g1-v")]
pub(crate) fn base_position<'p, 'a>(
    rows: &[BaseEntry<'p, 'a>],
    desc: &ModelDescriptor<'_, 'p, 'a>,
    key: &Key<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<Option<u64>> {
    desc.validate_key(key, g)?;
    for row in rows {
        match compare_keys(desc.key_descriptor()?, &row.key, key, g)? {
            Ordering::Equal => return Ok(Some(row.position)),
            Ordering::Greater => break,
            Ordering::Less => {}
        }
    }
    Ok(None)
}

#[cfg(feature = "g1-v")]
use crate::{
    state::Stage,
    transaction_id::{TxnCursor, TxnIdentity},
};
#[cfg(feature = "g1-v")]
use samueldb_model::{
    CommittedEntry, CommittedPage, Entry, G1vReadRequest, G1vReadResult, G1vWriteRequest,
    G1vWriteResult, Page, PageBuilder, PageCoverage, Range, ReadCut, Visibility,
};

#[cfg(feature = "g1-v")]
struct Visible<'v, 'p, 'a> {
    key: &'v Key<'a>,
    value: &'v RowOrValue<'p, 'a>,
    visibility: Visibility,
}
#[cfg(feature = "g1-v")]
fn copy_value<'p, 'a>(
    desc: &ModelDescriptor<'_, 'p, 'a>,
    key: &Key<'a>,
    value: &RowOrValue<'p, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<RowOrValue<'p, 'a>> {
    match value {
        RowOrValue::Value(v) => Ok(RowOrValue::Value(v.copy_charged(g)?)),
        RowOrValue::Row(row) => Ok(RowOrValue::Row(row.copy_charged(
            desc.relation().ok_or_else(corrupt)?.layout(),
            key,
            g,
        )?)),
    }
}

/// Base sequence already strictly validated by the original provider borrow.
/// Merge private same-writer mutations by typed key only; no sorting of
/// malformed provider data or disclosure of unrelated stage objects.
#[cfg(feature = "g1-v")]
fn visible_rows<'v, 'p, 'a>(
    desc: &ModelDescriptor<'_, 'p, 'a>,
    base: &'v [BaseEntry<'p, 'a>],
    stage: Option<&'v Stage<'p, 'a>>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<Visible<'v, 'p, 'a>>>> {
    let mut cap = units(base.len())?;
    if let Some(stage) = stage {
        for e in stage.effects() {
            g.consume_work(1)?;
            if e.object_id == desc.view().id() {
                if e.base_position != base_position(base, desc, &e.key, g)? {
                    return Err(corrupt());
                }
                if e.proposed.is_some() && e.base_position.is_none() {
                    cap = cap.checked_add(1).ok_or_else(exhausted)?;
                }
            }
        }
    }
    let mut rows: ChargedBuffer<'a, Vec<Visible<'v, 'p, 'a>>> = g.try_retained_vector(cap)?;
    for row in base {
        if let Some(stage) = stage {
            if stage.find(desc, &row.key, g)?.is_some() {
                continue;
            }
        }
        rows.try_push_owned(Visible {
            key: &row.key,
            value: &row.value,
            visibility: Visibility::Committed(row.position),
        })
        .map_err(|_| exhausted())?;
    }
    if let Some(stage) = stage {
        for e in stage.effects() {
            g.consume_work(1)?;
            if e.object_id != desc.view().id() {
                continue;
            }
            let Some(v) = e.proposed.as_ref() else {
                continue;
            };
            desc.validate_value(&e.key, v, g)?;
            let mut i = rows.as_slice().len();
            rows.try_push_owned(Visible {
                key: &e.key,
                value: v,
                visibility: Visibility::Staged,
            })
            .map_err(|_| exhausted())?;
            while i > 0 {
                match compare_keys(
                    desc.key_descriptor()?,
                    rows.as_slice()[i - 1].key,
                    rows.as_slice()[i].key,
                    g,
                )? {
                    Ordering::Less => break,
                    Ordering::Equal => return Err(corrupt()),
                    Ordering::Greater => {
                        rows.as_mut_slice().swap(i - 1, i);
                        i -= 1;
                    }
                }
            }
        }
    }
    Ok(rows)
}

#[allow(clippy::too_many_arguments)] // exact owner/cut/scope coordinates, no implicit global state
#[cfg(feature = "g1-v")]
fn get_candidate<'w, 'p, 'a, P>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    pin: impl FnOnce() -> Result<&'w P::ReadPin>,
    stamp: SnapshotStamp,
    object: &ObjectRef<'p, 'a>,
    key: &Key<'a>,
    stage: Option<&Stage<'p, 'a>>,
    member_budget: Quantities,
    g: &mut RequestGrant<'a>,
) -> Result<Option<Entry<'p, 'a>>>
where
    'a: 'w,
    P: VolatileStorePort<'a> + 'w,
    P::ReadPin: 'w,
{
    let prepared = stage.and_then(|s| s.ddl()).map(|d| (d, stamp.frontier()));
    let cut = match stage {
        Some(s) => ReadCut::Writer {
            base_frontier: stamp.frontier(),
            overlay_generation: s.generation(),
        },
        None => ReadCut::Reader {
            frontier: stamp.frontier(),
        },
    };
    with_object_including_prepared(
        permit,
        principal,
        root,
        stamp.catalog_epoch(),
        object,
        Action::Get,
        prepared,
        g,
        |target, g| {
            let Some((desc, auth)) = target else {
                return Ok(None);
            };
            desc.validate_key(key, g)?;
            // DDL-only new object has no data members by construction and may not
            // return a provisional row. Exact prepared-candidate proof above.
            if desc.view().captured_epoch() != stamp.catalog_epoch() {
                auth.validate_current()?;
                return Ok(None);
            }
            let base = load_base(
                store,
                permit,
                pin()?,
                stamp,
                desc,
                auth,
                Action::Get,
                member_budget,
                g,
            )?;
            let rows = visible_rows(desc, base.as_slice(), stage, g)?;
            for row in rows.as_slice() {
                match compare_keys(desc.key_descriptor()?, row.key, key, g)? {
                    Ordering::Equal => {
                        let k = row.key.copy_charged(g)?;
                        let v = copy_value(desc, row.key, row.value, g)?;
                        let e = model::validate_found(desc, key, k, v, row.visibility, cut, g)?;
                        auth.validate_current()?;
                        return Ok(Some(e));
                    }
                    Ordering::Greater => break,
                    Ordering::Less => {}
                }
            }
            auth.validate_current()?;
            Ok(None)
        },
    )
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
fn scan_candidate<'w, 'p, 'a, P>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    pin: impl FnOnce() -> Result<&'w P::ReadPin>,
    stamp: SnapshotStamp,
    identity: &TxnIdentity<'p, 'a>,
    object: &ObjectRef<'p, 'a>,
    range: Range<'a>,
    requested: u64,
    continuation: Option<TxnCursor<'p, 'a>>,
    stage: Option<&Stage<'p, 'a>>,
    member_budget: Quantities,
    page_limit: u64,
    g: &mut RequestGrant<'a>,
) -> Result<Page<'p, 'a, TxnCursor<'p, 'a>>>
where
    'a: 'w,
    P: VolatileStorePort<'a> + 'w,
    P::ReadPin: 'w,
{
    let generation = stage.map_or(0, Stage::generation);
    if let Some(c) = continuation.as_ref() {
        c.check_scope(identity, permit, stamp, generation)?;
    }
    let cut = match stage {
        Some(_) => ReadCut::Writer {
            base_frontier: stamp.frontier(),
            overlay_generation: generation,
        },
        None => ReadCut::Reader {
            frontier: stamp.frontier(),
        },
    };
    let prepared = stage.and_then(|s| s.ddl()).map(|d| (d, stamp.frontier()));
    with_object_including_prepared(
        permit,
        principal,
        root,
        stamp.catalog_epoch(),
        object,
        Action::Scan,
        prepared,
        g,
        |target, g| {
            let (desc, auth) = target.ok_or_else(invalid)?;
            let mut page = PageBuilder::new(desc, &range, cut, requested, page_limit, g)?;
            let last = match continuation {
                Some(c) => Some(c.validate(
                    identity,
                    permit,
                    stamp,
                    desc.view().id(),
                    generation,
                    &range,
                    desc.key_descriptor()?,
                    g,
                )?),
                None => None,
            };
            if desc.view().captured_epoch() != stamp.catalog_epoch() {
                if last.is_some() {
                    return Err(invalid());
                }
                auth.validate_current()?;
                return page.finish(PageCoverage::Exhausted, g);
            }
            if range.validate(desc.key_descriptor()?, g)? == Ordering::Equal {
                if last.is_some() {
                    return Err(invalid());
                }
                auth.validate_current()?;
                return page.finish(PageCoverage::Exhausted, g);
            }
            let base = load_base(
                store,
                permit,
                pin()?,
                stamp,
                desc,
                auth,
                Action::Scan,
                member_budget,
                g,
            )?;
            let rows = visible_rows(desc, base.as_slice(), stage, g)?;
            let mut found_cursor = last.is_none();
            let mut delivered: Option<&Key<'a>> = None;
            for row in rows.as_slice() {
                let kd = desc.key_descriptor()?;
                if let Some(last) = last.as_ref() {
                    match compare_keys(kd, row.key, last, g)? {
                        Ordering::Less => continue,
                        Ordering::Equal => {
                            found_cursor = true;
                            continue;
                        }
                        Ordering::Greater if !found_cursor => return Err(corrupt()),
                        _ => {}
                    }
                }
                if compare_keys(kd, row.key, range.lower(), g)? == Ordering::Less {
                    continue;
                }
                if compare_keys(kd, row.key, range.upper(), g)? != Ordering::Less {
                    break;
                }
                if units(page.len())? == page.effective_capacity() {
                    let cursor = TxnCursor::issue(
                        identity,
                        stamp,
                        desc.view().id(),
                        generation,
                        Range::new(
                            range.lower().copy_charged(g)?,
                            range.upper().copy_charged(g)?,
                        ),
                        delivered.ok_or_else(corrupt)?.copy_charged(g)?,
                    );
                    auth.validate_current()?;
                    return page.finish(
                        PageCoverage::More {
                            continuation: cursor,
                            next_key: row.key,
                        },
                        g,
                    );
                }
                let k = row.key.copy_charged(g)?;
                let value = copy_value(desc, row.key, row.value, g)?;
                page = page.push(k, value, row.visibility, g)?;
                delivered = Some(row.key);
            }
            if !found_cursor {
                return Err(corrupt());
            }
            auth.validate_current()?;
            page.finish(PageCoverage::Exhausted, g)
        },
    )
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn read<'p, 'a, P: VolatileStorePort<'a>>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    pin: &P::ReadPin,
    stamp: SnapshotStamp,
    identity: &TxnIdentity<'p, 'a>,
    request: G1vReadRequest<'p, 'a, TxnCursor<'p, 'a>>,
    member_budget: Quantities,
    page_limit: u64,
    g: &mut RequestGrant<'a>,
) -> Result<G1vReadResult<'p, 'a, TxnCursor<'p, 'a>>> {
    identity.check_operation(permit)?;
    match request {
        G1vReadRequest::Get { object, key } => match get_candidate(
            store,
            permit,
            principal,
            root,
            || Ok(pin),
            stamp,
            &object,
            &key,
            None,
            member_budget,
            g,
        )? {
            Some(entry) => Ok(G1vReadResult::Found(CommittedEntry::from_checked(
                entry,
                stamp.frontier(),
            )?)),
            None => Ok(G1vReadResult::NotFound),
        },
        G1vReadRequest::Scan {
            object,
            range,
            requested_page_size,
            continuation,
        } => {
            let page = scan_candidate(
                store,
                permit,
                principal,
                root,
                || Ok(pin),
                stamp,
                identity,
                &object,
                range,
                requested_page_size,
                continuation,
                None,
                member_budget,
                page_limit,
                g,
            )?;
            Ok(G1vReadResult::Page(CommittedPage::from_checked(
                page,
                stamp.frontier(),
                g,
            )?))
        }
    }
}
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn writer_read<'p, 'a, P: VolatileStorePort<'a>>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    writer: &P::Writer,
    stamp: SnapshotStamp,
    identity: &TxnIdentity<'p, 'a>,
    stage: &Stage<'p, 'a>,
    request: G1vWriteRequest<'p, 'a, TxnCursor<'p, 'a>>,
    member_budget: Quantities,
    page_limit: u64,
    g: &mut RequestGrant<'a>,
) -> Result<G1vWriteResult<'p, 'a, TxnCursor<'p, 'a>>> {
    identity.check_operation(permit)?;
    match request {
        G1vWriteRequest::Get { object, key } => match get_candidate(
            store,
            permit,
            principal,
            root,
            || store.writer_base_pin(permit, writer),
            stamp,
            &object,
            &key,
            Some(stage),
            member_budget,
            g,
        )? {
            Some(entry) => Ok(G1vWriteResult::Found(entry)),
            None => Ok(G1vWriteResult::NotFound),
        },
        G1vWriteRequest::Scan {
            object,
            range,
            requested_page_size,
            continuation,
        } => Ok(G1vWriteResult::Page(scan_candidate(
            store,
            permit,
            principal,
            root,
            || store.writer_base_pin(permit, writer),
            stamp,
            identity,
            &object,
            range,
            requested_page_size,
            continuation,
            Some(stage),
            member_budget,
            page_limit,
            g,
        )?)),
        _ => Err(invalid()),
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn stage_data<'p, 'a, P: VolatileStorePort<'a>>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    writer: &P::Writer,
    stamp: SnapshotStamp,
    stage: &mut Stage<'p, 'a>,
    request: G1vWriteRequest<'p, 'a, TxnCursor<'p, 'a>>,
    member_budget: Quantities,
    g: &mut RequestGrant<'a>,
) -> Result<G1vWriteResult<'p, 'a, TxnCursor<'p, 'a>>> {
    match request {
        G1vWriteRequest::Put {
            object,
            key,
            row_or_value,
        } => with_object(
            permit,
            principal,
            root,
            stamp.catalog_epoch(),
            &object,
            Action::Put,
            g,
            |target, g| {
                if stage.ddl().is_some() {
                    return Err(G1vError::refusal(
                        ErrorCode::Constraint,
                        OperationPhase::Validation,
                    ));
                }
                let (desc, auth) = target.ok_or_else(invalid)?;
                desc.validate_value(&key, &row_or_value, g)?;
                let rows = load_base(
                    store,
                    permit,
                    store.writer_base_pin(permit, writer)?,
                    stamp,
                    desc,
                    auth,
                    Action::Put,
                    member_budget,
                    g,
                )?;
                let pos = base_position(rows.as_slice(), desc, &key, g)?;
                auth.validate_current()?;
                // Base copy/comparison may outlive the original pin check.
                // Reobserve exact provider writer cancellation/clock/scope
                // after the last authorization and base lookup, before the
                // private stage changes. This is not a publication decision;
                // a later cancellation still wins at the real commit gate.
                store.writer_base_pin(permit, writer)?;
                Ok(G1vWriteResult::Staged(stage.put(
                    desc,
                    key,
                    row_or_value,
                    pos,
                    g,
                )?))
            },
        ),
        G1vWriteRequest::Delete { object, key } => with_object(
            permit,
            principal,
            root,
            stamp.catalog_epoch(),
            &object,
            Action::Delete,
            g,
            |target, g| {
                if stage.ddl().is_some() {
                    return Err(G1vError::refusal(
                        ErrorCode::Constraint,
                        OperationPhase::Validation,
                    ));
                }
                let (desc, auth) = target.ok_or_else(invalid)?;
                desc.validate_key(&key, g)?;
                let rows = load_base(
                    store,
                    permit,
                    store.writer_base_pin(permit, writer)?,
                    stamp,
                    desc,
                    auth,
                    Action::Delete,
                    member_budget,
                    g,
                )?;
                let pos = base_position(rows.as_slice(), desc, &key, g)?;
                auth.validate_current()?;
                // Base copy/comparison may outlive the original pin check.
                // Reobserve exact provider writer cancellation/clock/scope
                // after the last authorization and base lookup, before the
                // private stage changes. This is not a publication decision;
                // a later cancellation still wins at the real commit gate.
                store.writer_base_pin(permit, writer)?;
                Ok(match stage.delete(desc, key, pos, g)? {
                    Some(e) => G1vWriteResult::Staged(e),
                    None => G1vWriteResult::NotFound,
                })
            },
        ),
        _ => Err(invalid()),
    }
}

#[cfg(feature = "q0-read-extension")]
#[cfg(feature = "g1-v")]
pub(super) mod q0_inventory {
    use super::*;
    // Private full relation inventory owner. No public output, and no ordinary
    // Scan dispatch. Exact independent Q0 field permission is required before
    // acquiring the original provider child borrow.

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum InventoryProgress {
        Open,
        Exhausted,
        Failed,
    }

    pub(crate) struct PrivateInventoryPage<'h, 'a> {
        pub(crate) rows: ChargedBuffer<'a, Vec<BaseEntry<'h, 'a>>>,
        pub(crate) last: bool,
    }

    /// Disjoint private role admission. The aggregate operand vector is not
    /// a projection grant, and an aggregate evaluator never sees row_count.
    pub(crate) enum InventoryAuthorization<'r, 'p, 'a> {
        Projection(&'r samueldb_security::AuthorizedQ0AttemptFields<'r, 'p, 'a>),
        Aggregate(&'r samueldb_security::AuthorizedQ0AggregateAttemptFields<'r, 'p, 'a>),
        Grouped(&'r samueldb_security::AuthorizedQ0GroupedAttemptFields<'r, 'p, 'a>),
        Ordered(&'r samueldb_security::AuthorizedQ0OrderAttemptFields<'r, 'p, 'a>),
        #[cfg(feature = "join-read-extension")]
        Join(&'r samueldb_security::AuthorizedQ0JoinAttemptFields<'r, 'p, 'a>),
    }
    impl<'a> InventoryAuthorization<'_, '_, 'a> {
        fn check_current_attempt(
            &self,
            permit: &OperationPermit<'_, 'a>,
            attempt: &samueldb_core::Q0AttemptPermit<'_, 'a>,
            view: samueldb_security::Q0OwnerView<'_, '_, 'a, '_, '_>,
            g: &mut RequestGrant<'a>,
        ) -> Result<()> {
            match self {
                Self::Projection(auth) => {
                    auth.check_current_attempt(permit, attempt, view, auth.request(), g)
                }
                Self::Aggregate(auth) => {
                    auth.check_current_attempt(permit, attempt, view, auth.request(), g)
                }
                Self::Grouped(auth) => {
                    auth.check_current_attempt(permit, attempt, view, auth.request(), g)
                }
                #[cfg(feature = "join-read-extension")]
                Self::Join(auth) => {
                    auth.check_current_attempt(permit, attempt, view, auth.request(), g)
                }
                Self::Ordered(auth) => {
                    auth.check_current_attempt(permit, attempt, view, auth.request(), g)
                }
            }
        }
    }

    /// Whole exact counted borrow on one original pin, one owning operation and
    /// immutable selected relation. All public release stays outside this type.
    pub(crate) struct PrivateRelationInventory<'r, 'p, 'h, 'a, P: VolatileStorePort<'a>> {
        store: &'r P,
        permit: &'r OperationPermit<'p, 'a>,
        pin: &'r P::ReadPin,
        descriptor: &'r ModelDescriptor<'r, 'h, 'a>,
        authorized: InventoryAuthorization<'r, 'p, 'a>,
        attempt: &'r samueldb_core::Q0AttemptPermit<'p, 'a>,
        stamp: SnapshotStamp,
        borrow: Option<P::ReadBorrow>,
        count: u64,
        next: u64,
        last_key: Option<Key<'a>>,
        phase: InventoryProgress,
    }

    /// Private observation of original immutable coverage AND an actual successful
    /// physical drain. It cannot be forged from a member count or empty page, and
    /// does not itself grant any logical transfer or Q0 field authority.
    pub(crate) struct ClosedRelationInventory<'r, 'p, 'a> {
        pub(crate) permit: &'r OperationPermit<'p, 'a>,
        pub(crate) stamp: SnapshotStamp,
        pub(crate) object: [u8; 16],
        pub(crate) count: u64,
    }

    fn release_base_entry(entry: BaseEntry<'_, '_>) -> Result<()> {
        let key = entry.key.release_checked();
        let value = match entry.value {
            RowOrValue::Row(row) => row.release_checked(),
            RowOrValue::Value(value) => value.release_checked(),
        };
        key.and(value)
    }
    fn release_base_entries(mut entries: ChargedBuffer<'_, Vec<BaseEntry<'_, '_>>>) -> Result<()> {
        let mut result = Ok(());
        while let Some(i) = entries.as_slice().len().checked_sub(1) {
            let row = entries.swap_remove_owned(i).ok_or_else(corrupt)?;
            result = result.and(release_base_entry(row));
        }
        result.and(entries.release_checked())
    }

    /// Exact owner-open disposition, separate from the typed refusal. Clean
    /// before any provider invocation, or after actual checked end, needs no
    /// absence inference from unrelated borrows on the same original Read.
    pub(crate) struct OpenFailure {
        pub(crate) error: G1vError,
        pub(crate) clean: bool,
    }
    impl<'r, 'p, 'h, 'a, P: VolatileStorePort<'a>> PrivateRelationInventory<'r, 'p, 'h, 'a, P> {
        #[allow(clippy::too_many_arguments)]
        pub(crate) fn open(
            store: &'r P,
            permit: &'r OperationPermit<'p, 'a>,
            pin: &'r P::ReadPin,
            descriptor: &'r ModelDescriptor<'r, 'h, 'a>,
            authorized: InventoryAuthorization<'r, 'p, 'a>,
            attempt: &'r samueldb_core::Q0AttemptPermit<'p, 'a>,
            stamp: SnapshotStamp,
            member_budget: Quantities,
            g: &mut RequestGrant<'a>,
        ) -> core::result::Result<Self, OpenFailure> {
            let prepared = (|| {
                if permit.phase() != samueldb_core::context::PortPhase::Read
                    || descriptor.kind() != ModelKind::Relation
                    || stamp.database_id() != permit.identity().database_id()
                    || stamp.catalog_epoch() != descriptor.view().captured_epoch()
                    || stamp.scope_revision() != permit.local().scope_revision()
                {
                    return Err(denied());
                }
                let layout = descriptor.relation().ok_or_else(denied)?.layout();
                authorized.check_current_attempt(
                    permit,
                    attempt,
                    samueldb_security::Q0OwnerView {
                        owner: descriptor.view().instance_identity(),
                        name: descriptor_name(descriptor, g)?,
                        stamp,
                        layout,
                    },
                    g,
                )?;
                store.validate_read_pin(permit, pin)?;
                // Attempt cancellation is cooperative at owner checkpoints,
                // before each new provider operation. Never hold Core's gate
                // across the provider's independently locked acquisition.
                attempt.validate_current(permit)?;
                g.split(member_budget)
            })()
            .map_err(|error| OpenFailure { error, clean: true })?;
            if let Err(error) = attempt.validate_current(permit) {
                return match prepared.release_checked() {
                    Ok(()) => Err(OpenFailure { error, clean: true }),
                    Err(disposal) => Err(OpenFailure {
                        error: disposal,
                        clean: false,
                    }),
                };
            }
            let borrow = match store.begin_members(
                permit,
                pin,
                MemberAccessScope::ObjectData(descriptor.view().id().bytes()),
                prepared,
            ) {
                Ok(borrow) => borrow,
                Err(error) => {
                    return match store.q0_no_members(permit, pin) {
                        Ok(clean) => Err(OpenFailure { error, clean }),
                        Err(disposal) => Err(OpenFailure {
                            error: disposal,
                            clean: false,
                        }),
                    };
                }
            };
            let count = match attempt
                .validate_current(permit)
                .and_then(|()| store.inventory_len(permit, &borrow))
            {
                Ok(count) => count,
                Err(error) => {
                    return match store.end_members(&permit.cleanup_projection(), borrow) {
                        Ok(()) => Err(OpenFailure { error, clean: true }),
                        Err(disposal) => Err(OpenFailure {
                            error: disposal,
                            clean: false,
                        }),
                    };
                }
            };
            Ok(Self {
                store,
                permit,
                pin,
                descriptor,
                authorized,
                attempt,
                stamp,
                borrow: Some(borrow),
                count,
                next: 0,
                last_key: None,
                phase: InventoryProgress::Open,
            })
        }

        pub(crate) fn next_page(
            &mut self,
            requested: u64,
            g: &mut RequestGrant<'a>,
        ) -> Result<PrivateInventoryPage<'h, 'a>> {
            if self.phase != InventoryProgress::Open {
                return Err(denied());
            }
            let result = self.page_candidate(requested, g);
            if result.is_err() {
                self.phase = InventoryProgress::Failed;
            }
            result
        }

        fn page_candidate(
            &mut self,
            requested: u64,
            g: &mut RequestGrant<'a>,
        ) -> Result<PrivateInventoryPage<'h, 'a>> {
            if requested == 0 {
                return Err(invalid());
            }
            self.authorized.check_current_attempt(
                self.permit,
                self.attempt,
                samueldb_security::Q0OwnerView {
                    owner: self.descriptor.view().instance_identity(),
                    name: descriptor_name(self.descriptor, g)?,
                    stamp: self.stamp,
                    layout: self.descriptor.relation().ok_or_else(denied)?.layout(),
                },
                g,
            )?;
            self.store.validate_read_pin(self.permit, self.pin)?;
            let remaining = self.count.checked_sub(self.next).ok_or_else(corrupt)?;
            let capacity = remaining
                .min(requested)
                .min(g.held().get(samueldb_resource::Dimension::BufferedRows));
            if remaining > 0 && capacity == 0 {
                return Err(exhausted());
            }
            let mut page: ChargedBuffer<'a, Vec<BaseEntry<'h, 'a>>> =
                g.try_retained_rows(capacity)?;
            let end = self.next.checked_add(capacity).ok_or_else(exhausted)?;
            let candidate = (|| {
                let borrow = self.borrow.as_ref().ok_or_else(denied)?;
                let view = samueldb_mvcc::SnapshotView::checked(
                    self.permit,
                    self.descriptor.view().instance_identity(),
                    self.stamp,
                    self.pin,
                    borrow,
                )?;
                for n in self.next..end {
                    self.attempt.validate_current(self.permit)?;
                    g.consume_work(1)?;
                    let shape = self.store.member_shape(self.permit, borrow, n)?;
                    if !matches!(shape,PhysicalMemberShape::RelationRow{object_id,..} if object_id==self.descriptor.view().id().bytes())
                    {
                        return Err(corrupt());
                    }
                    g.check_input_bytes(shape.extent()?)?;
                    self.attempt.validate_current(self.permit)?;
                    let bytes = copy_member_owned(self.store, self.permit, borrow, n, shape, g)?;
                    let decoded =
                        decode_data_member(shape, bytes.as_slice(), self.descriptor, self.stamp, g);
                    let cleanup = bytes.release_checked();
                    let row = match (decoded, cleanup) {
                        (Ok(row), Ok(())) => row,
                        (Ok(row), Err(e)) => {
                            release_base_entry(row)?;
                            return Err(e);
                        }
                        (Err(e), Ok(())) => return Err(e),
                        (Err(_), Err(e)) => return Err(e),
                    };
                    let checked = (|| {
                        self.attempt.validate_current(self.permit)?;
                        if !matches!(row.value, RowOrValue::Row(_)) {
                            return Err(corrupt());
                        }
                        let previous = page
                            .as_slice()
                            .last()
                            .map(|r| &r.key)
                            .or(self.last_key.as_ref());
                        if let Some(previous) = previous {
                            if compare_keys(
                                self.descriptor.key_descriptor()?,
                                previous,
                                &row.key,
                                g,
                            )? != Ordering::Less
                            {
                                return Err(corrupt());
                            }
                        }
                        let observed = samueldb_mvcc::visible_candidate(
                            &view,
                            samueldb_mvcc::MembershipObservation::Present {
                                original_position: row.position,
                                value: &row,
                            },
                        )?;
                        if !matches!(
                            observed,
                            samueldb_mvcc::VisibilityCandidate::Retained { .. }
                        ) {
                            return Err(corrupt());
                        }
                        Ok(())
                    })();
                    if let Err(e) = checked {
                        release_base_entry(row)?;
                        return Err(e);
                    }
                    if let Err(row) = page.try_push_owned(row) {
                        release_base_entry(row)?;
                        return Err(exhausted());
                    }
                }
                view.validate_current()?;
                self.attempt.validate_current(self.permit)?;
                // Complete count is the existing immutable view's actual count.
                // Recheck the exact retained borrow, including its own deadline,
                // before the page is eligible for private owner consumption.
                if self.store.inventory_len(self.permit, borrow)? != self.count {
                    return Err(corrupt());
                }
                self.store.validate_read_pin(self.permit, self.pin)?;
                self.authorized.check_current_attempt(
                    self.permit,
                    self.attempt,
                    samueldb_security::Q0OwnerView {
                        owner: self.descriptor.view().instance_identity(),
                        name: descriptor_name(self.descriptor, g)?,
                        stamp: self.stamp,
                        layout: self.descriptor.relation().ok_or_else(denied)?.layout(),
                    },
                    g,
                )?;
                let more = end < self.count;
                let previous = if more {
                    Some(
                        page.as_slice()
                            .last()
                            .ok_or_else(corrupt)?
                            .key
                            .copy_charged(g)?,
                    )
                } else {
                    None
                };
                if let Some(old) = self.last_key.take() {
                    if let Err(e) = old.release_checked() {
                        if let Some(new) = previous {
                            new.release_checked()?;
                        }
                        return Err(e);
                    }
                }
                self.last_key = previous;
                Ok(())
            })();
            if let Err(e) = candidate {
                release_base_entries(page)?;
                return Err(e);
            }
            self.next = end;
            let last = end == self.count;
            if last {
                self.phase = InventoryProgress::Exhausted;
            }
            Ok(PrivateInventoryPage { rows: page, last })
        }

        /// Consume physical scan; successful drain is distinct from reached EOF.
        /// Closing before exhaustion returns no completion evidence.
        pub(crate) fn close(mut self) -> Result<Option<ClosedRelationInventory<'r, 'p, 'a>>> {
            let borrow = self.borrow.take().ok_or_else(denied)?;
            let close = self
                .store
                .end_members(&self.permit.cleanup_projection(), borrow);
            let key = self
                .last_key
                .take()
                .map_or(Ok(()), |key| key.release_checked());
            close.and(key)?;
            if self.phase != InventoryProgress::Exhausted || self.next != self.count {
                return Ok(None);
            }
            Ok(Some(ClosedRelationInventory {
                permit: self.permit,
                stamp: self.stamp,
                object: self.descriptor.view().id().bytes(),
                count: self.count,
            }))
        }
    }
    impl<'a, P: VolatileStorePort<'a>> Drop for PrivateRelationInventory<'_, '_, '_, 'a, P> {
        fn drop(&mut self) {
            // Exact provider-owned cleanup fallback. Failure leaves the provider's
            // unresolved obligation; no successful completion witness can escape.
            if let Some(borrow) = self.borrow.take() {
                let _ = self
                    .store
                    .end_members(&self.permit.cleanup_projection(), borrow);
            }
            if let Some(key) = self.last_key.take() {
                let _ = key.release_checked();
            }
        }
    }

    /// Lending, role-restricted scanner. The current private decoded page
    /// remains Transaction-owned; evaluator receives only ordered authorized
    /// value references and cannot retain a page or its provider borrow.
    pub(crate) struct RelationScanner<'r, 'p, 'h, 'a, P: VolatileStorePort<'a>> {
        inventory: PrivateRelationInventory<'r, 'p, 'h, 'a, P>,
        page: Option<PrivateInventoryPage<'h, 'a>>,
        index: usize,
        page_limit: u64,
        source_last: bool,
        scan_observed: bool,
        exhausted: bool,
        failed: bool,
        seen: u64,
    }
    impl<'r, 'p, 'h, 'a, P: VolatileStorePort<'a>> RelationScanner<'r, 'p, 'h, 'a, P> {
        pub(crate) fn new(
            inventory: PrivateRelationInventory<'r, 'p, 'h, 'a, P>,
            page_limit: u64,
        ) -> Self {
            Self {
                inventory,
                page: None,
                index: 0,
                page_limit,
                source_last: false,
                scan_observed: false,
                exhausted: false,
                failed: false,
                seen: 0,
            }
        }
        fn settle_page(&mut self) -> Result<()> {
            if let Some(page) = self.page.take() {
                release_base_entries(page.rows)?;
            }
            self.index = 0;
            Ok(())
        }
        fn advance(&mut self, g: &mut RequestGrant<'a>) -> Result<bool> {
            if self.failed {
                return Err(denied());
            }
            if self.exhausted {
                return Ok(false);
            }
            if self
                .page
                .as_ref()
                .is_some_and(|page| self.index < page.rows.as_slice().len())
            {
                return Ok(true);
            }
            self.settle_page()?;
            // One host-only bounded checkpoint after a genuine nonempty
            // private page has been consumed and all its decoded row/key
            // custody has been explicitly released by this owner. The
            // previous lending row has already ended. The original counted
            // physical borrow remains open; no Core/provider mutex is held.
            if self.seen > 0 && !self.source_last && !self.scan_observed {
                self.scan_observed = true;
                self.inventory.attempt.observe_scan_progress()?;
                self.inventory
                    .attempt
                    .validate_current(self.inventory.permit)?;
            }
            if self.source_last {
                self.exhausted = true;
                return Ok(false);
            }
            let page = self.inventory.next_page(self.page_limit, g)?;
            self.source_last = page.last;
            let empty = page.rows.as_slice().is_empty();
            self.page = Some(page);
            if empty {
                if !self.source_last {
                    return Err(corrupt());
                }
                self.settle_page()?;
                self.exhausted = true;
                return Ok(false);
            }
            Ok(true)
        }
        /// Close regardless of executor success; physical drain proof distinct
        /// from evaluator exhaustion. Only close with explicit EOF can qualify
        /// candidate completion. Drain is attempted even if page settlement failed.
        pub(crate) fn close(mut self) -> Result<bool> {
            let complete = self.exhausted && !self.failed && self.seen == self.inventory.count;
            let settle = self.settle_page();
            let proof = self.inventory.close();
            settle?;
            let proof = proof?;
            if complete {
                let proof = proof.ok_or_else(corrupt)?;
                if proof.count != self.seen
                    || proof.object == [0; 16]
                    || proof.stamp.database_id() != proof.permit.identity().database_id()
                {
                    return Err(corrupt());
                }
            }
            Ok(complete)
        }
    }
    fn select_value<'r, 'a>(
        row: &'r samueldb_model::Record<'_, 'a>,
        id: [u8; 16],
        g: &mut RequestGrant<'a>,
    ) -> Result<&'r samueldb_model::Value<'a>> {
        let mut found = None;
        for cell in row.fields() {
            g.consume_work(1)?;
            if cell.role().field_id() == id {
                if found.is_some() {
                    return Err(corrupt());
                }
                found = Some(cell.value());
            }
        }
        found.ok_or_else(corrupt)
    }
    fn select_values<'r, 'a>(
        row: &'r samueldb_model::Record<'_, 'a>,
        requested: &[[u8; 16]],
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<&'r samueldb_model::Value<'a>>>> {
        let mut values = g.try_retained_vector(units(requested.len())?)?;
        let selected = (|| {
            for id in requested {
                values.try_push(select_value(row, *id, g)?)?;
            }
            Ok(())
        })();
        if let Err(e) = selected {
            values.release_checked()?;
            return Err(e);
        }
        Ok(values)
    }
    #[cfg(feature = "join-read-extension")]
    fn copy_join_values<'a>(
        row: &samueldb_model::Record<'_, 'a>,
        ids: &[[u8; 16]],
        g: &mut RequestGrant<'a>,
    ) -> Result<crate::transaction::Q0Row<'a>> {
        let mut values = g.try_retained_vector(units(ids.len())?)?;
        let result = (|| {
            for id in ids {
                let value = select_value(row, *id, g)?.copy_charged(g)?;
                if let Err(value) = values.try_push_owned(value) {
                    value.release_checked()?;
                    return Err(exhausted());
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            crate::transaction::release_q0_row(values)?;
            return Err(e);
        }
        Ok(values)
    }
    #[cfg(feature = "join-read-extension")]
    fn copy_join_row<'a>(
        row: &samueldb_model::Record<'_, 'a>,
        fields: samueldb_security::Q0JoinFieldRequest<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<crate::transaction::Q0JoinScanRow<'a>> {
        let equality = select_value(row, fields.equality, g)?.copy_charged(g)?;
        let residual = match copy_join_values(row, fields.residual, g) {
            Ok(v) => v,
            Err(e) => {
                equality.release_checked()?;
                return Err(e);
            }
        };
        let predicate = match copy_join_values(row, fields.predicate, g) {
            Ok(v) => v,
            Err(e) => {
                equality
                    .release_checked()
                    .and(crate::transaction::release_q0_row(residual))?;
                return Err(e);
            }
        };
        let projection = match copy_join_values(row, fields.projection, g) {
            Ok(v) => v,
            Err(e) => {
                equality
                    .release_checked()
                    .and(crate::transaction::release_q0_row(residual))
                    .and(crate::transaction::release_q0_row(predicate))?;
                return Err(e);
            }
        };
        Ok(crate::transaction::Q0JoinScanRow::new(
            equality, residual, predicate, projection,
        ))
    }
    // Fixed-size owner stack carrier. Keep the owned join tuple inline;
    // boxing would introduce an uncharged heap allocation.
    #[cfg_attr(feature = "join-read-extension", allow(clippy::large_enum_variant))]
    enum ScannedFields<'r, 'a> {
        Projection(crate::transaction::Q0ScanRow<'r, 'a>),
        Aggregate(crate::transaction::Q0AggregateScanRow<'r, 'a>),
        Grouped(crate::transaction::Q0GroupedScanRow<'r, 'a>),
        Ordered(crate::transaction::Q0OrderScanRow<'r, 'a>),
        #[cfg(feature = "join-read-extension")]
        Join(crate::transaction::Q0JoinScanRow<'a>),
    }
    impl ScannedFields<'_, '_> {
        fn release_checked(self) -> Result<()> {
            match self {
                Self::Projection(row) => row.release_checked(),
                Self::Aggregate(row) => row.release_checked(),
                Self::Grouped(row) => row.release_checked(),
                Self::Ordered(row) => row.release_checked(),
                #[cfg(feature = "join-read-extension")]
                Self::Join(row) => row.release_checked(),
            }
        }
    }
    impl<'a, P: VolatileStorePort<'a>> RelationScanner<'_, '_, '_, 'a, P> {
        fn checkpoint_current(&self) -> Result<()> {
            if self.failed {
                return Err(denied());
            }
            self.inventory
                .attempt
                .validate_current(self.inventory.permit)
        }
        fn next_fields(
            &mut self,
            g: &mut RequestGrant<'a>,
        ) -> Result<Option<ScannedFields<'_, 'a>>> {
            if !self.inventory.attempt.lineage().matches_grant(g) {
                self.failed = true;
                return Err(denied());
            }
            if let Err(e) = self
                .inventory
                .attempt
                .validate_current(self.inventory.permit)
            {
                self.failed = true;
                return Err(e);
            }
            match self.advance(g) {
                Ok(false) => {
                    if let Err(e) = self
                        .inventory
                        .attempt
                        .validate_current(self.inventory.permit)
                    {
                        self.failed = true;
                        return Err(e);
                    }
                    return Ok(None);
                }
                Err(e) => {
                    self.failed = true;
                    return Err(e);
                }
                Ok(true) => {}
            }
            // Any row-side refusal is terminal; a trusted evaluator cannot
            // accidentally retry a partial row as if no failure occurred.
            self.failed = true;
            self.inventory
                .attempt
                .validate_current(self.inventory.permit)?;
            let next_index = self.index.checked_add(1).ok_or_else(exhausted)?;
            let next_seen = self.seen.checked_add(1).ok_or_else(exhausted)?;
            let page = self.page.as_ref().ok_or_else(corrupt)?;
            let entry = page.rows.as_slice().get(self.index).ok_or_else(corrupt)?;
            let RowOrValue::Row(row) = &entry.value else {
                return Err(corrupt());
            };
            let row = match &self.inventory.authorized {
                InventoryAuthorization::Projection(auth) => {
                    let fields = auth.request();
                    let pred = select_values(row, fields.predicate, g)?;
                    let proj = match select_values(row, fields.projection, g) {
                        Ok(p) => p,
                        Err(e) => {
                            pred.release_checked()?;
                            return Err(e);
                        }
                    };
                    ScannedFields::Projection(crate::transaction::Q0ScanRow::new(pred, proj))
                }
                InventoryAuthorization::Aggregate(auth) => {
                    let operands = auth.request().operands;
                    // COUNT(*) has genuinely no operand backing or allocation.
                    let values = if operands.is_empty() {
                        None
                    } else {
                        Some(select_values(row, operands, g)?)
                    };
                    ScannedFields::Aggregate(crate::transaction::Q0AggregateScanRow::new(values))
                }
                InventoryAuthorization::Grouped(auth) => {
                    let fields = auth.request();
                    // Independently authorized key reference. If it is also
                    // an authorized operand, lend the same decoded value,
                    // without another lookup/physical field access.
                    let key = select_value(row, fields.group_key, g)?;
                    let operands = if fields.operands.is_empty() {
                        None
                    } else {
                        let mut values = g.try_retained_vector(units(fields.operands.len())?)?;
                        let selected = (|| {
                            for id in fields.operands {
                                g.consume_work(1)?;
                                values.try_push(if *id == fields.group_key {
                                    key
                                } else {
                                    select_value(row, *id, g)?
                                })?;
                            }
                            Ok(())
                        })();
                        if let Err(e) = selected {
                            values.release_checked()?;
                            return Err(e);
                        }
                        Some(values)
                    };
                    ScannedFields::Grouped(crate::transaction::Q0GroupedScanRow::new(key, operands))
                }
                #[cfg(feature = "join-read-extension")]
                InventoryAuthorization::Join(auth) => {
                    let fields = auth.request();
                    ScannedFields::Join(copy_join_row(row, fields, g)?)
                }
                InventoryAuthorization::Ordered(auth) => {
                    let fields = auth.request();
                    let rank = select_value(row, fields.ranking_key, g)?;
                    let pred = select_values(row, fields.predicate, g)?;
                    let proj = match select_values(row, fields.projection, g) {
                        Ok(p) => p,
                        Err(e) => {
                            pred.release_checked()?;
                            return Err(e);
                        }
                    };
                    ScannedFields::Ordered(crate::transaction::Q0OrderScanRow::new(
                        pred, proj, rank,
                    ))
                }
            };
            if let Err(e) = self
                .inventory
                .attempt
                .validate_current(self.inventory.permit)
            {
                row.release_checked()?;
                return Err(e);
            }
            self.index = next_index;
            self.seen = next_seen;
            self.failed = false;
            Ok(Some(row))
        }
    }
    /// Exact replay state machine; private right child never leaves its outer
    /// ordinal. The original left borrow remains pinned across replays.
    #[cfg(feature = "join-read-extension")]
    pub(crate) struct JoinScanner<'r, 'p, 'h, 'a, P: VolatileStorePort<'a>> {
        left: Option<RelationScanner<'r, 'p, 'h, 'a, P>>,
        right: Option<RelationScanner<'r, 'p, 'h, 'a, P>>,
        right_descriptor: &'r ModelDescriptor<'r, 'h, 'a>,
        right_auth: &'r samueldb_security::AuthorizedQ0JoinAttemptFields<'r, 'p, 'a>,
        budget: Quantities,
        ordinal: u64,
        completed: u64,
        right_eof: bool,
        left_eof: bool,
        failed: bool,
        drain_failed: bool,
    }
    #[cfg(feature = "join-read-extension")]
    impl<'r, 'p, 'h, 'a, P: VolatileStorePort<'a>> JoinScanner<'r, 'p, 'h, 'a, P> {
        pub(crate) fn new(
            left: RelationScanner<'r, 'p, 'h, 'a, P>,
            right_descriptor: &'r ModelDescriptor<'r, 'h, 'a>,
            right_auth: &'r samueldb_security::AuthorizedQ0JoinAttemptFields<'r, 'p, 'a>,
            budget: Quantities,
        ) -> Self {
            Self {
                left: Some(left),
                right: None,
                right_descriptor,
                right_auth,
                budget,
                ordinal: 0,
                completed: 0,
                right_eof: false,
                left_eof: false,
                failed: false,
                drain_failed: false,
            }
        }
        fn row(
            scanner: &mut RelationScanner<'r, 'p, 'h, 'a, P>,
            g: &mut RequestGrant<'a>,
        ) -> Result<Option<crate::transaction::Q0JoinScanRow<'a>>> {
            match scanner.next_fields(g)? {
                None => Ok(None),
                Some(ScannedFields::Join(row)) => Ok(Some(row)),
                Some(other) => {
                    other.release_checked()?;
                    Err(denied())
                }
            }
        }
        pub(crate) fn close(mut self) -> Result<bool> {
            let right = self.right.take().map_or(Ok(false), RelationScanner::close);
            let left = self.left.take().ok_or_else(denied)?.close();
            right?;
            let left_complete = left?;
            if self.drain_failed {
                return Err(crate::unavailable());
            }
            Ok(left_complete && self.left_eof && self.ordinal == self.completed && !self.failed)
        }
    }
    #[cfg(feature = "join-read-extension")]
    impl<'a, P: VolatileStorePort<'a>> crate::transaction::Q0JoinScanner<'a>
        for JoinScanner<'_, '_, '_, 'a, P>
    {
        fn checkpoint(&self) -> Result<()> {
            if self.failed {
                return Err(denied());
            }
            self.left.as_ref().ok_or_else(denied)?.checkpoint_current()
        }
        fn next_left(
            &mut self,
            g: &mut RequestGrant<'a>,
        ) -> Result<Option<crate::transaction::Q0JoinScanRow<'a>>> {
            self.checkpoint()?;
            self.failed = true;
            if self.ordinal != self.completed || self.right.is_some() || self.left_eof {
                return Err(denied());
            }
            let left = self.left.as_mut().ok_or_else(denied)?;
            let row = Self::row(left, g)?;
            let Some(row) = row else {
                self.left_eof = true;
                self.failed = false;
                return Ok(None);
            };
            let next = match self.ordinal.checked_add(1) {
                Some(v) => v,
                None => {
                    row.release_checked()?;
                    return Err(exhausted());
                }
            };
            let i = &left.inventory;
            let opened = PrivateRelationInventory::open(
                i.store,
                i.permit,
                i.pin,
                self.right_descriptor,
                InventoryAuthorization::Join(self.right_auth),
                i.attempt,
                i.stamp,
                self.budget,
                g,
            );
            let right = match opened {
                Ok(v) => v,
                Err(f) => {
                    row.release_checked()?;
                    return Err(f.error);
                }
            };
            self.right = Some(RelationScanner::new(right, left.page_limit));
            self.ordinal = next;
            self.right_eof = false;
            self.failed = false;
            Ok(Some(row))
        }
        fn next_right(
            &mut self,
            g: &mut RequestGrant<'a>,
        ) -> Result<Option<crate::transaction::Q0JoinScanRow<'a>>> {
            self.checkpoint()?;
            self.failed = true;
            if self.ordinal == self.completed || self.right_eof {
                return Err(denied());
            }
            let right = self.right.as_mut().ok_or_else(denied)?;
            let row = Self::row(right, g)?;
            if row.is_none() {
                let right = self.right.take().ok_or_else(denied)?;
                // Exact drained EOF consumed here, before returning terminal
                // None to evaluator/unmatched decision.
                self.drain_failed = true;
                if !right.close()? {
                    return Err(corrupt());
                }
                self.drain_failed = false;
                self.right_eof = true;
            }
            self.failed = false;
            Ok(row)
        }
        fn finish_outer(&mut self, g: &mut RequestGrant<'a>) -> Result<()> {
            self.checkpoint()?;
            self.failed = true;
            let left = self.left.as_ref().ok_or_else(denied)?;
            if !left.inventory.attempt.lineage().matches_grant(g)
                || !self.right_eof
                || self.right.is_some()
                || self.ordinal != self.completed.checked_add(1).ok_or_else(exhausted)?
            {
                return Err(denied());
            }
            g.consume_work(1)?;
            self.completed = self.ordinal;
            self.failed = false;
            Ok(())
        }
    }
    impl<'a, P: VolatileStorePort<'a>> crate::transaction::Q0Scanner<'a>
        for RelationScanner<'_, '_, '_, 'a, P>
    {
        fn checkpoint(&self) -> Result<()> {
            self.checkpoint_current()
        }
        fn row_bound(&self) -> u64 {
            self.inventory.count
        }
        fn next(
            &mut self,
            g: &mut RequestGrant<'a>,
        ) -> Result<Option<crate::transaction::Q0ScanRow<'_, 'a>>> {
            if !matches!(
                &self.inventory.authorized,
                InventoryAuthorization::Projection(_)
            ) {
                self.failed = true;
                return Err(denied());
            }
            match self.next_fields(g)? {
                None => Ok(None),
                Some(ScannedFields::Projection(row)) => Ok(Some(row)),
                Some(other) => {
                    other.release_checked()?;
                    Err(denied())
                }
            }
        }
    }
    impl<'a, P: VolatileStorePort<'a>> crate::transaction::Q0AggregateScanner<'a>
        for RelationScanner<'_, '_, '_, 'a, P>
    {
        fn checkpoint(&self) -> Result<()> {
            self.checkpoint_current()
        }
        fn next(
            &mut self,
            g: &mut RequestGrant<'a>,
        ) -> Result<Option<crate::transaction::Q0AggregateScanRow<'_, 'a>>> {
            if !matches!(
                &self.inventory.authorized,
                InventoryAuthorization::Aggregate(_)
            ) {
                self.failed = true;
                return Err(denied());
            }
            match self.next_fields(g)? {
                None => Ok(None),
                Some(ScannedFields::Aggregate(row)) => Ok(Some(row)),
                Some(other) => {
                    other.release_checked()?;
                    Err(denied())
                }
            }
        }
    }
    impl<'a, P: VolatileStorePort<'a>> crate::transaction::Q0OrderScanner<'a>
        for RelationScanner<'_, '_, '_, 'a, P>
    {
        fn checkpoint(&self) -> Result<()> {
            self.checkpoint_current()
        }
        fn row_bound(&self) -> u64 {
            self.inventory.count
        }
        fn next(
            &mut self,
            g: &mut RequestGrant<'a>,
        ) -> Result<Option<crate::transaction::Q0OrderScanRow<'_, 'a>>> {
            if !matches!(
                &self.inventory.authorized,
                InventoryAuthorization::Ordered(_)
            ) {
                self.failed = true;
                return Err(denied());
            }
            match self.next_fields(g)? {
                None => Ok(None),
                Some(ScannedFields::Ordered(row)) => Ok(Some(row)),
                Some(other) => {
                    other.release_checked()?;
                    Err(denied())
                }
            }
        }
    }
    impl<'a, P: VolatileStorePort<'a>> crate::transaction::Q0GroupedScanner<'a>
        for RelationScanner<'_, '_, '_, 'a, P>
    {
        fn checkpoint(&self) -> Result<()> {
            self.checkpoint_current()
        }
        fn next(
            &mut self,
            g: &mut RequestGrant<'a>,
        ) -> Result<Option<crate::transaction::Q0GroupedScanRow<'_, 'a>>> {
            if !matches!(
                &self.inventory.authorized,
                InventoryAuthorization::Grouped(_)
            ) {
                self.failed = true;
                return Err(denied());
            }
            match self.next_fields(g)? {
                None => Ok(None),
                Some(ScannedFields::Grouped(row)) => Ok(Some(row)),
                Some(other) => {
                    other.release_checked()?;
                    Err(denied())
                }
            }
        }
    }
}

/// Trusted static adapter qualification of an inert stable namespace selector.
/// No name-based lookup, raw-name ObjectRef fallback, second descriptor
/// fetch, or caller-issued handle. The original captured Catalog supplies
/// the exact authorized descriptor from which Model mints opaque custody.
#[cfg(feature = "k1-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn with_k1_selected<'p, 'a, T>(
    permit: &OperationPermit<'_, 'a>,
    principal: &LocalPrincipal<'p, 'a, '_>,
    root: &CatalogRoot<'p, 'a>,
    epoch: u64,
    expected: [u8; 16],
    g: &mut RequestGrant<'a>,
    finish: impl FnOnce(
        &ModelDescriptor<'_, 'p, 'a>,
        &samueldb_model::ObjectHandle<'p, 'a>,
        &mut RequestGrant<'a>,
    ) -> Result<T>,
) -> Result<T> {
    principal.precheck_k1_reference(permit, expected, g)?;
    let view = root
        .lookup_read_id_bytes(permit, epoch, expected, g)?
        .ok_or_else(denied)?;
    let bytes = view.name_bytes();
    g.consume_work(units(bytes.len())?)?;
    let observed = core::str::from_utf8(bytes).map_err(|_| corrupt())?;
    let auth = principal.authorize_owner_object(
        permit,
        Action::Get,
        view.instance_identity(),
        observed,
        view.id().bytes(),
        g,
    )?;
    auth.validate_current()?;
    let desc = model::project_read_reference(view, g)?;
    if desc.kind() != ModelKind::Kv {
        return Err(denied());
    }
    let object = ObjectRef::Handle(desc.object_handle()?);
    let ObjectRef::Handle(handle) = &object else {
        return Err(denied());
    };
    if handle.id().bytes() != expected
        || handle.kind() != ModelKind::Kv
        || handle.captured_epoch() != epoch
    {
        return Err(denied());
    }
    finish(&desc, handle, g)
}

/// Same existing native Get member validation, one actual counted borrow over
/// the original immutable ObjectData, not a Query scan or public Get result.
/// This volatile reference provider validates canonical members, not an index
/// lookup. A distinct point proof is issued only after actual child drain.
#[cfg(feature = "k1-read-extension")]
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "g1-v")]
pub(crate) fn k1_native_get<'p, 'a, P: VolatileStorePort<'a>>(
    store: &P,
    permit: &OperationPermit<'_, 'a>,
    pin: &P::ReadPin,
    stamp: SnapshotStamp,
    desc: &ModelDescriptor<'_, 'p, 'a>,
    key: &Key<'a>,
    proof: &samueldb_security::AuthorizedK1Point<'_, '_, 'a>,
    attempt: &samueldb_core::Q0AttemptPermit<'_, 'a>,
    member_budget: Quantities,
    g: &mut RequestGrant<'a>,
) -> Result<Option<CommittedEntry<'p, 'a>>> {
    desc.validate_key(key, g)?;
    let name = descriptor_name(desc, g)?;
    proof.check_current_attempt(
        permit,
        attempt,
        desc.view().instance_identity(),
        name,
        desc.view().id().bytes(),
        stamp,
        g,
    )?;
    let mut base = load_base_checked(
        store,
        permit,
        pin,
        stamp,
        desc,
        proof.authorized_use(),
        Action::Get,
        member_budget,
        g,
        || attempt.validate_current(permit),
    )?;
    // Locate the already validated exact key; no alternate spelling/type,
    // search of another namespace, public Get, second pin or result.
    let result = (|| {
        let mut found = None;
        for (i, row) in base.as_slice().iter().enumerate() {
            attempt.validate_current(permit)?;
            match compare_keys(desc.key_descriptor()?, &row.key, key, g)? {
                Ordering::Equal => {
                    found = Some(i);
                    break;
                }
                Ordering::Greater => break,
                Ordering::Less => {}
            }
        }
        let Some(i) = found else { return Ok(None) };
        let row = base.swap_remove_owned(i).ok_or_else(corrupt)?;
        let RowOrValue::Value(v) = row.value else {
            row.key.release_checked()?;
            return Err(corrupt());
        };
        if matches!(v, model::Value::Null)
            || !attempt.lineage().matches_buffer(&base)
            || !v.matches_attempt(attempt.lineage())
            || !row.key.matches_attempt(attempt.lineage())
        {
            let cleanup = row.key.release_checked().and(v.release_checked());
            return cleanup.and(Err(corrupt()));
        }
        let entry = model::validate_found(
            desc,
            key,
            row.key,
            RowOrValue::Value(v),
            Visibility::Committed(row.position),
            ReadCut::Reader {
                frontier: stamp.frontier(),
            },
            g,
        )?;
        CommittedEntry::from_checked(entry, stamp.frontier()).map(Some)
    })();
    let mut settled = Ok(());
    while let Some(i) = base.as_slice().len().checked_sub(1) {
        let row = base.swap_remove_owned(i).ok_or_else(corrupt)?;
        settled = settled.and(row.key.release_checked());
        match row.value {
            RowOrValue::Value(v) => settled = settled.and(v.release_checked()),
            RowOrValue::Row(r) => settled = settled.and(r.release_checked()),
        }
    }
    let settled = settled.and(base.release_checked());
    match (result, settled) {
        (Ok(v), Ok(())) => Ok(v),
        (Err(e), Ok(())) => Err(e),
        (Ok(Some(entry)), Err(e)) => {
            release_k1_entry(entry)?;
            Err(e)
        }
        (_, Err(e)) => Err(e),
    }
}

#[cfg(feature = "k1-read-extension")]
#[cfg(feature = "g1-v")]
pub(crate) fn release_k1_entry(entry: CommittedEntry<'_, '_>) -> Result<()> {
    let (key, value, _) = entry.into_entry().into_parts();
    key.release_checked().and(match value {
        RowOrValue::Value(v) => v.release_checked(),
        RowOrValue::Row(r) => r.release_checked(),
    })
}

#[cfg(feature = "d1c-id1")]
pub(crate) fn validate_candidate_cut(
    frontier: u64,
    catalog_epoch: u64,
    high_water: u128,
) -> samueldb_error::Result<()> {
    if catalog_epoch > frontier || high_water == 0 {
        Err(crate::replay_corrupt())
    } else {
        Ok(())
    }
}
