//! Checked catalog succession; independent from logical object allocation.
use samueldb_error::{ErrorCode, Result};
pub(crate) fn successor(current: u64, expected: u64, frontier: u64) -> Result<u64> {
    if current != expected {
        return Err(crate::error(ErrorCode::Serialization));
    }
    // This is representability only. Actual frontier ownership is external.
    frontier.checked_add(1).ok_or_else(crate::overflow)?;
    current.checked_add(1).ok_or_else(crate::overflow)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checked_independent_successors() {
        assert_eq!(successor(7, 7, 12).unwrap(), 8);
        assert_eq!(
            successor(7, 6, 12).unwrap_err().code(),
            ErrorCode::Serialization
        );
        assert_eq!(
            successor(u64::MAX, u64::MAX, 12).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert!(successor(7, 7, u64::MAX).is_err());
    }
}
