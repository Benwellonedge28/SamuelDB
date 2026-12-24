//! Translate WAL-validated borrowed record semantics into the Transaction-owned
//! inert replay reducer. Recovery does not invent reservation identity or apply
//! effects/receipts itself; actual typed descriptor/root application stays held.
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_transaction::{ReplayBinding, ReplayKey, ReplayState};
use samueldb_wal::{OperationKey, Reservation, SegmentScan};

pub(crate) fn key<'p>(store: [u8; 16], window: u64, k: OperationKey<'p>) -> ReplayKey<'p> {
    ReplayKey {
        store,
        tenant: k.tenant,
        client: k.client,
        window,
        kind: k.kind,
        key: k.key,
    }
}
pub(crate) fn reservation(r: Reservation<'_>) -> ReplayBinding<'_> {
    ReplayBinding {
        key: key(r.store, r.window, r.key),
        tx: r.tx,
        object: r.object,
        digest: r.digest,
    }
}
fn resolve_binding<'p, 'a>(
    state: &ReplayState<'a>,
    key: ReplayKey<'p>,
    tx: [u8; 16],
    digest: [u8; 32],
    g: &mut RequestGrant<'a>,
) -> Result<ReplayBinding<'p>> {
    let existing = state
        .binding_for_key(key, digest, g)?
        .ok_or_else(crate::validation::corrupt)?;
    if existing.tx != tx {
        return Err(crate::validation::corrupt());
    }
    Ok(ReplayBinding {
        key,
        tx,
        object: existing.object,
        digest,
    })
}
pub(crate) fn apply<'a>(
    state: &mut ReplayState<'a>,
    scan: &SegmentScan<'_, 'a>,
    index: usize,
    g: &mut RequestGrant<'a>,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<()> {
    state.observe_scanned_record(scan, index, g, cancel)
}
pub(crate) fn match_checkpoint_binding<'p, 'a>(
    state: &ReplayState<'a>,
    key: ReplayKey<'p>,
    tx: [u8; 16],
    digest: [u8; 32],
    g: &mut RequestGrant<'a>,
) -> Result<ReplayBinding<'p>> {
    resolve_binding(state, key, tx, digest, g)
}
