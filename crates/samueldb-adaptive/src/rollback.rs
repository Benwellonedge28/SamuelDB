//! Read-only original-operation rollback eligibility, never inverse execution.
use crate::{invalid, Context, Id, Scope};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
pub(crate) enum Original {
    Unresolved {
        scope: Scope,
        operation: Id,
    },
    Applied {
        scope: Scope,
        operation: Id,
        from: u64,
        to: u64,
        confirmed: bool,
    },
    Other {
        scope: Scope,
        operation: Id,
    },
}
#[derive(Clone, Copy)]
pub(crate) struct Inverse {
    pub scope: Scope,
    pub operation: Id,
    pub from: u64,
    pub to: u64,
    pub approved: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct Evidence {
    pub scope: Scope,
    pub predecessor: Option<u64>,
    pub newer_effects: Option<bool>,
    pub unsafe_pins: Option<bool>,
    pub dependents_complete: bool,
    pub inverse: Option<Inverse>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    ResolveOriginal(Id),
    NeedsOperator,
    EligibleIntent(Id),
}
pub(crate) fn evaluate<'a>(
    c: &Context<'_, 'a>,
    original: Original,
    e: Evidence,
    g: &mut RequestGrant<'a>,
) -> Result<Decision> {
    c.advice(g)?;
    let (scope, operation) = match original {
        Original::Unresolved { scope, operation }
        | Original::Applied {
            scope, operation, ..
        }
        | Original::Other { scope, operation } => (scope, operation),
    };
    c.check(scope, g)?;
    if operation == [0; 16] {
        return Err(invalid());
    }
    if matches!(original, Original::Unresolved { .. }) {
        c.advice(g)?;
        return Ok(Decision::ResolveOriginal(operation));
    }
    c.check(e.scope, g)?;
    let Original::Applied {
        from,
        to,
        confirmed,
        ..
    } = original
    else {
        c.advice(g)?;
        return Ok(Decision::NeedsOperator);
    };
    let Some(i) = e.inverse else {
        c.advice(g)?;
        return Ok(Decision::NeedsOperator);
    };
    c.check(i.scope, g)?;
    let eligible = confirmed
        && from < to
        && to == c.scope().generation
        && e.predecessor == Some(from)
        && e.newer_effects == Some(false)
        && e.unsafe_pins == Some(false)
        && e.dependents_complete
        && i.approved
        && i.operation == operation
        && i.from == to
        && i.to == from;
    c.advice(g)?;
    Ok(if eligible {
        Decision::EligibleIntent(operation)
    } else {
        Decision::NeedsOperator
    })
}
