//! Explicit exact Rational→Decimal. Only a fully proved factorization with
//! remaining denominator different from one is NonTerminating; exhausted work
//! refuses separately, without inferring a mathematical verdict.

use crate::{arithmetic, limb, precision, BigDecimal, BigInt, BigRational, Sign};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;

pub fn rational_to_decimal_exact<'a>(
    value: &BigRational<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigDecimal<'a>> {
    g.consume_work(1)?;
    if value.numerator().is_zero() {
        return Ok(BigDecimal::zero());
    }
    let mut d = value.denominator().copy_charged(g)?;
    let (mut twos, mut fives) = (0_u64, 0_u64);
    while limb::rem_small(d.limbs(), 2, g)? == 0 {
        let (q, r) = arithmetic::div_small(&d, 2, g)?;
        if r != 0 {
            return Err(precision::corrupt());
        }
        d = q;
        twos = twos.checked_add(1).ok_or_else(precision::overflow)?;
    }
    while limb::rem_small(d.limbs(), 5, g)? == 0 {
        let (q, r) = arithmetic::div_small(&d, 5, g)?;
        if r != 0 {
            return Err(precision::corrupt());
        }
        d = q;
        fives = fives.checked_add(1).ok_or_else(precision::overflow)?;
    }
    precision::work(g, d.limbs().len().min(2))?;
    if d.as_nonnegative_u64() != Some(1) {
        return Err(G1vError::refusal(
            ErrorCode::NonTerminating,
            OperationPhase::Validation,
        ));
    }
    let s = twos.max(fives);
    let mut c = value.numerator().copy_charged(g)?;
    for _ in 0..s - twos {
        c = arithmetic::mul_small(&c, 2, g)?;
    }
    for _ in 0..s - fives {
        c = arithmetic::mul_small(&c, 5, g)?;
    }
    let e = BigInt::from_u64(s, g)?.with_sign(Sign::Negative)?;
    BigDecimal::new(&c, &e, g)
}

/// Explicit Decimal quantization intent for the exact-only G1-V refusal
/// boundary. Quantum is the signed power-of-ten exponent, not presentation
/// metadata. Borrowed numeric inputs confer no additional capability.
pub enum DecimalQuantizationRequest<'v, 'number, 'quantum> {
    HalfEven {
        value: &'v BigDecimal<'number>,
        quantum: &'v BigInt<'quantum>,
    },
}

/// G1-V does not admit any positive rounded operation. Reject the named
/// mode before reading either operand, consuming work or acquiring output
/// backing. This is not a rounding implementation or capability offer.
pub fn quantize_decimal<'a>(
    request: DecimalQuantizationRequest<'_, '_, '_>,
    _grant: &mut RequestGrant<'a>,
) -> Result<BigDecimal<'a>> {
    match request {
        DecimalQuantizationRequest::HalfEven { .. } => Err(G1vError::refusal(
            ErrorCode::Unsupported,
            OperationPhase::Scope,
        )),
    }
}
