//! Independent public Core observations. No raw token fabrication, adapter
//! selection, host runtime, current-cut lookup from opening metadata or
//! qualification of missing file/network/barrier sentinels.
use crate::{CheckFailure, CheckResult, ObservationMismatch as M};
use samueldb_core::{
    capability::{Capability, EffectiveCapabilities},
    database_id::InstanceIdentity,
    CloseDeadline, DatabaseHandle, DrainObservation, EnginePort, LifecycleState, SnapshotStamp,
};

pub struct DatabaseObservation<'h, 'a> {
    identity: InstanceIdentity<'h, 'a>,
    opening: SnapshotStamp,
    lifecycle: LifecycleState,
    capabilities: EffectiveCapabilities,
}
impl<'h, 'a> DatabaseObservation<'h, 'a> {
    pub fn capture<P: EnginePort<'a>>(db: &DatabaseHandle<'h, 'a, '_, P>) -> Self {
        Self {
            identity: db.identity(),
            opening: db.opening_stamp(),
            lifecycle: db.lifecycle(),
            capabilities: db.effective_capabilities(),
        }
    }
    pub fn same_instance(&self, other: &DatabaseObservation<'_, 'a>) -> bool {
        self.identity.same_instance(&other.identity)
    }
    pub fn require_distinct_instance(
        &self,
        other: &DatabaseObservation<'_, 'a>,
    ) -> CheckResult<()> {
        if self.same_instance(other) {
            Err(CheckFailure::Mismatch(M::Identity))
        } else {
            Ok(())
        }
    }
    pub fn require_lifecycle(&self, expected: LifecycleState) -> CheckResult<()> {
        if self.lifecycle != expected {
            return Err(CheckFailure::Mismatch(M::Lifecycle));
        }
        Ok(())
    }
    /// This is historical opening evidence only, never the latest read stamp.
    pub fn require_opened_genesis(&self) -> CheckResult<()> {
        if self.opening.database_id() != self.identity.database_id()
            || self.opening.frontier() != 0
            || self.opening.catalog_epoch() != 0
        {
            return Err(CheckFailure::Mismatch(M::Genesis));
        }
        Ok(())
    }
    pub fn require_volatile_capabilities(&self) -> CheckResult<()> {
        for capability in [
            Capability::Volatile,
            Capability::TypedRead,
            Capability::TypedWrite,
            Capability::ExactKeys,
        ] {
            if !self.capabilities.supports(capability) {
                return Err(CheckFailure::Mismatch(M::Capability));
            }
        }
        for capability in [
            Capability::Durability,
            Capability::Network,
            Capability::Protected,
            Capability::Sql,
            Capability::Sdl,
            Capability::ExportedRetryIdentity,
            Capability::Composite,
            Capability::TypedQuery,
            Capability::OrderedQuery,
        ] {
            if self.capabilities.supports(capability) {
                return Err(CheckFailure::Mismatch(M::Capability));
            }
        }
        Ok(())
    }
}

/// Drive the actual close invocation. Preserve the owner result and the
/// independently sampled lifecycle, including genuine DrainIncomplete.
pub struct CloseObservation {
    result: samueldb_error::Result<DrainObservation>,
    lifecycle: LifecycleState,
}
impl CloseObservation {
    pub const fn result(&self) -> samueldb_error::Result<DrainObservation> {
        self.result
    }
    pub const fn lifecycle(&self) -> LifecycleState {
        self.lifecycle
    }
    pub fn require_closed(&self) -> CheckResult<()> {
        match self.result {
            Ok(DrainObservation::Closed) if self.lifecycle == LifecycleState::Closed => Ok(()),
            Err(e) => Err(CheckFailure::Owner(e)),
            _ => Err(CheckFailure::Mismatch(M::Lifecycle)),
        }
    }
    pub fn require_incomplete(&self) -> CheckResult<()> {
        match self.result {
            Ok(DrainObservation::DrainIncomplete) if self.lifecycle == LifecycleState::Draining => {
                Ok(())
            }
            Err(e) => Err(CheckFailure::Owner(e)),
            _ => Err(CheckFailure::Mismatch(M::Lifecycle)),
        }
    }
}
pub fn observe_close<'a, P: EnginePort<'a>>(
    db: &DatabaseHandle<'_, 'a, '_, P>,
    deadline: CloseDeadline,
) -> CloseObservation {
    let result = db.close(deadline);
    CloseObservation {
        result,
        lifecycle: db.lifecycle(),
    }
}
