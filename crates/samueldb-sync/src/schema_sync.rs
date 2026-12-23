//! Inert metadata-only shape/policy/effect compatibility.
use crate::step;
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldShape {
    pub object: [u8; 16],
    pub field: [u8; 16],
    pub typ: [u8; 32],
    pub key: [u8; 32],
    pub default: [u8; 32],
    pub constraint: [u8; 32],
    pub comparator: [u8; 32],
    pub policy: [u8; 32],
    pub effect: [u8; 32],
    pub live: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compatibility {
    Compatible,
    ReviewRequired,
}
pub fn compare_schema(
    historical: FieldShape,
    current: FieldShape,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Compatibility> {
    step(g, s)?;
    let equal = historical.live && current.live && historical == current;
    step(g, s)?;
    Ok(if equal {
        Compatibility::Compatible
    } else {
        Compatibility::ReviewRequired
    })
}
