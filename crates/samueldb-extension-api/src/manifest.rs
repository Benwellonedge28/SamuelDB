//! Inert descriptor shapes and exact preflight, no registry/signature authority.
use crate::{capability, DeclaredEffects, LocalError, VersionTuple};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExtBoolDescR1 {
    pub version: VersionTuple,
    pub argument_count: u64,
    pub node_count: u64,
    pub effects: DeclaredEffects,
}
impl ExtBoolDescR1 {
    pub const fn effect_free(argument_count: u64, node_count: u64) -> Self {
        Self {
            version: VersionTuple::BOOL_GRAPH_COST_V1,
            argument_count,
            node_count,
            effects: DeclaredEffects::None,
        }
    }
    /// Exact local descriptor admission only, before any graph read.
    pub(crate) fn check_lengths(
        &self,
        arguments: usize,
        nodes: usize,
    ) -> Result<capability::NoEffects<'_>, LocalError> {
        self.version.check()?;
        let effect_free = capability::validate(self)?;
        let args = u64::try_from(arguments).map_err(|_| LocalError::InvalidShape)?;
        let count = u64::try_from(nodes).map_err(|_| LocalError::InvalidShape)?;
        if count == 0 || self.node_count != count || self.argument_count != args {
            return Err(LocalError::InvalidShape);
        }
        Ok(effect_free)
    }
}

#[cfg(test)]
#[path = "../../../tests/security/defensive_assurance.rs"]
mod defensive_assurance;
