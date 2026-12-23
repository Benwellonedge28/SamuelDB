//! Private coefficient digit stream used only for sparse exact Decimal comparison.
//! No public locale/string/NUMTEXT1 formatting or uncharged string allocation.

use crate::{
    digit_count::{DigitGroups, POW10},
    precision,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

pub(crate) fn digit_at(
    group: &DigitGroups<'_>,
    position: usize,
    g: &mut RequestGrant<'_>,
) -> Result<u32> {
    g.consume_work(1)?;
    if position >= group.digits {
        return Ok(0);
    } // virtual right padding, not allocation
    let magnitude = group.groups.as_slice();
    let (index, offset) = if position < group.leading {
        (magnitude.len() - 1, group.leading - 1 - position)
    } else {
        let p = position - group.leading;
        (
            magnitude
                .len()
                .checked_sub(2)
                .and_then(|n| n.checked_sub(p / 9))
                .ok_or_else(precision::corrupt)?,
            8 - p % 9,
        )
    };
    let value = *magnitude.get(index).ok_or_else(precision::corrupt)?;
    let divisor = *POW10.get(offset).ok_or_else(precision::corrupt)?;
    Ok((value / divisor) % 10)
}
