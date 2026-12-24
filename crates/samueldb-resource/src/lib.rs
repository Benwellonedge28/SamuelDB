//! # Ownership
//! First-profile local checked budget, reservation, accounting and backing custody.
//! # Does not own
//! Storage root publication, security authority, domain values or async scheduling.
//! # Invariants
//! No unchecked quota minting; no external dependencies except native error.
//! # Integration
//! Owner-supplied bound → local ledger admission → exact borrowed/moved custody.
//! # Testing
//! Actual finite budget, checked clocks, concurrent reservation and allocation fixtures.

#![forbid(unsafe_code)]

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod accounting;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod admission;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod backpressure;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod budget;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod estimate;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod reservation;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod usage;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use accounting::ResourceLedger;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use admission::{AdmissionCheckpoint, ClockState, SyntheticClock};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use backpressure::admit_complete_page;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use budget::{checked_host_len, Deadlines, Dimension, Quantities};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use estimate::Estimate;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use reservation::{AttemptLineage, BufferCustody, ChargedBuffer, RequestGrant, RetainedTicket};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use usage::{PrivateExcess, UsageSnapshot};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn exhausted() -> samueldb_error::G1vError {
    samueldb_error::G1vError::budget_exceeded(samueldb_error::OperationPhase::Admission)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn unavailable() -> samueldb_error::G1vError {
    samueldb_error::G1vError::unavailable_fence(samueldb_error::OperationPhase::Admission)
}

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn overflow() -> samueldb_error::G1vError {
    samueldb_error::G1vError::checked_bound_overflow(samueldb_error::OperationPhase::Admission)
}

#[cfg(feature = "d1c-id1")]
pub use backpressure::admit_durable_reservation;
#[cfg(feature = "d1c-id1")]
pub use reservation::{DurableEvidenceHold, PreparedDurableReservation};

#[cfg(all(feature = "res0-rank", any(feature = "g1-v", feature = "d1c-id1")))]
compile_error!("select exactly one private owner cell");

#[cfg(feature = "res0-rank")]
#[allow(dead_code)]
mod priority;

#[cfg(feature = "historical-diagnostic-drain-fixture")]
pub use reservation::{DiagnosticDrainCharge, DiagnosticDrainExpectation, DiagnosticDrainSettled};

#[cfg(feature = "private-disposal-fixture")]
pub use reservation::{
    PrivateDisposalEscrow, PrivateDisposalExpectation, PrivateDisposalIdentity,
    PrivateDisposalReceipt,
};
