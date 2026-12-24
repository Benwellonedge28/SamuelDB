//! A live host-bound, immutable role observation. Provider registry qualification
//! and actual operation/instance admission are separate owner responsibilities.

use crate::{HostCapabilities, HostDescriptor, VolatileHost};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProviderRole {
    VolatileMemory,
}

/// The private live reference cannot be synthesized from equal descriptor
/// values; it has no constructor outside the host assembly path.
pub struct ProviderEvidence<'host> {
    host: &'host VolatileHost,
}

impl<'host> ProviderEvidence<'host> {
    pub(crate) const fn from_host(host: &'host VolatileHost) -> Self {
        Self { host }
    }

    pub const fn role(&self) -> ProviderRole {
        ProviderRole::VolatileMemory
    }

    pub fn capabilities(&self) -> HostCapabilities {
        self.host.capabilities()
    }

    pub fn descriptor(&self) -> HostDescriptor {
        self.capabilities().descriptor()
    }

    pub fn belongs_to(&self, host: &VolatileHost) -> bool {
        core::ptr::eq(self.host, host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capability, HostIdentity};

    #[test]
    fn equivalent_scalar_descriptor_is_not_same_live_binding() {
        let d = HostDescriptor::local_volatile(HostIdentity::new([1; 16], 3, [2; 32]).unwrap());
        if !d.target_supported() {
            return;
        }
        let a = VolatileHost::qualify(d, d, &[Capability::VolatileMemory]).unwrap();
        let b = VolatileHost::qualify(d, d, &[Capability::VolatileMemory]).unwrap();
        let e = a.memory_evidence();
        assert_eq!(e.role(), ProviderRole::VolatileMemory);
        assert!(e.descriptor() == b.capabilities().descriptor());
        assert!(e.belongs_to(&a));
        assert!(!e.belongs_to(&b));
    }
}
