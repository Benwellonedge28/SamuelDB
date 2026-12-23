use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{DocDescriptor, DocValue};
pub type Id = [u8; 16];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DocumentBasis {
    pub scope: Id,
    pub identity: Id,
    pub revision: u64,
    pub descriptor: Id,
    pub descriptor_version: u64,
}
pub struct Document<'v, 'a> {
    basis: DocumentBasis,
    descriptor: &'v DocDescriptor<'a>,
    value: &'v DocValue<'v, 'a>,
}
impl<'v, 'a> Document<'v, 'a> {
    pub fn bind(
        expected: DocumentBasis,
        basis: DocumentBasis,
        descriptor: &'v DocDescriptor<'a>,
        value: &'v DocValue<'v, 'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Self> {
        check(g, c)?;
        if expected != basis
            || [basis.scope, basis.identity, basis.descriptor].contains(&[0; 16])
            || !value.matches_descriptor(descriptor)
            || !value.same_ledger(g)
        {
            return Err(crate::invalid());
        }
        Ok(Self {
            basis,
            descriptor,
            value,
        })
    }
    pub fn basis(&self) -> DocumentBasis {
        self.basis
    }
    pub fn descriptor(&self) -> &'v DocDescriptor<'a> {
        self.descriptor
    }
    pub fn value(&self) -> &'v DocValue<'v, 'a> {
        self.value
    }
}
pub(super) fn check(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
