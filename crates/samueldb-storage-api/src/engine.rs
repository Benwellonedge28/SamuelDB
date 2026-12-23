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
