//! Inert exact view baseline and one-successor aggregate proposal.
//! The Query owner computes and independently verifies deltas. No current
//! report publication, transaction receipt or authoritative frontier follows.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{validate_value, DeclaredType, TypeDescriptor, Value};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ViewBasis {
    pub scope: [u8; 16],
    pub identity: [u8; 16],
    pub version: u64,
    pub scalar: TypeDescriptor,
    pub frontier: u64,
}
pub struct Baseline<'v, 'a> {
    basis: ViewBasis,
    aggregate: &'v Value<'a>,
}
impl<'v, 'a> Baseline<'v, 'a> {
    pub fn basis(&self) -> ViewBasis {
        self.basis
    }
    pub fn aggregate(&self) -> &'v Value<'a> {
        self.aggregate
    }
}
pub struct ViewProposal<'a> {
    prior: ViewBasis,
    basis: ViewBasis,
    aggregate: Value<'a>,
}
impl<'a> ViewProposal<'a> {
    pub fn prior_basis(&self) -> ViewBasis {
        self.prior
    }
    pub fn basis(&self) -> ViewBasis {
        self.basis
    }
    pub fn aggregate(&self) -> &Value<'a> {
        &self.aggregate
    }
    pub fn release_checked(self) -> Result<()> {
        self.aggregate.release_checked()
    }
}
fn check(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
fn validate<'a>(
    basis: ViewBasis,
    aggregate: &Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<()> {
    check(g, c)?;
    if [basis.scope, basis.identity].contains(&[0; 16])
        || basis.scalar.declared() != DeclaredType::Integer
        || basis.scalar.allows_null()
    {
        return Err(crate::invalid());
    }
    if !aggregate.same_ledger(g) {
        return Err(crate::denied());
    }
    validate_value(basis.scalar, aggregate)
}
pub fn validate_baseline<'v, 'a>(
    expected: ViewBasis,
    actual: ViewBasis,
    aggregate: &'v Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Baseline<'v, 'a>> {
    check(g, c)?;
    if expected != actual {
        return Err(crate::invalid());
    }
    validate(actual, aggregate, g, c)?;
    Ok(Baseline {
        basis: actual,
        aggregate,
    })
}
pub fn propose_successor<'a>(
    baseline: &Baseline<'_, 'a>,
    expected: ViewBasis,
    aggregate: &Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ViewProposal<'a>> {
    let prior = baseline.basis;
    validate(prior, baseline.aggregate, g, c)?;
    let successor = prior.frontier.checked_add(1).ok_or_else(crate::exhausted)?;
    if expected
        != (ViewBasis {
            frontier: successor,
            ..prior
        })
    {
        return Err(crate::invalid());
    }
    validate(expected, aggregate, g, c)?;
    let copy = aggregate.copy_charged(g)?;
    if let Err(e) = check(g, c) {
        copy.release_checked()?;
        return Err(e);
    }
    Ok(ViewProposal {
        prior,
        basis: expected,
        aggregate: copy,
    })
}
