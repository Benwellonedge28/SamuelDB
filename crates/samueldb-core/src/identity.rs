//! Inert synthetic local principal information. Not a Security credential or grant.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SyntheticPrincipal([u8; 16]);
impl SyntheticPrincipal {
    /// An embedding host label for the synthetic G1-V adapter, not credential proof.
    pub fn from_host_label(label: [u8; 16]) -> Result<Self> {
        if label == [0; 16] {
            return Err(G1vError::refusal(
                ErrorCode::InvalidValue,
                OperationPhase::Scope,
            ));
        }
        Ok(Self(label))
    }
    pub const fn label(self) -> [u8; 16] {
        self.0
    }
}
