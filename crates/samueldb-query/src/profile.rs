//! Exact requested-cell recognition for the native typed Q0 branch.
//! This is inert intent, never effective provider capability, admission,
//! original Read authority, feature activation, or an execution entry point.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

/// Closed typed caller intent. The caller must select this exact cell; other
/// profile requests are represented only as a refusal, never as executable
/// modes. The host/owner separately qualifies the actual provider and Read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RequestedCell {
    NativeTypedQ0,
    Other,
}

/// The private proof that the request named the selected cell, and nothing
/// more. Deliberately has no constructor from a Read token or result carrier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Q0Intent(());

impl Q0Intent {
    /// Only explicit exact native Q0 intent is accepted by this branch.
    /// No default, spelling normalization, union or fallback to a known cell.
    pub(crate) fn select(requested: RequestedCell) -> Result<Self> {
        match requested {
            RequestedCell::NativeTypedQ0 => Ok(Self(())),
            RequestedCell::Other => Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            )),
        }
    }
    /// Optional inert host-selector label mapping. This neither reads Cargo
    /// state nor enables a cell. Parse no SQL/SDL or query syntax here.
    pub fn from_selector(exact: &str) -> Result<Self> {
        Self::select(if exact == "q0-reference" {
            RequestedCell::NativeTypedQ0
        } else {
            RequestedCell::Other
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_opt_in_no_fallback() {
        assert!(Q0Intent::select(RequestedCell::NativeTypedQ0).is_ok());
        assert_eq!(
            Q0Intent::select(RequestedCell::Other).unwrap_err().code(),
            ErrorCode::Unsupported
        );
        assert!(Q0Intent::from_selector("q0-reference").is_ok());
        for other in [
            "",
            "g1-v",
            "G1-V-Q0",
            "Q0-reference",
            "q0-reference ",
            "q0-order1",
            "sql0",
            "sdl-k1-local",
            "agg0-grouped",
            "d1c",
            "remote",
            "spill",
            "q0-reference,q0-order1",
        ] {
            assert_eq!(
                Q0Intent::from_selector(other).unwrap_err().code(),
                ErrorCode::Unsupported
            );
        }
    }
}

/// Exact aggregate intent is inert; it never converts ordinary Q0 authority
/// or activates another profile.
#[cfg(feature = "agg0-global")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agg0Intent(());
#[cfg(feature = "agg0-global")]
impl Agg0Intent {
    pub fn from_selector(exact: &str) -> Result<Self> {
        if exact == "agg0-global" {
            Ok(Self(()))
        } else {
            Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ))
        }
    }
}

/// Separate explicit GROUP0 typed intent; no global or textual fallback.
#[cfg(feature = "agg0-grouped")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group0Intent(());
#[cfg(feature = "agg0-grouped")]
impl Group0Intent {
    pub fn from_selector(exact: &str) -> Result<Self> {
        if exact == "agg0-grouped" {
            Ok(Self(()))
        } else {
            Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ))
        }
    }
}

/// Inert exact order profile intent, never a grant or source capability.
#[cfg(feature = "q0-order1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order1Intent(());
#[cfg(feature = "q0-order1")]
impl Order1Intent {
    pub fn from_selector(exact: &str) -> Result<Self> {
        if exact == "q0-order1" {
            Ok(Self(()))
        } else {
            Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ))
        }
    }
}

/// Exact SDL-K1 intent; no point capability, provider selection or authority.
#[cfg(feature = "sdl-k1-local")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct K1Intent(());
#[cfg(feature = "sdl-k1-local")]
impl K1Intent {
    pub fn from_selector(exact: &str) -> Result<Self> {
        if exact == "sdl-k1-local"
            && !cfg!(any(
                feature = "sqlj1-local",
                feature = "sdl0-q0",
                feature = "sql0-q0",
                feature = "agg0-global",
                feature = "agg0-grouped",
                feature = "q0-order1"
            ))
        {
            Ok(Self(()))
        } else {
            Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ))
        }
    }
}
