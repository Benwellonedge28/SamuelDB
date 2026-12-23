//! Canonical coefficient times ten to arbitrary-width signed exponent. Zero
//! normalizes to (0,0); trailing zero factors are removed exactly. Arithmetic
//! expansion is grant-checked, while ordering uses independent sparse digits.

use crate::{arithmetic, comparison, limb, precision, BigInt, Sign};
use core::cmp::Ordering;
use samueldb_error::Result;
use samueldb_resource::{AttemptLineage, Dimension, RequestGrant};

#[derive(Debug)]
pub struct BigDecimal<'a> {
    coefficient: BigInt<'a>,
    exponent: BigInt<'a>,
}
impl<'a> BigDecimal<'a> {
    pub const fn zero() -> Self {
        Self {
            coefficient: BigInt::zero(),
            exponent: BigInt::zero(),
        }
    }
    pub fn new(
        coefficient: &BigInt<'_>,
        exponent: &BigInt<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        g.consume_work(1)?;
        if coefficient.is_zero() {
            return Ok(Self::zero());
        }
        let mut c = coefficient.copy_charged(g)?;
        let mut removed = 0_u64;
        while limb::rem_small(c.limbs(), 10, g)? == 0 {
            let (q, r) = arithmetic::div_small(&c, 10, g)?;
            if r != 0 {
                return Err(precision::corrupt());
            }
            c = q;
            removed = removed.checked_add(1).ok_or_else(precision::overflow)?;
        }
        let e = if removed == 0 {
            exponent.copy_charged(g)?
        } else {
            let count = BigInt::from_u64(removed, g)?;
            arithmetic::integer_add(exponent, &count, g)?
        };
        Ok(Self {
            coefficient: c,
            exponent: e,
        })
    }
    /// Strict original-pair admission, never a normalization request.
    pub fn from_canonical_parts(
        coefficient: BigInt<'a>,
        exponent: BigInt<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !coefficient.same_ledger(g) || !exponent.same_ledger(g) {
            return Err(precision::invalid());
        }
        precision::work(g, 1)?;
        if coefficient.is_zero() {
            if !exponent.is_zero() {
                return Err(precision::invalid());
            }
        } else if limb::rem_small(coefficient.limbs(), 10, g)? == 0 {
            return Err(precision::invalid());
        }
        Ok(Self {
            coefficient,
            exponent,
        })
    }
    /// Fence exact original retained numeric ownership after uncertain custody.
    /// No new value, refund, publication or terminal proof.
    pub fn retain_unresolved(&mut self) {
        self.coefficient.retain_unresolved();
        self.exponent.retain_unresolved();
    }
    /// Dispose exact independent numeric member charges, even if one
    /// member refuses settlement. Never turn refusal into successful cleanup.
    pub fn release_checked(self) -> Result<()> {
        let first = self.coefficient.release_checked();
        let second = self.exponent.release_checked();
        first.and(second)
    }
    /// All charged limbs belong to the original admitted ledger.
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.coefficient.same_ledger(grant) && self.exponent.same_ledger(grant)
    }
    /// Both numeric children must belong to the same exact attempt; a
    /// same-ledger sibling or foreign backing cannot qualify this value.
    pub fn matches_attempt(&self, lineage: AttemptLineage<'a>) -> bool {
        self.coefficient.matches_attempt(lineage) && self.exponent.matches_attempt(lineage)
    }
    pub const fn coefficient(&self) -> &BigInt<'a> {
        &self.coefficient
    }
    pub const fn exponent(&self) -> &BigInt<'a> {
        &self.exponent
    }
    pub fn add<'b>(
        &self,
        other: &BigDecimal<'_>,
        g: &mut RequestGrant<'b>,
    ) -> Result<BigDecimal<'b>> {
        add_sub(self, other, false, g)
    }
    pub fn sub<'b>(
        &self,
        other: &BigDecimal<'_>,
        g: &mut RequestGrant<'b>,
    ) -> Result<BigDecimal<'b>> {
        add_sub(self, other, true, g)
    }
    pub fn mul<'b>(
        &self,
        other: &BigDecimal<'_>,
        g: &mut RequestGrant<'b>,
    ) -> Result<BigDecimal<'b>> {
        g.consume_work(1)?;
        if self.coefficient.is_zero() || other.coefficient.is_zero() {
            return Ok(BigDecimal::zero());
        }
        let c = arithmetic::integer_mul(&self.coefficient, &other.coefficient, g)?;
        let e = arithmetic::integer_add(&self.exponent, &other.exponent, g)?;
        BigDecimal::new(&c, &e, g)
    }
}
fn align<'a>(
    value: &BigInt<'_>,
    from: &BigInt<'_>,
    to: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    // Compare exact signed exponent distance to a charged representational bound
    // before converting to a native count or allocating any expanded magnitude.
    let distance = arithmetic::integer_sub(from, to, g)?;
    if distance.sign() == Sign::Negative {
        return Err(precision::corrupt());
    }
    if distance.is_zero() || value.is_zero() {
        return value.copy_charged(g);
    }
    let available = g.held().get(Dimension::WorkUnits);
    let bound = BigInt::from_u64(available, g)?;
    if comparison::integer_cmp(&distance, &bound, g)? == Ordering::Greater {
        return Err(precision::exhausted());
    }
    precision::work(g, distance.limbs().len().min(2))?;
    let steps = distance
        .as_nonnegative_u64()
        .ok_or_else(precision::exhausted)?;
    // Four bits per decimal digit is conservative. Check output span before expansion.
    let extra = steps.checked_add(7).ok_or_else(precision::overflow)? / 8;
    let span = precision::units(value.limbs().len())?
        .checked_add(extra)
        .and_then(|n| n.checked_add(1))
        .ok_or_else(precision::overflow)?;
    let bytes = span.checked_mul(4).ok_or_else(precision::overflow)?;
    if bytes > g.held().get(Dimension::MemoryBytes)
        || bytes > g.held().get(Dimension::RetainedBytes)
    {
        return Err(precision::exhausted());
    }
    let mut result = value.copy_charged(g)?;
    for _ in 0..steps {
        result = arithmetic::mul_small(&result, 10, g)?;
    }
    Ok(result)
}
fn add_sub<'a>(
    a: &BigDecimal<'_>,
    b: &BigDecimal<'_>,
    subtract: bool,
    g: &mut RequestGrant<'a>,
) -> Result<BigDecimal<'a>> {
    g.consume_work(1)?;
    if a.coefficient.is_zero() {
        let mut c = b.coefficient.copy_charged(g)?;
        if subtract {
            let sign = c.sign().negated();
            c = c.with_sign(sign)?;
        }
        return BigDecimal::new(&c, &b.exponent, g);
    }
    if b.coefficient.is_zero() {
        return BigDecimal::new(&a.coefficient, &a.exponent, g);
    }
    let target = if comparison::integer_cmp(&a.exponent, &b.exponent, g)? == Ordering::Greater {
        &b.exponent
    } else {
        &a.exponent
    };
    let x = align(&a.coefficient, &a.exponent, target, g)?;
    let y = align(&b.coefficient, &b.exponent, target, g)?;
    let c = if subtract {
        arithmetic::integer_sub(&x, &y, g)?
    } else {
        arithmetic::integer_add(&x, &y, g)?
    };
    BigDecimal::new(&c, target, g)
}

#[cfg(test)]
mod strict_wire_tests {
    use super::*;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    #[test]
    fn explicit_decimal_cleanup_releases_each_exact_member() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1024)
            .with(Dimension::RetainedBytes, 1024)
            .with(Dimension::WorkUnits, 100);
        let owner = ResourceLedger::new(bounds);
        let mut g = owner.admit(Estimate::known(bounds)).unwrap();
        let c = BigInt::from_u64(17, &mut g).unwrap();
        let e = BigInt::from_i64(-2, &mut g).unwrap();
        let value = BigDecimal::from_canonical_parts(c, e, &mut g).unwrap();
        let before = owner.snapshot().unwrap().held();
        value.release_checked().unwrap();
        let after = owner.snapshot().unwrap().held();
        assert_eq!(
            before.get(Dimension::MemoryBytes) - after.get(Dimension::MemoryBytes),
            8
        );
        assert_eq!(
            before.get(Dimension::RetainedBytes) - after.get(Dimension::RetainedBytes),
            8
        );
        drop(g);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn strict_decimal_does_not_normalize_or_adopt_foreign() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1024)
            .with(Dimension::RetainedBytes, 1024)
            .with(Dimension::WorkUnits, 16384);
        let ledger = ResourceLedger::new(bounds);
        let other = ResourceLedger::new(bounds);
        let mut g = ledger.admit(Estimate::known(bounds)).unwrap();
        let mut foreign = other.admit(Estimate::known(bounds)).unwrap();
        let ten = BigInt::from_u64(10, &mut g).unwrap();
        assert!(BigDecimal::from_canonical_parts(ten, BigInt::zero(), &mut g).is_err());
        let exp = BigInt::from_i64(-1, &mut g).unwrap();
        assert!(BigDecimal::from_canonical_parts(BigInt::zero(), exp, &mut g).is_err());
        let c = BigInt::from_u64(17, &mut foreign).unwrap();
        assert!(BigDecimal::from_canonical_parts(c, BigInt::zero(), &mut g).is_err());
        let c = BigInt::from_u64(17, &mut g).unwrap();
        let e = BigInt::from_i64(-2, &mut g).unwrap();
        let value = BigDecimal::from_canonical_parts(c, e, &mut g).unwrap();
        assert_eq!(value.coefficient().limbs(), [17]);
        assert_eq!(value.exponent().limbs(), [2]);
    }
}
