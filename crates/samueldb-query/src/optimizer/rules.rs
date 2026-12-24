//! Only direct total literal TRUE conjunction removal.
use super::step;
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Truth {
    True,
    False,
    Unknown,
    TypedError,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PredicateBasis {
    pub scope: [u8; 16],
    pub authorization: [u8; 32],
    pub fields_complete: bool,
    pub effects_known: bool,
    pub left_first: bool,
    pub bound_exact: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conjunct {
    DirectLiteralTrue,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rewrite {
    pub removed: bool,
    pub basis: PredicateBasis,
    pub before: Option<Truth>,
    pub after: Option<Truth>,
}
pub fn remove_true_conjunct(
    basis: PredicateBasis,
    conjunct: Conjunct,
    left: Truth,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Rewrite> {
    step(g, s)?;
    let removed = conjunct == Conjunct::DirectLiteralTrue
        && basis.fields_complete
        && basis.effects_known
        && basis.left_first
        && basis.bound_exact;
    step(g, s)?;
    Ok(Rewrite {
        removed,
        basis,
        before: removed.then_some(left),
        after: removed.then_some(left),
    })
}
