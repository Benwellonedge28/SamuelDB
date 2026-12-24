//! QDATA1 typed inert histogram. Logical wire ordering and exact count sum;
//! no device, simulator, source-authentication, conversion or live authority.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{
    add_integer_values, compare_keys, DeclaredType, TypeDescriptor, TypeRole, Value,
};
pub type Id = [u8; 16];
pub struct HistogramDescriptor<'v> {
    pub scope: Id,
    pub identity: Id,
    pub revision: u64,
    pub source: Id,
    pub wires: &'v [Id],
    pub count_type: TypeDescriptor,
}
pub struct Bin<'v, 'a> {
    pub bits: &'v [u8],
    pub count: &'v Value<'a>,
}
pub struct Histogram<'v, 'a> {
    descriptor: &'v HistogramDescriptor<'v>,
    bins: &'v [Bin<'v, 'a>],
    total: &'v Value<'a>,
}
impl<'v, 'a> Histogram<'v, 'a> {
    pub fn descriptor(&self) -> &HistogramDescriptor<'v> {
        self.descriptor
    }
    pub fn bins(&self) -> &[Bin<'v, 'a>] {
        self.bins
    }
    pub fn total(&self) -> &Value<'a> {
        self.total
    }
}
fn check(c: &AtomicBool, g: &mut RequestGrant<'_>) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
pub fn histogram<'v, 'a>(
    expected: &'v HistogramDescriptor<'v>,
    actual: &HistogramDescriptor<'_>,
    bins: &'v [Bin<'v, 'a>],
    total: &'v Value<'a>,
    zero: &Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Histogram<'v, 'a>> {
    check(c, g)?;
    if expected.scope != actual.scope
        || expected.identity != actual.identity
        || expected.source != actual.source
        || expected.revision != actual.revision
        || expected.count_type != actual.count_type
        || expected.count_type.declared() != DeclaredType::Integer
        || expected.count_type.role() != TypeRole::Key
        || [expected.scope, expected.identity, expected.source].contains(&[0; 16])
        || expected.wires.len() != actual.wires.len()
        || !matches!(zero,Value::Integer(n) if n.is_zero())
        || !zero.same_ledger(g)
        || !total.same_ledger(g)
    {
        return Err(crate::invalid());
    }
    for (i, id) in expected.wires.iter().enumerate() {
        check(c, g)?;
        if *id == [0; 16] || *id != actual.wires[i] {
            return Err(crate::invalid());
        }
        for old in &expected.wires[..i] {
            check(c, g)?;
            if old == id {
                return Err(crate::invalid());
            }
        }
    }
    let mut sum = zero.copy_charged(g)?;
    let result = (|| {
        let mut previous: Option<&[u8]> = None;
        for bin in bins {
            check(c, g)?;
            g.consume_work(u64::try_from(bin.bits.len()).map_err(|_| crate::exhausted())?)?;
            if bin.bits.len() != expected.wires.len()
                || bin.bits.iter().any(|v| *v > 1)
                || previous.is_some_and(|p| p >= bin.bits)
                || !bin.count.same_ledger(g)
                || !compare_keys(expected.count_type, bin.count, zero, g)?.is_gt()
            {
                return Err(crate::invalid());
            }
            let next = add_integer_values(expected.count_type, &sum, bin.count, g)?;
            let old = core::mem::replace(&mut sum, next);
            old.release_checked()?;
            previous = Some(bin.bits);
        }
        if !compare_keys(expected.count_type, &sum, total, g)?.is_eq() {
            return Err(crate::invalid());
        }
        check(c, g)
    })();
    result.and(sum.release_checked())?;
    Ok(Histogram {
        descriptor: expected,
        bins,
        total,
    })
}
