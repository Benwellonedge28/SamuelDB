//! # Ownership
//! Complete descriptor-bound immutable row, exact scoped field roles and
//! ordered charged backing.
//! # Does not own
//! Catalog identity issuance, live permissions, codec framing or transaction.
//! # Invariants
//! Every declared field occurs exactly once, including explicit nullable Null.
//! Primary cell equals separate typed key. Descriptor order is not ID order.
//! # Resource safety
//! Move child Value custody once and reorder the original charged vector.
//! # Testing
//! Complete-row fixtures require the exact owner-projected instance identity.

use crate::{
    compare_keys, validate_value, DeclaredType, TypeContext, TypeDescriptor, TypeRole, Value,
};
use core::cmp::Ordering;
use samueldb_core::{database_id::InstanceIdentity, ChargedBuffer, RequestGrant};
use samueldb_error::Result;

/// Inert owner-projected layout metadata. A same ordinal from another registry
/// root cannot match this exact original InstanceIdentity. This does not own
/// permission, a snapshot pin, a cursor or any catalog-issued identifier.
pub struct LayoutIdentity<'p, 'a> {
    instance: InstanceIdentity<'p, 'a>,
    context: TypeContext,
    parent: [u8; 16],
    catalog_epoch: u64,
}
impl<'p, 'a> LayoutIdentity<'p, 'a> {
    /// Parent/epoch are supplied by the catalog/model owner through its already
    /// validated scope. Structural verification never proves owner issuance.
    pub fn projected(
        instance: &InstanceIdentity<'p, 'a>,
        context: TypeContext,
        parent: [u8; 16],
        catalog_epoch: u64,
    ) -> Result<Self> {
        if parent == [0; 16]
            || parent == reserved_catalog_id()
            || instance.sequence() == 0
            || instance.scope() != context.effective().scope()
        {
            return Err(crate::invalid());
        }
        Ok(Self {
            instance: instance.project_same_instance(),
            context,
            parent,
            catalog_epoch,
        })
    }
    pub fn same_layout(&self, other: &LayoutIdentity<'_, 'a>) -> bool {
        self.instance.same_instance(&other.instance)
            && self.context == other.context
            && self.parent == other.parent
            && self.catalog_epoch == other.catalog_epoch
    }
    pub const fn context(&self) -> TypeContext {
        self.context
    }
    pub const fn parent(&self) -> [u8; 16] {
        self.parent
    }
    pub const fn catalog_epoch(&self) -> u64 {
        self.catalog_epoch
    }
    fn duplicate_projection(&self) -> Self {
        Self {
            instance: self.instance.project_same_instance(),
            context: self.context,
            parent: self.parent,
            catalog_epoch: self.catalog_epoch,
        }
    }
}
fn reserved_catalog_id() -> [u8; 16] {
    let mut id = [0; 16];
    id[15] = 1;
    id
}

/// The exact inert scoped FieldID role, never an ID allocator or a live permit.
pub struct FieldRole<'p, 'a> {
    layout: LayoutIdentity<'p, 'a>,
    field: [u8; 16],
}
impl<'p, 'a> FieldRole<'p, 'a> {
    pub fn projected(layout: &LayoutIdentity<'p, 'a>, field: [u8; 16]) -> Result<Self> {
        if field == [0; 16] {
            return Err(crate::invalid());
        }
        Ok(Self {
            layout: layout.duplicate_projection(),
            field,
        })
    }
    pub const fn field_id(&self) -> [u8; 16] {
        self.field
    }
    pub const fn layout(&self) -> &LayoutIdentity<'p, 'a> {
        &self.layout
    }
}

/// Projected field declaration in descriptor order. Metadata alone conveys
/// no authorization or actual catalog creation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FieldSpec {
    field: [u8; 16],
    declared: DeclaredType,
    nullable: bool,
    primary: bool,
}
impl FieldSpec {
    pub fn projected(
        field: [u8; 16],
        declared: DeclaredType,
        nullable: bool,
        primary: bool,
    ) -> Result<Self> {
        if field == [0; 16] || (primary && (nullable || !declared.supports_key())) {
            return Err(crate::invalid());
        }
        Ok(Self {
            field,
            declared,
            nullable,
            primary,
        })
    }
    pub const fn field_id(self) -> [u8; 16] {
        self.field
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
}

/// Checked borrowed immutable projected owner descriptor, including ordered
/// field declarations. No authorization or inferred identity from raw bytes.
pub struct RecordLayout<'p, 'a, 's> {
    identity: LayoutIdentity<'p, 'a>,
    fields: &'s [FieldSpec],
    primary_index: usize,
}
impl<'p, 'a, 's> RecordLayout<'p, 'a, 's> {
    pub fn validate(
        identity: &LayoutIdentity<'p, 'a>,
        fields: &'s [FieldSpec],
        grant: &mut RequestGrant<'_>,
    ) -> Result<Self> {
        if fields.is_empty() {
            return Err(crate::invalid());
        }
        grant.consume_work(crate::units(fields.len())?)?;
        let mut primary_index = None;
        for (i, field) in fields.iter().enumerate() {
            for prev in &fields[..i] {
                grant.consume_work(1)?;
                if prev.field == field.field {
                    return Err(crate::invalid());
                }
            }
            if field.primary {
                if primary_index.is_some() || field.nullable || !field.declared.supports_key() {
                    return Err(crate::invalid());
                }
                primary_index = Some(i);
            }
        }
        Ok(Self {
            identity: identity.duplicate_projection(),
            fields,
            primary_index: primary_index.ok_or_else(crate::invalid)?,
        })
    }
    pub const fn identity(&self) -> &LayoutIdentity<'p, 'a> {
        &self.identity
    }
    pub const fn fields(&self) -> &[FieldSpec] {
        self.fields
    }
    pub fn primary(&self) -> FieldSpec {
        self.fields[self.primary_index]
    }
    pub fn key_descriptor(&self) -> Result<TypeDescriptor> {
        TypeDescriptor::bind(
            self.identity.context,
            self.primary().declared,
            TypeRole::Key,
        )
    }
}

pub struct FieldValue<'p, 'a> {
    role: FieldRole<'p, 'a>,
    value: Value<'a>,
    admitted_spec: Option<FieldSpec>,
}
impl<'p, 'a> FieldValue<'p, 'a> {
    pub fn new(role: FieldRole<'p, 'a>, value: Value<'a>) -> Self {
        Self {
            role,
            value,
            admitted_spec: None,
        }
    }
    pub const fn role(&self) -> &FieldRole<'p, 'a> {
        &self.role
    }
    /// Present only after the complete record shape is admitted.
    pub const fn admitted_spec(&self) -> Option<FieldSpec> {
        self.admitted_spec
    }
    pub const fn value(&self) -> &Value<'a> {
        &self.value
    }
}
/// Private checked staging backing. Only initialized entries may be pushed;
/// each child retains its own original owner ticket.
pub struct FieldValues<'p, 'a> {
    entries: ChargedBuffer<'a, Vec<FieldValue<'p, 'a>>>,
}
impl<'p, 'a> FieldValues<'p, 'a> {
    pub fn with_capacity(count: u64, grant: &mut RequestGrant<'a>) -> Result<Self> {
        Ok(Self {
            entries: grant.try_retained_vector::<FieldValue<'p, 'a>>(count)?,
        })
    }
    pub fn push(&mut self, cell: FieldValue<'p, 'a>) -> Result<()> {
        // Refused cell is disposed by this owner outside any publication gate.
        self.entries
            .try_push_owned(cell)
            .map_err(|_cell| crate::exhausted())
    }
    pub fn len(&self) -> usize {
        self.entries.as_slice().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Immutable complete typed row, not a general recursive Sequence or a grant.
/// ```compile_fail
/// fn require_clone<T: Clone>() {}
/// require_clone::<samueldb_types::Record<'static,'static>>();
/// ```
pub struct Record<'p, 'a> {
    identity: LayoutIdentity<'p, 'a>,
    entries: ChargedBuffer<'a, Vec<FieldValue<'p, 'a>>>,
}
impl<'p, 'a> Record<'p, 'a> {
    pub fn checked(
        layout: &RecordLayout<'p, 'a, '_>,
        mut candidate: FieldValues<'p, 'a>,
        key: &Value<'_>,
        work: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !candidate.entries.same_ledger(work) {
            return Err(crate::invalid());
        }
        validate_and_order(layout, candidate.entries.as_mut_slice(), key, work)?;
        Ok(Self {
            identity: layout.identity.duplicate_projection(),
            entries: candidate.entries,
        })
    }
    pub const fn identity(&self) -> &LayoutIdentity<'p, 'a> {
        &self.identity
    }
    pub fn fields(&self) -> &[FieldValue<'p, 'a>] {
        self.entries.as_slice()
    }
    /// Consume this record, explicitly disposing each original value before
    /// settling the outer entry buffer. Caller owns detached/discard decision.
    pub fn release_checked(mut self) -> Result<()> {
        let mut outcome = Ok(());
        while let Some(field) = self.entries.swap_remove_owned(0) {
            let observed = field.value.release_checked();
            if outcome.is_ok() {
                outcome = observed;
            }
        }
        let observed = self.entries.release_checked();
        if outcome.is_ok() {
            outcome = observed;
        }
        outcome
    }
    /// Borrow only an ordered complete row already validated for this layout.
    /// Recheck exact context, descriptor and separate primary key before use.
    pub fn validate_against(
        &self,
        layout: &RecordLayout<'p, 'a, '_>,
        key: &Value<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.identity.same_layout(layout.identity())
            || self.fields().len() != layout.fields.len()
            || !self.entries.same_ledger(grant)
        {
            return Err(crate::invalid());
        }
        for (field, spec) in self.fields().iter().zip(layout.fields.iter()) {
            grant.consume_work(1)?;
            if field.admitted_spec != Some(*spec) || !field.value.same_ledger(grant) {
                return Err(crate::invalid());
            }
            check_cell(layout, field, *spec)?;
        }
        if compare_keys(
            layout.key_descriptor()?,
            self.fields()[layout.primary_index].value(),
            key,
            grant,
        )? != Ordering::Equal
        {
            return Err(crate::invalid());
        }
        Ok(())
    }
    /// Explicit independent charged owned copy. The same original live
    /// instance projection remains attached; this is not cross-instance copy.
    pub fn copy_charged(
        &self,
        layout: &RecordLayout<'p, 'a, '_>,
        key: &Value<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        self.validate_against(layout, key, grant)?;
        let mut cells = FieldValues::with_capacity(crate::units(self.fields().len())?, grant)?;
        for field in self.fields() {
            grant.consume_work(1)?;
            let role = FieldRole::projected(layout.identity(), field.role.field)?;
            let value = field.value.copy_charged(grant)?;
            cells.push(FieldValue::new(role, value))?;
        }
        Self::checked(layout, cells, key, grant)
    }
}
fn check_cell<'a>(
    layout: &RecordLayout<'_, 'a, '_>,
    cell: &FieldValue<'_, 'a>,
    spec: FieldSpec,
) -> Result<()> {
    if !cell.role.layout.same_layout(layout.identity()) || cell.role.field != spec.field {
        return Err(crate::invalid());
    }
    let desc = TypeDescriptor::bind(
        layout.identity.context,
        spec.declared,
        TypeRole::Field {
            nullable: spec.nullable,
        },
    )?;
    validate_value(desc, &cell.value)
}
fn validate_and_order<'p, 'a>(
    layout: &RecordLayout<'p, 'a, '_>,
    cells: &mut [FieldValue<'p, 'a>],
    key: &Value<'_>,
    grant: &mut RequestGrant<'a>,
) -> Result<()> {
    if cells.len() != layout.fields.len() {
        return Err(crate::invalid());
    }
    let key_descriptor = layout.key_descriptor()?;
    crate::validate_key(key_descriptor, key)?;
    // Match exact role once in descriptor order using bounded reference search.
    // Reordering the private vector moves ownership in place and allocates no
    // new backing. No partial Record leaves this function.
    for (i, spec) in layout.fields.iter().enumerate() {
        let mut found = None;
        for (j, field) in cells.iter().enumerate().skip(i) {
            grant.consume_work(1)?;
            if field.role.field == spec.field {
                if found.is_some() {
                    return Err(crate::invalid());
                }
                if !field.value.same_ledger(grant) || field.admitted_spec.is_some() {
                    return Err(crate::invalid());
                }
                check_cell(layout, field, *spec)?;
                found = Some(j);
            }
        }
        cells.swap(i, found.ok_or_else(crate::invalid)?);
        cells[i].admitted_spec = Some(*spec);
    }
    if compare_keys(
        key_descriptor,
        cells[layout.primary_index].value(),
        key,
        grant,
    )? != Ordering::Equal
    {
        return Err(crate::invalid());
    }
    Ok(())
}
impl core::fmt::Debug for Record<'_, '_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Record(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    #[test]
    fn exact_field_identity_and_primary_role_matrix() {
        let id = [0xff; 16];
        for (declared, key_supported) in [
            (DeclaredType::Integer, true),
            (DeclaredType::Text, true),
            (DeclaredType::Bytes, true),
            (DeclaredType::Boolean, false),
            (DeclaredType::Decimal, false),
            (DeclaredType::Rational, false),
        ] {
            for nullable in [false, true] {
                for primary in [false, true] {
                    let result = FieldSpec::projected(id, declared, nullable, primary);
                    if primary && (nullable || !key_supported) {
                        assert_eq!(result.unwrap_err().code(), ErrorCode::InvalidValue);
                    } else {
                        let field = result.unwrap();
                        assert_eq!(field.field_id(), id);
                        assert_eq!(field.declared(), declared);
                        assert_eq!(field.nullable(), nullable);
                        assert_eq!(field.primary(), primary);
                    }
                }
            }
            assert_eq!(
                FieldSpec::projected([0; 16], declared, false, false)
                    .unwrap_err()
                    .code(),
                ErrorCode::InvalidValue
            );
        }
    }
}
