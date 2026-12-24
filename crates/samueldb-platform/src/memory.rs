//! Checked native extent planning and initialized byte backing. Resource owns
//! actual allocation/reservation and accounting. No raw Vec or uncounted
//! ownership is exposed. Borrowed views prevent dropping the owning backing.

use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, Dimension, Quantities, RequestGrant};

fn extent_overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}

fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}

fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}

/// Computes padded per-element stride and total byte extent without allocation.
/// This planner makes no promise that a byte buffer meets arbitrary alignment:
/// the selected byte allocation provider only supports u8 layout.
pub fn checked_byte_layout(count: u64, element_size: u64, alignment: u64) -> Result<usize> {
    if alignment == 0 || !alignment.is_power_of_two() || element_size == 0 {
        return Err(invalid());
    }
    let native_alignment = usize::try_from(alignment).map_err(|_| extent_overflow())?;
    let native_size = usize::try_from(element_size).map_err(|_| extent_overflow())?;
    let element = std::alloc::Layout::from_size_align(native_size, native_alignment)
        .map_err(|_| extent_overflow())?;
    let stride = element.pad_to_align().size();
    let count = usize::try_from(count).map_err(|_| extent_overflow())?;
    let bytes = stride.checked_mul(count).ok_or_else(extent_overflow)?;
    // Layout also rejects allocations beyond Rust's addressable object bound.
    std::alloc::Layout::from_size_align(bytes, native_alignment).map_err(|_| extent_overflow())?;
    Ok(bytes)
}

/// The backing and its Resource ticket cannot be released separately.
/// Allocation capacity is not the readable length; only initialized bytes
/// may be exposed. No persistence or memory erasure is represented here.
/// ```compile_fail
/// use samueldb_platform::ByteBuffer;
/// let _bytes = ByteBuffer { logical_capacity: 0, backing: () };
/// ```
/// A readable borrow cannot outlive the charged backing; no independent
/// borrowed handle can refund its allocation early.
/// ```compile_fail
/// use samueldb_platform::ByteBuffer;
/// fn premature_refund(buffer: ByteBuffer<'_>) {
///     let view = buffer.as_slice();
///     drop(buffer);
///     assert!(view.is_empty());
/// }
/// ```
pub struct ByteBuffer<'grant> {
    backing: ChargedBuffer<'grant, Vec<u8>>,
    logical_capacity: usize,
}

impl<'grant> ByteBuffer<'grant> {
    pub(crate) fn allocate(
        grant: &mut RequestGrant<'grant>,
        capacity: u64,
        output: bool,
    ) -> Result<Self> {
        let logical_capacity = checked_byte_layout(capacity, 1, 1)?;
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, capacity)
            .with(Dimension::RetainedBytes, capacity)
            .with(Dimension::OutputBytes, if output { capacity } else { 0 });
        // Resource owns split, fallible allocation, recorded actual capacity,
        // private excess rejection, disposal-before-refund and ticket lifetime.
        let backing = grant.split(bound)?.try_vector::<u8>(capacity)?;
        if backing.capacity() < logical_capacity {
            // Safe Vec reserve_exact has promised at least the requested
            // extent; this independent guard must not expose a smaller handle.
            drop(backing);
            return Err(exhausted());
        }
        Ok(Self {
            backing,
            logical_capacity,
        })
    }

    pub const fn capacity(&self) -> usize {
        self.logical_capacity
    }

    pub fn len(&self) -> usize {
        self.backing.as_slice().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub const fn actual_bytes(&self) -> u64 {
        self.backing.actual_bytes()
    }

    pub const fn held(&self) -> Quantities {
        self.backing.held()
    }

    pub fn same_ledger(&self, grant: &RequestGrant<'grant>) -> bool {
        self.backing.same_ledger(grant)
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    pub(crate) fn original_custody(&self) -> samueldb_resource::BufferCustody<'grant> {
        self.backing.custody()
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    pub(crate) fn matches_original_custody(
        &self,
        custody: samueldb_resource::BufferCustody<'grant>,
    ) -> bool {
        custody.matches(&self.backing)
    }

    pub fn as_slice(&self) -> &[u8] {
        self.backing.as_slice()
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.backing.as_mut_slice()
    }

    pub fn try_push(&mut self, byte: u8) -> Result<()> {
        if self.len() >= self.logical_capacity {
            return Err(exhausted());
        }
        self.backing.try_push(byte)
    }

    /// Whole-extent preflight ensures capacity refusal never modifies a prefix.
    /// No reallocating Vec operation is exposed; Resource has already admitted
    /// the full underlying capacity. Input/work admission is the caller's owner.
    pub fn try_extend_from_slice(&mut self, bytes: &[u8]) -> Result<()> {
        let original = self.len();
        let end = original
            .checked_add(bytes.len())
            .ok_or_else(extent_overflow)?;
        if end > self.logical_capacity || end > self.backing.capacity() {
            return Err(exhausted());
        }
        for &byte in bytes {
            if let Err(e) = self.backing.try_push(byte) {
                // Unexpected internal capacity refusal must not leave
                // partially initialized observable bytes.
                self.backing.truncate(original);
                return Err(e);
            }
        }
        Ok(())
    }

    /// Shorten the initialized extent; the allocation and ticket stay charged.
    pub fn truncate_checked(&mut self, length: usize) -> Result<()> {
        if length > self.len() {
            return Err(invalid());
        }
        self.backing.truncate(length);
        Ok(())
    }

    /// Move exactly the original backing & ticket, never a detached Vec.
    /// This is for the owning consumer that already understands Resource's
    /// bounded charged vector API; no new resource authority is minted.
    pub fn into_charged(self) -> ChargedBuffer<'grant, Vec<u8>> {
        self.backing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Estimate, ResourceLedger};

    fn bound(n: u64, output: bool) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::OutputBytes, if output { n } else { 0 })
    }

    #[test]
    fn native_layout_checked_before_allocation() {
        assert_eq!(checked_byte_layout(3, 3, 4).unwrap(), 12);
        assert_eq!(checked_byte_layout(0, 1, 1).unwrap(), 0);
        assert_eq!(
            checked_byte_layout(1, 1, 3).unwrap_err().code(),
            ErrorCode::InvalidValue
        );
        assert_eq!(
            checked_byte_layout(u64::MAX, 8, 8).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            checked_byte_layout(u64::MAX, 1, 1).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
    }

    #[test]
    fn one_short_quota_and_initialized_length() {
        let q = bound(64, false);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        assert!(ByteBuffer::allocate(&mut grant, 65, false).is_err());
        assert_eq!(grant.held(), q);
        let mut b = ByteBuffer::allocate(&mut grant, 64, false).unwrap();
        assert_eq!(b.actual_bytes(), 64);
        assert!(b.is_empty());
        b.try_extend_from_slice(b"12345678").unwrap();
        assert_eq!(b.as_slice(), b"12345678");
        let err = b.try_extend_from_slice(&[0; 57]).unwrap_err();
        assert_eq!(err.code(), ErrorCode::ResourceExhausted);
        assert_eq!(b.as_slice(), b"12345678");
        assert!(b.truncate_checked(9).is_err());
        b.truncate_checked(3).unwrap();
        assert_eq!(b.as_slice(), b"123");
        let first = b.as_slice();
        let second = b.as_slice();
        assert_eq!(owner.snapshot().unwrap().held(), q);
        assert_eq!(first, second);
        // Borrows ended; only the charged owner can now be dropped.
        drop(b);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn output_envelope_carries_all_dimensions() {
        let q = bound(4, true);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let mut b = ByteBuffer::allocate(&mut g, 4, true).unwrap();
        b.try_extend_from_slice(b"abcd").unwrap();
        assert_eq!(b.held(), q);
        assert_eq!(g.held(), Quantities::ZERO);
        assert_eq!(owner.snapshot().unwrap().held(), q);
        let moved = b.into_charged();
        assert_eq!(moved.as_slice(), b"abcd");
        assert_eq!(moved.held(), q);
        drop(moved);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn output_cannot_borrow_from_memory_dimension() {
        let q = bound(4, false);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        assert!(matches!(
            ByteBuffer::allocate(&mut g, 4, true),
            Err(e) if e.code() == ErrorCode::ResourceExhausted
        ));
        assert_eq!(g.held(), q);
    }
}
