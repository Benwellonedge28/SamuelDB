//! G1-V whole-token ASCII Integer grammar. Reject plus, padding, Unicode minus
//! and noncanonical leading zeros; unique zero accepts ASCII -0.

use crate::{limb, precision, BigInt, Sign};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

pub fn parse_integer<'a>(text: &[u8], grant: &mut RequestGrant<'a>) -> Result<BigInt<'a>> {
    precision::check_raw_input(grant, text.len())?;
    let mut sign = Sign::Positive;
    let mut start = 0_usize;
    let mut first_zero = false;
    for (i, observed) in text.iter().enumerate() {
        grant.consume_work(1)?;
        let byte = *observed;
        if i == 0 && byte == b'-' {
            sign = Sign::Negative;
            start = 1;
            continue;
        }
        if !byte.is_ascii_digit() {
            return Err(precision::invalid());
        }
        if i == start {
            first_zero = byte == b'0';
        } else if first_zero {
            return Err(precision::invalid());
        }
    }
    let digits = &text[start..];
    if digits.is_empty() {
        return Err(precision::invalid());
    }
    if first_zero {
        return Ok(BigInt::zero());
    }
    let bits = digits
        .len()
        .checked_mul(4)
        .ok_or_else(precision::overflow)?;
    let n = bits.checked_add(31).ok_or_else(precision::overflow)? / 32;
    let mut result = limb::allocate(grant, n)?;
    for digit in digits {
        grant.consume_work(1)?;
        limb::mul_small_in_place(result.as_mut_slice(), 10, u32::from(*digit - b'0'), grant)?;
    }
    BigInt::from_private(sign, result, grant)
}
