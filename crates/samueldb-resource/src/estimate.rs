//! Owner-supplied conservative shape quantities. Unknown or overflowing cost refuses.
//! Resource does not inspect numeric values, schemas or query plans.

use crate::{exhausted, Quantities};
use samueldb_error::Result;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Estimate(Quantities);

impl Estimate {
    pub const fn known(bound: Quantities) -> Self {
        Self(bound)
    }
    pub fn from_optional(bound: Option<Quantities>) -> Result<Self> {
        bound.map(Self).ok_or_else(exhausted)
    }
    pub const fn quantities(self) -> Quantities {
        self.0
    }
    pub fn combine(self, other: Self) -> Result<Self> {
        self.0.checked_add(other.0).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Dimension;
    #[test]
    fn unknown_or_overflowing_bound_refuses() {
        assert!(Estimate::from_optional(None).is_err());
        let a = Estimate::known(Quantities::ZERO.with(Dimension::WorkUnits, u64::MAX));
        let b = Estimate::known(Quantities::ZERO.with(Dimension::WorkUnits, 1));
        assert!(a.combine(b).is_err());
    }
}
