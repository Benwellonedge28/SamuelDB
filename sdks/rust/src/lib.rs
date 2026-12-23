//! Local-only typed native SDK. All authority and custody remain with Core.
#![forbid(unsafe_code)]

#[cfg(feature = "rsdk-local1")]
mod local {
    use samueldb_core::{
        CloseDeadline, DatabaseHandle, DrainObservation, EnginePort, ReadMode, ReadTxn,
        RequestGrant, WriteTxn,
    };
    use samueldb_error::Result;

    /// Owns exactly one already admitted Core handle, without opening a provider.
    pub struct LocalDb<'h, 'a, 'c, P: EnginePort<'a>> {
        owner: DatabaseHandle<'h, 'a, 'c, P>,
    }
    /// A borrowed Core snapshot. Its lifetime cannot outlive the owning SDK database.
    ///
    /// ```compile_fail
    /// use samueldb_core::EnginePort;
    /// use samueldb_sdk_rust::LocalRead;
    /// fn detach<'d,'h,'a,'c,P: EnginePort<'a>>(read: LocalRead<'d,'h,'a,'c,P>)
    ///     -> LocalRead<'static,'h,'a,'c,P> { read }
    /// ```
    pub struct LocalRead<'d, 'h, 'a, 'c, P: EnginePort<'a>> {
        owner: ReadTxn<'d, 'h, 'a, 'c, P>,
    }
    pub struct LocalWrite<'d, 'h, 'a, 'c, P: EnginePort<'a>> {
        owner: WriteTxn<'d, 'h, 'a, 'c, P>,
    }
    impl<'h, 'a, 'c, P: EnginePort<'a>> LocalDb<'h, 'a, 'c, P> {
        pub fn wrap_local(owner: DatabaseHandle<'h, 'a, 'c, P>) -> Result<Self> {
            if owner.lifecycle() != samueldb_core::LifecycleState::Ready {
                return Err(samueldb_error::G1vError::refusal(
                    samueldb_error::ErrorCode::Unavailable,
                    samueldb_error::OperationPhase::Admission,
                ));
            }
            Ok(Self { owner })
        }
        pub fn begin_read(
            &self,
            mode: ReadMode,
            grant: RequestGrant<'a>,
        ) -> Result<LocalRead<'_, 'h, 'a, 'c, P>> {
            self.owner
                .begin_read(mode, grant)
                .map(|owner| LocalRead { owner })
        }
        pub fn begin_write(
            &self,
            grant: RequestGrant<'a>,
        ) -> Result<LocalWrite<'_, 'h, 'a, 'c, P>> {
            self.owner
                .begin_write(grant)
                .map(|owner| LocalWrite { owner })
        }
        pub fn close(&self, deadline: CloseDeadline) -> Result<DrainObservation> {
            self.owner.close(deadline)
        }
    }
    impl<'a, P: EnginePort<'a>> LocalRead<'_, '_, 'a, '_, P> {
        pub fn read(
            &self,
            request: P::ReadRequest,
            grant: RequestGrant<'a>,
        ) -> Result<P::ReadResult> {
            self.owner.read(request, grant)
        }
        pub fn end(self) -> Result<()> {
            self.owner.end()
        }
    }
    impl<'a, P: EnginePort<'a>> LocalWrite<'_, '_, 'a, '_, P> {
        pub fn write(
            &mut self,
            request: P::WriteRequest,
            grant: RequestGrant<'a>,
        ) -> Result<P::WriteResult> {
            self.owner.write(request, grant)
        }
        /// Preserve the original owner's decision. Core's bounded drop handles
        /// terminal disposal or fences unresolved cleanup; never retry the effect.
        pub fn commit(mut self, grant: RequestGrant<'a>) -> Result<P::VolatileCommit> {
            self.owner.commit(grant)
        }
        pub fn abort(self) -> Result<P::VolatileAbort> {
            self.owner.abort()
        }
    }
}

#[cfg(feature = "rsdk-local1")]
pub use local::{LocalDb, LocalRead, LocalWrite};
