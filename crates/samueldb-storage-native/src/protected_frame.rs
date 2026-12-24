//! P1R1-FRAME0 public synthetic metadata only. No payload handoff or operational capability.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, Dimension, Quantities, RequestGrant};
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Clone, Copy)]
struct Expected {
    store: [u8; 16],
    object: u64,
    scope: [u8; 16],
    slot: [u8; 16],
    ordinal: u64,
    complete: bool,
}
#[derive(Debug, Eq, PartialEq)]
struct StructuralFrameMetadata {
    ordinal: u64,
    stored: u32,
    ciphertext: u32,
    header_crc: u32,
    frame_crc: u32,
    header_hash: [u8; 32],
    aad: [u8; 76],
    nonce: [u8; 12],
}
fn err(code: ErrorCode) -> G1vError {
    G1vError::refusal(code, OperationPhase::Validation)
}
fn invalid() -> G1vError {
    err(ErrorCode::InvalidValue)
}
fn paid(g: &mut RequestGrant<'_>, c: &AtomicBool, n: u64) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(err(ErrorCode::Cancelled));
    }
    g.consume_work(n)
}
fn le16(bytes: &[u8]) -> Result<u16> {
    Ok(u16::from_le_bytes(bytes.try_into().map_err(|_| invalid())?))
}
fn le32(bytes: &[u8]) -> Result<u32> {
    Ok(u32::from_le_bytes(bytes.try_into().map_err(|_| invalid())?))
}
fn le64(bytes: &[u8]) -> Result<u64> {
    Ok(u64::from_le_bytes(bytes.try_into().map_err(|_| invalid())?))
}
fn inspect(
    h: &[u8],
    f: &[u8],
    e: Expected,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<StructuralFrameMetadata> {
    paid(g, c, 1)?;
    if !e.complete {
        return Err(err(ErrorCode::Unavailable));
    }
    if e.store == [0; 16] || e.scope == [0; 16] || e.slot == [0; 16] || e.object == 0 {
        return Err(err(ErrorCode::Denied));
    }
    let total = h
        .len()
        .checked_add(f.len())
        .and_then(|x| u64::try_from(x).ok())
        .ok_or_else(|| err(ErrorCode::ResourceExhausted))?;
    g.check_input_bytes(total)?;
    let h: &[u8; 100] = h.try_into().map_err(|_| invalid())?;
    if f.len() < 20 {
        return Err(invalid());
    }
    paid(g, c, 32)?;
    if &h[..8] != b"SDBSEG01"
        || le16(&h[8..10])? != 1
        || le16(&h[10..12])? != 0
        || le64(&h[16..24])? != 0x101
        || le64(&h[24..32])? != 0
    {
        return Err(err(ErrorCode::Unsupported));
    }
    if le32(&h[12..16])? != 100 {
        return Err(invalid());
    }
    paid(g, c, 68)?;
    if le32(&h[60..64])? != 0
        || le16(&h[66..68])? != 36
        || h[68..84] == [0; 16]
        || h[84..100] == [0; 16]
    {
        return Err(invalid());
    }
    if le16(&h[64..66])? != 1 {
        return Err(err(ErrorCode::Unsupported));
    }
    if h[32..48] != e.store
        || le64(&h[48..56])? != e.object
        || h[68..84] != e.scope
        || h[84..100] != e.slot
    {
        return Err(err(ErrorCode::Denied));
    }
    paid(g, c, 20)?;
    if le16(&f[..2])? != 2 || le16(&f[2..4])? != 0 {
        return Err(err(ErrorCode::Unsupported));
    }
    let stored = le32(&f[4..8])?;
    if stored <= 16
        || u64::from(stored).checked_add(20) != Some(u64::try_from(f.len()).map_err(|_| invalid())?)
    {
        return Err(invalid());
    }
    let ordinal = le64(&f[8..16])?;
    if ordinal != e.ordinal {
        return Err(err(ErrorCode::Denied));
    }
    let (header_crc, frame_crc) = crate::checksum::p1r1_checksums(h, f, g, c)?;
    if header_crc != le32(&h[56..60])? || frame_crc != le32(&f[f.len() - 4..])? {
        return Err(err(ErrorCode::Corrupt));
    }
    let header_hash = crate::checksum::p1r1_sha(h, g, c)?;
    paid(g, c, 88)?;
    let mut aad = [0; 76];
    aad[..12].copy_from_slice(b"SDB-F1-P1R1\0");
    aad[12..44].copy_from_slice(&header_hash);
    aad[44..60].copy_from_slice(&h[68..84]);
    aad[60..].copy_from_slice(&f[..16]);
    let mut nonce = [0; 12];
    nonce[4..].copy_from_slice(&ordinal.to_be_bytes());
    Ok(StructuralFrameMetadata {
        ordinal,
        stored,
        ciphertext: stored - 16,
        header_crc,
        frame_crc,
        header_hash,
        aad,
        nonce,
    })
}
fn verify<'a>(
    header: ChargedBuffer<'a, Vec<u8>>,
    frame: ChargedBuffer<'a, Vec<u8>>,
    expected: Expected,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<StructuralFrameMetadata> {
    let fixed = |sz: usize| {
        let n = u64::try_from(sz).expect("fixed record");
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
    };
    let r = match g.split(fixed(core::mem::size_of::<StructuralFrameMetadata>())) {
        Ok(x) => x,
        Err(e) => {
            let a = header.release_checked();
            let b = frame.release_checked();
            a.and(b)?;
            return Err(e);
        }
    };
    let s = match g.split(fixed(
        core::mem::size_of::<Expected>()
            + core::mem::size_of::<[u64; 16]>()
            + 2 * core::mem::size_of::<ChargedBuffer<'_, Vec<u8>>>(),
    )) {
        Ok(x) => x,
        Err(e) => {
            let a = header.release_checked();
            let b = frame.release_checked();
            let d = r.release_checked();
            a.and(b).and(d)?;
            return Err(e);
        }
    };
    let result = if header.same_ledger(g) && frame.same_ledger(g) {
        inspect(header.as_slice(), frame.as_slice(), expected, g, c)
    } else {
        Err(err(ErrorCode::Denied))
    };
    let a = header.release_checked();
    let b = frame.release_checked();
    let d = s.release_checked();
    let settled = a.and(b).and(d);
    let final_check = paid(g, c, 1);
    r.release_checked()?;
    settled?;
    final_check?;
    result
}
#[cfg(test)]
#[path = "../../../tests/fault/protected_storage.rs"]
mod protected_storage;
