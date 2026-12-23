//! R160/R161 ID1 unkeyed structural hash and exact F1 envelopes only.
//! CRC/SHA and syntax verification are not authentication, semantic payload
//! verification, provider qualification, durable publication or receipt proof.
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
use compute_sha256::Sha256;
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "d1c-id1")]
use samueldb_resource::ChargedBuffer;
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
use samueldb_resource::{Dimension, RequestGrant};
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(feature = "d1c-id1")]
const MAX_HASH_BYTES: u64 = u64::MAX / 8;
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
fn err(code: ErrorCode) -> G1vError {
    G1vError::refusal(
        code,
        match code {
            ErrorCode::Cancelled | ErrorCode::ResourceExhausted => OperationPhase::Admission,
            _ => OperationPhase::Validation,
        },
    )
}
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
fn len(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| err(ErrorCode::ResourceExhausted))
}
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
fn checked_cancel(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        Err(err(ErrorCode::Cancelled))
    } else {
        Ok(())
    }
}
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
fn admit_input(n: u64, g: &mut RequestGrant<'_>, cancel: &AtomicBool) -> Result<()> {
    checked_cancel(cancel)?;
    g.check_input_bytes(n)?;
    g.consume_work(n)
}
#[cfg(feature = "d1c-id1")]
fn admit_output(n: u64, g: &RequestGrant<'_>) -> Result<()> {
    if g.held().get(Dimension::OutputBytes) < n {
        return Err(err(ErrorCode::ResourceExhausted));
    }
    Ok(())
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "d1c-id1")]
pub enum DigestPurpose {
    Raw,
    Request,
    WalBatch,
    WalPrefix,
    WalObject,
    Manifest,
    Segment,
    Chunk,
    OutcomeObject,
    ChunkLogical,
    #[cfg(feature = "archive-id1")]
    B1Member,
    #[cfg(feature = "archive-id1")]
    B1Bundle,
    #[cfg(feature = "archive-id1")]
    B1Catalog,
    #[cfg(feature = "archive-id1")]
    B1Rows,
    #[cfg(feature = "archive-id1")]
    B1Outcomes,
    #[cfg(feature = "archive-id1")]
    B1Id1Allocation,
    #[cfg(feature = "archive-id1")]
    B1Id1State,
    #[cfg(feature = "archive-id1")]
    H1BaseActive,
    #[cfg(feature = "archive-id1")]
    H1Extent,
}
#[cfg(feature = "d1c-id1")]
impl DigestPurpose {
    const fn domain(self) -> &'static [u8] {
        match self {
            Self::Raw => b"",
            Self::Request => b"SDB1/request\0",
            Self::WalBatch => b"SDB1/wal-batch\0",
            Self::WalPrefix => b"SDB1/wal-prefix\0",
            Self::WalObject => b"SDB1/wal-object\0",
            Self::Manifest => b"SDB1/manifest\0",
            Self::Segment => b"SDB1/segment\0",
            Self::Chunk => b"SDB1/chunk\0",
            Self::OutcomeObject => b"SDB1/outcome-object\0",
            Self::ChunkLogical => b"SDB1/chunk-logical\0",
            #[cfg(feature = "archive-id1")]
            Self::B1Member => b"SDB1/b1-member\0",
            #[cfg(feature = "archive-id1")]
            Self::B1Bundle => b"SDB1/b1-bundle\0",
            #[cfg(feature = "archive-id1")]
            Self::B1Catalog => b"SDB1/b1-catalog\0",
            #[cfg(feature = "archive-id1")]
            Self::B1Rows => b"SDB1/b1-rows\0",
            #[cfg(feature = "archive-id1")]
            Self::B1Outcomes => b"SDB1/b1-outcomes\0",
            #[cfg(feature = "archive-id1")]
            Self::B1Id1Allocation => b"SDB1/b1-id1-allocation\0",
            #[cfg(feature = "archive-id1")]
            Self::B1Id1State => b"SDB1/b1-id1-state\0",
            #[cfg(feature = "archive-id1")]
            Self::H1BaseActive => b"SDB1/h1-base-active\0",
            #[cfg(feature = "archive-id1")]
            Self::H1Extent => b"SDB1/h1-extent\0",
        }
    }
}
#[cfg(feature = "d1c-id1")]
fn add_hash_len(previous: u64, add: u64) -> Result<u64> {
    let n = previous
        .checked_add(add)
        .ok_or_else(|| err(ErrorCode::ResourceExhausted))?;
    if n > MAX_HASH_BYTES {
        return Err(err(ErrorCode::ResourceExhausted));
    }
    Ok(n)
}
/// Validate full declared extent from borrowed chunk lengths before hashing.
/// Domain bytes count against exact FIPS input extent. State is local and
/// inaccessible on every refusal; no partial digest or reusable continuation.
#[cfg(feature = "d1c-id1")]
pub fn structural_digest(
    purpose: DigestPurpose,
    declared_extent: u64,
    chunks: &[&[u8]],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<[u8; 32]> {
    checked_cancel(cancel)?;
    let prefix = purpose.domain();
    let full = add_hash_len(len(prefix.len())?, declared_extent)?;
    g.check_input_bytes(full)?;
    let mut observed = 0_u64;
    for chunk in chunks {
        checked_cancel(cancel)?;
        g.consume_work(1)?;
        observed = add_hash_len(observed, len(chunk.len())?)?;
    }
    if observed != declared_extent {
        return Err(err(ErrorCode::InvalidValue));
    }
    let mut state = Sha256::new();
    let mut hashed = 0;
    // Check and charge each actual update before reading its bytes.
    for chunk in core::iter::once(prefix).chain(chunks.iter().copied()) {
        let n = len(chunk.len())?;
        hashed = add_hash_len(hashed, n)?;
        checked_cancel(cancel)?;
        g.check_input_bytes(hashed)?;
        g.consume_work(n)?;
        // Bound polling latency without an invented semantic size limit.
        for piece in chunk.chunks(64) {
            checked_cancel(cancel)?;
            state.update(piece);
        }
    }
    checked_cancel(cancel)?;
    let result = state.finish();
    checked_cancel(cancel)?;
    Ok(result)
}

/// CRC32C reflected polynomial from the F1 format, not a cryptographic proof.
#[cfg(any(feature = "d1c-id1", feature = "p1r1-frame-digest0"))]
fn crc_update(mut crc: u32, bytes: &[u8], cancel: &AtomicBool) -> Result<u32> {
    for chunk in bytes.chunks(64) {
        checked_cancel(cancel)?;
        for b in chunk {
            crc ^= u32::from(*b);
            for _ in 0..8 {
                crc = (crc >> 1) ^ if crc & 1 != 0 { 0x82f6_3b78 } else { 0 };
            }
        }
    }
    Ok(crc)
}
#[cfg(feature = "d1c-id1")]
pub fn crc32c(bytes: &[u8], g: &mut RequestGrant<'_>, cancel: &AtomicBool) -> Result<u32> {
    admit_input(len(bytes.len())?, g, cancel)?;
    let result = !crc_update(u32::MAX, bytes, cancel)?;
    checked_cancel(cancel)?;
    Ok(result)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "d1c-id1")]
pub enum FileKind {
    Wal,
    Manifest,
    Outcome,
    Segment,
    Chunk,
}
#[cfg(feature = "d1c-id1")]
impl FileKind {
    const fn magic(self) -> [u8; 8] {
        match self {
            Self::Wal => *b"SDBWAL01",
            Self::Manifest => *b"SDBMAN01",
            Self::Outcome => *b"SDBOUT01",
            Self::Segment => *b"SDBSEG01",
            Self::Chunk => *b"SDBCHK01",
        }
    }
    const fn required(self) -> u64 {
        match self {
            Self::Wal => 10,
            Self::Manifest | Self::Outcome => 12,
            Self::Segment | Self::Chunk => 0,
        }
    }
    const fn permits(self, kind: u16, ordinal: u64) -> bool {
        match self {
            Self::Wal => matches!(kind, 0x0010..=0x0016),
            Self::Manifest => kind == 1 && ordinal == 0,
            Self::Outcome => {
                if ordinal == 0 {
                    kind == 6
                } else {
                    matches!(kind, 4 | 7)
                }
            }
            Self::Segment => kind == 2,
            Self::Chunk => kind == 3 && ordinal == 0,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "d1c-id1")]
pub struct F1Header {
    pub kind: FileKind,
    pub writer: [u8; 16],
    pub object: u64,
}
#[cfg(feature = "d1c-id1")]
fn validate_header(h: F1Header) -> Result<()> {
    if h.writer == [0; 16] || h.object == 0 {
        return Err(err(ErrorCode::InvalidValue));
    }
    Ok(())
}
/// Make the canonical fixed ID1 header. No caller-controlled flags or modes.
#[cfg(feature = "d1c-id1")]
pub fn encode_f1_header(
    h: F1Header,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<[u8; 64]> {
    validate_header(h)?;
    checked_cancel(cancel)?;
    admit_output(64, g)?;
    g.consume_work(64)?;
    let mut out = [0; 64];
    out[0..8].copy_from_slice(&h.kind.magic());
    out[8..10].copy_from_slice(&1_u16.to_le_bytes());
    out[12..16].copy_from_slice(&64_u32.to_le_bytes());
    out[16..24].copy_from_slice(&h.kind.required().to_le_bytes());
    out[32..48].copy_from_slice(&h.writer);
    out[48..56].copy_from_slice(&h.object.to_le_bytes());
    let crc = !crc_update(u32::MAX, &out, cancel)?;
    out[56..60].copy_from_slice(&crc.to_le_bytes());
    checked_cancel(cancel)?;
    Ok(out)
}
/// Only verifies one exact F1 header of separately selected kind; never
/// auto-detect old or protected modes or imply store/bootstrap/writer authority.
#[cfg(feature = "d1c-id1")]
pub fn verify_f1_header(
    expected: FileKind,
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<F1Header> {
    if bytes.len() != 64 {
        return Err(err(ErrorCode::InvalidValue));
    }
    admit_input(64, g, cancel)?;
    if bytes[..8] != expected.magic()
        || bytes[8..10] != 1_u16.to_le_bytes()
        || bytes[10..12] != [0; 2]
        || bytes[12..16] != 64_u32.to_le_bytes()
        || bytes[16..24] != expected.required().to_le_bytes()
        || bytes[24..32] != [0; 8]
        || bytes[60..64] != [0; 4]
    {
        return Err(err(ErrorCode::Unsupported));
    }
    let mut raw = [0_u8; 64];
    raw.copy_from_slice(bytes);
    raw[56..60].fill(0);
    if bytes[56..60] != (!crc_update(u32::MAX, &raw, cancel)?).to_le_bytes() {
        return Err(err(ErrorCode::Corrupt));
    }
    let h = F1Header {
        kind: expected,
        writer: bytes[32..48]
            .try_into()
            .map_err(|_| err(ErrorCode::InvalidValue))?,
        object: u64::from_le_bytes(
            bytes[48..56]
                .try_into()
                .map_err(|_| err(ErrorCode::InvalidValue))?,
        ),
    };
    validate_header(h)?;
    checked_cancel(cancel)?;
    Ok(h)
}
/// Checked structural exact frame; borrowed payload only. Actual sequence,
/// complete file coverage and typed payloads remain the respective owners.
#[cfg(feature = "d1c-id1")]
pub struct F1Frame<'a> {
    kind: u16,
    ordinal: u64,
    payload: &'a [u8],
}
#[cfg(feature = "d1c-id1")]
impl<'a> F1Frame<'a> {
    pub fn kind(&self) -> u16 {
        self.kind
    }
    pub fn ordinal(&self) -> u64 {
        self.ordinal
    }
    pub fn payload(&self) -> &'a [u8] {
        self.payload
    }
}
#[cfg(feature = "d1c-id1")]
pub fn verify_f1_frame<'a>(
    file: FileKind,
    expected_ordinal: u64,
    bytes: &'a [u8],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<F1Frame<'a>> {
    if bytes.len() < 20 {
        return Err(err(ErrorCode::InvalidValue));
    }
    admit_input(len(bytes.len())?, g, cancel)?;
    let kind = u16::from_le_bytes([bytes[0], bytes[1]]);
    let payload = usize::try_from(u32::from_le_bytes(
        bytes[4..8]
            .try_into()
            .map_err(|_| err(ErrorCode::InvalidValue))?,
    ))
    .map_err(|_| err(ErrorCode::ResourceExhausted))?;
    let ordinal = u64::from_le_bytes(
        bytes[8..16]
            .try_into()
            .map_err(|_| err(ErrorCode::InvalidValue))?,
    );
    let body = 16_usize
        .checked_add(payload)
        .ok_or_else(|| err(ErrorCode::ResourceExhausted))?;
    if body.checked_add(4) != Some(bytes.len()) {
        return Err(err(ErrorCode::InvalidValue));
    }
    if bytes[2..4] != [0; 2] || !file.permits(kind, ordinal) {
        return Err(err(ErrorCode::Unsupported));
    }
    if ordinal != expected_ordinal {
        return Err(err(ErrorCode::InvalidValue));
    }
    if bytes[body..] != (!crc_update(u32::MAX, &bytes[..body], cancel)?).to_le_bytes() {
        return Err(err(ErrorCode::Corrupt));
    }
    checked_cancel(cancel)?;
    Ok(F1Frame {
        kind,
        ordinal,
        payload: &bytes[16..body],
    })
}
/// Complete exact canonical frame; failure releases candidate backing only.
#[cfg(feature = "d1c-id1")]
pub fn encode_f1_frame<'a>(
    file: FileKind,
    kind: u16,
    ordinal: u64,
    payload: &[u8],
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    if !file.permits(kind, ordinal) {
        return Err(err(ErrorCode::Unsupported));
    }
    let n = len(payload.len())?;
    let payload_len = u32::try_from(n).map_err(|_| err(ErrorCode::InvalidValue))?;
    let whole = n
        .checked_add(20)
        .ok_or_else(|| err(ErrorCode::ResourceExhausted))?;
    admit_output(whole, g)?;
    admit_input(n, g, cancel)?;
    g.consume_work(whole)?;
    let mut out = g.try_retained_vector(whole)?;
    let mut prefix = [0_u8; 16];
    prefix[0..2].copy_from_slice(&kind.to_le_bytes());
    prefix[4..8].copy_from_slice(&payload_len.to_le_bytes());
    prefix[8..16].copy_from_slice(&ordinal.to_le_bytes());
    let crc = (!crc_update(crc_update(u32::MAX, &prefix, cancel)?, payload, cancel)?).to_le_bytes();
    for chunk in [&prefix[..], payload, &crc[..]] {
        for piece in chunk.chunks(64) {
            checked_cancel(cancel)?;
            for b in piece {
                out.try_push_owned(*b)
                    .map_err(|_| err(ErrorCode::ResourceExhausted))?;
            }
        }
    }
    checked_cancel(cancel)?;
    Ok(out)
}

#[cfg(test)]
#[cfg(feature = "d1c-id1")]
mod tests {
    use super::*;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    fn budget(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::InputBytes, 1_000_000)
            .with(Dimension::OutputBytes, 1_000_000)
            .with(Dimension::WorkUnits, work)
    }
    fn unhex(text: &str) -> Vec<u8> {
        text.as_bytes()
            .chunks_exact(2)
            .map(|x| u8::from_str_radix(std::str::from_utf8(x).unwrap(), 16).unwrap())
            .collect()
    }
    // Exact bytes and independent expected SHA-256 values from Doc67 ID1-A…P,
    // captured from the preserved candidate register, not generated by runtime.
    const GOLD:[(&str,&str);16]=[
        ("5344424d4554413101000000000000000102030405060708090a0b0c0d0e0f1020202020202020202020202020202020070000000000000003000000000000008a2a862f","e4d8abceacf7ac1938051c811a921cba57384682c2330cd433a87eea8b76a063"), // ID1-A
        ("086803020101030201010302010106056974656d730853071000000000000000000000000000000001083f081c07100000000000000000000000000000000106026964030201010100081f07100000000000000000000000000000000206057072696365030201020200","cc3654f1fa02fda633fed99a74dc764cf9fba421d59f6515262fd30316affbfc"), // ID1-B
        ("08d20106054431432e3107100102030405060708090a0b0c0d0e0f1007100102030405060708090a0b0c0d0e0f1003010008a101089e010710000000000000000000000000000000010302010107120710000000000000000000000000000000020100000003020101076a086803020101030201010302010106056974656d730853071000000000000000000000000000000001083f081c07100000000000000000000000000000000106026964030201010100081f07100000000000000000000000000000000206057072696365030201020200","07c69b75d4d6745d9dfe9ac4d8fe7d5dd8a5e0db28f2c2869b1aa5400a62f02a"), // ID1-C
        ("d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5","99c85c8f3d4f7657e75d3e7246199859ef09ab5649e1f5c003282a88073b9a01"), // ID1-D
        ("53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000","7a96854ccbc1ba17a349eed254a08037a9a4a3e7761b9a71eadfe7564b3e143e"), // ID1-E
        ("160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c57b67b972","e5e5f91fd53c04f2e3b770b3650e57b9e803cadf0f8104eac13b9a98b2446c54"), // ID1-F
        ("14000000500000000100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e3164583c7a5fe78af3586da5e09ab352f7bf0f569ac8808418c369624ef89f6cacf28b1","655cbab08c8c8959a7d08aa23fb2691b85546d85ba31184dd8dc5fe32371444c"), // ID1-G
        ("53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c57b67b97214000000500000000100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e3164583c7a5fe78af3586da5e09ab352f7bf0f569ac8808418c369624ef89f6cacf28b1","f1b329ae881cab1b4e126eca36341c8d924d8342952a989b5e853106b0f62b9e"), // ID1-H
        ("53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f0800000000000000297595b200000000","d4c8edcc927d0cb8a81be282b3142aa9ca3c78bc204118898391a4d0d67031a5"), // ID1-I
        ("5344424d414e303101000000400000000c000000000000000000000000000000101112131415161718191a1b1c1d1e1f0100000000000000234cbf9200000000010000009900000000000000000000000102030405060708090a0b0c0d0e0f1000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000101112131415161718191a1b1c1d1e1f0700000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001cd3d2f2","215b024460d56eacce1cd490f169ddca0fe74ac4ec2204973be4a44f4d24c74e"), // ID1-J
        ("534442435552303101000000000000000102030405060708090a0b0c0d0e0f100000000000000000101112131415161718191a1b1c1d1e1f0100000000000000e682c36f86e7aa02e9cd4f58f9bbfae5269893eea395fad1e740f8ff4b8d68bb7de44bf1","b297e4bae50f803023ee8549ed291710def06567ac451f73fde328b80f67e836"), // ID1-K
        ("060000005800000000000000000000000102030405060708090a0b0c0d0e0f100000000000000000101112131415161718191a1b1c1d1e1f07000000000000000100000000000000000000000000000000000000000000000000000000000002010000000000000087404f5f","0890ff49e32244f6dda7bebc3b302c1b271e443f8ddf6d7d61f82d6d0418348f"), // ID1-L
        ("07000000af00000001000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5101112131415161718191a1b1c1d1e1f07000000000000000000000000000000e27b467b","360056ef18677ccf3951a2441db20642ca5dd388cf01a354fd677cb40d7c2eac"), // ID1-M
        ("5344424f5554303101000000400000000c000000000000000000000000000000101112131415161718191a1b1c1d1e1f0900000000000000fd23779b00000000060000005800000000000000000000000102030405060708090a0b0c0d0e0f100000000000000000101112131415161718191a1b1c1d1e1f07000000000000000100000000000000000000000000000000000000000000000000000000000002010000000000000087404f5f07000000af00000001000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5101112131415161718191a1b1c1d1e1f07000000000000000000000000000000e27b467b","32ca5e0c117498ea7ccf2c37d93216805f6f883527386494aee0cbae99957c76"), // ID1-N
        ("5344424d414e303101000000400000000c000000000000000000000000000000101112131415161718191a1b1c1d1e1f0200000000000000d02c47810000000001000000a701000000000000000000000102030405060708090a0b0c0d0e0f100100000000000000e682c36f86e7aa02e9cd4f58f9bbfae5269893eea395fad1e740f8ff4b8d68bb00000000000000000000000000000000000000000000000001101112131415161718191a1b1c1d1e1f090000000000000002000000101112131415161718191a1b1c1d1e1f090000000000000004006f010000000000002bc65eefff303f7add3d35b36aa78b50cbd9d9328fabb01cbb26dc73878b694a101112131415161718191a1b1c1d1e1f070000000000000005004701000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f01000000101112131415161718191a1b1c1d1e1f070000000000000005004701000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000101112131415161718191a1b1c1d1e1f08000000000000000000000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f16a9d3d6","076d637f34d46a47fcfbe028db9769b0ffc7cef7f858bcabc5c450174a301b3b"), // ID1-O
        ("534442435552303101000000010000000102030405060708090a0b0c0d0e0f100100000000000000101112131415161718191a1b1c1d1e1f020000000000000038c1c7494c2d4bdab8cef52f89d4d3045feccf7f43be99e73c8ae595072991fd4ab9398d","d059e8328e8edab9f417e9371d0f619cf7dcfb1dd5256c333bc05867c97a7fc8"), // ID1-P
    ];
    fn golden(i: usize) -> Vec<u8> {
        unhex(GOLD[i].0)
    }
    #[test]
    fn exact_sha_known_answers_and_doc67_vectors() {
        let b = budget(100_000);
        let l = ResourceLedger::new(b);
        let mut g = l.admit(Estimate::known(b)).unwrap();
        let c = AtomicBool::new(false);
        for (input, hash) in [
            (
                &b""[..],
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                &b"abc"[..],
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                &b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"[..],
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
        ] {
            assert_eq!(
                structural_digest(DigestPurpose::Raw, input.len() as u64, &[input], &mut g, &c)
                    .unwrap()
                    .as_slice(),
                unhex(hash)
            );
        }
        for (text, sha) in GOLD {
            let bytes = unhex(text);
            let chunks: Vec<_> = bytes.chunks(17).collect();
            assert_eq!(
                structural_digest(DigestPurpose::Raw, bytes.len() as u64, &chunks, &mut g, &c)
                    .unwrap()
                    .as_slice(),
                unhex(sha)
            );
        }
        let req = golden(2);
        assert_eq!(
            structural_digest(
                DigestPurpose::Request,
                req.len() as u64,
                &[&req],
                &mut g,
                &c
            )
            .unwrap()
            .as_slice(),
            golden(3)
        );
        assert_eq!(crc32c(b"123456789", &mut g, &c).unwrap(), 0xe3069283);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn f1_exact_header_frame_roundtrip() {
        let b = budget(100_000);
        let l = ResourceLedger::new(b);
        let mut g = l.admit(Estimate::known(b)).unwrap();
        let c = AtomicBool::new(false);
        for (kind, i, parts) in [
            (FileKind::Wal, 7, 2),
            (FileKind::Manifest, 9, 1),
            (FileKind::Outcome, 13, 2),
            (FileKind::Manifest, 14, 1),
        ] {
            let bytes = golden(i);
            let header = verify_f1_header(kind, &bytes[..64], &mut g, &c).unwrap();
            assert_eq!(
                encode_f1_header(header, &mut g, &c).unwrap().as_slice(),
                &bytes[..64]
            );
            let mut pos = 64;
            for ordinal in 0..parts {
                let n = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
                let end = pos + n + 20;
                let frame = verify_f1_frame(kind, ordinal, &bytes[pos..end], &mut g, &c).unwrap();
                let output = encode_f1_frame(
                    kind,
                    frame.kind(),
                    frame.ordinal(),
                    frame.payload(),
                    &mut g,
                    &c,
                )
                .unwrap();
                assert_eq!(output.as_slice(), &bytes[pos..end]);
                output.release_checked().unwrap();
                pos = end;
            }
            assert_eq!(pos, bytes.len());
        }
        let e = golden(4);
        let mut wrong = e.clone();
        wrong[16] = 2;
        assert!(verify_f1_header(FileKind::Wal, &wrong, &mut g, &c).is_err());
        let f = golden(5);
        let mut wrong_f = f.clone();
        wrong_f[25] ^= 1;
        assert_eq!(
            verify_f1_frame(FileKind::Wal, 0, &wrong_f, &mut g, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Corrupt
        );
        assert!(verify_f1_frame(FileKind::Wal, 1, &f, &mut g, &c).is_err());
        assert!(verify_f1_frame(FileKind::Wal, 0, &f[..f.len() - 1], &mut g, &c).is_err());
        assert!(verify_f1_frame(FileKind::Outcome, 0, &f, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn refused_digest_and_frame_expose_no_candidate() {
        let b = budget(128);
        let l = ResourceLedger::new(b);
        let mut g = l.admit(Estimate::known(b)).unwrap();
        let c = AtomicBool::new(false);
        assert!(structural_digest(DigestPurpose::Raw, 128, &[&[0_u8; 96]], &mut g, &c).is_err());
        assert_eq!(add_hash_len(MAX_HASH_BYTES, 0).unwrap(), MAX_HASH_BYTES);
        assert!(add_hash_len(MAX_HASH_BYTES, 1).is_err());
        assert!(
            structural_digest(DigestPurpose::Request, MAX_HASH_BYTES, &[], &mut g, &c).is_err()
        );
        assert!(structural_digest(
            DigestPurpose::Raw,
            128,
            &[&[0_u8; 64], &[0_u8; 64]],
            &mut g,
            &c
        )
        .is_err());
        c.store(true, Ordering::Release);
        assert_eq!(
            structural_digest(DigestPurpose::Raw, 0, &[], &mut g, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Cancelled
        );
        assert_eq!(
            encode_f1_frame(FileKind::Wal, 0x16, 0, &[], &mut g, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Cancelled
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(feature = "ap1-s1-stored-digest")]
mod stored {
    use compute_sha256::Sha256;
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_resource::{Dimension, Quantities, RequestGrant};
    fn failure(code: ErrorCode) -> G1vError {
        G1vError::refusal(code, OperationPhase::Admission)
    }
    fn check(c: &AtomicBool) -> Result<()> {
        if c.load(Ordering::Acquire) {
            Err(failure(ErrorCode::Cancelled))
        } else {
            Ok(())
        }
    }
    /// Separate raw stored-byte digest state; retains original immutable bytes
    /// and original admitted grant. No hash snapshot or reset on refusal.
    pub struct StoredByteDigest<'s, 'g, 'a> {
        original: &'s [u8],
        consumed: usize,
        state: Sha256,
        grant: &'g mut RequestGrant<'a>,
        scratch: RequestGrant<'a>,
        poisoned: bool,
    }
    impl<'s, 'g, 'a> StoredByteDigest<'s, 'g, 'a> {
        pub fn new(
            original: &'s [u8],
            declared: u64,
            grant: &'g mut RequestGrant<'a>,
            c: &AtomicBool,
        ) -> Result<Self> {
            check(c)?;
            if declared > u64::MAX / 8
                || u64::try_from(original.len())
                    .map_err(|_| failure(ErrorCode::ResourceExhausted))?
                    != declared
            {
                return Err(failure(ErrorCode::InvalidValue));
            }
            grant.check_input_bytes(declared)?;
            grant.consume_work(1)?;
            let size = u64::try_from(core::mem::size_of::<Sha256>())
                .map_err(|_| failure(ErrorCode::ResourceExhausted))?;
            let scratch = grant.split(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, size)
                    .with(Dimension::RetainedBytes, size),
            )?;
            Ok(Self {
                original,
                consumed: 0,
                state: Sha256::new(),
                grant,
                scratch,
                poisoned: false,
            })
        }
        pub fn update(&mut self, piece: &[u8], c: &AtomicBool) -> Result<()> {
            let result = (|| {
                check(c)?;
                if self.poisoned || piece.is_empty() {
                    return Err(failure(ErrorCode::InvalidValue));
                }
                let end = self
                    .consumed
                    .checked_add(piece.len())
                    .ok_or_else(|| failure(ErrorCode::ResourceExhausted))?;
                if !core::ptr::eq(
                    self.original
                        .get(self.consumed..end)
                        .ok_or_else(|| failure(ErrorCode::InvalidValue))?,
                    piece,
                ) {
                    return Err(failure(ErrorCode::InvalidValue));
                }
                let n = u64::try_from(piece.len())
                    .map_err(|_| failure(ErrorCode::ResourceExhausted))?;
                self.grant.consume_work(
                    n.checked_add(1)
                        .ok_or_else(|| failure(ErrorCode::ResourceExhausted))?,
                )?;
                check(c)?;
                self.state.update(piece);
                self.consumed = end;
                Ok(())
            })();
            if result.is_err() {
                self.poisoned = true;
            }
            result
        }
        pub fn finish(self, exact_original_eof: bool, c: &AtomicBool) -> Result<[u8; 32]> {
            let result = (|| {
                check(c)?;
                if self.poisoned || !exact_original_eof || self.consumed != self.original.len() {
                    return Err(failure(ErrorCode::Unavailable));
                }
                self.grant.consume_work(1)?;
                let value = self.state.finish();
                check(c)?;
                Ok(value)
            })();
            self.scratch.release_checked()?;
            result
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use samueldb_resource::{Estimate, ResourceLedger};
        #[test]
        fn exact_original_extent_digest_and_refusal() {
            let q = Quantities::ZERO
                .with(Dimension::MemoryBytes, 10000)
                .with(Dimension::RetainedBytes, 10000)
                .with(Dimension::InputBytes, 1000)
                .with(Dimension::WorkUnits, 1000);
            let ledger = ResourceLedger::new(q);
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            let c = AtomicBool::new(false);
            let original = [7, 3, 97, 98, 99];
            let mut h = StoredByteDigest::new(&original, 5, &mut g, &c).unwrap();
            for byte in original.chunks(1) {
                h.update(byte, &c).unwrap();
            }
            let digest = h.finish(true, &c).unwrap();
            let expected = [
                0xb4, 0x5d, 0x50, 0x63, 0xc1, 0x1f, 0x1c, 0x7e, 0x73, 0xf4, 0x53, 0x09, 0xb1, 0xe7,
                0x5d, 0x31, 0x95, 0xee, 0xa5, 0xd0, 0x7e, 0xa2, 0xb4, 0x53, 0x6f, 0x01, 0x2a, 0x04,
                0x0e, 0xb7, 0x19, 0xf6,
            ];
            assert_eq!(digest, expected);
            let mut h = StoredByteDigest::new(&original, 5, &mut g, &c).unwrap();
            assert!(h.update(&[7], &c).is_err());
            assert!(h.finish(true, &c).is_err());
            let mut h = StoredByteDigest::new(&original, 5, &mut g, &c).unwrap();
            h.update(&original[..4], &c).unwrap();
            assert!(h.finish(true, &c).is_err());
            let mut h = StoredByteDigest::new(&original, 5, &mut g, &c).unwrap();
            h.update(&original, &c).unwrap();
            c.store(true, Ordering::Release);
            assert!(h.finish(true, &c).is_err());
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }
}
#[cfg(feature = "ap1-s1-stored-digest")]
pub use stored::StoredByteDigest;

/// Exact structural header checksum, four stored checksum octets zeroed.
#[cfg(feature = "p1r1-frame-digest0")]
pub fn p1r1_header_crc(
    header: &[u8; 100],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<u32> {
    admit_input(100, g, c)?;
    let mut crc = u32::MAX;
    for span in [&header[..56], &[0; 4], &header[60..]] {
        for byte in span {
            checked_cancel(c)?;
            g.consume_work(1)?;
            crc = crc_update(crc, std::slice::from_ref(byte), c)?;
        }
    }
    checked_cancel(c)?;
    Ok(!crc)
}
/// Original frame extent including trailer. CRC excludes only final four octets.
#[cfg(feature = "p1r1-frame-digest0")]
pub fn p1r1_frame_crc(frame: &[u8], g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<u32> {
    let n = frame
        .len()
        .checked_sub(4)
        .ok_or_else(|| err(ErrorCode::InvalidValue))?;
    if n < 16 {
        return Err(err(ErrorCode::InvalidValue));
    }
    admit_input(len(frame.len())?, g, c)?;
    let mut crc = u32::MAX;
    for byte in &frame[..n] {
        checked_cancel(c)?;
        g.consume_work(1)?;
        crc = crc_update(crc, std::slice::from_ref(byte), c)?;
    }
    checked_cancel(c)?;
    Ok(!crc)
}
/// Raw stored header including actual CRC. No nonce, key, tag or authentication.
#[cfg(feature = "p1r1-frame-digest0")]
pub fn p1r1_header_sha(
    header: &[u8; 100],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<[u8; 32]> {
    admit_input(100, g, c)?;
    let fixed = len(core::mem::size_of::<Sha256>() + 32)?;
    let hold = g.split(
        samueldb_resource::Quantities::ZERO
            .with(Dimension::MemoryBytes, fixed)
            .with(Dimension::RetainedBytes, fixed),
    )?;
    let out = (|| {
        let mut hash = Sha256::new();
        for byte in header {
            checked_cancel(c)?;
            g.consume_work(2)?;
            hash.update(std::slice::from_ref(byte));
        }
        checked_cancel(c)?;
        g.consume_work(1)?;
        let result = hash.finish();
        checked_cancel(c)?;
        Ok(result)
    })();
    hold.release_checked()?;
    out
}

#[cfg(all(test, feature = "archive-id1"))]
mod archive_digests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn archive_exact_nine_distinct_domains_and_refusals() {
        let q = Quantities::ZERO
            .with(Dimension::InputBytes, 128)
            .with(Dimension::WorkUnits, 1024);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let cancel = AtomicBool::new(false);
        for (purpose, expect) in [
            (
                DigestPurpose::B1Member,
                [
                    0x8, 0x33, 0x4c, 0x1e, 0x78, 0x8e, 0xec, 0x5b, 0xce, 0xbc, 0x47, 0x8c, 0xad,
                    0x4e, 0x80, 0x82, 0xff, 0x3, 0xa9, 0x58, 0x7b, 0x8d, 0x51, 0x99, 0x77, 0x4e,
                    0x2f, 0xcc, 0x3, 0x3c, 0x6d, 0x4,
                ],
            ),
            (
                DigestPurpose::B1Bundle,
                [
                    0x3f, 0x1c, 0x5a, 0x2e, 0x1a, 0x70, 0xe6, 0x82, 0xb1, 0x61, 0xa4, 0x65, 0xf3,
                    0x13, 0xdb, 0x7f, 0x54, 0xf4, 0x88, 0xa2, 0xf3, 0xa, 0x8c, 0xf, 0x28, 0xdd,
                    0xd, 0x9, 0x7d, 0x90, 0xcb, 0x3c,
                ],
            ),
            (
                DigestPurpose::B1Catalog,
                [
                    0xbf, 0xaa, 0x99, 0x57, 0xc, 0x61, 0x4c, 0xd8, 0xd3, 0x3d, 0x8f, 0x17, 0xf7,
                    0x46, 0xba, 0xd1, 0x38, 0x38, 0x4a, 0x5c, 0xbb, 0x9c, 0xb3, 0x3b, 0x8e, 0x72,
                    0x78, 0xdd, 0x2f, 0x18, 0xc7, 0xf3,
                ],
            ),
            (
                DigestPurpose::B1Rows,
                [
                    0x42, 0xf4, 0xdc, 0xd3, 0x4b, 0xd7, 0x33, 0x72, 0xc1, 0xa8, 0xb, 0xb1, 0xfa,
                    0xdc, 0x6e, 0x3c, 0x3e, 0xa0, 0x6d, 0xaa, 0xc, 0x6a, 0x9d, 0x9e, 0x43, 0x7f,
                    0xd3, 0x3d, 0xb4, 0xc6, 0x54, 0x11,
                ],
            ),
            (
                DigestPurpose::B1Outcomes,
                [
                    0x79, 0xdc, 0xf7, 0x74, 0x16, 0x2b, 0x1a, 0xe9, 0xf7, 0x21, 0x8c, 0xef, 0xb2,
                    0x86, 0xa6, 0x25, 0xf8, 0xcd, 0x1b, 0xa5, 0x81, 0x43, 0xb8, 0x78, 0xae, 0xf4,
                    0xbe, 0xfb, 0xf2, 0xdb, 0xaf, 0x60,
                ],
            ),
            (
                DigestPurpose::B1Id1Allocation,
                [
                    0x3f, 0x5e, 0xb5, 0x5b, 0xd8, 0xad, 0x76, 0x8d, 0x53, 0x5f, 0x81, 0x55, 0x86,
                    0xa1, 0x4e, 0x36, 0x4a, 0xd4, 0x44, 0x53, 0xf, 0x4a, 0x53, 0x49, 0x42, 0xbd,
                    0x1, 0x17, 0x4e, 0x5e, 0x23, 0x14,
                ],
            ),
            (
                DigestPurpose::B1Id1State,
                [
                    0x75, 0x7, 0x34, 0x3a, 0xa9, 0x5c, 0xe7, 0x66, 0x2d, 0x7c, 0x70, 0x90, 0x90,
                    0x68, 0xe8, 0xef, 0x15, 0xc, 0xad, 0x5a, 0x89, 0xbc, 0x71, 0x9c, 0xbb, 0x44,
                    0xc8, 0x16, 0xa2, 0xff, 0xff, 0x83,
                ],
            ),
            (
                DigestPurpose::H1BaseActive,
                [
                    0x13, 0xa8, 0xf4, 0x82, 0x4a, 0x6, 0xba, 0xf6, 0x90, 0xd7, 0xa3, 0x30, 0x63,
                    0xf1, 0xba, 0xd8, 0x71, 0xe0, 0xeb, 0x37, 0x21, 0xa5, 0xa1, 0xc5, 0x7f, 0x62,
                    0x10, 0xba, 0x21, 0x5d, 0x36, 0xa9,
                ],
            ),
            (
                DigestPurpose::H1Extent,
                [
                    0x5e, 0xce, 0xb9, 0xa9, 0xf9, 0xc1, 0x4f, 0xa8, 0x12, 0xf0, 0xd5, 0xef, 0xb1,
                    0xb8, 0x80, 0x0, 0x28, 0x8a, 0xa5, 0x72, 0xea, 0x9c, 0x22, 0x98, 0x86, 0x8d,
                    0x66, 0x20, 0x2a, 0xcc, 0xb0, 0x32,
                ],
            ),
        ] {
            assert_eq!(
                structural_digest(purpose, 3, &[b"a", b"bc"], &mut g, &cancel).unwrap(),
                expect
            );
        }
        assert_eq!(
            structural_digest(DigestPurpose::B1Member, 2, &[b"abc"], &mut g, &cancel)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidValue
        );
        cancel.store(true, core::sync::atomic::Ordering::Release);
        assert_eq!(
            structural_digest(DigestPurpose::H1Extent, 3, &[b"abc"], &mut g, &cancel)
                .unwrap_err()
                .code(),
            ErrorCode::Cancelled
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
