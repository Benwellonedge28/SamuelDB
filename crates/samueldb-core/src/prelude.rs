//! Explicit ergonomic aliases; importing these never creates a provider or grant.
pub use crate::capability::{
    negotiate, Capability, CapabilityRequest, EffectiveCapabilities, NegotiatedCapabilities,
};
pub use crate::database_descriptor::{DatabaseDescriptor, DescriptorLifecycle};
pub use crate::version::{
    negotiate_version, ApiEdition, FormatDirection, FormatRequirement, FormatVersion,
    OptionalFormat, SoftwareRelease, VersionReport, VersionRequest,
};
pub use crate::{
    open_volatile, CancellationObservation, DatabaseBuilder, DatabaseHandle, ReadMode, ReadTxn,
    WriteTxn, WriterCancel,
};
pub use crate::{ChargedBuffer, RequestGrant, RetainedTicket};
pub use crate::{CloseDeadline, DrainObservation, LifecycleState};

#[cfg(all(test, feature = "g1-v"))]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    #[test]
    fn resource_facade_is_the_original_owner_type() {
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 2)
            .with(Dimension::RetainedBytes, 2);
        let ledger = ResourceLedger::new(bound);
        let original = ledger.admit(Estimate::known(bound)).unwrap();
        let mut via_prelude: RequestGrant<'_> = original;
        let mut buffer: ChargedBuffer<'_, Vec<u8>> = via_prelude.try_retained_vector(2).unwrap();
        buffer.try_push(1).unwrap();
        buffer.try_push(2).unwrap();
        let original_type: samueldb_resource::ChargedBuffer<'_, Vec<u8>> = buffer;
        drop(via_prelude);
        assert_eq!(ledger.snapshot().unwrap().held(), bound);
        drop(original_type);
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(feature = "d1c-id1")]
pub use crate::{
    context::{DurableAttempt, DurablePhase, DurableScope, OriginalOperation},
    database::{
        open_durable, DurableDatabase, DurableDisposition, DurableEnginePort, DurableResolveResult,
    },
    database_builder::{DurableOpenContext, DurableOpenRequest},
    database_id::{DurableIdentity, StoreId},
    version::DurableVersion,
};
