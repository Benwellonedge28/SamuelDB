//! Explicit local host assembly. This owns neither application authority nor
//! registry admission. It makes no ambient provider, filesystem or network probe.

use crate::{
    Capability, HostCapabilities, HostDescriptor, ProviderEvidence, VolatileMemoryProvider,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

/// Non-copyable local assembly owner. A live provider borrows this exact
/// object, preventing a second host with equal descriptor bytes substituting.
pub struct VolatileHost {
    capabilities: HostCapabilities,
}

impl VolatileHost {
    /// Compare host-owner expected/observed labels and selected target before
    /// producing the platform's local memory role. These are not authorization
    /// facts for a database, a security grant or build qualification evidence.
    /// All actual memory operations still require an owned Resource grant.
    pub fn qualify(
        expected: HostDescriptor,
        observed: HostDescriptor,
        required: &[Capability],
    ) -> Result<Self> {
        if expected != observed {
            return Err(G1vError::refusal(
                ErrorCode::Unavailable,
                OperationPhase::Admission,
            ));
        }
        if !observed.target_supported() {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Admission,
            ));
        }
        // Only one distinct supported capability exists. Membership is enough;
        // duplicates do not expand authority or produce an additional handle.
        let capabilities = HostCapabilities::admitted(observed);
        if required.iter().any(|&c| !capabilities.supports(c)) {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Admission,
            ));
        }
        Ok(Self { capabilities })
    }

    pub const fn capabilities(&self) -> HostCapabilities {
        self.capabilities
    }

    /// Inert observation of the same live host, not general provider admission.
    pub fn memory_evidence(&self) -> ProviderEvidence<'_> {
        ProviderEvidence::from_host(self)
    }

    /// Explicit exact-role acquisition; no dynamic discovery or fallback.
    pub fn memory_provider(&self) -> VolatileMemoryProvider<'_> {
        VolatileMemoryProvider::from_host(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HostIdentity;

    pub(crate) fn descriptor(instance: u8, generation: u64) -> HostDescriptor {
        HostDescriptor::local_volatile(
            HostIdentity::new([instance; 16], generation, [7; 32]).unwrap(),
        )
    }

    #[test]
    fn requested_durable_or_network_never_downgrades() {
        let d = descriptor(1, 1);
        for unsupported in [
            Capability::DurableStorage,
            Capability::MemoryMapping,
            Capability::Network,
            Capability::Cryptography,
            Capability::Acceleration,
        ] {
            assert!(matches!(
                VolatileHost::qualify(d, d, &[Capability::VolatileMemory, unsupported]),
                Err(e) if e.code() == ErrorCode::Unsupported
            ));
        }
    }

    #[test]
    fn stale_identity_refuses_before_role_handoff() {
        let old = descriptor(1, 1);
        let changed = descriptor(1, 2);
        assert!(matches!(
            VolatileHost::qualify(old, changed, &[Capability::VolatileMemory]),
            Err(e) if e.code() == ErrorCode::Unavailable
        ));
    }

    #[test]
    fn exact_native_static_evidence_is_volatile_only() {
        let d = descriptor(1, 1);
        if d.target_supported() {
            let host = VolatileHost::qualify(d, d, &[Capability::VolatileMemory]).unwrap();
            assert!(host.capabilities().supports(Capability::VolatileMemory));
            assert!(!host.capabilities().supports(Capability::DurableStorage));
            assert_eq!(host.capabilities().provider_revision(), 1);
        } else {
            assert!(matches!(
                VolatileHost::qualify(d, d, &[Capability::VolatileMemory]),
                Err(e) if e.code() == ErrorCode::Unsupported
            ));
        }
    }
}
