//! Exact complete row-major transform into preheld output, no partial publication.
use crate::{error, invalid, shortage, Context, ErrorCode, Fixture, PreparedPlan, Result, Work};
pub(crate) fn fill(
    plan: &PreparedPlan<'_, '_, '_>,
    f: &Fixture<'_>,
    context: Context,
    rows: &mut [u64],
    values: &mut [Option<i128>],
    w: &mut Work<'_>,
) -> Result<()> {
    if !core::ptr::eq(plan.fixture, f) || plan.context != context {
        return Err(error(ErrorCode::Unavailable));
    }
    if rows.len() != plan.rows() || values.len() != plan.slots() {
        return Err(shortage());
    }
    let count = plan.indices.len();
    for (i, row) in f.rows.iter().enumerate() {
        w.step()?;
        *rows.get_mut(i).ok_or_else(invalid)? = *row;
        let base = i.checked_mul(count).ok_or_else(shortage)?;
        for (j, &src) in plan.indices.iter().enumerate() {
            w.step()?;
            *values
                .get_mut(base.checked_add(j).ok_or_else(shortage)?)
                .ok_or_else(invalid)? = *f
                .values
                .get(base.checked_add(src).ok_or_else(shortage)?)
                .ok_or_else(invalid)?;
        }
    }
    Ok(())
}
