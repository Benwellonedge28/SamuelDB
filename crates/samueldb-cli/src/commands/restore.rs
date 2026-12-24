//! Static restore catalogue descriptor only; no operation dispatch.
use super::Group;
use crate::output::{CapabilityCategory, CommandShape, Mode};
pub(super) const fn describe() -> CommandShape {
    CommandShape::new(
        Group::Restore,
        CapabilityCategory::RestoreWorkflow,
        &[Mode::Inspect, Mode::Stage, Mode::Promote, Mode::Resolve],
    )
}
