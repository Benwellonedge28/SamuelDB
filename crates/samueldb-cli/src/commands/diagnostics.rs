//! Static diagnostics catalogue descriptor only; no operation dispatch.
use super::Group;
use crate::output::{CapabilityCategory, CommandShape, Mode};
pub(super) const fn describe() -> CommandShape {
    CommandShape::new(
        Group::Diagnostics,
        CapabilityCategory::ScopedDiagnostics,
        &[Mode::Inspect],
    )
}
