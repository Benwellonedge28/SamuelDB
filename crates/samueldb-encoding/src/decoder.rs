//! Strict bounded exact single-frame CV1. No cursor beyond caller extent,
//! fabricated field identity, repair or scalar/row fallback.

use crate::canonical::{parse_exact, FrameRole};
use crate::composite_encoding::decode_row_payload;
use crate::encoder::check_depth;
use crate::format_version::{CodecRequest, Direction};
use crate::type_encoding::{decode_scalar, scalar_role};
use crate::validation::AdmittedCodec;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use samueldb_types::{Record, RecordLayout, TypeDescriptor, Value};

/// Inert exact whole-frame evidence with a complete owned typed value.
/// Neither value nor length constitutes proof of permission/transaction.
pub struct Decoded<T> {
    value: T,
    consumed: usize,
}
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

pub struct G1vTypedDecoder;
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

pub(crate) fn tag_depth(tag: u8) -> u64 {
    if matches!(tag, 4 | 5) {
        2
    } else {
        1
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
#[path = "../../../fuzz/fuzz_targets/schema_parse.rs"]
mod schema_parse;
