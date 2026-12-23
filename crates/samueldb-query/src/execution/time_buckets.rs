//! Exact signed discrete axis reference grouping over complete supplied samples.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::timeseries::{bucket, tick, Bucket, Id, Sample, Window};
use samueldb_numeric::{integer_add, integer_cmp, integer_mul, BigInt};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::{DeclaredType, TypeDescriptor, Value};
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn check(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
fn int<'v, 'a>(v: &'v Value<'a>) -> Result<&'v BigInt<'a>> {
    if let Value::Integer(n) = v {
        Ok(n)
    } else {
        Err(invalid())
    }
}
pub struct Aggregate<'a> {
    pub bucket: Bucket<'a>,
    pub nominal_start: BigInt<'a>,
    pub nominal_end: BigInt<'a>,
    pub count_rows: BigInt<'a>,
    pub count_values: BigInt<'a>,
    pub sum: Value<'a>,
    pub min: Value<'a>,
    pub max: Value<'a>,
}
impl Aggregate<'_> {
    fn release(self) -> Result<()> {
        self.bucket
            .release_checked()
            .and(self.nominal_start.release_checked())
            .and(self.nominal_end.release_checked())
            .and(self.count_rows.release_checked())
            .and(self.count_values.release_checked())
            .and(self.sum.release_checked())
            .and(self.min.release_checked())
            .and(self.max.release_checked())
    }
}
pub struct Buckets<'a>(ChargedBuffer<'a, Vec<Aggregate<'a>>>);
impl Buckets<'_> {
    pub fn rows(&self) -> &[Aggregate<'_>] {
        self.0.as_slice()
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut r = Ok(());
        while let Some(x) = self.0.swap_remove_owned(0) {
            r = r.and(x.release())
        }
        r.and(self.0.release_checked())
    }
}
fn within<'a>(
    sample: &Sample<'_, 'a>,
    window: &Window<'_, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<bool> {
    let t = int(sample.input().timestamp.value())?;
    Ok(!integer_cmp(t, int(window.lower.value())?, g)?.is_lt()
        && integer_cmp(t, int(window.upper.value())?, g)?.is_lt())
}
fn pass<'a>(
    sample: &Sample<'_, 'a>,
    residual: Option<&Value<'a>>,
    g: &mut RequestGrant<'a>,
) -> Result<bool> {
    if let Some(r) = residual {
        let (Value::Integer(a), Value::Integer(b)) = (sample.input().value, r) else {
            return Ok(false);
        };
        Ok(integer_cmp(a, b, g)?.is_eq())
    } else {
        Ok(true)
    }
}
#[allow(clippy::too_many_arguments)]
fn aggregate<'a>(
    b: Bucket<'a>,
    samples: &[&Sample<'_, 'a>],
    window: &Window<'_, 'a>,
    residual: Option<&Value<'a>>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Aggregate<'a>> {
    let mut rows = BigInt::zero();
    let mut values = BigInt::zero();
    let mut total = BigInt::zero();
    let mut min = None;
    let mut max = None;
    let one = BigInt::from_u64(1, g)?;
    for s in samples {
        check(g, c)?;
        let t = int(s.input().timestamp.value())?;
        if integer_cmp(t, int(b.start())?, g)?.is_lt()
            || !integer_cmp(t, int(b.end())?, g)?.is_lt()
            || !pass(s, residual, g)?
        {
            continue;
        }
        rows = integer_add(&rows, &one, g)?;
        if let Value::Integer(v) = s.input().value {
            values = integer_add(&values, &one, g)?;
            total = integer_add(&total, v, g)?;
            if min.is_none() || integer_cmp(v, min.expect("set minimum"), g)?.is_lt() {
                min = Some(v)
            }
            if max.is_none() || integer_cmp(v, max.expect("set maximum"), g)?.is_gt() {
                max = Some(v)
            }
        }
    }
    let start = integer_mul(int(b.ordinal())?, int(window.width.value())?, g)?;
    let nominal_start = integer_add(int(window.origin.value())?, &start, g)?;
    start.release_checked()?;
    let nominal_end = integer_add(&nominal_start, int(window.width.value())?, g)?;
    let sum = if values.is_zero() {
        total.release_checked()?;
        Value::Null
    } else {
        Value::Integer(total)
    };
    let min = match min {
        Some(v) => Value::Integer(v.copy_charged(g)?),
        None => Value::Null,
    };
    let max = match max {
        Some(v) => Value::Integer(v.copy_charged(g)?),
        None => Value::Null,
    };
    one.release_checked()?;
    Ok(Aggregate {
        bucket: b,
        nominal_start,
        nominal_end,
        count_rows: rows,
        count_values: values,
        sum,
        min,
        max,
    })
}
#[allow(clippy::too_many_arguments)]
pub fn group<'a>(
    window: &Window<'_, 'a>,
    series: Id,
    payload_type: TypeDescriptor,
    expected: &[Id],
    samples: &[&Sample<'_, 'a>],
    zero: &Value<'a>,
    one: &Value<'a>,
    include_empty: bool,
    residual: Option<&Value<'a>>,
    allowed: bool,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Buckets<'a>> {
    check(g, c)?;
    if !allowed
        || series == [0; 16]
        || expected.len() != samples.len()
        || payload_type.declared() != DeclaredType::Integer
        || payload_type.context() != window.axis.scalar.context()
    {
        return Err(invalid());
    }
    for t in [window.origin, window.width, window.lower, window.upper] {
        tick(window.axis, t.axis(), t.value(), g, c)?;
    }
    if !zero.same_ledger(g)
        || !one.same_ledger(g)
        || !int(zero)?.is_zero()
        || !integer_cmp(int(one)?, int(zero)?, g)?.is_gt()
        || int(one)?.limbs() != [1]
        || !integer_cmp(int(window.width.value())?, int(zero)?, g)?.is_gt()
        || integer_cmp(int(window.lower.value())?, int(window.upper.value())?, g)?.is_gt()
    {
        return Err(invalid());
    }
    if residual.is_some_and(|v| !v.same_ledger(g) || !matches!(v, Value::Integer(_) | Value::Null))
    {
        return Err(invalid());
    }
    // Every supplied sample validated even when range empty or no predicate matches.
    let mut order = g.try_retained_vector(u64::try_from(samples.len()).map_err(|_| invalid())?)?;
    for (i, s) in samples.iter().enumerate() {
        check(g, c)?;
        let x = s.input();
        if x.identity != expected[i]
            || x.series != series
            || x.payload_type != payload_type
            || x.scope != window.axis.scope
            || x.timestamp.axis() != window.axis
            || !x.value.same_ledger(g)
            || !matches!(x.value, Value::Integer(_) | Value::Null)
        {
            return Err(invalid());
        }
        tick(window.axis, x.timestamp.axis(), x.timestamp.value(), g, c)?;
        if samples[..i]
            .iter()
            .any(|p| p.input().identity == x.identity)
        {
            return Err(invalid());
        }
        g.consume_work(u64::try_from(i).map_err(|_| invalid())?)?;
        if within(s, window, g)? && pass(s, residual, g)? {
            order.try_push(*s)?;
            let mut k = order.as_slice().len() - 1;
            while k > 0 {
                check(g, c)?;
                let a = order.as_slice()[k - 1].input();
                let b = order.as_slice()[k].input();
                let cmp = integer_cmp(int(a.timestamp.value())?, int(b.timestamp.value())?, g)?;
                if cmp.is_lt() || cmp.is_eq() && a.identity < b.identity {
                    break;
                }
                order.as_mut_slice().swap(k - 1, k);
                k -= 1;
            }
        }
    }
    let empty = integer_cmp(int(window.lower.value())?, int(window.upper.value())?, g)?.is_eq();
    // Determine exact admitted cardinality without allocation of result rows.
    let mut count = 0u64;
    if include_empty && !empty {
        let mut at = window.lower.value().copy_charged(g)?;
        loop {
            check(g, c)?;
            let b = bucket(
                window,
                tick(window.axis, window.axis, &at, g, c)?,
                zero,
                one,
                g,
                c,
            )?;
            count = count.checked_add(1).ok_or_else(invalid)?;
            let next = b.end().copy_charged(g)?;
            b.release_checked()?;
            at.release_checked()?;
            at = next;
            if integer_cmp(int(&at)?, int(window.upper.value())?, g)?.is_eq() {
                break;
            }
        }
        at.release_checked()?;
    } else {
        let mut prior = None;
        for s in order.as_slice() {
            let b = bucket(window, s.input().timestamp, zero, one, g, c)?;
            let distinct = match &prior {
                None => true,
                Some(p) => !integer_cmp(int(p)?, int(b.ordinal())?, g)?.is_eq(),
            };
            if distinct {
                count = count.checked_add(1).ok_or_else(invalid)?;
                prior = Some(b.ordinal().copy_charged(g)?)
            }
            b.release_checked()?;
        }
    }
    let mut out = Buckets(g.try_retained_vector(count)?);
    if include_empty && !empty {
        let mut at = window.lower.value().copy_charged(g)?;
        loop {
            check(g, c)?;
            let b = bucket(
                window,
                tick(window.axis, window.axis, &at, g, c)?,
                zero,
                one,
                g,
                c,
            )?;
            let next = b.end().copy_charged(g)?;
            out.0
                .try_push_owned(aggregate(b, order.as_slice(), window, residual, g, c)?)
                .map_err(|_| invalid())?;
            at.release_checked()?;
            at = next;
            if integer_cmp(int(&at)?, int(window.upper.value())?, g)?.is_eq() {
                break;
            }
        }
        at.release_checked()?;
    } else {
        for s in order.as_slice() {
            let b = bucket(window, s.input().timestamp, zero, one, g, c)?;
            let distinct = match out.rows().last() {
                None => true,
                Some(p) => !integer_cmp(int(p.bucket.ordinal())?, int(b.ordinal())?, g)?.is_eq(),
            };
            if distinct {
                out.0
                    .try_push_owned(aggregate(b, order.as_slice(), window, residual, g, c)?)
                    .map_err(|_| invalid())?
            } else {
                b.release_checked()?
            }
        }
    }
    order.release_checked()?;
    check(g, c)?;
    Ok(out)
}
