//! Bounded exact declaration/record structural validation. No allocation or
//! access authority; caller retains current scope and immutable descriptor.

use crate::KvSpec;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{FieldRole, Record, RecordLayout, Value};

/// Exact UTF-8 borrowed name: nonempty and no U+0000. No normalization,
/// folding, truncation or arbitrary semantic size limit.
pub fn validate_field_name(name: &str, grant: &mut RequestGrant<'_>) -> Result<()> {
    let extent = crate::units(name.len())?;
    grant.check_input_bytes(extent)?;
    grant.consume_work(extent)?;
    if name.is_empty() {
        return Err(crate::invalid());
    }
    if name.as_bytes().contains(&0) {
        return Err(crate::invalid());
    }
    Ok(())
}

/// Compare only exact previously validated names under original work grant.
/// Charge worst-case compared extent before any raw bytes are observed here.
pub(crate) fn names_equal(a: &str, b: &str, grant: &mut RequestGrant<'_>) -> Result<bool> {
    grant.consume_work(1)?;
    if a.len() != b.len() {
        return Ok(false);
    }
    grant.consume_work(crate::units(a.len())?)?;
    Ok(a.as_bytes() == b.as_bytes())
}

/// Resolve ordinal only within the exact owner-supplied frozen layout
/// projection; never derive index from numeric field identity.
pub fn field_ordinal<'a>(
    layout: &RecordLayout<'_, 'a, '_>,
    role: &FieldRole<'_, 'a>,
    grant: &mut RequestGrant<'_>,
) -> Result<usize> {
    if !layout.identity().same_layout(role.layout()) {
        return Err(crate::denied());
    }
    for (ordinal, spec) in layout.fields().iter().enumerate() {
        grant.consume_work(1)?;
        if spec.field_id() == role.field_id() {
            return Ok(ordinal);
        }
    }
    Err(crate::invalid())
}

/// Original Types validation; key and standalone value must match exact
/// declared domains. No conversion or nullable KV fallback.
pub fn validate_kv<'a>(
    spec: KvSpec,
    key: &Value<'a>,
    value: &Value<'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<()> {
    grant.consume_work(1)?;
    if !key.same_ledger(grant) || !value.same_ledger(grant) {
        return Err(crate::invalid());
    }
    samueldb_types::validate_key(spec.key(), key)?;
    samueldb_types::validate_value(spec.value(), value)
}

/// Reuse original Types record carrier and exact layout/key check. No
/// independent record type, comparison algorithm or uncharged copy.
pub fn validate_record<'p, 'a>(
    layout: &RecordLayout<'p, 'a, '_>,
    row: &Record<'p, 'a>,
    key: &Value<'_>,
    grant: &mut RequestGrant<'a>,
) -> Result<()> {
    row.validate_against(layout, key, grant)
}
