//! Immutable first descriptor revision vocabulary. Catalog epoch and object
//! creation coordinates are not schema versions; no evolution is available.

use samueldb_error::Result;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SchemaVersion(u64);
impl SchemaVersion {
    pub const fn initial() -> Self {
        Self(1)
    }
    pub fn checked(raw: u64) -> Result<Self> {
        if raw != 1 {
            return Err(crate::unsupported());
        }
        Ok(Self(1))
    }
    pub const fn number(self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_immutable_initial_revision() {
        assert_eq!(SchemaVersion::checked(1).unwrap(), SchemaVersion::initial());
        assert!(SchemaVersion::checked(0).is_err());
        assert!(SchemaVersion::checked(2).is_err());
        assert!(SchemaVersion::checked(u64::MAX).is_err());
    }
}
