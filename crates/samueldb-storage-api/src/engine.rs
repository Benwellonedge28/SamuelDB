//! Provider-associated volatile tokens; neither persistence nor logical decisions.
//! Implementers must verify originating provider records and original grants, not
//! infer qualification from implementing this trait. Consuming cleanup failures
//! must remain accounted and fenced by the actual provider.
#[cfg(feature = "g1-v")]
use crate::{
    CheckedExtent, CheckedMemberCount, InstalledRootEvidence, MemberAccessScope, MemberOrdinal,
    PhysicalMemberShape, PreparedRootPayload,
};
#[cfg(feature = "g1-v")]
use samueldb_core::{
    context::{CancelPermit, CleanupPermit, OpenPermit, OperationPermit},
    CancellationObservation, CloseDeadline, DrainObservation, OpeningObservation, SnapshotStamp,
};
#[cfg(feature = "g1-v")]
use samueldb_error::Result;
#[cfg(feature = "g1-v")]
use samueldb_resource::{Deadlines, Quantities, RequestGrant, SyntheticClock};

#[cfg(feature = "g1-v")]
pub trait VolatileStorePort<'a> {
    type Instance;
    type ReadPin;
    type Writer;
    type PreparedRoot;
    type ReadBorrow;
    type InstalledVolatile: InstalledRootEvidence;

    fn initialize<'p>(
        &self,
        permit: &'p OpenPermit<'p, 'a>,
        grant: RequestGrant<'a>,
    ) -> Result<(Self::Instance, OpeningObservation<'p, 'a>)>;
    fn pin(
        &self,
        permit: &OperationPermit<'_, 'a>,
        instance: &Self::Instance,
        grant: RequestGrant<'a>,
    ) -> Result<(Self::ReadPin, SnapshotStamp)>;
    fn admit_writer(
        &self,
        permit: &OperationPermit<'_, 'a>,
        instance: &Self::Instance,
        grant: RequestGrant<'a>,
    ) -> Result<(Self::Writer, SnapshotStamp)>;
    /// Original active writer cancellation arbitrates under the actual
    /// provider publication gate. Exact current Core child, instance and scope
    /// are required. The observation cannot revoke a known installed root or
    /// act on a successor writer; no historical resolver is provided.
    fn cancel_writer(
        &self,
        permit: &CancelPermit<'_, 'a>,
        instance: &Self::Instance,
    ) -> Result<CancellationObservation>;
    fn writer_base_pin<'w>(
        &self,
        permit: &OperationPermit<'_, 'a>,
        writer: &'w Self::Writer,
    ) -> Result<&'w Self::ReadPin>;
    /// Recheck the exact existing counted pin at the provider's own gate,
    /// including current instance/child/scope and fresh deadline. This is a
    /// no-content liveness observation, not a new pin, grant, root selection
    /// or logical output permission. Required even for logical empty results.
    fn validate_read_pin(
        &self,
        permit: &OperationPermit<'_, 'a>,
        pin: &Self::ReadPin,
    ) -> Result<()>;
    /// Exact provider-owned original read-pin clock binding. Default
    /// refuses: provider type alone does not qualify static Q0.
    fn q0_clock_binding<'p>(
        &'p self,
        _permit: &OperationPermit<'_, 'a>,
        _pin: &Self::ReadPin,
        _bound: Quantities,
    ) -> Result<(&'p SyntheticClock, Deadlines, u64)> {
        Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Unsupported,
            samueldb_error::OperationPhase::Scope,
        ))
    }
    /// Actual failed-borrow absence/drain observation for one original pin,
    /// never inferred from an error code. Unsupported providers refuse.
    fn q0_no_members(
        &self,
        _permit: &OperationPermit<'_, 'a>,
        _pin: &Self::ReadPin,
    ) -> Result<bool> {
        Ok(false)
    }
    fn begin_members(
        &self,
        permit: &OperationPermit<'_, 'a>,
        pin: &Self::ReadPin,
        scope: MemberAccessScope,
        grant: RequestGrant<'a>,
    ) -> Result<Self::ReadBorrow>;
    fn inventory_len(
        &self,
        permit: &OperationPermit<'_, 'a>,
        borrow: &Self::ReadBorrow,
    ) -> Result<CheckedMemberCount>;
    fn member_shape(
        &self,
        permit: &OperationPermit<'_, 'a>,
        borrow: &Self::ReadBorrow,
        ordinal: MemberOrdinal,
    ) -> Result<PhysicalMemberShape>;
    fn copy_member(
        &self,
        permit: &OperationPermit<'_, 'a>,
        borrow: &Self::ReadBorrow,
        ordinal: MemberOrdinal,
        offset: u64,
        out: &mut [u8],
    ) -> Result<CheckedExtent>;
    fn prepare(
        &self,
        permit: &OperationPermit<'_, 'a>,
        writer: &mut Self::Writer,
        expected: SnapshotStamp,
        payload: PreparedRootPayload<'a>,
        grant: RequestGrant<'a>,
    ) -> Result<Self::PreparedRoot>;
    fn publish(
        &self,
        permit: &OperationPermit<'_, 'a>,
        writer: &mut Self::Writer,
        prepared: Self::PreparedRoot,
    ) -> Result<Self::InstalledVolatile>;
    fn end_members(&self, permit: &CleanupPermit<'_, 'a>, borrow: Self::ReadBorrow) -> Result<()>;
    fn discard_prepared(
        &self,
        permit: &CleanupPermit<'_, 'a>,
        writer: &Self::Writer,
        prepared: Self::PreparedRoot,
    ) -> Result<()>;
    fn release_pin(&self, permit: &CleanupPermit<'_, 'a>, pin: Self::ReadPin) -> Result<()>;
    fn release_writer(&self, permit: &CleanupPermit<'_, 'a>, writer: Self::Writer) -> Result<()>;
    /// An actual owner may prove absence/drain of an original failed child.
    /// Default refusal is conservative; an error code alone is never proof.
    fn failed_begin_drain(
        &self,
        _permit: &CleanupPermit<'_, 'a>,
        _instance: &Self::Instance,
    ) -> Result<DrainObservation> {
        Ok(DrainObservation::DrainIncomplete)
    }
    fn failed_initialize_drain(&self, _permit: &CleanupPermit<'_, 'a>) -> Result<DrainObservation> {
        Ok(DrainObservation::DrainIncomplete)
    }
    fn close_admission(
        &self,
        permit: &CleanupPermit<'_, 'a>,
        instance: &Self::Instance,
        deadline: CloseDeadline,
    ) -> Result<DrainObservation>;
    fn retire_instance(
        &self,
        permit: &CleanupPermit<'_, 'a>,
        instance: &Self::Instance,
        deadline: CloseDeadline,
    ) -> Result<DrainObservation>;
}

/// Exact native durable provider seam. All associated handle/proof types
/// remain owner-issued; a successful byte operation or file sync alone is
/// never a transaction decision, readiness grant, or object-ID issuance.
#[cfg(feature = "d1c-id1")]
pub trait DurableStorePort<'a> {
    type Instance;
    type ReachableObject;
    type Fence;
    type Observation;
    /// Provider confirms the real live root/object/fence against this exact
    /// borrowed original binding before handling any candidate bytes.
    fn check_binding(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &crate::PhysicalBinding<'_, 'a>,
        grant: &samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<()>;
    /// Provider must consume/check candidate ownership and record any possible
    /// submission; returned observation is scoped to the original attempt, not
    /// an authority to manufacture terminal status. The coordinator retains
    /// the actual opaque native instance and must fence uncertain outcomes.
    /// Independently verify the exact owner pair for a structured file
    /// coordinate against the actual reachable object. Unknown roles refuse;
    /// no inference from opaque ID bytes or equal numeric offsets.
    #[allow(clippy::too_many_arguments)]
    fn check_object_coordinate(
        &self,
        _instance: &Self::Instance,
        _object: &Self::ReachableObject,
        _fence: &Self::Fence,
        _binding: &crate::PhysicalBinding<'_, 'a>,
        _writer: [u8; 16],
        _object_number: u64,
        _grant: &samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<()> {
        Err(crate::error::unsupported())
    }

    /// Independently compare every byte of the complete original physical
    /// prefix preceding the proposed extent while its actual object and
    /// append fence are current. A digest, expected length, or caller's
    /// memory of a successful attempt is not a provider observation.
    /// Default refusal prevents unqualified providers accepting a batch seal.
    fn check_exact_prefix(
        &self,
        _instance: &Self::Instance,
        _object: &Self::ReachableObject,
        _fence: &Self::Fence,
        _binding: &crate::PhysicalBinding<'_, 'a>,
        _prefix: &[u8],
        _grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<()> {
        Err(crate::error::unsupported())
    }

    /// Verify actual clean original fixture genesis immediately before its
    /// first reserve. Owner must retain exact published genesis namespace,
    /// actual immutable objects, current original header and live binding.
    /// Unknown/unqualified providers always refuse; no logical Ready result.
    fn check_clean_genesis(
        &self,
        _instance: &Self::Instance,
        _object: &Self::ReachableObject,
        _fence: &Self::Fence,
        _binding: &crate::PhysicalBinding<'_, 'a>,
        _grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<()> {
        Err(crate::error::unsupported())
    }

    /// Independently re-read actual complete bytes at the end of the same
    /// successful original append/file barrier, not an expected future offset.
    /// Provider must independently verify the original successful barrier,
    /// current original dispatch and exact live reachable object/fence.
    fn check_exact_written_prefix(
        &self,
        _instance: &Self::Instance,
        _object: &Self::ReachableObject,
        _fence: &Self::Fence,
        _binding: &crate::PhysicalBinding<'_, 'a>,
        _prefix: &[u8],
        _grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<()> {
        Err(crate::error::unsupported())
    }

    /// Read-side comparison of one complete, already-confirmed original
    /// physical prefix. The provider must retain its own successful exact
    /// postbarrier byte digest and use the new live Read attempt, not reuse
    /// the earlier writer permit. Neither this read nor caller-supplied bytes
    /// confer logical commit, read authorization or terminal evidence.
    #[allow(clippy::too_many_arguments)]
    fn check_confirmed_read_prefix(
        &self,
        _instance: &Self::Instance,
        _object: &Self::ReachableObject,
        _fence: &Self::Fence,
        _attempt: &crate::DurableAttempt<'_, 'a>,
        _writer: [u8; 16],
        _object_number: u64,
        _sequence: u64,
        _prefix: &[u8],
        _grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<()> {
        Err(crate::error::unsupported())
    }

    /// Preserve an exact original possible submission as unresolved and stop
    /// further physical admission at that actual retained provider fence.
    /// A stale/foreign scope may not fence a successor; unknown support refuses.
    /// This is disposition/cleanup only, never a new operation or abort proof.
    fn fence_original_uncertain(
        &self,
        _instance: &Self::Instance,
        _object: &Self::ReachableObject,
        _fence: &mut Self::Fence,
        _binding: &crate::PhysicalBinding<'_, 'a>,
        _grant: &samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<()> {
        Err(crate::error::unsupported())
    }

    fn submit<'p>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &mut Self::Fence,
        write: crate::PreparedPhysicalWrite<'p, 'a>,
        grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<Self::Observation>;
    fn exact_file_barrier<'p>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &mut Self::Fence,
        binding: &'p crate::PhysicalBinding<'p, 'a>,
        grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<Self::Observation>;
    /// The actual provider independently verifies its opaque observation's
    /// origin, live/retired fence and original operation before giving the
    /// inert evidence tuple. A raw public tuple is never an observation token.
    fn inspect_observation<'p>(
        &self,
        instance: &Self::Instance,
        object: &Self::ReachableObject,
        fence: &Self::Fence,
        binding: &'p crate::PhysicalBinding<'p, 'a>,
        observation: Self::Observation,
        grant: &samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<crate::StageObservation<'p>>;
}

/// Checked coordinator entry: the original Core attempt and actual provider
/// binding are both verified before the first possible submission.
#[cfg(feature = "d1c-id1")]
pub fn submit_checked<'p, 'a, P: DurableStorePort<'a>>(
    port: &P,
    instance: &P::Instance,
    object: &P::ReachableObject,
    fence: &mut P::Fence,
    write: crate::PreparedPhysicalWrite<'p, 'a>,
    grant: &mut samueldb_resource::RequestGrant<'a>,
) -> crate::Result<P::Observation> {
    let checked = write
        .binding()
        .validate_current(grant)
        .and_then(|()| port.check_binding(instance, object, fence, write.binding(), grant));
    if let Err(e) = checked {
        write.release_checked()?;
        return Err(e);
    }
    // A provider must never return a known pre-submission refusal after
    // possible submission. Unknown remains an original-scoped observation.
    port.submit(instance, object, fence, write, grant)
}
#[cfg(feature = "d1c-id1")]
pub fn barrier_checked<'p, 'a, P: DurableStorePort<'a>>(
    port: &P,
    instance: &P::Instance,
    object: &P::ReachableObject,
    fence: &mut P::Fence,
    binding: &'p crate::PhysicalBinding<'p, 'a>,
    grant: &mut samueldb_resource::RequestGrant<'a>,
) -> crate::Result<P::Observation> {
    binding.validate_current(grant)?;
    port.check_binding(instance, object, fence, binding, grant)?;
    port.exact_file_barrier(instance, object, fence, binding, grant)
}
/// Non-overridable reconciliation: use actual provider origin check and
/// independent *current* physical fence check. A retired fence can retain
/// original uncertainty, never a positive active-file proof.
#[cfg(feature = "d1c-id1")]
pub fn reconcile_stage<'p, 'a, P: DurableStorePort<'a>>(
    port: &P,
    instance: &P::Instance,
    object: &P::ReachableObject,
    fence: &P::Fence,
    binding: &'p crate::PhysicalBinding<'p, 'a>,
    observation: P::Observation,
    grant: &samueldb_resource::RequestGrant<'a>,
) -> crate::Result<crate::PhysicalStage<'p, 'a>> {
    if !binding.attempt().same_ledger(grant) {
        return Err(crate::error::denied());
    }
    let facts = port.inspect_observation(instance, object, fence, binding, observation, grant)?;
    let current = port
        .check_binding(instance, object, fence, binding, grant)
        .is_ok();
    crate::PhysicalStage::check(binding, facts, grant, current)
}

/// Inert fixture labels, not an authenticated source, source lease or authority.
#[cfg(feature = "history-point-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoricalFixtureBinding {
    pub store: [u8; 16],
    pub source_digest: [u8; 32],
    pub extent_digest: [u8; 32],
    pub base_frontier: u64,
    pub commit: u64,
    pub catalog_epoch: u64,
}
#[cfg(feature = "history-point-fixture")]
pub struct HistoryDescriptorInput<'b> {
    pub binding: HistoricalFixtureBinding,
    pub object: [u8; 16],
    pub created_at: u64,
    pub bytes: &'b [u8],
}
#[cfg(feature = "history-point-fixture")]
pub enum HistoryReportedPoint<'b> {
    Absent,
    Tombstone { position: u64 },
    Live { position: u64, row: &'b [u8] },
    Unavailable,
}
#[cfg(feature = "history-point-fixture")]
pub struct HistoryPointInput<'b> {
    pub binding: HistoricalFixtureBinding,
    pub object: [u8; 16],
    pub descriptor_created_at: u64,
    pub descriptor_bytes: &'b [u8],
    pub key: &'b [u8],
    pub point: HistoryReportedPoint<'b>,
}

/// Checked borrowed relation descriptor, not catalog/policy authority.
#[cfg(feature = "history-point-fixture")]
pub struct HistoryDescriptorFixture<'b> {
    binding: HistoricalFixtureBinding,
    object: [u8; 16],
    created_at: u64,
    bytes: &'b [u8],
    descriptor: crate::D1cDescriptorView<'b>,
}
#[cfg(feature = "history-point-fixture")]
impl<'b> HistoryDescriptorFixture<'b> {
    pub fn descriptor(&self) -> &crate::D1cDescriptorView<'b> {
        &self.descriptor
    }
    pub fn object(&self) -> [u8; 16] {
        self.object
    }
    pub fn binding(&self) -> HistoricalFixtureBinding {
        self.binding
    }
    pub fn created_at(&self) -> u64 {
        self.created_at
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes
    }
}
/// One-shot borrowed diagnostic fixture. It does not invoke an owner provider,
/// qualify an observed source or establish permission.
///
/// ```compile_fail
/// let fabricated: samueldb_storage_api::HistoricalReadFixture<'static,'static> =
///     samueldb_storage_api::HistoricalReadFixture { descriptor: todo!(), key: todo!(), lineage: todo!() };
/// ```
#[cfg(feature = "history-point-fixture")]
pub struct HistoricalReadFixture<'b, 'a> {
    descriptor: HistoryDescriptorFixture<'b>,
    key: &'b [u8],
    lineage: samueldb_resource::AttemptLineage<'a>,
}
#[cfg(feature = "history-point-fixture")]
fn history_fixture_check<'a>(
    lineage: samueldb_resource::AttemptLineage<'a>,
    g: &mut samueldb_resource::RequestGrant<'a>,
    c: &std::sync::atomic::AtomicBool,
) -> crate::Result<()> {
    if !lineage.matches_grant(g) {
        return Err(crate::error::denied());
    }
    if c.load(std::sync::atomic::Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
#[cfg(feature = "history-point-fixture")]
fn compare_history_fixture_bytes<'a>(
    expected: &[u8],
    observed: &[u8],
    lineage: samueldb_resource::AttemptLineage<'a>,
    g: &mut samueldb_resource::RequestGrant<'a>,
    c: &std::sync::atomic::AtomicBool,
) -> crate::Result<()> {
    history_fixture_check(lineage, g, c)?;
    let size = u64::try_from(expected.len())
        .ok()
        .and_then(|a| {
            u64::try_from(observed.len())
                .ok()
                .and_then(|b| a.checked_add(b))
        })
        .ok_or_else(crate::error::exhausted)?;
    g.check_input_bytes(size)?;
    g.consume_work(size)?;
    if expected.len() != observed.len() {
        return Err(crate::error::denied());
    }
    for (a, b) in expected.chunks(64).zip(observed.chunks(64)) {
        history_fixture_check(lineage, g, c)?;
        if a != b {
            return Err(crate::error::denied());
        }
    }
    history_fixture_check(lineage, g, c)
}
#[cfg(feature = "history-point-fixture")]
impl<'b, 'a> HistoricalReadFixture<'b, 'a> {
    pub fn begin(
        expected: HistoricalFixtureBinding,
        object: [u8; 16],
        key: &'b [u8],
        observed: HistoryDescriptorInput<'b>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &std::sync::atomic::AtomicBool,
    ) -> crate::Result<Self> {
        history_fixture_check(lineage, g, c)?;
        if expected != observed.binding || object != observed.object {
            return Err(crate::error::denied());
        }
        if expected.store == [0; 16]
            || expected.commit <= expected.base_frontier
            || expected.catalog_epoch == 0
            || u128::from_be_bytes(object) < 2
            || observed.created_at == 0
            || observed.created_at > expected.commit
        {
            return Err(crate::error::invalid());
        }
        let size = u64::try_from(observed.bytes.len())
            .ok()
            .and_then(|a| u64::try_from(key.len()).ok().and_then(|b| a.checked_add(b)))
            .ok_or_else(crate::error::exhausted)?;
        g.check_input_bytes(size)?;
        let descriptor = crate::decode_d1c_descriptor(observed.bytes, g, c)?;
        if descriptor.epoch() > expected.catalog_epoch
            || descriptor.epoch() > observed.created_at
            || !matches!(descriptor.shape(), crate::D1cDecodedShape::Relation { .. })
        {
            return Err(crate::error::invalid());
        }
        crate::validate_d1c_key(&descriptor, key, g, c)?;
        history_fixture_check(lineage, g, c)?;
        Ok(Self {
            descriptor: HistoryDescriptorFixture {
                binding: expected,
                object,
                created_at: observed.created_at,
                bytes: observed.bytes,
                descriptor,
            },
            key,
            lineage,
        })
    }
    pub fn descriptor(&self) -> &HistoryDescriptorFixture<'b> {
        &self.descriptor
    }
    pub fn observe(
        self,
        observed: HistoryPointInput<'b>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &std::sync::atomic::AtomicBool,
    ) -> crate::Result<HistoricalPointFactFixture<'b, 'a>> {
        history_fixture_check(self.lineage, g, c)?;
        if observed.binding != self.descriptor.binding
            || observed.object != self.descriptor.object
            || observed.descriptor_created_at != self.descriptor.created_at
        {
            return Err(crate::error::denied());
        }
        let row_len = match &observed.point {
            HistoryReportedPoint::Live { row, .. } => row.len(),
            _ => 0,
        };
        let total = [observed.descriptor_bytes.len(), observed.key.len(), row_len]
            .into_iter()
            .try_fold(0u64, |sum, len| sum.checked_add(u64::try_from(len).ok()?))
            .ok_or_else(crate::error::exhausted)?;
        g.check_input_bytes(total)?;
        compare_history_fixture_bytes(
            self.descriptor.bytes,
            observed.descriptor_bytes,
            self.lineage,
            g,
            c,
        )?;
        compare_history_fixture_bytes(self.key, observed.key, self.lineage, g, c)?;
        let check_position = |position| {
            if position <= self.descriptor.created_at || position > self.descriptor.binding.commit {
                Err(crate::error::invalid())
            } else {
                Ok(())
            }
        };
        let kind = match observed.point {
            HistoryReportedPoint::Absent => HistoryPointKind::ReportedAbsent,
            HistoryReportedPoint::Tombstone { position } => {
                check_position(position)?;
                HistoryPointKind::Tombstone { position }
            }
            HistoryReportedPoint::Live { position, row } => {
                check_position(position)?;
                crate::validate_d1c_record(&self.descriptor.descriptor, self.key, row, g, c)?;
                HistoryPointKind::Live { position, row }
            }
            HistoryReportedPoint::Unavailable => return Err(crate::error::unsupported()),
        };
        history_fixture_check(self.lineage, g, c)?;
        Ok(HistoricalPointFactFixture {
            original: self,
            kind,
            origin: None,
        })
    }
}
#[cfg(feature = "history-point-fixture")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryPointKind<'b> {
    /// Missing according to supplied fixture evidence, never authoritative absence.
    ReportedAbsent,
    Tombstone {
        position: u64,
    },
    Live {
        position: u64,
        row: &'b [u8],
    },
}
/// Local fixture comparison only. No actual Core, Security, Recovery/provider
/// proof or known ordinary result.
///
/// ```compile_fail
/// use samueldb_storage_api::HistoricalPointFactFixture;
/// use samueldb_resource::RequestGrant;
/// use std::sync::atomic::AtomicBool;
/// fn stale<'b,'a>(fact: HistoricalPointFactFixture<'b,'a>, g: &mut RequestGrant<'a>, c: &AtomicBool) {
///     let key = fact.key();
///     let complete = fact.finish(g, c);
///     assert!(!key.is_empty());
/// }
/// ```
#[cfg(feature = "history-point-fixture")]
pub struct HistoricalPointFactFixture<'b, 'a> {
    original: HistoricalReadFixture<'b, 'a>,
    kind: HistoryPointKind<'b>,
    origin: Option<&'b HistoricalFixtureOrigin>,
}
#[cfg(feature = "history-point-fixture")]
impl<'b, 'a> HistoricalPointFactFixture<'b, 'a> {
    pub fn descriptor(&self) -> &HistoryDescriptorFixture<'b> {
        self.original.descriptor()
    }
    pub fn key(&self) -> &[u8] {
        self.original.key
    }
    pub fn kind(&self) -> HistoryPointKind<'_> {
        self.kind
    }
    /// Check exact original fixture lineage before consumer materialization.
    pub fn check_original(
        &self,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &std::sync::atomic::AtomicBool,
    ) -> crate::Result<()> {
        history_fixture_check(self.original.lineage, g, c)
    }
    /// Attach one original fixture owner marker (the concrete owner keeps
    /// its specific marker private). No marker qualifies provider authority.
    pub fn bind_fixture_origin(
        mut self,
        origin: &'b HistoricalFixtureOrigin,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &std::sync::atomic::AtomicBool,
    ) -> crate::Result<Self> {
        self.check_original(g, c)?;
        if self.origin.is_some() {
            return Err(crate::error::denied());
        }
        self.origin = Some(origin);
        Ok(self)
    }
    /// Consume local typestate after ending directly borrowed fact views.
    /// Callers already owning original bytes may retain those independently.
    /// No provider open, source lease or external cleanup is certified.
    pub fn finish(
        self,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &std::sync::atomic::AtomicBool,
    ) -> crate::Result<HistoricalFixtureCompletion<'b, 'a>> {
        history_fixture_check(self.original.lineage, g, c)?;
        Ok(HistoricalFixtureCompletion { fact: self })
    }
}
/// Non-copyable, nonzero-sized local marker. Independent equal-valued
/// instances never compare as the same original borrow. The concrete caller
/// must retain its particular marker privately. This marker has no source,
/// permission or native drain authority; any fixture may create its own.
#[cfg(feature = "history-point-fixture")]
pub struct HistoricalFixtureOrigin {
    _identity: u8,
}
#[cfg(feature = "history-point-fixture")]
impl HistoricalFixtureOrigin {
    pub fn fixture_marker() -> Self {
        Self { _identity: 1 }
    }
    pub fn check_completion<'a>(
        &self,
        completion: &HistoricalFixtureCompletion<'_, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
        c: &std::sync::atomic::AtomicBool,
    ) -> crate::Result<()> {
        completion.fact.check_original(g, c)?;
        if !completion
            .fact
            .origin
            .is_some_and(|origin| core::ptr::eq(origin, self))
        {
            return Err(crate::error::denied());
        }
        Ok(())
    }
}

/// Diagnostic completion only, not a HistoryDrainWitness or release witness.
///
/// ```compile_fail
/// let forged = samueldb_storage_api::HistoricalFixtureCompletion { fact: todo!() };
/// ```
#[cfg(feature = "history-point-fixture")]
pub struct HistoricalFixtureCompletion<'b, 'a> {
    fact: HistoricalPointFactFixture<'b, 'a>,
}
#[cfg(feature = "history-point-fixture")]
impl HistoricalFixtureCompletion<'_, '_> {
    pub fn binding(&self) -> HistoricalFixtureBinding {
        self.fact.original.descriptor.binding
    }
}

#[cfg(all(test, feature = "history-point-fixture"))]
mod historical_fixture_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    use std::sync::atomic::{AtomicBool, Ordering};
    const KEY: &[u8] = &[3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1];
    const ROW: &[u8] = &[
        8, 20, 3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1, 4, 8, 3, 2, 1, 123, 3, 2, 2, 1,
    ];
    const OBJECT: [u8; 16] = 2u128.to_be_bytes();
    const BINDING: HistoricalFixtureBinding = HistoricalFixtureBinding {
        store: [1; 16],
        source_digest: [2; 32],
        extent_digest: [3; 32],
        base_frontier: 1,
        commit: 4,
        catalog_epoch: 1,
    };
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::OutputBytes, 10000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::NestingDepth, 8)
    }
    fn descriptor<'a>(
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> samueldb_resource::ChargedBuffer<'a, Vec<u8>> {
        let fields = [
            crate::D1cField {
                id: 1u128.to_be_bytes(),
                name: "id",
                type_code: 1,
                nullable: false,
            },
            crate::D1cField {
                id: 2u128.to_be_bytes(),
                name: "amount",
                type_code: 2,
                nullable: false,
            },
        ];
        crate::encode_d1c_descriptor(
            1,
            "items",
            crate::D1cDescriptorShape::Relation {
                primary: fields[0].id,
                fields: &fields,
            },
            g,
            c,
        )
        .unwrap()
    }
    fn begin<'a, 'b>(
        descriptor: &'b [u8],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> crate::Result<HistoricalReadFixture<'b, 'a>> {
        HistoricalReadFixture::begin(
            BINDING,
            OBJECT,
            KEY,
            HistoryDescriptorInput {
                binding: BINDING,
                object: OBJECT,
                created_at: 1,
                bytes: descriptor,
            },
            lineage,
            g,
            c,
        )
    }
    fn observation<'b>(
        descriptor: &'b [u8],
        point: HistoryReportedPoint<'b>,
    ) -> HistoryPointInput<'b> {
        HistoryPointInput {
            binding: BINDING,
            object: OBJECT,
            descriptor_created_at: 1,
            descriptor_bytes: descriptor,
            key: KEY,
            point,
        }
    }
    #[test]
    fn checked_point_and_distinct_reported_absences() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut parent = ledger.admit(Estimate::known(q)).unwrap();
        let (mut g, lineage) = parent.split_attempt(q).unwrap();
        let c = AtomicBool::new(false);
        let descriptor = descriptor(&mut g, &c);
        for (reported, expected) in [
            (
                HistoryReportedPoint::Live {
                    position: 3,
                    row: ROW,
                },
                HistoryPointKind::Live {
                    position: 3,
                    row: ROW,
                },
            ),
            (
                HistoryReportedPoint::Tombstone { position: 4 },
                HistoryPointKind::Tombstone { position: 4 },
            ),
            (
                HistoryReportedPoint::Absent,
                HistoryPointKind::ReportedAbsent,
            ),
        ] {
            let prepared = begin(descriptor.as_slice(), lineage, &mut g, &c).unwrap();
            assert_eq!(prepared.descriptor().descriptor().epoch(), 1);
            assert_eq!(prepared.descriptor().object(), OBJECT);
            let fact = prepared
                .observe(observation(descriptor.as_slice(), reported), &mut g, &c)
                .unwrap();
            fact.check_original(&mut g, &c).unwrap();
            assert_eq!(fact.key(), KEY);
            assert_eq!(fact.kind(), expected);
            assert_eq!(fact.finish(&mut g, &c).unwrap().binding(), BINDING);
        }
        descriptor.release_checked().unwrap();
        g.release_checked().unwrap();
        parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn wrong_scope_key_version_and_unknown_never_complete() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut parent = ledger.admit(Estimate::known(q)).unwrap();
        let (mut g, lineage) = parent.split_attempt(q).unwrap();
        let c = AtomicBool::new(false);
        let descriptor = descriptor(&mut g, &c);
        let bytes = descriptor.as_slice();
        let mut other = observation(bytes, HistoryReportedPoint::Absent);
        other.binding.extent_digest = [9; 32];
        let mut wrong_key = observation(bytes, HistoryReportedPoint::Absent);
        wrong_key.key = &[3, 2, 1, 7];
        let mut wrong_creation = observation(bytes, HistoryReportedPoint::Absent);
        wrong_creation.descriptor_created_at = 2;
        let mut wrong_desc = observation(bytes, HistoryReportedPoint::Absent);
        wrong_desc.descriptor_bytes = &[8, 0];
        let mut malformed = ROW.to_vec();
        malformed.push(0);
        let mut mismatch = ROW.to_vec();
        mismatch[11] = 2;
        for bad in [
            other,
            wrong_key,
            wrong_creation,
            wrong_desc,
            observation(bytes, HistoryReportedPoint::Unavailable),
            observation(bytes, HistoryReportedPoint::Tombstone { position: 1 }),
            observation(
                bytes,
                HistoryReportedPoint::Live {
                    position: 5,
                    row: ROW,
                },
            ),
            observation(
                bytes,
                HistoryReportedPoint::Live {
                    position: 3,
                    row: &malformed,
                },
            ),
            observation(
                bytes,
                HistoryReportedPoint::Live {
                    position: 3,
                    row: &mismatch,
                },
            ),
        ] {
            assert!(begin(bytes, lineage, &mut g, &c)
                .unwrap()
                .observe(bad, &mut g, &c)
                .is_err());
        }
        assert!(begin(bytes, lineage, &mut g, &c)
            .unwrap()
            .observe(observation(bytes, HistoryReportedPoint::Absent), &mut g, &c)
            .is_ok());
        descriptor.release_checked().unwrap();
        g.release_checked().unwrap();
        parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn same_label_foreign_attempt_and_cancellation_refuse() {
        let q = budget();
        let twice = q.checked_add(q).unwrap();
        let ledger = ResourceLedger::new(twice);
        let mut parent = ledger.admit(Estimate::known(twice)).unwrap();
        let (mut g, lineage) = parent.split_attempt(q).unwrap();
        let (mut other, _) = parent.split_attempt(q).unwrap();
        let c = AtomicBool::new(false);
        let descriptor = descriptor(&mut g, &c);
        let bytes = descriptor.as_slice();
        assert!(begin(bytes, lineage, &mut other, &c).is_err());
        assert!(begin(bytes, lineage, &mut g, &c)
            .unwrap()
            .observe(
                observation(bytes, HistoryReportedPoint::Absent),
                &mut other,
                &c
            )
            .is_err());
        let fact = begin(bytes, lineage, &mut g, &c)
            .unwrap()
            .observe(observation(bytes, HistoryReportedPoint::Absent), &mut g, &c)
            .unwrap();
        assert!(fact.check_original(&mut other, &c).is_err());
        c.store(true, Ordering::Release);
        assert!(fact.finish(&mut g, &c).is_err());
        c.store(false, Ordering::Release);
        let fact = begin(bytes, lineage, &mut g, &c)
            .unwrap()
            .observe(observation(bytes, HistoryReportedPoint::Absent), &mut g, &c)
            .unwrap();
        assert!(fact.finish(&mut other, &c).is_err());
        descriptor.release_checked().unwrap();
        other.release_checked().unwrap();
        g.release_checked().unwrap();
        parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(all(test, feature = "history-point-fixture"))]
mod historical_origin_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use std::sync::atomic::AtomicBool;
    #[test]
    fn exact_marker_not_public_label_and_no_rebind() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::OutputBytes, 10000)
            .with(Dimension::NestingDepth, 8)
            .with(Dimension::WorkUnits, 100000);
        let ledger = ResourceLedger::new(q);
        let mut parent = ledger.admit(Estimate::known(q)).unwrap();
        let (mut g, lineage) = parent.split_attempt(q).unwrap();
        let c = AtomicBool::new(false);
        let fields = [crate::D1cField {
            id: 1u128.to_be_bytes(),
            name: "id",
            type_code: 1,
            nullable: false,
        }];
        let desc = crate::encode_d1c_descriptor(
            1,
            "source",
            crate::D1cDescriptorShape::Relation {
                primary: fields[0].id,
                fields: &fields,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let key = &[3, 2, 1, 7];
        let binding = HistoricalFixtureBinding {
            store: [1; 16],
            source_digest: [2; 32],
            extent_digest: [3; 32],
            base_frontier: 0,
            commit: 2,
            catalog_epoch: 1,
        };
        let object = 2u128.to_be_bytes();
        macro_rules! build {
            ($g:expr) => {{
                HistoricalReadFixture::begin(
                    binding,
                    object,
                    key,
                    HistoryDescriptorInput {
                        binding,
                        object,
                        created_at: 1,
                        bytes: desc.as_slice(),
                    },
                    lineage,
                    $g,
                    &c,
                )
                .unwrap()
                .observe(
                    HistoryPointInput {
                        binding,
                        object,
                        descriptor_created_at: 1,
                        descriptor_bytes: desc.as_slice(),
                        key,
                        point: HistoryReportedPoint::Absent,
                    },
                    $g,
                    &c,
                )
                .unwrap()
            }};
        }
        let owner = HistoricalFixtureOrigin::fixture_marker();
        let foreign = HistoricalFixtureOrigin::fixture_marker();
        let unbound = build!(&mut g).finish(&mut g, &c).unwrap();
        assert!(owner.check_completion(&unbound, &mut g, &c).is_err());
        let fact = build!(&mut g)
            .bind_fixture_origin(&owner, &mut g, &c)
            .unwrap();
        assert!(fact.bind_fixture_origin(&foreign, &mut g, &c).is_err());
        let completion = build!(&mut g)
            .bind_fixture_origin(&owner, &mut g, &c)
            .unwrap()
            .finish(&mut g, &c)
            .unwrap();
        assert!(foreign.check_completion(&completion, &mut g, &c).is_err());
        owner.check_completion(&completion, &mut g, &c).unwrap();
        desc.release_checked().unwrap();
        g.release_checked().unwrap();
        parent.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
