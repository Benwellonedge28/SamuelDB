//! Canonical nullable i128 fixed scalar fixture codec.
use crate::invalid;
use samueldb_error::Result;
pub(crate) fn bitmap_len(count: usize) -> usize {
    count / 8 + usize::from(!count.is_multiple_of(8))
}
pub(crate) fn length(count: usize) -> Result<usize> {
    count
        .checked_mul(24)
        .and_then(|x| x.checked_add(40))
        .and_then(|x| x.checked_add(bitmap_len(count)))
        .ok_or_else(invalid)
}
pub(crate) fn check_bitmap(bitmap: &[u8], count: usize) -> Result<()> {
    if bitmap.len() != bitmap_len(count) {
        return Err(invalid());
    }
    let rem = count % 8;
    if rem != 0 && bitmap.last().is_some_and(|b| *b >> rem != 0) {
        return Err(invalid());
    }
    Ok(())
}
pub(crate) fn value(bitmap: &[u8], values: &[u8], i: usize) -> Result<Option<i128>> {
    let at = i.checked_mul(16).ok_or_else(invalid)?;
    let v = i128::from_be_bytes(
        values
            .get(at..at + 16)
            .ok_or_else(invalid)?
            .try_into()
            .map_err(|_| invalid())?,
    );
    if bitmap.get(i / 8).ok_or_else(invalid)? & (1 << (i % 8)) != 0 {
        Ok(Some(v))
    } else if v == 0 {
        Ok(None)
    } else {
        Err(invalid())
    }
}
