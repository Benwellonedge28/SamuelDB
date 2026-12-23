//! Fixed charged input and independently sorted canonical freeze.
use crate::{denied, invalid, live, n, Run};
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Put(u64),
    Delete,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub key: u64,
    pub version: u64,
    pub effect: Effect,
}
impl Record {
    pub(crate) fn cmp(self, other: Self) -> Ordering {
        self.key
            .cmp(&other.key)
            .then_with(|| other.version.cmp(&self.version))
    }
}
pub struct Memtable<'a> {
    generation: u64,
    rows: ChargedBuffer<'a, Vec<Record>>,
}
impl<'a> Memtable<'a> {
    pub fn new(generation: u64, capacity: u64, g: &mut RequestGrant<'a>) -> Result<Self> {
        if generation == 0 {
            return Err(invalid());
        }
        Ok(Self {
            generation,
            rows: g.try_retained_vector(capacity)?,
        })
    }
    pub fn push(&mut self, row: Record, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.rows.same_ledger(g) {
            return Err(denied());
        }
        if row.version == 0 {
            return Err(invalid());
        }
        g.consume_work(1)?;
        self.rows.try_push(row)
    }
    pub fn freeze(
        &self,
        ordinal: u64,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Run<'a>> {
        if !self.rows.same_ledger(g) {
            return Err(denied());
        }
        live(stop)?;
        let mut sorted = g.try_retained_vector(n(self.rows.as_slice().len())?)?;
        for &r in self.rows.as_slice() {
            live(stop)?;
            g.consume_work(1)?;
            sorted.try_push(r)?;
        }
        let rows = sorted.as_mut_slice();
        for i in 1..rows.len() {
            let mut j = i;
            while j > 0 {
                live(stop)?;
                g.consume_work(1)?;
                if rows[j - 1].cmp(rows[j]) != Ordering::Greater {
                    break;
                }
                rows.swap(j - 1, j);
                j -= 1;
            }
        }
        let mut count = 0;
        for i in 0..rows.len() {
            g.consume_work(1)?;
            live(stop)?;
            let r = rows[i];
            if count > 0 && rows[count - 1].cmp(r) == Ordering::Equal {
                if rows[count - 1] != r {
                    return Err(invalid());
                }
            } else {
                rows[count] = r;
                count += 1;
            }
        }
        sorted.truncate(count);
        let run = Run::encode(self.generation, ordinal, sorted.as_slice(), g, stop)?;
        sorted.release_checked()?;
        live(stop)?;
        Ok(run)
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows.release_checked()
    }
}
