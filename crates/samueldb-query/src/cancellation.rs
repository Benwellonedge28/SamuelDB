//! Query's private result disposal on a stopped attempt. Query cannot cancel,
//! close, validate, or settle the caller's Read or the physical scan child.
//! The Transaction owner performs those exact operations independently.
use samueldb_error::{G1vError, Result};
use samueldb_resource::ChargedBuffer;
use samueldb_transaction::{release_q0_rows, Q0Row};

/// Dispose every private row and outer result staging, without emitting any
/// count, prefix, cursor or result. A failed cleanup observation supersedes
/// the original error; it is not presented as successfully drained.
pub(crate) fn discard<'a>(
    result: ChargedBuffer<'a, Vec<Q0Row<'a>>>,
    failure: G1vError,
) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>> {
    release_q0_rows(result)?;
    Err(failure)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::{ErrorCode, OperationPhase};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{CheckedText, Value};
    #[test]
    fn cancel_private_rows_discards_nested_actual_tickets() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::InputBytes, 100)
            .with(Dimension::WorkUnits, 1000)
            .with(Dimension::BufferedRows, 2);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let mut rows = grant.try_retained_rows(2).unwrap();
        for text in ["one", "two"] {
            let mut row = grant.try_retained_vector(1).unwrap();
            let value = Value::Text(CheckedText::from_str(text, &mut grant).unwrap());
            assert!(row.try_push_owned(value).is_ok());
            assert!(rows.try_push_owned(row).is_ok());
        }
        let failure = G1vError::refusal(ErrorCode::Cancelled, OperationPhase::Scope);
        assert!(matches!(discard(rows,failure),Err(e) if e.code()==ErrorCode::Cancelled));
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
