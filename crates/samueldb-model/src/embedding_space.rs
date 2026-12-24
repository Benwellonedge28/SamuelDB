//! Exact immutable synthetic embedding space descriptor, never a model provider.
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{DeclaredType, TypeDescriptor, TypeRole};
pub type Id = [u8; 16];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Space<'v> {
    pub scope: Id,
    pub identity: Id,
    pub version: u64,
    pub coordinate: TypeDescriptor,
    pub axes: &'v [Id],
}
pub fn compatible(
    a: &Space<'_>,
    b: &Space<'_>,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    super::vector::check(g, c)?;
    if a.scope != b.scope
        || a.identity != b.identity
        || a.version != b.version
        || a.coordinate != b.coordinate
        || a.axes.len() != b.axes.len()
        || [a.scope, a.identity].contains(&[0; 16])
        || a.coordinate.declared() != DeclaredType::Integer
        || a.coordinate.role() != TypeRole::Key
    {
        return Err(crate::invalid());
    }
    for (i, axis) in a.axes.iter().enumerate() {
        super::vector::check(g, c)?;
        if *axis == [0; 16] || *axis != b.axes[i] {
            return Err(crate::invalid());
        }
        for old in &a.axes[..i] {
            super::vector::check(g, c)?;
            if old == axis {
                return Err(crate::invalid());
            }
        }
    }
    Ok(())
}
