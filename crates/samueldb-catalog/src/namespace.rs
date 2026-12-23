//! Exact typed UTF-8 names in the one admitted local main namespace.
use samueldb_core::RequestGrant;
use samueldb_error::{ErrorCode, Result};

pub(crate) fn validate(name: &str, grant: &mut RequestGrant<'_>) -> Result<()> {
    let extent = crate::units(name.len())?;
    grant.check_input_bytes(extent)?;
    grant.consume_work(extent)?;
    if name.is_empty() || name.as_bytes().contains(&0) {
        return Err(crate::error(ErrorCode::InvalidValue));
    }
    Ok(())
}
pub(crate) fn matches(a: &[u8], b: &[u8], grant: &mut RequestGrant<'_>) -> Result<bool> {
    grant.consume_work(crate::units(a.len().min(b.len()))?)?;
    Ok(a == b)
}
