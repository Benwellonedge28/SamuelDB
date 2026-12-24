//! G1-V volatile physical storage only. Logical schema, data order, authorization,
//! publication result and durable evidence belong to the owning coordinator.
#![forbid(unsafe_code)]
#[cfg(feature = "g1-v")]
mod engine;
#[cfg(feature = "g1-v")]
mod snapshot;
#[cfg(feature = "g1-v")]
mod store;
#[cfg(feature = "g1-v")]
pub use engine::{
    MemoryCapacity, MemoryStore, ProviderOwner, PublicationWitness, SyntheticClock,
    SyntheticPublicationObserver,
};
