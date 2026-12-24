//! # Ownership
//! Coherent, inert diagnostic metadata projected from a single owner observation.
//! # Does not own
//! Snapshot pins, provider readiness, identity authority, catalog or commit receipts.
//! # Invariants
//! Missing evidence is not genesis. A volatile descriptor never reports durable
//! state; numeric equality of local identifiers is not live-root identity.
//! # Integration
//! Authorized Core owner -> exact EnginePort observation -> inert descriptor.

use crate::capability::EffectiveCapabilities;
use crate::database_id::DatabaseId;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_registry::LocalScope;

/// Original owner-sourced metadata. The caller must obtain these components as
/// one coherent observation, never independently resample under different cuts.
/// This carrier itself is not permission to access an engine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OwnerCutObservation {
    pub frontier: Option<u64>,
    pub catalog_epoch: Option<u64>,
    /// A durable frontier is not admitted in G1-V. Its presence here lets the
    /// volatile facade detect contradiction rather than silently drop evidence.
    pub durable_frontier: Option<u64>,
}

impl OwnerCutObservation {
    pub const fn volatile(frontier: u64, catalog_epoch: u64) -> Self {
        Self {
            frontier: Some(frontier),
            catalog_epoch: Some(catalog_epoch),
            durable_frontier: None,
        }
    }
}

/// Lifecycle display evidence only; Open is not a reusable Ready token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DescriptorLifecycle {
    Open,
    Closing,
    Closed,
}

/// Inert metadata, with no public constructor, raw provider/handle or
/// serialization. Equal local identifiers in separate registries need not
/// designate the same instance.
#[derive(Debug)]
pub struct DatabaseDescriptor {
    database_id: DatabaseId,
    scope: LocalScope,
    effective: EffectiveCapabilities,
    lifecycle: DescriptorLifecycle,
    frontier: u64,
    catalog_epoch: u64,
}

impl DatabaseDescriptor {
    /// Only the Core owner, after live disclosure and lifecycle checks on its
    /// exact bound port, may project an observed cut. This validates the
    /// captured tuple, not its underlying provider authority.
    pub(crate) fn from_owner_cut(
        database_id: DatabaseId,
        scope: LocalScope,
        effective: EffectiveCapabilities,
        lifecycle: DescriptorLifecycle,
        observation: OwnerCutObservation,
    ) -> Result<Self> {
        if scope != effective.scope() {
            return Err(G1vError::refusal(
                ErrorCode::Denied,
                OperationPhase::Admission,
            ));
        }
        if observation.durable_frontier.is_some() {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Admission,
            ));
        }
        let (Some(frontier), Some(catalog_epoch)) =
            (observation.frontier, observation.catalog_epoch)
        else {
            return Err(G1vError::refusal(
                ErrorCode::Unavailable,
                OperationPhase::Admission,
            ));
        };
        // The frontier and catalog epoch are independent owner coordinates.
        // In particular, the owner's counter-exhaustion fixture may supply a
        // high catalog epoch with a smaller frontier. Do not infer inequality
        // or resample/rewrite either reported coordinate here.
        Ok(Self {
            database_id,
            scope,
            effective,
            lifecycle,
            frontier,
            catalog_epoch,
        })
    }

    pub const fn database_id(&self) -> &DatabaseId {
        &self.database_id
    }

    pub const fn scope(&self) -> LocalScope {
        self.scope
    }

    pub const fn effective_capabilities(&self) -> EffectiveCapabilities {
        self.effective
    }

    pub const fn lifecycle(&self) -> DescriptorLifecycle {
        self.lifecycle
    }

    pub const fn frontier(&self) -> u64 {
        self.frontier
    }

    pub const fn catalog_epoch(&self) -> u64 {
        self.catalog_epoch
    }
}

#[cfg(all(test, feature = "g1-v"))]
mod tests {
    use super::*;
    use crate::capability::{negotiate, CapabilityRequest};
    use samueldb_registry::{Descriptor, Registry, ReviewedStaticRecord, SemanticEvidence};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    #[test]
    fn coherent_owner_cut_is_inert_and_missing_is_not_genesis() {
        let ledger = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000),
        );
        let bytes = Registry::required_book_bytes(1).unwrap();
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 1).unwrap();
        let descriptor = Descriptor::local_g1v([1; 32], [2; 32]);
        let scope = LocalScope::from_reviewed_label([3; 16]);
        let adapter = ();
        let mut bootstrap = registry.bootstrap().unwrap();
        let record = ReviewedStaticRecord {
            descriptor,
            scope,
            semantic_evidence: SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
        };
        let candidate = bootstrap
            .prepare_static(&adapter, descriptor, scope, record)
            .unwrap();
        let _binding = bootstrap.bind_approved_static(candidate, 0).unwrap();
        let view = bootstrap.view().unwrap();
        let mut grant = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
        let caps = negotiate(
            CapabilityRequest::volatile(&[], &[]),
            scope,
            &view,
            &mut grant,
        )
        .unwrap()
        .effective();
        let id = DatabaseId::from_lease_sequence(1);
        let project = |cut| {
            DatabaseDescriptor::from_owner_cut(id, scope, caps, DescriptorLifecycle::Open, cut)
        };
        let genesis = project(OwnerCutObservation::volatile(0, 0)).unwrap();
        let schema = project(OwnerCutObservation::volatile(1, 1)).unwrap();
        let data = project(OwnerCutObservation::volatile(2, 1)).unwrap();
        assert_eq!((genesis.frontier(), genesis.catalog_epoch()), (0, 0));
        assert_eq!((schema.frontier(), schema.catalog_epoch()), (1, 1));
        assert_eq!((data.frontier(), data.catalog_epoch()), (2, 1));
        assert_eq!(data.database_id().sequence(), 1);
        assert!(matches!(project(OwnerCutObservation {
            frontier: None, catalog_epoch: Some(0), durable_frontier: None,
        }), Err(e) if e.code() == ErrorCode::Unavailable));
        let independent = project(OwnerCutObservation::volatile(13, u64::MAX)).unwrap();
        assert_eq!(
            (independent.frontier(), independent.catalog_epoch()),
            (13, u64::MAX)
        );
        assert!(matches!(project(OwnerCutObservation {
            frontier: Some(2), catalog_epoch: Some(1), durable_frontier: Some(2),
        }), Err(e) if e.code() == ErrorCode::Unsupported));
        let foreign = LocalScope::from_reviewed_label([4; 16]);
        assert!(
            matches!(DatabaseDescriptor::from_owner_cut(id, foreign, caps,
            DescriptorLifecycle::Open, OwnerCutObservation::volatile(2,1)),
            Err(e) if e.code() == ErrorCode::Denied)
        );
    }
}

#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DurableDescriptor {
    pub store: crate::database_id::StoreId,
    pub capabilities: crate::capability::DurableCapabilities,
    pub frontier: Option<u64>,
    pub catalog_epoch: Option<u64>,
    pub allocation_proof_available: bool,
}
