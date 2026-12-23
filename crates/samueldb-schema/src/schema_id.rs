//! Inert distinct SchemaID vocabulary. G1-V does not issue or require a
//! separate SchemaID; owner-projected object/layout identity remains distinct.

use samueldb_error::Result;

/// Structural nonzero identifier, never a catalog-issued ObjectID, FieldID,
/// layout handle or proof that a schema exists.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct SchemaId([u8; 16]);
impl SchemaId {
    pub fn from_bytes(bytes: [u8; 16]) -> Result<Self> {
        if bytes == [0; 16] {
            return Err(crate::invalid());
        }
        Ok(Self(bytes))
    }
    pub const fn as_bytes(self) -> [u8; 16] {
        self.0
    }
}
impl core::fmt::Debug for SchemaId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("SchemaId(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_schema_id_is_distinct_structural_domain() {
        assert!(SchemaId::from_bytes([0; 16]).is_err());
        let bytes = 1u128.to_be_bytes();
        assert_eq!(SchemaId::from_bytes(bytes).unwrap().as_bytes(), bytes);
    }
}
