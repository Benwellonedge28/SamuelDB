//! Shared structural admission for independently selected immutable index fixtures.
#![forbid(unsafe_code)]
#[cfg(feature = "local-fixture")]
mod index;
#[cfg(feature = "local-fixture")]
mod index_descriptor;
#[cfg(feature = "local-fixture")]
mod index_error;
#[cfg(feature = "local-fixture")]
mod index_key;
#[cfg(feature = "local-fixture")]
mod index_provider;
#[cfg(feature = "local-fixture")]
mod index_scan;
#[cfg(feature = "local-fixture")]
pub use index::*;
#[cfg(feature = "local-fixture")]
pub use index_descriptor::*;
#[cfg(feature = "local-fixture")]
pub use index_error::{denied, exhausted, invalid, step, units, unsupported};
#[cfg(feature = "local-fixture")]
pub use index_key::*;
#[cfg(feature = "local-fixture")]
pub use index_provider::admit_fixture;
#[cfg(feature = "local-fixture")]
pub use index_scan::*;
