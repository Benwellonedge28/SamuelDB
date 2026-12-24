//! Complete two-role planar reference nested loop, stable left-major order.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::spatial::{
    intersects_pair, validate_geometry, validate_space, Geometry, Space,
};
use samueldb_numeric::{integer_cmp, BigInt};
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub struct Item<'v, 'a> {
    pub key: &'v BigInt<'a>,
    pub geometry: Geometry<'v, 'a>,
}
pub struct Role<'v, 'a> {
    pub id: [u8; 16],
    pub space: Space,
    pub rows: &'v [Item<'v, 'a>],
    pub expected_keys: &'v [&'v BigInt<'a>],
    pub allowed: bool,
}
pub struct Pair<'a> {
    pub left: BigInt<'a>,
    pub right: BigInt<'a>,
}
pub struct Matches<'a>(ChargedBuffer<'a, Vec<Pair<'a>>>);
impl Matches<'_> {
    pub fn pairs(&self) -> &[Pair<'_>] {
        self.0.as_slice()
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut r = Ok(());
        while let Some(p) = self.0.swap_remove_owned(0) {
            r = r
                .and(p.left.release_checked())
                .and(p.right.release_checked())
        }
        r.and(self.0.release_checked())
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
fn validate<'a>(role: &Role<'_, 'a>, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
    if !role.allowed || role.id == [0; 16] || role.rows.len() != role.expected_keys.len() {
        return Err(invalid());
    }
    for (i, r) in role.rows.iter().enumerate() {
        check(g, c)?;
        if !r.key.same_ledger(g)
            || !role.expected_keys[i].same_ledger(g)
            || !integer_cmp(r.key, role.expected_keys[i], g)?.is_eq()
            || i > 0 && !integer_cmp(role.rows[i - 1].key, r.key, g)?.is_lt()
        {
            return Err(invalid());
        }
        validate_geometry(&r.geometry, role.space, g, c)?;
    }
    Ok(())
}
pub fn join<'a>(
    left: &Role<'_, 'a>,
    right: &Role<'_, 'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Matches<'a>> {
    check(g, c)?;
    if left.id == right.id || left.space != right.space {
        return Err(invalid());
    }
    validate_space(left.space, g, c)?;
    validate(left, g, c)?;
    validate(right, g, c)?;
    let mut count = 0u64;
    for a in left.rows {
        for b in right.rows {
            check(g, c)?;
            if intersects_pair(&a.geometry, &b.geometry, left.space, g, c)? {
                count = count.checked_add(1).ok_or_else(invalid)?
            }
        }
    }
    let mut out = Matches(g.try_retained_vector(count)?);
    for a in left.rows {
        for b in right.rows {
            check(g, c)?;
            if intersects_pair(&a.geometry, &b.geometry, left.space, g, c)? {
                let pair = Pair {
                    left: a.key.copy_charged(g)?,
                    right: b.key.copy_charged(g)?,
                };
                out.0.try_push_owned(pair).map_err(|_| invalid())?;
            }
        }
    }
    check(g, c)?;
    Ok(out)
}
