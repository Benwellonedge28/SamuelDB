//! Exact Integer, sparse Decimal and Rational comparisons; no type coercion or
//! ordering through persisted bytes. All inspected magnitude/digit work charged.

use crate::{
    arithmetic, digit_count, formatting, limb, precision, BigDecimal, BigInt, BigRational, Sign,
};
use core::cmp::Ordering;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

fn rank(s: Sign) -> u8 {
    match s {
        Sign::Negative => 0,
        Sign::Zero => 1,
        Sign::Positive => 2,
    }
}
pub fn integer_cmp(a: &BigInt<'_>, b: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<Ordering> {
    g.consume_work(1)?;
    if a.sign() != b.sign() {
        return Ok(rank(a.sign()).cmp(&rank(b.sign())));
    }
    let order = limb::cmp(a.limbs(), b.limbs(), g)?;
    Ok(if a.sign() == Sign::Negative {
        order.reverse()
    } else {
        order
    })
}
pub fn decimal_cmp<'a>(
    a: &BigDecimal<'_>,
    b: &BigDecimal<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    let ac = a.coefficient();
    let bc = b.coefficient();
    g.consume_work(1)?;
    if ac.sign() != bc.sign() {
        return Ok(rank(ac.sign()).cmp(&rank(bc.sign())));
    }
    if ac.is_zero() {
        return Ok(Ordering::Equal);
    }
    let ag = digit_count::groups(ac, g)?;
    let bg = digit_count::groups(bc, g)?;
    let an = BigInt::from_u64(precision::units(ag.digits - 1)?, g)?;
    let bn = BigInt::from_u64(precision::units(bg.digits - 1)?, g)?;
    let ae = arithmetic::integer_add(a.exponent(), &an, g)?;
    let be = arithmetic::integer_add(b.exponent(), &bn, g)?;
    let mut order = integer_cmp(&ae, &be, g)?;
    if order == Ordering::Equal {
        for i in 0..ag.digits.max(bg.digits) {
            order = formatting::digit_at(&ag, i, g)?.cmp(&formatting::digit_at(&bg, i, g)?);
            if order != Ordering::Equal {
                break;
            }
        }
    }
    Ok(if ac.sign() == Sign::Negative {
        order.reverse()
    } else {
        order
    })
}
pub fn rational_cmp<'a>(
    a: &BigRational<'_>,
    b: &BigRational<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    g.consume_work(1)?;
    if a.numerator().sign() != b.numerator().sign() {
        return Ok(rank(a.numerator().sign()).cmp(&rank(b.numerator().sign())));
    }
    if a.numerator().is_zero() {
        return Ok(Ordering::Equal);
    }
    let x = arithmetic::integer_mul(a.numerator(), b.denominator(), g)?;
    let y = arithmetic::integer_mul(b.numerator(), a.denominator(), g)?;
    integer_cmp(&x, &y, g)
}
