//! Field declaration and inert field identity. Catalog alone allocates IDs
//! under an issued parent; this type cannot issue or resolve a field permit.

use samueldb_error::Result;
use samueldb_types::{DeclaredType, FieldSpec};

/// Nonzero inert logical identifier, not an ordinal or scoped field reference.
/// Equal bytes in different parent descriptors convey no shared authority.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct FieldId([u8; 16]);
impl FieldId {
    /// Checked structural constructor, not allocator or lookup.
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
impl core::fmt::Debug for FieldId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("FieldId(..)")
    }
}

/// Borrowed inert field declaration supplied before catalog allocation.
/// The constructor checks constant-size role invariants. Entire names and
/// list uniqueness are checked only within the metered RelationSpec admission.
/// No field ID, inferred default, constraints, or authoritative handle.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct FieldDeclaration<'n> {
    name: &'n str,
    declared: DeclaredType,
    nullable: bool,
    primary: bool,
}
impl<'n> FieldDeclaration<'n> {
    pub fn new(
        name: &'n str,
        declared: DeclaredType,
        nullable: bool,
        primary: bool,
    ) -> Result<Self> {
        if name.is_empty() || (primary && (nullable || !declared.supports_key())) {
            return Err(crate::invalid());
        }
        Ok(Self {
            name,
            declared,
            nullable,
            primary,
        })
    }
    pub const fn name(self) -> &'n str {
        self.name
    }
    pub const fn declared(self) -> DeclaredType {
        self.declared
    }
    pub const fn nullable(self) -> bool {
        self.nullable
    }
    pub const fn primary(self) -> bool {
        self.primary
    }
    /// Catalog supplies the already allocated inert ID; schema introduces no
    /// new allocation. Types owns the original projected FieldSpec carrier.
    pub fn project(self, field: FieldId) -> Result<FieldSpec> {
        FieldSpec::projected(field.as_bytes(), self.declared, self.nullable, self.primary)
    }
}
impl core::fmt::Debug for FieldDeclaration<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("FieldDeclaration(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_identity_one_is_not_reserved_catalog_target() {
        assert!(FieldId::from_bytes([0; 16]).is_err());
        let one = 1u128.to_be_bytes();
        assert_eq!(FieldId::from_bytes(one).unwrap().as_bytes(), one);
    }
    #[test]
    fn primary_shape_and_exact_field_projection() {
        assert!(FieldDeclaration::new("x", DeclaredType::Integer, true, true).is_err());
        assert!(FieldDeclaration::new("x", DeclaredType::Decimal, false, true).is_err());
        assert!(FieldDeclaration::new("", DeclaredType::Integer, false, false).is_err());
        let d = FieldDeclaration::new("é", DeclaredType::Text, false, true).unwrap();
        let id = FieldId::from_bytes(2u128.to_be_bytes()).unwrap();
        let spec = d.project(id).unwrap();
        assert_eq!(spec.field_id(), id.as_bytes());
        assert_eq!(spec.declared(), DeclaredType::Text);
        assert!(spec.primary());
        assert!(!spec.nullable());
        assert_ne!(d.name(), "e\u{301}");
    }
}
