//! Exact complete typed ordered/bag semantic comparison of inert supplied rows.
use core::{
    cmp::Ordering,
    sync::atomic::{AtomicBool, Ordering as AtomicOrdering},
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_numeric::{decimal_cmp, integer_cmp, rational_cmp};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::{DeclaredType, Presence, Value};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Ordered,
    Bag,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    pub scope: [u8; 16],
    pub source: [u8; 16],
    pub version: u64,
    pub profile: [u8; 16],
    pub descriptor: [u8; 32],
    pub equality: [u8; 32],
    pub exact: bool,
    pub mode: Mode,
    pub complete: bool,
    pub permitted: bool,
    pub expected_count: u64,
}
pub struct Sequence<'v, 'a> {
    pub context: Context,
    pub types: &'v [DeclaredType],
    pub rows: &'v [&'v [Presence<&'v Value<'a>>]],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Different,
    Incomparable,
    Incomplete,
}
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
fn step(g: &mut RequestGrant<'_>, s: &AtomicBool) -> Result<()> {
    if s.load(AtomicOrdering::Acquire) {
        return Err(denied());
    }
    g.consume_work(1)
}
fn n(x: usize) -> Result<u64> {
    u64::try_from(x).map_err(|_| invalid())
}
fn validate<'a>(seq: &Sequence<'_, 'a>, g: &mut RequestGrant<'a>, s: &AtomicBool) -> Result<()> {
    for row in seq.rows {
        step(g, s)?;
        if row.len() != seq.types.len() {
            return Err(invalid());
        }
        for (cell, ty) in row.iter().zip(seq.types) {
            step(g, s)?;
            if let Presence::Present(v) = cell {
                if v.declared_type() != Some(*ty) {
                    return Err(invalid());
                }
                if !v.same_ledger(g) {
                    return Err(denied());
                }
            }
        }
    }
    Ok(())
}
fn cell_cmp<'a>(
    a: &Presence<&Value<'a>>,
    b: &Presence<&Value<'a>>,
    g: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    g.consume_work(1)?;
    let rank = |c: &Presence<&Value<'_>>| match c {
        Presence::Missing => 0,
        Presence::Null => 1,
        Presence::Present(_) => 2,
    };
    let order = rank(a).cmp(&rank(b));
    if order != Ordering::Equal {
        return Ok(order);
    }
    let (Presence::Present(a), Presence::Present(b)) = (a, b) else {
        return Ok(Ordering::Equal);
    };
    Ok(match (a, b) {
        (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),
        (Value::Integer(a), Value::Integer(b)) => integer_cmp(a, b, g)?,
        (Value::Decimal(a), Value::Decimal(b)) => decimal_cmp(a, b, g)?,
        (Value::Rational(a), Value::Rational(b)) => rational_cmp(a, b, g)?,
        (Value::Text(a), Value::Text(b)) => {
            g.consume_work(n(a.as_bytes().len().min(b.as_bytes().len()))?)?;
            a.as_bytes().cmp(b.as_bytes())
        }
        (Value::Bytes(a), Value::Bytes(b)) => {
            g.consume_work(n(a.as_bytes().len().min(b.as_bytes().len()))?)?;
            a.as_bytes().cmp(b.as_bytes())
        }
        _ => return Err(invalid()),
    })
}
fn row_cmp<'a>(
    a: &[Presence<&Value<'a>>],
    b: &[Presence<&Value<'a>>],
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Ordering> {
    for (a, b) in a.iter().zip(b) {
        step(g, s)?;
        let order = cell_cmp(a, b, g)?;
        if order != Ordering::Equal {
            return Ok(order);
        }
    }
    Ok(Ordering::Equal)
}
fn sorted<'a>(
    seq: &Sequence<'_, 'a>,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<usize>>> {
    let mut indexes = g.try_retained_vector(n(seq.rows.len())?)?;
    for i in 0..seq.rows.len() {
        step(g, s)?;
        indexes.try_push(i)?;
    }
    for i in 1..indexes.as_slice().len() {
        let mut j = i;
        while j > 0 {
            step(g, s)?;
            let a = indexes.as_slice()[j - 1];
            let b = indexes.as_slice()[j];
            if row_cmp(seq.rows[a], seq.rows[b], g, s)? != Ordering::Greater {
                break;
            }
            indexes.as_mut_slice().swap(j - 1, j);
            j -= 1;
        }
    }
    Ok(indexes)
}
pub fn compare<'a>(
    a: Sequence<'_, 'a>,
    b: Sequence<'_, 'a>,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Comparison> {
    step(g, s)?;
    let ac = a.context;
    let bc = b.context;
    if !ac.permitted || !bc.permitted {
        return Err(denied());
    }
    if ac.scope != bc.scope
        || ac.source != bc.source
        || ac.version != bc.version
        || ac.profile != bc.profile
        || ac.descriptor != bc.descriptor
        || ac.equality != bc.equality
        || !ac.exact
        || !bc.exact
        || ac.mode != bc.mode
        || a.types != b.types
    {
        return Ok(Comparison::Incomparable);
    }
    if !ac.complete
        || !bc.complete
        || n(a.rows.len())? != ac.expected_count
        || n(b.rows.len())? != bc.expected_count
    {
        return Ok(Comparison::Incomplete);
    }
    if ac.mode == Mode::Bag
        && a.types.iter().any(|t| {
            !matches!(
                t,
                DeclaredType::Integer | DeclaredType::Text | DeclaredType::Bytes
            )
        })
    {
        return Ok(Comparison::Incomparable);
    }
    validate(&a, g, s)?;
    validate(&b, g, s)?;
    if a.rows.len() != b.rows.len() {
        return Ok(Comparison::Different);
    }
    let mut equal = true;
    if ac.mode == Mode::Ordered {
        for (x, y) in a.rows.iter().zip(b.rows) {
            equal &= row_cmp(x, y, g, s)? == Ordering::Equal;
        }
    } else {
        let x = sorted(&a, g, s)?;
        let y = sorted(&b, g, s)?;
        for (&i, &j) in x.as_slice().iter().zip(y.as_slice()) {
            equal &= row_cmp(a.rows[i], b.rows[j], g, s)? == Ordering::Equal;
        }
        x.release_checked().and(y.release_checked())?;
    }
    step(g, s)?;
    Ok(if equal {
        Comparison::Equal
    } else {
        Comparison::Different
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_numeric::{BigInt, Sign};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn exact_ordered_bag_multiplicity_and_presence() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::InputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let a = Value::Integer(BigInt::from_limbs(Sign::Positive, &[1], &mut g).unwrap());
        let b = Value::Integer(BigInt::from_limbs(Sign::Positive, &[2], &mut g).unwrap());
        let ra = [Presence::Present(&a)];
        let rb = [Presence::Present(&b)];
        let left = [&ra[..], &ra[..], &rb[..]];
        let right = [&rb[..], &ra[..], &ra[..]];
        let c = Context {
            scope: [1; 16],
            source: [2; 16],
            version: 1,
            profile: [3; 16],
            descriptor: [4; 32],
            equality: [5; 32],
            exact: true,
            mode: Mode::Ordered,
            complete: true,
            permitted: true,
            expected_count: 3,
        };
        fn seq<'v, 'a>(
            context: Context,
            rows: &'v [&'v [Presence<&'v Value<'a>>]],
        ) -> Sequence<'v, 'a> {
            Sequence {
                context,
                types: &[DeclaredType::Integer],
                rows,
            }
        }
        assert_eq!(
            compare(seq(c, &left), seq(c, &right), &mut g, &s).unwrap(),
            Comparison::Different
        );
        let bag = Context {
            mode: Mode::Bag,
            ..c
        };
        assert_eq!(
            compare(seq(bag, &left), seq(bag, &right), &mut g, &s).unwrap(),
            Comparison::Equal
        );
        assert_eq!(
            compare(
                seq(bag, &left),
                seq(
                    Context {
                        expected_count: 2,
                        ..bag
                    },
                    &right[..2]
                ),
                &mut g,
                &s
            )
            .unwrap(),
            Comparison::Different
        );
        assert_eq!(
            compare(seq(bag, &left), seq(bag, &right[..2]), &mut g, &s).unwrap(),
            Comparison::Incomplete
        );
        let null = [Presence::Null];
        let missing = [Presence::Missing];
        assert_eq!(
            compare(
                seq(
                    Context {
                        expected_count: 1,
                        ..bag
                    },
                    &[&null]
                ),
                seq(
                    Context {
                        expected_count: 1,
                        ..bag
                    },
                    &[&missing]
                ),
                &mut g,
                &s
            )
            .unwrap(),
            Comparison::Different
        );
        a.release_checked().unwrap();
        b.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
