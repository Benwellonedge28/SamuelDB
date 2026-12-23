//! Profile-local declared scalar codes. Not global IDs, CV1 tags or authority.

use samueldb_error::Result;

/// Exactly the six admitted G1-V logical scalar domains.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeclaredType {
    Integer,
    Decimal,
    Rational,
    Text,
    Bytes,
    Boolean,
}

impl DeclaredType {
    /// This mapping alone is inert; operation admission requires TypeDescriptor.
    pub const fn code(self) -> u8 {
        match self {
            Self::Integer => 1,
            Self::Decimal => 2,
            Self::Rational => 3,
            Self::Text => 4,
            Self::Bytes => 5,
            Self::Boolean => 6,
        }
    }

    pub(crate) fn decode(code: u8) -> Result<Self> {
        Ok(match code {
            1 => Self::Integer,
            2 => Self::Decimal,
            3 => Self::Rational,
            4 => Self::Text,
            5 => Self::Bytes,
            6 => Self::Boolean,
            _ => return Err(crate::unsupported()),
        })
    }

    /// Inert mode3 dictionary lookup. No live descriptor, operation or permission.
    #[cfg(feature = "d1c-id1")]
    pub fn decode_d1c_code(code: u8) -> Result<Self> {
        Self::decode(code)
    }

    pub const fn supports_key(self) -> bool {
        matches!(self, Self::Integer | Self::Text | Self::Bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_exact_codes_and_key_roles() {
        for code in 1..=6 {
            assert_eq!(DeclaredType::decode(code).unwrap().code(), code);
            assert_eq!(
                DeclaredType::decode(code).unwrap().supports_key(),
                matches!(code, 1 | 4 | 5)
            );
        }
        assert!(DeclaredType::decode(0).is_err());
        assert!(DeclaredType::decode(7).is_err());
    }
}
