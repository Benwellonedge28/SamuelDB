//! Exact reversible-data suggestion, not a real rollback or writer reactivation.
use crate::{error, invalid, shortage, ErrorCode, Result, Work};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RollbackContext {
    pub scope: u64,
    pub old_fence: u64,
    pub current_fence: u64,
    pub schema: u64,
    pub complete: bool,
    pub authorized: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RollbackRowState<'b> {
    Deleted,
    Present(&'b [Option<i128>]),
}
pub struct RollbackReceipt<'b> {
    pub operation: u64,
    pub ordinal: u64,
    pub row: u64,
    pub before: RollbackRowState<'b>,
    pub after: RollbackRowState<'b>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReverseSlot {
    pub id: u64,
}
pub struct RollbackInput<'b> {
    pub observed: RollbackContext,
    pub old_fields: &'b [u64],
    pub current_fields: &'b [u64],
    pub old_to_current: &'b [(u64, u64)],
    pub row_ids: &'b [u64],
    pub row_values: &'b [Option<i128>],
    pub first_ordinal: u64,
    pub expected_receipts: &'b [(u64, u64)],
    pub receipts: &'b [RollbackReceipt<'b>],
}
pub struct ReversePlan<'o> {
    rows: &'o mut [u64],
    values: &'o mut [Option<i128>],
    count: usize,
    width: usize,
}
impl ReversePlan<'_> {
    pub fn rows(&self) -> &[u64] {
        &self.rows[..self.count]
    }
    pub fn values(&self) -> &[Option<i128>] {
        &self.values[..self.count * self.width]
    }
}
fn bounds(index: usize, width: usize) -> Result<core::ops::Range<usize>> {
    let start = index.checked_mul(width).ok_or_else(shortage)?;
    Ok(start..start.checked_add(width).ok_or_else(shortage)?)
}
fn unique(ids: &[u64], w: &mut Work<'_>) -> Result<()> {
    if ids.is_empty() {
        return Err(invalid());
    }
    for (i, &id) in ids.iter().enumerate() {
        w.step()?;
        if id == 0 {
            return Err(invalid());
        }
        for p in &ids[..i] {
            w.step()?;
            if *p == id {
                return Err(invalid());
            }
        }
    }
    Ok(())
}
fn mapping(input: &RollbackInput<'_>, old: u64, w: &mut Work<'_>) -> Result<usize> {
    let mut mapped = None;
    for &(o, c) in input.old_to_current {
        w.step()?;
        if o == old && mapped.replace(c).is_some() {
            return Err(invalid());
        }
    }
    let mapped = mapped.ok_or_else(invalid)?;
    for (i, &c) in input.current_fields.iter().enumerate() {
        w.step()?;
        if c == mapped {
            return Ok(i);
        }
    }
    Err(invalid())
}
#[allow(clippy::too_many_arguments)]
pub fn reverse_fixture<'o>(
    input: RollbackInput<'_>,
    expected: RollbackContext,
    slots: &mut [ReverseSlot],
    scratch: &mut [Option<i128>],
    output_rows: &'o mut [u64],
    output_values: &'o mut [Option<i128>],
    w: &mut Work<'_>,
) -> Result<ReversePlan<'o>> {
    if !expected.authorized || !input.observed.authorized {
        return Err(error(ErrorCode::Denied));
    }
    if expected != input.observed
        || !expected.complete
        || expected.scope == 0
        || expected.old_fence == 0
        || expected.current_fence == 0
        || expected.old_fence == expected.current_fence
        || expected.schema == 0
    {
        return Err(error(ErrorCode::Unavailable));
    }
    let width = input.old_fields.len();
    unique(input.old_fields, w)?;
    unique(input.current_fields, w)?;
    if width != input.current_fields.len()
        || width != input.old_to_current.len()
        || input.expected_receipts.len() != input.receipts.len()
    {
        return Err(error(ErrorCode::Unavailable));
    }
    for (i, &old) in input.old_fields.iter().enumerate() {
        let m = mapping(&input, old, w)?;
        for &prior in &input.old_fields[..i] {
            if mapping(&input, prior, w)? == m {
                return Err(invalid());
            }
        }
    }
    let cap = slots.len();
    let size = cap.checked_mul(width).ok_or_else(shortage)?;
    if cap < input.row_ids.len()
        || scratch.len() < size
        || output_rows.len() < cap
        || output_values.len() < size
    {
        return Err(shortage());
    }
    if input.row_values.len()
        != input
            .row_ids
            .len()
            .checked_mul(width)
            .ok_or_else(shortage)?
    {
        return Err(invalid());
    }
    let scratch = scratch.get_mut(..size).ok_or_else(shortage)?;
    let output_rows = output_rows.get_mut(..cap).ok_or_else(shortage)?;
    let output_values = output_values.get_mut(..size).ok_or_else(shortage)?;
    slots.fill(ReverseSlot { id: 0 });
    scratch.fill(None);
    let result = (|| {
        let mut prior = 0;
        for (i, &id) in input.row_ids.iter().enumerate() {
            w.step()?;
            if id == 0 || id <= prior {
                return Err(invalid());
            }
            prior = id;
            slots[i].id = id;
            for (dst, src) in scratch
                .get_mut(bounds(i, width)?)
                .ok_or_else(invalid)?
                .iter_mut()
                .zip(
                    input
                        .row_values
                        .get(bounds(i, width)?)
                        .ok_or_else(invalid)?,
                )
            {
                w.step()?;
                *dst = *src;
            }
        }
        for (i, receipt) in input.receipts.iter().enumerate() {
            w.step()?;
            let ordinal = input
                .first_ordinal
                .checked_add(u64::try_from(i).map_err(|_| shortage())?)
                .ok_or_else(shortage)?;
            if receipt.operation == 0
                || receipt.row == 0
                || receipt.ordinal != ordinal
                || input.expected_receipts.get(i) != Some(&(receipt.operation, ordinal))
            {
                return Err(error(ErrorCode::Unavailable));
            }
            for prior in &input.receipts[..i] {
                w.step()?;
                if prior.operation == receipt.operation {
                    return Err(invalid());
                }
            }
            let mut found = None;
            let mut free = None;
            for (i, slot) in slots.iter().enumerate() {
                w.step()?;
                if slot.id == receipt.row {
                    found = Some(i);
                }
                if slot.id == 0 && free.is_none() {
                    free = Some(i);
                }
            }
            match (found, receipt.before) {
                (None, RollbackRowState::Deleted) => {}
                (Some(idx), RollbackRowState::Present(before)) => {
                    let current = scratch.get(bounds(idx, width)?).ok_or_else(invalid)?;
                    if before.len() != width {
                        return Err(invalid());
                    }
                    for (a, b) in current.iter().zip(before) {
                        w.step()?;
                        if a != b {
                            return Err(error(ErrorCode::Unavailable));
                        }
                    }
                }
                _ => return Err(error(ErrorCode::Unavailable)),
            }
            match (receipt.after, found) {
                (RollbackRowState::Deleted, Some(i)) => {
                    slots[i].id = 0;
                    scratch
                        .get_mut(bounds(i, width)?)
                        .ok_or_else(invalid)?
                        .fill(None);
                }
                (RollbackRowState::Deleted, None) => {}
                (RollbackRowState::Present(after), found) => {
                    if after.len() != width {
                        return Err(invalid());
                    }
                    let idx = found.or(free).ok_or_else(shortage)?;
                    slots[idx].id = receipt.row;
                    for (dst, src) in scratch
                        .get_mut(bounds(idx, width)?)
                        .ok_or_else(invalid)?
                        .iter_mut()
                        .zip(after)
                    {
                        w.step()?;
                        *dst = *src;
                    }
                }
            }
        }
        let mut count = 0usize;
        let mut after = 0u64;
        loop {
            let mut best = None::<(usize, u64)>;
            for (i, slot) in slots.iter().enumerate() {
                w.step()?;
                if slot.id > after && best.is_none_or(|(_, id)| slot.id < id) {
                    best = Some((i, slot.id));
                }
            }
            let Some((index, id)) = best else {
                break;
            };
            output_rows[count] = id;
            let target = output_values
                .get_mut(bounds(count, width)?)
                .ok_or_else(invalid)?;
            let current = scratch.get(bounds(index, width)?).ok_or_else(invalid)?;
            for (&old, dst) in input.old_fields.iter().zip(target) {
                w.step()?;
                *dst = *current.get(mapping(&input, old, w)?).ok_or_else(invalid)?;
            }
            count = count.checked_add(1).ok_or_else(shortage)?;
            after = id;
        }
        w.step()?;
        Ok(count)
    })();
    slots.fill(ReverseSlot { id: 0 });
    scratch.fill(None);
    match result {
        Ok(count) => Ok(ReversePlan {
            rows: output_rows,
            values: output_values,
            count,
            width,
        }),
        Err(e) => {
            output_rows.fill(0);
            output_values.fill(None);
            Err(e)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicBool;
    const C: RollbackContext = RollbackContext {
        scope: 1,
        old_fence: 2,
        current_fence: 3,
        schema: 4,
        complete: true,
        authorized: true,
    };
    fn fixture<'b>(
        receipts: &'b [RollbackReceipt<'b>],
        expected: &'b [(u64, u64)],
    ) -> RollbackInput<'b> {
        RollbackInput {
            observed: C,
            old_fields: &[1, 2],
            current_fields: &[2, 1],
            old_to_current: &[(1, 1), (2, 2)],
            row_ids: &[7],
            row_values: &[Some(2), Some(1)],
            first_ordinal: 5,
            expected_receipts: expected,
            receipts,
        }
    }
    #[test]
    fn exact_postcut_reverse_preserves_insert_delete() {
        let receipts = [
            RollbackReceipt {
                operation: 1,
                ordinal: 5,
                row: 7,
                before: RollbackRowState::Present(&[Some(2), Some(1)]),
                after: RollbackRowState::Present(&[Some(3), Some(1)]),
            },
            RollbackReceipt {
                operation: 2,
                ordinal: 6,
                row: 8,
                before: RollbackRowState::Deleted,
                after: RollbackRowState::Present(&[None, Some(0)]),
            },
            RollbackReceipt {
                operation: 3,
                ordinal: 7,
                row: 8,
                before: RollbackRowState::Present(&[None, Some(0)]),
                after: RollbackRowState::Deleted,
            },
        ];
        let c = AtomicBool::new(false);
        let mut w = Work::new(1000, &c);
        let mut slots = [ReverseSlot { id: 0 }; 2];
        let mut scratch = [None; 4];
        let mut rows = [0; 2];
        let mut values = [None; 4];
        let p = reverse_fixture(
            fixture(&receipts, &[(1, 5), (2, 6), (3, 7)]),
            C,
            &mut slots,
            &mut scratch,
            &mut rows,
            &mut values,
            &mut w,
        )
        .unwrap();
        assert_eq!(p.rows(), [7]);
        assert_eq!(p.values(), [Some(1), Some(3)]);
        assert_eq!(slots, [ReverseSlot { id: 0 }; 2]);
        assert_eq!(scratch, [None; 4]);
    }
    #[test]
    fn wrong_before_lost_receipt_and_midfill_refuse() {
        let bad = [RollbackReceipt {
            operation: 1,
            ordinal: 5,
            row: 7,
            before: RollbackRowState::Present(&[Some(8), Some(1)]),
            after: RollbackRowState::Deleted,
        }];
        let c = AtomicBool::new(false);
        let mut w = Work::new(1000, &c);
        let mut slots = [ReverseSlot { id: 0 }; 1];
        let mut scratch = [None; 2];
        let mut rows = [7; 1];
        let mut values = [Some(9); 2];
        assert!(reverse_fixture(
            fixture(&bad, &[(1, 5)]),
            C,
            &mut slots,
            &mut scratch,
            &mut rows,
            &mut values,
            &mut w
        )
        .is_err());
        assert_eq!(rows, [0]);
        assert_eq!(values, [None; 2]);
        assert_eq!(scratch, [None; 2]);
        assert!(reverse_fixture(
            fixture(&bad, &[]),
            C,
            &mut slots,
            &mut scratch,
            &mut rows,
            &mut values,
            &mut w
        )
        .is_err());
        let wrong = RollbackContext {
            current_fence: 9,
            ..C
        };
        assert!(reverse_fixture(
            fixture(&bad, &[(1, 5)]),
            wrong,
            &mut slots,
            &mut scratch,
            &mut rows,
            &mut values,
            &mut w
        )
        .is_err());
        let mut tiny = Work::new(15, &c);
        assert!(reverse_fixture(
            fixture(&bad, &[(1, 5)]),
            C,
            &mut slots,
            &mut scratch,
            &mut rows,
            &mut values,
            &mut tiny
        )
        .is_err());
        assert_eq!(scratch, [None; 2]);
    }
}
