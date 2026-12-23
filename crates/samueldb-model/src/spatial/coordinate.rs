//! Exact declared versioned two-axis space and Integer coordinates.
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_key, DeclaredType, TypeDescriptor, TypeRole, Value};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space {
    pub id: [u8; 16],
    pub provenance: [u8; 16],
    pub version: u64,
    pub x_axis: [u8; 16],
    pub y_axis: [u8; 16],
    pub unit: [u8; 16],
    pub descriptor: TypeDescriptor,
}
pub struct Point<'v, 'a> {
    pub space: Space,
    pub x: &'v Value<'a>,
    pub y: &'v Value<'a>,
}
pub(super) fn check(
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
pub fn validate_space(
    space: Space,
    g: &mut RequestGrant<'_>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    check(cancel, g)?;
    if space.id == [0; 16]
        || space.provenance == [0; 16]
        || space.x_axis == [0; 16]
        || space.y_axis == [0; 16]
        || space.x_axis == space.y_axis
        || space.unit == [0; 16]
        || space.descriptor.declared() != DeclaredType::Integer
        || space.descriptor.role() != TypeRole::Key
    {
        return Err(crate::invalid());
    }
    Ok(())
}
impl<'a> Point<'_, 'a> {
    pub(super) fn validate(
        &self,
        space: Space,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<()> {
        check(cancel, g)?;
        if self.space != space {
            return Err(crate::invalid());
        }
        validate_space(space, g, cancel)?;
        for v in [self.x, self.y] {
            check(cancel, g)?;
            if !v.same_ledger(g) {
                return Err(crate::denied());
            }
            validate_key(space.descriptor, v)?;
        }
        Ok(())
    }
}
