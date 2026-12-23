//! MODEL-TEMP1-overlap-pure exact supplied half-open relationship interval.
//! No history lookup, clock, write constraint or temporal provider.
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{compare_keys, DeclaredType, TypeDescriptor, TypeRole, Value};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Basis {
    pub scope: [u8; 16],
    pub axis: [u8; 16],
    pub version: u64,
    pub recorded_cut: u64,
    pub descriptor: TypeDescriptor,
}
#[derive(Clone, Copy)]
pub struct Interval<'v, 'a> {
    pub basis: Basis,
    pub lo: &'v Value<'a>,
    pub hi: &'v Value<'a>,
}
pub struct Endpoint<'v, 'a> {
    pub id: [u8; 16],
    pub interval: Interval<'v, 'a>,
}
pub struct Edge<'v, 'a> {
    pub id: [u8; 16],
    pub left: [u8; 16],
    pub right: [u8; 16],
    pub interval: Interval<'v, 'a>,
}
#[allow(clippy::large_enum_variant)] // Inline borrowed witness; avoid hidden allocation.
pub enum Overlap<'v, 'a> {
    Disjoint,
    Present(Interval<'v, 'a>),
}
fn check(c: &core::sync::atomic::AtomicBool, g: &mut RequestGrant<'_>) -> Result<()> {
    if c.load(core::sync::atomic::Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
fn validate<'a>(
    i: Interval<'_, 'a>,
    b: Basis,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    check(c, g)?;
    if i.basis != b
        || b.scope == [0; 16]
        || b.axis == [0; 16]
        || b.descriptor.role() != TypeRole::Key
        || b.descriptor.declared() != DeclaredType::Integer
    {
        return Err(crate::invalid());
    }
    if !i.lo.same_ledger(g) || !i.hi.same_ledger(g) {
        return Err(crate::denied());
    }
    if !compare_keys(b.descriptor, i.lo, i.hi, g)?.is_lt() {
        return Err(crate::invalid());
    }
    check(c, g)
}
pub fn overlap<'v, 'a>(
    basis: Basis,
    edge: Edge<'v, 'a>,
    left: Option<Endpoint<'v, 'a>>,
    right: Option<Endpoint<'v, 'a>>,
    request: Interval<'v, 'a>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Overlap<'v, 'a>> {
    check(c, g)?;
    let (Some(l), Some(r)) = (left, right) else {
        return Err(crate::invalid());
    };
    if edge.id == [0; 16]
        || edge.left == [0; 16]
        || edge.right == [0; 16]
        || l.id != edge.left
        || r.id != edge.right
    {
        return Err(crate::invalid());
    }
    let intervals = [edge.interval, l.interval, r.interval, request];
    for i in intervals {
        validate(i, basis, g, c)?;
    }
    let mut lo = request.lo;
    let mut hi = request.hi;
    for i in intervals {
        if compare_keys(basis.descriptor, lo, i.lo, g)?.is_lt() {
            lo = i.lo;
        }
        if compare_keys(basis.descriptor, hi, i.hi, g)?.is_gt() {
            hi = i.hi;
        }
    }
    let yes = compare_keys(basis.descriptor, lo, hi, g)?.is_lt();
    check(c, g)?;
    Ok(if yes {
        Overlap::Present(Interval { basis, lo, hi })
    } else {
        Overlap::Disjoint
    })
}
