//! Strict CV1 scalar numeric wire mapping. Numeric owns the canonical
//! mathematical representation; this module owns framing and minimal octets.
//! The original received bytes are never normalized into acceptance.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::canonical::{frame_len, parse_prefix, write_header, Frame, FrameRole};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_numeric::{BigDecimal, BigInt, BigRational, Sign};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_resource::{ChargedBuffer, Dimension, Quantities, RequestGrant};

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| overflow())
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn sum(a: usize, b: usize) -> Result<usize> {
    a.checked_add(b).ok_or_else(overflow)
}

/// The extent is derived from already proved framing, not semantic body bytes.
/// Insufficient materialization budget must not reveal a later bad sign or UTF-8.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn preflight_materialization(bytes: u64, g: &RequestGrant<'_>) -> Result<()> {
    let needed = Quantities::ZERO
        .with(Dimension::MemoryBytes, bytes)
        .with(Dimension::RetainedBytes, bytes);
    if !needed.fits(g.held()) {
        return Err(G1vError::budget_exceeded(OperationPhase::Admission));
    }
    Ok(())
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn magnitude_extent(payload_len: usize) -> Result<u64> {
    units(payload_len.saturating_sub(1).div_ceil(4))?
        .checked_mul(4)
        .ok_or_else(overflow)
}

/// One sign byte plus minimal big-endian magnitude extent.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn integer_payload_len(value: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<usize> {
    g.consume_work(1)?;
    let limbs = value.limbs();
    if let Some(top) = limbs.last() {
        let preceding = (limbs.len() - 1).checked_mul(4).ok_or_else(overflow)?;
        let significant = (32 - top.leading_zeros()).div_ceil(8) as usize;
        sum(1, sum(preceding, significant)?)
    } else {
        Ok(1)
    }
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn integer_len(value: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<usize> {
    frame_len(integer_payload_len(value, g)?)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn pair_len(a: &BigInt<'_>, b: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<usize> {
    frame_len(sum(integer_len(a, g)?, integer_len(b, g)?)?)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn write_integer_checked(
    value: &BigInt<'_>,
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    g: &mut RequestGrant<'_>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    checkpoint()?;
    let len = integer_payload_len(value, g)?;
    write_header(3, len, out, g)?;
    g.consume_work(units(len)?)?;
    out.try_push(match value.sign() {
        Sign::Zero => 0,
        Sign::Positive => 1,
        Sign::Negative => 2,
    })?;
    // The native top limb is already nonzero. Only it may have padding.
    let mut skip = (4 - (len - 1) % 4) % 4;
    for limb in value.limbs().iter().rev() {
        checkpoint()?;
        let bytes = limb.to_be_bytes();
        for byte in &bytes[skip..] {
            out.try_push(*byte)?;
        }
        skip = 0;
    }
    checkpoint()
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn write_pair_checked(
    tag: u8,
    a: &BigInt<'_>,
    b: &BigInt<'_>,
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    g: &mut RequestGrant<'_>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    checkpoint()?;
    let len = sum(integer_len(a, g)?, integer_len(b, g)?)?;
    write_header(tag, len, out, g)?;
    write_integer_checked(a, out, g, checkpoint)?;
    write_integer_checked(b, out, g, checkpoint)
}
#[cfg(test)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn decode_integer<'a>(frame: Frame<'_>, g: &mut RequestGrant<'a>) -> Result<BigInt<'a>> {
    decode_integer_checked(frame, g, &mut || Ok(()))
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn decode_integer_checked<'a>(
    frame: Frame<'_>,
    g: &mut RequestGrant<'a>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<BigInt<'a>> {
    checkpoint()?;
    if frame.tag != 3 {
        return Err(invalid());
    }
    let payload = frame.payload;
    preflight_materialization(magnitude_extent(payload.len())?, g)?;
    g.consume_work(units(payload.len())?)?;
    let (&tag, bytes) = payload.split_first().ok_or_else(invalid)?;
    let sign = match tag {
        0 if bytes.is_empty() => return Ok(BigInt::zero()),
        1 if bytes.first().is_some_and(|b| *b != 0) => Sign::Positive,
        2 if bytes.first().is_some_and(|b| *b != 0) => Sign::Negative,
        _ => return Err(invalid()),
    };
    let mut limbs = g.try_retained_vector::<u32>(units(bytes.len().div_ceil(4))?)?;
    let result = (|| {
        for part in bytes.rchunks(4) {
            checkpoint()?;
            let mut limb = [0u8; 4];
            limb[4 - part.len()..].copy_from_slice(part);
            limbs.try_push(u32::from_be_bytes(limb))?;
        }
        checkpoint()
    })();
    if let Err(e) = result {
        limbs.release_checked()?;
        return Err(e);
    }
    BigInt::from_admitted_limbs(sign, limbs, g)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn decode_pair<'a>(
    frame: Frame<'_>,
    g: &mut RequestGrant<'a>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<(BigInt<'a>, BigInt<'a>)> {
    checkpoint()?;
    let (a, consumed) = parse_prefix(frame.payload, FrameRole::Integer, g)?;
    let remainder = frame.payload.get(consumed..).ok_or_else(invalid)?;
    let (b, consumed_b) = parse_prefix(remainder, FrameRole::Integer, g)?;
    if consumed_b != remainder.len() {
        return Err(invalid());
    }
    // Both complete child extents are known before inspecting either body's
    // sign/magnitude. Reserve feasibility for their simultaneous custody.
    let needed = magnitude_extent(a.payload.len())?
        .checked_add(magnitude_extent(b.payload.len())?)
        .ok_or_else(overflow)?;
    preflight_materialization(needed, g)?;
    let first = decode_integer_checked(a, g, checkpoint)?;
    let second = match decode_integer_checked(b, g, checkpoint) {
        Ok(value) => value,
        Err(e) => {
            first.release_checked()?;
            return Err(e);
        }
    };
    Ok((first, second))
}
#[cfg(test)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn decode_decimal<'a>(frame: Frame<'_>, g: &mut RequestGrant<'a>) -> Result<BigDecimal<'a>> {
    decode_decimal_checked(frame, g, &mut || Ok(()))
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn decode_decimal_checked<'a>(
    frame: Frame<'_>,
    g: &mut RequestGrant<'a>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<BigDecimal<'a>> {
    if frame.tag != 4 {
        return Err(invalid());
    }
    let (c, e) = decode_pair(frame, g, checkpoint)?;
    BigDecimal::from_canonical_parts(c, e, g)
}
#[cfg(test)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn decode_rational<'a>(frame: Frame<'_>, g: &mut RequestGrant<'a>) -> Result<BigRational<'a>> {
    decode_rational_checked(frame, g, &mut || Ok(()))
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn decode_rational_checked<'a>(
    frame: Frame<'_>,
    g: &mut RequestGrant<'a>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<BigRational<'a>> {
    if frame.tag != 5 {
        return Err(invalid());
    }
    let (n, d) = decode_pair(frame, g, checkpoint)?;
    BigRational::from_canonical_parts(n, d, g)
}

#[cfg(test)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod tests {
    use super::*;
    use samueldb_resource::{Estimate, ResourceLedger};
    fn ledger(input: u64) -> ResourceLedger {
        ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 8192)
                .with(Dimension::RetainedBytes, 8192)
                .with(Dimension::InputBytes, input)
                .with(Dimension::WorkUnits, 65536),
        )
    }
    #[test]
    fn checked_receive_cancellation_between_limbs_and_pair_members_settles() {
        let owner = ledger(64);
        let mut g = owner
            .admit(Estimate::known(owner.snapshot().unwrap().limit()))
            .unwrap();
        let payload = [1, 1, 2, 3, 4, 5, 6, 7, 8];
        // First and second integer use the same exact positive two-limb frame.
        let pair = [
            3, 9, 1, 1, 2, 3, 4, 5, 6, 7, 8, 3, 9, 1, 1, 2, 3, 4, 5, 6, 7, 8,
        ];
        for stop in 1..=9 {
            let mut checkpoints = 0;
            let mut check = || {
                checkpoints += 1;
                if checkpoints == stop {
                    Err(G1vError::refusal(
                        ErrorCode::Cancelled,
                        OperationPhase::Validation,
                    ))
                } else {
                    Ok(())
                }
            };
            // Two children, with cancellation inside the second after the
            // first member holds retained limbs, or inside the first.
            let err = decode_pair(
                Frame {
                    tag: 4,
                    payload: &pair,
                },
                &mut g,
                &mut check,
            )
            .unwrap_err();
            assert_eq!(err.code(), ErrorCode::Cancelled);
            assert_eq!(owner.snapshot().unwrap().held(), g.held());
        }
        let mut checkpoints = 0;
        let mut check = || {
            checkpoints += 1;
            if checkpoints == 3 {
                Err(G1vError::refusal(
                    ErrorCode::Cancelled,
                    OperationPhase::Validation,
                ))
            } else {
                Ok(())
            }
        };
        assert_eq!(
            decode_integer_checked(
                Frame {
                    tag: 3,
                    payload: &payload
                },
                &mut g,
                &mut check
            )
            .unwrap_err()
            .code(),
            ErrorCode::Cancelled
        );
        assert_eq!(owner.snapshot().unwrap().held(), g.held());
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn body_materialization_precedes_bad_magnitude() {
        for (m, r, expected) in [
            (3, 4, ErrorCode::ResourceExhausted),
            (4, 3, ErrorCode::ResourceExhausted),
            (4, 4, ErrorCode::InvalidValue),
        ] {
            let bounds = Quantities::ZERO
                .with(Dimension::MemoryBytes, m)
                .with(Dimension::RetainedBytes, r)
                .with(Dimension::InputBytes, 4)
                .with(Dimension::WorkUnits, 20);
            let owner = ResourceLedger::new(bounds);
            let mut grant = owner.admit(Estimate::known(bounds)).unwrap();
            let result = decode_integer(
                Frame {
                    tag: 3,
                    payload: &[1, 0],
                },
                &mut grant,
            );
            assert_eq!(result.unwrap_err().code(), expected);
        }
    }
    #[test]
    fn wide_integer_wire_order_and_minimal_top_byte() {
        let owner = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 8192)
                .with(Dimension::RetainedBytes, 8192)
                .with(Dimension::InputBytes, 100)
                .with(Dimension::OutputBytes, 100)
                .with(Dimension::WorkUnits, 10000),
        );
        let mut g = owner
            .admit(Estimate::known(owner.snapshot().unwrap().limit()))
            .unwrap();
        for (limbs, expected) in [
            (
                &[0x12345678, 0x01][..],
                &[3, 6, 2, 1, 0x12, 0x34, 0x56, 0x78][..],
            ),
            (&[0x12345678][..], &[3, 5, 2, 0x12, 0x34, 0x56, 0x78][..]),
            (&[0x00000100][..], &[3, 3, 2, 1, 0][..]),
        ] {
            let value = BigInt::from_limbs(Sign::Negative, limbs, &mut g).unwrap();
            let n = integer_len(&value, &mut g).unwrap();
            assert_eq!(n, expected.len());
            let mut out = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, n as u64)
                        .with(Dimension::RetainedBytes, n as u64)
                        .with(Dimension::OutputBytes, n as u64),
                )
                .unwrap()
                .try_vector(n as u64)
                .unwrap();
            write_integer_checked(&value, &mut out, &mut g, &mut || Ok(())).unwrap();
            assert_eq!(out.as_slice(), expected);
            let decoded = decode_integer(
                Frame {
                    tag: 3,
                    payload: &expected[2..],
                },
                &mut g,
            )
            .unwrap();
            assert_eq!(decoded.limbs(), limbs);
            assert_eq!(decoded.sign(), Sign::Negative);
        }
    }
    #[test]
    fn minimal_wire_input_not_padded_native_input() {
        let owner = ledger(3);
        let mut g = owner
            .admit(Estimate::known(owner.snapshot().unwrap().limit()))
            .unwrap();
        let n = decode_integer(
            Frame {
                tag: 3,
                payload: &[1, 1],
            },
            &mut g,
        )
        .unwrap();
        assert_eq!(n.limbs(), [1]);
        let zero = decode_integer(
            Frame {
                tag: 3,
                payload: &[0],
            },
            &mut g,
        )
        .unwrap();
        assert!(zero.is_zero());
        for payload in [&[0, 0][..], &[1], &[2, 0, 1], &[3, 1], &[]] {
            assert_eq!(
                decode_integer(Frame { tag: 3, payload }, &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::InvalidValue
            );
        }
    }
    #[test]
    fn complete_nested_pair_extent_and_work_are_independent_of_bad_sign() {
        // Decimal(25,-1) = 2.5; malformed alternate has sign 0 paired with
        // a nonempty magnitude. All child prefixes are independently exact.
        let valid = [3, 2, 1, 25, 3, 2, 2, 1];
        let invalid_sign = [3, 2, 0, 25, 3, 2, 2, 1];
        for (mem, retained, work, expected) in [
            (4, 8, 100, ErrorCode::ResourceExhausted),
            (8, 4, 100, ErrorCode::ResourceExhausted),
            (8, 8, 4, ErrorCode::ResourceExhausted),
            (8, 8, 100, ErrorCode::InvalidValue),
        ] {
            let bounds = Quantities::ZERO
                .with(Dimension::MemoryBytes, mem)
                .with(Dimension::RetainedBytes, retained)
                .with(Dimension::InputBytes, 8)
                .with(Dimension::WorkUnits, work);
            let l = ResourceLedger::new(bounds);
            let mut g = l.admit(Estimate::known(bounds)).unwrap();
            assert_eq!(
                decode_decimal(
                    Frame {
                        tag: 4,
                        payload: &invalid_sign
                    },
                    &mut g
                )
                .unwrap_err()
                .code(),
                expected
            );
            drop(g);
            assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
        }
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8)
            .with(Dimension::InputBytes, 8)
            .with(Dimension::WorkUnits, 100);
        let l = ResourceLedger::new(bounds);
        let mut g = l.admit(Estimate::known(bounds)).unwrap();
        let value = decode_decimal(
            Frame {
                tag: 4,
                payload: &valid,
            },
            &mut g,
        )
        .unwrap();
        assert_eq!(value.coefficient().limbs(), [25]);
        assert_eq!(value.coefficient().sign(), Sign::Positive);
        assert_eq!(value.exponent().limbs(), [1]);
        assert_eq!(value.exponent().sign(), Sign::Negative);
        value.release_checked().unwrap();
        drop(g);
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn strict_original_pair_rejects_repair_and_extra_child() {
        let owner = ledger(64);
        let mut g = owner
            .admit(Estimate::known(owner.snapshot().unwrap().limit()))
            .unwrap();
        let dec = decode_decimal(
            Frame {
                tag: 4,
                payload: &[3, 2, 1, 123, 3, 2, 2, 1],
            },
            &mut g,
        )
        .unwrap();
        assert_eq!(dec.coefficient().limbs(), [123]);
        assert_eq!(dec.exponent().sign(), Sign::Negative);
        for payload in [
            &[3, 2, 1, 10, 3, 2, 2, 1][..],
            &[3, 1, 0, 3, 2, 1, 1],
            &[3, 1, 0, 3, 1, 0, 0, 0],
        ] {
            assert_eq!(
                decode_decimal(Frame { tag: 4, payload }, &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::InvalidValue
            );
        }
        let rat = decode_rational(
            Frame {
                tag: 5,
                payload: &[3, 2, 1, 1, 3, 2, 1, 3],
            },
            &mut g,
        )
        .unwrap();
        assert_eq!(rat.denominator().limbs(), [3]);
        for payload in [
            &[3, 2, 1, 2, 3, 2, 1, 4][..],
            &[3, 2, 1, 1, 3, 2, 2, 3],
            &[3, 1, 0, 3, 2, 1, 2],
            &[3, 2, 1, 1, 3, 1, 0],
        ] {
            assert_eq!(
                decode_rational(Frame { tag: 5, payload }, &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::InvalidValue
            );
        }
    }
}

#[cfg(feature = "cv1-hello-map0-reference")]
pub(crate) fn metadata_uint(
    payload: &[u8],
    g: &mut samueldb_resource::RequestGrant<'_>,
) -> samueldb_error::Result<u32> {
    g.consume_work(crate::validation::hello_units(payload.len())?)?;
    if payload == [0] {
        return Ok(0);
    }
    let Some((&1, body)) = payload.split_first() else {
        return Err(crate::canonical::invalid());
    };
    if body.is_empty() || body.len() > 4 || body[0] == 0 {
        return Err(crate::canonical::invalid());
    }
    let mut value = 0u32;
    for &byte in body {
        value = (value << 8) | u32::from(byte)
    }
    Ok(value)
}
#[cfg(feature = "cv1-hello-map0-reference")]
pub(crate) fn metadata_uint_bytes(value: u32) -> ([u8; 5], usize) {
    if value == 0 {
        return ([0; 5], 1);
    }
    let mut bytes = [0; 5];
    bytes[0] = 1;
    let be = value.to_be_bytes();
    let len = (32 - value.leading_zeros()).div_ceil(8) as usize;
    bytes[1..1 + len].copy_from_slice(&be[4 - len..]);
    (bytes, 1 + len)
}
