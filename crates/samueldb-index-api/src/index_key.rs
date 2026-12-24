//! Exact nonnull Text; variable backing stays with Types, no encoding here.
use crate::{denied, invalid, step, units};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use samueldb_types::{CheckedText, Value};
pub fn text<'b, 'a>(
    v: &'b Value<'a>,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<&'b CheckedText<'a>> {
    if !v.same_ledger(g) {
        return Err(denied());
    }
    step(g, stop, 1)?;
    match v {
        Value::Text(t) => Ok(t),
        _ => Err(invalid()),
    }
}
pub fn compare_text(
    a: &[u8],
    b: &[u8],
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<core::cmp::Ordering> {
    step(g, stop, units(a.len().min(b.len()))?)?;
    Ok(a.cmp(b))
}
pub fn delimiter(b: u8) -> bool {
    matches!(b, 9..=13 | 32)
}
pub fn term<'b, 'a>(
    v: &'b Value<'a>,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<&'b [u8]> {
    let bytes = text(v, g, stop)?.as_bytes();
    step(g, stop, units(bytes.len())?)?;
    if bytes.is_empty() || bytes.iter().copied().any(delimiter) {
        return Err(invalid());
    }
    Ok(bytes)
}
