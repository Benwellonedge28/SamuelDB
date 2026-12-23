//! KV value checks delegated to the original Schema and Types owners.
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_schema::KvSpec;
use samueldb_types::Value;
pub fn validate_entry<'a>(
    spec: KvSpec,
    key: &Value<'a>,
    value: &Value<'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<()> {
    samueldb_schema::validate_kv(spec, key, value, grant)
}
