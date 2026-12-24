//! Sole descriptor-bound row Sequence shape in G1-V.
//! Stable field roles derive only from caller-authenticated descriptor;
//! Sequence is ordered complete slots, not a generic nested value or map.

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::canonical::{parse_prefix, write_header, FrameRole};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::decoder::tag_depth;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::encoder::{check_depth, invalid, overflow, value_depth};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::type_encoding::{decode_scalar, scalar_frame_len, scalar_role, write_scalar};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_error::Result;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_types::{
    FieldRole, FieldValue, FieldValues, Record, RecordLayout, TypeDescriptor, TypeRole, Value,
};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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

#[cfg(feature = "cv1-hello-map0-reference")]
mod hello {
    use crate::{
        canonical::{invalid, parse_exact, parse_prefix, Frame, FrameRole},
        numeric_encoding::metadata_uint,
        validation::{hello_key_order, hello_text, hello_units},
    };
    use samueldb_error::Result;
    use samueldb_resource::RequestGrant;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MetadataKind {
        UInt,
        Text,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MetadataAtom<'b> {
        UInt(u32),
        Text(&'b str),
    }
    impl MetadataAtom<'_> {
        fn kind(self) -> MetadataKind {
            match self {
                Self::UInt(_) => MetadataKind::UInt,
                Self::Text(_) => MetadataKind::Text,
            }
        }
    }
    fn atom<'b>(f: Frame<'b>, g: &mut RequestGrant<'_>) -> Result<MetadataAtom<'b>> {
        match f.tag {
            3 => Ok(MetadataAtom::UInt(metadata_uint(f.payload, g)?)),
            6 => Ok(MetadataAtom::Text(hello_text(f.payload, g)?)),
            _ => Err(invalid()),
        }
    }
    #[derive(Clone, Copy, Debug)]
    pub struct MetadataSequence<'b> {
        original: &'b [u8],
        kind: Option<MetadataKind>,
    }
    impl<'b> MetadataSequence<'b> {
        pub fn kind(&self) -> Option<MetadataKind> {
            self.kind
        }
        pub fn items(&self) -> MetadataItems<'b> {
            MetadataItems {
                rest: self.original,
                kind: self.kind,
            }
        }
    }
    pub struct MetadataItems<'b> {
        rest: &'b [u8],
        kind: Option<MetadataKind>,
    }
    impl<'b> MetadataItems<'b> {
        #[allow(clippy::should_implement_trait)]
        pub fn next(&mut self, g: &mut RequestGrant<'_>) -> Result<Option<MetadataAtom<'b>>> {
            g.check_input_bytes(hello_units(self.rest.len())?)?;
            g.consume_work(1)?;
            if self.rest.is_empty() {
                return Ok(None);
            }
            let (f, n) = parse_prefix(self.rest, FrameRole::Hello(None), g)?;
            let a = atom(f, g)?;
            if let Some(expected) = self.kind {
                if expected != a.kind() {
                    return Err(invalid());
                }
            }
            self.kind = Some(a.kind());
            self.rest = &self.rest[n..];
            Ok(Some(a))
        }
    }
    #[derive(Clone, Copy, Debug)]
    pub enum MetadataValue<'b> {
        UInt(u32),
        Text(&'b str),
        Sequence(MetadataSequence<'b>),
    }
    fn value<'b>(f: Frame<'b>, g: &mut RequestGrant<'_>) -> Result<MetadataValue<'b>> {
        if f.tag == 8 {
            let mut it = MetadataItems {
                rest: f.payload,
                kind: None,
            };
            while it.next(g)?.is_some() {}
            return Ok(MetadataValue::Sequence(MetadataSequence {
                original: f.payload,
                kind: it.kind,
            }));
        }
        match atom(f, g)? {
            MetadataAtom::Text(v) => Ok(MetadataValue::Text(v)),
            MetadataAtom::UInt(v) => Ok(MetadataValue::UInt(v)),
        }
    }
    #[derive(Clone, Copy, Debug)]
    pub struct MetadataField<'b> {
        pub key: &'b str,
        pub value: MetadataValue<'b>,
    }
    #[derive(Debug)]
    pub struct MetadataMapView<'b> {
        original: &'b [u8],
    }
    impl<'b> MetadataMapView<'b> {
        pub(crate) fn decode(bytes: &'b [u8], g: &mut RequestGrant<'_>) -> Result<Self> {
            g.check_input_bytes(hello_units(bytes.len())?)?;
            let f = parse_exact(bytes, FrameRole::Hello(Some(9)), g)?;
            let v = Self {
                original: f.payload,
            };
            let mut fields = v.fields();
            while fields.next(g)?.is_some() {}
            Ok(v)
        }
        pub fn fields(&self) -> MetadataFields<'b> {
            MetadataFields {
                rest: self.original,
                previous: None,
            }
        }
    }
    pub struct MetadataFields<'b> {
        rest: &'b [u8],
        previous: Option<&'b str>,
    }
    impl<'b> MetadataFields<'b> {
        #[allow(clippy::should_implement_trait)]
        pub fn next(&mut self, g: &mut RequestGrant<'_>) -> Result<Option<MetadataField<'b>>> {
            g.check_input_bytes(hello_units(self.rest.len())?)?;
            g.consume_work(1)?;
            if self.rest.is_empty() {
                return Ok(None);
            }
            let (k, n) = parse_prefix(self.rest, FrameRole::Hello(Some(6)), g)?;
            let key = hello_text(k.payload, g)?;
            hello_key_order(self.previous, key, g)?;
            let remaining = &self.rest[n..];
            let (f, m) = parse_prefix(remaining, FrameRole::Hello(None), g)?;
            let value = value(f, g)?;
            self.rest = &remaining[m..];
            self.previous = Some(key);
            Ok(Some(MetadataField { key, value }))
        }
    }
}
#[cfg(feature = "cv1-hello-map0-reference")]
pub use hello::{
    MetadataAtom, MetadataField, MetadataFields, MetadataItems, MetadataKind, MetadataMapView,
    MetadataSequence, MetadataValue,
};
