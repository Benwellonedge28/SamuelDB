use super::{check, tick, Axis, Id, Tick};
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_value, TypeDescriptor, Value};
pub struct SampleInput<'v, 'a> {
    pub scope: Id,
    pub series: Id,
    pub identity: Id,
    pub timestamp: Tick<'v, 'a>,
    pub recorded_evidence: Id,
    pub payload_type: TypeDescriptor,
    pub value: &'v Value<'a>,
}
pub struct Sample<'v, 'a> {
    input: SampleInput<'v, 'a>,
}
impl<'v, 'a> Sample<'v, 'a> {
    pub fn input(&self) -> &SampleInput<'v, 'a> {
        &self.input
    }
}
pub fn sample<'v, 'a>(
    axis: Axis,
    series: Id,
    payload_type: TypeDescriptor,
    input: SampleInput<'v, 'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Sample<'v, 'a>> {
    check(g, c)?;
    if input.scope != axis.scope
        || input.series != series
        || [series, input.identity, input.recorded_evidence].contains(&[0; 16])
        || payload_type != input.payload_type
    {
        return Err(crate::invalid());
    }
    tick(axis, input.timestamp.axis(), input.timestamp.value(), g, c)?;
    if !input.value.same_ledger(g) {
        return Err(crate::denied());
    }
    validate_value(payload_type, input.value)?;
    Ok(Sample { input })
}
