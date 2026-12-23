//! Exact borrowed-operand Integer kernels. All candidate buffers are private;
//! the signed quotient truncates toward zero and the remainder follows dividend.

use crate::{limb, precision, BigInt, Sign};
use core::cmp::Ordering;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

fn add_signed<'a>(
    a: &BigInt<'_>,
    sa: Sign,
    b: &BigInt<'_>,
    sb: Sign,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    if sa == Sign::Zero {
        return BigInt::checked_magnitude(sb, b.limbs(), g);
    }
    if sb == Sign::Zero {
        return BigInt::checked_magnitude(sa, a.limbs(), g);
    }
    if sa == sb {
        let out = limb::add(a.limbs(), b.limbs(), g)?;
        return BigInt::from_private(sa, out, g);
    }
    match limb::cmp(a.limbs(), b.limbs(), g)? {
        Ordering::Equal => Ok(BigInt::zero()),
        Ordering::Greater => {
            let out = limb::sub(a.limbs(), b.limbs(), g)?;
            BigInt::from_private(sa, out, g)
        }
        Ordering::Less => {
            let out = limb::sub(b.limbs(), a.limbs(), g)?;
            BigInt::from_private(sb, out, g)
        }
    }
}
pub fn integer_add<'a>(
    a: &BigInt<'_>,
    b: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    // Charge the actual constant-size operand/sign inspection before any
    // domain verdict or zero shortcut, even when no limb allocation follows.
    g.consume_work(1)?;
    add_signed(a, a.sign(), b, b.sign(), g)
}
pub fn integer_sub<'a>(
    a: &BigInt<'_>,
    b: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    // Charge the actual constant-size operand/sign inspection before any
    // domain verdict or zero shortcut, even when no limb allocation follows.
    g.consume_work(1)?;
    add_signed(a, a.sign(), b, b.sign().negated(), g)
}
pub fn integer_mul<'a>(
    a: &BigInt<'_>,
    b: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    // Charge the actual constant-size operand/sign inspection before any
    // domain verdict or zero shortcut, even when no limb allocation follows.
    g.consume_work(1)?;
    if a.is_zero() || b.is_zero() {
        return Ok(BigInt::zero());
    }
    let out = limb::mul(a.limbs(), b.limbs(), g)?;
    BigInt::from_private(a.sign().product(b.sign()), out, g)
}
pub fn integer_div_rem<'a>(
    a: &BigInt<'_>,
    b: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<(BigInt<'a>, BigInt<'a>)> {
    // Charge the actual constant-size operand/sign inspection before any
    // domain verdict or zero shortcut, even when no limb allocation follows.
    g.consume_work(1)?;
    if b.is_zero() {
        return Err(precision::division_zero());
    }
    if a.is_zero() {
        return Ok((BigInt::zero(), BigInt::zero()));
    }
    if limb::cmp(a.limbs(), b.limbs(), g)? == Ordering::Less {
        return Ok((BigInt::zero(), a.copy_charged(g)?));
    }
    // Most-significant-bit long division. Shift one incoming dividend bit into
    // the private remainder; subtract the positive divisor only when it fits.
    // One extra remainder slot holds the possible bit before subtraction.
    let mut q = limb::allocate(g, a.limbs().len())?;
    let mut r = limb::allocate(
        g,
        b.limbs()
            .len()
            .checked_add(1)
            .ok_or_else(precision::overflow)?,
    )?;
    for (i, &digit) in a.limbs().iter().enumerate().rev() {
        for bit in (0..32).rev() {
            let mut carry = u64::from((digit >> bit) & 1);
            for x in r.as_mut_slice() {
                g.consume_work(1)?;
                let v = (u64::from(*x) << 1) | carry;
                *x = v as u32;
                carry = v >> 32;
            }
            if carry != 0 {
                return Err(precision::corrupt());
            }
            let n = limb::significant_len(r.as_slice(), g)?;
            if limb::cmp(&r.as_slice()[..n], b.limbs(), g)? != Ordering::Less {
                limb::sub_in_place(r.as_mut_slice(), b.limbs(), g)?;
                q.as_mut_slice()[i] |= 1_u32 << bit;
            }
        }
    }
    let q = BigInt::from_private(a.sign().product(b.sign()), q, g)?;
    let r = BigInt::from_private(a.sign(), r, g)?;
    Ok((q, r))
}
pub(crate) fn exact_quotient<'a>(
    a: &BigInt<'_>,
    b: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    let (q, r) = integer_div_rem(a, b, g)?;
    if !r.is_zero() {
        return Err(precision::corrupt());
    }
    Ok(q)
}
pub(crate) fn div_small<'a>(
    a: &BigInt<'_>,
    divisor: u32,
    g: &mut RequestGrant<'a>,
) -> Result<(BigInt<'a>, u32)> {
    if divisor == 0 {
        return Err(precision::division_zero());
    }
    if a.is_zero() {
        return Ok((BigInt::zero(), 0));
    }
    let mut out = limb::allocate(g, a.limbs().len())?;
    precision::work(g, a.limbs().len())?;
    out.as_mut_slice().copy_from_slice(a.limbs());
    let remainder = limb::div_small(out.as_mut_slice(), divisor, g)?;
    Ok((BigInt::from_private(a.sign(), out, g)?, remainder))
}
pub(crate) fn mul_small<'a>(
    a: &BigInt<'_>,
    factor: u32,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    if a.is_zero() || factor == 0 {
        return Ok(BigInt::zero());
    }
    let mut out = limb::allocate(
        g,
        a.limbs()
            .len()
            .checked_add(1)
            .ok_or_else(precision::overflow)?,
    )?;
    precision::work(g, a.limbs().len())?;
    out.as_mut_slice()[..a.limbs().len()].copy_from_slice(a.limbs());
    limb::mul_small_in_place(out.as_mut_slice(), factor, 0, g)?;
    BigInt::from_private(a.sign(), out, g)
}
pub(crate) fn gcd<'a>(
    a: &BigInt<'_>,
    b: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    let (mut x, mut y) = (a.abs_copy(g)?, b.abs_copy(g)?);
    while !y.is_zero() {
        g.consume_work(1)?;
        let (_, rem) = integer_div_rem(&x, &y, g)?;
        x = y;
        y = rem;
    }
    Ok(x)
}
