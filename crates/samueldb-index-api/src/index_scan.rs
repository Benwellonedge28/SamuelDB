//! Full candidate buffer transfer after exact current descriptor and origin ID checks.
//! The family independently proves complete predicate enumeration.
use crate::{invalid, step, BoundFixture, Descriptor, RowId};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Occurrence {
    pub row: RowId,
    pub ordinal: Option<u64>,
}
pub struct Candidate<'s, 'a, T> {
    origin: &'s Descriptor,
    entries: ChargedBuffer<'a, Vec<T>>,
}
impl<'s, 'a, T> Candidate<'s, 'a, T> {
    pub fn entries(&self) -> &[T] {
        self.entries.as_slice()
    }
    pub fn descriptor(&self) -> Descriptor {
        *self.origin
    }
    pub fn release_checked(self) -> Result<()> {
        self.entries.release_checked()
    }
}
impl<'b, 'a, R> BoundFixture<'b, 'a, R> {
    /// Family submits only after its own entire predicate traversal. Structural
    /// identity check does not claim logical completeness independent of family.
    pub fn finish_copy<'s, T: Copy + Into<Occurrence>>(
        &'s self,
        current: Descriptor,
        entries: ChargedBuffer<'a, Vec<T>>,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Candidate<'s, 'a, T>> {
        let checked = (|| {
            self.current(current, g, stop)?;
            if !entries.same_ledger(g) {
                return Err(crate::denied());
            }
            for (i, v) in entries.as_slice().iter().enumerate() {
                step(g, stop, 1)?;
                let occurrence: Occurrence = (*v).into();
                self.verify_id(occurrence.row, g, stop)?;
                for old in &entries.as_slice()[..i] {
                    step(g, stop, 1)?;
                    if Into::<Occurrence>::into(*old) == occurrence {
                        return Err(invalid());
                    }
                }
            }
            self.current(current, g, stop)
        })();
        if let Err(e) = checked {
            entries.release_checked()?;
            return Err(e);
        }
        Ok(Candidate {
            origin: &self.bound.0,
            entries,
        })
    }
}
impl From<RowId> for Occurrence {
    fn from(row: RowId) -> Self {
        Self { row, ordinal: None }
    }
}
impl From<(RowId, u64)> for Occurrence {
    fn from(v: (RowId, u64)) -> Self {
        Self {
            row: v.0,
            ordinal: Some(v.1),
        }
    }
}
