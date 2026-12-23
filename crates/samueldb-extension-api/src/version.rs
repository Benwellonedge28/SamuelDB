//! Exact inert local tuple; not a wire version, registry or artifact identity.
use crate::LocalError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueDomain {
    Bool,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VersionTuple {
    pub domain: ValueDomain,
    pub graph: u64,
    pub cost: u64,
}
impl VersionTuple {
    /// Labels only for the selected in-memory fixture.
    pub const BOOL_GRAPH_COST_V1: Self = Self {
        domain: ValueDomain::Bool,
        graph: 1,
        cost: 1,
    };
    pub(crate) fn check(self) -> Result<(), LocalError> {
        if self == Self::BOOL_GRAPH_COST_V1 {
            Ok(())
        } else {
            Err(LocalError::UnsupportedVersion)
        }
    }
}
