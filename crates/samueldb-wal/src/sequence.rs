//! Distinct checked ordinal/commit/allocation progress.
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalLocator {
    pub object: u64,
    pub ordinal: u64,
}
pub(crate) fn successor(n: u64) -> Result<u64> {
    n.checked_add(1).ok_or_else(crate::exhausted)
}
pub(crate) fn next_allocation(h: [u8; 16]) -> Result<[u8; 16]> {
    u128::from_be_bytes(h)
        .checked_add(1)
        .map(u128::to_be_bytes)
        .ok_or_else(crate::exhausted)
}
