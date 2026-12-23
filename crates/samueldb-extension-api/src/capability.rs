//! Capability-free descriptor marker, never a provider loan or grant.
use crate::{ExtBoolDescR1, LocalError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeclaredEffects {
    None,
    Other,
}

/// Borrow exact descriptor. Construction is private and never authorizes an
/// invocation, system action or output release.
pub(crate) struct NoEffects<'d>(&'d ExtBoolDescR1);
impl<'d> NoEffects<'d> {
    pub(crate) fn descriptor(&self) -> &'d ExtBoolDescR1 {
        self.0
    }
}
pub(crate) fn validate(descriptor: &ExtBoolDescR1) -> Result<NoEffects<'_>, LocalError> {
    match descriptor.effects {
        DeclaredEffects::None => Ok(NoEffects(descriptor)),
        DeclaredEffects::Other => Err(LocalError::UnsupportedEffect),
    }
}
