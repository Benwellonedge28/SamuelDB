//! Original complete Types record checked by Schema against frozen layout/key.
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{Record, RecordLayout, Value};
pub fn validate_row<'p, 'a>(
    layout: &RecordLayout<'p, 'a, '_>,
    row: &Record<'p, 'a>,
    key: &Value<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    samueldb_schema::validate_record(layout, row, key, g)
}
