//! Inert V1 lexical binder into exact existing Model space.
use core::sync::atomic::AtomicBool;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_language_api::{Source, SourceBound, VectorSearch};
use samueldb_model::vector::{compatible, Space, Vector};
use samueldb_resource::RequestGrant;
pub struct Descriptor<'v> {
    pub relation: &'v str,
    pub field: &'v str,
    pub space: Space<'v>,
    pub allowed: bool,
    pub distance_allowed: bool,
}
pub struct Plan<'v, 'a> {
    pub space: Space<'v>,
    pub target: &'v Vector<'v, 'a>,
    pub k: usize,
    pub with_distance: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn bind<'v, 'a>(
    source: Source<'_>,
    shape: VectorSearch<'_>,
    descriptor: Descriptor<'v>,
    target_name: &str,
    target: &'v Vector<'v, 'a>,
    top_name: &str,
    k: usize,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Plan<'v, 'a>> {
    let invalid = || G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation);
    if !descriptor.allowed
        || !shape.source_matches(source)
        || shape.relation.quoted
        || shape.field.quoted
        || shape.relation.span.raw() != descriptor.relation
        || shape.field.span.raw() != descriptor.field
        || target_name == top_name
        || target_name.is_empty()
        || top_name.is_empty()
        || shape.target.raw() != target_name
        || shape.top.raw() != top_name
        || shape.with_distance && !descriptor.distance_allowed
    {
        return Err(invalid());
    }
    g.consume_work(u64::try_from(source.text().len()).map_err(|_| invalid())?)?;
    compatible(&descriptor.space, &target.space(), g, s)?;
    Ok(Plan {
        space: descriptor.space,
        target,
        k,
        with_distance: shape.with_distance,
    })
}
