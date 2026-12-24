use super::{check, compatible, Space};
use core::sync::atomic::AtomicBool;
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
use samueldb_types::{validate_key, Value};
pub struct Vector<'v, 'a> {
    space: Space<'v>,
    values: ChargedBuffer<'a, Vec<Value<'a>>>,
}
impl<'v, 'a> Vector<'v, 'a> {
    pub fn space(&self) -> Space<'v> {
        self.space
    }
    pub fn values(&self) -> &[Value<'a>] {
        self.values.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        release(self.values)
    }
}
fn release(mut v: ChargedBuffer<'_, Vec<Value<'_>>>) -> Result<()> {
    let mut r = Ok(());
    while let Some(x) = v.swap_remove_owned(0) {
        r = r.and(x.release_checked())
    }
    r.and(v.release_checked())
}
pub fn construct<'v, 'a>(
    expected: Space<'v>,
    actual: Space<'_>,
    input: &[Value<'a>],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Vector<'v, 'a>> {
    compatible(&expected, &actual, g, c)?;
    if input.len() != expected.axes.len() {
        return Err(crate::invalid());
    }
    for v in input {
        check(g, c)?;
        if !v.same_ledger(g) {
            return Err(crate::denied());
        }
        validate_key(expected.coordinate, v)?
    }
    let mut values =
        g.try_retained_vector(u64::try_from(input.len()).map_err(|_| crate::exhausted())?)?;
    let stage = (|| {
        for v in input {
            check(g, c)?;
            let copy = v.copy_charged(g)?;
            if let Err(x) = values.try_push_owned(copy) {
                x.release_checked()?;
                return Err(crate::exhausted());
            }
        }
        check(g, c)
    })();
    if let Err(e) = stage {
        release(values)?;
        return Err(e);
    }
    Ok(Vector {
        space: expected,
        values,
    })
}
