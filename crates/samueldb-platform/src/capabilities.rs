//! Inert host observations and the exact selected volatile capability set.
//! A supplied identity is not a provider registry decision or security grant.

use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    VolatileMemory,
    DurableStorage,
    MemoryMapping,
    Network,
    Cryptography,
    Acceleration,
}

/// Host-owner labels, not proof of identity. The admitted provider retains the
/// separate live host reference that these bytes cannot impersonate.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct HostIdentity {
    instance: [u8; 16],
    generation: u64,
    build: [u8; 32],
}

impl HostIdentity {
    pub fn new(instance: [u8; 16], generation: u64, build: [u8; 32]) -> Result<Self> {
        if instance == [0; 16] || build == [0; 32] {
            return Err(G1vError::refusal(
                ErrorCode::InvalidValue,
                OperationPhase::Validation,
            ));
        }
        Ok(Self {
            instance,
            generation,
            build,
        })
    }

    pub const fn instance(&self) -> &[u8; 16] {
        &self.instance
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub const fn build_fingerprint(&self) -> &[u8; 32] {
        &self.build
    }
}

/// Static observation for the actual selected native target. The supplied
/// fingerprint is an inert host-owner assertion, not computed build attestation.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct HostDescriptor {
    identity: HostIdentity,
}

impl HostDescriptor {
    pub const fn local_volatile(identity: HostIdentity) -> Self {
        Self { identity }
    }

    pub const fn identity(&self) -> HostIdentity {
        self.identity
    }

    pub const fn target_supported(&self) -> bool {
        cfg!(all(
            target_arch = "x86_64",
            target_os = "linux",
            target_env = "gnu",
            target_pointer_width = "64"
        ))
    }

    pub const fn target(&self) -> Option<&'static str> {
        if self.target_supported() {
            Some("x86_64-unknown-linux-gnu")
        } else {
            None
        }
    }
}

/// Capability evidence is produced by the explicit host qualification path,
/// not a publicly constructible bag of capability flags.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct HostCapabilities {
    descriptor: HostDescriptor,
}

impl HostCapabilities {
    pub(crate) const fn admitted(descriptor: HostDescriptor) -> Self {
        Self { descriptor }
    }

    pub const fn descriptor(&self) -> HostDescriptor {
        self.descriptor
    }

    pub const fn supports(&self, capability: Capability) -> bool {
        self.descriptor.target_supported() && matches!(capability, Capability::VolatileMemory)
    }

    pub const fn provider_revision(&self) -> u64 {
        // This is the selected local standard allocator adapter contract,
        // not the version of an OS allocator or a durable evidence dossier.
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_identity_or_fingerprint_is_not_host_evidence() {
        assert!(matches!(
            HostIdentity::new([0; 16], 1, [1; 32]),
            Err(e) if e.code() == ErrorCode::InvalidValue
        ));
        assert!(matches!(
            HostIdentity::new([1; 16], 1, [0; 32]),
            Err(e) if e.code() == ErrorCode::InvalidValue
        ));
    }
}

/// Narrow inert mode-3 requirement recognition. These on-disk labels are not
/// proofs of the host's physical mechanics or a qualified provider tuple.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode3Requirements {
    physical_mask: u64,
}
#[cfg(feature = "d1c-id1")]
impl Mode3Requirements {
    pub fn recognize(mode: u8, physical_mask: u64) -> Result<Self> {
        if mode != 3 || physical_mask != 7 {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Admission,
            ));
        }
        Ok(Self { physical_mask })
    }
    pub const fn physical_mask(self) -> u64 {
        self.physical_mask
    }
    /// A local successful read or sync call cannot qualify the host/device
    /// tuple. Dossier admission remains external to this mechanics cell.
    pub const fn durable_admitted(self) -> bool {
        false
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
#[test]
fn mode3_claim_does_not_admit_host() {
    let recognized = Mode3Requirements::recognize(3, 7).unwrap();
    assert_eq!(recognized.physical_mask(), 7);
    assert!(!recognized.durable_admitted());
    assert!(Mode3Requirements::recognize(2, 7).is_err());
    assert!(Mode3Requirements::recognize(3, 3).is_err());
}
