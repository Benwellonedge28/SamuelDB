//! # Ownership
//! Immutable G1-V relation/KV structural specifications and exact layout checks.
//! # Does not own
//! Catalog IDs, names publication, record backing, transactions or authorization.
//! # Invariants
//! Exact declared domains; one non-null admitted primary per relation;
//! immutable field declaration order; no evolution or hidden defaults.
//! # Integration
//! Caller declaration -> checked structural specification -> owning Catalog.
//! # Resource safety
//! Variable input examined only under original Core-reexported Resource grant.
//! # Testing
//! Identity-domain, declaration, constraint and immutable first-profile tests.
//! # Serialization
//! These are native types; this crate does not assign storage/wire bytes.

#![forbid(unsafe_code)]

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod compatibility;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod constraint;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod field;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod schema;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod schema_id;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod schema_version;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod validation;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use compatibility::{require_compatible_layout, require_operation, SchemaOperation};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use constraint::{require_constraint, ConstraintKind};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use field::{FieldDeclaration, FieldId};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use schema::{KvSpec, RelationSpec, Schema};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use schema_id::SchemaId;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use schema_version::SchemaVersion;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use validation::{field_ordinal, validate_field_name, validate_kv, validate_record};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn invalid() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::InvalidValue,
        samueldb_error::OperationPhase::Validation,
    )
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn unsupported() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::Unsupported,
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
fn units(size: usize) -> samueldb_error::Result<u64> {
    u64::try_from(size).map_err(|_| {
        samueldb_error::G1vError::checked_bound_overflow(samueldb_error::OperationPhase::Admission)
    })
}

#[cfg(all(feature = "schema-draft1", feature = "d1c-id1"))]
compile_error!("select exactly one Schema cell");
#[cfg(feature = "schema-draft1")]
#[allow(dead_code)]
mod evolution;
#[cfg(feature = "schema-draft1")]
#[allow(dead_code)]
mod migration;
