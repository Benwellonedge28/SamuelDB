//! Exact squared L2 via original Numeric owner seam; partial score never returned.
use super::{check, compatible, Vector};
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{add_integer_values, mul_integer_values, sub_integer_values, Value};
pub fn squared_l2<'a>(
    a: &Vector<'_, 'a>,
    b: &Vector<'_, 'a>,
    zero: &Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Value<'a>> {
    compatible(&a.space(), &b.space(), g, c)?;
    if !matches!(zero,Value::Integer(n) if n.is_zero()) || !zero.same_ledger(g) {
        return Err(crate::invalid());
    }
    let d = a.space().coordinate;
    let mut sum = zero.copy_charged(g)?;
    let result = (|| {
        for (x, y) in a.values().iter().zip(b.values()) {
            check(g, c)?;
            if !x.same_ledger(g) || !y.same_ledger(g) {
                return Err(crate::denied());
            }
            let diff = sub_integer_values(d, x, y, g)?;
            let square = mul_integer_values(d, &diff, &diff, g);
            diff.release_checked()?;
            let square = square?;
            let next = add_integer_values(d, &sum, &square, g);
            square.release_checked()?;
            let old = core::mem::replace(&mut sum, next?);
            old.release_checked()?;
        }
        check(g, c)
    })();
    if let Err(e) = result {
        sum.release_checked()?;
        return Err(e);
    }
    Ok(sum)
}
