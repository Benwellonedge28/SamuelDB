//! Inert exact graph labels/alias/field binding, no parser or graph authority.
use crate::execution::graph_match::{Field, Pattern, Role};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_language_api::{GraphField, GraphRead, Name, Source, SourceBound};
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub struct NamedField<'v> {
    pub name: &'v str,
    pub field: Field,
}
pub struct Descriptor<'v> {
    pub graph: &'v str,
    pub from_label: &'v str,
    pub edge_label: &'v str,
    pub to_label: &'v str,
    pub pattern: Pattern,
    pub fields: &'v [NamedField<'v>],
}
pub struct Plan<'a> {
    pub pattern: Pattern,
    pub projection: ChargedBuffer<'a, Vec<Field>>,
    pub predicate: Option<Field>,
    pub cap: Option<usize>,
}
fn ident(n: Name<'_>, expected: &str) -> bool {
    !n.quoted && n.span.raw() == expected
}
#[allow(clippy::too_many_arguments)]
pub fn bind<'a>(
    source: Source<'_>,
    shape: GraphRead<'_>,
    descriptor: Descriptor<'_>,
    projection: &[GraphField<'_>],
    predicate: Option<GraphField<'_>>,
    limit: Option<(&str, usize)>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Plan<'a>> {
    let bad = || G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation);
    let roles = [shape.from.alias, shape.edge.alias, shape.to.alias];
    if !shape.source_matches(source)
        || !ident(shape.graph, descriptor.graph)
        || !ident(shape.from.label, descriptor.from_label)
        || !ident(shape.edge.label, descriptor.edge_label)
        || !ident(shape.to.label, descriptor.to_label)
        || roles.iter().any(|a| a.quoted || a.span.raw().is_empty())
        || roles[0].span.raw() == roles[1].span.raw()
        || roles[0].span.raw() == roles[2].span.raw()
        || roles[1].span.raw() == roles[2].span.raw()
        || projection.is_empty()
        || match (shape.limit, limit) {
            (None, None) => false,
            (Some(span), Some((raw, _))) => span.raw() != raw,
            _ => true,
        }
    {
        return Err(bad());
    }
    let bind_field = |x: GraphField<'_>, g: &mut RequestGrant<'a>| -> Result<Field> {
        if !x.source_matches(source) || x.role.quoted || x.property.quoted {
            return Err(bad());
        }
        let role = if ident(x.role, roles[0].span.raw()) {
            Role::From
        } else if ident(x.role, roles[1].span.raw()) {
            Role::Edge
        } else if ident(x.role, roles[2].span.raw()) {
            Role::To
        } else {
            return Err(bad());
        };
        let mut found = None;
        for f in descriptor.fields {
            g.consume_work(1)?;
            if f.field.role == role && ident(x.property, f.name) {
                if !f.field.permitted || found.is_some() {
                    return Err(bad());
                }
                found = Some(f.field)
            }
        }
        found.ok_or_else(bad)
    };
    let mut fields = g.try_retained_vector(u64::try_from(projection.len()).map_err(|_| bad())?)?;
    for &p in projection {
        fields.try_push(bind_field(p, g)?)?;
    }
    let predicate = predicate.map(|p| bind_field(p, g)).transpose()?;
    if c.load(core::sync::atomic::Ordering::Acquire) {
        return Err(bad());
    }
    Ok(Plan {
        pattern: descriptor.pattern,
        projection: fields,
        predicate,
        cap: limit.map(|(_, k)| k),
    })
}
