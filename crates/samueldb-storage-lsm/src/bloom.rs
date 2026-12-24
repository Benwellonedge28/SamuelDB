//! Private same-run deterministic filter (negative only).
use crate::{denied, invalid, live, Run};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub struct Filter<'r, 'a> {
    run: &'r Run<'a>,
    bits: u64,
    bytes: ChargedBuffer<'a, Vec<u8>>,
}
impl<'r, 'a> Filter<'r, 'a> {
    pub fn build(
        run: &'r Run<'a>,
        bits: u64,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        run.check(g)?;
        if bits == 0 {
            return Err(invalid());
        }
        let length = bits / 8 + u64::from(!bits.is_multiple_of(8));
        let mut bytes = g.try_retained_vector(length)?;
        for _ in 0..length {
            live(stop)?;
            g.consume_work(1)?;
            bytes.try_push(0)?;
        }
        for i in 0..run.len() {
            live(stop)?;
            let row = run.at(i, g)?.ok_or_else(invalid)?;
            let bit = row.key % bits;
            bytes.as_mut_slice()[(bit / 8) as usize] |= 1 << (bit % 8);
        }
        Ok(Self { run, bits, bytes })
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub fn possible(&self, run: &Run<'a>, key: u64, g: &mut RequestGrant<'a>) -> Result<bool> {
        if !core::ptr::eq(run, self.run) || !self.bytes.same_ledger(g) {
            return Err(denied());
        }
        run.check(g)?;
        g.consume_work(1)?;
        let bit = key % self.bits;
        Ok(self.bytes()[(bit / 8) as usize] & (1 << (bit % 8)) != 0)
    }
    pub fn release_checked(self) -> Result<()> {
        self.bytes.release_checked()
    }
}
