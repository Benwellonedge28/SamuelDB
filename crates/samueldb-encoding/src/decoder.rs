//! Strict bounded exact single-frame CV1. No cursor beyond caller extent,
//! fabricated field identity, repair or scalar/row fallback.

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::canonical::{parse_exact, FrameRole};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::composite_encoding::decode_row_payload;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::encoder::check_depth;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::format_version::{CodecRequest, Direction};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::type_encoding::{decode_scalar, scalar_role};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::validation::AdmittedCodec;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_error::Result;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_resource::RequestGrant;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_types::{Record, RecordLayout, TypeDescriptor, Value};

/// Inert exact whole-frame evidence with a complete owned typed value.
/// Neither value nor length constitutes proof of permission/transaction.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub struct Decoded<T> {
    value: T,
    consumed: usize,
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
impl<T> Decoded<T> {
    pub const fn value(&self) -> &T {
        &self.value
    }
    pub const fn consumed(&self) -> usize {
        self.consumed
    }
    pub fn into_value(self) -> T {
        self.value
    }
}

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub struct G1vTypedDecoder;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
impl G1vTypedDecoder {
    pub fn decode_scalar<'a>(
        admission: &AdmittedCodec,
        descriptor: TypeDescriptor,
        input: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<Decoded<Value<'a>>> {
        admission.require(CodecRequest::G1vScalar, Direction::Decode)?;
        let frame = parse_exact(input, scalar_role(descriptor), grant)?;
        check_depth(grant, tag_depth(frame.tag))?;
        let value = decode_scalar(frame, descriptor, grant)?;
        Ok(Decoded {
            value,
            consumed: input.len(),
        })
    }

    pub fn decode_row<'p, 'a>(
        admission: &AdmittedCodec,
        layout: &RecordLayout<'p, 'a, '_>,
        key: &Value<'_>,
        input: &[u8],
        grant: &mut RequestGrant<'a>,
    ) -> Result<Decoded<Record<'p, 'a>>> {
        admission.require(CodecRequest::G1vDescriptorRow, Direction::Decode)?;
        // A descriptor's own immutable primary role is independent of wire.
        samueldb_types::validate_key(layout.key_descriptor()?, key)?;
        let frame = parse_exact(input, FrameRole::Row, grant)?;
        check_depth(grant, 1)?;
        let value = decode_row_payload(frame.payload, layout, key, grant)?;
        Ok(Decoded {
            value,
            consumed: input.len(),
        })
    }
}

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn tag_depth(tag: u8) -> u64 {
    if matches!(tag, 4 | 5) {
        2
    } else {
        1
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
#[path = "../../../fuzz/fuzz_targets/schema_parse.rs"]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod schema_parse;

#[cfg(feature = "cv1-hello-map0-reference")]
pub fn decode_hello_map<'b>(
    payload: &'b [u8],
    g: &mut samueldb_resource::RequestGrant<'_>,
) -> samueldb_error::Result<crate::MetadataMapView<'b>> {
    crate::MetadataMapView::decode(payload, g)
}
