//! Coherent read-only usage snapshot. It cannot create or release a reservation.

use crate::Quantities;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UsageSnapshot {
    pub(crate) held: Quantities,
    pub(crate) consumed: Quantities,
    pub(crate) limit: Quantities,
}

impl UsageSnapshot {
    pub const fn held(self) -> Quantities {
        self.held
    }
    pub const fn consumed(self) -> Quantities {
        self.consumed
    }
    pub const fn limit(self) -> Quantities {
        self.limit
    }
}

/// Private observation available only to the exclusive ledger owner after all
/// borrowed grants drain. It is not part of ordinary usage or diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrivateExcess {
    pub(crate) ticket_id: u64,
    pub(crate) admitted_bytes: u64,
    pub(crate) measured_bytes: u64,
    pub(crate) disposed: bool,
}
impl PrivateExcess {
    pub const fn admitted_bytes(self) -> u64 {
        self.admitted_bytes
    }
    pub const fn measured_bytes(self) -> u64 {
        self.measured_bytes
    }
    pub const fn disposed(self) -> bool {
        self.disposed
    }
}
