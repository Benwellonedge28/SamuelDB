#[cfg(feature = "server-life0-reference")]
mod fixture {
    use crate::{Exchange, ExchangePhase, Phase, RequestIdentity, ServerState};
    pub(crate) fn admit(
        state: &mut ServerState,
        id: RequestIdentity,
        authorized: bool,
        resource_eligible: bool,
    ) -> bool {
        if state.phase() != Phase::Ready
            || !state.connected
            || state.exchange.is_some()
            || !authorized
            || !resource_eligible
            || state.next_request != Some(id.id)
        {
            return false;
        }
        let Some(s) = state.session else { return false };
        if s.identity != id.session || !s.rights.includes(id.capability) {
            return false;
        }
        state.next_request = id.id.checked_add(1);
        state.exchange = Some(Exchange {
            identity: id,
            phase: ExchangePhase::Prepared,
        });
        true
    }
}
#[cfg(feature = "server-life0-reference")]
pub(crate) use fixture::*;

#[cfg(feature = "server-local1-reference")]
pub(crate) fn check_local<'a, P: samueldb_core::EnginePort<'a>>(
    db: &samueldb_core::DatabaseHandle<'_, 'a, '_, P>,
) -> samueldb_error::Result<()> {
    if db.lifecycle() != samueldb_core::LifecycleState::Ready {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Unavailable,
            samueldb_error::OperationPhase::Admission,
        ));
    }
    let capabilities = db.effective_capabilities();
    if !capabilities.supports(samueldb_core::capability::Capability::TypedRead)
        || capabilities.descriptor().specialization().is_some()
    {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Unsupported,
            samueldb_error::OperationPhase::Admission,
        ));
    }
    Ok(())
}
