//! Closed G1-V typed relation/KV logical intent and result carriers.
//! No model registration, codec, provider, transaction authority or other model.
#![forbid(unsafe_code)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod adapter;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod key_value;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod model;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod model_descriptor;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod model_id;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub mod relational;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use adapter::{
    project_read_reference, resolve_object, validate_found, PageBuilder, PageCoverage,
};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use model::*;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use model_descriptor::ModelDescriptor;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use model_id::{ModelKind, ObjectHandle, ObjectRef};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use samueldb_catalog::CreationSpec;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use samueldb_schema::{FieldDeclaration, KvSpec};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use samueldb_types::{
    compare_keys, CheckedBytes, CheckedText, DeclaredType, FieldRole, FieldSpec, FieldValue,
    FieldValues, Record, RecordLayout, TypeContext, TypeDescriptor, TypeRole, Value,
};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn invalid() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::InvalidValue,
        samueldb_error::OperationPhase::Validation,
    )
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn denied() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::Denied,
        samueldb_error::OperationPhase::Scope,
    )
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn exhausted() -> samueldb_error::G1vError {
    samueldb_error::G1vError::budget_exceeded(samueldb_error::OperationPhase::Admission)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn unsupported() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::Unsupported,
        samueldb_error::OperationPhase::Scope,
    )
}

// Pure fixture cells are selected independently. Their fixture APIs are not
// EnginePort capabilities; no selector activates a live Model provider.
const _: () = {
    let selected = cfg!(feature = "model-graph1-path-pure") as usize
        + cfg!(feature = "model-tensor1-shape-pure") as usize
        + cfg!(feature = "model-coo1-lookup-pure") as usize
        + cfg!(feature = "model-sp1-box-pure") as usize
        + cfg!(feature = "model-event1-candidate-pure") as usize
        + cfg!(feature = "model-media1-range-pure") as usize
        + cfg!(feature = "model-media-lineage1-fixture") as usize
        + cfg!(feature = "model-temp1-overlap-pure") as usize
        + cfg!(feature = "model-sp-node1-split-proposal-pure") as usize
        + cfg!(feature = "model-sci1-observation-pure") as usize
        + cfg!(feature = "model-qdata1-histogram-pure") as usize
        + cfg!(feature = "model-doc1-path-pure") as usize
        + cfg!(feature = "model-doc1-set-proposal") as usize
        + cfg!(feature = "model-vec1-l2-pure") as usize
        + cfg!(feature = "model-ts1-window-pure") as usize
        + cfg!(feature = "query-view1-delta-fixture") as usize;
    assert!(
        selected <= 1,
        "select exactly one independent pure Model fixture cell"
    );
    assert!(
        selected == 0 || !cfg!(feature = "d1c-id1"),
        "pure Model fixture cells cannot unite with D1C-ID1"
    );
};

#[cfg(feature = "model-event1-candidate-pure")]
pub mod digital_twin;
#[cfg(feature = "model-event1-candidate-pure")]
pub mod domain_event;
#[cfg(feature = "model-event1-candidate-pure")]
pub mod event;
#[cfg(feature = "model-graph1-path-pure")]
pub mod graph;
#[cfg(any(
    feature = "model-media1-range-pure",
    feature = "model-media-lineage1-fixture"
))]
pub mod media;
#[cfg(any(
    feature = "model-sp1-box-pure",
    feature = "model-sp-node1-split-proposal-pure"
))]
pub mod spatial;
#[cfg(feature = "model-temp1-overlap-pure")]
pub mod temporal_relationship;
#[cfg(any(
    feature = "model-tensor1-shape-pure",
    feature = "model-coo1-lookup-pure"
))]
pub mod tensor;

#[cfg(feature = "model-sp-node1-split-proposal-pure")]
pub mod spatial_topology;

#[cfg(feature = "model-qdata1-histogram-pure")]
pub mod interoperability;
#[cfg(feature = "model-sci1-observation-pure")]
pub mod scientific;

#[cfg(any(feature = "model-doc1-path-pure", feature = "model-doc1-set-proposal"))]
pub mod document;
#[cfg(feature = "model-vec1-l2-pure")]
pub mod embedding_space;
#[cfg(feature = "model-ts1-window-pure")]
pub mod timeseries;
#[cfg(feature = "model-vec1-l2-pure")]
pub mod vector;

// Verification adjunct admitted only with named existing semantic Model profiles.
#[cfg(all(
    feature = "model-fixture-verification",
    not(any(
        feature = "model-graph1-path-pure",
        feature = "model-media1-range-pure",
        feature = "model-media-lineage1-fixture",
        feature = "model-coo1-lookup-pure",
        feature = "model-sp1-box-pure",
        feature = "model-sci1-observation-pure",
        feature = "model-doc1-set-proposal"
    ))
))]
compile_error!("fixture verification requires one exact approved Model semantic selector");
#[cfg(all(test, feature = "model-fixture-verification"))]
mod fixture_verification {
    use core::sync::atomic::AtomicBool;
    use samueldb_core::capability::{negotiate, CapabilityRequest};
    use samueldb_registry::{
        Descriptor, LocalScope, Registry, ReviewedStaticRecord, SemanticEvidence,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    use samueldb_types::{DeclaredType, TypeContext, TypeDescriptor, TypeRole};
    pub fn budget(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::WorkUnits, n)
            .with(Dimension::InputBytes, n)
    }
    pub fn with_fixture(
        f: impl for<'a> FnOnce(&mut RequestGrant<'a>, &AtomicBool, TypeDescriptor),
    ) {
        let ledger = ResourceLedger::new(budget(10_000_000));
        let mut g = ledger.admit(Estimate::known(budget(1_000_000))).unwrap();
        let c = AtomicBool::new(false);
        {
            let mut registry =
                Registry::new(ledger.admit(Estimate::known(budget(100_000))).unwrap(), 2).unwrap();
            let mut auth = registry.bootstrap().unwrap();
            let descriptor = Descriptor::local_g1v([1; 32], [2; 32]);
            let scope = LocalScope::from_reviewed_label([3; 16]);
            let reviewed = ReviewedStaticRecord {
                descriptor,
                scope,
                semantic_evidence: SemanticEvidence {
                    read_semantics: true,
                    write_semantics: true,
                    key_order_semantics: true,
                },
            };
            let a = auth
                .prepare_static(&(), descriptor, scope, reviewed)
                .unwrap();
            let _b = auth.bind_approved_static(a, 0).unwrap();
            let effective = negotiate(
                CapabilityRequest::volatile(&[], &[]),
                scope,
                &auth.view().unwrap(),
                &mut g,
            )
            .unwrap()
            .effective();
            let d = TypeDescriptor::bind(
                TypeContext::from_effective(effective).unwrap(),
                DeclaredType::Integer,
                TypeRole::Key,
            )
            .unwrap();
            f(&mut g, &c, d);
        }
        g.release_checked().unwrap();
    }
}
