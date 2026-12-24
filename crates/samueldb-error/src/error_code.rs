//! Native code names; no numeric discriminants, wire mapping or effect proof.

use crate::ErrorCategory;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ErrorCode {
    Denied,
    Unsupported,
    Unavailable,
    Cancelled,
    Deadline,
    Expired,
    ResourceExhausted,
    InvalidValue,
    Inexact,
    NonTerminating,
    Busy,
    StaleCursor,
    Serialization,
    Constraint,
    DuplicateIdentity,
    Corrupt,
}

impl ErrorCode {
    /// Category is always derived, never supplied by the caller.
    pub const fn category(self) -> ErrorCategory {
        use ErrorCategory as C;
        match self {
            Self::Denied => C::Access,
            Self::Unsupported => C::Capability,
            Self::ResourceExhausted | Self::Deadline | Self::Expired | Self::Cancelled => {
                C::Resource
            }
            Self::Busy | Self::StaleCursor | Self::Serialization => C::Contention,
            Self::InvalidValue | Self::Constraint | Self::DuplicateIdentity => C::Validation,
            Self::Inexact | Self::NonTerminating => C::Numeric,
            Self::Unavailable | Self::Corrupt => C::Availability,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ErrorCategory as C;
    #[test]
    fn r156_complete_native_mapping() {
        use ErrorCode::*;
        for (code, expected) in [
            (Denied, C::Access),
            (Unsupported, C::Capability),
            (Unavailable, C::Availability),
            (Cancelled, C::Resource),
            (Deadline, C::Resource),
            (Expired, C::Resource),
            (ResourceExhausted, C::Resource),
            (InvalidValue, C::Validation),
            (Inexact, C::Numeric),
            (NonTerminating, C::Numeric),
            (Busy, C::Contention),
            (StaleCursor, C::Contention),
            (Serialization, C::Contention),
            (Constraint, C::Validation),
            (DuplicateIdentity, C::Validation),
            (Corrupt, C::Availability),
        ] {
            assert_eq!(code.category(), expected);
        }
    }
}
