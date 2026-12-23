//! Exact original member name and stored bytes sequence digest, no typed interpretation.
use super::{
    manifest::{Cursor, Member},
    pay, width, AtomicBool, Audit, RequestGrant, Status,
};
pub(super) fn name_match(
    name: &[u8],
    m: Member,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Audit<bool> {
    pay(g, c, width(name.len())?)?;
    let Some(hex) = name.strip_prefix(b"objects/") else {
        return Ok(false);
    };
    if hex.len() != 64 {
        return Ok(false);
    }
    let digits = b"0123456789abcdef";
    for (i, b) in m.digest.iter().enumerate() {
        pay(g, c, 2)?;
        if hex[2 * i] != digits[(b >> 4) as usize] || hex[2 * i + 1] != digits[(b & 15) as usize] {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(super) fn verify(
    bytes: &[u8],
    m: Member,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Audit<()> {
    if width(bytes.len())? != m.length || bytes.is_empty() {
        return Err(Status::Invalid);
    }
    let mut cursor = Cursor::new(bytes);
    while !cursor.done() {
        let f = cursor.next(g, c)?;
        if f.tag != 7 {
            return Err(Status::Invalid);
        }
        pay(g, c, width(f.bytes.len())?)?;
    }
    let mut hash = samueldb_encoding::StoredByteDigest::new(bytes, m.length, g, c)
        .map_err(|_| Status::Indeterminate)?;
    for byte in bytes.chunks(1) {
        hash.update(byte, c).map_err(|_| Status::Indeterminate)?;
    }
    let actual = hash.finish(true, c).map_err(|_| Status::Indeterminate)?;
    pay(g, c, 32)?;
    if actual != m.digest {
        return Err(Status::Invalid);
    }
    Ok(())
}
