//! Static backup catalogue descriptor only; no operation dispatch.
use super::Group;
use crate::output::{CapabilityCategory, CommandShape, Mode};
pub(super) const fn describe() -> CommandShape {
    CommandShape::new(
        Group::Backup,
        CapabilityCategory::ArtifactPublication,
        &[Mode::Inspect, Mode::Stage, Mode::Resolve],
    )
}
