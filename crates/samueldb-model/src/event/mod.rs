//! MODEL-EVENT1-candidate-pure: inert typed event construction only.
mod event_metadata;
#[path = "event.rs"]
mod proposal;
pub use event_metadata::{metadata, Axis, Metadata, MetadataInput};
pub use proposal::{candidate, EventCandidate, EventDescriptor, EventInput};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_key, DeclaredType, TypeDescriptor, TypeRole, Value};
pub type Id = [u8; 16];
pub(crate) fn valid(id: Id) -> bool {
    id != [0; 16]
}
pub(crate) fn check(
    cancel: &core::sync::atomic::AtomicBool,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    if cancel.load(core::sync::atomic::Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
pub(crate) fn tick<'a>(
    d: TypeDescriptor,
    v: &Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    check(c, g)?;
    if d.declared() != DeclaredType::Integer || d.role() != TypeRole::Key {
        return Err(crate::invalid());
    }
    if !v.same_ledger(g) {
        return Err(crate::denied());
    }
    validate_key(d, v)
}
