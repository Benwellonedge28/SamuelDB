//! SCHEMA-DRAFT1 immutable structural delta. This fixture does not issue
//! FieldIDs, authorize DDL, create a catalog generation, or mutate rows.
#![forbid(unsafe_code)]

use crate::{FieldDeclaration, FieldId, SchemaId};
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_types::DeclaredType;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Class {
    Identity,
    MetadataRename,
    RelationalNullableReadDefault,
    RequiresSeparateTransition,
}
#[derive(Clone, Copy)]
pub struct Field<'s> {
    pub id: FieldId,
    pub declaration: FieldDeclaration<'s>,
    pub default_digest: Option<[u8; 32]>,
}
#[derive(Clone, Copy)]
pub struct Descriptor<'s> {
    pub schema: SchemaId,
    pub relation: [u8; 16],
    pub epoch: u64,
    pub constraints: [u8; 32],
    pub comparator: [u8; 32],
    pub fields: &'s [Field<'s>],
}
#[derive(Clone, Copy)]
pub struct Alias<'s> {
    pub name: &'s str,
    pub id: FieldId,
    pub declared: DeclaredType,
}
#[derive(Clone, Copy)]
pub struct Projection<'s> {
    pub id: FieldId,
    pub declared: DeclaredType,
    pub legacy_name: Option<&'s str>,
    pub alias: Option<Alias<'s>>,
    pub target_ordinal: usize,
}
#[derive(Clone, Copy)]
pub struct Consumer<'s> {
    pub identity: [u8; 16],
    pub version: u64,
    pub projection: &'s [Projection<'s>],
}
#[derive(Clone, Copy)]
pub struct Scope {
    pub scope: [u8; 16],
    pub expected_scope: [u8; 16],
    pub expected_epoch: u64,
    pub profile_admitted: bool,
    pub roster_complete: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Delta {
    Retained { field: FieldId, old_ordinal: usize },
    Added { field: FieldId },
}
pub struct Classified<'s, 'a> {
    pub(crate) scope: Scope,
    pub(crate) old: Descriptor<'s>,
    pub(crate) new: Descriptor<'s>,
    pub(crate) consumers: &'s [Consumer<'s>],
    pub(crate) class: Class,
    pub(crate) target: ChargedBuffer<'a, Vec<Delta>>,
    pub(crate) removed: ChargedBuffer<'a, Vec<FieldId>>,
}
impl<'s, 'a> Classified<'s, 'a> {
    pub fn class(&self) -> Class {
        self.class
    }
    pub fn target(&self) -> &[Delta] {
        self.target.as_slice()
    }
    pub fn removed(&self) -> &[FieldId] {
        self.removed.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        let a = self.target.release_checked();
        let b = self.removed.release_checked();
        a.and(b)
    }
}
pub(crate) fn stop(c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Validation,
        ))
    } else {
        Ok(())
    }
}
fn unit(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    stop(c)?;
    g.consume_work(1)
}
pub(crate) fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
fn find(
    fields: &[Field<'_>],
    id: FieldId,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<Option<usize>> {
    for (i, f) in fields.iter().enumerate() {
        unit(g, c)?;
        if f.id == id {
            return Ok(Some(i));
        }
    }
    Ok(None)
}
fn names(a: &str, b: &str, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<bool> {
    stop(c)?;
    crate::validation::names_equal(a, b, g)
}
fn validate(d: Descriptor<'_>, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<FieldId> {
    if d.relation == [0; 16] || d.fields.is_empty() {
        return Err(crate::invalid());
    }
    let mut primary = None;
    for (i, f) in d.fields.iter().enumerate() {
        unit(g, c)?;
        crate::validation::validate_field_name(f.declaration.name(), g)?;
        let _ = f.declaration.project(f.id)?;
        for prior in &d.fields[..i] {
            unit(g, c)?;
            if f.id == prior.id || names(f.declaration.name(), prior.declaration.name(), g, c)? {
                return Err(crate::invalid());
            }
        }
        if f.declaration.primary() && primary.replace(f.id).is_some() {
            return Err(crate::invalid());
        }
    }
    primary.ok_or_else(crate::invalid)
}
fn precharge_input(
    old: Descriptor<'_>,
    new: Descriptor<'_>,
    consumers: &[Consumer<'_>],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    let mut extent = 0u64;
    let mut add = |s: &str| -> Result<()> {
        extent = extent
            .checked_add(crate::units(s.len())?)
            .ok_or_else(exhausted)?;
        Ok(())
    };
    for f in old.fields.iter().chain(new.fields) {
        unit(g, c)?;
        add(f.declaration.name())?;
    }
    for consumer in consumers {
        unit(g, c)?;
        for p in consumer.projection {
            unit(g, c)?;
            if let Some(s) = p.legacy_name {
                add(s)?
            }
            if let Some(a) = p.alias {
                add(a.name)?
            }
        }
    }
    g.check_input_bytes(extent)
}
fn dependencies(
    old: Descriptor<'_>,
    new: Descriptor<'_>,
    roster: &[Consumer<'_>],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    for (i, consumer) in roster.iter().enumerate() {
        unit(g, c)?;
        if consumer.identity == [0; 16] || consumer.version == 0 {
            return Err(crate::invalid());
        }
        for prior in &roster[..i] {
            unit(g, c)?;
            if prior.identity == consumer.identity {
                return Err(crate::invalid());
            }
        }
        for (j, p) in consumer.projection.iter().enumerate() {
            unit(g, c)?;
            for prior in &consumer.projection[..j] {
                unit(g, c)?;
                if prior.id == p.id {
                    return Err(crate::invalid());
                }
            }
            let oi = find(old.fields, p.id, g, c)?.ok_or_else(crate::denied)?;
            let ni = find(new.fields, p.id, g, c)?.ok_or_else(crate::denied)?;
            let o = old.fields[oi].declaration;
            let n = new.fields[ni].declaration;
            if ni != p.target_ordinal || o.declared() != p.declared || n.declared() != p.declared {
                return Err(crate::denied());
            }
            if let Some(legacy) = p.legacy_name {
                crate::validation::validate_field_name(legacy, g)?;
                if !names(legacy, o.name(), g, c)? {
                    return Err(crate::denied());
                }
                if !names(o.name(), n.name(), g, c)? {
                    let alias = p.alias.ok_or_else(crate::denied)?;
                    if alias.id != p.id
                        || alias.declared != p.declared
                        || !names(alias.name, legacy, g, c)?
                    {
                        return Err(crate::denied());
                    }
                } else if let Some(alias) = p.alias {
                    if alias.id != p.id
                        || alias.declared != p.declared
                        || !names(alias.name, legacy, g, c)?
                    {
                        return Err(crate::denied());
                    }
                }
            } else if p.alias.is_some() {
                return Err(crate::invalid());
            }
        }
    }
    Ok(())
}
pub fn classify<'s, 'a>(
    scope: Scope,
    old: Descriptor<'s>,
    new: Descriptor<'s>,
    consumers: &'s [Consumer<'s>],
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<Classified<'s, 'a>> {
    stop(cancel)?;
    if !scope.profile_admitted
        || !scope.roster_complete
        || scope.scope == [0; 16]
        || scope.scope != scope.expected_scope
        || old.epoch != scope.expected_epoch
        || new.epoch != scope.expected_epoch
        || old.relation != new.relation
    {
        return Err(crate::denied());
    }
    precharge_input(old, new, consumers, g, cancel)?;
    let op = validate(old, g, cancel)?;
    let np = validate(new, g, cancel)?;
    dependencies(old, new, consumers, g, cancel)?;
    let mut class =
        if op != np || old.constraints != new.constraints || old.comparator != new.comparator {
            Class::RequiresSeparateTransition
        } else {
            Class::Identity
        };
    let target_extent = crate::units(new.fields.len())?;
    let removed_extent = crate::units(old.fields.len())?;
    let mut target = g.try_retained_vector(target_extent)?;
    let mut removed = match g.try_retained_vector(removed_extent) {
        Ok(v) => v,
        Err(e) => {
            target.release_checked()?;
            return Err(e);
        }
    };
    let build = (|| {
        for (i, f) in new.fields.iter().enumerate() {
            unit(g, cancel)?;
            let delta = match find(old.fields, f.id, g, cancel)? {
                Some(ordinal) => {
                    let prior = old.fields[ordinal];
                    let p = prior.declaration;
                    let n = f.declaration;
                    if p.declared() != n.declared()
                        || p.nullable() != n.nullable()
                        || p.primary() != n.primary()
                        || prior.default_digest != f.default_digest
                    {
                        class = Class::RequiresSeparateTransition
                    } else if !names(p.name(), n.name(), g, cancel)? || ordinal != i {
                        class = class.max(Class::MetadataRename)
                    }
                    Delta::Retained {
                        field: f.id,
                        old_ordinal: ordinal,
                    }
                }
                None => {
                    class = class.max(
                        if f.declaration.nullable()
                            && !f.declaration.primary()
                            && f.default_digest.is_none()
                        {
                            Class::RelationalNullableReadDefault
                        } else {
                            Class::RequiresSeparateTransition
                        },
                    );
                    Delta::Added { field: f.id }
                }
            };
            target.try_push_owned(delta).map_err(|_| exhausted())?;
        }
        for f in old.fields {
            unit(g, cancel)?;
            if find(new.fields, f.id, g, cancel)?.is_none() {
                class = Class::RequiresSeparateTransition;
                removed.try_push_owned(f.id).map_err(|_| exhausted())?;
            }
        }
        stop(cancel)
    })();
    if let Err(e) = build {
        let a = target.release_checked();
        let b = removed.release_checked();
        a.and(b)?;
        return Err(e);
    }
    Ok(Classified {
        scope,
        old,
        new,
        consumers,
        class,
        target,
        removed,
    })
}
