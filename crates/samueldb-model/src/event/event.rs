//! Exact typed inert event proposal; expected stream revision never advances here.
use super::{check, valid, Axis, Id, Metadata};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_value, TypeDescriptor, Value};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventDescriptor {
    pub stream: Id,
    pub aggregate: Id,
    pub event_type: Id,
    pub version: u64,
    pub source: Id,
    pub effective_axis: Axis,
    pub observed_axis: Axis,
    pub payload: TypeDescriptor,
}
pub struct EventInput<'v, 'a> {
    pub descriptor: EventDescriptor,
    pub event_id: Id,
    pub expected_revision: u64,
    pub payload: &'v Value<'a>,
    pub metadata: Metadata<'v, 'a>,
}
pub struct EventCandidate<'v, 'a> {
    input: EventInput<'v, 'a>,
}
impl<'v, 'a> EventCandidate<'v, 'a> {
    pub fn descriptor(&self) -> EventDescriptor {
        self.input.descriptor
    }
    pub fn event_id(&self) -> Id {
        self.input.event_id
    }
    pub fn expected_revision(&self) -> u64 {
        self.input.expected_revision
    }
    pub fn payload(&self) -> &'v Value<'a> {
        self.input.payload
    }
    pub fn metadata(&self) -> &Metadata<'v, 'a> {
        &self.input.metadata
    }
}
pub fn candidate<'v, 'a>(
    expected: EventDescriptor,
    input: EventInput<'v, 'a>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<EventCandidate<'v, 'a>> {
    check(c, g)?;
    if expected != input.descriptor
        || ![
            expected.stream,
            expected.aggregate,
            expected.event_type,
            expected.source,
            input.event_id,
        ]
        .into_iter()
        .all(valid)
        || input.metadata.source() != expected.source
        || input.metadata.effective().0 != expected.effective_axis
        || input.metadata.observed().0 != expected.observed_axis
    {
        return Err(crate::invalid());
    }
    if !input.payload.same_ledger(g) {
        return Err(crate::denied());
    }
    validate_value(expected.payload, input.payload)?;
    super::tick(
        expected.effective_axis.descriptor,
        input.metadata.effective().1,
        g,
        c,
    )?;
    super::tick(
        expected.observed_axis.descriptor,
        input.metadata.observed().1,
        g,
        c,
    )?;
    check(c, g)?;
    Ok(EventCandidate { input })
}
