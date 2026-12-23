use samueldb_error::Result;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Medium {
    pub identity: [u8; 16],
    pub generation: u64,
    pub size: u64,
}
impl Medium {
    pub(crate) fn check(self) -> Result<()> {
        if self.identity == [0; 16] || self.generation == 0 || self.size == 0 {
            return Err(crate::invalid());
        }
        Ok(())
    }
}
/// Inert page-fixture selector; not a host handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locator {
    pub medium: Medium,
    pub occupant: [u8; 16],
    pub start: u64,
    pub length: u64,
}
impl Locator {
    pub(crate) fn check(self) -> Result<()> {
        self.medium.check()?;
        if self.occupant == [0; 16]
            || self.length == 0
            || self.start > self.medium.size
            || self.length > self.medium.size - self.start
        {
            return Err(crate::invalid());
        }
        Ok(())
    }
}
/// Only the original admitted ledger can produce this borrow.
pub struct ExactLocator<'s> {
    locator: &'s Locator,
}
impl<'s> ExactLocator<'s> {
    pub(crate) fn new(locator: &'s Locator) -> Self {
        Self { locator }
    }
    pub fn fixture(&self) -> Locator {
        *self.locator
    }
}
