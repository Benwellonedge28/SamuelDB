//! Native wrapper for approved Encoding-owned structural checks, never authentication.
use samueldb_error::Result;
#[cfg(feature = "d1c-id1")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase};
use samueldb_resource::RequestGrant;
use std::sync::atomic::AtomicBool;
#[cfg(feature = "d1c-id1")]
pub(crate) fn verify_crc(bytes: &[u8], covered: usize, g: &mut RequestGrant<'_>) -> Result<()> {
    let data = bytes.get(..covered).ok_or_else(crate::invalid)?;
    let tail = bytes.get(covered..).ok_or_else(crate::invalid)?;
    if tail.len() != 4 {
        return Err(crate::invalid());
    }
    let crc = samueldb_encoding::crc32c(data, g, &AtomicBool::new(false))?;
    if tail != crc.to_le_bytes() {
        return Err(G1vError::refusal(
            ErrorCode::Corrupt,
            OperationPhase::Validation,
        ));
    }
    Ok(())
}
#[cfg(feature = "d1c-id1")]
pub(crate) fn digest(
    purpose: samueldb_encoding::DigestPurpose,
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
) -> Result<[u8; 32]> {
    samueldb_encoding::structural_digest(
        purpose,
        u64::try_from(bytes.len()).map_err(|_| crate::overflow())?,
        &[bytes],
        g,
        &AtomicBool::new(false),
    )
}

#[cfg(feature = "p1r1-frame0")]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn p1r1_checksums(
    header: &[u8; 100],
    frame: &[u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<(u32, u32)> {
    Ok((
        samueldb_encoding::p1r1_header_crc(header, g, c)?,
        samueldb_encoding::p1r1_frame_crc(frame, g, c)?,
    ))
}
#[cfg(feature = "p1r1-frame0")]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn p1r1_sha(
    header: &[u8; 100],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<[u8; 32]> {
    samueldb_encoding::p1r1_header_sha(header, g, c)
}
