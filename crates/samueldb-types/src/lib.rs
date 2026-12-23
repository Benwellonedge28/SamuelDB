//! # Ownership
//! The selected G1-V canonical scalar, immutable record and exact type roles.
//! # Does not own
//! Registry authority, Catalog identities, schema mutation, codecs or effects.
//! # Invariants
//! Distinct scalar domains; complete checked record; immutable charged backing.
//! # Integration
//! Owner-projected descriptor + original Resource grant → typed candidate → Model.
//! # Resource safety
//! All retained variable backing uses the original Core-reexported custody.
//! # Testing
//! Profile-local metadata, typed validation, owned-copy and exact key fixtures.

#![forbid(unsafe_code)]

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod optional;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod record;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod scalar;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod type_descriptor;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod type_id;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod type_version;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod validation;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod value;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use optional::Presence;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use record::{
    FieldRole, FieldSpec, FieldValue, FieldValues, LayoutIdentity, Record, RecordLayout,
};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use scalar::{CheckedBytes, CheckedText};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use type_descriptor::{TypeContext, TypeDescriptor, TypeRole};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use type_id::DeclaredType;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use type_version::TypeVersion;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use validation::{compare_keys, validate_key, validate_value};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use value::Value;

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
        samueldb_error::OperationPhase::Admission,
    )
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn exhausted() -> samueldb_error::G1vError {
    samueldb_error::G1vError::budget_exceeded(samueldb_error::OperationPhase::Admission)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn units(n: usize) -> samueldb_error::Result<u64> {
    u64::try_from(n).map_err(|_| {
        samueldb_error::G1vError::checked_bound_overflow(samueldb_error::OperationPhase::Admission)
    })
}
#[cfg(feature = "d1c-id1")]
pub use type_descriptor::DurableTypeDescriptor;
#[cfg(feature = "d1c-id1")]
pub use validation::{
    compare_durable_keys, compare_retained_durable_key, compare_retained_durable_keys,
    equal_retained_durable_value, validate_durable_key, validate_durable_value,
};

#[cfg(all(feature = "types-collection-local1", feature = "types-ref-carrier1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-collection-local1", feature = "types-ext-opaque1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-collection-local1", feature = "types-time-resolve1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-collection-local1", feature = "d1c-id1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-ref-carrier1", feature = "types-ext-opaque1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-ref-carrier1", feature = "types-time-resolve1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-ref-carrier1", feature = "d1c-id1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-ext-opaque1", feature = "types-time-resolve1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-ext-opaque1", feature = "d1c-id1"))]
compile_error!("exclusive private Types cells");

#[cfg(all(feature = "types-time-resolve1", feature = "d1c-id1"))]
compile_error!("exclusive private Types cells");

#[cfg(any(feature = "types-collection-local1", feature = "doc1-typed"))]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod array;

#[cfg(any(feature = "types-collection-local1", feature = "doc1-typed"))]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod composite;

#[cfg(any(feature = "types-collection-local1", feature = "doc1-typed"))]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod map;

#[cfg(feature = "types-ref-carrier1")]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod reference;

#[cfg(feature = "types-ext-opaque1")]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod extension;

#[cfg(feature = "types-time-resolve1")]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod temporal_context;

#[cfg(all(
    feature = "doc1-typed",
    any(
        feature = "types-collection-local1",
        feature = "types-ref-carrier1",
        feature = "types-ext-opaque1",
        feature = "types-time-resolve1",
        feature = "d1c-id1"
    )
))]
compile_error!("exclusive private Types cells");
#[cfg(feature = "doc1-typed")]
pub use composite::doc::{
    DocDescInput, DocDescInputKind, DocDescView, DocDescriptor, DocKind, DocMemberInput,
    DocNodeInput, DocNodeState, DocObjectInput, DocState, DocValue, DocView, MemberDecl,
};

#[cfg(all(
    feature = "model-exact-arithmetic",
    any(
        feature = "doc1-typed",
        feature = "types-collection-local1",
        feature = "types-ref-carrier1",
        feature = "types-ext-opaque1",
        feature = "types-time-resolve1",
        feature = "d1c-id1"
    )
))]
compile_error!("select Model exact arithmetic independently");
#[cfg(feature = "model-exact-arithmetic")]
pub use validation::{
    add_integer_values, compare_rational_values, div_rem_integer_values, mul_integer_values,
    sub_integer_values,
};

#[cfg(feature = "history-comparison-fixture")]
pub use type_descriptor::HistoricalFixtureTypeDescriptor;
#[cfg(feature = "history-comparison-fixture")]
pub use validation::equal_historical_fixture_values;
