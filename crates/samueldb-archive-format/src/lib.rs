//! AP1-S1 unsigned companion-only structural fixture; no trust or archive authority.
#![forbid(unsafe_code)]
#[cfg(feature = "ap1-s1")]
mod ap1;
#[cfg(feature = "ap1-s1")]
mod error;
#[cfg(feature = "ap1-s1")]
pub use ap1::{capture, verify_archive, Capture, Expected, Profile, SlotInput};
#[cfg(feature = "ap1-s1")]
pub use error::{NotChecked, StructuralReport, StructuralStatus};
