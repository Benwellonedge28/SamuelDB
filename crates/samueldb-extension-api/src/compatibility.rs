//! Compare eligible descriptor scopes, not program identity or compatibility.
use crate::{capability, ExtBoolDescR1, LocalError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Compatibility {
    SameScope,
    Incompatible,
}
pub fn compare_descriptors(
    left: &ExtBoolDescR1,
    right: &ExtBoolDescR1,
) -> Result<Compatibility, LocalError> {
    left.version.check()?;
    right.version.check()?;
    let l = capability::validate(left)?;
    let r = capability::validate(right)?;
    if l.descriptor().node_count == 0 || r.descriptor().node_count == 0 {
        return Err(LocalError::InvalidShape);
    }
    Ok(if l.descriptor() == r.descriptor() {
        Compatibility::SameScope
    } else {
        Compatibility::Incompatible
    })
}

#[cfg(test)]
#[path = "../../../tests/compatibility/extension_versions.rs"]
mod extension_versions;
