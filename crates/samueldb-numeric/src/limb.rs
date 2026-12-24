//! Checked, budgeted magnitude primitives. No signed host overflow, wrapped borrow,
//! implicit allocating clones or out-of-span append.

use crate::{bigint::LimbBuffer, precision};
use core::cmp::Ordering;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

pub(crate) fn allocate<'a>(g: &mut RequestGrant<'a>, n: usize) -> Result<LimbBuffer<'a>> {
    precision::work(g, n)?;
    let mut m = precision::reserve_limbs(g, n)?.try_vector::<u32>(precision::units(n)?)?;
    for _ in 0..n {
        m.try_push(0)?;
    }
    Ok(m)
}
pub(crate) fn significant_len(a: &[u32], g: &mut RequestGrant<'_>) -> Result<usize> {
    for (i, x) in a.iter().enumerate().rev() {
        g.consume_work(1)?;
        if *x != 0 {
            return i.checked_add(1).ok_or_else(precision::overflow);
        }
    }
    Ok(0)
}
pub(crate) fn cmp(a: &[u32], b: &[u32], g: &mut RequestGrant<'_>) -> Result<Ordering> {
    g.consume_work(1)?;
    match a.len().cmp(&b.len()) {
        Ordering::Equal => {
            for (x, y) in a.iter().zip(b).rev() {
                g.consume_work(1)?;
                match x.cmp(y) {
                    Ordering::Equal => {}
                    x => return Ok(x),
                }
            }
            Ok(Ordering::Equal)
        }
        op => Ok(op),
    }
}
pub(crate) fn add<'a>(a: &[u32], b: &[u32], g: &mut RequestGrant<'a>) -> Result<LimbBuffer<'a>> {
    let n = a.len().max(b.len());
    let mut out = allocate(g, n.checked_add(1).ok_or_else(precision::overflow)?)?;
    let mut carry = 0_u64;
    for (i, slot) in out.as_mut_slice()[..n].iter_mut().enumerate() {
        g.consume_work(1)?;
        let total = u64::from(*a.get(i).unwrap_or(&0)) + u64::from(*b.get(i).unwrap_or(&0)) + carry;
        *slot = total as u32;
        carry = total >> 32;
    }
    out.as_mut_slice()[n] = carry as u32;
    Ok(out)
}
pub(crate) fn sub_in_place(a: &mut [u32], b: &[u32], g: &mut RequestGrant<'_>) -> Result<()> {
    let mut borrow = 0_u64;
    if b.len() > a.len() {
        return Err(precision::corrupt());
    }
    for (i, slot) in a.iter_mut().enumerate() {
        g.consume_work(1)?;
        let left = u64::from(*slot);
        let right = u64::from(*b.get(i).unwrap_or(&0)) + borrow;
        if left >= right {
            *slot = (left - right) as u32;
            borrow = 0;
        } else {
            *slot = ((1_u64 << 32) + left - right) as u32;
            borrow = 1;
        }
    }
    if borrow != 0 {
        return Err(precision::corrupt());
    }
    Ok(())
}
pub(crate) fn sub<'a>(a: &[u32], b: &[u32], g: &mut RequestGrant<'a>) -> Result<LimbBuffer<'a>> {
    let mut out = allocate(g, a.len())?;
    precision::work(g, a.len())?;
    out.as_mut_slice().copy_from_slice(a);
    sub_in_place(out.as_mut_slice(), b, g)?;
    Ok(out)
}
pub(crate) fn mul<'a>(a: &[u32], b: &[u32], g: &mut RequestGrant<'a>) -> Result<LimbBuffer<'a>> {
    let mut out = allocate(
        g,
        a.len()
            .checked_add(b.len())
            .ok_or_else(precision::overflow)?,
    )?;
    let slice = out.as_mut_slice();
    for (i, x) in a.iter().enumerate() {
        let mut carry = 0_u64;
        for (j, y) in b.iter().enumerate() {
            g.consume_work(1)?;
            let k = i.checked_add(j).ok_or_else(precision::overflow)?;
            let n = u64::from(*x) * u64::from(*y) + u64::from(slice[k]) + carry;
            slice[k] = n as u32;
            carry = n >> 32;
        }
        g.consume_work(1)?;
        slice[i.checked_add(b.len()).ok_or_else(precision::overflow)?] = carry as u32;
    }
    Ok(out)
}
pub(crate) fn div_small(a: &mut [u32], d: u32, g: &mut RequestGrant<'_>) -> Result<u32> {
    if d == 0 {
        return Err(precision::division_zero());
    }
    let mut r = 0_u64;
    for x in a.iter_mut().rev() {
        g.consume_work(1)?;
        let n = (r << 32) | u64::from(*x);
        *x = (n / u64::from(d)) as u32;
        r = n % u64::from(d);
    }
    Ok(r as u32)
}
/// Remove complete exact factors from one private, nonzero magnitude. The
/// caller owns this scratch even if a charged division is interrupted.
pub(crate) fn strip_factors(
    a: &mut LimbBuffer<'_>,
    factor: u32,
    g: &mut RequestGrant<'_>,
) -> Result<u64> {
    if factor < 2 || a.as_slice().is_empty() {
        return Err(precision::corrupt());
    }
    let mut count = 0u64;
    while rem_small(a.as_slice(), factor, g)? == 0 {
        if div_small(a.as_mut_slice(), factor, g)? != 0 {
            return Err(precision::corrupt());
        }
        let n = significant_len(a.as_slice(), g)?;
        if n == 0 {
            return Err(precision::corrupt());
        }
        a.truncate(n);
        count = count.checked_add(1).ok_or_else(precision::overflow)?;
    }
    Ok(count)
}
pub(crate) fn mul_small_in_place(
    a: &mut [u32],
    factor: u32,
    add: u32,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    let mut carry = u64::from(add);
    for x in a {
        g.consume_work(1)?;
        let v = u64::from(*x) * u64::from(factor) + carry;
        *x = v as u32;
        carry = v >> 32;
    }
    if carry != 0 {
        return Err(precision::corrupt());
    }
    Ok(())
}
pub(crate) fn rem_small(a: &[u32], d: u32, g: &mut RequestGrant<'_>) -> Result<u32> {
    if d == 0 {
        return Err(precision::division_zero());
    }
    let mut rem = 0_u64;
    for x in a.iter().rev() {
        g.consume_work(1)?;
        rem = ((rem << 32) | u64::from(*x)) % u64::from(d);
    }
    Ok(rem as u32)
}
