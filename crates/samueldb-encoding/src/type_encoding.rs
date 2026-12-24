//! Scalar wire tags distinct from Types descriptor codes. Missing has no tag.
//! A qualified immutable descriptor is structural evidence only, never authority.
use crate::{
    canonical::{frame_len, write_header, Frame, FrameRole},
    numeric_encoding as numeric,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::{CheckedBytes, CheckedText, DeclaredType, TypeDescriptor, Value};

fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| G1vError::checked_bound_overflow(OperationPhase::Admission))
}
pub(crate) fn scalar_role(desc: TypeDescriptor) -> FrameRole {
    scalar_shape_role(desc.declared(), desc.allows_null())
}
pub(crate) fn scalar_shape_role(declared: DeclaredType, nullable: bool) -> FrameRole {
    let tag = match declared {
        DeclaredType::Boolean => return FrameRole::Bool { nullable },
        DeclaredType::Integer => 3,
        DeclaredType::Decimal => 4,
        DeclaredType::Rational => 5,
        DeclaredType::Text => 6,
        DeclaredType::Bytes => 7,
    };
    if nullable {
        FrameRole::Nullable(tag)
    } else {
        FrameRole::Exact(tag)
    }
}
pub(crate) fn scalar_frame_len(value: &Value<'_>, g: &mut RequestGrant<'_>) -> Result<usize> {
    g.consume_work(1)?;
    match value {
        Value::Null | Value::Boolean(_) => frame_len(0),
        Value::Integer(n) => numeric::integer_len(n, g),
        Value::Decimal(n) => numeric::pair_len(n.coefficient(), n.exponent(), g),
        Value::Rational(n) => numeric::pair_len(n.numerator(), n.denominator(), g),
        Value::Text(t) => frame_len(t.as_bytes().len()),
        Value::Bytes(b) => frame_len(b.as_bytes().len()),
    }
}
fn write_octets_checked(
    tag: u8,
    bytes: &[u8],
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    g: &mut RequestGrant<'_>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    checkpoint()?;
    write_header(tag, bytes.len(), out, g)?;
    g.consume_work(units(bytes.len())?)?;
    for part in bytes.chunks(64) {
        checkpoint()?;
        for &byte in part {
            out.try_push(byte)?;
        }
    }
    checkpoint()
}
pub(crate) fn write_scalar(
    value: &Value<'_>,
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    write_scalar_checked(value, out, g, &mut || Ok(()))
}
/// The single canonical scalar writer with cooperative publication-neutral
/// checkpoint. Legacy synchronous G1-V selects its prior no-op checkpoint.
pub(crate) fn write_scalar_checked(
    value: &Value<'_>,
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    g: &mut RequestGrant<'_>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    checkpoint()?;
    match value {
        Value::Null => write_header(0, 0, out, g),
        Value::Boolean(false) => write_header(1, 0, out, g),
        Value::Boolean(true) => write_header(2, 0, out, g),
        Value::Integer(n) => numeric::write_integer_checked(n, out, g, checkpoint),
        Value::Decimal(n) => {
            numeric::write_pair_checked(4, n.coefficient(), n.exponent(), out, g, checkpoint)
        }
        Value::Rational(n) => {
            numeric::write_pair_checked(5, n.numerator(), n.denominator(), out, g, checkpoint)
        }
        Value::Text(t) => write_octets_checked(6, t.as_bytes(), out, g, checkpoint),
        Value::Bytes(b) => write_octets_checked(7, b.as_bytes(), out, g, checkpoint),
    }?;
    checkpoint()
}
fn decode_octets<'a>(tag: u8, bytes: &[u8], g: &mut RequestGrant<'a>) -> Result<Value<'a>> {
    numeric::preflight_materialization(units(bytes.len())?, g)?;
    // Types charges complete UTF-8 validation and copy work before byte access.
    match tag {
        6 => Ok(Value::Text(CheckedText::from_utf8(bytes, g)?)),
        7 => Ok(Value::Bytes(CheckedBytes::from_bytes(bytes, g)?)),
        _ => Err(invalid()),
    }
}
pub(crate) fn decode_scalar<'a>(
    frame: Frame<'_>,
    desc: TypeDescriptor,
    g: &mut RequestGrant<'a>,
) -> Result<Value<'a>> {
    let value = decode_scalar_shape(frame, desc.declared(), desc.allows_null(), g)?;
    samueldb_types::validate_value(desc, &value)?;
    Ok(value)
}

/// Shared exact scalar wire interpretation. No descriptor authority is minted.
pub(crate) fn decode_scalar_shape<'a>(
    frame: Frame<'_>,
    declared: DeclaredType,
    nullable: bool,
    g: &mut RequestGrant<'a>,
) -> Result<Value<'a>> {
    decode_scalar_shape_checked(frame, declared, nullable, g, &mut || Ok(()))
}
pub(crate) fn decode_scalar_shape_checked<'a>(
    frame: Frame<'_>,
    declared: DeclaredType,
    nullable: bool,
    g: &mut RequestGrant<'a>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<Value<'a>> {
    checkpoint()?;
    // Check declared role before any body interpretation. Also called after
    // framed-parser role validation; keep this private handoff independently strict.
    let matches = match frame.tag {
        0 => nullable,
        1 | 2 => declared == DeclaredType::Boolean,
        3 => declared == DeclaredType::Integer,
        4 => declared == DeclaredType::Decimal,
        5 => declared == DeclaredType::Rational,
        6 => declared == DeclaredType::Text,
        7 => declared == DeclaredType::Bytes,
        _ => false,
    };
    if !matches {
        return Err(invalid());
    }
    let value = match frame.tag {
        0..=2 => {
            if !frame.payload.is_empty() {
                return Err(invalid());
            }
            match frame.tag {
                0 => Value::Null,
                1 => Value::Boolean(false),
                _ => Value::Boolean(true),
            }
        }
        3 => Value::Integer(numeric::decode_integer_checked(frame, g, checkpoint)?),
        4 => Value::Decimal(numeric::decode_decimal_checked(frame, g, checkpoint)?),
        5 => Value::Rational(numeric::decode_rational_checked(frame, g, checkpoint)?),
        6 | 7 => decode_octets(frame.tag, frame.payload, g)?,
        _ => return Err(invalid()),
    };
    if let Err(e) = checkpoint() {
        value.release_checked()?;
        return Err(e);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn materialization_budget_precedes_invalid_utf8() {
        for (m, r, expected) in [
            (1, 2, ErrorCode::ResourceExhausted),
            (2, 1, ErrorCode::ResourceExhausted),
            (2, 2, ErrorCode::InvalidValue),
        ] {
            let bounds = Quantities::ZERO
                .with(Dimension::MemoryBytes, m)
                .with(Dimension::RetainedBytes, r)
                .with(Dimension::InputBytes, 4)
                .with(Dimension::WorkUnits, 20);
            let owner = ResourceLedger::new(bounds);
            let mut grant = owner.admit(Estimate::known(bounds)).unwrap();
            assert_eq!(
                decode_octets(6, &[0xc0, 0xaf], &mut grant)
                    .unwrap_err()
                    .code(),
                expected
            );
        }
    }
    #[test]
    fn utf8_exact_scalar_no_normalization_and_malformed_subsequence_classes() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1024)
            .with(Dimension::RetainedBytes, 1024)
            .with(Dimension::InputBytes, 16)
            .with(Dimension::WorkUnits, 1024);
        let l = ResourceLedger::new(bounds);
        let mut g = l.admit(Estimate::known(bounds)).unwrap();
        let composed = [0xc3, 0xa9];
        let decomposed = [b'e', 0xcc, 0x81];
        let a = decode_octets(6, &composed, &mut g).unwrap();
        let b = decode_octets(6, &decomposed, &mut g).unwrap();
        assert!(matches!(&a,Value::Text(v) if v.as_bytes()==composed));
        assert!(matches!(&b,Value::Text(v) if v.as_bytes()==decomposed));
        a.release_checked().unwrap();
        b.release_checked().unwrap();
        // Isolated continuation, UTF-16 surrogate, truncated and out-of-range
        // scalar sequence. These inputs remain admissible opaque Bytes.
        for raw in [
            &[0x80][..],
            &[0xed, 0xa0, 0x80],
            &[0xe2, 0x82],
            &[0xf4, 0x90, 0x80, 0x80],
        ] {
            assert_eq!(
                decode_octets(6, raw, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
            let b = decode_octets(7, raw, &mut g).unwrap();
            assert!(matches!(&b,Value::Bytes(v) if v.as_bytes()==raw));
            b.release_checked().unwrap();
        }
        drop(g);
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_distinct_text_and_byte_output() {
        let bounds = Quantities::ZERO
            .with(Dimension::MemoryBytes, 4096)
            .with(Dimension::RetainedBytes, 4096)
            .with(Dimension::InputBytes, 100)
            .with(Dimension::OutputBytes, 100)
            .with(Dimension::WorkUnits, 10000);
        let owner = ResourceLedger::new(bounds);
        let mut grant = owner.admit(Estimate::known(bounds)).unwrap();
        let text = Value::Text(CheckedText::from_utf8(&[0, 0xc3, 0xa9], &mut grant).unwrap());
        let bytes = Value::Bytes(CheckedBytes::from_bytes(&[0, 0xc3, 0xa9], &mut grant).unwrap());
        let opaque = Value::Bytes(CheckedBytes::from_bytes(&[0xc0, 0xaf], &mut grant).unwrap());
        assert!(CheckedText::from_utf8(&[0xc0, 0xaf], &mut grant).is_err());
        for (value, expected) in [
            (text, &[6, 3, 0, 0xc3, 0xa9][..]),
            (bytes, &[7, 3, 0, 0xc3, 0xa9]),
            (opaque, &[7, 2, 0xc0, 0xaf]),
            (Value::Null, &[0, 0]),
            (Value::Boolean(false), &[1, 0]),
            (Value::Boolean(true), &[2, 0]),
        ] {
            let n = scalar_frame_len(&value, &mut grant).unwrap();
            assert_eq!(n, expected.len());
            let mut out = grant
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, n as u64)
                        .with(Dimension::RetainedBytes, n as u64)
                        .with(Dimension::OutputBytes, n as u64),
                )
                .unwrap()
                .try_vector(n as u64)
                .unwrap();
            write_scalar(&value, &mut out, &mut grant).unwrap();
            assert_eq!(out.as_slice(), expected);
        }
    }
    #[test]
    fn shared_scalar_writer_polls_mid_payload_before_completion() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1024)
            .with(Dimension::InputBytes, 1024)
            .with(Dimension::RetainedBytes, 1024)
            .with(Dimension::OutputBytes, 1024)
            .with(Dimension::WorkUnits, 1024);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let value = Value::Integer(
            samueldb_numeric::BigInt::from_limbs(
                samueldb_numeric::Sign::Positive,
                &[1, 2, 3, 4],
                &mut g,
            )
            .unwrap(),
        );
        let extent = scalar_frame_len(&value, &mut g).unwrap() as u64;
        let mut out = g
            .split(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, extent)
                    .with(Dimension::RetainedBytes, extent)
                    .with(Dimension::OutputBytes, extent),
            )
            .unwrap()
            .try_vector(extent)
            .unwrap();
        let mut checkpoints = 0;
        let e = write_scalar_checked(&value, &mut out, &mut g, &mut || {
            checkpoints += 1;
            if checkpoints == 4 {
                Err(G1vError::refusal(
                    ErrorCode::Cancelled,
                    OperationPhase::Validation,
                ))
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        assert_eq!(e.code(), ErrorCode::Cancelled);
        assert!(!out.as_slice().is_empty() && out.as_slice().len() < extent as usize);
        out.release_checked().unwrap();
        value.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
