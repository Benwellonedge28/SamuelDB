//! Checked representational quantities for exact numeric operations. No nominal
//! digit limit or precision setting is converted into a semantic bound.

use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{Dimension, Quantities, RequestGrant};

pub(crate) fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
pub(crate) fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
pub(crate) fn corrupt() -> G1vError {
    G1vError::refusal(ErrorCode::Corrupt, OperationPhase::Validation)
}
pub(crate) fn division_zero() -> G1vError {
    G1vError::division_by_zero(OperationPhase::Validation)
}
pub(crate) fn units(count: usize) -> Result<u64> {
    u64::try_from(count).map_err(|_| overflow())
}
pub(crate) fn bytes(count: usize, size: u64) -> Result<u64> {
    units(count)?.checked_mul(size).ok_or_else(overflow)
}
pub(crate) fn reserve_limbs<'a>(
    grant: &mut RequestGrant<'a>,
    count: usize,
) -> Result<RequestGrant<'a>> {
    let n = bytes(count, 4)?;
    grant.split(
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n),
    )
}
pub(crate) fn work(grant: &mut RequestGrant<'_>, n: usize) -> Result<()> {
    grant.consume_work(units(n)?)
}
pub(crate) fn check_raw_input(grant: &RequestGrant<'_>, len: usize) -> Result<()> {
    if units(len)? > grant.held().get(Dimension::InputBytes) {
        Err(exhausted())
    } else {
        Ok(())
    }
}
