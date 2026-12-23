//! Inert same-generation offer selection. Unsupported modes never fall back.

use crate::{refusal, Descriptor, LocalScope, RegistryView, Role};
use samueldb_error::{ErrorCode, Result};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestedProfile {
    G1V,
    Durable,
    #[cfg(feature = "d1c-id1")]
    D1cId1,
    Network,
    Protected,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request {
    pub profile: RequestedProfile,
    pub role: Role,
    pub scope: LocalScope,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offer {
    pub(crate) generation: u64,
    pub(crate) descriptor: Descriptor,
    pub(crate) scope: LocalScope,
}
impl Offer {
    pub const fn generation(self) -> u64 {
        self.generation
    }
    pub const fn descriptor(self) -> Descriptor {
        self.descriptor
    }
    pub const fn scope(self) -> LocalScope {
        self.scope
    }
}
impl RegistryView<'_, '_> {
    pub fn negotiate(&self, request: Request) -> Result<Offer> {
        #[cfg(feature = "g1-v")]
        let selected = request.profile == RequestedProfile::G1V;
        #[cfg(all(feature = "d1c-id1", not(feature = "g1-v")))]
        let selected = request.profile == RequestedProfile::D1cId1;
        if !selected {
            return Err(refusal(ErrorCode::Unsupported));
        }
        let active = self.active.ok_or_else(|| refusal(ErrorCode::Unsupported))?;
        if active.scope != request.scope {
            return Err(refusal(ErrorCode::Denied));
        }
        if active.descriptor.role() != request.role {
            return Err(refusal(ErrorCode::Unsupported));
        }
        Ok(Offer {
            generation: active.generation,
            descriptor: active.descriptor,
            scope: active.scope,
        })
    }
}
