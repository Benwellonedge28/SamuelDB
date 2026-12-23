//! Static user catalogue descriptor only; no operation dispatch.
use super::Group;
use crate::output::{CapabilityCategory, CommandShape, Mode};
pub(super) const fn describe() -> CommandShape {
    CommandShape::new(
        Group::User,
        CapabilityCategory::IdentityAdmin,
        &[Mode::Inspect, Mode::Preview, Mode::Apply],
    )
}
