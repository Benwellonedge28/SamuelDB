//! Assemble a complete, independently charged volatile successor. Preserve
//! every untouched physical member exactly, interpret only keys of staged
//! objects under the original Catalog descriptor, and never invent a receipt.
//! The owning transaction calls provider prepare/publish once after this
//! private builder succeeds; it alone maps InstalledRootEvidence to a result.
#[cfg(feature = "g1-v")]
use crate::isolation::{copy_member_owned, with_members};
#[cfg(feature = "g1-v")]
use crate::state::{DataEffect, Stage};
#[cfg(feature = "g1-v")]
use core::cmp::Ordering;
#[cfg(feature = "g1-v")]
use samueldb_catalog::{CatalogRoot, DescriptorView, ObjectId};
#[cfg(feature = "g1-v")]
use samueldb_core::{
    context::{OperationPermit, PortPhase},
    ChargedBuffer, RequestGrant, SnapshotStamp,
};
#[cfg(feature = "g1-v")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "g1-v")]
use samueldb_model::{compare_keys, Key, RowOrValue, TypeDescriptor};
#[cfg(feature = "g1-v")]
use samueldb_resource::Quantities;
#[cfg(feature = "g1-v")]
use samueldb_security::LocalPrincipal;
#[cfg(feature = "g1-v")]
use samueldb_storage_api::{
    admit, BoundG1vEncoder, CodecRequest, Direction, G1vTypedDecoder, InstalledRootEvidence,
    MemberAccessScope, PhysicalMemberShape, PreparedRootBuilder, PreparedRootPayload, ScopeStatus,
    VolatileStorePort,
};

#[cfg(feature = "g1-v")]
pub(crate) struct CommitInputs<'r, 'p, 'h, 'a, S: VolatileStorePort<'a>> {
    pub(crate) store: &'r S,
    pub(crate) permit: &'r OperationPermit<'p, 'a>,
    pub(crate) writer: &'r S::Writer,
    pub(crate) base: SnapshotStamp,
    pub(crate) stage: &'r Stage<'h, 'a>,
    pub(crate) catalog: &'r CatalogRoot<'h, 'a>,
    pub(crate) principal: &'r LocalPrincipal<'h, 'a, 'h>,
    pub(crate) encoder: &'r BoundG1vEncoder<'h>,
    pub(crate) member_budget: Quantities,
}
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
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
#[cfg(feature = "g1-v")]
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| overflow())
}

#[cfg(feature = "g1-v")]
fn descriptor<'r, 'h, 'a, S: VolatileStorePort<'a>>(
    inputs: &CommitInputs<'r, '_, 'h, 'a, S>,
    id: ObjectId,
    grant: &mut RequestGrant<'a>,
) -> Result<DescriptorView<'r, 'h, 'a>> {
    inputs
        .catalog
        .lookup_id_for_maintenance(inputs.permit, inputs.base.catalog_epoch(), id, grant)?
        .ok_or_else(corrupt)
}
#[cfg(feature = "g1-v")]
fn key_descriptor(
    view: &DescriptorView<'_, '_, '_>,
    grant: &mut RequestGrant<'_>,
) -> Result<TypeDescriptor> {
    if let Some(spec) = view.kv_spec() {
        Ok(spec.key())
    } else {
        view.relation_layout(grant)?
            .ok_or_else(corrupt)?
            .key_descriptor()
    }
}
#[cfg(feature = "g1-v")]
fn compare_effect<'h, 'a, S: VolatileStorePort<'a>>(
    inputs: &CommitInputs<'_, '_, 'h, 'a, S>,
    a: &DataEffect<'h, 'a>,
    b: &DataEffect<'h, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    g.consume_work(1)?;
    let order = a.object_id.cmp(&b.object_id);
    if order != Ordering::Equal {
        return Ok(order);
    }
    let view = descriptor(inputs, a.object_id, g)?;
    compare_keys(key_descriptor(&view, g)?, &a.key, &b.key, g)
}
#[cfg(feature = "g1-v")]
fn sorted_effects<'h, 'a, S: VolatileStorePort<'a>>(
    inputs: &CommitInputs<'_, '_, 'h, 'a, S>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<usize>>> {
    let effects = inputs.stage.effects();
    let mut order = g.try_retained_vector(units(effects.len())?)?;
    for i in 0..effects.len() {
        order.try_push(i)?;
        let mut j = i;
        while j != 0 {
            let left = order.as_slice()[j - 1];
            let right = order.as_slice()[j];
            match compare_effect(inputs, &effects[left], &effects[right], g)? {
                Ordering::Less => break,
                Ordering::Equal => return Err(corrupt()),
                Ordering::Greater => order.as_mut_slice().swap(j - 1, j),
            }
            j -= 1;
        }
    }
    Ok(order)
}

#[cfg(feature = "g1-v")]
struct Output<'a> {
    builder: PreparedRootBuilder<'a>,
    next: u64,
}
#[cfg(feature = "g1-v")]
impl<'a> Output<'a> {
    fn append(
        &mut self,
        shape: PhysicalMemberShape,
        bytes: ChargedBuffer<'a, Vec<u8>>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let next = self.next.checked_add(1).ok_or_else(overflow)?;
        self.builder.append(self.next, shape, bytes, g)?;
        self.next = next;
        Ok(())
    }
}
#[cfg(feature = "g1-v")]
fn bytes_owned<'a>(bytes: &[u8], g: &mut RequestGrant<'a>) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let len = units(bytes.len())?;
    g.consume_work(len)?;
    let mut out = g.try_retained_vector(len)?;
    for byte in bytes {
        out.try_push(*byte)?;
    }
    Ok(out)
}
#[cfg(feature = "g1-v")]
fn append_create<'h, 'a, S: VolatileStorePort<'a>>(
    inputs: &CommitInputs<'_, '_, 'h, 'a, S>,
    out: &mut Output<'a>,
    frontier: u64,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    let prepared = inputs.stage.ddl().ok_or_else(corrupt)?;
    let view =
        prepared.descriptor_for_writer(inputs.permit, inputs.catalog, inputs.base.frontier(), g)?;
    let object_id = view.id().bytes();
    let creation_epoch = view.creation_epoch();
    let name_bytes = units(view.name_bytes().len())?;
    let name = bytes_owned(view.name_bytes(), g)?;
    if let Some(kv) = view.kv_spec() {
        out.append(
            PhysicalMemberShape::KvHeader {
                object_id,
                creation_epoch,
                creation_position: frontier,
                key_type_code: kv.key().declared().code(),
                value_type_code: kv.value().declared().code(),
                name_bytes,
            },
            name,
            g,
        )?;
    } else {
        let layout = view.relation_layout(g)?.ok_or_else(corrupt)?;
        let field_count = units(layout.fields().len())?;
        let primary_field_id = layout.primary().field_id();
        out.append(
            PhysicalMemberShape::RelationHeader {
                object_id,
                creation_epoch,
                creation_position: frontier,
                primary_field_id,
                field_count,
                name_bytes,
            },
            name,
            g,
        )?;
        for (ordinal, field) in layout.fields().iter().enumerate() {
            let bytes = view.field_name(ordinal).ok_or_else(corrupt)?;
            let name_bytes = units(bytes.len())?;
            let owned = bytes_owned(bytes, g)?;
            out.append(
                PhysicalMemberShape::RelationField {
                    object_id,
                    field_ordinal: units(ordinal)?,
                    field_id: field.field_id(),
                    type_code: field.declared().code(),
                    nullable: field.nullable(),
                    name_bytes,
                },
                owned,
                g,
            )?;
        }
    }
    Ok(())
}

#[cfg(feature = "g1-v")]
fn append_effect<'h, 'a, S: VolatileStorePort<'a>>(
    inputs: &CommitInputs<'_, '_, 'h, 'a, S>,
    effect: &DataEffect<'h, 'a>,
    out: &mut Output<'a>,
    frontier: u64,
    base_seen: Option<u64>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    if effect.base_position != base_seen {
        return Err(corrupt());
    }
    let Some(value) = &effect.proposed else {
        if base_seen.is_none() {
            return Err(corrupt());
        }
        return Ok(());
    };
    let view = descriptor(inputs, effect.object_id, g)?;
    let key_desc = key_descriptor(&view, g)?;
    let scalar = admit(
        ScopeStatus::Admitted,
        CodecRequest::G1vScalar,
        Direction::Encode,
    )?;
    let key = inputs
        .encoder
        .encode_scalar(&scalar, key_desc, &effect.key, g)?;
    let (val, relation) = match value {
        RowOrValue::Value(value) => {
            let kv = view.kv_spec().ok_or_else(corrupt)?;
            (
                inputs
                    .encoder
                    .encode_scalar(&scalar, kv.value(), value, g)?,
                false,
            )
        }
        RowOrValue::Row(row) => {
            let layout = view.relation_layout(g)?.ok_or_else(corrupt)?;
            let route = admit(
                ScopeStatus::Admitted,
                CodecRequest::G1vDescriptorRow,
                Direction::Encode,
            )?;
            (
                inputs
                    .encoder
                    .encode_row(&route, &layout, row, &effect.key, g)?,
                true,
            )
        }
    };
    let key_bytes = units(key.as_slice().len())?;
    let value_bytes = units(val.as_slice().len())?;
    let total = key_bytes.checked_add(value_bytes).ok_or_else(overflow)?;
    g.consume_work(total)?;
    let mut joined = g.try_retained_vector(total)?;
    for b in key.as_slice().iter().chain(val.as_slice()) {
        joined.try_push(*b)?
    }
    // These earlier buffers' checked settlement is independent of joined backing.
    let key_released = key.release_checked();
    let value_released = val.release_checked();
    key_released.and(value_released)?;
    let object_id = effect.object_id.bytes();
    let shape = if relation {
        PhysicalMemberShape::RelationRow {
            object_id,
            visible_commit_position: frontier,
            key_bytes,
            value_bytes,
        }
    } else {
        PhysicalMemberShape::KvEntry {
            object_id,
            visible_commit_position: frontier,
            key_bytes,
            value_bytes,
        }
    };
    out.append(shape, joined, g)
}

#[cfg(feature = "g1-v")]
fn creation_count<'h, 'a, S: VolatileStorePort<'a>>(
    inputs: &CommitInputs<'_, '_, 'h, 'a, S>,
    g: &mut RequestGrant<'a>,
) -> Result<u64> {
    let Some(prepared) = inputs.stage.ddl() else {
        return Ok(0);
    };
    let view =
        prepared.descriptor_for_writer(inputs.permit, inputs.catalog, inputs.base.frontier(), g)?;
    let fields = match view.relation_layout(g)? {
        Some(layout) => units(layout.fields().len())?,
        None => 0,
    };
    fields.checked_add(1).ok_or_else(overflow)
}

/// The original writer already owns its base pin. An independently admitted
/// maintenance child covers the complete physical inventory and is disposed
/// by with_members before this result is returned. No unrelated logical key
/// or value is decoded merely to copy bytes.
#[cfg(feature = "g1-v")]
pub(crate) fn prepare_payload<'h, 'a, S: VolatileStorePort<'a>>(
    inputs: CommitInputs<'_, '_, 'h, 'a, S>,
    g: &mut RequestGrant<'a>,
) -> Result<PreparedRootPayload<'a>> {
    if inputs.permit.phase() != PortPhase::Commit {
        return Err(denied());
    }
    inputs.permit.validate_current()?;
    let maintenance = inputs.principal.authorize_maintenance_copy(inputs.permit)?;
    maintenance.validate_current()?;
    inputs
        .catalog
        .validate_maintenance(inputs.permit, inputs.base.catalog_epoch(), g)?;
    if inputs.stage.is_empty() {
        return Err(invalid());
    }
    if inputs.stage.ddl().is_some() && !inputs.stage.effects().is_empty() {
        return Err(corrupt());
    }
    let frontier = inputs.base.frontier().checked_add(1).ok_or_else(overflow)?;
    let pin = inputs.store.writer_base_pin(inputs.permit, inputs.writer)?;
    let sorted = sorted_effects(&inputs, g)?;
    let effects = inputs.stage.effects();
    let extra = creation_count(&inputs, g)?;
    let result = with_members(
        inputs.store,
        inputs.permit,
        pin,
        MemberAccessScope::MaintenanceCopy,
        inputs.member_budget,
        g,
        |borrow, g| {
            let count = inputs.store.inventory_len(inputs.permit, borrow)?;
            let mut final_count = count.checked_add(extra).ok_or_else(overflow)?;
            for effect in effects {
                g.consume_work(1)?;
                match (effect.base_position, effect.proposed.as_ref()) {
                    (None, Some(_)) => {
                        final_count = final_count.checked_add(1).ok_or_else(overflow)?
                    }
                    (Some(_), None) => {
                        final_count = final_count.checked_sub(1).ok_or_else(corrupt)?
                    }
                    (Some(_), Some(_)) => {}
                    (None, None) => return Err(corrupt()),
                }
            }
            let mut out = Output {
                builder: PreparedRootBuilder::new(inputs.base, final_count, g)?,
                next: 0,
            };
            let mut created = false;
            let mut data_seen = false;
            let mut at = 0usize;
            let mut previous_target: Option<(ObjectId, Key<'a>, TypeDescriptor)> = None;
            for ordinal in 0..count {
                g.consume_work(1)?;
                let shape = inputs.store.member_shape(inputs.permit, borrow, ordinal)?;
                let bytes =
                    copy_member_owned(inputs.store, inputs.permit, borrow, ordinal, shape, g)?;
                if shape.is_catalog() {
                    if data_seen {
                        return Err(corrupt());
                    }
                    out.append(shape, bytes, g)?;
                    continue;
                }
                data_seen = true;
                if extra != 0 && !created {
                    append_create(&inputs, &mut out, frontier, g)?;
                    created = true;
                }
                let object_id = shape.object_id();
                // Identify only an object for which this original writer admitted
                // an actual staged effect. All other data remains uninterpreted.
                let mut target = None;
                for effect in effects {
                    g.consume_work(1)?;
                    if effect.object_id.bytes() == object_id {
                        target = Some(effect.object_id);
                        break;
                    }
                }
                let (position, key_bytes) = match shape {
                    PhysicalMemberShape::RelationRow {
                        visible_commit_position,
                        key_bytes,
                        ..
                    }
                    | PhysicalMemberShape::KvEntry {
                        visible_commit_position,
                        key_bytes,
                        ..
                    } => (visible_commit_position, key_bytes),
                    _ => return Err(corrupt()),
                };
                if position == 0 || position > inputs.base.frontier() {
                    return Err(corrupt());
                }
                let old_key = if let Some(id) = target {
                    let view = descriptor(&inputs, id, g)?;
                    // The catalog/model owner, not the shape tag or bytes,
                    // defines the targeted object's relation/KV key domain.
                    if view.kv_spec().is_some()
                        != matches!(shape, PhysicalMemberShape::KvEntry { .. })
                    {
                        return Err(corrupt());
                    }
                    let descriptor = key_descriptor(&view, g)?;
                    let key_len = usize::try_from(key_bytes).map_err(|_| overflow())?;
                    let key = G1vTypedDecoder::decode_scalar(
                        &admit(
                            ScopeStatus::Admitted,
                            CodecRequest::G1vScalar,
                            Direction::Decode,
                        )?,
                        descriptor,
                        bytes.as_slice().get(..key_len).ok_or_else(corrupt)?,
                        g,
                    )?
                    .into_value();
                    if let Some((prior_id, prior, _)) = &previous_target {
                        if *prior_id == id
                            && compare_keys(descriptor, prior, &key, g)? != Ordering::Less
                        {
                            return Err(corrupt());
                        }
                    }
                    Some((id, key, descriptor))
                } else {
                    None
                };
                let mut replaced = false;
                while let Some(index) = sorted.as_slice().get(at) {
                    let effect = &effects[*index];
                    g.consume_work(1)?;
                    let mut order = effect.object_id.bytes().cmp(&object_id);
                    if order == Ordering::Equal {
                        let (_, key, descriptor) = old_key.as_ref().ok_or_else(corrupt)?;
                        order = compare_keys(*descriptor, &effect.key, key, g)?;
                    }
                    if order == Ordering::Greater {
                        break;
                    }
                    at = at.checked_add(1).ok_or_else(overflow)?;
                    if order == Ordering::Equal {
                        append_effect(&inputs, effect, &mut out, frontier, Some(position), g)?;
                        replaced = true;
                        break;
                    }
                    append_effect(&inputs, effect, &mut out, frontier, None, g)?;
                }
                if replaced {
                    bytes.release_checked()?;
                } else {
                    out.append(shape, bytes, g)?;
                }
                previous_target = old_key;
            }
            if extra != 0 && !created {
                append_create(&inputs, &mut out, frontier, g)?;
            }
            while let Some(index) = sorted.as_slice().get(at) {
                append_effect(&inputs, &effects[*index], &mut out, frontier, None, g)?;
                at = at.checked_add(1).ok_or_else(overflow)?;
            }
            if out.next != final_count {
                return Err(corrupt());
            }
            maintenance.validate_current()?;
            out.builder.seal(g)
        },
    );
    let released = sorted.release_checked();
    match (result, released) {
        (Ok(payload), Ok(())) => Ok(payload),
        (Err(e), Ok(())) => Err(e),
        (Ok(payload), Err(e)) => {
            payload.release_checked()?;
            Err(e)
        }
        (Err(_), Err(e)) => Err(e),
    }
}

/// Known volatile terminal result, never a durable barrier or exported retry
/// identity. Public callers cannot construct it from a typed stamp alone.
#[derive(Debug, Eq, PartialEq)]
#[cfg(feature = "g1-v")]
pub struct CommittedVolatile {
    stamp: SnapshotStamp,
}
#[cfg(feature = "g1-v")]
impl CommittedVolatile {
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn frontier(&self) -> u64 {
        self.stamp.frontier()
    }
    pub const fn catalog_epoch(&self) -> u64 {
        self.stamp.catalog_epoch()
    }
    pub(crate) fn from_installed<E: InstalledRootEvidence>(installed: &E) -> Self {
        Self {
            stamp: installed.stamp(),
        }
    }
}

/// Candidate decision and logical publication are distinct. Checked exact
/// record sequence cannot prove typed logical effect application.
#[cfg(feature = "d1c-id1")]
pub(crate) fn next_create_cut(
    frontier: u64,
    catalog_epoch: u64,
    position: u64,
) -> samueldb_error::Result<(u64, u64)> {
    let next = frontier
        .checked_add(1)
        .ok_or_else(crate::replay_exhausted)?;
    if position != next || catalog_epoch > frontier {
        return Err(crate::replay_corrupt());
    }
    Ok((
        position,
        catalog_epoch
            .checked_add(1)
            .ok_or_else(crate::replay_exhausted)?,
    ))
}

/// Exact candidate metadata, independent from native submission, descriptor
/// authority and coherent logical application.
#[cfg(feature = "d1c-id1")]
pub(crate) struct CheckedCreateBatch {
    pub(crate) first: crate::ReservationLocation,
    pub(crate) terminal: crate::TerminalCandidate,
    pub(crate) scan_digest: [u8; 32],
    pub(crate) next_frontier: u64,
    pub(crate) next_epoch: u64,
    tx: [u8; 16],
    digest: [u8; 32],
}
#[cfg(feature = "d1c-id1")]
impl CheckedCreateBatch {
    pub(crate) fn matches_terminal(
        &self,
        terminal: Option<samueldb_wal::TerminalIdentity>,
    ) -> bool {
        use samueldb_wal::TerminalIdentity;
        match (self.terminal, terminal) {
            (
                crate::TerminalCandidate::Committed { position, .. },
                Some(TerminalIdentity::Commit {
                    tx,
                    position: p,
                    digest,
                }),
            ) => p == position && tx == self.tx && digest == self.digest,
            (
                crate::TerminalCandidate::Aborted { reason, .. },
                Some(TerminalIdentity::Abort {
                    tx,
                    window: 1,
                    digest,
                    reason: r,
                }),
            ) => r == reason && tx == self.tx && digest == self.digest,
            _ => false,
        }
    }
}
/// A candidate create is exactly Begin, one reserved-catalog mutation and
/// Commit, or the independently selected standalone named Abort. Never
/// accept external intents, extra mutations, mismatched owner cuts or keys.
/// This is structural validation only; the descriptor byte comparison must
/// be driven by the separately approved typed owner descriptor contract.
#[cfg(feature = "d1c-id1")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn check_create_batch<'a>(
    b: crate::ReplayBinding<'_>,
    frontier: u64,
    epoch: u64,
    scan: &samueldb_wal::SegmentScan<'_, 'a>,
    first: u64,
    expected_descriptor: Option<&[u8]>,
    g: &mut samueldb_resource::RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<CheckedCreateBatch> {
    if scan.sealed() {
        return Err(crate::replay_denied());
    }
    let terminal = scan
        .records()
        .len()
        .checked_sub(1)
        .ok_or_else(crate::replay_corrupt)?;
    check_create_range(
        b,
        frontier,
        epoch,
        scan,
        first,
        terminal,
        expected_descriptor,
        g,
        cancel,
    )
}

/// Verify the complete logical create range inside an already checked sealed or
/// active scan. Historical typed replay and live selection share digest rules.
#[cfg(feature = "d1c-id1")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn check_create_range<'a>(
    b: crate::ReplayBinding<'_>,
    frontier: u64,
    epoch: u64,
    scan: &samueldb_wal::SegmentScan<'_, 'a>,
    first: u64,
    terminal_index: usize,
    expected_descriptor: Option<&[u8]>,
    g: &mut samueldb_resource::RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> samueldb_error::Result<CheckedCreateBatch> {
    use crate::{ReplayKey, ReservationLocation, TerminalCandidate};
    use samueldb_wal::Record;
    let checkpoint = || {
        if cancel.load(core::sync::atomic::Ordering::Acquire) {
            Err(crate::replay_error(samueldb_error::ErrorCode::Cancelled))
        } else {
            Ok(())
        }
    };
    checkpoint()?;
    crate::transaction::validate_selected_create(b)?;
    if !scan.same_ledger(g) || !scan.complete() || scan.context().store != b.key.store {
        return Err(crate::replay_denied());
    }
    let location = |ordinal| ReservationLocation {
        writer: scan.context().writer,
        object: scan.context().object,
        ordinal,
    };
    let start = usize::try_from(first).map_err(|_| crate::replay_exhausted())?;
    let records = scan
        .records()
        .get(start..=terminal_index)
        .ok_or_else(crate::replay_corrupt)?;
    for r in records {
        checkpoint()?;
        g.consume_work(1)?;
        if r.ordinal() < first {
            return Err(crate::replay_corrupt());
        }
    }
    let match_key = |key: samueldb_wal::OperationKey<'_>,
                     window: u64,
                     g: &mut samueldb_resource::RequestGrant<'a>|
     -> samueldb_error::Result<bool> {
        let n = u64::try_from(key.key.len()).map_err(|_| crate::replay_exhausted())?;
        g.consume_work(n.checked_add(1).ok_or_else(crate::replay_exhausted)?)?;
        checkpoint()?;
        Ok(ReplayKey {
            store: b.key.store,
            tenant: key.tenant,
            client: key.client,
            window,
            kind: key.kind,
            key: key.key,
        } == b.key)
    };
    let (terminal, next_frontier, next_epoch) = match records {
        [r] if expected_descriptor.is_none() => match r.record() {
            Record::Abort(a)
                if a.tx == b.tx
                    && a.digest == b.digest
                    && a.begin.is_none()
                    && match_key(a.key, a.window, g)? =>
            {
                crate::rollback::validate_abort_reason(a.reason)?;
                (
                    TerminalCandidate::Aborted {
                        reason: a.reason,
                        location: location(r.ordinal()),
                    },
                    frontier,
                    epoch,
                )
            }
            _ => return Err(crate::replay_corrupt()),
        },
        [rb, rm, rc] => {
            let (Record::Begin(begin), Record::Mutation(m), Record::Commit(c)) =
                (rb.record(), rm.record(), rc.record())
            else {
                return Err(crate::replay_corrupt());
            };
            let descriptor = expected_descriptor.ok_or_else(crate::replay_corrupt)?;
            if rb.ordinal() != first
                || begin.tx != b.tx
                || begin.digest != b.digest
                || begin.snapshot != frontier
                || begin.catalog_epoch != epoch
                || begin.policy_epoch != 0
                || !match_key(
                    begin.key.ok_or_else(crate::replay_corrupt)?,
                    begin.window,
                    g,
                )?
                || m.tx != b.tx
                || m.object != 1u128.to_be_bytes()
                || m.kind != 1
                || m.old_position.is_some()
                || m.value_kind != 1
                || c.tx != b.tx
                || c.digest != b.digest
                || c.first != first
                || c.last != rm.ordinal()
                || c.count != 2
            {
                return Err(crate::replay_corrupt());
            }
            let len = u64::try_from(descriptor.len()).map_err(|_| crate::replay_exhausted())?;
            g.check_input_bytes(len)?;
            g.consume_work(len)?;
            if m.value != descriptor
                || samueldb_wal::decode_bytes_atom(m.key, g, cancel)? != b.object
            {
                return Err(crate::replay_corrupt());
            }
            let request = samueldb_storage_api::encode_d1c_create_request(
                b.key.store,
                b.key.tenant,
                epoch,
                b.object,
                descriptor,
                g,
                cancel,
            )?;
            let recomputed = samueldb_wal::request_digest(request.as_slice(), g, cancel);
            request.release_checked()?;
            if recomputed? != b.digest {
                return Err(crate::replay_corrupt());
            }
            let (f, e) = next_create_cut(frontier, epoch, c.position)?;
            (
                TerminalCandidate::Committed {
                    position: c.position,
                    location: location(rc.ordinal()),
                },
                f,
                e,
            )
        }
        _ => return Err(crate::replay_corrupt()),
    };
    checkpoint()?;
    Ok(CheckedCreateBatch {
        first: location(first),
        terminal,
        scan_digest: scan.observed_digest(),
        next_frontier,
        next_epoch,
        tx: b.tx,
        digest: b.digest,
    })
}
