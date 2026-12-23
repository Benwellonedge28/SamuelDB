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
