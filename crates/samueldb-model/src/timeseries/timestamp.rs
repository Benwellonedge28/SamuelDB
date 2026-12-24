use super::{check, Id};
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_key, DeclaredType, TypeDescriptor, TypeRole, Value};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Axis {
    pub scope: Id,
    pub identity: Id,
    pub version: u64,
    pub scalar: TypeDescriptor,
}
#[derive(Clone, Copy)]
pub struct Tick<'v, 'a> {
    axis: Axis,
    value: &'v Value<'a>,
}
impl<'v, 'a> Tick<'v, 'a> {
    pub fn axis(&self) -> Axis {
        self.axis
    }
    pub fn value(&self) -> &'v Value<'a> {
        self.value
    }
}
pub fn tick<'v, 'a>(
    expected: Axis,
    actual: Axis,
    value: &'v Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Tick<'v, 'a>> {
    check(g, c)?;
    if expected != actual
        || [actual.scope, actual.identity].contains(&[0; 16])
        || actual.scalar.declared() != DeclaredType::Integer
        || actual.scalar.role() != TypeRole::Key
    {
        return Err(crate::invalid());
    }
    if !value.same_ledger(g) {
        return Err(crate::denied());
    }
    validate_key(actual.scalar, value)?;
    Ok(Tick {
        axis: actual,
        value,
    })
}
