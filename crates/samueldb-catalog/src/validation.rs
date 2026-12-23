//! Preflight immutable schema/name checks before logical identity allocation.
use crate::{namespace, CreationSpec};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_schema::{KvSpec, RelationSpec};
use samueldb_types::TypeContext;
// The qualified static descriptor is carried inline in the exact KV context.
// Indirection would introduce an uncharged allocation in effect-free preflight.
// Both variants have bounded native stack layout; keep the owner value intact.
#[allow(clippy::large_enum_variant)]
pub(crate) enum Validated<'s> {
    Relation(RelationSpec<'s>),
    Kv(KvSpec),
}
pub(crate) fn preflight<'s>(
    creation: &CreationSpec<'s>,
    context: TypeContext,
    grant: &mut RequestGrant<'_>,
) -> Result<Validated<'s>> {
    // Aggregate declaration input must fit before object/field name
    // content or duplicate/role validation, not merely each name in isolation.
    if let CreationSpec::Relation { name, fields } = creation {
        RelationSpec::check_input_extent(fields, name.len(), grant)?;
    }
    namespace::validate(creation.name(), grant)?;
    match creation {
        CreationSpec::Relation { fields, .. } => {
            Ok(Validated::Relation(RelationSpec::validate(fields, grant)?))
        }
        CreationSpec::Kv { key, value, .. } => {
            Ok(Validated::Kv(KvSpec::new(context, *key, *value)?))
        }
    }
}
