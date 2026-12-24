//! # Ownership
//! Native sign and canonical little-endian u32 magnitude, in exact moved custody.
//! # Invariants
//! Zero has no backing limbs. Highest nonzero limb is always nonzero.
//! # Resource safety
//! No infallible Clone or Copy; explicit charged copy only.

use crate::{limb, precision, Sign};
use samueldb_error::Result;
use samueldb_resource::{AttemptLineage, ChargedBuffer, RequestGrant};

pub(crate) type LimbBuffer<'a> = ChargedBuffer<'a, Vec<u32>>;

/// No infallible owning clone is exposed.
/// ```compile_fail
/// fn require_clone<T: Clone>() {}
/// require_clone::<samueldb_numeric::BigInt<'static>>();
/// ```
pub struct BigInt<'a> {
    sign: Sign,
    magnitude: Option<LimbBuffer<'a>>,
}

impl core::fmt::Debug for BigInt<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("BigInt")
            .field("sign", &self.sign)
            .field("limb_count", &self.limbs().len())
            .finish()
    }
}

impl<'a> BigInt<'a> {
    pub const fn zero() -> Self {
        Self {
            sign: Sign::Zero,
            magnitude: None,
        }
    }
    /// Fence exact original retained numeric ownership after uncertain custody.
    /// No new value, refund, publication or terminal proof.
    pub fn retain_unresolved(&mut self) {
        if let Some(backing) = self.magnitude.as_mut() {
            backing.retain_unresolved();
        }
    }
    /// Dispose only this value's exact independently charged limb backing.
    pub fn release_checked(self) -> Result<()> {
        match self.magnitude {
            Some(backing) => backing.release_checked(),
            None => Ok(()),
        }
    }
    pub const fn sign(&self) -> Sign {
        self.sign
    }
    pub fn is_zero(&self) -> bool {
        self.sign == Sign::Zero
    }
    /// Exact backing owner check; canonical zero holds no backing.
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.magnitude
            .as_ref()
            .is_none_or(|backing| backing.same_ledger(grant))
    }
    /// Verify exact admitted attempt lineage for every retained limb backing.
    /// Canonical zero has no backing to misattribute; owning result envelopes
    /// must still independently prove their original attempt custody.
    pub fn matches_attempt(&self, lineage: AttemptLineage<'a>) -> bool {
        self.magnitude
            .as_ref()
            .is_none_or(|backing| lineage.matches_buffer(backing))
    }
    pub fn limbs(&self) -> &[u32] {
        self.magnitude.as_ref().map_or(&[], |m| m.as_slice())
    }

    /// Strict checked native constructor. No noncanonical limb state is admitted.
    pub fn from_limbs(sign: Sign, limbs: &[u32], grant: &mut RequestGrant<'a>) -> Result<Self> {
        let input_bytes = limbs.len().checked_mul(4).ok_or_else(precision::overflow)?;
        precision::check_raw_input(grant, input_bytes)?;
        Self::checked_magnitude(sign, limbs, grant)
    }
    /// Move native limbs already materialized in admitted charged backing.
    /// This is not raw-input authorization; the producer must check original
    /// byte extent and charge the conversion before calling. No normalization.
    pub fn from_admitted_limbs(
        sign: Sign,
        magnitude: ChargedBuffer<'a, Vec<u32>>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let checked = (|| {
            if !magnitude.same_ledger(grant) {
                return Err(precision::invalid());
            }
            precision::work(grant, magnitude.as_slice().len())?;
            if magnitude.as_slice().is_empty() {
                return if sign == Sign::Zero {
                    Ok(false)
                } else {
                    Err(precision::invalid())
                };
            }
            if sign == Sign::Zero || magnitude.as_slice().last() == Some(&0) {
                return Err(precision::invalid());
            }
            Ok(true)
        })();
        match checked {
            Ok(true) => {}
            Ok(false) => {
                magnitude.release_checked()?;
                return Ok(Self::zero());
            }
            Err(e) => {
                magnitude.release_checked()?;
                return Err(e);
            }
        }
        Ok(Self {
            sign,
            magnitude: Some(magnitude),
        })
    }
    pub(crate) fn checked_magnitude(
        sign: Sign,
        limbs: &[u32],
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        precision::work(grant, limbs.len())?;
        if limbs.is_empty() {
            return if sign == Sign::Zero {
                Ok(Self::zero())
            } else {
                Err(precision::invalid())
            };
        }
        if sign == Sign::Zero || limbs.last() == Some(&0) {
            return Err(precision::invalid());
        }
        let mut m = limb::allocate(grant, limbs.len())?;
        m.as_mut_slice().copy_from_slice(limbs);
        Ok(Self {
            sign,
            magnitude: Some(m),
        })
    }
    pub fn from_u64(n: u64, grant: &mut RequestGrant<'a>) -> Result<Self> {
        if n == 0 {
            return Ok(Self::zero());
        }
        let a = [n as u32, (n >> 32) as u32];
        let len = if a[1] == 0 { 1 } else { 2 };
        Self::checked_magnitude(Sign::Positive, &a[..len], grant)
    }
    pub fn from_i64(n: i64, grant: &mut RequestGrant<'a>) -> Result<Self> {
        let mut value = Self::from_u64(n.unsigned_abs(), grant)?;
        if n < 0 {
            value.sign = Sign::Negative;
        }
        Ok(value)
    }
    pub fn copy_charged<'b>(&self, grant: &mut RequestGrant<'b>) -> Result<BigInt<'b>> {
        BigInt::checked_magnitude(self.sign, self.limbs(), grant)
    }
    pub(crate) fn abs_copy<'b>(&self, grant: &mut RequestGrant<'b>) -> Result<BigInt<'b>> {
        if self.is_zero() {
            return Ok(BigInt::zero());
        }
        BigInt::checked_magnitude(Sign::Positive, self.limbs(), grant)
    }
    pub(crate) fn with_sign(mut self, sign: Sign) -> Result<Self> {
        if !self.is_zero() {
            if sign == Sign::Zero {
                return Err(precision::corrupt());
            }
            self.sign = sign;
        }
        Ok(self)
    }
    pub(crate) fn from_private(
        sign: Sign,
        mut magnitude: LimbBuffer<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let n = match limb::significant_len(magnitude.as_slice(), grant) {
            Ok(0) => {
                magnitude.release_checked()?;
                return Ok(Self::zero());
            }
            Ok(n) if sign != Sign::Zero => n,
            Ok(_) => {
                magnitude.release_checked()?;
                return Err(precision::corrupt());
            }
            Err(e) => {
                magnitude.release_checked()?;
                return Err(e);
            }
        };
        magnitude.truncate(n);
        Ok(Self {
            sign,
            magnitude: Some(magnitude),
        })
    }
    pub(crate) fn as_nonnegative_u64(&self) -> Option<u64> {
        if self.sign == Sign::Negative || self.limbs().len() > 2 {
            return None;
        }
        Some(
            u64::from(*self.limbs().first().unwrap_or(&0))
                | (u64::from(*self.limbs().get(1).unwrap_or(&0)) << 32),
        )
    }
}

#[cfg(test)]
mod strict_wire_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn explicit_integer_release_refunds_only_original_backing() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 64)
            .with(Dimension::RetainedBytes, 64)
            .with(Dimension::WorkUnits, 100);
        let owner = ResourceLedger::new(bounds);
        let mut g = owner.admit(Estimate::known(bounds)).unwrap();
        let value = BigInt::from_u64(5, &mut g).unwrap();
        let original = g.held();
        let before = owner.snapshot().unwrap().held();
        value.release_checked().unwrap();
        assert_eq!(g.held(), original);
        let after = owner.snapshot().unwrap().held();
        assert_eq!(
            before.get(Dimension::MemoryBytes) - after.get(Dimension::MemoryBytes),
            4
        );
        assert_eq!(
            before.get(Dimension::RetainedBytes) - after.get(Dimension::RetainedBytes),
            4
        );
        drop(g);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn admitted_native_limbs_move_exact_backing_and_reject_foreign() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 64)
            .with(Dimension::RetainedBytes, 64)
            .with(Dimension::WorkUnits, 100);
        let ledger = ResourceLedger::new(bounds);
        let foreign = ResourceLedger::new(bounds);
        let mut grant = ledger.admit(Estimate::known(bounds)).unwrap();
        let mut other = foreign.admit(Estimate::known(bounds)).unwrap();
        let mut limbs = grant.try_retained_vector::<u32>(1).unwrap();
        limbs.try_push(17).unwrap();
        let value = BigInt::from_admitted_limbs(Sign::Positive, limbs, &mut grant).unwrap();
        assert_eq!(value.limbs(), [17]);
        assert!(value.same_ledger(&grant));
        let mut limbs = other.try_retained_vector::<u32>(1).unwrap();
        limbs.try_push(17).unwrap();
        assert!(BigInt::from_admitted_limbs(Sign::Positive, limbs, &mut grant).is_err());
        assert_eq!(foreign.snapshot().unwrap().held(), other.held());
        value.release_checked().unwrap();
        let mut limbs = grant.try_retained_vector::<u32>(1).unwrap();
        limbs.try_push(0).unwrap();
        assert!(BigInt::from_admitted_limbs(Sign::Negative, limbs, &mut grant).is_err());
        assert_eq!(ledger.snapshot().unwrap().held(), grant.held());
        let empty = grant.try_retained_vector::<u32>(0).unwrap();
        assert!(BigInt::from_admitted_limbs(Sign::Zero, empty, &mut grant)
            .unwrap()
            .is_zero());
        assert_eq!(ledger.snapshot().unwrap().held(), grant.held());
        grant.release_checked().unwrap();
        other.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
