#[cfg(feature = "server-life0-reference")]
mod fixture {
    use crate::{Phase, ServerState};
    pub(crate) fn settle(
        state: &mut ServerState,
        generation: u64,
        deadline_or_unresolved: bool,
    ) -> bool {
        if state.generation() != generation
            || !matches!(state.phase(), Phase::Draining | Phase::NeedsRecovery)
        {
            return false;
        }
        if deadline_or_unresolved
            || state.endpoints != 0
            || state.connection.is_some()
            || state.session.is_some()
            || state.exchange.is_some()
        {
            state.phase = Phase::NeedsRecovery
        } else {
            state.phase = Phase::Stopped
        }
        true
    }
}
#[cfg(feature = "server-life0-reference")]
pub(crate) use fixture::*;

#[cfg(feature = "server-local1-reference")]
impl<'a, P: samueldb_core::EnginePort<'a>> crate::LocalService<'_, 'a, '_, P> {
    pub fn shutdown_local(
        &mut self,
        deadline: samueldb_core::CloseDeadline,
    ) -> samueldb_error::Result<samueldb_core::DrainObservation> {
        self.phase = crate::LocalServicePhase::Draining;
        let observation = self.owner.close(deadline);
        self.phase = match &observation {
            Ok(samueldb_core::DrainObservation::Closed) if self.withheld.is_none() => {
                crate::LocalServicePhase::Closed
            }
            _ => crate::LocalServicePhase::NeedsRecovery,
        };
        match observation {
            Ok(samueldb_core::DrainObservation::Closed) if self.withheld.is_some() => {
                Ok(samueldb_core::DrainObservation::DrainIncomplete)
            }
            value => value,
        }
    }
}
