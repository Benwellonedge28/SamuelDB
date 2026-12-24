//! Exact staged contiguous batches and purely synthetic receipt reconciliation.
use crate::{
    invalid, n, push, shortage, step, unavailable, AtomicBool, ChargedBuffer, ParsedRows,
    RequestGrant, Result, SourceIdentity,
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Batch {
    pub start: u64,
    pub end: u64,
    pub first_id: u64,
    pub last_id: u64,
}
pub struct BatchPlan<'p, 's, 'a> {
    pub(crate) parsed: &'p ParsedRows<'s, 'a>,
    pub(crate) plan_id: [u8; 16],
    batches: ChargedBuffer<'a, Vec<Batch>>,
}
impl BatchPlan<'_, '_, '_> {
    pub fn batches(&self) -> &[Batch] {
        self.batches.as_slice()
    }
    pub fn source(&self) -> SourceIdentity {
        self.parsed.identity()
    }
    pub fn plan_id(&self) -> [u8; 16] {
        self.plan_id
    }
    pub fn release_checked(self) -> Result<()> {
        self.batches.release_checked()
    }
}
pub fn plan_batches<'p, 's, 'a>(
    parsed: &'p ParsedRows<'s, 'a>,
    plan_id: [u8; 16],
    size: u64,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<BatchPlan<'p, 's, 'a>> {
    if !parsed.same_ledger(g) {
        return Err(unavailable());
    }
    if size == 0 || plan_id == [0; 16] {
        return Err(invalid());
    }
    let total = n(parsed.rows().len())?;
    let count = total / size + u64::from(total % size != 0);
    let mut batches = g.try_retained_vector(count)?;
    let result = (|| {
        let mut start = 0;
        while start < total {
            step(g, c, 1)?;
            let end = start
                .checked_add(size.min(total - start))
                .ok_or_else(shortage)?;
            let first = usize::try_from(start).map_err(|_| shortage())?;
            let last = usize::try_from(end - 1).map_err(|_| shortage())?;
            push(
                &mut batches,
                Batch {
                    start,
                    end,
                    first_id: parsed.rows().get(first).ok_or_else(invalid)?.id,
                    last_id: parsed.rows().get(last).ok_or_else(invalid)?.id,
                },
            )?;
            start = end;
        }
        step(g, c, 0)?;
        Ok(())
    })();
    if let Err(e) = result {
        batches.release_checked()?;
        return Err(e);
    }
    Ok(BatchPlan {
        parsed,
        plan_id,
        batches,
    })
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchReceipt {
    pub source: SourceIdentity,
    pub plan_id: [u8; 16],
    pub batch: Batch,
    pub digest: [u8; 32],
    pub coordinate: u64,
}
pub fn reconcile_progress<'a>(
    plan: &BatchPlan<'_, '_, 'a>,
    expected: &[BatchReceipt],
    observed: &[BatchReceipt],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<u64> {
    if !plan.parsed.same_ledger(g) || !plan.batches.same_ledger(g) {
        return Err(unavailable());
    }
    if expected.len() != observed.len() || expected.len() > plan.batches().len() {
        return Err(unavailable());
    }
    let mut end = 0;
    let mut prev = 0;
    for (i, (a, b)) in expected.iter().zip(observed).enumerate() {
        step(g, c, 1)?;
        if a != b
            || a.source != plan.source()
            || a.plan_id != plan.plan_id()
            || a.coordinate <= prev
            || a.batch != plan.batches()[i]
            || a.batch.start != end
        {
            return Err(unavailable());
        }
        end = a.batch.end;
        prev = a.coordinate;
    }
    step(g, c, 0)?;
    Ok(end)
}
