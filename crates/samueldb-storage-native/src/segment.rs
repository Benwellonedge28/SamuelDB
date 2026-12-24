//! Verify the exact original sealed physical member referenced by a manifest.
//! Semantic row, outcome ledger and WAL-chain truth remain their owners.
use crate::{ObjectDescriptor, PhysicalScan};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use std::sync::atomic::AtomicBool;
pub fn verify_immutable(
    descriptor: ObjectDescriptor,
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
) -> Result<PhysicalScan> {
    if u64::try_from(bytes.len()).map_err(|_| crate::overflow())? != descriptor.length() {
        return Err(crate::refused());
    }
    let (kind, purpose) = descriptor.format();
    let h = samueldb_encoding::verify_f1_header(
        kind,
        bytes.get(..64).ok_or_else(crate::invalid)?,
        g,
        &AtomicBool::new(false),
    )?;
    if h.writer != descriptor.pair().writer
        || h.object != descriptor.pair().object
        || crate::checksum::digest(purpose, bytes, g)? != descriptor.digest()
    {
        return Err(crate::refused());
    }
    let scan = crate::scan_physical(kind, bytes, g)?;
    if !matches!(scan, PhysicalScan::Complete { .. }) {
        return Err(crate::indeterminate());
    }
    Ok(scan)
}
