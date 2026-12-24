//! Verified exact complete fixture inventory; no persistent manifest.
use crate::{denied, invalid, live, n, Run};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub generation: u64,
    pub floor: u64,
    pub complete: bool,
    pub retention_known: bool,
}
pub struct Manifest<'r, 'a> {
    pub(crate) scope: Scope,
    pub(crate) runs: &'r [Run<'a>],
    identity: ChargedBuffer<'a, Vec<u8>>,
}
impl<'r, 'a> Manifest<'r, 'a> {
    pub fn verify(
        scope: Scope,
        runs: &'r [Run<'a>],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        if scope.generation == 0 || !scope.complete || !scope.retention_known {
            return Err(denied());
        }
        for (i, r) in runs.iter().enumerate() {
            live(stop)?;
            g.consume_work(1)?;
            r.check(g)?;
            if r.generation() != scope.generation
                || r.ordinal() != n(i)?
                || scope.floor < r.minimum_floor
            {
                return Err(invalid());
            }
        }
        let m = Self {
            scope,
            runs,
            identity: g.try_retained_vector(0)?,
        };
        crate::compaction::merge(&m, g, stop, |_, _| Ok(()))?;
        live(stop)?;
        Ok(m)
    }
    pub const fn scope(&self) -> Scope {
        self.scope
    }
    pub fn release_checked(self) -> Result<()> {
        self.identity.release_checked()
    }
    pub(crate) fn check(&self, g: &RequestGrant<'a>) -> Result<()> {
        if !self.identity.same_ledger(g) {
            return Err(denied());
        }
        for r in self.runs {
            r.check(g)?;
        }
        Ok(())
    }
}
