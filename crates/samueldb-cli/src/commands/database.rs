//! Static database catalogue descriptor only; no operation dispatch.
use super::Group;
use crate::output::{CapabilityCategory, CommandShape, Mode};
pub(super) const fn describe() -> CommandShape {
    CommandShape::new(
        Group::Database,
        CapabilityCategory::TargetComposition,
        &[Mode::Inspect, Mode::Open, Mode::Create],
    )
}
