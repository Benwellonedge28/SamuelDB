//! Static trusted-host review is distinct from inert descriptor claims. No
//! downloader, installer, dynamic loader, provider method or executable artifact.

#[cfg(feature = "g1-v")]
use crate::SemanticEvidence;
use crate::{Descriptor, LocalScope, Registry};

/// This record is supplied by the trusted embedding host from reviewed static
/// assembly. It is inert and is not a runtime conformance attestation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "g1-v")]
pub struct ReviewedStaticRecord {
    pub descriptor: Descriptor,
    pub scope: LocalScope,
    pub semantic_evidence: SemanticEvidence,
}

/// Distinct evidence from trusted review of the exact Q0 assembly, not an
/// ordinary read/write/order review. No runtime proof or cryptographic
/// attestation is inferred from these assertions or descriptor fingerprints.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "g1-v")]
pub struct Q0ConformanceEvidence {
    pub field_rights: bool,
    pub exact_drain: bool,
    pub final_transfer: bool,
    pub no_pre_release_disclosure: bool,
}
#[cfg(feature = "g1-v")]
impl Q0ConformanceEvidence {
    pub(crate) const fn complete(self) -> bool {
        self.field_rights
            && self.exact_drain
            && self.final_transfer
            && self.no_pre_release_disclosure
    }
}

/// Exact specialized static review input at the existing trusted host
/// bootstrap boundary. Holds the original adapter borrow, rather than a
/// replaceable caller operand or an inert descriptor alone. Not a binding.
#[must_use]
#[cfg(feature = "g1-v")]
pub struct ReviewedQ0StaticRecord<'h, P> {
    pub(crate) assembly: ReviewedSpecializedAssembly<'h, P>,
    pub(crate) q0: Q0ConformanceEvidence,
}
#[cfg(feature = "g1-v")]
impl<'h, P> ReviewedQ0StaticRecord<'h, P> {
    /// Assembly owner supplies the exact reviewed assembly/adapter input.
    /// This creates no authority outside the trusted bootstrap preparation.
    pub const fn new(
        adapter: &'h P,
        descriptor: Descriptor,
        scope: LocalScope,
        semantic_evidence: SemanticEvidence,
        q0: Q0ConformanceEvidence,
    ) -> Self {
        Self {
            assembly: ReviewedSpecializedAssembly {
                adapter,
                descriptor,
                scope,
                semantic_evidence,
            },
            q0,
        }
    }
}

/// Owner-local common input to exact static review. Neither a descriptor nor
/// this borrowed assembly alone establishes specialized conformance.
#[cfg(feature = "g1-v")]
pub(crate) struct ReviewedSpecializedAssembly<'h, P> {
    pub(crate) adapter: &'h P,
    pub(crate) descriptor: Descriptor,
    pub(crate) scope: LocalScope,
    pub(crate) semantic_evidence: SemanticEvidence,
}

/// Aggregate conformance requires its own independently reviewed assertions.
/// Ordinary projection review facts cannot satisfy this separate input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "g1-v")]
pub struct Q0AggregateConformanceEvidence {
    pub operand_output_permission_separation: bool,
    pub count_only_zero_operand: bool,
    pub exact_drain: bool,
    pub disjoint_envelope_custody: bool,
    pub final_transfer: bool,
    pub no_pre_release_disclosure: bool,
}
#[cfg(feature = "g1-v")]
impl Q0AggregateConformanceEvidence {
    pub(crate) const fn complete(self) -> bool {
        self.operand_output_permission_separation
            && self.count_only_zero_operand
            && self.exact_drain
            && self.disjoint_envelope_custody
            && self.final_transfer
            && self.no_pre_release_disclosure
    }
}

/// Exact independently reviewed aggregate assembly. Input statements are not
/// runtime evidence. No conversion from a projection review exists.
/// ```compile_fail
/// use samueldb_registry::{ReviewedQ0StaticRecord, ReviewedQ0AggregateStaticRecord};
/// fn reuse_projection_as_aggregate<'h, P>(r: ReviewedQ0StaticRecord<'h, P>)
///     -> ReviewedQ0AggregateStaticRecord<'h, P> { r }
/// ```
#[must_use]
#[cfg(feature = "g1-v")]
pub struct ReviewedQ0AggregateStaticRecord<'h, P> {
    pub(crate) assembly: ReviewedSpecializedAssembly<'h, P>,
    pub(crate) aggregate: Q0AggregateConformanceEvidence,
}
#[cfg(feature = "g1-v")]
impl<'h, P> ReviewedQ0AggregateStaticRecord<'h, P> {
    pub const fn new(
        adapter: &'h P,
        descriptor: Descriptor,
        scope: LocalScope,
        semantic_evidence: SemanticEvidence,
        aggregate: Q0AggregateConformanceEvidence,
    ) -> Self {
        Self {
            assembly: ReviewedSpecializedAssembly {
                adapter,
                descriptor,
                scope,
                semantic_evidence,
            },
            aggregate,
        }
    }
}

/// Independently reviewed grouped reference conformance. No reuse of
/// projection, aggregate, or the other static class's reviewed evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "g1-v")]
pub struct Q0GroupedConformanceEvidence {
    pub grouping_operand_output_permission_separation: bool,
    pub nullable_key_exact_order: bool,
    pub exact_drain: bool,
    pub disjoint_envelope_custody: bool,
    pub final_transfer: bool,
    pub no_pre_release_disclosure: bool,
}
#[cfg(feature = "g1-v")]
impl Q0GroupedConformanceEvidence {
    pub(crate) const fn complete(self) -> bool {
        self.grouping_operand_output_permission_separation
            && self.nullable_key_exact_order
            && self.exact_drain
            && self.disjoint_envelope_custody
            && self.final_transfer
            && self.no_pre_release_disclosure
    }
}

/// Exact grouped assembly review input; only trusted bootstrap checks may
/// mint original registry binding. These facts are not runtime evidence.
/// ```compile_fail
/// use samueldb_registry::{ReviewedQ0AggregateStaticRecord, ReviewedQ0GroupedStaticRecord};
/// fn reuse_aggregate<'h, P>(r: ReviewedQ0AggregateStaticRecord<'h, P>)
///     -> ReviewedQ0GroupedStaticRecord<'h, P> { r }
/// ```
/// ```compile_fail
/// use samueldb_registry::{ReviewedQ0OrderedStaticRecord, ReviewedQ0GroupedStaticRecord};
/// fn reuse_other<'h, P>(r: ReviewedQ0OrderedStaticRecord<'h, P>)
///     -> ReviewedQ0GroupedStaticRecord<'h, P> { r }
/// ```
#[must_use]
#[cfg(feature = "g1-v")]
pub struct ReviewedQ0GroupedStaticRecord<'h, P> {
    pub(crate) assembly: ReviewedSpecializedAssembly<'h, P>,
    pub(crate) grouped: Q0GroupedConformanceEvidence,
}
#[cfg(feature = "g1-v")]
impl<'h, P> ReviewedQ0GroupedStaticRecord<'h, P> {
    pub const fn new(
        adapter: &'h P,
        descriptor: Descriptor,
        scope: LocalScope,
        semantic_evidence: SemanticEvidence,
        grouped: Q0GroupedConformanceEvidence,
    ) -> Self {
        Self {
            assembly: ReviewedSpecializedAssembly {
                adapter,
                descriptor,
                scope,
                semantic_evidence,
            },
            grouped,
        }
    }
}

/// Independently reviewed ordered reference conformance. No reuse of
/// projection, aggregate, or the other static class's reviewed evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "g1-v")]
pub struct Q0OrderedConformanceEvidence {
    pub ordering_operand_output_permission_separation: bool,
    pub exact_stable_null_last_order: bool,
    pub exact_drain: bool,
    pub disjoint_envelope_custody: bool,
    pub final_transfer: bool,
    pub no_pre_release_disclosure: bool,
}
#[cfg(feature = "g1-v")]
impl Q0OrderedConformanceEvidence {
    pub(crate) const fn complete(self) -> bool {
        self.ordering_operand_output_permission_separation
            && self.exact_stable_null_last_order
            && self.exact_drain
            && self.disjoint_envelope_custody
            && self.final_transfer
            && self.no_pre_release_disclosure
    }
}

/// Exact ordered assembly review input; only trusted bootstrap checks may
/// mint original registry binding. These facts are not runtime evidence.
/// ```compile_fail
/// use samueldb_registry::{ReviewedQ0AggregateStaticRecord, ReviewedQ0OrderedStaticRecord};
/// fn reuse_aggregate<'h, P>(r: ReviewedQ0AggregateStaticRecord<'h, P>)
///     -> ReviewedQ0OrderedStaticRecord<'h, P> { r }
/// ```
/// ```compile_fail
/// use samueldb_registry::{ReviewedQ0GroupedStaticRecord, ReviewedQ0OrderedStaticRecord};
/// fn reuse_other<'h, P>(r: ReviewedQ0GroupedStaticRecord<'h, P>)
///     -> ReviewedQ0OrderedStaticRecord<'h, P> { r }
/// ```
#[must_use]
#[cfg(feature = "g1-v")]
pub struct ReviewedQ0OrderedStaticRecord<'h, P> {
    pub(crate) assembly: ReviewedSpecializedAssembly<'h, P>,
    pub(crate) ordered: Q0OrderedConformanceEvidence,
}
#[cfg(feature = "g1-v")]
impl<'h, P> ReviewedQ0OrderedStaticRecord<'h, P> {
    pub const fn new(
        adapter: &'h P,
        descriptor: Descriptor,
        scope: LocalScope,
        semantic_evidence: SemanticEvidence,
        ordered: Q0OrderedConformanceEvidence,
    ) -> Self {
        Self {
            assembly: ReviewedSpecializedAssembly {
                adapter,
                descriptor,
                scope,
                semantic_evidence,
            },
            ordered,
        }
    }
}

/// Independent join review facts; never inferred from another class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "g1-v")]
pub struct Q0JoinConformanceEvidence {
    pub distinct_role_permission_separation: bool,
    pub exact_role_pass_completion: bool,
    pub exact_drain: bool,
    pub disjoint_envelope_custody: bool,
    pub final_transfer: bool,
    pub no_pre_release_disclosure: bool,
}
#[cfg(feature = "g1-v")]
impl Q0JoinConformanceEvidence {
    pub(crate) const fn complete(self) -> bool {
        self.distinct_role_permission_separation
            && self.exact_role_pass_completion
            && self.exact_drain
            && self.disjoint_envelope_custody
            && self.final_transfer
            && self.no_pre_release_disclosure
    }
}

/// Exact reviewed static assembly input, not runtime qualification.
/// ```compile_fail
/// use samueldb_registry::{ReviewedQ0StaticRecord, ReviewedQ0JoinStaticRecord};
/// fn projection_is_not<'h,P>(r: ReviewedQ0StaticRecord<'h,P>) -> ReviewedQ0JoinStaticRecord<'h,P> { r }
/// ```
/// ```compile_fail
/// use samueldb_registry::{ReviewedK1PointStaticRecord, ReviewedQ0JoinStaticRecord};
/// fn peer_is_not<'h,P>(r: ReviewedK1PointStaticRecord<'h,P>) -> ReviewedQ0JoinStaticRecord<'h,P> { r }
/// ```
#[must_use]
#[cfg(feature = "g1-v")]
pub struct ReviewedQ0JoinStaticRecord<'h, P> {
    pub(crate) assembly: ReviewedSpecializedAssembly<'h, P>,
    pub(crate) join: Q0JoinConformanceEvidence,
}
#[cfg(feature = "g1-v")]
impl<'h, P> ReviewedQ0JoinStaticRecord<'h, P> {
    pub const fn new(
        adapter: &'h P,
        descriptor: Descriptor,
        scope: LocalScope,
        semantic_evidence: SemanticEvidence,
        join: Q0JoinConformanceEvidence,
    ) -> Self {
        Self {
            assembly: ReviewedSpecializedAssembly {
                adapter,
                descriptor,
                scope,
                semantic_evidence,
            },
            join,
        }
    }
}

/// Independent point review facts; never inferred from another class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "g1-v")]
pub struct K1PointConformanceEvidence {
    pub exact_descriptor_key_rights: bool,
    pub exact_single_point_resolution: bool,
    pub distinct_point_child_drain: bool,
    pub disjoint_envelope_custody: bool,
    pub final_transfer: bool,
    pub no_pre_release_disclosure: bool,
}
#[cfg(feature = "g1-v")]
impl K1PointConformanceEvidence {
    pub(crate) const fn complete(self) -> bool {
        self.exact_descriptor_key_rights
            && self.exact_single_point_resolution
            && self.distinct_point_child_drain
            && self.disjoint_envelope_custody
            && self.final_transfer
            && self.no_pre_release_disclosure
    }
}

/// Exact reviewed static assembly input, not runtime qualification.
/// ```compile_fail
/// use samueldb_registry::{ReviewedQ0StaticRecord, ReviewedK1PointStaticRecord};
/// fn projection_is_not<'h,P>(r: ReviewedQ0StaticRecord<'h,P>) -> ReviewedK1PointStaticRecord<'h,P> { r }
/// ```
/// ```compile_fail
/// use samueldb_registry::{ReviewedQ0JoinStaticRecord, ReviewedK1PointStaticRecord};
/// fn peer_is_not<'h,P>(r: ReviewedQ0JoinStaticRecord<'h,P>) -> ReviewedK1PointStaticRecord<'h,P> { r }
/// ```
#[must_use]
#[cfg(feature = "g1-v")]
pub struct ReviewedK1PointStaticRecord<'h, P> {
    pub(crate) assembly: ReviewedSpecializedAssembly<'h, P>,
    pub(crate) point: K1PointConformanceEvidence,
}
#[cfg(feature = "g1-v")]
impl<'h, P> ReviewedK1PointStaticRecord<'h, P> {
    pub const fn new(
        adapter: &'h P,
        descriptor: Descriptor,
        scope: LocalScope,
        semantic_evidence: SemanticEvidence,
        point: K1PointConformanceEvidence,
    ) -> Self {
        Self {
            assembly: ReviewedSpecializedAssembly {
                adapter,
                descriptor,
                scope,
                semantic_evidence,
            },
            point,
        }
    }
}

/// Private fields bind the accepted candidate to one root and original adapter.
/// ```compile_fail
/// use samueldb_registry::{ApprovedStaticBinding, Descriptor, LocalScope, Registry};
/// fn forge<'h, 'a, P>(
///     root: &'h Registry<'a>, adapter: &'h P, descriptor: Descriptor, scope: LocalScope,
/// ) -> ApprovedStaticBinding<'h, 'a, P> {
///     ApprovedStaticBinding { root, adapter, descriptor, scope }
/// }
/// ```
#[must_use]
pub struct ApprovedStaticBinding<'h, 'a, P> {
    pub(crate) root: &'h Registry<'a>,
    pub(crate) adapter: &'h P,
    pub(crate) descriptor: Descriptor,
    pub(crate) scope: LocalScope,
    #[cfg(feature = "d1c-id1")]
    pub(crate) reviewed_predecessor: u64,
}

/// Reviewed mode3 static source labels plus independent qualification references.
/// These assertions never create actual durable or writer authority.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct D1cConformanceEvidence {
    pub provider_qualification: [u8; 32],
    pub exact_identity: bool,
    pub fenced_writer: bool,
    pub recovery: bool,
    pub durable_barrier: bool,
    pub exact_cleanup: bool,
}
#[cfg(feature = "d1c-id1")]
impl D1cConformanceEvidence {
    pub(crate) const fn complete(self) -> bool {
        self.exact_identity
            && self.fenced_writer
            && self.recovery
            && self.durable_barrier
            && self.exact_cleanup
    }
}
/// Original exact host-owned adapter borrow, not detached metadata or provider activation.
#[cfg(feature = "d1c-id1")]
#[must_use]
pub struct ReviewedD1cStaticRecord<'h, P> {
    pub(crate) adapter: &'h P,
    pub(crate) descriptor: Descriptor,
    pub(crate) scope: LocalScope,
    pub(crate) evidence: D1cConformanceEvidence,
}
#[cfg(feature = "d1c-id1")]
impl<'h, P> ReviewedD1cStaticRecord<'h, P> {
    pub const fn new(
        adapter: &'h P,
        descriptor: Descriptor,
        scope: LocalScope,
        evidence: D1cConformanceEvidence,
    ) -> Self {
        Self {
            adapter,
            descriptor,
            scope,
            evidence,
        }
    }
}
