//! Separate MODEL-TENSOR1 dense and MODEL-COO1 exact sparse fixture helpers.
//! No sparse expansion, provider access, storage or mutation.
mod dimension;
mod shape;
#[cfg(feature = "model-coo1-lookup-pure")]
mod sparsity;
#[path = "tensor.rs"]
mod values;
#[cfg(feature = "model-coo1-lookup-pure")]
pub use dimension::ExactAxis;
#[cfg(feature = "model-tensor1-shape-pure")]
pub use dimension::{DenseAxis, Slice};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_key, DeclaredType, TypeDescriptor, TypeRole, Value};
#[cfg(feature = "model-tensor1-shape-pure")]
pub use shape::dense_cardinality;
#[cfg(feature = "model-coo1-lookup-pure")]
pub use shape::ExactShape;
#[cfg(feature = "model-coo1-lookup-pure")]
pub use sparsity::{CooFixture, Entry};
#[cfg(feature = "model-coo1-lookup-pure")]
pub use values::lookup_sparse;
#[cfg(feature = "model-tensor1-shape-pure")]
pub use values::{slice_dense, validate_dense, DenseSlice};
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| crate::exhausted())
}
fn extent<T>(n: usize, g: &RequestGrant<'_>) -> Result<()> {
    g.check_input_bytes(
        units(n)?
            .checked_mul(units(core::mem::size_of::<T>())?)
            .ok_or_else(crate::exhausted)?,
    )
}
fn check(cancel: &core::sync::atomic::AtomicBool, g: &mut RequestGrant<'_>) -> Result<()> {
    if cancel.load(core::sync::atomic::Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
fn integer<'a>(
    desc: TypeDescriptor,
    value: &Value<'a>,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    check(cancel, g)?;
    if desc.declared() != DeclaredType::Integer || desc.role() != TypeRole::Key {
        return Err(crate::invalid());
    }
    if !value.same_ledger(g) {
        return Err(crate::denied());
    }
    validate_key(desc, value)
}
