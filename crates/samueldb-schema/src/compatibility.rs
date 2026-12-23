//! G1-V immutable compatibility only. Equal visible shape is insufficient:
//! require exact layout identity and ordered field-role agreement.

use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::RecordLayout;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SchemaOperation {
    CreateRelation,
    CreateKv,
    ReadExisting,
    Alter,
    Drop,
    Migrate,
}

pub fn require_operation(op: SchemaOperation) -> Result<()> {
    match op {
        SchemaOperation::CreateRelation
        | SchemaOperation::CreateKv
        | SchemaOperation::ReadExisting => Ok(()),
        _ => Err(crate::unsupported()),
    }
}

/// Structural layout agreement only within the same owner-projected context
/// and original cut. No evolution, alias resolution, default or conversion.
pub fn require_compatible_layout<'a>(
    original: &RecordLayout<'_, 'a, '_>,
    candidate: &RecordLayout<'_, 'a, '_>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    if !original.identity().same_layout(candidate.identity()) {
        return Err(crate::denied());
    }
    if original.fields().len() != candidate.fields().len() {
        return Err(crate::invalid());
    }
    for (a, b) in original.fields().iter().zip(candidate.fields()) {
        grant.consume_work(1)?;
        if a != b {
            return Err(crate::invalid());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    #[test]
    fn create_read_only_and_no_evolution() {
        for op in [
            SchemaOperation::CreateRelation,
            SchemaOperation::CreateKv,
            SchemaOperation::ReadExisting,
        ] {
            assert!(require_operation(op).is_ok());
        }
        for op in [
            SchemaOperation::Alter,
            SchemaOperation::Drop,
            SchemaOperation::Migrate,
        ] {
            assert_eq!(
                require_operation(op).unwrap_err().code(),
                ErrorCode::Unsupported
            );
        }
    }
}
