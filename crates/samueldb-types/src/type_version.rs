//! Exact selected registry edition. No global type-version number or fallback.

use samueldb_core::capability::EffectiveCapabilities;
use samueldb_error::Result;
use samueldb_registry::StaticEdition;

/// A type only carries the reviewed native profile context; it is not authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TypeVersion(StaticEdition);
impl TypeVersion {
    pub(crate) fn from_effective(effective: EffectiveCapabilities) -> Result<Self> {
        if cfg!(feature = "g1-v") && effective.descriptor().edition() == StaticEdition::G1V {
            return Ok(Self(StaticEdition::G1V));
        }
        Err(crate::unsupported())
    }
    #[cfg(feature = "d1c-id1")]
    pub(crate) const fn durable_id1() -> Self {
        Self(StaticEdition::D1cId1)
    }
    pub const fn edition(self) -> StaticEdition {
        self.0
    }
}
