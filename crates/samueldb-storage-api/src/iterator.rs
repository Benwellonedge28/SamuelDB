//! Exact physical member copy bounds. These coordinates are inert, not pin or
//! complete logical page evidence. Owner validates scope before calling.
use crate::error::{exhausted, invalid, Result};
pub type MemberOrdinal = u64;
pub type CheckedMemberCount = u64;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckedExtent {
    pub copied_bytes: u64,
    pub next_offset: u64,
    pub total_member_bytes: u64,
}
impl CheckedExtent {
    pub fn for_copy(total: u64, offset: u64, output_len: usize) -> Result<Self> {
        let remaining = total.checked_sub(offset).ok_or_else(invalid)?;
        let output = u64::try_from(output_len).map_err(|_| exhausted())?;
        let copied = remaining.min(output);
        let next = offset.checked_add(copied).ok_or_else(invalid)?;
        Ok(Self {
            copied_bytes: copied,
            next_offset: next,
            total_member_bytes: total,
        })
    }
    pub const fn copied_bytes(self) -> u64 {
        self.copied_bytes
    }
    pub const fn next_offset(self) -> u64 {
        self.next_offset
    }
    pub const fn total_member_bytes(self) -> u64 {
        self.total_member_bytes
    }
    pub const fn complete(self) -> bool {
        self.next_offset == self.total_member_bytes
    }
}
/// Logical page capacity preflight only after actual scope/clock check. No
/// completion assertion or cursor creation here.
pub fn admit_page_capacity(requested: u64, effective: u64) -> Result<u64> {
    if requested == 0 {
        return Err(invalid());
    }
    if effective == 0 {
        return Err(exhausted());
    }
    Ok(requested.min(effective))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_chunks_and_invalid_offset() {
        let mut offset = 0;
        for n in [4, 4, 1] {
            let e = CheckedExtent::for_copy(9, offset, 4).unwrap();
            assert_eq!(e.copied_bytes(), n);
            offset = e.next_offset();
        }
        assert_eq!(offset, 9);
        assert!(CheckedExtent::for_copy(9, 10, 4).is_err());
        assert_eq!(CheckedExtent::for_copy(9, 3, 0).unwrap().next_offset(), 3);
        assert!(CheckedExtent::for_copy(9, 9, 0).unwrap().complete());
    }
    #[test]
    fn page_preflight_separates_zero() {
        assert_eq!(
            admit_page_capacity(0, 0).unwrap_err().code(),
            crate::error::ErrorCode::InvalidValue
        );
        assert_eq!(
            admit_page_capacity(1, 0).unwrap_err().code(),
            crate::error::ErrorCode::ResourceExhausted
        );
        assert_eq!(admit_page_capacity(9, 4).unwrap(), 4);
    }
}
