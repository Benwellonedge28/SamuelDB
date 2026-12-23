//! Exact immutable one-successor synthetic aggregate transition.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::relational::view::{
    propose_successor, validate_baseline, ViewBasis, ViewProposal,
};
use samueldb_numeric::{integer_add, integer_cmp, integer_sub, BigInt};
use samueldb_resource::RequestGrant;
use samueldb_types::Value;
pub struct Row<'v, 'a> {
    pub key: &'v BigInt<'a>,
    pub value: &'v Value<'a>,
}
pub struct Delta<'v, 'a> {
    pub key: &'v BigInt<'a>,
    pub before: Option<&'v Value<'a>>,
    pub after: Option<&'v Value<'a>>,
}
pub struct Aggregate<'a> {
    pub rows: BigInt<'a>,
    pub nonnull: BigInt<'a>,
    pub sum: BigInt<'a>,
}
impl Aggregate<'_> {
    pub fn sum_present(&self) -> Option<&BigInt<'_>> {
        (!self.nonnull.is_zero()).then_some(&self.sum)
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows
            .release_checked()
            .and(self.nonnull.release_checked())
            .and(self.sum.release_checked())
    }
}
pub struct Proposal<'a> {
    pub aggregate: Aggregate<'a>,
    pub metadata: ViewProposal<'a>,
}
impl Proposal<'_> {
    pub fn release_checked(self) -> Result<()> {
        self.aggregate
            .release_checked()
            .and(self.metadata.release_checked())
    }
}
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
fn valid(v: &Value<'_>, g: &RequestGrant<'_>) -> bool {
    matches!(v, Value::Integer(_) | Value::Null) && v.same_ledger(g)
}
fn same(a: Option<&Value<'_>>, b: Option<&Value<'_>>, g: &mut RequestGrant<'_>) -> Result<bool> {
    Ok(match (a, b) {
        (None, None) | (Some(Value::Null), Some(Value::Null)) => true,
        (Some(Value::Integer(a)), Some(Value::Integer(b))) => integer_cmp(a, b, g)?.is_eq(),
        _ => false,
    })
}
fn eq(a: &Aggregate<'_>, b: &Aggregate<'_>, g: &mut RequestGrant<'_>) -> Result<bool> {
    Ok(integer_cmp(&a.rows, &b.rows, g)?.is_eq()
        && integer_cmp(&a.nonnull, &b.nonnull, g)?.is_eq()
        && integer_cmp(&a.sum, &b.sum, g)?.is_eq())
}
fn alter<'a>(
    a: &mut Aggregate<'a>,
    v: &Value<'a>,
    plus: bool,
    one: &BigInt<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    let op = if plus { integer_add } else { integer_sub };
    a.rows = op(&a.rows, one, g)?;
    if let Value::Integer(v) = v {
        a.nonnull = op(&a.nonnull, one, g)?;
        a.sum = op(&a.sum, v, g)?;
    }
    if integer_cmp(&a.rows, &BigInt::zero(), g)?.is_lt()
        || integer_cmp(&a.nonnull, &BigInt::zero(), g)?.is_lt()
        || integer_cmp(&a.nonnull, &a.rows, g)?.is_gt()
    {
        return Err(invalid());
    }
    Ok(())
}
fn recompute<'a>(
    rows: &[Row<'_, 'a>],
    one: &BigInt<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Aggregate<'a>> {
    let mut a = Aggregate {
        rows: BigInt::zero(),
        nonnull: BigInt::zero(),
        sum: BigInt::zero(),
    };
    for (i, r) in rows.iter().enumerate() {
        check(g, c)?;
        if !r.key.same_ledger(g)
            || !valid(r.value, g)
            || i > 0 && !integer_cmp(rows[i - 1].key, r.key, g)?.is_lt()
        {
            return Err(invalid());
        }
        alter(&mut a, r.value, true, one, g)?;
    }
    Ok(a)
}
fn lookup<'v, 'a>(
    rows: &'v [Row<'v, 'a>],
    key: &BigInt<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Option<&'v Value<'a>>> {
    for r in rows {
        check(g, c)?;
        if integer_cmp(r.key, key, g)?.is_eq() {
            return Ok(Some(r.value));
        }
    }
    Ok(None)
}
#[allow(clippy::too_many_arguments)]
pub fn apply<'a>(
    basis: ViewBasis,
    successor: ViewBasis,
    baseline: &[Row<'_, 'a>],
    after: &[Row<'_, 'a>],
    expected: &Aggregate<'a>,
    delta: &[Delta<'_, 'a>],
    allowed_complete: bool,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Proposal<'a>> {
    check(g, c)?;
    if !allowed_complete
        || basis.frontier.checked_add(1) != Some(successor.frontier)
        || successor
            != (ViewBasis {
                frontier: successor.frontier,
                ..basis
            })
        || ![&expected.rows, &expected.nonnull, &expected.sum]
            .iter()
            .all(|x| x.same_ledger(g))
    {
        return Err(invalid());
    }
    let old_value = Value::Integer(expected.sum.copy_charged(g)?);
    let metadata = validate_baseline(basis, basis, &old_value, g, c)?;
    let one = BigInt::from_u64(1, g)?;
    let mut state = recompute(baseline, &one, g, c)?;
    if !eq(&state, expected, g)? {
        return Err(invalid());
    }
    let recomputed = recompute(after, &one, g, c)?;
    for (i, d) in delta.iter().enumerate() {
        check(g, c)?;
        if !d.key.same_ledger(g)
            || d.before.is_some_and(|v| !valid(v, g))
            || d.after.is_some_and(|v| !valid(v, g))
            || i > 0 && !integer_cmp(delta[i - 1].key, d.key, g)?.is_lt()
            || !same(d.before, lookup(baseline, d.key, g, c)?, g)?
            || !same(d.after, lookup(after, d.key, g, c)?, g)?
            || same(d.before, d.after, g)?
        {
            return Err(invalid());
        }
        if let Some(v) = d.before {
            alter(&mut state, v, false, &one, g)?
        }
        if let Some(v) = d.after {
            alter(&mut state, v, true, &one, g)?
        }
    }
    // Independent complete key-change comparison, not just coincident aggregate.
    for r in baseline.iter().chain(after) {
        check(g, c)?;
        if !same(
            lookup(baseline, r.key, g, c)?,
            lookup(after, r.key, g, c)?,
            g,
        )? {
            let mut covered = false;
            for d in delta {
                check(g, c)?;
                if integer_cmp(d.key, r.key, g)?.is_eq() {
                    covered = true;
                    break;
                }
            }
            if !covered {
                return Err(invalid());
            }
        }
    }
    if !eq(&state, &recomputed, g)? {
        return Err(invalid());
    }
    recomputed.release_checked()?;
    one.release_checked()?;
    let new_value = Value::Integer(state.sum.copy_charged(g)?);
    let proposal = propose_successor(&metadata, successor, &new_value, g, c)?;
    new_value.release_checked()?;
    old_value.release_checked()?;
    check(g, c)?;
    Ok(Proposal {
        aggregate: state,
        metadata: proposal,
    })
}
