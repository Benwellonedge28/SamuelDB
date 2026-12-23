//! Exact single-relation reference execution; one owner scanner, no restart,
//! sort, reordering or public cursor. The produced backing remains private.
use crate::{
    cancellation::discard,
    execution::{
        filter::{filter, FilterDecision},
        operator::{InputCell, StagedProjection},
    },
    expression::invalid,
    parameter::count,
    physical_plan::ReferencePlan,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, Dimension, Quantities, RequestGrant};
use samueldb_transaction::{release_q0_row as release_row, Q0Row, Q0Scanner};

fn corrupt() -> G1vError {
    G1vError::refusal(ErrorCode::Corrupt, OperationPhase::Validation)
}
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
fn reserve<'a>(bound: u64, g: &mut RequestGrant<'a>) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>> {
    // Complete candidate metadata itself has retained custody even when
    // inventory count is exactly zero. Native vector capacity receives the
    // distinct checked memory/row-slot bounds; Resource checks actual extent.
    let bytes = bound
        .checked_mul(count(core::mem::size_of::<Q0Row<'a>>())?)
        .ok_or_else(overflow)?;
    let retained = bytes
        .checked_add(count(core::mem::size_of::<Vec<Q0Row<'a>>>())?)
        .ok_or_else(overflow)?;
    let quantities = Quantities::ZERO
        .with(Dimension::MemoryBytes, bytes)
        .with(Dimension::RetainedBytes, retained)
        .with(Dimension::BufferedRows, bound);
    g.split(quantities)?.try_vector(bound)
}
/// The actual owner checkpoint precedes even reading the structural inventory
/// bound or allocating private result memory. No local sampled cancel flag.
fn begin_staging<'a>(
    scan: &dyn Q0Scanner<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<(u64, ChargedBuffer<'a, Vec<Q0Row<'a>>>)> {
    scan.checkpoint()?;
    let bound = scan.row_bound();
    Ok((bound, reserve(bound, g)?))
}

/// A computed private row does not become a candidate if the original owner
/// observed cancellation at this cooperative boundary. The lending source
/// row has already been settled; dispose any detached private copies here.
fn after_checkpoint<'a>(
    projection: Option<StagedProjection<'a>>,
    observed: Result<()>,
) -> Result<Option<StagedProjection<'a>>> {
    match observed {
        Ok(()) => Ok(projection),
        Err(e) => {
            if let Some(projection) = projection {
                projection.release_checked()?;
            }
            Err(e)
        }
    }
}
fn fill<'a>(
    plan: &ReferencePlan<'_, '_, 'a>,
    scan: &mut dyn Q0Scanner<'a>,
    g: &mut RequestGrant<'a>,
    bound: u64,
    staged: &mut ChargedBuffer<'a, Vec<Q0Row<'a>>>,
) -> Result<()> {
    let mut seen = 0u64;
    let logical = plan.logical();
    loop {
        // The owner scanner performs current authorization, clock,
        // cancellation and next-row/complete source validation. Query never
        // substitutes an empty filtered row/page or count for real EOF.
        let Some(row) = scan.next(g)? else { break };
        // This lending row owns charged reference vectors. Settle it
        // explicitly on success, filtered rows, and every evaluation refusal
        // before another source access. A private candidate is disposed if
        // the row's own drain fails.
        let prepared = (|| {
            seen = seen.checked_add(1).ok_or_else(overflow)?;
            if seen > bound {
                return Err(corrupt());
            }
            let selected = match logical.predicate() {
                Some(predicate) => filter(predicate, row.predicate(), g)? == FilterDecision::Retain,
                None => {
                    if !row.predicate().is_empty() {
                        return Err(corrupt());
                    }
                    true
                }
            };
            if !selected {
                return Ok(None);
            }
            if row.projection().len() != logical.projection().len() {
                return Err(invalid());
            }
            // The original owner supplies exactly the authorized cells in
            // the ordered role vector. IDs name expected positions, not a
            // new source or field-authority proof.
            let mut inputs =
                g.try_retained_vector::<InputCell<'_, 'a>>(count(logical.projection().len())?)?;
            let projection = (|| {
                for (binding, value) in logical.projection().iter().zip(row.projection()) {
                    g.consume_work(1)?;
                    inputs.try_push(InputCell {
                        field: binding.id,
                        value,
                    })?;
                }
                StagedProjection::stage(logical.projection(), inputs.as_slice(), g)
            })();
            let inputs_cleanup = inputs.release_checked();
            match projection {
                Ok(projection) => {
                    if let Err(e) = inputs_cleanup {
                        projection.release_checked()?;
                        return Err(e);
                    }
                    Ok(Some(projection))
                }
                Err(e) => {
                    inputs_cleanup?;
                    Err(e)
                }
            }
        })();
        let drained = row.release_checked();
        let projection = match prepared {
            Ok(projection) => {
                if let Err(e) = drained {
                    if let Some(projection) = projection {
                        projection.release_checked()?;
                    }
                    return Err(e);
                }
                projection
            }
            Err(e) => {
                drained?;
                return Err(e);
            }
        };
        // The source row's loan and all references are settled, so it is
        // safe to ask the same owner for current cancellation/clock/scope.
        // Do not retain even a fully evaluated private row on refusal.
        let projection = after_checkpoint(projection, scan.checkpoint())?;
        if let Some(projection) = projection {
            let cells = projection.into_cells();
            if let Err(cells) = staged.try_push_owned(cells) {
                release_row(cells)?;
                return Err(corrupt());
            }
        }
    }
    // Secondary checked count catches an early terminal observation; actual
    // exhaustive/drained authority stays with Transaction. Query never seals.
    if seen != bound {
        return Err(corrupt());
    }
    // EOF does not reserve winner status. A cancellation may win here or
    // later at the sole actual owner transfer fence; Query never decides.
    scan.checkpoint()
}
pub(crate) fn collect<'a>(
    plan: &ReferencePlan<'_, '_, 'a>,
    scan: &mut dyn Q0Scanner<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>> {
    let (bound, mut staged) = begin_staging(scan, g)?;
    match fill(plan, scan, g, bound, &mut staged) {
        Ok(()) => Ok(staged),
        Err(e) => discard(staged, e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Estimate, ResourceLedger};
    struct CheckpointRefusal;
    impl<'a> Q0Scanner<'a> for CheckpointRefusal {
        fn checkpoint(&self) -> Result<()> {
            Err(G1vError::refusal(
                ErrorCode::Cancelled,
                OperationPhase::Scope,
            ))
        }
        fn row_bound(&self) -> u64 {
            panic!("refused checkpoint must precede inventory-bound observation")
        }
        fn next(
            &mut self,
            _: &mut RequestGrant<'a>,
        ) -> Result<Option<samueldb_transaction::Q0ScanRow<'_, 'a>>> {
            panic!("refused checkpoint must not invoke source")
        }
    }
    #[test]
    fn owner_checkpoint_refusal_precedes_candidate_reservation() {
        // Test-only refusal seam. This proves Query's ordering/zero-resource
        // behavior, not the actual authority or race (host tests prove those).
        let ledger = ResourceLedger::new(Quantities::ZERO);
        let mut grant = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
        let before = ledger.snapshot().unwrap().held();
        let refusal = begin_staging(&CheckpointRefusal, &mut grant);
        assert!(matches!(refusal,Err(e) if e.code()==ErrorCode::Cancelled));
        assert_eq!(ledger.snapshot().unwrap().held(), before);
        grant.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn owner_checkpoint_refusal_discards_detached_projection() {
        use crate::{expression::FieldBinding, parameter::Domain};
        use samueldb_types::{CheckedText, DeclaredType, Value};
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::WorkUnits, 1000)
            .with(Dimension::InputBytes, 100);
        let ledger = ResourceLedger::new(q);
        let mut grant = ledger.admit(Estimate::known(q)).unwrap();
        let value = Value::Text(CheckedText::from_str("authorized", &mut grant).unwrap());
        let binding = [FieldBinding {
            id: [1; 16],
            domain: Domain {
                declared: DeclaredType::Text,
                nullable: false,
            },
        }];
        let input = [InputCell {
            field: [1; 16],
            value: &value,
        }];
        let private = StagedProjection::stage(&binding, &input, &mut grant).unwrap();
        let refusal = after_checkpoint(Some(private), CheckpointRefusal.checkpoint());
        assert!(matches!(refusal,Err(e) if e.code()==ErrorCode::Cancelled));
        assert!(matches!(&value,Value::Text(v) if v.as_bytes()==b"authorized"));
        value.release_checked().unwrap();
        grant.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn empty_candidate_keeps_positive_metadata_charge() {
        let exact = count(core::mem::size_of::<Vec<Q0Row<'_>>>()).unwrap();
        assert!(exact > 0);
        let full = Quantities::ZERO.with(Dimension::RetainedBytes, exact);
        let ledger = ResourceLedger::new(full);
        let mut grant = ledger.admit(Estimate::known(full)).unwrap();
        let candidate = reserve(0, &mut grant).unwrap();
        assert!(candidate.as_slice().is_empty());
        assert_eq!(candidate.held().get(Dimension::RetainedBytes), exact);
        candidate.release_checked().unwrap();
        grant.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let mut none = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert!(matches!(reserve(0,&mut none),Err(e) if e.code()==ErrorCode::ResourceExhausted));
    }
}
