//! Only complete exact fixture output, no ANN or hidden distance disclosure.
use crate::execution::exact_nearest::{scan, Candidate};
use core::sync::atomic::AtomicBool;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::vector::{Space, Vector};
use samueldb_numeric::BigInt;
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::Value;
pub struct Hit<'a> {
    pub key: BigInt<'a>,
    pub distance: Option<Value<'a>>,
}
pub struct Exact<'a> {
    hits: ChargedBuffer<'a, Vec<Hit<'a>>>,
    examined: usize,
}
impl Exact<'_> {
    pub fn hits(&self) -> &[Hit<'_>] {
        self.hits.as_slice()
    }
    pub fn complete_fixture_extent(&self) -> usize {
        self.examined
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut r = Ok(());
        while let Some(h) = self.hits.swap_remove_owned(0) {
            r = r.and(h.key.release_checked());
            if let Some(v) = h.distance {
                r = r.and(v.release_checked())
            }
        }
        r.and(self.hits.release_checked())
    }
}
#[allow(clippy::too_many_arguments)]
pub fn nearest<'a>(
    space: Space<'_>,
    target: &Vector<'_, 'a>,
    rows: &[Candidate<'_, 'a>],
    inventory: &[&BigInt<'a>],
    k: usize,
    zero: &Value<'a>,
    allowed: bool,
    with_distance: bool,
    distance_allowed: bool,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Exact<'a>> {
    let invalid = || G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope);
    if with_distance && !distance_allowed {
        return Err(invalid());
    }
    let mut ranked = scan(space, target, rows, inventory, k, zero, allowed, g, s)?;
    let mut hits =
        g.try_retained_vector(u64::try_from(ranked.as_slice().len()).map_err(|_| invalid())?)?;
    while !ranked.as_slice().is_empty() {
        // Reverse tail-removal followed by one reverse preserves rank order.
        let item = ranked
            .swap_remove_owned(ranked.as_slice().len() - 1)
            .ok_or_else(invalid)?;
        let distance = if with_distance {
            Some(item.score)
        } else {
            item.score.release_checked()?;
            None
        };
        hits.try_push_owned(Hit {
            key: item.key,
            distance,
        })
        .map_err(|_| invalid())?;
    }
    hits.as_mut_slice().reverse();
    ranked.release_checked()?;
    if s.load(core::sync::atomic::Ordering::Acquire) {
        return Err(invalid());
    }
    Ok(Exact {
        hits,
        examined: rows.len(),
    })
}
