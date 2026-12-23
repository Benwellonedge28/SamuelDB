//! Explicit exact original byte coordinate range, checked before subtraction.
use super::{check, CheckedRevision, Id, Scope};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RangeInput {
    pub scope: Scope,
    pub asset: Id,
    pub revision: Id,
    pub coordinate: Id,
    pub start: i128,
    pub end: i128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckedRange {
    input: RangeInput,
    length: u128,
}
impl CheckedRange {
    pub fn source(self) -> RangeInput {
        self.input
    }
    pub fn length(self) -> u128 {
        self.length
    }
}
pub fn validate_range(
    revision: CheckedRevision,
    input: RangeInput,
    g: &mut RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<CheckedRange> {
    check(c, g)?;
    let r = revision.source();
    if input.scope != r.scope
        || input.asset != r.asset
        || input.revision != r.id
        || input.coordinate != r.coordinate
    {
        return Err(crate::invalid());
    }
    let a = u128::try_from(input.start).map_err(|_| crate::invalid())?;
    let b = u128::try_from(input.end).map_err(|_| crate::invalid())?;
    if a > b || b > revision.length() {
        return Err(crate::invalid());
    }
    check(c, g)?;
    Ok(CheckedRange {
        input,
        length: b - a,
    })
}

#[cfg(all(
    test,
    feature = "model-fixture-verification",
    feature = "model-media1-range-pure"
))]
#[path = "../../../../tests/integration/multimodal_assets.rs"]
mod verification;
