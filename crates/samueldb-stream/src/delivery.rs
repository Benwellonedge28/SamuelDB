//! Exact original scalar delivery descriptor and receipt.
use crate::Binding;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub binding: Binding,
    pub id: [u8; 32],
    pub predecessor: u64,
    pub next: u64,
    pub bytes: u64,
    pub authorized: bool,
    pub coverage: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub binding: Binding,
    pub id: [u8; 32],
    pub predecessor: u64,
    pub next: u64,
    pub bytes: u64,
    pub serial: u64,
}
pub(crate) fn receipt(b: Batch, serial: u64) -> Receipt {
    Receipt {
        binding: b.binding,
        id: b.id,
        predecessor: b.predecessor,
        next: b.next,
        bytes: b.bytes,
        serial,
    }
}
