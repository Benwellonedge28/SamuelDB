//! Exact inert supplied parameter and reducer binding, no clock/calendar lookup.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_language_api::{Aggregate, Reducer, Source, SourceBound, TimeSeries};
use samueldb_model::timeseries::{tick, Axis, Window};
use samueldb_resource::RequestGrant;
use samueldb_types::Value;
pub struct Parameter<'v, 'a> {
    pub name: &'v str,
    pub value: &'v Value<'a>,
}
pub struct Plan<'v, 'a> {
    pub window: Window<'v, 'a>,
    pub include_empty: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn bind<'v, 'a>(
    source: Source<'_>,
    shape: TimeSeries<'_>,
    reducers: &[Aggregate<'_>],
    relation: &str,
    axis_name: &str,
    field: &str,
    axis: Axis,
    params: [Parameter<'v, 'a>; 4],
    authorized: bool,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Plan<'v, 'a>> {
    let bad = || G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation);
    if !authorized
        || !shape.source_matches(source)
        || shape.relation.quoted
        || shape.axis.quoted
        || shape.relation.span.raw() != relation
        || shape.axis.span.raw() != axis_name
        || reducers.is_empty()
    {
        return Err(bad());
    }
    let spans = [shape.start, shape.end, shape.width, shape.origin];
    for (i, p) in params.iter().enumerate() {
        g.consume_work(1)?;
        if p.name.is_empty()
            || p.name != spans[i].raw()
            || params[..i].iter().any(|x| x.name == p.name)
        {
            return Err(bad());
        }
    }
    for (i, r) in reducers.iter().enumerate() {
        g.consume_work(1)?;
        if !r.source_matches(source)
            || r.field.is_some_and(|n| n.quoted || n.span.raw() != field)
            || reducers[..i].iter().any(|x| x.kind == r.kind)
            || (r.kind == Reducer::CountRows) != r.field.is_none()
        {
            return Err(bad());
        }
    }
    g.consume_work(u64::try_from(source.text().len()).map_err(|_| bad())?)?;
    if c.load(Ordering::Acquire) {
        return Err(bad());
    }
    Ok(Plan {
        window: Window {
            axis,
            lower: tick(axis, axis, params[0].value, g, c)?,
            upper: tick(axis, axis, params[1].value, g, c)?,
            width: tick(axis, axis, params[2].value, g, c)?,
            origin: tick(axis, axis, params[3].value, g, c)?,
        },
        include_empty: shape.include_empty,
    })
}
