//! Independent equivalence reconstructs association from original mappings.
use crate::{
    compatibility::eligible, invalid, mapping_plan::source_index, planner::row_shape, shortage,
    Context, Fixture, Result, Work,
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Equivalence {
    Exact,
    Mismatch,
}
pub fn verify_equivalence(
    f: &Fixture<'_>,
    expected: Context,
    rows: &[u64],
    values: &[Option<i128>],
    w: &mut Work<'_>,
) -> Result<Equivalence> {
    eligible(f, expected, w)?;
    let slots = row_shape(f, w)?;
    if f.rows.len() != rows.len() || slots != values.len() {
        return Err(invalid());
    }
    let count = f.target_fields.len();
    // Independently verify mapping bijection, not executor-generated indices.
    let mut equal = true;
    for (j, target) in f.target_fields.iter().enumerate() {
        let src = source_index(f, target.id, w)?;
        for prior in f.target_fields.get(..j).ok_or_else(invalid)? {
            if source_index(f, prior.id, w)? == src {
                return Err(invalid());
            }
        }
    }
    for (i, (&original, &observed)) in f.rows.iter().zip(rows).enumerate() {
        w.step()?;
        equal &= original == observed;
        let base = i.checked_mul(count).ok_or_else(shortage)?;
        for (j, t) in f.target_fields.iter().enumerate() {
            w.step()?;
            let src = source_index(f, t.id, w)?;
            equal &= f
                .values
                .get(base.checked_add(src).ok_or_else(shortage)?)
                .ok_or_else(invalid)?
                == values
                    .get(base.checked_add(j).ok_or_else(shortage)?)
                    .ok_or_else(invalid)?;
        }
    }
    w.step()?;
    Ok(if equal {
        Equivalence::Exact
    } else {
        Equivalence::Mismatch
    })
}
