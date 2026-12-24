//! Static schema catalogue descriptor only; no operation dispatch.
use super::Group;
use crate::output::{CapabilityCategory, CommandShape, Mode};
pub(super) const fn describe() -> CommandShape {
    CommandShape::new(
        Group::Schema,
        CapabilityCategory::SchemaChange,
        &[Mode::Inspect, Mode::Preview, Mode::Apply, Mode::Resolve],
    )
}
