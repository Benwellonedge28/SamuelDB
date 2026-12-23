//! Complete finite exact semantic eligibility and minimum comparable cost selection.
use super::{compare_cost, denied, invalid, step, Cost};
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanBasis {
    pub fixture: [u8; 16],
    pub scope: [u8; 16],
    pub profile: [u8; 16],
    pub type_role: [u8; 32],
    pub order: [u8; 32],
    pub multiplicity: [u8; 32],
    pub policy_use: [u8; 32],
    pub coverage: [u8; 32],
}
#[derive(Clone, Copy)]
pub struct Alternative<'v, 'a> {
    pub id: [u8; 16],
    pub basis: PlanBasis,
    pub exact: bool,
    pub permission: bool,
    pub coverage_complete: bool,
    pub fixture_qualified: bool,
    pub cost: Cost<'v, 'a>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceReason {
    MinimumExactCost,
    ReferenceFallback,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: [u8; 16],
    pub reason: ChoiceReason,
}
pub fn choose<'a>(
    basis: PlanBasis,
    reference: [u8; 16],
    cost_basis: Cost<'_, 'a>,
    alternatives: &[Alternative<'_, 'a>],
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Choice> {
    step(g, s)?;
    if alternatives.len() < 2 {
        return Err(invalid());
    }
    let mut best: Option<Alternative<'_, 'a>> = None;
    let mut fallback = None;
    let mut unknown = false;
    for (i, &a) in alternatives.iter().enumerate() {
        step(g, s)?;
        for p in &alternatives[..i] {
            step(g, s)?;
            if p.id == a.id {
                return Err(invalid());
            }
        }
        if a.basis != basis
            || !a.exact
            || !a.permission
            || !a.coverage_complete
            || !a.fixture_qualified
        {
            continue;
        }
        if a.id == reference {
            fallback = Some(a.id);
        }
        if compare_cost(a.cost, a.cost, g, s)?.is_none()
            || cost_basis.model != a.cost.model
            || cost_basis.version != a.cost.version
            || cost_basis.cohort != a.cost.cohort
        {
            unknown = true;
            continue;
        }
        if let Some(old) = best {
            match compare_cost(a.cost, old.cost, g, s)? {
                Some(Ordering::Less) => best = Some(a),
                Some(Ordering::Equal) if a.id < old.id => best = Some(a),
                Some(_) => {}
                None => unknown = true,
            }
        } else {
            best = Some(a);
        }
    }
    step(g, s)?;
    if unknown {
        return Ok(Choice {
            id: fallback.ok_or_else(denied)?,
            reason: ChoiceReason::ReferenceFallback,
        });
    }
    Ok(Choice {
        id: best.ok_or_else(denied)?.id,
        reason: ChoiceReason::MinimumExactCost,
    })
}
