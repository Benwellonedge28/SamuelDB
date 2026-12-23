//! Pure complete staged import candidate; no target write or actual receipt.
use crate::{
    n, plan_batches, push, step, unavailable, AtomicBool, BatchPlan, ChargedBuffer, ParsedRows,
    RequestGrant, Result, Row, SourceIdentity,
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ImportContext {
    pub source: SourceIdentity,
    pub target: [u8; 16],
    pub target_generation: u64,
    pub plan_id: [u8; 16],
    pub nullable_i128: bool,
    pub mapped_fields: u64,
    pub admitted: bool,
}
pub struct ImportCandidate<'p, 's, 'a> {
    context: ImportContext,
    rows: ChargedBuffer<'a, Vec<Row>>,
    batches: BatchPlan<'p, 's, 'a>,
}
impl ImportCandidate<'_, '_, '_> {
    pub fn context(&self) -> ImportContext {
        self.context
    }
    pub fn rows(&self) -> &[Row] {
        self.rows.as_slice()
    }
    pub fn batches(&self) -> &[crate::Batch] {
        self.batches.batches()
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows
            .release_checked()
            .and(self.batches.release_checked())
    }
}
pub fn prepare_import<'p, 's, 'a>(
    parsed: &'p ParsedRows<'s, 'a>,
    expected: ImportContext,
    observed: ImportContext,
    batch_size: u64,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ImportCandidate<'p, 's, 'a>> {
    if !parsed.same_ledger(g)
        || expected != observed
        || expected.source != parsed.identity()
        || !expected.admitted
        || !expected.nullable_i128
        || expected.mapped_fields != 1
        || expected.target == [0; 16]
        || expected.target_generation == 0
    {
        return Err(unavailable());
    }
    let batches = plan_batches(parsed, expected.plan_id, batch_size, g, c)?;
    let mut rows = match g.try_retained_vector(n(parsed.rows().len())?) {
        Ok(x) => x,
        Err(e) => {
            batches.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| {
        for &row in parsed.rows() {
            step(g, c, 1)?;
            push(&mut rows, row)?;
        }
        step(g, c, 0)
    })();
    if let Err(e) = result {
        rows.release_checked().and(batches.release_checked())?;
        return Err(e);
    }
    Ok(ImportCandidate {
        context: expected,
        rows,
        batches,
    })
}
