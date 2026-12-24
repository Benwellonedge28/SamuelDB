//! Exact fixture identity, not a live catalog or policy decision.
use crate::{denied, invalid, step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scope {
    pub source: [u8; 16],
    pub tenant: [u8; 16],
    pub relation: [u8; 16],
    pub policy: [u8; 16],
    pub catalog_epoch: u64,
    pub descriptor_epoch: u64,
    pub cut: u64,
    pub generation: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Domain {
    BtreeText,
    HashText,
    Inverted {
        analyzer: [u8; 16],
        edition: u64,
    },
    Spatial {
        crs: [u8; 16],
        axis_edition: u64,
    },
    Vector {
        model: [u8; 16],
        edition: u64,
        dimensions: usize,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Descriptor {
    pub scope: Scope,
    pub domain: Domain,
}
pub struct BoundDescriptor(pub(crate) Descriptor);
impl BoundDescriptor {
    pub fn descriptor(&self) -> Descriptor {
        self.0
    }
    pub(crate) fn bind(
        expected: Descriptor,
        actual: Descriptor,
        g: &mut RequestGrant<'_>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        step(g, stop, 1)?;
        if expected != actual {
            return Err(denied());
        }
        // All supplied identity labels and epochs are inert opaque fixture
        // coordinates; do not invent a numeric lifecycle restriction.
        if matches!(expected.domain, Domain::Vector { dimensions: 0, .. }) {
            return Err(invalid());
        }
        Ok(Self(expected))
    }
    pub fn current(
        &self,
        current: Descriptor,
        g: &mut RequestGrant<'_>,
        stop: &AtomicBool,
    ) -> Result<()> {
        step(g, stop, 1)?;
        if self.0 != current {
            return Err(denied());
        }
        Ok(())
    }
}
