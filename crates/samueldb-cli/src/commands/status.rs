//! Static status catalogue descriptor only; no operation dispatch.
use super::Group;
use crate::output::{CapabilityCategory, CommandShape, Mode};
pub(super) const fn describe() -> CommandShape {
    CommandShape::new(
        Group::Status,
        CapabilityCategory::ScopedStatus,
        &[Mode::Inspect, Mode::Resolve],
    )
}
