//! Immutable supplied model/branch provenance; not a simulator or sensor authority.
use crate::{
    domain_event::{DomainEvent, Origin},
    event::{check, valid, Id},
};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_value, TypeDescriptor, Value};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TwinDescriptor {
    pub model: Id,
    pub version: u64,
    pub source: Id,
    pub branch: Id,
    pub value_type: TypeDescriptor,
}
pub struct TwinCandidate<'v, 'a> {
    descriptor: TwinDescriptor,
    origin: Origin,
    value: &'v Value<'a>,
}
impl<'v, 'a> TwinCandidate<'v, 'a> {
    pub fn descriptor(&self) -> TwinDescriptor {
        self.descriptor
    }
    pub fn origin(&self) -> Origin {
        self.origin
    }
    pub fn value(&self) -> &'v Value<'a> {
        self.value
    }
}
pub fn propose<'v, 'a>(
    expected: TwinDescriptor,
    supplied: TwinDescriptor,
    event: &DomainEvent<'v, 'a>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<TwinCandidate<'v, 'a>> {
    check(c, g)?;
    if supplied != expected
        || !valid(expected.model)
        || !valid(expected.branch)
        || !valid(expected.source)
        || event.origin().ids() != (expected.source, expected.branch)
        || event.event().descriptor().payload != expected.value_type
    {
        return Err(crate::invalid());
    }
    let value = event.event().payload();
    if !value.same_ledger(g) {
        return Err(crate::denied());
    }
    validate_value(expected.value_type, value)?;
    check(c, g)?;
    Ok(TwinCandidate {
        descriptor: expected,
        origin: event.origin(),
        value,
    })
}
