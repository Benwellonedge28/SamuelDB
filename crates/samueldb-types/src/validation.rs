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

/// Compare two selected owner-retained historical keys under one live current
/// declared key descriptor. Model must prove both are exact members of its
/// retained scoped history. This helper checks domain and ledger, not
/// temporal membership or authorization, and never creates an owning key.
#[cfg(feature = "d1c-id1")]
pub fn compare_retained_durable_keys<'a>(
    descriptor: &crate::DurableTypeDescriptor<'_, '_, 'a>,
    a: &Value<'a>,
    b: &Value<'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    descriptor.revalidate(grant)?;
    if descriptor.role() != TypeRole::Key {
        return Err(crate::unsupported());
    }
    grant.consume_work(1)?;
    if !a.same_ledger(grant)
        || !b.same_ledger(grant)
        || a.declared_type() != Some(descriptor.declared())
        || b.declared_type() != Some(descriptor.declared())
    {
        return Err(crate::invalid());
    }
    let result = match (a, b) {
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
    let equal = equal_exact_scalar(retained, current, g)?;
    descriptor.revalidate(g)?;
    Ok(equal)
}
#[cfg(feature = "d1c-id1")]
fn equal_exact_scalar<'a>(
    retained: &Value<'a>,
    current: &Value<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<bool> {
    Ok(match (retained, current) {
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
    })
}
#[cfg(feature = "history-comparison-fixture")]
pub fn equal_historical_fixture_values<'a>(
    left: &crate::HistoricalFixtureTypeDescriptor<'_, '_, 'a>,
    left_value: &Value<'a>,
    left_grant: &mut RequestGrant<'a>,
    right: &crate::HistoricalFixtureTypeDescriptor<'_, '_, 'a>,
    right_value: &Value<'a>,
    right_grant: &mut RequestGrant<'a>,
) -> Result<bool> {
    left.check_pair(right, left_grant, right_grant)?;
    left.validate(left_value, left_grant)?;
    right.validate(right_value, right_grant)?;
    if !left_value.same_ledger(right_grant) || !right_value.same_ledger(left_grant) {
        return Err(crate::invalid());
    }
    // Independently validate both original backing charges before using exact
    // owner equality. No copied value or synthetic ordinary DurableAttempt.
    let equal = equal_exact_scalar(left_value, right_value, right_grant)?;
    left.check_pair(right, left_grant, right_grant)?;
    Ok(equal)
}

#[cfg(feature = "model-exact-arithmetic")]
mod model_exact {
    use crate::{validate_value, DeclaredType, TypeDescriptor, Value};
    use core::cmp::Ordering;
    use samueldb_core::RequestGrant;
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_numeric::{
        integer_add, integer_div_rem, integer_mul, integer_sub, rational_cmp, BigInt,
    };
    fn admissible<'a>(
        descriptor: TypeDescriptor,
        domain: DeclaredType,
        x: &Value<'a>,
        y: &Value<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        g.consume_work(2)?;
        if !descriptor.context().is_volatile() || descriptor.declared() != domain {
            return Err(crate::invalid());
        }
        validate_value(descriptor, x)?;
        validate_value(descriptor, y)?;
        if !x.same_ledger(g) || !y.same_ledger(g) {
            return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
        }
        Ok(())
    }
    fn integers<'s, 'a>(
        descriptor: TypeDescriptor,
        a: &'s Value<'a>,
        b: &'s Value<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<(&'s BigInt<'a>, &'s BigInt<'a>)> {
        admissible(descriptor, DeclaredType::Integer, a, b, g)?;
        let (Value::Integer(a), Value::Integer(b)) = (a, b) else {
            return Err(crate::invalid());
        };
        Ok((a, b))
    }
    pub fn add_integer_values<'a>(
        desc: TypeDescriptor,
        a: &Value<'a>,
        b: &Value<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Value<'a>> {
        let (a, b) = integers(desc, a, b, g)?;
        Ok(Value::Integer(integer_add(a, b, g)?))
    }
    pub fn sub_integer_values<'a>(
        desc: TypeDescriptor,
        a: &Value<'a>,
        b: &Value<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Value<'a>> {
        let (a, b) = integers(desc, a, b, g)?;
        Ok(Value::Integer(integer_sub(a, b, g)?))
    }
    pub fn mul_integer_values<'a>(
        desc: TypeDescriptor,
        a: &Value<'a>,
        b: &Value<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Value<'a>> {
        let (a, b) = integers(desc, a, b, g)?;
        Ok(Value::Integer(integer_mul(a, b, g)?))
    }
    pub fn div_rem_integer_values<'a>(
        desc: TypeDescriptor,
        a: &Value<'a>,
        b: &Value<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<(Value<'a>, Value<'a>)> {
        let (a, b) = integers(desc, a, b, g)?;
        let (q, r) = integer_div_rem(a, b, g)?;
        Ok((Value::Integer(q), Value::Integer(r)))
    }
    pub fn compare_rational_values<'a>(
        desc: TypeDescriptor,
        a: &Value<'a>,
        b: &Value<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Ordering> {
        admissible(desc, DeclaredType::Rational, a, b, g)?;
        let (Value::Rational(a), Value::Rational(b)) = (a, b) else {
            return Err(crate::invalid());
        };
        rational_cmp(a, b, g)
    }
}
#[cfg(feature = "model-exact-arithmetic")]
pub use model_exact::{
    add_integer_values, compare_rational_values, div_rem_integer_values, mul_integer_values,
    sub_integer_values,
};
