//! Selected G1-V volatile physical storage seam. No durable profiles, model
//! policy, provider initialization, canonical value implementation or receipts.
#![forbid(unsafe_code)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod batch;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod capability;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod config;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod engine;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod error;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod instance;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod iterator;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod transaction;
#[cfg(feature = "g1-v")]
pub use batch::{PhysicalMember, PhysicalMemberShape, PreparedRootBuilder, PreparedRootPayload};
#[cfg(feature = "g1-v")]
pub use capability::{StorageCapability, VolatileCapabilities};
#[cfg(feature = "g1-v")]
pub use config::VolatileConfig;
#[cfg(feature = "g1-v")]
pub use engine::VolatileStorePort;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use error::{ErrorCode, G1vError, Result};
#[cfg(feature = "g1-v")]
pub use instance::MemberAccessScope;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use iterator::{admit_page_capacity, CheckedExtent, CheckedMemberCount, MemberOrdinal};
#[cfg(feature = "g1-v")]
pub use samueldb_encoding::{
    admit, admit_with_checkpoint, AdmittedCodec, BoundG1vEncoder, CodecRequest, Decoded, Direction,
    G1vTypedDecoder, G1vTypedEncoder, ScopeStatus,
};
#[cfg(feature = "g1-v")]
pub use transaction::InstalledRootEvidence;

#[cfg(feature = "d1c-id1")]
mod media_profile;
#[cfg(feature = "d1c-id1")]
pub use batch::PreparedPhysicalWrite;
#[cfg(feature = "d1c-id1")]
pub use capability::{MediaFacts, MediaReview, MediaTuple};
#[cfg(feature = "d1c-id1")]
pub use config::DurableConfig;
#[cfg(feature = "d1c-id1")]
pub use engine::{barrier_checked, reconcile_stage, submit_checked, DurableStorePort};
#[cfg(feature = "d1c-id1")]
pub use instance::{ObjectExtent, PhysicalBinding};
#[cfg(feature = "d1c-id1")]
pub use media_profile::{BarrierFact, NamespaceFact, Reachability, ReopenedMaterialization};
#[cfg(feature = "d1c-id1")]
pub use samueldb_encoding::{
    crc32c, encode_f1_frame, encode_f1_header, structural_digest, verify_f1_frame,
    verify_f1_header, DigestPurpose, F1Frame, F1Header, FileKind,
};
#[cfg(feature = "d1c-id1")]
pub use transaction::{PhysicalProgress, PhysicalStage, StageObservation};

#[cfg(feature = "d1c-id1")]
pub use samueldb_core::{
    context::{DurableAttempt, DurableOpenPermit, DurablePhase, DurableScope, OriginalOperation},
    database_id::{DurableIdentity, HostRootIdentity, InstanceIdentity, StoreId},
};
#[cfg(feature = "d1c-id1")]
pub use samueldb_encoding::{
    decode_cv1_u64, encode_cv1_bool, encode_cv1_null, encode_cv1_sequence, encode_cv1_u64,
    encode_d1c_create_request, encode_d1c_descriptor, Cv1Sequence, D1cDescriptorShape, D1cField,
};
#[cfg(feature = "d1c-id1")]
pub use samueldb_encoding::{
    encode_cv1_atom, verify_cv1_atom, verify_cv1_bytes, verify_cv1_text, verify_d1c_descriptor,
};

#[cfg(feature = "d1c-id1")]
pub use samueldb_encoding::{
    decode_d1c_create_request, decode_d1c_descriptor, validate_d1c_key, validate_d1c_record,
    D1cCreateRequest, D1cDecodedShape, D1cDescriptorView, D1cFields,
};

#[cfg(feature = "d1c-id1")]
pub use samueldb_encoding::{
    decode_d1c_write_request, encode_d1c_write_request, D1cObjectDescriptor, D1cRowEffect,
    D1cRowMutation, D1cRowMutations, D1cWriteRequest,
};

#[cfg(feature = "d1c-id1")]
pub use samueldb_encoding::{
    decode_d1c_key, decode_d1c_kv_value, decode_d1c_row, encode_d1c_key, encode_d1c_kv_value,
    encode_d1c_row, D1cDecodedField, D1cDecodedRow, D1cTypedField,
};

#[cfg(feature = "history-point-fixture")]
pub use engine::{
    HistoricalFixtureBinding, HistoricalFixtureCompletion, HistoricalFixtureOrigin,
    HistoricalPointFactFixture, HistoricalReadFixture, HistoryDescriptorFixture,
    HistoryDescriptorInput, HistoryPointInput, HistoryPointKind, HistoryReportedPoint,
};

#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub use samueldb_core::HistoryFixtureRetentionRelease;

#[cfg(feature = "relocation-authority-fixture")]
pub use samueldb_core::{
    RelocationEndpoint, RelocationPhase, RelocationRecord, RelocationRoot, RelocationStore,
    RelocationWriter,
};

#[cfg(feature = "private-staging-dispatch-fixture")]
pub use samueldb_core::{
    PrivateDispatchPermit, PrivateDispatchPhase, PrivateStageCommitCoordinates,
};

#[cfg(feature = "private-staging-row-recovery-fixture")]
pub use samueldb_core::{
    PrivateDispatchCommitCoordinates, PrivatePostStagePermit, PrivatePostStagePhase,
};

#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub use samueldb_core::PrivatePlanDispositionPermit;

#[cfg(feature = "private-staging-next-owner-fixture")]
pub use samueldb_core::PrivateNextOwnerPermit;

#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub use samueldb_core::{PrivateNextDispatchPermit, PrivateNextDispatchPhase};
