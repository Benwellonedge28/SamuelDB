//! Administrative metadata, never ordinary database readiness. Actual opened
//! coherent recovery and provider adoption remain Core/owner responsibilities.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadinessState {
    PreflightMatched,
    Unavailable,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReadinessReport {
    state: ReadinessState,
    ordinary_ready: bool,
}
impl ReadinessReport {
    pub(crate) fn preflight() -> Self {
        Self {
            state: ReadinessState::PreflightMatched,
            ordinary_ready: false,
        }
    }
    pub const fn unavailable() -> Self {
        Self {
            state: ReadinessState::Unavailable,
            ordinary_ready: false,
        }
    }
    pub const fn state(self) -> ReadinessState {
        self.state
    }
    pub const fn ordinary_ready(self) -> bool {
        self.ordinary_ready
    }
}
