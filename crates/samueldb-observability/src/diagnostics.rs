//! Synthetic terminal, elapsed and delivery are independent facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terminal {
    Unknown,
    Committed,
    Aborted,
    Cancelled,
    Unresolved,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Unknown,
    Complete,
    Failed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiagnosticObservation {
    pub terminal: Terminal,
    pub latency: Option<u64>,
    pub delivery: Delivery,
}
pub(crate) fn validate(d: DiagnosticObservation) -> DiagnosticObservation {
    d
}
