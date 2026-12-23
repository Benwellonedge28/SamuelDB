use crate::{denied, step, BoundDescriptor, Descriptor};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub type RowId = [u8; 16];
pub struct FixtureRow<T> {
    pub id: RowId,
    pub value: T,
}
/// Proven original fixture inventory; no active index or public row result.
pub struct BoundFixture<'b, 'a, T> {
    pub(crate) bound: BoundDescriptor,
    pub(crate) rows: &'b [FixtureRow<T>],
    pub(crate) ordered: ChargedBuffer<'a, Vec<usize>>,
}
impl<'b, 'a, T> BoundFixture<'b, 'a, T> {
    pub fn descriptor(&self) -> Descriptor {
        self.bound.descriptor()
    }
    pub fn rows(&self) -> &'b [FixtureRow<T>] {
        self.rows
    }
    pub fn ordered_indices(&self) -> &[usize] {
        self.ordered.as_slice()
    }
    pub fn current(
        &self,
        current: Descriptor,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<()> {
        if !self.ordered.same_ledger(g) {
            return Err(denied());
        }
        self.bound.current(current, g, stop)
    }
    pub fn verify_id(&self, id: RowId, g: &mut RequestGrant<'a>, stop: &AtomicBool) -> Result<()> {
        if !self.ordered.same_ledger(g) {
            return Err(denied());
        }
        for &i in self.ordered.as_slice() {
            step(g, stop, 1)?;
            if self.rows[i].id == id {
                return Ok(());
            }
        }
        Err(denied())
    }
    pub fn release_checked(self) -> Result<()> {
        self.ordered.release_checked()
    }
}
