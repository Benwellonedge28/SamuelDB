//! Exact mode3 framing writer. No provider or allocation decision.
use crate::{exhausted, invalid, n, parse_frame, step, End, Record, Reservation};
use core::sync::atomic::AtomicBool;
use samueldb_encoding::{encode_f1_frame, structural_digest, DigestPurpose, FileKind};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};

pub fn request_digest(
    frozen_request: &[u8],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<[u8; 32]> {
    structural_digest(
        DigestPurpose::Request,
        n(frozen_request.len())?,
        &[frozen_request],
        g,
        cancel,
    )
}
pub fn encode_reservation<'a>(
    r: &Reservation<'_>,
    ordinal: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let kind = samueldb_encoding::encode_cv1_atom(6, r.key.kind.as_bytes(), g, cancel)?;
    let key = samueldb_encoding::encode_cv1_atom(7, r.key.key, g, cancel)?;
    let kl = u32::try_from(kind.as_slice().len()).map_err(|_| invalid())?;
    let bl = u32::try_from(key.as_slice().len()).map_err(|_| invalid())?;
    let total = 128u64
        .checked_add(u64::from(kl))
        .and_then(|x| x.checked_add(u64::from(bl)))
        .ok_or_else(exhausted)?;
    // fixed fields include three IDs, epoch, tenant, kind length, client,
    // key length and digest (128 bytes), plus exact kind/key atom bytes.
    let mut out = g.try_retained_vector(total)?;
    for chunk in [
        &r.store[..],
        &r.tx,
        &r.object,
        &r.window.to_le_bytes(),
        &r.key.tenant,
        &kl.to_le_bytes(),
        kind.as_slice(),
        &r.key.client,
        &bl.to_le_bytes(),
        key.as_slice(),
        &r.digest,
    ] {
        step(g, cancel, n(chunk.len())?)?;
        for piece in chunk.chunks(64) {
            crate::check_cancel(cancel)?;
            for &b in piece {
                out.try_push(b)?;
            }
        }
    }
    let result = encode_f1_frame(FileKind::Wal, 0x16, ordinal, out.as_slice(), g, cancel)?;
    // Revalidate the exact frame through independent checked syntax, then release
    // temporary assembly; no provider submission occurs from this function.
    let checked = parse_frame(result.as_slice(), ordinal, 0, g, cancel)?;
    if !matches!(checked.record(),Record::Reservation(decoded) if decoded.store==r.store&&decoded.tx==r.tx&&decoded.object==r.object&&decoded.window==r.window&&decoded.digest==r.digest&&crate::record::same_key(decoded.key,r.key,g,cancel)?)
    {
        return Err(invalid());
    }
    out.release_checked()?;
    kind.release_checked()?;
    key.release_checked()?;
    Ok(result)
}
/// Construct exact End payload; closed prefix proof is external to this writer.
pub fn encode_end<'a>(
    end: End,
    ordinal: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    step(g, cancel, 80)?;
    let mut payload = [0; 80];
    payload[..8].copy_from_slice(&end.last_ordinal.to_le_bytes());
    payload[8..16].copy_from_slice(&end.last_commit.to_le_bytes());
    payload[16..48].copy_from_slice(&end.preceding_sealed_digest);
    payload[48..].copy_from_slice(&end.prefix_digest);
    let frame = encode_f1_frame(FileKind::Wal, 0x14, ordinal, &payload, g, cancel)?;
    parse_frame(frame.as_slice(), ordinal, 0, g, cancel)?;
    Ok(frame)
}
/// Encode already approved exact logical payload bytes. This does not classify
/// a terminal or permit durability; typed model/transaction authority separate.
pub fn encode_record<'a>(
    kind: u16,
    ordinal: u64,
    payload: &[u8],
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let frame = encode_f1_frame(FileKind::Wal, kind, ordinal, payload, g, cancel)?;
    parse_frame(frame.as_slice(), ordinal, 0, g, cancel)?;
    Ok(frame)
}

/// Exact checked length-prefix and bounded assembly. All dynamic allocation is
/// retained under the originating grant; no caller-provided frame header.
fn encode_parts<'a>(
    kind: u16,
    ordinal: u64,
    parts: &[&[u8]],
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let length = parts.iter().try_fold(0u64, |sum, part| {
        sum.checked_add(n(part.len())?).ok_or_else(exhausted)
    })?;
    g.check_input_bytes(length)?;
    step(g, cancel, length)?;
    let mut payload = g.try_retained_vector(length)?;
    for part in parts {
        for chunk in part.chunks(64) {
            if let Err(e) = crate::check_cancel(cancel) {
                payload.release_checked()?;
                return Err(e);
            }
            for &byte in chunk {
                if let Err(e) = payload.try_push(byte) {
                    payload.release_checked()?;
                    return Err(e);
                }
            }
        }
    }
    let result = encode_record(kind, ordinal, payload.as_slice(), g, cancel);
    payload.release_checked()?;
    result
}
fn lp_len(value: &[u8]) -> Result<[u8; 4]> {
    Ok(u32::try_from(value.len())
        .map_err(|_| exhausted())?
        .to_le_bytes())
}
fn optional_u64(value: Option<u64>) -> ([u8; 9], usize) {
    let mut raw = [0; 9];
    if let Some(x) = value {
        raw[0] = 1;
        raw[1..].copy_from_slice(&x.to_le_bytes());
        (raw, 9)
    } else {
        (raw, 1)
    }
}
/// Encode a structural Begin using the exact canonical operation key.
pub fn encode_begin<'a>(
    b: &crate::Begin<'_>,
    ordinal: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let fixed: [&[u8]; 6] = [
        &b.tx,
        &b.snapshot.to_le_bytes(),
        &b.catalog_epoch.to_le_bytes(),
        &b.policy_epoch.to_le_bytes(),
        &b.window.to_le_bytes(),
        &b.digest,
    ];
    match b.key {
        None => encode_parts(
            0x10,
            ordinal,
            &[
                fixed[0],
                fixed[1],
                fixed[2],
                fixed[3],
                fixed[4],
                fixed[5],
                &[0],
            ],
            g,
            cancel,
        ),
        Some(k) => {
            let kind = samueldb_encoding::encode_cv1_atom(6, k.kind.as_bytes(), g, cancel)?;
            let key = match samueldb_encoding::encode_cv1_atom(7, k.key, g, cancel) {
                Ok(x) => x,
                Err(e) => {
                    kind.release_checked()?;
                    return Err(e);
                }
            };
            let result = (|| {
                encode_parts(
                    0x10,
                    ordinal,
                    &[
                        fixed[0],
                        fixed[1],
                        fixed[2],
                        fixed[3],
                        fixed[4],
                        fixed[5],
                        &[1],
                        &k.tenant,
                        &lp_len(kind.as_slice())?,
                        kind.as_slice(),
                        &k.client,
                        &lp_len(key.as_slice())?,
                        key.as_slice(),
                    ],
                    g,
                    cancel,
                )
            })();
            kind.release_checked()?;
            key.release_checked()?;
            result
        }
    }
}
/// Encode exact structural Mutation, preserving already canonical key/value.
pub fn encode_mutation<'a>(
    m: &crate::Mutation<'_>,
    ordinal: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let (old, len) = optional_u64(m.old_position);
    encode_parts(
        0x11,
        ordinal,
        &[
            &m.tx,
            &m.object,
            &[m.kind],
            &lp_len(m.key)?,
            m.key,
            &old[..len],
            &[m.value_kind],
            &lp_len(m.value)?,
            m.value,
        ],
        g,
        cancel,
    )
}
/// Encode exact structural intent record (no independent effect authority).
pub fn encode_intent<'a>(
    i: &crate::Intent<'_>,
    ordinal: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    encode_parts(
        0x12,
        ordinal,
        &[
            &i.tx,
            &i.kind.to_le_bytes(),
            &i.local_ordinal.to_le_bytes(),
            &lp_len(i.payload)?,
            i.payload,
        ],
        g,
        cancel,
    )
}
/// A Commit frame may be prepared only as structural bytes. Batch scan and
/// typed effect checks remain mandatory before possible physical submission.
pub fn encode_commit<'a>(
    c: &crate::Commit,
    ordinal: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    encode_parts(
        0x13,
        ordinal,
        &[
            &c.tx,
            &c.position.to_le_bytes(),
            &c.first.to_le_bytes(),
            &c.last.to_le_bytes(),
            &c.count.to_le_bytes(),
            &c.digest,
            &c.batch_digest,
        ],
        g,
        cancel,
    )
}
/// Encode exact structural Abort, including original operation key and trace.
pub fn encode_abort<'a>(
    a: &crate::Abort<'_>,
    ordinal: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let kind = samueldb_encoding::encode_cv1_atom(6, a.key.kind.as_bytes(), g, cancel)?;
    let key = match samueldb_encoding::encode_cv1_atom(7, a.key.key, g, cancel) {
        Ok(x) => x,
        Err(e) => {
            kind.release_checked()?;
            return Err(e);
        }
    };
    let trace = match a
        .trace
        .map(|s| samueldb_encoding::encode_cv1_atom(6, s.as_bytes(), g, cancel))
        .transpose()
    {
        Ok(x) => x,
        Err(e) => {
            kind.release_checked()?;
            key.release_checked()?;
            return Err(e);
        }
    };
    let (begin, len) = optional_u64(a.begin);
    let result = (|| {
        let kind_len = lp_len(kind.as_slice())?;
        let key_len = lp_len(key.as_slice())?;
        let prefix: [&[u8]; 10] = [
            &a.tx,
            &a.key.tenant,
            &a.window.to_le_bytes(),
            &kind_len,
            kind.as_slice(),
            &a.key.client,
            &key_len,
            key.as_slice(),
            &a.digest,
            &[a.reason],
        ];
        match &trace {
            None => encode_parts(
                0x15,
                ordinal,
                &[
                    prefix[0],
                    prefix[1],
                    prefix[2],
                    prefix[3],
                    prefix[4],
                    prefix[5],
                    prefix[6],
                    prefix[7],
                    prefix[8],
                    prefix[9],
                    &[0],
                    &begin[..len],
                ],
                g,
                cancel,
            ),
            Some(t) => encode_parts(
                0x15,
                ordinal,
                &[
                    prefix[0],
                    prefix[1],
                    prefix[2],
                    prefix[3],
                    prefix[4],
                    prefix[5],
                    prefix[6],
                    prefix[7],
                    prefix[8],
                    prefix[9],
                    &[1],
                    &lp_len(t.as_slice())?,
                    t.as_slice(),
                    &begin[..len],
                ],
                g,
                cancel,
            ),
        }
    })();
    if let Some(t) = trace {
        t.release_checked()?;
    }
    kind.release_checked()?;
    key.release_checked()?;
    result
}
/// Compute the exact original logical batch digest without trusting caller
/// offsets. A structurally checked Begin must lead consecutive Mutation/Intent
/// records, all belonging to that Begin; this is not a terminal receipt.
pub fn batch_digest(
    header: &[u8; 64],
    records: &[&[u8]],
    first: u64,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<[u8; 32]> {
    samueldb_encoding::verify_f1_header(FileKind::Wal, header, g, cancel)?;
    let header_digest = structural_digest(DigestPurpose::Raw, 64, &[header], g, cancel)?;
    if records.is_empty() {
        return Err(invalid());
    }
    let mut checked = g.try_retained_vector(n(records.len())?)?;
    let result = (|| {
        let mut tx = None;
        let mut intent = 0u64;
        for (index, raw) in records.iter().enumerate() {
            let ordinal = first.checked_add(n(index)?).ok_or_else(exhausted)?;
            let record = parse_frame(raw, ordinal, 0, g, cancel)?;
            match record.record() {
                Record::Begin(b) if index == 0 => tx = Some(b.tx),
                Record::Mutation(m) if tx == Some(m.tx) => (),
                Record::Intent(i) if tx == Some(i.tx) && i.local_ordinal == intent => {
                    intent = intent.checked_add(1).ok_or_else(exhausted)?
                }
                _ => return Err(invalid()),
            }
            checked.try_push_owned(record).map_err(|_| exhausted())?;
        }
        checked_batch_digest(&header_digest, checked.as_slice(), g, cancel)
    })();
    checked.release_checked()?;
    result
}

/// Shared digest byte ordering for the writer and already validated reader.
pub(crate) fn checked_batch_digest(
    header_digest: &[u8; 32],
    records: &[crate::CheckedRecord<'_>],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<[u8; 32]> {
    let capacity = n(records.len())?
        .checked_mul(4)
        .and_then(|x| x.checked_add(1))
        .ok_or_else(exhausted)?;
    let mut chunks = g.try_retained_vector(capacity)?;
    let result = (|| {
        chunks.try_push(&header_digest[..])?;
        let mut total = 32u64;
        for record in records {
            step(g, cancel, 1)?;
            let raw = record.raw();
            for part in [&raw[..2], &raw[8..16], &raw[4..8], record.payload()] {
                total = total.checked_add(n(part.len())?).ok_or_else(exhausted)?;
                chunks.try_push(part)?;
            }
        }
        structural_digest(DigestPurpose::WalBatch, total, chunks.as_slice(), g, cancel)
    })();
    chunks.release_checked()?;
    result
}
