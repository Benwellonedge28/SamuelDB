//! G1-V immutable catalog preparation. The coordinator owns publication,
//! root retention, writer admission, and all caller-visible results.
#![forbid(unsafe_code)]

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod catalog;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod dependency;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod metadata;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod namespace;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod object;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod object_id;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod transaction;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod validation;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod version;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use catalog::CatalogRoot;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use dependency::DescriptorDependency;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use metadata::DescriptorView;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use object::CreationSpec;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use object_id::ObjectId;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use transaction::{CatalogAllocator, CreateBasis, PreparedCreate};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn error(code: samueldb_error::ErrorCode) -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(code, samueldb_error::OperationPhase::Validation)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn overflow() -> samueldb_error::G1vError {
    samueldb_error::G1vError::checked_bound_overflow(samueldb_error::OperationPhase::Admission)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn units(n: usize) -> samueldb_error::Result<u64> {
    u64::try_from(n).map_err(|_| overflow())
}
#[cfg(feature = "d1c-id1")]
pub use object_id::{plan_id1_candidate, Id1Candidate};

#[cfg(feature = "d1c-id1")]
pub use transaction::{
    DurableCatalogAppend, DurableCatalogCandidate, DurableCatalogScope, DurableCommittedName,
    DurableCreateBasis, DurableDescriptorProjection, DurableHistoricalCandidate,
    DurablePreparedCreate, DurablePreparedField, DurablePreparedShape,
};

// Inert independently supplied mapping evidence only, not runtime import.
#[cfg(feature = "new-store-mapping-fixture")]
pub use validation::import_mapping::{
    validate_import_mapping, ImportCatalog, ImportFieldMatch, ImportMappedField,
    ImportMappedObject, ImportMappedShape, ImportMappingScope, ImportObject, ImportObjectMatch,
    ImportObjectShape, ValidatedImportMapping,
};

#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use transaction::{
    RecoveredPrivateCatalog, RecoveredPrivateDescriptor, RecoveredPrivateDescriptorInput,
    RecoveredPrivateFieldInput, RecoveredPrivateShapeInput,
};
