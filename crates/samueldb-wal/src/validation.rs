//! Exact candidate allocation continuation; not a durable allocation authority.
use crate::{invalid, step, OperationKey, Reservation, WalLocator};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocationExpectation<'p> {
    pub store: [u8; 16],
    pub high: [u8; 16],
    pub tx: [u8; 16],
    pub window: u64,
    pub key: OperationKey<'p>,
    pub digest: [u8; 32],
    pub locator: WalLocator,
}
/// Inert exact match against independently supplied original prefix and
/// operation context, using already parsed original physical record.
pub fn check_reservation_candidate(
    expected: AllocationExpectation<'_>,
    observed: Reservation<'_>,
    actual: WalLocator,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<[u8; 16]> {
    step(g, cancel, 1)?;
    if expected.high == [0; 16]
        || expected.locator.object == 0
        || expected.locator != actual
        || expected.store != observed.store
        || expected.tx != observed.tx
        || expected.window != observed.window
        || !crate::record::same_key(expected.key, observed.key, g, cancel)?
        || expected.digest != observed.digest
        || crate::sequence::next_allocation(expected.high)? != observed.object
    {
        return Err(invalid());
    }
    crate::check_cancel(cancel)?;
    Ok(observed.object)
}
