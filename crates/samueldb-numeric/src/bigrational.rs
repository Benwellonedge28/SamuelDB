//! Exact normalized numerator and strictly positive denominator. Constructor
//! rejects zero denominator before normalization and uses Euclidean gcd.
//! Addition uses denominator gcd; multiplication and division cross-cancel.

use crate::{arithmetic, precision, BigInt, Sign};
use samueldb_error::Result;
use samueldb_resource::{AttemptLineage, RequestGrant};

#[derive(Debug)]
pub struct BigRational<'a> {
    numerator: BigInt<'a>,
    denominator: BigInt<'a>,
}
impl<'a> BigRational<'a> {
    pub fn new(n: &BigInt<'_>, d: &BigInt<'_>, g: &mut RequestGrant<'a>) -> Result<Self> {
        g.consume_work(1)?;
        if d.is_zero() {
            return Err(precision::division_zero());
        }
        if n.is_zero() {
            return Self::zero(g);
        }
        let divisor = arithmetic::gcd(n, d, g)?;
        let mut n = arithmetic::exact_quotient(n, &divisor, g)?;
        let mut d = arithmetic::exact_quotient(d, &divisor, g)?;
        if d.sign() == Sign::Negative {
            let sign = n.sign().negated();
            n = n.with_sign(sign)?;
            d = d.with_sign(Sign::Positive)?;
        }
        Ok(Self {
            numerator: n,
            denominator: d,
        })
    }
    /// Strict original-pair admission, never denominator-sign or gcd repair.
    pub fn from_canonical_parts(
        numerator: BigInt<'a>,
        denominator: BigInt<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let checked = (|| {
            if !numerator.same_ledger(g) || !denominator.same_ledger(g) {
                return Err(precision::invalid());
            }
            precision::work(g, 1)?;
            if denominator.sign() != Sign::Positive {
                return Err(precision::invalid());
            }
            if numerator.is_zero() {
                if denominator.limbs() != [1] {
                    return Err(precision::invalid());
                }
            } else {
                let divisor = arithmetic::gcd(&numerator, &denominator, g)?;
                let canonical = divisor.limbs() == [1];
                divisor.release_checked()?;
                if !canonical {
                    return Err(precision::invalid());
                }
            }
            Ok(())
        })();
        if let Err(e) = checked {
            numerator
                .release_checked()
                .and(denominator.release_checked())?;
            return Err(e);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }
    fn zero(g: &mut RequestGrant<'a>) -> Result<Self> {
        Ok(Self {
            numerator: BigInt::zero(),
            denominator: BigInt::from_u64(1, g)?,
        })
    }
    /// Fence exact original retained numeric ownership after uncertain custody.
    /// No new value, refund, publication or terminal proof.
    pub fn retain_unresolved(&mut self) {
        self.numerator.retain_unresolved();
        self.denominator.retain_unresolved();
    }
    /// Dispose exact independent numeric member charges, even if one
    /// member refuses settlement. Never turn refusal into successful cleanup.
    pub fn release_checked(self) -> Result<()> {
        let first = self.numerator.release_checked();
        let second = self.denominator.release_checked();
        first.and(second)
    }
    /// All charged limbs belong to the original admitted ledger.
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.numerator.same_ledger(grant) && self.denominator.same_ledger(grant)
    }
    /// Both numeric children must belong to the same exact attempt; a
    /// same-ledger sibling or foreign backing cannot qualify this value.
    pub fn matches_attempt(&self, lineage: AttemptLineage<'a>) -> bool {
        self.numerator.matches_attempt(lineage) && self.denominator.matches_attempt(lineage)
    }
    pub const fn numerator(&self) -> &BigInt<'a> {
        &self.numerator
    }
    pub const fn denominator(&self) -> &BigInt<'a> {
        &self.denominator
    }
    pub fn add<'b>(
        &self,
        other: &BigRational<'_>,
        g: &mut RequestGrant<'b>,
    ) -> Result<BigRational<'b>> {
        g.consume_work(1)?;
        let shared = arithmetic::gcd(&self.denominator, &other.denominator, g)?;
        let a = arithmetic::exact_quotient(&self.denominator, &shared, g)?;
        let b = arithmetic::exact_quotient(&other.denominator, &shared, g)?;
        let x = arithmetic::integer_mul(&self.numerator, &b, g)?;
        let y = arithmetic::integer_mul(&other.numerator, &a, g)?;
        let n = arithmetic::integer_add(&x, &y, g)?;
        let d = arithmetic::integer_mul(&self.denominator, &b, g)?;
        BigRational::new(&n, &d, g)
    }
    pub fn mul<'b>(
        &self,
        other: &BigRational<'_>,
        g: &mut RequestGrant<'b>,
    ) -> Result<BigRational<'b>> {
        g.consume_work(1)?;
        if self.numerator.is_zero() || other.numerator.is_zero() {
            return BigRational::zero(g);
        }
        cross_product(
            &self.numerator,
            &self.denominator,
            &other.numerator,
            &other.denominator,
            g,
        )
    }
    pub fn div<'b>(
        &self,
        other: &BigRational<'_>,
        g: &mut RequestGrant<'b>,
    ) -> Result<BigRational<'b>> {
        g.consume_work(1)?;
        if other.numerator.is_zero() {
            return Err(precision::division_zero());
        }
        if self.numerator.is_zero() {
            return BigRational::zero(g);
        }
        cross_product(
            &self.numerator,
            &self.denominator,
            &other.denominator,
            &other.numerator,
            g,
        )
    }
}
fn cross_product<'a>(
    an: &BigInt<'_>,
    ad: &BigInt<'_>,
    bn: &BigInt<'_>,
    bd: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigRational<'a>> {
    let g1 = arithmetic::gcd(an, bd, g)?;
    let g2 = arithmetic::gcd(bn, ad, g)?;
    let x = arithmetic::exact_quotient(an, &g1, g)?;
    let y = arithmetic::exact_quotient(bd, &g1, g)?;
    let u = arithmetic::exact_quotient(bn, &g2, g)?;
    let v = arithmetic::exact_quotient(ad, &g2, g)?;
    let mut n = arithmetic::integer_mul(&x, &u, g)?;
    let mut d = arithmetic::integer_mul(&v, &y, g)?;
    if d.sign() == Sign::Negative {
        let sign = n.sign().negated();
        n = n.with_sign(sign)?;
        d = d.with_sign(Sign::Positive)?;
    }
    // Both input fractions are reduced; the two independent cross cancellations
    // establish coprimality of products. No extra approximation or host cast.
    Ok(BigRational {
        numerator: n,
        denominator: d,
    })
}

#[cfg(test)]
mod strict_wire_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn explicit_rational_cleanup_releases_each_exact_member() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8192)
            .with(Dimension::RetainedBytes, 8192)
            .with(Dimension::WorkUnits, 65536);
        let owner = ResourceLedger::new(bounds);
        let mut g = owner.admit(Estimate::known(bounds)).unwrap();
        let n = BigInt::from_i64(-1, &mut g).unwrap();
        let d = BigInt::from_i64(3, &mut g).unwrap();
        let value = BigRational::from_canonical_parts(n, d, &mut g).unwrap();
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
    fn strict_rational_requires_positive_reduced_denominator() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8192)
            .with(Dimension::RetainedBytes, 8192)
            .with(Dimension::WorkUnits, 65536);
        let ledger = ResourceLedger::new(bounds);
        let other = ResourceLedger::new(bounds);
        let mut g = ledger.admit(Estimate::known(bounds)).unwrap();
        let mut foreign = other.admit(Estimate::known(bounds)).unwrap();
        for (a, b) in [(2, 4), (1, 0), (1, -2), (0, 2)] {
            let n = BigInt::from_i64(a, &mut g).unwrap();
            let d = BigInt::from_i64(b, &mut g).unwrap();
            assert!(BigRational::from_canonical_parts(n, d, &mut g).is_err());
            assert_eq!(ledger.snapshot().unwrap().held(), g.held());
        }
        let n = BigInt::from_i64(1, &mut foreign).unwrap();
        let d = BigInt::from_i64(3, &mut g).unwrap();
        assert!(BigRational::from_canonical_parts(n, d, &mut g).is_err());
        assert_eq!(ledger.snapshot().unwrap().held(), g.held());
        assert_eq!(other.snapshot().unwrap().held(), foreign.held());
        let n = BigInt::from_i64(-1, &mut g).unwrap();
        let d = BigInt::from_i64(3, &mut g).unwrap();
        let value = BigRational::from_canonical_parts(n, d, &mut g).unwrap();
        assert_eq!(value.numerator().sign(), Sign::Negative);
        assert_eq!(value.denominator().limbs(), [3]);
    }
}
