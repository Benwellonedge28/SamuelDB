//! Synchronous complete-page reservation or typed resource refusal.
//! No queued scheduler, partial page result or asynchronous stream admission.

use crate::{Estimate, RequestGrant, ResourceLedger};
use samueldb_error::Result;

pub fn admit_complete_page(
    ledger: &ResourceLedger,
    estimate: Estimate,
) -> Result<RequestGrant<'_>> {
    ledger.admit(estimate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dimension, Quantities};
    #[test]
    fn no_partial_page_reservation() {
        let limit = Quantities::ZERO
            .with(Dimension::BufferedRows, 2)
            .with(Dimension::OutputBytes, 16);
        let ledger = ResourceLedger::new(limit);
        let request = limit.with(Dimension::BufferedRows, 3);
        assert!(admit_complete_page(&ledger, Estimate::known(request)).is_err());
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let page = admit_complete_page(&ledger, Estimate::known(limit)).unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), limit);
        drop(page);
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

/// One atomic quota admission for a private append and the complete retained
/// allocation-record/checkpoint representation; independent owner bounds are
/// not synthesized from one another. Count uses existing BufferedRows slots,
/// bytes use RetainedBytes, and all other dimensions remain orthogonal.
/// No physical submission, persisted identity issuance or terminal result.
#[cfg(feature = "d1c-id1")]
pub fn admit_durable_reservation(
    ledger: &ResourceLedger,
    transient: Estimate,
    retained: Estimate,
) -> Result<crate::PreparedDurableReservation<'_>> {
    use crate::Dimension;
    let evidence = retained.quantities();
    if evidence.get(Dimension::RetainedBytes) == 0 || evidence.get(Dimension::BufferedRows) == 0 {
        return Err(crate::exhausted());
    }
    let mut combined = ledger.admit(transient.combine(retained)?)?;
    let evidence = combined.split(evidence)?;
    Ok(crate::PreparedDurableReservation::new(combined, evidence))
}

#[cfg(all(test, feature = "d1c-id1"))]
mod durable_tests {
    use super::*;
    use crate::{Dimension, Quantities};
    fn bounds() -> (Quantities, Quantities) {
        (
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 16)
                .with(Dimension::OutputBytes, 16),
            Quantities::ZERO
                .with(Dimension::RetainedBytes, 64)
                .with(Dimension::BufferedRows, 1),
        )
    }

    #[test]
    fn separate_prospective_bounds_refuse_before_admission() {
        let (append, evidence) = bounds();
        let ledger = ResourceLedger::new(
            append
                .checked_add(evidence)
                .unwrap()
                .with(Dimension::BufferedRows, 0),
        );
        assert!(admit_durable_reservation(
            &ledger,
            Estimate::known(append),
            Estimate::known(evidence)
        )
        .is_err());
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert!(admit_durable_reservation(
            &ledger,
            Estimate::known(append),
            Estimate::known(Quantities::ZERO)
        )
        .is_err());
        let ledger = ResourceLedger::new(append.checked_add(evidence).unwrap());
        assert!(admit_durable_reservation(
            &ledger,
            Estimate::known(append.with(Dimension::RetainedBytes, u64::MAX)),
            Estimate::known(evidence)
        )
        .is_err());
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn pre_submission_cancel_and_post_submission_hold_are_distinct() {
        let (append, evidence) = bounds();
        let limit = append.checked_add(evidence).unwrap();
        let ledger = ResourceLedger::new(limit);
        admit_durable_reservation(&ledger, Estimate::known(append), Estimate::known(evidence))
            .unwrap()
            .cancel_before_submission()
            .unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let pending =
            admit_durable_reservation(&ledger, Estimate::known(append), Estimate::known(evidence))
                .unwrap();
        let (private, hold) = pending.begin_submission();
        private.release_checked().unwrap();
        assert_eq!(hold.held(), evidence);
        assert_eq!(ledger.snapshot().unwrap().held(), evidence);
        assert!(admit_durable_reservation(
            &ledger,
            Estimate::known(append),
            Estimate::known(evidence)
        )
        .is_err());
        hold.retire_after_owner_confirmed_store_close(true).unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn ambiguous_retirement_fences_without_refund() {
        let (append, evidence) = bounds();
        let ledger = ResourceLedger::new(append.checked_add(evidence).unwrap());
        let (private, hold) =
            admit_durable_reservation(&ledger, Estimate::known(append), Estimate::known(evidence))
                .unwrap()
                .begin_submission();
        private.release_checked().unwrap();
        assert!(hold
            .retire_after_owner_confirmed_store_close(false)
            .is_err());
        assert!(ledger.snapshot().is_err());
        assert!(ledger.admit(Estimate::known(Quantities::ZERO)).is_err());
    }
}
