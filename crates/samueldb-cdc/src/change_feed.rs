//! Whole fixture batch validated before requested visible projection.
use crate::{
    error, project_change, step, AtomicBool, Change, ChangeOutcome, ChangeScope, ErrorCode,
    RequestGrant, Result, RowChange,
};
pub struct BatchInput<'b> {
    pub scope: ChangeScope,
    pub ordered_complete: bool,
    pub rows: &'b [RowChange],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BatchProjection {
    Complete { visible: u64, nth: Option<Change> },
    Gap,
    Refused,
}
pub fn project_batch(
    expected: ChangeScope,
    input: BatchInput<'_>,
    nth: u64,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<BatchProjection> {
    step(g, c, 2)?;
    if input.scope != expected {
        return Ok(BatchProjection::Refused);
    }
    if !input.ordered_complete {
        return Ok(BatchProjection::Gap);
    }
    let mut count = 0u64;
    let mut prior = None;
    for &row in input.rows {
        step(g, c, 2)?;
        if prior.is_some_and(|p| p >= row.key) {
            return Ok(BatchProjection::Gap);
        }
        prior = Some(row.key);
        match project_change(expected, row, g, c)? {
            ChangeOutcome::Gap => return Ok(BatchProjection::Gap),
            ChangeOutcome::Refused => return Ok(BatchProjection::Refused),
            ChangeOutcome::None => {}
            ChangeOutcome::Visible(_) => {
                count = count
                    .checked_add(1)
                    .ok_or_else(|| error(ErrorCode::ResourceExhausted))?;
            }
        }
    }
    let mut found = None;
    if nth < count {
        let mut index = 0u64;
        for &row in input.rows {
            step(g, c, 1)?;
            if let ChangeOutcome::Visible(change) = project_change(expected, row, g, c)? {
                if index == nth {
                    found = Some(change);
                    break;
                }
                index = index
                    .checked_add(1)
                    .ok_or_else(|| error(ErrorCode::ResourceExhausted))?;
            }
        }
    }
    step(g, c, 1)?;
    Ok(BatchProjection::Complete {
        visible: count,
        nth: found,
    })
}
