//! Immutable local volatile provider request envelope. No implicit default,
//! dynamic media/provider change, or policy authority.
#[cfg(feature = "g1-v")]
use crate::{
    error::{exhausted, Result},
    StorageCapability, VolatileCapabilities,
};
#[cfg(feature = "g1-v")]
use samueldb_resource::Quantities;
#[cfg(feature = "g1-v")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VolatileConfig {
    epoch: u64,
    ceiling: Quantities,
    capabilities: VolatileCapabilities,
}
#[cfg(feature = "g1-v")]
impl VolatileConfig {
    pub fn resolve(
        scope_admitted: bool,
        epoch: u64,
        ceiling: Quantities,
        host_bound: Quantities,
        required: &[StorageCapability],
        optional: &[StorageCapability],
    ) -> Result<Self> {
        let capabilities = VolatileCapabilities::intersect(scope_admitted, required, optional)?;
        if !ceiling.fits(host_bound) {
            return Err(exhausted());
        }
        Ok(Self {
            epoch,
            ceiling,
            capabilities,
        })
    }
    pub const fn epoch(self) -> u64 {
        self.epoch
    }
    pub const fn ceiling(self) -> Quantities {
        self.ceiling
    }
    pub const fn capabilities(self) -> VolatileCapabilities {
        self.capabilities
    }
}

/// Explicit D1C mode selection from independently expected and observed
/// bootstrap mode. Never rewrites media tags or supplies live authorization.
#[cfg(feature = "d1c-id1")]
pub struct DurableConfig {
    expected: crate::MediaTuple,
}
#[cfg(feature = "d1c-id1")]
impl DurableConfig {
    pub fn mode3(expected: crate::MediaTuple, observed_mode: u8) -> crate::Result<Self> {
        if observed_mode != 3 {
            return Err(crate::error::unsupported());
        }
        if !expected.valid() {
            return Err(crate::error::denied());
        }
        Ok(Self { expected })
    }
    pub fn expected(&self) -> crate::MediaTuple {
        self.expected
    }
}
