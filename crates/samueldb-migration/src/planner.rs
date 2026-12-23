//! Validate complete source shape and return an opaque fixture-bound moved map.
use crate::{
    compatibility::eligible, invalid, mapping_plan::map, shortage, Context, Fixture, Result, Work,
};
pub struct PreparedPlan<'f, 'b, 'o> {
    pub(crate) fixture: &'f Fixture<'b>,
    pub(crate) context: Context,
    pub(crate) indices: &'o mut [usize],
    pub(crate) slots: usize,
}
impl PreparedPlan<'_, '_, '_> {
    pub fn rows(&self) -> usize {
        self.fixture.rows.len()
    }
    pub fn slots(&self) -> usize {
        self.slots
    }
    pub fn indices(&self) -> &[usize] {
        self.indices
    }
}
pub(crate) fn row_shape(f: &Fixture<'_>, w: &mut Work<'_>) -> Result<usize> {
    let mut previous = 0;
    for &id in f.rows {
        w.step()?;
        if id == 0 || id <= previous {
            return Err(invalid());
        }
        previous = id;
    }
    let slots = f
        .rows
        .len()
        .checked_mul(f.source_fields.len())
        .ok_or_else(shortage)?;
    if slots != f.values.len() {
        return Err(invalid());
    }
    Ok(slots)
}
pub fn prepare_plan<'f, 'b, 'o>(
    fixture: &'f Fixture<'b>,
    expected: Context,
    buffer: &'o mut [usize],
    w: &mut Work<'_>,
) -> Result<PreparedPlan<'f, 'b, 'o>> {
    eligible(fixture, expected, w)?;
    let slots = row_shape(fixture, w)?;
    let out = buffer
        .get_mut(..fixture.mapping.len())
        .ok_or_else(shortage)?;
    if let Err(e) = map(fixture, out, w) {
        out.fill(0);
        return Err(e);
    }
    Ok(PreparedPlan {
        fixture,
        context: expected,
        indices: out,
        slots,
    })
}
