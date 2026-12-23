//! Exact closed uncertainty in one registered unit/dimension/calibration basis.
use super::{check, valid, Id};
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{
    compare_rational_values, validate_value, DeclaredType, TypeDescriptor, Value,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QuantityContext {
    pub unit: Id,
    pub dimension: Id,
    pub calibration: Id,
    pub version: u64,
    pub scalar: TypeDescriptor,
}
pub struct QuantityInput<'v, 'a> {
    pub context: QuantityContext,
    pub magnitude: &'v Value<'a>,
    pub lower: &'v Value<'a>,
    pub upper: &'v Value<'a>,
}
pub struct Measurement<'v, 'a> {
    input: QuantityInput<'v, 'a>,
}
impl<'v, 'a> Measurement<'v, 'a> {
    pub fn input(&self) -> &QuantityInput<'v, 'a> {
        &self.input
    }
}
pub fn validate_measurement<'v, 'a>(
    expected: QuantityContext,
    input: QuantityInput<'v, 'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Measurement<'v, 'a>> {
    check(c, g)?;
    if expected != input.context
        || ![expected.unit, expected.dimension, expected.calibration]
            .into_iter()
            .all(valid)
        || expected.scalar.declared() != DeclaredType::Rational
        || expected.scalar.allows_null()
    {
        return Err(crate::invalid());
    }
    for v in [input.magnitude, input.lower, input.upper] {
        check(c, g)?;
        if !v.same_ledger(g) {
            return Err(crate::denied());
        }
        validate_value(expected.scalar, v)?;
    }
    if compare_rational_values(expected.scalar, input.lower, input.magnitude, g)?.is_gt()
        || compare_rational_values(expected.scalar, input.magnitude, input.upper, g)?.is_gt()
    {
        return Err(crate::invalid());
    }
    check(c, g)?;
    Ok(Measurement { input })
}
