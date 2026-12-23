//! Immutable first-profile declaration and layout admission. Borrow caller
//! declaration/descriptor; Catalog owns its allocated fields, identity and
//! charged storage. Types owns the original checked row layout and carrier.

use crate::FieldDeclaration;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{
    DeclaredType, FieldSpec, LayoutIdentity, RecordLayout, TypeContext, TypeDescriptor, TypeRole,
};

fn checked_extent(prefix: u64, fields: impl IntoIterator<Item = Result<u64>>) -> Result<u64> {
    fields.into_iter().try_fold(prefix, |sum, extent| {
        sum.checked_add(extent?).ok_or_else(|| {
            samueldb_error::G1vError::checked_bound_overflow(
                samueldb_error::OperationPhase::Admission,
            )
        })
    })
}

/// Complete validated borrowed relation declaration in creation order.
/// No actual ID or catalog publication is inferred by this witness.
pub struct RelationSpec<'s> {
    fields: &'s [FieldDeclaration<'s>],
    primary_index: usize,
}
impl<'s> RelationSpec<'s> {
    /// Preflight the exact aggregate UTF-8 extent before any name content
    /// is inspected. Catalog may supply its enclosing object-name extent.
    /// Only input length metadata is observed here, under charged work.
    pub fn check_input_extent(
        fields: &[FieldDeclaration<'_>],
        enclosing_name_bytes: usize,
        grant: &mut RequestGrant<'_>,
    ) -> Result<()> {
        grant.consume_work(crate::units(fields.len())?)?;
        let extent = checked_extent(
            crate::units(enclosing_name_bytes)?,
            fields.iter().map(|f| crate::units(f.name().len())),
        )?;
        grant.check_input_bytes(extent)
    }
    pub fn validate(
        fields: &'s [FieldDeclaration<'s>],
        grant: &mut RequestGrant<'_>,
    ) -> Result<Self> {
        Self::check_input_extent(fields, 0, grant)?;
        if fields.is_empty() {
            return Err(crate::invalid());
        }
        let mut primary_index = None;
        for (i, field) in fields.iter().enumerate() {
            grant.consume_work(1)?;
            crate::validation::validate_field_name(field.name(), grant)?;
            for prev in &fields[..i] {
                if crate::validation::names_equal(prev.name(), field.name(), grant)? {
                    return Err(crate::invalid());
                }
            }
            if field.primary() {
                if primary_index.is_some() || field.nullable() || !field.declared().supports_key() {
                    return Err(crate::invalid());
                }
                primary_index = Some(i);
            }
        }
        Ok(Self {
            fields,
            primary_index: primary_index.ok_or_else(crate::invalid)?,
        })
    }
    pub const fn fields(&self) -> &'s [FieldDeclaration<'s>] {
        self.fields
    }
    pub const fn primary_index(&self) -> usize {
        self.primary_index
    }
    pub fn primary(&self) -> FieldDeclaration<'s> {
        self.fields[self.primary_index]
    }
}
impl core::fmt::Debug for RelationSpec<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("RelationSpec(..)")
    }
}

/// Validated native KV structural domains bound to owner type context.
/// Key and standalone value non-null; no extra coercion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KvSpec {
    key: TypeDescriptor,
    value: TypeDescriptor,
}
impl KvSpec {
    pub fn new(context: TypeContext, key: DeclaredType, value: DeclaredType) -> Result<Self> {
        Ok(Self {
            key: TypeDescriptor::bind(context, key, TypeRole::Key)?,
            value: TypeDescriptor::bind(context, value, TypeRole::KvValue)?,
        })
    }
    pub const fn key(self) -> TypeDescriptor {
        self.key
    }
    pub const fn value(self) -> TypeDescriptor {
        self.value
    }
}

/// Namespace for pure schema-bound layout checks; no constructor for a live
/// schema, catalog state, writer, migration or evolution.
pub struct Schema;
impl Schema {
    /// Use the exact original Types layout carrier rather than duplicating it.
    /// This is a borrowed structural witness under caller's pinned descriptor.
    pub fn validate_layout<'p, 'a, 's>(
        identity: &LayoutIdentity<'p, 'a>,
        fields: &'s [FieldSpec],
        grant: &mut RequestGrant<'_>,
    ) -> Result<RecordLayout<'p, 'a, 's>> {
        RecordLayout::validate(identity, fields, grant)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    #[test]
    fn complete_declared_name_extent_checked_without_width_wrap() {
        assert_eq!(checked_extent(3, [Ok(2), Ok(3), Ok(0)]).unwrap(), 8);
        assert_eq!(
            checked_extent(u64::MAX, [Ok(1)]).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            checked_extent(0, [Ok(u64::MAX - 1), Ok(2)])
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
    }
}
