//! Selected inert media fixture descriptors and checked ranges only.
mod asset;
#[cfg(feature = "model-media-lineage1-fixture")]
mod derivation;
#[cfg(feature = "model-media-lineage1-fixture")]
mod extraction_result;
#[cfg(feature = "model-media-lineage1-fixture")]
mod review;
mod revision;
mod selector;
pub use asset::{validate_asset, Asset, CheckedAsset};
#[cfg(feature = "model-media-lineage1-fixture")]
pub use derivation::{derive_candidate, Derivation, DerivationInput};
#[cfg(feature = "model-media-lineage1-fixture")]
pub use extraction_result::{
    validate_extraction, Confidence, ConfidenceContext, Coverage, Extraction, ExtractionInput,
    Raster, Segment,
};
#[cfg(feature = "model-media-lineage1-fixture")]
pub use review::{review_candidate, ReviewBasis, ReviewCandidate, ReviewInput, ReviewState};
pub use revision::{CheckedRevision, Revision};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
pub use selector::{validate_range, CheckedRange, RangeInput};
pub type Id = [u8; 16];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub fixture: Id,
    pub provenance: Id,
    pub generation: u64,
}
fn valid(id: Id) -> bool {
    id != [0; 16]
}
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| crate::exhausted())
}
fn extent<T>(n: usize, g: &RequestGrant<'_>) -> Result<()> {
    g.check_input_bytes(
        units(n)?
            .checked_mul(units(core::mem::size_of::<T>())?)
            .ok_or_else(crate::exhausted)?,
    )
}
fn check(c: &core::sync::atomic::AtomicBool, g: &mut RequestGrant<'_>) -> Result<()> {
    if c.load(core::sync::atomic::Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
