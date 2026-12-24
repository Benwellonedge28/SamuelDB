//! Explicit exact Rational→Decimal. Only a fully proved factorization with
//! remaining denominator different from one is NonTerminating; exhausted work
//! refuses separately, without inferring a mathematical verdict.

use crate::{limb, precision, BigDecimal, BigInt, BigRational, Sign};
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
    let denominator = value.denominator().limbs();
    let mut scratch = limb::allocate(g, denominator.len())?;
    let factors = (|| {
        precision::work(g, denominator.len())?;
        scratch.as_mut_slice().copy_from_slice(denominator);
        let twos = limb::strip_factors(&mut scratch, 2, g)?;
        let fives = limb::strip_factors(&mut scratch, 5, g)?;
        precision::work(g, scratch.as_slice().len().min(2))?;
        if scratch.as_slice() != [1] {
            return Err(G1vError::refusal(
                ErrorCode::NonTerminating,
                OperationPhase::Validation,
            ));
        }
        Ok((twos, fives))
    })();
    scratch.release_checked()?;
    let (twos, fives) = factors?;
    let scale = twos.max(fives);
    let two_steps = scale - twos;
    let five_steps = scale - fives;
    // Safe enclosing bit bound: multiplying by 5 adds at most three
    // bits, by 2 exactly one. Check before native capacity conversion.
    let extra_bits = five_steps
        .checked_mul(3)
        .and_then(|bits| bits.checked_add(two_steps))
        .ok_or_else(precision::overflow)?;
    let extra_limbs = extra_bits.div_ceil(32);
    let n = precision::units(value.numerator().limbs().len())?
        .checked_add(extra_limbs)
        .ok_or_else(precision::overflow)?;
    let size = usize::try_from(n).map_err(|_| precision::overflow())?;
    let mut output = limb::allocate(g, size)?;
    let scaled = (|| {
        let limbs = value.numerator().limbs();
        precision::work(g, limbs.len())?;
        output.as_mut_slice()[..limbs.len()].copy_from_slice(limbs);
        for _ in 0..two_steps {
            limb::mul_small_in_place(output.as_mut_slice(), 2, 0, g)?;
        }
        for _ in 0..five_steps {
            limb::mul_small_in_place(output.as_mut_slice(), 5, 0, g)?;
        }
        Ok(())
    })();
    if let Err(e) = scaled {
        output.release_checked()?;
        return Err(e);
    }
    let c = BigInt::from_private(value.numerator().sign(), output, g)?;
    let e = match BigInt::from_u64(scale, g).and_then(|value| value.with_sign(Sign::Negative)) {
        Ok(e) => e,
        Err(e) => {
            c.release_checked()?;
            return Err(e);
        }
    };
    // For a reduced fraction with denominator > 1, the scaled magnitude
    // cannot contain another factor ten. Whole integers may require
    // normalization; that is still BigDecimal's single owner.
    if scale != 0 {
        BigDecimal::from_canonical_parts(c, e, g)
    } else {
        let result = BigDecimal::new(&c, &e, g);
        c.release_checked().and(e.release_checked())?;
        result
    }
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

#[cfg(test)]
mod private_factor_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn bounds(bytes: u64, work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, bytes)
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::WorkUnits, work)
    }

    #[test]
    fn wide_terminating_fraction_fits_bounded_single_scratch_and_output() {
        let input = ResourceLedger::new(bounds(100000, 1000000));
        let mut g = input
            .admit(Estimate::known(bounds(100000, 1000000)))
            .unwrap();
        let n = BigInt::from_i64(-1, &mut g).unwrap();
        let denominator =
            BigInt::from_limbs(Sign::Positive, &[0, 0, 0, 0, 0, 0, 0, 0, 1], &mut g).unwrap();
        let source = BigRational::from_canonical_parts(n, denominator, &mut g).unwrap();
        // Independent Python exact oracle 5**256 in little-endian u32 limbs.
        let expected: &[u32] = &[
            0x982e7c01, 0xbed3875b, 0xd8d99f72, 0x12152f87, 0x6bde50c6, 0xcf4a6e70, 0xd595d80f,
            0x26b2716e, 0xadc666b0, 0x1d153624, 0x3c42d35a, 0x63ff540e, 0xcc5573c0, 0x65f9ef17,
            0x55bc28f2, 0x80dcc7f7, 0xf46eeddc, 0x5fdcefce, 0x553f7,
        ];
        let limits = bounds(160, 100000);
        let output = ResourceLedger::new(limits);
        let mut work = output.admit(Estimate::known(limits)).unwrap();
        let value = rational_to_decimal_exact(&source, &mut work).unwrap();
        assert_eq!(value.coefficient().limbs(), expected);
        assert_eq!(value.coefficient().sign(), Sign::Negative);
        assert_eq!(value.exponent().limbs(), &[256]);
        assert_eq!(value.exponent().sign(), Sign::Negative);
        let used = limits.get(Dimension::WorkUnits) - work.held().get(Dimension::WorkUnits);
        value.release_checked().unwrap();
        assert_eq!(output.snapshot().unwrap().held(), work.held());
        work.release_checked().unwrap();
        assert_eq!(output.snapshot().unwrap().held(), Quantities::ZERO);
        for limited in [bounds(160, used - 1), bounds(100, 100000)] {
            let owner = ResourceLedger::new(limited);
            let mut grant = owner.admit(Estimate::known(limited)).unwrap();
            assert_eq!(
                rational_to_decimal_exact(&source, &mut grant)
                    .unwrap_err()
                    .code(),
                ErrorCode::ResourceExhausted
            );
            assert_eq!(owner.snapshot().unwrap().held(), grant.held());
            grant.release_checked().unwrap();
            assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        }
        assert_eq!(source.numerator().limbs(), &[1]);
        assert_eq!(source.denominator().limbs(), &[0, 0, 0, 0, 0, 0, 0, 0, 1]);
        source.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(input.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn wide_residual_prime_requires_completed_factor_proof() {
        let limits = bounds(100000, 1000000);
        let input = ResourceLedger::new(limits);
        let mut g = input.admit(Estimate::known(limits)).unwrap();
        let n = BigInt::from_u64(1, &mut g).unwrap();
        let d = BigInt::from_limbs(Sign::Positive, &[0, 0, 0, 0, 0, 0, 0, 0, 3], &mut g).unwrap();
        let source = BigRational::from_canonical_parts(n, d, &mut g).unwrap();
        for (work, code) in [
            (100, ErrorCode::ResourceExhausted),
            (100000, ErrorCode::NonTerminating),
        ] {
            let b = bounds(40, work);
            let owner = ResourceLedger::new(b);
            let mut grant = owner.admit(Estimate::known(b)).unwrap();
            assert_eq!(
                rational_to_decimal_exact(&source, &mut grant)
                    .unwrap_err()
                    .code(),
                code
            );
            assert_eq!(owner.snapshot().unwrap().held(), grant.held());
            grant.release_checked().unwrap();
            assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        }
        source.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(input.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
