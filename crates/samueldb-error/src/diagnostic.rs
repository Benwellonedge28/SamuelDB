//! Default local G1-V diagnostic: just class and phase, without correlation.

use crate::{ErrorCategory, OperationPhase};
use core::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    category: ErrorCategory,
    phase: OperationPhase,
}

impl Diagnostic {
    pub(crate) const fn new(category: ErrorCategory, phase: OperationPhase) -> Self {
        Self { category, phase }
    }
    pub const fn category(self) -> ErrorCategory {
        self.category
    }
    pub const fn phase(self) -> OperationPhase {
        self.phase
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{:?} / {:?}", self.category, self.phase)
    }
}
