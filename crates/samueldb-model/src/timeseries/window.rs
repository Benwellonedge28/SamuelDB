//! Arbitrary precision floor division and exact clipped half-open interval.
use super::{check, tick, Axis, Tick};
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{
    add_integer_values, compare_keys, div_rem_integer_values, mul_integer_values,
    sub_integer_values, Value,
};
pub struct Window<'v, 'a> {
    pub axis: Axis,
    pub origin: Tick<'v, 'a>,
    pub width: Tick<'v, 'a>,
    pub lower: Tick<'v, 'a>,
    pub upper: Tick<'v, 'a>,
}
pub struct Bucket<'a> {
    ordinal: Value<'a>,
    start: Value<'a>,
    end: Value<'a>,
}
impl<'a> Bucket<'a> {
    pub fn ordinal(&self) -> &Value<'a> {
        &self.ordinal
    }
    pub fn start(&self) -> &Value<'a> {
        &self.start
    }
    pub fn end(&self) -> &Value<'a> {
        &self.end
    }
    pub fn release_checked(self) -> Result<()> {
        self.ordinal
            .release_checked()
            .and(self.start.release_checked())
            .and(self.end.release_checked())
    }
}
// Fixed-size owner-held scratch only: each numeric result retained before any
// intermediate is disposed; release all independent cells on every refusal.
struct Scratch<'a> {
    slots: [Option<Value<'a>>; 8],
}
impl<'a> Scratch<'a> {
    fn new() -> Self {
        Self {
            slots: core::array::from_fn(|_| None),
        }
    }
    fn get(&self, i: usize) -> &Value<'a> {
        self.slots[i]
            .as_ref()
            .expect("internal initialized arithmetic slot")
    }
    fn put(&mut self, i: usize, v: Value<'a>) {
        debug_assert!(self.slots[i].is_none());
        self.slots[i] = Some(v)
    }
    fn take(&mut self, i: usize) -> Value<'a> {
        self.slots[i]
            .take()
            .expect("internal initialized arithmetic slot")
    }
    fn release(mut self) -> Result<()> {
        let mut r = Ok(());
        for x in &mut self.slots {
            if let Some(v) = x.take() {
                r = r.and(v.release_checked())
            }
        }
        r
    }
}
pub fn bucket<'a>(
    window: &Window<'_, 'a>,
    at: Tick<'_, 'a>,
    zero: &Value<'a>,
    one: &Value<'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Bucket<'a>> {
    let axis = window.axis;
    for t in [window.origin, window.width, window.lower, window.upper, at] {
        tick(axis, t.axis(), t.value(), g, c)?;
    }
    let d = axis.scalar;
    if !matches!(zero,Value::Integer(n) if n.is_zero())
        || !matches!(one,Value::Integer(n) if n.limbs()==[1])
        || !zero.same_ledger(g)
        || !one.same_ledger(g)
    {
        return Err(crate::invalid());
    }
    let l = window.lower.value();
    let u = window.upper.value();
    let w = window.width.value();
    let o = window.origin.value();
    if !compare_keys(d, one, zero, g)?.is_gt()
        || !compare_keys(d, w, zero, g)?.is_gt()
        || !compare_keys(d, l, u, g)?.is_lt()
        || compare_keys(d, at.value(), l, g)?.is_lt()
        || !compare_keys(d, at.value(), u, g)?.is_lt()
    {
        return Err(crate::invalid());
    }
    let mut s = Scratch::new();
    let result = (|| {
        check(g, c)?;
        s.put(0, sub_integer_values(d, at.value(), o, g)?);
        let (q, r) = div_rem_integer_values(d, s.get(0), w, g)?;
        s.put(1, q);
        s.put(2, r);
        let ordinal = if compare_keys(d, s.get(2), zero, g)?.is_lt() {
            sub_integer_values(d, s.get(1), one, g)?
        } else {
            s.get(1).copy_charged(g)?
        };
        s.put(3, ordinal);
        check(g, c)?;
        s.put(4, mul_integer_values(d, s.get(3), w, g)?);
        s.put(5, add_integer_values(d, o, s.get(4), g)?);
        s.put(6, add_integer_values(d, s.get(5), w, g)?);
        let start = if compare_keys(d, s.get(5), l, g)?.is_lt() {
            l
        } else {
            s.get(5)
        };
        let start = start.copy_charged(g)?;
        s.put(7, start);
        let end = if compare_keys(d, s.get(6), u, g)?.is_gt() {
            u
        } else {
            s.get(6)
        };
        let end = end.copy_charged(g)?;
        if let Err(e) = check(g, c) {
            end.release_checked()?;
            return Err(e);
        }
        Ok(end)
    })();
    match result {
        Err(e) => {
            s.release()?;
            Err(e)
        }
        Ok(end) => {
            let ordinal = s.take(3);
            let start = s.take(7);
            if let Err(e) = s.release() {
                ordinal
                    .release_checked()
                    .and(start.release_checked())
                    .and(end.release_checked())?;
                return Err(e);
            }
            Ok(Bucket {
                ordinal,
                start,
                end,
            })
        }
    }
}
