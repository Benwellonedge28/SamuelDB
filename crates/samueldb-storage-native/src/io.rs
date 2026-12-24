//! Original-bound StorageApi provider adapter. No transaction or WAL semantics.
use crate::{NativeFence, NativeObject};
use core::marker::PhantomData;
use samueldb_error::Result;
use samueldb_platform::{AppendBarrier, AppendProgress, ConfirmedAppend, RootWitness, WalWitness};
use samueldb_resource::{AttemptLineage, RequestGrant};
use samueldb_storage_api::{
    BarrierFact, DurableOpenPermit, DurableScope, DurableStorePort, HostRootIdentity,
    InstanceIdentity, MediaTuple, ObjectExtent, PhysicalBinding, PhysicalProgress,
    PreparedPhysicalWrite, Reachability, StageObservation,
};
/// The exact projected Core instance plus actual fixture root/fence witness.
/// Equality of raw tuple fields cannot reproduce this owner.
pub struct NativeInstance<'i, 'a> {
    identity: InstanceIdentity<'i, 'a>,
    scope: DurableScope,
    root: RootWitness,
    media: MediaTuple,
}
impl<'r, 'p, 'a> NativeFence<'r, 'p, 'a> {
    pub fn bind_instance<'i>(
        &mut self,
        binding: &'i PhysicalBinding<'i, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<NativeInstance<'i, 'a>> {
        binding.validate_current(g)?;
        if self.bound
            || !self.has_genesis_anchor()
            || self.active != Some(binding.extent().object())
            || self.media != binding.media()
            || !self.platform()?.is_current()
        {
            return Err(crate::refused());
        }
        self.bound = true;
        Ok(NativeInstance {
            identity: binding
                .attempt()
                .identity()
                .instance()
                .project_same_instance(),
            scope: binding.attempt().scope(),
            root: self.platform()?.root_witness(),
            media: self.media,
        })
    }

    /// The original Core open permit supplies the exact stable instance and
    /// scope. Only the independently retained identical host root may extend
    /// the *inert identity projection*, never a borrowed attempt or grant.
    /// Fresh fixture/bootstrap and a single existing active handle are required;
    /// this does not establish writable reopen, logical readiness or authority.
    pub fn bind_open_for_host<'h>(
        &mut self,
        permit: &DurableOpenPermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<NativeInstance<'h, 'a>> {
        let id = permit.identity();
        if self.bound
            || !self.has_genesis_anchor()
            || self.active.is_none()
            || self.pending.is_some()
            || !self.platform()?.is_current()
            || !permit.same_ledger(g)
            || id.store_id().bytes() != self.media.store
            || id.incarnation() != self.media.incarnation
            || id.provider() != self.media.provider
            || id.generation() != self.media.generation
        {
            return Err(crate::refused());
        }
        let identity = id.instance().project_to_host(host)?;
        self.bound = true;
        Ok(NativeInstance {
            identity,
            scope: permit.scope(),
            root: self.platform()?.root_witness(),
            media: self.media,
        })
    }

    /// Alternatively bind a first original live physical attempt to an
    /// independently retained host root once; subsequent attempts must supply
    /// their own live binding, not reuse this operation.
    pub fn bind_instance_for_host<'h>(
        &mut self,
        binding: &PhysicalBinding<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<NativeInstance<'h, 'a>> {
        binding.validate_current(g)?;
        if self.bound
            || !self.has_genesis_anchor()
            || self.active != Some(binding.extent().object())
            || self.pending.is_some()
            || self.media != binding.media()
            || !self.platform()?.is_current()
        {
            return Err(crate::refused());
        }
        let identity = binding
            .attempt()
            .identity()
            .instance()
            .project_to_host(host)?;
        self.bound = true;
        Ok(NativeInstance {
            identity,
            scope: binding.attempt().scope(),
            root: self.platform()?.root_witness(),
            media: self.media,
        })
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Origin<'a> {
    lineage: AttemptLineage<'a>,
    attempt_sequence: u64,
    dispatch_sequence: u64,
    sequence: u64,
    media: MediaTuple,
    extent: ObjectExtent,
    wal: WalWitness,
}
impl<'a> Origin<'a> {
    fn new(binding: &PhysicalBinding<'_, 'a>, object: &NativeObject<'_>) -> Self {
        Self {
            lineage: binding.attempt().lineage(),
            attempt_sequence: binding.attempt().sequence(),
            dispatch_sequence: binding.attempt().dispatch_sequence(),
            sequence: binding.sequence(),
            media: binding.media(),
            extent: binding.extent(),
            wal: object.wal.witness(),
        }
    }
    pub(crate) fn matches_retirement(
        self,
        media: MediaTuple,
        object: &NativeObject<'_>,
        sequence: u64,
        length: u64,
    ) -> bool {
        self.media == media
            && self.extent.object() == object.id
            && self.wal == object.wal.witness()
            && self.sequence == sequence
            && self.extent.end() == length
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    pub(crate) fn same_retirement_origin(self, other: Self) -> bool {
        self.attempt_sequence == other.attempt_sequence
            && self.dispatch_sequence == other.dispatch_sequence
            && self.sequence == other.sequence
            && self.media == other.media
            && self.extent == other.extent
            && self.wal == other.wal
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    pub(crate) fn retirement_provenance(
        self,
        digest: [u8; 32],
        frames: u64,
        last_kind: Option<u16>,
    ) -> Result<NativePriorAppendProvenance> {
        let ordinal = frames.checked_sub(1).ok_or_else(crate::refused)?;
        Ok(NativePriorAppendProvenance {
            media: self.media,
            extent: self.extent,
            attempt_sequence: self.attempt_sequence,
            dispatch_sequence: self.dispatch_sequence,
            sequence: self.sequence,
            wal: self.wal,
            digest,
            last_ordinal: ordinal,
            last_kind: last_kind.ok_or_else(crate::refused)?,
        })
    }
    fn matches(
        self,
        binding: &PhysicalBinding<'_, 'a>,
        object: &NativeObject<'_>,
        g: &RequestGrant<'a>,
    ) -> bool {
        self.lineage.matches_grant(g)
            && binding.attempt().same_ledger(g)
            && self.attempt_sequence == binding.attempt().sequence()
            && self.dispatch_sequence == binding.attempt().dispatch_sequence()
            && self.sequence == binding.sequence()
            && self.media == binding.media()
            && self.extent == binding.extent()
            && self.wal == object.wal.witness()
    }
}
/// Inert old, actual successful same-file append/barrier and checked
/// complete prefix coordinates. Old attempt/dispatch values are provenance,
/// never a reusable grant, current lease or append authorization.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct NativePriorAppendProvenance {
    media: MediaTuple,
    extent: ObjectExtent,
    attempt_sequence: u64,
    dispatch_sequence: u64,
    sequence: u64,
    wal: WalWitness,
    digest: [u8; 32],
    last_ordinal: u64,
    last_kind: u16,
}
#[cfg(feature = "d1c-process-crash-verify")]
impl NativePriorAppendProvenance {
    pub const fn media(&self) -> MediaTuple {
        self.media
    }
    pub const fn extent(&self) -> ObjectExtent {
        self.extent
    }
    pub const fn attempt_sequence(&self) -> u64 {
        self.attempt_sequence
    }
    pub const fn dispatch_sequence(&self) -> u64 {
        self.dispatch_sequence
    }
    pub const fn sequence(&self) -> u64 {
        self.sequence
    }
    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub const fn last_ordinal(&self) -> u64 {
        self.last_ordinal
    }
    pub const fn last_kind(&self) -> u16 {
        self.last_kind
    }
    pub(crate) fn matches_wal(&self, prior: WalWitness) -> bool {
        self.wal == prior
    }
}
pub(crate) struct Pending<'a> {
    origin: Origin<'a>,
    append: ConfirmedAppend,
}
/// Original-scoped provider observation; no raw construction or terminal meaning.
pub struct NativeObservation<'a> {
    origin: Origin<'a>,
    progress: PhysicalProgress,
    barrier: Option<AppendBarrier>,
}
/// Selected private process-death fixture only. All ordinary NativePort
/// constructors continue to run the exact full submission/barrier protocol.
#[cfg(feature = "d1c-process-crash-verify")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProcessCrashFixtureCut {
    PartialAppend { prefix_bytes: usize },
    BeforeFileBarrier,
}

pub struct NativePort<'r, 'p, 'n, 'i, 'a> {
    _scope: PhantomData<(&'r (), &'p (), &'n (), &'i (), &'a ())>,
    #[cfg(feature = "d1c-process-crash-verify")]
    crash_cut: Option<(ProcessCrashFixtureCut, fn(ProcessCrashFixtureCut))>,
}
impl<'r, 'p, 'n, 'i, 'a> NativePort<'r, 'p, 'n, 'i, 'a> {
    pub const fn new() -> Self {
        Self {
            _scope: PhantomData,
            #[cfg(feature = "d1c-process-crash-verify")]
            crash_cut: None,
        }
    }

    /// Construct only an explicitly selected private first-reservation crash
    /// fixture. The pause receives no provider/object/attempt or proof. If it
    /// returns, the original operation is fenced unresolved; no barrier claim.
    #[cfg(feature = "d1c-process-crash-verify")]
    pub const fn for_process_crash_fixture(
        cut: ProcessCrashFixtureCut,
        pause: fn(ProcessCrashFixtureCut),
    ) -> Self {
        Self {
            _scope: PhantomData,
            crash_cut: Some((cut, pause)),
        }
    }
}
impl Default for NativePort<'_, '_, '_, '_, '_> {
    fn default() -> Self {
        Self::new()
    }
}
fn same_origin<'a>(
    instance: &NativeInstance<'_, 'a>,
    object: &NativeObject<'_>,
    fence: &NativeFence<'_, '_, 'a>,
    binding: &PhysicalBinding<'_, 'a>,
    g: &RequestGrant<'a>,
) -> bool {
    instance
        .identity
        .same_instance(binding.attempt().identity().instance())
        && instance.scope == binding.attempt().scope()
        && fence
            .platform()
            .is_ok_and(|platform| instance.root == platform.root_witness())
        && instance.media == binding.media()
        && fence.media == binding.media()
        && binding.extent().object() == object.id
        && fence.active == Some(object.id)
        && binding.attempt().same_ledger(g)
}
impl<'r, 'p: 'r, 'n, 'i, 'a: 'i> DurableStorePort<'a> for NativePort<'r, 'p, 'n, 'i, 'a> {
    type Instance = NativeInstance<'i, 'a>;
    type ReachableObject = NativeObject<'n>;
    type Fence = NativeFence<'r, 'p, 'a>;
    type Observation = NativeObservation<'a>;
    fn check_binding(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        binding.validate_current(grant)?;
        if !same_origin(instance, object, fence, binding, grant)
            || !fence.platform()?.owns_wal(&object.wal)
        {
            return Err(crate::refused());
        }
        Ok(())
    }
    fn check_object_coordinate(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        writer: [u8; 16],
        object_number: u64,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        self.check_binding(instance, object, fence, binding, grant)?;
        if object.pair.writer != writer || object.pair.object != object_number {
            return Err(crate::refused());
        }
        Ok(())
    }
    fn check_exact_prefix(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        prefix: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_binding(instance, object, fence, binding, grant)?;
        if fence.pending.is_some()
            || u64::try_from(prefix.len()).map_err(|_| crate::overflow())?
                != binding.extent().offset()
        {
            return Err(crate::refused());
        }
        fence.check_genesis_anchor(object, grant)?;
        fence
            .platform()?
            .check_wal_prefix(&object.wal, prefix, grant)?;
        binding.validate_current(grant)
    }
    fn check_clean_genesis(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_binding(instance, object, fence, binding, grant)?;
        if binding.attempt().phase() != samueldb_storage_api::DurablePhase::Reserve
            || binding.extent().offset() != 64
            || fence.last_sequence != 0
            || fence.pending.is_some()
            || fence.last_successful.is_some()
        {
            return Err(crate::refused());
        }
        fence.check_genesis_anchor(object, grant)?;
        let header = samueldb_encoding::encode_f1_header(
            samueldb_encoding::F1Header {
                kind: samueldb_encoding::FileKind::Wal,
                writer: object.pair.writer,
                object: object.pair.object,
            },
            grant,
            &core::sync::atomic::AtomicBool::new(false),
        )?;
        fence
            .platform()?
            .check_wal_prefix(&object.wal, &header, grant)?;
        self.check_binding(instance, object, fence, binding, grant)
    }
    fn check_exact_written_prefix(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        prefix: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_binding(instance, object, fence, binding, grant)?;
        if fence.pending.is_some()
            || !fence
                .last_successful
                .is_some_and(|o| o.matches(binding, object, grant))
            || fence.last_sequence != binding.sequence()
            || u64::try_from(prefix.len()).map_err(|_| crate::overflow())? != binding.extent().end()
        {
            return Err(crate::refused());
        }
        fence.check_genesis_anchor(object, grant)?;
        fence
            .platform()?
            .check_wal_prefix(&object.wal, prefix, grant)?;
        let digest =
            crate::checksum::digest(samueldb_encoding::DigestPurpose::WalObject, prefix, grant)?;
        self.check_binding(instance, object, fence, binding, grant)?;
        // A later observation must not replace the original postbarrier bytes.
        if fence
            .confirmed_prefix_digest
            .get()
            .is_some_and(|prior| prior != digest)
        {
            return Err(crate::refused());
        }
        fence.confirmed_prefix_digest.set(Some(digest));
        Ok(())
    }
    fn check_confirmed_read_prefix(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        attempt: &samueldb_storage_api::DurableAttempt<'_, 'a>,
        writer: [u8; 16],
        object_number: u64,
        sequence: u64,
        prefix: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let validate = |g: &RequestGrant<'a>| {
            attempt.validate_current()?;
            let identity = attempt.identity();
            if attempt.phase() != samueldb_storage_api::DurablePhase::Read
                || attempt.original().is_some()
                || !attempt.same_ledger(g)
                || !instance.identity.same_instance(identity.instance())
                || instance.scope != attempt.scope()
                || identity.store_id().bytes() != fence.media.store
                || identity.incarnation() != fence.media.incarnation
                || identity.provider() != fence.media.provider
                || identity.generation() != fence.media.generation
                || instance.root != fence.platform()?.root_witness()
                || instance.media != fence.media
                || fence.active != Some(object.id)
                || object.pair.writer != writer
                || object.pair.object != object_number
                || !fence.platform()?.owns_wal(&object.wal)
                || fence.pending.is_some()
                || fence.last_sequence != sequence
            {
                return Err(crate::refused());
            }
            let origin = fence.last_successful.ok_or_else(crate::refused)?;
            if origin.sequence != sequence
                || origin.media != fence.media
                || origin.extent.object() != object.id
                || origin.wal != object.wal.witness()
                || u64::try_from(prefix.len()).map_err(|_| crate::overflow())?
                    != origin.extent.end()
                || !fence
                    .last_possible
                    .is_some_and(|possible| possible.sequence == sequence)
            {
                return Err(crate::refused());
            }
            Ok(())
        };
        validate(grant)?;
        let digest =
            crate::checksum::digest(samueldb_encoding::DigestPurpose::WalObject, prefix, grant)?;
        if fence.confirmed_prefix_digest.get() != Some(digest) {
            return Err(crate::refused());
        }
        fence.check_genesis_anchor(object, grant)?;
        fence
            .platform()?
            .check_wal_prefix(&object.wal, prefix, grant)?;
        validate(grant)
    }
    fn fence_original_uncertain(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &mut Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        // Original disposal can still arrive after cancellation or local
        // poisoning. Require all immutable original coordinates instead of
        // demanding a live append capability which may already be retired.
        if !same_origin(instance, object, fence, binding, grant)
            || fence.last_sequence != binding.sequence()
            || !fence
                .last_possible
                .is_some_and(|o| o.matches(binding, object, grant))
        {
            return Err(crate::refused());
        }
        fence.last_successful = None;
        fence.confirmed_prefix_digest.set(None);
        fence.poison_platform();
        Ok(())
    }

    fn submit<'b>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &mut Self::Fence,
        write: PreparedPhysicalWrite<'b, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self::Observation> {
        let binding = write.binding();
        let check = self
            .check_binding(instance, object, fence, binding, grant)
            .and_then(|()| {
                if fence.pending.is_some() || binding.sequence() <= fence.last_sequence {
                    return Err(crate::refused());
                }
                fence.check_genesis_anchor(object, grant)
            });
        if let Err(e) = check {
            write.release_checked()?;
            return Err(e);
        }
        #[cfg(feature = "d1c-process-crash-verify")]
        if let Some((cut, _)) = self.crash_cut {
            // Only the exact fresh first reservation may use this selected
            // physical interruption path. Reject malformed cuts before any I/O.
            if binding.attempt().phase() != samueldb_storage_api::DurablePhase::Reserve
                || binding.extent().offset() != 64
                || binding.sequence() != 1
                || fence.last_sequence != 0
                || matches!(cut, ProcessCrashFixtureCut::PartialAppend { prefix_bytes }
                    if prefix_bytes == 0 || prefix_bytes >= write.bytes().len())
            {
                write.release_checked()?;
                return Err(crate::refused());
            }
            if let Err(e) = self.check_clean_genesis(instance, object, fence, binding, grant) {
                write.release_checked()?;
                return Err(e);
            }
        }
        let origin = Origin::new(binding, object);
        fence.last_successful = None;
        fence.confirmed_prefix_digest.set(None);
        fence.last_possible = Some(origin);
        fence.last_sequence = origin.sequence;
        #[cfg(not(feature = "d1c-process-crash-verify"))]
        let outcome = fence.platform_mut()?.append_wal(
            &object.wal,
            origin.extent.offset(),
            write.bytes(),
            grant,
        );
        #[cfg(feature = "d1c-process-crash-verify")]
        let outcome = match self.crash_cut {
            Some((cut @ ProcessCrashFixtureCut::PartialAppend { prefix_bytes }, pause)) => {
                let outcome = fence.platform_mut()?.append_wal_interrupted_fixture(
                    &object.wal,
                    origin.extent.offset(),
                    write.bytes(),
                    prefix_bytes,
                    grant,
                );
                // Only pause at the actual requested partial write coordinate.
                // The original provider call, charged bytes and grant are still
                // live, and the Platform root is already unresolved. A callback
                // return is handled by the same normal uncertainty branch.
                if matches!(&outcome, Ok(AppendProgress::Unknown { confirmed_end })
                    if origin.extent.offset().checked_add(u64::try_from(prefix_bytes).unwrap_or(u64::MAX)) == Some(*confirmed_end))
                {
                    pause(cut);
                }
                outcome
            }
            _ => fence.platform_mut()?.append_wal(
                &object.wal,
                origin.extent.offset(),
                write.bytes(),
                grant,
            ),
        };
        let cleanup = write.release_checked();
        match outcome {
            Err(e) => {
                cleanup?;
                Err(e)
            }
            Ok(AppendProgress::NoSubmission) => {
                cleanup?;
                fence.last_possible = None;
                Ok(NativeObservation {
                    origin,
                    progress: PhysicalProgress::NoSubmission,
                    barrier: None,
                })
            }
            Ok(AppendProgress::Unknown { confirmed_end }) => {
                fence.poison_platform();
                // Even if candidate disposal cannot be confirmed, this is not a safe
                // retry or absence proof. Resource owner retains/fences its own charge.
                let _ = cleanup;
                Ok(NativeObservation {
                    origin,
                    progress: PhysicalProgress::UnknownPossibleSubmission { confirmed_end },
                    barrier: None,
                })
            }
            Ok(AppendProgress::Complete(append)) => {
                let end = origin.extent.end();
                if cleanup.is_err() {
                    fence.poison_platform();
                    return Ok(NativeObservation {
                        origin,
                        progress: PhysicalProgress::UnknownPossibleSubmission {
                            confirmed_end: end,
                        },
                        barrier: None,
                    });
                }
                fence.pending = Some(Pending { origin, append });
                Ok(NativeObservation {
                    origin,
                    progress: PhysicalProgress::ConfirmedPrefix { end },
                    barrier: None,
                })
            }
        }
    }
    fn exact_file_barrier<'b>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &mut Self::Fence,
        binding: &'b PhysicalBinding<'b, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self::Observation> {
        self.check_binding(instance, object, fence, binding, grant)?;
        let pending = fence.pending.as_ref().ok_or_else(crate::refused)?;
        if !pending.origin.matches(binding, object, grant) {
            return Err(crate::refused());
        }
        let pending = fence.pending.take().ok_or_else(crate::refused)?;
        let origin = pending.origin;
        let end = origin.extent.end();
        if fence.check_genesis_anchor(object, grant).is_err() {
            fence.poison_platform();
            return Ok(NativeObservation {
                origin,
                progress: PhysicalProgress::UnknownPossibleSubmission { confirmed_end: end },
                barrier: None,
            });
        }
        #[cfg(feature = "d1c-process-crash-verify")]
        if let Some((cut @ ProcessCrashFixtureCut::BeforeFileBarrier, pause)) = self.crash_cut {
            // The exact original full append was observed and retained pending.
            // No file sync has been called. Crash while this invocation is live.
            // If the pause unexpectedly returns, consume pending and poison rather
            // than fabricate a barrier or admit another write.
            fence.poison_platform();
            pause(cut);
            return Ok(NativeObservation {
                origin,
                progress: PhysicalProgress::UnknownPossibleSubmission { confirmed_end: end },
                barrier: None,
            });
        }
        match fence
            .platform_mut()?
            .barrier_append(&object.wal, pending.append, grant)
        {
            Ok(barrier) => {
                if fence.check_genesis_anchor(object, grant).is_err() {
                    fence.poison_platform();
                    return Ok(NativeObservation {
                        origin,
                        progress: PhysicalProgress::UnknownPossibleSubmission {
                            confirmed_end: end,
                        },
                        barrier: None,
                    });
                }
                fence.last_successful = Some(origin);
                Ok(NativeObservation {
                    origin,
                    progress: PhysicalProgress::ExactFileBarrier { end },
                    barrier: Some(barrier),
                })
            }
            Err(_) => {
                fence.poison_platform();
                Ok(NativeObservation {
                    origin,
                    progress: PhysicalProgress::UnknownPossibleSubmission { confirmed_end: end },
                    barrier: None,
                })
            }
        }
    }
    fn inspect_observation<'b>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &'b PhysicalBinding<'b, 'a>,
        observation: Self::Observation,
        grant: &RequestGrant<'a>,
    ) -> Result<StageObservation<'b>> {
        let o = observation.origin;
        if !same_origin(instance, object, fence, binding, grant)
            || !o.matches(binding, object, grant)
        {
            return Err(crate::refused());
        }
        let original = binding.attempt().original().ok_or_else(crate::refused)?;
        let (progress, barrier, reachability) = match observation.barrier {
            Some(fact) if fact.offset() == o.extent.offset() && fact.end() == o.extent.end() => {
                let facts = Some(BarrierFact {
                    media: o.media,
                    extent: o.extent,
                    sequence: o.sequence,
                });
                // Creation supplied independent real parent/file sync under same active
                // fence; append modifies existing reachable name only.
                let reach = Some(Reachability::Existing {
                    media: o.media,
                    object: o.extent.object(),
                    sequence: o.sequence,
                });
                let progress = if fence.platform()?.check_append_barrier(&object.wal, &fact) {
                    observation.progress
                } else {
                    PhysicalProgress::UnknownPossibleSubmission {
                        confirmed_end: fact.end(),
                    }
                };
                (progress, facts, reach)
            }
            Some(_) => return Err(crate::refused()),
            None => (observation.progress, None, None),
        };
        Ok(StageObservation {
            media: o.media,
            extent: o.extent,
            operation: original,
            attempt_sequence: o.attempt_sequence,
            sequence: o.sequence,
            progress,
            barrier,
            reachability,
        })
    }
}

/// Local selected fixture: the original journal guard is borrowed for the
/// complete physical writer lifetime. Its generation is independent of Core
/// provider qualification, local incarnation and the physical fence sequence.
/// Ordinary NativePort never accepts this private wrapper.
/// ```compile_fail
/// fn bypass<'h,'j,'jp,'r,'p,'a>(f: samueldb_storage_native::NativeAuthorityFence<'h,'j,'jp,'r,'p,'a>)
///     -> samueldb_storage_native::NativeFence<'r,'p,'a> { f.into() }
/// ```
#[cfg(feature = "relocation-authority-fixture")]
pub struct NativeAuthorityFence<'h, 'j, 'jp, 'r, 'p, 'a> {
    native: NativeFence<'r, 'p, 'a>,
    authority: &'h samueldb_platform::LocalAuthorityGuard<'j, 'jp, 'a>,
    record: samueldb_storage_api::RelocationRecord,
    wal: WalWitness,
    failed: core::cell::Cell<bool>,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'h, 'j, 'jp, 'r, 'p, 'a> NativeAuthorityFence<'h, 'j, 'jp, 'r, 'p, 'a> {
    pub fn bind(
        native: NativeFence<'r, 'p, 'a>,
        object: &NativeObject<'_>,
        authority: &'h samueldb_platform::LocalAuthorityGuard<'j, 'jp, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if native.pending.is_some()
            || native.last_sequence != 0
            || native.last_successful.is_some()
            || native.last_possible.is_some()
            || !native.has_genesis_anchor()
            || native.active != Some(object.id)
            || !native.platform()?.owns_wal(&object.wal)
        {
            return Err(crate::refused());
        }
        authority.recheck_effect_root(native.platform()?, g)?;
        let record = samueldb_storage_api::RelocationRecord::decode(authority.bytes(), g)?;
        let checked = Self {
            native,
            authority,
            record,
            wal: object.wal.witness(),
            failed: core::cell::Cell::new(false),
        };
        checked.recheck(object, g)?;
        Ok(checked)
    }
    fn check_static(&self, object: &NativeObject<'_>) -> Result<()> {
        use samueldb_storage_api::RelocationPhase;
        if self.failed.get()
            || self.record.generation() != self.authority.generation()
            || self.record.store().0 != self.native.media.store
            || self.wal != object.wal.witness()
            || self.native.active != Some(object.id)
            || !self.native.platform()?.owns_wal(&object.wal)
        {
            return Err(crate::refused());
        }
        let endpoint = self.record.assigned_endpoint().ok_or_else(crate::refused)?;
        let witness = self.native.platform()?.root_witness();
        let matches = match self.record.phase() {
            RelocationPhase::SourceAssigned(_) => {
                self.authority.matches_source(witness)
                    && endpoint.root.0 == self.authority.source_identity()
            }
            // Actual target successor layout and writable activation remain
            // unqualified. A typed assigned-target record cannot change that.
            _ => false,
        };
        if !matches
            || endpoint.root.0 != self.native.platform()?.relocation_root_identity()
            || endpoint.writer.0 != object.pair.writer
            || endpoint.provider != self.native.media.provider
        {
            return Err(crate::refused());
        }
        Ok(())
    }
    fn recheck(&self, object: &NativeObject<'_>, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.authority.same_ledger(g) {
            return Err(crate::refused());
        }
        self.check_static(object)?;
        let checked = (|| {
            self.authority
                .recheck_effect_root(self.native.platform()?, g)?;
            let current =
                samueldb_storage_api::RelocationRecord::decode(self.authority.bytes(), g)?;
            if current != self.record {
                return Err(crate::refused());
            }
            self.check_static(object)
        })();
        if checked.is_err() {
            self.failed.set(true);
        }
        checked
    }
    fn poison(&mut self) {
        self.failed.set(true);
        self.native.last_successful = None;
        self.native.confirmed_prefix_digest.set(None);
        self.native.poison_platform();
    }
    /// Checked local source retirement under the same borrowed authority
    /// generation. The original handle is consumed; no permanent exclusion,
    /// logical terminal or authority transition is inferred.
    pub fn drain_source_fixture(
        mut self,
        object: NativeObject<'_>,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<crate::NativeSourceDrained> {
        if let Err(e) = self.recheck(&object, g) {
            self.poison();
            return Err(e);
        }
        let record = self.record;
        let authority = self.authority;
        let drained = self.native.drain_exact(
            object,
            exact,
            Some(record.generation()),
            |native, g| {
                authority.recheck_effect_root(native.platform()?, g)?;
                if samueldb_storage_api::RelocationRecord::decode(authority.bytes(), g)? != record {
                    return Err(crate::refused());
                }
                Ok(())
            },
            g,
        )?;
        authority.recheck(g)?;
        if samueldb_storage_api::RelocationRecord::decode(authority.bytes(), g)? != record {
            return Err(crate::refused());
        }
        Ok(drained)
    }
    /// Read original prefix only under the exact retained authority and object.
    pub fn read_wal(
        &mut self,
        object: &NativeObject<'_>,
        offset: u64,
        length: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<samueldb_platform::ReadOutcome<'a>> {
        self.recheck(object, g)?;
        let read = self.native.read_wal(object, offset, length, g)?;
        if let Err(e) = self.recheck(object, g) {
            use samueldb_platform::ReadOutcome;
            match read {
                ReadOutcome::Complete(bytes) => bytes.into_charged().release_checked()?,
                ReadOutcome::ShortEof { .. } => {}
            }
            return Err(e);
        }
        Ok(read)
    }
}
/// Separate selected provider. Its associated fence is the concrete
/// authority-borrowing owner, not NativeFence. There is no unwrap.
#[cfg(feature = "relocation-authority-fixture")]
pub struct NativeAuthorityPort<'h, 'j, 'jp, 'r, 'p, 'n, 'i, 'a> {
    _authority: PhantomData<(&'h (), &'j (), &'jp ())>,
    _native: PhantomData<NativePort<'r, 'p, 'n, 'i, 'a>>,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'h, 'j, 'jp, 'r, 'p, 'n, 'i, 'a> NativeAuthorityPort<'h, 'j, 'jp, 'r, 'p, 'n, 'i, 'a> {
    pub const fn new() -> Self {
        Self {
            _authority: PhantomData,
            _native: PhantomData,
        }
    }
}
#[cfg(feature = "relocation-authority-fixture")]
impl Default for NativeAuthorityPort<'_, '_, '_, '_, '_, '_, '_, '_> {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'h, 'j: 'h, 'jp: 'j, 'r, 'p: 'r, 'n, 'i, 'a: 'i + 'j> DurableStorePort<'a>
    for NativeAuthorityPort<'h, 'j, 'jp, 'r, 'p, 'n, 'i, 'a>
{
    type Instance = NativeInstance<'i, 'a>;
    type ReachableObject = NativeObject<'n>;
    type Fence = NativeAuthorityFence<'h, 'j, 'jp, 'r, 'p, 'a>;
    type Observation = NativeObservation<'a>;
    fn check_binding(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        fence.check_static(object)?;
        NativePort::new().check_binding(instance, object, &fence.native, binding, grant)
    }
    fn check_object_coordinate(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        writer: [u8; 16],
        object_number: u64,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        self.check_binding(instance, object, fence, binding, grant)?;
        NativePort::new().check_object_coordinate(
            instance,
            object,
            &fence.native,
            binding,
            writer,
            object_number,
            grant,
        )
    }
    fn check_exact_prefix(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        prefix: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_binding(instance, object, fence, binding, grant)?;
        fence.recheck(object, grant)?;
        NativePort::new().check_exact_prefix(
            instance,
            object,
            &fence.native,
            binding,
            prefix,
            grant,
        )?;
        fence.recheck(object, grant)
    }
    fn check_clean_genesis(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_binding(instance, object, fence, binding, grant)?;
        fence.recheck(object, grant)?;
        NativePort::new().check_clean_genesis(instance, object, &fence.native, binding, grant)?;
        fence.recheck(object, grant)
    }
    fn check_exact_written_prefix(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        prefix: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_binding(instance, object, fence, binding, grant)?;
        fence.recheck(object, grant)?;
        NativePort::new().check_exact_written_prefix(
            instance,
            object,
            &fence.native,
            binding,
            prefix,
            grant,
        )?;
        fence.recheck(object, grant)
    }
    fn check_confirmed_read_prefix(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        attempt: &samueldb_storage_api::DurableAttempt<'_, 'a>,
        writer: [u8; 16],
        object_number: u64,
        sequence: u64,
        prefix: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        attempt.validate_current()?;
        if !attempt.same_ledger(grant) {
            return Err(crate::refused());
        }
        fence.recheck(object, grant)?;
        NativePort::new().check_confirmed_read_prefix(
            instance,
            object,
            &fence.native,
            attempt,
            writer,
            object_number,
            sequence,
            prefix,
            grant,
        )?;
        fence.recheck(object, grant)
    }
    fn fence_original_uncertain(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &mut Self::Fence,
        binding: &PhysicalBinding<'_, 'a>,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        NativePort::new().fence_original_uncertain(
            instance,
            object,
            &mut fence.native,
            binding,
            grant,
        )?;
        fence.failed.set(true);
        Ok(())
    }
    fn submit<'b>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &mut Self::Fence,
        write: PreparedPhysicalWrite<'b, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self::Observation> {
        let check = self
            .check_binding(instance, object, fence, write.binding(), grant)
            .and_then(|()| fence.recheck(object, grant));
        if let Err(e) = check {
            write.release_checked()?;
            return Err(e);
        }
        let mut outcome =
            NativePort::new().submit(instance, object, &mut fence.native, write, grant)?;
        if fence.recheck(object, grant).is_err()
            && !matches!(outcome.progress, PhysicalProgress::NoSubmission)
        {
            let end = match outcome.progress {
                PhysicalProgress::ConfirmedPrefix { end } => end,
                PhysicalProgress::UnknownPossibleSubmission { confirmed_end } => confirmed_end,
                _ => outcome.origin.extent.end(),
            };
            fence.poison();
            outcome.progress = PhysicalProgress::UnknownPossibleSubmission { confirmed_end: end };
            outcome.barrier = None;
        }
        Ok(outcome)
    }
    fn exact_file_barrier<'b>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &mut Self::Fence,
        binding: &'b PhysicalBinding<'b, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self::Observation> {
        // Even if authority failed after append, only the exact original
        // pending owner may receive an unknown disposition; no second write.
        if !same_origin(instance, object, &fence.native, binding, grant) {
            return Err(crate::refused());
        }
        let pending = fence.native.pending.as_ref().ok_or_else(crate::refused)?;
        if !pending.origin.matches(binding, object, grant) {
            return Err(crate::refused());
        }
        if fence.recheck(object, grant).is_err() {
            let origin = pending.origin;
            fence.poison();
            return Ok(NativeObservation {
                origin,
                progress: PhysicalProgress::UnknownPossibleSubmission {
                    confirmed_end: origin.extent.end(),
                },
                barrier: None,
            });
        }
        let mut outcome = NativePort::new().exact_file_barrier(
            instance,
            object,
            &mut fence.native,
            binding,
            grant,
        )?;
        if fence.recheck(object, grant).is_err() {
            fence.poison();
            outcome.progress = PhysicalProgress::UnknownPossibleSubmission {
                confirmed_end: outcome.origin.extent.end(),
            };
            outcome.barrier = None;
        }
        Ok(outcome)
    }
    fn inspect_observation<'b>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &'b PhysicalBinding<'b, 'a>,
        mut observation: Self::Observation,
        grant: &RequestGrant<'a>,
    ) -> Result<StageObservation<'b>> {
        if fence.check_static(object).is_err()
            && !matches!(observation.progress, PhysicalProgress::NoSubmission)
        {
            let confirmed_end = match observation.progress {
                PhysicalProgress::UnknownPossibleSubmission { confirmed_end } => confirmed_end,
                PhysicalProgress::ConfirmedPrefix { end } => end,
                _ => observation.origin.extent.end(),
            };
            observation.progress = PhysicalProgress::UnknownPossibleSubmission { confirmed_end };
            observation.barrier = None;
        }
        NativePort::new().inspect_observation(
            instance,
            object,
            &fence.native,
            binding,
            observation,
            grant,
        )
    }
}
