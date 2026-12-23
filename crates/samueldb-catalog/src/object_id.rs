//! Logical user identity, not a live capability. The allocation cursor is
//! incarnation-local and is never copied into a rollbackable descriptor root.
use samueldb_error::{ErrorCode, Result};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ObjectId([u8; 16]);

impl ObjectId {
    pub const fn bytes(self) -> [u8; 16] {
        self.0
    }
}

pub(crate) struct IdSequence(Option<u128>);
impl IdSequence {
    pub(crate) const fn new() -> Self {
        Self(Some(2))
    }
    pub(crate) fn issue(&mut self) -> Result<ObjectId> {
        let next = self.0.ok_or_else(crate::overflow)?;
        self.0 = next.checked_add(1);
        Ok(ObjectId(next.to_be_bytes()))
    }
    pub(crate) fn available(&self) -> Result<()> {
        self.0
            .map(|_| ())
            .ok_or_else(|| crate::error(ErrorCode::ResourceExhausted))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation_does_not_rewind_and_max_is_last() {
        let mut seq = IdSequence::new();
        assert_eq!(seq.issue().unwrap().bytes(), 2u128.to_be_bytes());
        // Dropping a provisional result does not roll back the sequence.
        assert_eq!(seq.issue().unwrap().bytes(), 3u128.to_be_bytes());
        let mut last = IdSequence(Some(u128::MAX));
        assert_eq!(last.issue().unwrap().bytes(), [255; 16]);
        assert_eq!(
            last.issue().unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert!(last.available().is_err());
    }
}

/// Inert proposed H+1 bytes from an independently admitted mode3 allocation
/// high-water (H). This is NOT an ObjectId, reservation or publication token;
/// actual durable owner may only burn it after barrier-qualified reachability.
#[cfg(feature = "d1c-id1")]
#[derive(Debug, Eq, PartialEq)]
pub struct Id1Candidate([u8; 16]);
#[cfg(feature = "d1c-id1")]
impl Id1Candidate {
    pub const fn bytes(&self) -> [u8; 16] {
        self.0
    }
}
#[cfg(feature = "d1c-id1")]
pub fn plan_id1_candidate(admitted_h: u128) -> Result<Id1Candidate> {
    if admitted_h == 0 {
        return Err(crate::error(ErrorCode::InvalidValue));
    }
    let next = admitted_h.checked_add(1).ok_or_else(crate::overflow)?;
    Ok(Id1Candidate(next.to_be_bytes()))
}
#[cfg(all(test, feature = "d1c-id1"))]
mod durable_tests {
    use super::*;
    #[test]
    fn candidate_exact_big_endian_no_wrap() {
        assert_eq!(plan_id1_candidate(1).unwrap().bytes(), 2u128.to_be_bytes());
        assert_eq!(
            plan_id1_candidate(u128::MAX - 1).unwrap().bytes(),
            [255; 16]
        );
        assert_eq!(
            plan_id1_candidate(u128::MAX).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            plan_id1_candidate(0).unwrap_err().code(),
            ErrorCode::InvalidValue
        );
    }
}
