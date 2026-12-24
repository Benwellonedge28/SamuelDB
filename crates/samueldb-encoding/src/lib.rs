//! Canonical CV1 typed scalar and descriptor-bound row frames for local G1-V.
//! No generic map/sequence, F1 checksum, protected format or external interchange.
#![forbid(unsafe_code)]

#[cfg(any(
    feature = "g1-v",
    feature = "d1c-id1",
    feature = "cv1-hello-map0-reference"
))]
mod canonical;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod compatibility;
#[cfg(any(
    feature = "g1-v",
    feature = "d1c-id1",
    feature = "cv1-hello-map0-reference"
))]
mod composite_encoding;
#[cfg(any(
    feature = "g1-v",
    feature = "d1c-id1",
    feature = "cv1-hello-map0-reference"
))]
mod decoder;
#[cfg(any(
    feature = "g1-v",
    feature = "d1c-id1",
    feature = "cv1-hello-map0-reference"
))]
mod encoder;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod format_version;
#[cfg(any(
    feature = "g1-v",
    feature = "d1c-id1",
    feature = "cv1-hello-map0-reference"
))]
mod numeric_encoding;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod type_encoding;
#[cfg(any(
    feature = "g1-v",
    feature = "d1c-id1",
    feature = "cv1-hello-map0-reference"
))]
mod validation;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use decoder::{Decoded, G1vTypedDecoder};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use encoder::{BoundG1vEncoder, G1vTypedEncoder};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use compatibility::check_directional;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use format_version::{CodecRequest, Direction, SelectedFormat};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use validation::{admit, admit_with_checkpoint, AdmittedCodec, ScopeStatus};

#[cfg(feature = "cv1-map-local1")]
mod interchange;
#[cfg(feature = "cv1-map-local1")]
pub use interchange::{
    stage_exact_map, Comparator, FieldDeclaration, FieldInput, FramePresence, Inventory,
    MapRequest, StagedMap, TransferField,
};

#[cfg(any(
    feature = "d1c-id1",
    feature = "ap1-s1-stored-digest",
    feature = "p1r1-frame-digest0"
))]
mod checksum;
#[cfg(feature = "d1c-id1")]
pub use checksum::{
    crc32c, encode_f1_frame, encode_f1_header, structural_digest, verify_f1_frame,
    verify_f1_header, DigestPurpose, F1Frame, F1Header, FileKind,
};

#[cfg(feature = "d1c-id1")]
pub use canonical::{
    decode_cv1_u64, encode_cv1_bool, encode_cv1_null, encode_cv1_sequence, encode_cv1_u64,
    encode_d1c_create_request, encode_d1c_descriptor, Cv1Sequence, D1cDescriptorShape, D1cField,
};
#[cfg(feature = "d1c-id1")]
pub use canonical::{
    encode_cv1_atom, verify_cv1_atom, verify_cv1_bytes, verify_cv1_text, verify_d1c_descriptor,
};

#[cfg(feature = "d1c-id1")]
pub use canonical::{
    decode_d1c_create_request, decode_d1c_descriptor, validate_d1c_key, validate_d1c_record,
    D1cCreateRequest, D1cDecodedShape, D1cDescriptorView, D1cFields,
};

#[cfg(feature = "d1c-id1")]
pub use canonical::{
    decode_d1c_write_request, encode_d1c_write_request, D1cObjectDescriptor, D1cRowEffect,
    D1cRowMutation, D1cRowMutations, D1cWriteRequest,
};

#[cfg(feature = "d1c-id1")]
pub use canonical::{
    decode_d1c_key, decode_d1c_kv_value, decode_d1c_row, encode_d1c_key, encode_d1c_kv_value,
    encode_d1c_row, D1cDecodedField, D1cDecodedRow, D1cTypedField,
};

#[cfg(all(
    feature = "cv1-hello-map0-reference",
    any(feature = "g1-v", feature = "d1c-id1", feature = "cv1-map-local1")
))]
compile_error!("Select HELLO-MAP0 independently");
#[cfg(feature = "cv1-hello-map0-reference")]
pub use composite_encoding::{
    MetadataAtom, MetadataField, MetadataFields, MetadataItems, MetadataKind, MetadataMapView,
    MetadataSequence, MetadataValue,
};
#[cfg(feature = "cv1-hello-map0-reference")]
pub use decoder::decode_hello_map;
#[cfg(feature = "cv1-hello-map0-reference")]
pub use encoder::{prepare_hello_map, MetadataWriteField, MetadataWriteValue, PreparedMetadataMap};

#[cfg(feature = "ap1-s1-stored-digest")]
pub use checksum::StoredByteDigest;
#[cfg(all(
    feature = "ap1-s1-stored-digest",
    any(
        feature = "g1-v",
        feature = "d1c-id1",
        feature = "cv1-map-local1",
        feature = "cv1-hello-map0-reference"
    )
))]
compile_error!("Select AP1-S1 independently");

#[cfg(feature = "p1r1-frame-digest0")]
pub use checksum::{p1r1_frame_crc, p1r1_header_crc, p1r1_header_sha};
#[cfg(all(
    feature = "p1r1-frame-digest0",
    any(
        feature = "g1-v",
        feature = "d1c-id1",
        feature = "cv1-map-local1",
        feature = "cv1-hello-map0-reference",
        feature = "ap1-s1-stored-digest"
    )
))]
compile_error!("Select P1R1 structural digest independently");
