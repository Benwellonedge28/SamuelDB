//! Static cluster catalogue descriptor only; no operation dispatch.
use super::Group;
use crate::output::{CapabilityCategory, CommandShape, Mode};
pub(super) const fn describe() -> CommandShape {
    CommandShape::new(
        Group::Cluster,
        CapabilityCategory::TopologyProposal,
        &[Mode::Inspect, Mode::Preview, Mode::Apply, Mode::Resolve],
    )
}
