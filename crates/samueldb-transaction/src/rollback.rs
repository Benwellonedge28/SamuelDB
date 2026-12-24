//! Private exact unpublished abort and disposal-only provider cleanup.
//! Consuming failure is fenced, never a known abort or restored writer.
#[cfg(feature = "g1-v")]
use samueldb_core::context::CleanupPermit;
#[cfg(feature = "g1-v")]
use samueldb_error::{G1vError, OperationPhase, Result};
#[cfg(feature = "g1-v")]
use samueldb_storage_api::VolatileStorePort;

/// Proven completed local volatile abort; no historical lookup or durable receipt.
/// ```compile_fail
/// use samueldb_transaction::AbortedVolatile;
/// let _ = AbortedVolatile { _private: () };
/// ```
#[derive(Debug)]
#[cfg(feature = "g1-v")]
pub struct AbortedVolatile {
    _private: (),
}
#[cfg(feature = "g1-v")]
pub(crate) fn release_writer<'a, S: VolatileStorePort<'a>>(
    store: &S,
    permit: &CleanupPermit<'_, 'a>,
    writer: S::Writer,
) -> Result<()> {
    store
        .release_writer(permit, writer)
        .map_err(|_| G1vError::unavailable_fence(OperationPhase::Cleanup))
}

/// Only called after transaction owner has proved private unpublished state,
/// checked original identity against cleanup permit, invalidated its overlay
/// and continuations. Storage owns exact token validation and physical detach.
/// No result is created until cleanup of prepared state and writer is proved.
#[cfg(feature = "g1-v")]
pub(crate) fn abort_unpublished<'a, S: VolatileStorePort<'a>>(
    store: &S,
    permit: &CleanupPermit<'_, 'a>,
    writer: S::Writer,
    prepared: Option<S::PreparedRoot>,
) -> Result<AbortedVolatile> {
    // Both exact consumed cleanup owners are drained even if the first fails;
    // the provider retains accounting for unresolved obligations.
    let discard = prepared.map_or(Ok(()), |prepared| {
        store.discard_prepared(permit, &writer, prepared)
    });
    let release = release_writer(store, permit, writer);
    discard
        .and(release)
        .map_err(|_| G1vError::unavailable_fence(OperationPhase::Cleanup))?;
    Ok(AbortedVolatile { _private: () })
}

#[cfg(feature = "d1c-id1")]
pub(crate) fn validate_abort_reason(reason: u8) -> samueldb_error::Result<()> {
    if (1..=5).contains(&reason) {
        Ok(())
    } else {
        Err(crate::replay_corrupt())
    }
}
