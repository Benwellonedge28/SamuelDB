//! Sole descriptor-bound row Sequence shape in G1-V.
//! Stable field roles derive only from caller-authenticated descriptor;
//! Sequence is ordered complete slots, not a generic nested value or map.

use crate::canonical::{parse_prefix, write_header, FrameRole};
use crate::decoder::tag_depth;
use crate::encoder::{check_depth, invalid, overflow, value_depth};
use crate::type_encoding::{decode_scalar, scalar_frame_len, scalar_role, write_scalar};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::{
    FieldRole, FieldValue, FieldValues, Record, RecordLayout, TypeDescriptor, TypeRole, Value,
};

pub(crate) fn row_payload_len(row: &Record<'_, '_>, grant: &mut RequestGrant<'_>) -> Result<usize> {
    let mut extent = 0usize;
    for field in row.fields() {
        grant.consume_work(1)?;
        check_depth(grant, 1 + value_depth(field.value()))?;
        extent = extent
            .checked_add(scalar_frame_len(field.value(), grant)?)
            .ok_or_else(overflow)?;
    }
    Ok(extent)
}

pub(crate) fn write_row(
    row: &Record<'_, '_>,
    payload: usize,
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    write_header(8, payload, out, grant)?;
    for field in row.fields() {
        grant.consume_work(1)?;
        write_scalar(field.value(), out, grant)?;
    }
    Ok(())
}

/// Prove all declared child frame extents and exact parent consumption before
/// deciding the known depth requirement. No child body is inspected here.
fn preflight_row_frames(
    mut payload: &[u8],
    roles: impl IntoIterator<Item = Result<FrameRole>>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    let mut depth = 1;
    for role in roles {
        grant.consume_work(1)?;
        let (frame, n) = parse_prefix(payload, role?, grant)?;
        depth = depth.max(1 + tag_depth(frame.tag));
        payload = payload.get(n..).ok_or_else(invalid)?;
    }
    if !payload.is_empty() {
        return Err(invalid());
    }
    check_depth(grant, depth)
}

pub(crate) fn decode_row_payload<'p, 'a>(
    mut payload: &[u8],
    layout: &RecordLayout<'p, 'a, '_>,
    key: &Value<'_>,
    grant: &mut RequestGrant<'a>,
) -> Result<Record<'p, 'a>> {
    let roles = layout.fields().iter().map(|spec| {
        TypeDescriptor::bind(
            layout.identity().context(),
            spec.declared(),
            TypeRole::Field {
                nullable: spec.nullable(),
            },
        )
        .map(scalar_role)
    });
    preflight_row_frames(payload, roles, grant)?;
    let count = u64::try_from(layout.fields().len()).map_err(|_| overflow())?;
    let mut cells = FieldValues::with_capacity(count, grant)?;
    for spec in layout.fields() {
        grant.consume_work(1)?;
        let desc = TypeDescriptor::bind(
            layout.identity().context(),
            spec.declared(),
            TypeRole::Field {
                nullable: spec.nullable(),
            },
        )?;
        let (frame, n) = parse_prefix(payload, scalar_role(desc), grant)?;
        let value = decode_scalar(frame, desc, grant)?;
        let role = FieldRole::projected(layout.identity(), spec.field_id())?;
        cells.push(FieldValue::new(role, value))?;
        payload = payload.get(n..).ok_or_else(invalid)?;
    }
    if !payload.is_empty() {
        return Err(invalid());
    }
    Record::checked(layout, cells, key, grant)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn run(payload: &[u8], depth: u64, roles: &[FrameRole]) -> Result<()> {
        let bounds = Quantities::ZERO
            .with(Dimension::InputBytes, 32)
            .with(Dimension::NestingDepth, depth)
            .with(Dimension::WorkUnits, 128);
        let owner = ResourceLedger::new(bounds);
        let mut grant = owner.admit(Estimate::known(bounds)).unwrap();
        preflight_row_frames(payload, roles.iter().copied().map(Ok), &mut grant)
    }
    #[test]
    fn exact_row_shape_precedes_depth_materialization() {
        // Independent two-slot Integer+Boolean row body.
        let roles = [FrameRole::Exact(3), FrameRole::Bool { nullable: false }];
        let valid = [3, 1, 0, 2, 0];
        assert!(run(&valid, 2, &roles).is_ok());
        assert_eq!(
            run(&valid, 1, &roles).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            run(&valid[..3], 1, &roles).unwrap_err().code(),
            ErrorCode::InvalidValue
        );
        assert_eq!(
            run(&[3, 1, 0, 2, 0, 0, 0], 1, &roles).unwrap_err().code(),
            ErrorCode::InvalidValue
        );
        // Wrong tag remains a structural error, not a declared type coercion.
        assert_eq!(
            run(&[3, 1, 0, 6, 0], 1, &roles).unwrap_err().code(),
            ErrorCode::InvalidValue
        );
    }
}
