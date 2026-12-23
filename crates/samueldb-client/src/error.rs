//! Domain-local fixture dispositions remain separate from native resource errors.
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub(crate) fn step(g: &mut RequestGrant<'_>) -> Result<()> {
    g.consume_work(1)
}
pub(crate) fn eq<T: PartialEq>(a: &T, b: &T, g: &mut RequestGrant<'_>) -> Result<bool> {
    step(g)?;
    Ok(a == b)
}
