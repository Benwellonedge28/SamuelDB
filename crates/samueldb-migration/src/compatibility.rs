//! Exact synthetic schema and scope eligibility, not a real schema authority.
use crate::{error, invalid, ErrorCode, Result, Work};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SchemaIdentity {
    pub id: u64,
    pub generation: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Context {
    pub fixture: u64,
    pub source: SchemaIdentity,
    pub target: SchemaIdentity,
    pub authorized: bool,
    pub complete: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldDomain {
    NullableI128,
    Unsupported,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Field {
    pub id: u64,
    pub domain: FieldDomain,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MappingEntry {
    pub source: u64,
    pub target: u64,
}
pub struct Fixture<'b> {
    pub observed: Context,
    pub source_fields: &'b [Field],
    pub target_fields: &'b [Field],
    pub expected_source_ids: &'b [u64],
    pub expected_target_ids: &'b [u64],
    pub mapping: &'b [MappingEntry],
    pub rows: &'b [u64],
    pub values: &'b [Option<i128>],
}
pub(crate) fn schema(fields: &[Field], expected: &[u64], w: &mut Work<'_>) -> Result<()> {
    if fields.is_empty() || fields.len() != expected.len() {
        return Err(invalid());
    }
    for (i, (f, e)) in fields.iter().zip(expected).enumerate() {
        w.step()?;
        if f.id == 0 || f.id != *e {
            return Err(invalid());
        }
        for prior in fields.get(..i).ok_or_else(invalid)? {
            w.step()?;
            if prior.id == f.id {
                return Err(invalid());
            }
        }
    }
    for f in fields {
        w.step()?;
        if f.domain != FieldDomain::NullableI128 {
            return Err(error(ErrorCode::Unsupported));
        }
    }
    Ok(())
}
pub(crate) fn eligible(f: &Fixture<'_>, expected: Context, w: &mut Work<'_>) -> Result<()> {
    w.step()?;
    if !expected.authorized || !f.observed.authorized {
        return Err(error(ErrorCode::Denied));
    }
    if !expected.complete
        || !f.observed.complete
        || expected != f.observed
        || expected.fixture == 0
        || expected.source.id == 0
        || expected.target.id == 0
    {
        return Err(error(ErrorCode::Unavailable));
    }
    schema(f.source_fields, f.expected_source_ids, w)?;
    schema(f.target_fields, f.expected_target_ids, w)?;
    if f.source_fields.len() != f.target_fields.len() || f.mapping.len() != f.source_fields.len() {
        return Err(invalid());
    }
    Ok(())
}
