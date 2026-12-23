//! MODEL-SCI1-observation-pure. Finite supplied scientific observations only.
mod dataset;
mod measurement;
mod provenance;
use core::sync::atomic::{AtomicBool, Ordering};
pub use dataset::{assemble, Dataset, DatasetDescriptor, Observation, ValidatedObservation};
pub use measurement::{validate_measurement, Measurement, QuantityContext, QuantityInput};
pub use provenance::{validate_provenance, Provenance, ProvenanceInput, Source, SourceRole};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
pub type Id = [u8; 16];
fn valid(id: Id) -> bool {
    id != [0; 16]
}
fn check(c: &AtomicBool, g: &mut RequestGrant<'_>) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
