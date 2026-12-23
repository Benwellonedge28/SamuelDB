//! Structural role checks and exact approved same-domain key ordering.
//! No provider, scope issuance, codec interpretation or implicit conversion.

use crate::{TypeDescriptor, TypeRole, Value};
use core::cmp::Ordering;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_numeric::integer_cmp;

/// Structural admissibility only. The owner must independently authorize the
/// context/cut and requested use before passing any protected data here.
pub fn validate_value(descriptor: TypeDescriptor, value: &Value<'_>) -> Result<()> {
    match value.declared_type() {
        None if descriptor.allows_null() => Ok(()),
        Some(domain) if domain == descriptor.declared() => Ok(()),
        _ => Err(crate::invalid()),
    }
}
pub fn validate_key(descriptor: TypeDescriptor, value: &Value<'_>) -> Result<()> {
    if descriptor.role() != TypeRole::Key {
        return Err(crate::unsupported());
    }
    validate_value(descriptor, value)
}

pub fn compare_keys(
    descriptor: TypeDescriptor,
    a: &Value<'_>,
    b: &Value<'_>,
    grant: &mut RequestGrant<'_>,
) -> Result<Ordering> {
    grant.consume_work(1)?;
    validate_key(descriptor, a)?;
    validate_key(descriptor, b)?;
    match (a, b) {
        (Value::Integer(x), Value::Integer(y)) => integer_cmp(x, y, grant),
        (Value::Text(x), Value::Text(y)) => compare_octets(x.as_bytes(), y.as_bytes(), grant),
        (Value::Bytes(x), Value::Bytes(y)) => compare_octets(x.as_bytes(), y.as_bytes(), grant),
        _ => Err(crate::unsupported()),
    }
}
fn compare_octets(a: &[u8], b: &[u8], grant: &mut RequestGrant<'_>) -> Result<Ordering> {
    // Charge conservative complete comparable extent before inspecting content.
    grant.consume_work(crate::units(a.len().min(b.len()))?)?;
    Ok(a.cmp(b))
}

#[cfg(feature = "d1c-id1")]
pub fn validate_durable_value<'a>(
    descriptor: &crate::DurableTypeDescriptor<'_, '_, 'a>,
    value: &Value<'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<()> {
    descriptor.revalidate(grant)?;
    grant.consume_work(1)?;
    if !descriptor.validates_backing(value) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Denied,
            samueldb_error::OperationPhase::Scope,
        ));
    }
    match value.declared_type() {
        None if descriptor.allows_null() => Ok(()),
        Some(domain) if domain == descriptor.declared() => Ok(()),
        _ => Err(crate::invalid()),
    }?;
    descriptor.revalidate(grant)
}
#[cfg(feature = "d1c-id1")]
pub fn validate_durable_key<'a>(
    descriptor: &crate::DurableTypeDescriptor<'_, '_, 'a>,
    value: &Value<'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<()> {
    if descriptor.role() != TypeRole::Key {
        return Err(crate::unsupported());
    }
    validate_durable_value(descriptor, value, grant)
}
#[cfg(feature = "d1c-id1")]
pub fn compare_durable_keys<'a>(
    descriptor: &crate::DurableTypeDescriptor<'_, '_, 'a>,
    a: &Value<'a>,
    b: &Value<'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    validate_durable_key(descriptor, a, grant)?;
    validate_durable_key(descriptor, b, grant)?;
    let result = match (a, b) {
        (Value::Integer(x), Value::Integer(y)) => integer_cmp(x, y, grant),
        (Value::Text(x), Value::Text(y)) => compare_octets(x.as_bytes(), y.as_bytes(), grant),
        (Value::Bytes(x), Value::Bytes(y)) => compare_octets(x.as_bytes(), y.as_bytes(), grant),
        _ => Err(crate::unsupported()),
    }?;
    descriptor.revalidate(grant)?;
    Ok(result)
}

/// Compare an owner-retained key to an exact current query key. This does not
/// authorize old data: the Model owner must select the historical backing
/// from its scoped private history before calling; only the current input
/// requires exact attempt lineage. Both values must be the same domain.
#[cfg(feature = "d1c-id1")]
pub fn compare_retained_durable_key<'a>(
    descriptor: &crate::DurableTypeDescriptor<'_, '_, 'a>,
    retained: &Value<'a>,
    current: &Value<'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    validate_durable_key(descriptor, current, grant)?;
    grant.consume_work(1)?;
    if !retained.same_ledger(grant) || retained.declared_type() != Some(descriptor.declared()) {
        return Err(crate::invalid());
    }
    let result = match (retained, current) {
        (Value::Integer(x), Value::Integer(y)) => integer_cmp(x, y, grant),
        (Value::Text(x), Value::Text(y)) => compare_octets(x.as_bytes(), y.as_bytes(), grant),
        (Value::Bytes(x), Value::Bytes(y)) => compare_octets(x.as_bytes(), y.as_bytes(), grant),
        _ => Err(crate::unsupported()),
    }?;
    descriptor.revalidate(grant)?;
    Ok(result)
}

/// Exact typed equality between a selected retained owner value and current
/// input. Both obey one declared domain and null policy; normalization is
/// owned by Numeric, so canonical Integer components suffice for exact
/// Decimal and Rational equality without coercion or approximation.
#[cfg(feature = "d1c-id1")]
pub fn equal_retained_durable_value<'a>(
    descriptor: &crate::DurableTypeDescriptor<'_, '_, 'a>,
    retained: &Value<'a>,
    current: &Value<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<bool> {
    validate_durable_value(descriptor, current, g)?;
    g.consume_work(1)?;
    if !retained.same_ledger(g)
        || match retained.declared_type() {
            None => !descriptor.allows_null(),
            Some(domain) => domain != descriptor.declared(),
        }
    {
        return Err(crate::invalid());
    }
    let equal = match (retained, current) {
        (Value::Null, Value::Null) => true,
        (Value::Null, _) | (_, Value::Null) => false,
        (Value::Boolean(a), Value::Boolean(b)) => a == b,
        (Value::Integer(a), Value::Integer(b)) => integer_cmp(a, b, g)? == Ordering::Equal,
        (Value::Decimal(a), Value::Decimal(b)) => {
            let coef = integer_cmp(a.coefficient(), b.coefficient(), g)?;
            let exp = integer_cmp(a.exponent(), b.exponent(), g)?;
            coef == Ordering::Equal && exp == Ordering::Equal
        }
        (Value::Rational(a), Value::Rational(b)) => {
            let num = integer_cmp(a.numerator(), b.numerator(), g)?;
            let den = integer_cmp(a.denominator(), b.denominator(), g)?;
            num == Ordering::Equal && den == Ordering::Equal
        }
        (Value::Text(a), Value::Text(b)) => {
            compare_octets(a.as_bytes(), b.as_bytes(), g)? == Ordering::Equal
        }
        (Value::Bytes(a), Value::Bytes(b)) => {
            compare_octets(a.as_bytes(), b.as_bytes(), g)? == Ordering::Equal
        }
        _ => return Err(crate::invalid()),
    };
    descriptor.revalidate(g)?;
    Ok(equal)
}
