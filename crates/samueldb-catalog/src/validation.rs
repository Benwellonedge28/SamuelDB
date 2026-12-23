//! Preflight immutable schema/name checks before logical identity allocation.
use crate::{namespace, CreationSpec};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_schema::{KvSpec, RelationSpec};
use samueldb_types::TypeContext;
// The qualified static descriptor is carried inline in the exact KV context.
// Indirection would introduce an uncharged allocation in effect-free preflight.
// Both variants have bounded native stack layout; keep the owner value intact.
#[allow(clippy::large_enum_variant)]
pub(crate) enum Validated<'s> {
    Relation(RelationSpec<'s>),
    Kv(KvSpec),
}
pub(crate) fn preflight<'s>(
    creation: &CreationSpec<'s>,
    context: TypeContext,
    grant: &mut RequestGrant<'_>,
) -> Result<Validated<'s>> {
    // Aggregate declaration input must fit before object/field name
    // content or duplicate/role validation, not merely each name in isolation.
    if let CreationSpec::Relation { name, fields } = creation {
        RelationSpec::check_input_extent(fields, name.len(), grant)?;
    }
    namespace::validate(creation.name(), grant)?;
    match creation {
        CreationSpec::Relation { fields, .. } => {
            Ok(Validated::Relation(RelationSpec::validate(fields, grant)?))
        }
        CreationSpec::Kv { key, value, .. } => {
            Ok(Validated::Kv(KvSpec::new(context, *key, *value)?))
        }
    }
}

// Exact local D1C new-store mapping prerequisite. No issuance, current
// authorization, source catalog qualification, target mutation or encoding.
#[cfg(feature = "new-store-mapping-fixture")]
pub mod import_mapping {
    use super::*;
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_core::{database_id::StoreId, ChargedBuffer};
    use samueldb_error::ErrorCode;
    use samueldb_schema::FieldId;
    use samueldb_types::{DeclaredType, FieldSpec};

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct ImportMappingScope {
        pub source: StoreId,
        pub target: StoreId,
        pub source_cut: u64,
        pub source_catalog_epoch: u64,
        pub target_catalog_epoch: u64,
        pub archive_digest: [u8; 32],
        pub extent_digest: [u8; 32],
    }
    #[derive(Clone, Copy)]
    pub enum ImportObjectShape<'b> {
        Relation(&'b [FieldSpec]),
        Kv {
            key: DeclaredType,
            value: DeclaredType,
        },
        Unsupported,
    }
    #[derive(Clone, Copy)]
    pub struct ImportObject<'b> {
        /// Inert already supplied identity, never Catalog issuance.
        pub object: [u8; 16],
        pub descriptor_epoch: u64,
        pub shape: ImportObjectShape<'b>,
    }
    pub struct ImportCatalog<'b> {
        pub store: StoreId,
        pub objects: &'b [ImportObject<'b>],
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct ImportFieldMatch {
        // Both field labels are local to the containing explicit object pair.
        pub source: FieldId,
        pub target: FieldId,
    }
    pub struct ImportObjectMatch<'b> {
        pub source: [u8; 16],
        pub target: [u8; 16],
        pub fields: &'b [ImportFieldMatch],
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum ImportMappedShape {
        Relation,
        Kv {
            key: DeclaredType,
            value: DeclaredType,
        },
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct ImportMappedObject {
        pub source: [u8; 16],
        pub target: [u8; 16],
        pub source_descriptor_epoch: u64,
        pub target_descriptor_epoch: u64,
        pub shape: ImportMappedShape,
        pub field_start: usize,
        pub field_count: usize,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct ImportMappedField {
        pub source_object: [u8; 16],
        pub target_object: [u8; 16],
        pub source: FieldId,
        pub target: FieldId,
        pub declared: DeclaredType,
        pub nullable: bool,
        pub primary: bool,
    }
    /// A completed local, structural mapping only. The immutable output holds
    /// exact source-ID ordering, target labels and type roles, no runtime
    /// token, proof of target freshness, archive admission or receipt.
    /// ```compile_fail
    /// use samueldb_catalog::ValidatedImportMapping;
    /// let _ = ValidatedImportMapping { scope: unreachable!(), objects: unreachable!(), fields: unreachable!() };
    /// ```
    pub struct ValidatedImportMapping<'a> {
        scope: ImportMappingScope,
        objects: ChargedBuffer<'a, Vec<ImportMappedObject>>,
        fields: ChargedBuffer<'a, Vec<ImportMappedField>>,
    }
    impl ValidatedImportMapping<'_> {
        pub const fn scope(&self) -> ImportMappingScope {
            self.scope
        }
        pub fn objects(&self) -> &[ImportMappedObject] {
            self.objects.as_slice()
        }
        pub fn fields(&self) -> &[ImportMappedField] {
            self.fields.as_slice()
        }
        pub fn release_checked(self) -> Result<()> {
            let a = self.objects.release_checked();
            let b = self.fields.release_checked();
            a.and(b)
        }
    }
    fn invalid() -> samueldb_error::G1vError {
        crate::error(ErrorCode::InvalidValue)
    }
    fn step(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
        if c.load(Ordering::Acquire) {
            return Err(crate::error(ErrorCode::Cancelled));
        }
        g.consume_work(1)
    }
    fn add_extent<T>(extent: u64, count: usize) -> Result<u64> {
        extent
            .checked_add(
                crate::units(count)?
                    .checked_mul(crate::units(core::mem::size_of::<T>())?)
                    .ok_or_else(crate::overflow)?,
            )
            .ok_or_else(crate::overflow)
    }
    fn object<'b>(
        inventory: &'b [ImportObject<'b>],
        id: [u8; 16],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<&'b ImportObject<'b>> {
        let mut found = None;
        for entry in inventory {
            step(g, c)?;
            if entry.object == id && found.replace(entry).is_some() {
                return Err(invalid());
            }
        }
        found.ok_or_else(invalid)
    }
    fn field(
        fields: &[FieldSpec],
        id: FieldId,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<FieldSpec> {
        let mut found = None;
        for entry in fields {
            step(g, c)?;
            if entry.field_id() == id.as_bytes() && found.replace(*entry).is_some() {
                return Err(invalid());
            }
        }
        found.ok_or_else(invalid)
    }
    fn next_object<'b>(
        maps: &'b [ImportObjectMatch<'b>],
        prev: Option<[u8; 16]>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<&'b ImportObjectMatch<'b>> {
        let mut next: Option<&ImportObjectMatch<'_>> = None;
        for map in maps {
            step(g, c)?;
            if prev.is_none_or(|p| map.source > p) && next.is_none_or(|n| map.source < n.source) {
                next = Some(map);
            }
        }
        next.ok_or_else(invalid)
    }
    fn next_field(
        maps: &[ImportFieldMatch],
        prev: Option<FieldId>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<ImportFieldMatch> {
        let mut next: Option<ImportFieldMatch> = None;
        for map in maps {
            step(g, c)?;
            if prev.is_none_or(|p| map.source > p) && next.is_none_or(|n| map.source < n.source) {
                next = Some(*map);
            }
        }
        next.ok_or_else(invalid)
    }
    /// Exact total bijection over independently supplied selected inventories,
    /// not proof those inventories describe the actual entire source or target.
    /// Only unchanged typed relation/KV role shapes are supported. Equal local
    /// labels across distinct StoreIDs may legitimately arise independently.
    pub fn validate_import_mapping<'a>(
        expected: ImportMappingScope,
        proposed: ImportMappingScope,
        source: &ImportCatalog<'_>,
        target: &ImportCatalog<'_>,
        maps: &[ImportObjectMatch<'_>],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<ValidatedImportMapping<'a>> {
        step(g, c)?;
        if expected != proposed
            || expected.source == expected.target
            || source.store != expected.source
            || target.store != expected.target
            || expected.source_catalog_epoch > expected.source_cut
            || expected.archive_digest == [0; 32]
            || expected.extent_digest == [0; 32]
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        if source.objects.len() != target.objects.len() || source.objects.len() != maps.len() {
            return Err(invalid());
        }
        let mut extent = add_extent::<ImportObject>(0, source.objects.len())?;
        extent = add_extent::<ImportObject>(extent, target.objects.len())?;
        extent = add_extent::<ImportObjectMatch>(extent, maps.len())?;
        g.check_input_bytes(extent)?;
        for item in source.objects.iter().chain(target.objects) {
            step(g, c)?;
            if let ImportObjectShape::Relation(fields) = item.shape {
                extent = add_extent::<FieldSpec>(extent, fields.len())?;
            }
        }
        let mut field_count = 0u64;
        for map in maps {
            step(g, c)?;
            extent = add_extent::<ImportFieldMatch>(extent, map.fields.len())?;
            field_count = field_count
                .checked_add(crate::units(map.fields.len())?)
                .ok_or_else(crate::overflow)?;
        }
        g.check_input_bytes(extent)?;
        // The two complete private vectors are prepaid before any output
        // insertion. All output is local and checked, not serialized.
        let mut objects = g.try_retained_vector(crate::units(maps.len())?)?;
        let mut fields = match g.try_retained_vector(field_count) {
            Ok(v) => v,
            Err(e) => {
                objects.release_checked()?;
                return Err(e);
            }
        };
        let checked = (|| {
            let mut previous = None;
            for _ in maps {
                let m = next_object(maps, previous, g, c)?;
                previous = Some(m.source);
                let s = object(source.objects, m.source, g, c)?;
                let t = object(target.objects, m.target, g, c)?;
                if u128::from_be_bytes(s.object) < 2
                    || u128::from_be_bytes(t.object) < 2
                    || s.descriptor_epoch == 0
                    || s.descriptor_epoch > expected.source_catalog_epoch
                    || t.descriptor_epoch == 0
                    || t.descriptor_epoch > expected.target_catalog_epoch
                {
                    return Err(invalid());
                }
                for prior in objects.as_slice() {
                    step(g, c)?;
                    let prior: &ImportMappedObject = prior;
                    if prior.target == m.target
                        || prior.source_descriptor_epoch == s.descriptor_epoch
                        || prior.target_descriptor_epoch == t.descriptor_epoch
                    {
                        return Err(invalid());
                    }
                }
                let start = fields.as_slice().len();
                let shape = match (s.shape, t.shape) {
                    (ImportObjectShape::Relation(a), ImportObjectShape::Relation(b)) => {
                        if a.is_empty() || a.len() != b.len() || a.len() != m.fields.len() {
                            return Err(invalid());
                        }
                        let mut prior = None;
                        let mut primary = 0usize;
                        for _ in m.fields {
                            let pair = next_field(m.fields, prior, g, c)?;
                            prior = Some(pair.source);
                            let sf = field(a, pair.source, g, c)?;
                            let tf = field(b, pair.target, g, c)?;
                            if sf.declared() != tf.declared()
                                || sf.nullable() != tf.nullable()
                                || sf.primary() != tf.primary()
                            {
                                return Err(crate::error(ErrorCode::Unsupported));
                            }
                            for prev in &fields.as_slice()[start..] {
                                step(g, c)?;
                                let prev: &ImportMappedField = prev;
                                if prev.target == pair.target {
                                    return Err(invalid());
                                }
                            }
                            if sf.primary() {
                                primary = primary.checked_add(1).ok_or_else(crate::overflow)?;
                            }
                            fields.try_push(ImportMappedField {
                                source_object: m.source,
                                target_object: m.target,
                                source: pair.source,
                                target: pair.target,
                                declared: sf.declared(),
                                nullable: sf.nullable(),
                                primary: sf.primary(),
                            })?;
                        }
                        if primary != 1 {
                            return Err(invalid());
                        }
                        ImportMappedShape::Relation
                    }
                    (
                        ImportObjectShape::Kv { key: a, value: av },
                        ImportObjectShape::Kv { key: b, value: bv },
                    ) => {
                        if !a.supports_key() || a != b || av != bv || !m.fields.is_empty() {
                            return Err(crate::error(ErrorCode::Unsupported));
                        }
                        ImportMappedShape::Kv { key: a, value: av }
                    }
                    _ => return Err(crate::error(ErrorCode::Unsupported)),
                };
                objects.try_push(ImportMappedObject {
                    source: m.source,
                    target: m.target,
                    source_descriptor_epoch: s.descriptor_epoch,
                    target_descriptor_epoch: t.descriptor_epoch,
                    shape,
                    field_start: start,
                    field_count: fields
                        .as_slice()
                        .len()
                        .checked_sub(start)
                        .ok_or_else(crate::overflow)?,
                })?;
            }
            step(g, c)?;
            if objects.as_slice().len() != maps.len()
                || crate::units(fields.as_slice().len())? != field_count
            {
                return Err(invalid());
            }
            Ok(())
        })();
        if let Err(e) = checked {
            let a = objects.release_checked();
            let b = fields.release_checked();
            a.and(b)?;
            return Err(e);
        }
        Ok(ValidatedImportMapping {
            scope: expected,
            objects,
            fields,
        })
    }
}
