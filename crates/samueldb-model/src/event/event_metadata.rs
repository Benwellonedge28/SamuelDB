//! Distinct supplied effective and observed axes/ticks, no recorded frontier.
use super::{check, tick, valid, Id};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{TypeDescriptor, Value};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Axis {
    pub identity: Id,
    pub version: u64,
    pub descriptor: TypeDescriptor,
}
pub struct MetadataInput<'v, 'a> {
    pub source: Id,
    pub effective_axis: Axis,
    pub observed_axis: Axis,
    pub effective: &'v Value<'a>,
    pub observed: &'v Value<'a>,
    pub asserted_recorded: Option<u64>,
}
pub struct Metadata<'v, 'a> {
    source: Id,
    effective_axis: Axis,
    observed_axis: Axis,
    effective: &'v Value<'a>,
    observed: &'v Value<'a>,
}
impl<'v, 'a> Metadata<'v, 'a> {
    pub fn source(&self) -> Id {
        self.source
    }
    pub fn effective(&self) -> (Axis, &'v Value<'a>) {
        (self.effective_axis, self.effective)
    }
    pub fn observed(&self) -> (Axis, &'v Value<'a>) {
        (self.observed_axis, self.observed)
    }
}
pub fn metadata<'v, 'a>(
    input: MetadataInput<'v, 'a>,
    expected_source: Id,
    effective: Axis,
    observed: Axis,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Metadata<'v, 'a>> {
    check(c, g)?;
    if !valid(input.source)
        || input.source != expected_source
        || !valid(effective.identity)
        || !valid(observed.identity)
        || input.effective_axis != effective
        || input.observed_axis != observed
        || input.asserted_recorded.is_some()
    {
        return Err(crate::invalid());
    }
    tick(effective.descriptor, input.effective, g, c)?;
    tick(observed.descriptor, input.observed, g, c)?;
    check(c, g)?;
    Ok(Metadata {
        source: input.source,
        effective_axis: effective,
        observed_axis: observed,
        effective: input.effective,
        observed: input.observed,
    })
}
