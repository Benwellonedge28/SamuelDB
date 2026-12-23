//! Catalog-issued field role, no independent ColumnID allocation or ordinal alias.
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{FieldRole, RecordLayout};
pub fn column_ordinal<'a>(
    layout: &RecordLayout<'_, 'a, '_>,
    field: &FieldRole<'_, 'a>,
    grant: &mut RequestGrant<'_>,
) -> Result<usize> {
    samueldb_schema::field_ordinal(layout, field, grant)
}
