//! Fixed passive log facts with no sink or raw text.
use crate::{Delivery, Refusal, Terminal};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Admission,
    Running,
    Terminal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogFact {
    pub outcome: Terminal,
    pub phase: Phase,
    pub delivery: Delivery,
}
pub(crate) fn validate(log: LogFact) -> Result<LogFact, Refusal> {
    if log.phase != Phase::Terminal && log.outcome != Terminal::Unknown {
        return Err(Refusal::InvalidObservation);
    }
    Ok(log)
}
