#[cfg(feature = "server-life0-reference")]
mod fixture {
    use crate::{Capability, SessionIdentity};
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct RequestIdentity {
        pub session: SessionIdentity,
        pub id: u64,
        pub owner_key: [u8; 16],
        pub capability: Capability,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum TerminalDecision {
        Committed,
        Aborted,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum ExchangePhase {
        Prepared,
        HandedOff,
        Unknown,
        Known(TerminalDecision),
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Exchange {
        pub identity: RequestIdentity,
        pub phase: ExchangePhase,
    }
}
#[cfg(feature = "server-life0-reference")]
pub use fixture::*;

#[cfg(feature = "server-local1-reference")]
impl<'a, P: samueldb_core::EnginePort<'a>> crate::LocalService<'_, 'a, '_, P> {
    pub fn read_local(
        &mut self,
        request: P::ReadRequest,
        begin: samueldb_core::RequestGrant<'a>,
        grant: samueldb_core::RequestGrant<'a>,
    ) -> samueldb_error::Result<P::ReadResult> {
        if self.phase() != crate::LocalServicePhase::ReadyLocal {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Unavailable,
                samueldb_error::OperationPhase::Admission,
            ));
        }
        crate::admission::check_local(&self.owner)?;
        let reader = self
            .owner
            .begin_read(samueldb_core::ReadMode::Snapshot, begin)?;
        let read = reader.read(request, grant);
        match reader.end() {
            Ok(()) => read,
            Err(error) => {
                self.phase = crate::LocalServicePhase::NeedsRecovery;
                self.withheld = read.ok();
                Err(error)
            }
        }
    }
}
