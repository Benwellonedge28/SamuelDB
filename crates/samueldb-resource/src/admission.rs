//! Local safe-checkpoint precedence. Input observations are supplied by the
//! authoritative owner, not authorization tokens. No ambient clock or I/O.

use crate::{unavailable, Deadlines};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

/// Explicit synthetic local source; the host supplies the original borrowed
/// cell, not a sampled timestamp. u64::MAX is unavailable (preserving the
/// existing G1-V synthetic clock's meaning). No platform clock qualification.
pub struct SyntheticClock(std::sync::atomic::AtomicU64);
impl SyntheticClock {
    pub const fn new(tick: u64) -> Self {
        Self(std::sync::atomic::AtomicU64::new(tick))
    }

    pub fn observe(&self, tick: Option<u64>) {
        self.0.store(
            tick.unwrap_or(u64::MAX),
            std::sync::atomic::Ordering::Release,
        )
    }

    /// One nonallocating read of the exact shared cell. ClockState still owns
    /// regression, unavailability and deadline precedence at the local gate.
    pub fn tick(&self) -> Option<u64> {
        let tick = self.0.load(std::sync::atomic::Ordering::Acquire);
        (tick != u64::MAX).then_some(tick)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdmissionCheckpoint {
    pub authorized: bool,
    pub supported_profile: bool,
    pub observed_tick: Option<u64>,
    pub cancelled: bool,
}

#[derive(Debug, Default)]
pub struct ClockState {
    last: Option<u64>,
    fenced: bool,
}

impl ClockState {
    pub const fn new() -> Self {
        Self {
            last: None,
            fenced: false,
        }
    }

    /// Only a local owner may supply its observed scope/clock facts.
    /// This is not a handle check or final publication clock adapter.
    pub fn check(&mut self, observation: AdmissionCheckpoint, deadlines: Deadlines) -> Result<()> {
        if !observation.authorized {
            return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
        }
        if !observation.supported_profile {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ));
        }
        if self.fenced {
            return Err(unavailable());
        }
        let tick = match observation.observed_tick {
            Some(tick) if self.last.is_none_or(|last| tick >= last) => tick,
            Some(_) => {
                self.fenced = true;
                return Err(G1vError::clock_regressed(OperationPhase::Admission));
            }
            None => {
                self.fenced = true;
                return Err(G1vError::clock_unavailable(OperationPhase::Admission));
            }
        };
        self.last = Some(tick);
        if observation.cancelled {
            return Err(G1vError::refusal(
                ErrorCode::Cancelled,
                OperationPhase::Admission,
            ));
        }
        if deadlines.lifetime().is_some_and(|end| tick >= end) {
            return Err(G1vError::refusal(
                ErrorCode::Expired,
                OperationPhase::Admission,
            ));
        }
        if tick >= deadlines.operation() {
            return Err(G1vError::refusal(
                ErrorCode::Deadline,
                OperationPhase::Admission,
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn obs(tick: Option<u64>, cancelled: bool) -> AdmissionCheckpoint {
        AdmissionCheckpoint {
            authorized: true,
            supported_profile: true,
            observed_tick: tick,
            cancelled,
        }
    }
    #[test]
    fn shared_synthetic_clock_reads_latest_observation() {
        let clock = SyntheticClock::new(5);
        let alias = &clock;
        let mut state = ClockState::new();
        let deadlines = Deadlines::from_relative(5, 3, None).unwrap();
        state.check(obs(alias.tick(), false), deadlines).unwrap();
        std::thread::scope(|scope| {
            scope.spawn(|| clock.observe(Some(8))).join().unwrap();
        });
        assert_eq!(
            state
                .check(obs(alias.tick(), false), deadlines)
                .unwrap_err()
                .code(),
            ErrorCode::Deadline
        );
        clock.observe(None);
        assert_eq!(alias.tick(), None);
        assert_eq!(
            state
                .check(obs(alias.tick(), false), deadlines)
                .unwrap_err()
                .code(),
            ErrorCode::Unavailable
        );
        clock.observe(Some(9));
        assert_eq!(
            state
                .check(obs(alias.tick(), false), deadlines)
                .unwrap_err()
                .code(),
            ErrorCode::Unavailable
        );
    }
    #[test]
    fn exact_deadline_and_regression() {
        let d = Deadlines::from_relative(100, 10, None).unwrap();
        let mut c = ClockState::new();
        assert!(c.check(obs(Some(109), false), d).is_ok());
        assert_eq!(
            c.check(obs(Some(110), false), d).unwrap_err().code(),
            ErrorCode::Deadline
        );
        assert_eq!(
            c.check(obs(Some(109), false), d).unwrap_err().code(),
            ErrorCode::Unavailable
        );
        assert_eq!(
            c.check(obs(Some(111), false), d).unwrap_err().code(),
            ErrorCode::Unavailable
        );
    }
    #[test]
    fn precedence_before_clock_and_payload() {
        let d = Deadlines::from_relative(100, 10, Some(109)).unwrap();
        let mut c = ClockState::new();
        let o = AdmissionCheckpoint {
            authorized: false,
            supported_profile: false,
            observed_tick: None,
            cancelled: true,
        };
        assert_eq!(c.check(o, d).unwrap_err().code(), ErrorCode::Denied);
        assert_eq!(
            c.check(
                AdmissionCheckpoint {
                    authorized: true,
                    ..o
                },
                d
            )
            .unwrap_err()
            .code(),
            ErrorCode::Unsupported
        );
        assert_eq!(
            c.check(obs(Some(110), true), d).unwrap_err().code(),
            ErrorCode::Cancelled
        );
        assert_eq!(
            c.check(obs(Some(110), false), d).unwrap_err().code(),
            ErrorCode::Expired
        );
    }
}
