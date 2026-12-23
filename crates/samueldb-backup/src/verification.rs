//! B1 outer member closure and independently bound physical metadata facts.
//! Typed logical replay and publication remain separate from this byte inspection.
use crate::*;
use samueldb_checkpoint::{parse_manifest, parse_outcome, WalCoordinate};
use samueldb_storage_api::{crc32c, verify_f1_header, DigestPurpose, FileKind};
pub(crate) fn verify_metadata<'b, 'a>(
    a: &B1Archive<'b, 'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<(u128, u64, Option<WalCoordinate>)> {
    let cut = a.cut();
    let members = a.members();
    let find = |kind| members.iter().find(|m| m.kind == kind).ok_or_else(invalid);
    let meta = find(1)?.bytes;
    let cur = find(2)?.bytes;
    step(g, c, 168)?;
    if &meta[..8] != b"SDBMETA1"
        || u16at(meta, 8)? != 1
        || meta[10..16] != [0; 6]
        || meta[16..32] != cut.store
        || meta[32..48] == [0; 16]
        || u64at(meta, 48)? != 7
        || meta[56] != 3
        || meta[57..64] != [0; 7]
    {
        return Err(invalid());
    }
    if u32at(meta, 64)? != crc32c(&meta[..64], g, c)? {
        return Err(error(ErrorCode::Corrupt));
    }
    let m = find(3)?;
    if &cur[..8] != b"SDBCUR01"
        || u16at(cur, 8)? != 1
        || cur[10..12] != [0; 2]
        || cur[12] != u8::try_from(cut.generation % 2).map_err(|_| invalid())?
        || cur[13..16] != [0; 3]
        || cur[16..32] != cut.store
        || u64at(cur, 32)? != cut.generation
        || cur[40..56] != m.writer
        || u64at(cur, 56)? != m.object
        || cur[64..96] != cut.manifest_digest
    {
        return Err(invalid());
    }
    if u32at(cur, 96)? != crc32c(&cur[..96], g, c)? {
        return Err(error(ErrorCode::Corrupt));
    }
    let manifest = parse_manifest(m.bytes, g, c)?;
    let checked = (|| {
        if manifest.store() != cut.store
            || manifest.identity().writer != m.writer
            || manifest.identity().object != m.object
            || manifest.generation() != cut.generation
            || manifest.position() != cut.position
            || manifest.catalog_epoch() != cut.catalog_epoch
            || manifest.policy_epoch() != cut.policy_epoch
            || manifest.payload_digest() != cut.manifest_digest
        {
            return Err(invalid());
        }
        let count = members.iter().filter(|m| (4..=6).contains(&m.kind)).count();
        if count != manifest.objects().len() {
            return Err(invalid());
        }
        for o in manifest.objects() {
            step(g, c, 1)?;
            let (kind, file, purpose) = match o.kind {
                2 => (5, FileKind::Segment, DigestPurpose::Segment),
                4 => (4, FileKind::Outcome, DigestPurpose::OutcomeObject),
                5 => (6, FileKind::Wal, DigestPurpose::WalObject),
                _ => return Err(error(ErrorCode::Unsupported)),
            };
            let member = members
                .iter()
                .find(|m| m.kind == kind && m.writer == o.pair.writer && m.object == o.pair.object)
                .ok_or_else(invalid)?;
            if n(member.bytes.len())? != o.length || hash(purpose, member.bytes, g, c)? != o.digest
            {
                return Err(invalid());
            }
            let h = verify_f1_header(file, &member.bytes[..64], g, c)?;
            if h.writer != member.writer || h.object != member.object {
                return Err(invalid());
            }
        }
        let active = find(7)?;
        let h = verify_f1_header(FileKind::Wal, active.bytes, g, c)?;
        if h.writer != active.writer
            || h.object != active.object
            || manifest.active().pair.writer != active.writer
            || manifest.active().pair.object != active.object
        {
            return Err(invalid());
        }
        let Some(oref) = manifest.outcome_ref() else {
            if cut.position != 0 || cut.catalog_epoch != 0 || count != 0 {
                return Err(invalid());
            }
            return Ok((1, 0, None));
        };
        let outcome_member = find(4)?;
        if oref.writer != outcome_member.writer || oref.object != outcome_member.object {
            return Err(invalid());
        }
        let o = parse_outcome(outcome_member.bytes, g, c)?;
        let proof = (|| {
            if o.store() != cut.store
                || o.position() != cut.position
                || o.highwater()
                    != u128::from(n(o.allocations().len())?)
                        .checked_add(1)
                        .ok_or_else(shortage)?
            {
                return Err(invalid());
            }
            Ok((o.highwater(), n(o.allocations().len())?, Some(o.coverage())))
        })();
        o.release_checked()?;
        proof
    })();
    manifest.release_checked()?;
    checked
}

/// Fully recompute the registered state preimage for the narrower empty
/// catalog/rows/terminal set with reserve-only original sealed history.
pub(crate) fn verify_empty_state<'a>(
    a: &B1Archive<'_, 'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<bool> {
    let cut = a.cut();
    if cut.position != 0 || cut.catalog_epoch != 0 {
        return Ok(false);
    }
    let manifest = parse_manifest(
        a.members()
            .iter()
            .find(|m| m.kind == 3)
            .ok_or_else(invalid)?
            .bytes,
        g,
        c,
    )?;
    let result = (|| {
        if a.members().iter().any(|m| m.kind == 5) {
            return Ok(false);
        }
        let outcome = a.members().iter().find(|m| m.kind == 4);
        let parsed = outcome.map(|m| parse_outcome(m.bytes, g, c)).transpose()?;
        let result = (|| {
            let mut high = 1u128;
            let mut coverage = None;
            let mut predecessor = [0; 32];
            let mut index = 0usize;
            let allocations = parsed.as_ref().map_or(&[][..], |o| o.allocations());
            if parsed
                .as_ref()
                .is_some_and(|o| !o.outcomes().is_empty() || !o.fences().is_empty())
            {
                return Ok(false);
            }
            for old in manifest.sealed() {
                step(g, c, 1)?;
                if old.predecessor != predecessor || old.first != 0 || old.last != 0 {
                    return Err(invalid());
                }
                let m = a
                    .members()
                    .iter()
                    .find(|m| {
                        m.kind == 6
                            && m.writer == old.descriptor.pair.writer
                            && m.object == old.descriptor.pair.object
                    })
                    .ok_or_else(invalid)?;
                let ctx = samueldb_wal::WalContext {
                    store: cut.store,
                    writer: m.writer,
                    object: m.object,
                    preceding_sealed_digest: predecessor,
                    previous_commit: 0,
                };
                let s = samueldb_wal::scan_segment(m.bytes, ctx, g, c)?;
                let scan = (|| {
                    if !s.complete()
                        || !s.sealed()
                        || s.has_open_batch()
                        || s.last_commit() != 0
                        || s.sealed_digest() != Some(old.descriptor.digest)
                    {
                        return Err(invalid());
                    }
                    for r in s.records() {
                        step(g, c, 1)?;
                        match r.record() {
                            samueldb_wal::Record::Reservation(v) => {
                                let x = allocations.get(index).ok_or_else(invalid)?;
                                let origin = WalCoordinate {
                                    pair: old.descriptor.pair,
                                    ordinal: r.ordinal(),
                                };
                                high = high.checked_add(1).ok_or_else(shortage)?;
                                if x.object != high
                                    || x.reservation != v
                                    || x.origin != origin
                                    || x.body != r.payload()
                                {
                                    return Err(invalid());
                                }
                                index = index.checked_add(1).ok_or_else(shortage)?;
                                coverage = Some(origin);
                            }
                            samueldb_wal::Record::End(_) => {
                                coverage = Some(WalCoordinate {
                                    pair: old.descriptor.pair,
                                    ordinal: r.ordinal(),
                                });
                            }
                            _ => return Ok(false),
                        }
                    }
                    Ok(true)
                })();
                s.release_checked()?;
                if !scan? {
                    return Ok(false);
                }
                predecessor = old.descriptor.digest;
            }
            if manifest.active().predecessor != predecessor || index != allocations.len() {
                return Err(invalid());
            }
            if let Some(o) = &parsed {
                if o.highwater() != high || coverage != Some(o.coverage()) {
                    return Err(invalid());
                }
            } else if coverage.is_some() || high != 1 {
                return Err(invalid());
            }
            let count = n(allocations.len())?;
            let total = allocations.iter().try_fold(8u64, |sum, x| {
                sum.checked_add(n(x.body.len())?)
                    .and_then(|v| v.checked_add(36))
                    .ok_or_else(shortage)
            })?;
            let mut raw = g.try_retained_vector(total)?;
            let digest = (|| {
                fn append(
                    out: &mut ChargedBuffer<'_, Vec<u8>>,
                    span: &[u8],
                    g: &mut RequestGrant<'_>,
                    c: &AtomicBool,
                ) -> Result<()> {
                    for b in span {
                        step(g, c, 1)?;
                        push(out, *b)?
                    }
                    Ok(())
                }
                append(&mut raw, &count.to_le_bytes(), g, c)?;
                for x in allocations {
                    let size = u32::try_from(x.body.len().checked_add(32).ok_or_else(shortage)?)
                        .map_err(|_| shortage())?;
                    append(&mut raw, &size.to_le_bytes(), g, c)?;
                    append(&mut raw, x.body, g, c)?;
                    append(&mut raw, &x.origin.pair.writer, g, c)?;
                    append(&mut raw, &x.origin.pair.object.to_le_bytes(), g, c)?;
                    append(&mut raw, &x.origin.ordinal.to_le_bytes(), g, c)?;
                }
                hash(DigestPurpose::B1Id1Allocation, raw.as_slice(), g, c)
            })();
            raw.release_checked()?;
            let allocation = digest?;
            let zero = 0u64.to_le_bytes();
            let catalog = hash(DigestPurpose::B1Catalog, &zero, g, c)?;
            let rows = hash(DigestPurpose::B1Rows, &zero, g, c)?;
            let outcomes = hash(DigestPurpose::B1Outcomes, &zero, g, c)?;
            let mut cov = [0; 33];
            let cov_len = if let Some(v) = coverage {
                cov[0] = 1;
                cov[1..17].copy_from_slice(&v.pair.writer);
                cov[17..25].copy_from_slice(&v.pair.object.to_le_bytes());
                cov[25..33].copy_from_slice(&v.ordinal.to_le_bytes());
                33
            } else {
                1
            };
            let high = high.to_be_bytes();
            let chunks: [&[u8]; 10] = [
                &cut.store,
                &zero,
                &zero,
                &zero,
                &cov[..cov_len],
                &catalog,
                &rows,
                &outcomes,
                &high,
                &allocation,
            ];
            let declared = chunks.iter().try_fold(0u64, |sum, b| {
                sum.checked_add(n(b.len())?).ok_or_else(shortage)
            })?;
            let actual = samueldb_storage_api::structural_digest(
                DigestPurpose::B1Id1State,
                declared,
                &chunks,
                g,
                c,
            )?;
            if actual != cut.state_digest {
                return Err(error(ErrorCode::Corrupt));
            }
            Ok(true)
        })();
        if let Some(o) = parsed {
            o.release_checked()?
        }
        result
    })();
    manifest.release_checked()?;
    result
}

/// Full typed inventory proof from the existing Checkpoint owner, not an
/// installed root or a receipt. Compute only the registered B1-ID1 preimages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TypedB1Facts {
    pub high_water: u128,
    pub coverage: WalCoordinate,
    pub catalog_count: u64,
    pub live_row_count: u64,
    pub outcome_count: u64,
    pub allocation_count: u64,
    pub state_digest: [u8; 32],
}
fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(shortage)
}
fn lp_size(b: &[u8]) -> Result<u64> {
    u32::try_from(b.len()).map_err(|_| shortage())?;
    add(4, n(b.len())?)
}
fn append(
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    for x in bytes {
        step(g, c, 1)?;
        push(out, *x)?
    }
    Ok(())
}
fn lp(
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<()> {
    append(
        out,
        &u32::try_from(bytes.len())
            .map_err(|_| shortage())?
            .to_le_bytes(),
        g,
        c,
    )?;
    append(out, bytes, g, c)
}
fn list_digest<'a>(
    purpose: DigestPurpose,
    count: u64,
    total: u64,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
    write: impl FnOnce(
        &mut ChargedBuffer<'a, Vec<u8>>,
        &mut RequestGrant<'a>,
        &AtomicBool,
    ) -> Result<()>,
) -> Result<[u8; 32]> {
    let mut out = g.try_retained_vector(add(8, total)?)?;
    let result = (|| {
        append(&mut out, &count.to_le_bytes(), g, c)?;
        write(&mut out, g, c)?;
        if n(out.as_slice().len())? != add(8, total)? {
            return Err(invalid());
        }
        hash(purpose, out.as_slice(), g, c)
    })();
    out.release_checked()?;
    result
}
fn outcome_payloads<'b, 'a>(
    bytes: &'b [u8],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
    outcome_count: u64,
    alloc_count: u64,
) -> Result<([u8; 32], [u8; 32])> {
    let mut payloads = g.try_retained_vector(add(outcome_count, alloc_count)?)?;
    let result = (|| {
        let mut at = 64usize;
        let mut ordinal = 0u64;
        while at < bytes.len() {
            step(g, c, 16)?;
            let remaining = bytes.get(at..).ok_or_else(invalid)?;
            let size = usize::try_from(u32at(remaining, 4)?)
                .map_err(|_| shortage())?
                .checked_add(20)
                .ok_or_else(shortage)?;
            let raw = remaining.get(..size).ok_or_else(invalid)?;
            let frame =
                samueldb_storage_api::verify_f1_frame(FileKind::Outcome, ordinal, raw, g, c)?;
            match (frame.kind(), ordinal) {
                (6, 0) => {}
                (4, _) | (7, _) => push(&mut payloads, (frame.kind(), frame.payload()))?,
                _ => return Err(invalid()),
            }
            ordinal = add(ordinal, 1)?;
            at = at.checked_add(size).ok_or_else(shortage)?;
        }
        let calc = |kind: u16, count: u64, purpose, g: &mut RequestGrant<'a>| {
            let mut seen = 0u64;
            let mut total = 0u64;
            for (k, b) in payloads.as_slice() {
                step(g, c, 1)?;
                if *k == kind {
                    seen = add(seen, 1)?;
                    total = add(total, lp_size(b)?)?;
                }
            }
            if seen != count {
                return Err(invalid());
            }
            list_digest(purpose, count, total, g, c, |out, g, c| {
                for (k, b) in payloads.as_slice() {
                    step(g, c, 1)?;
                    if *k == kind {
                        lp(out, b, g, c)?
                    }
                }
                Ok(())
            })
        };
        Ok((
            calc(4, outcome_count, DigestPurpose::B1Outcomes, g)?,
            calc(7, alloc_count, DigestPurpose::B1Id1Allocation, g)?,
        ))
    })();
    payloads.release_checked()?;
    result
}
pub(crate) fn typed_state<'a>(
    archive: &B1Archive<'_, 'a>,
    history: &samueldb_checkpoint::SelectedMixedHistory<'_, 'a>,
    expected_h: u128,
    expected_cov: WalCoordinate,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<TypedB1Facts> {
    let cut = archive.cut();
    if cut.position == 0
        || cut.policy_epoch != 0
        || history.frontier() != cut.position
        || history.catalog_epoch() != cut.catalog_epoch
        || history.high_water() != expected_h
        || history.physical() != Some(expected_cov)
    {
        return Err(invalid());
    }
    let member = archive
        .members()
        .iter()
        .find(|m| m.kind == 4)
        .ok_or_else(invalid)?;
    let outcome = parse_outcome(member.bytes, g, c)?;
    let result = (|| {
        let outcomes = n(outcome.outcomes().len())?;
        let allocations = n(outcome.allocations().len())?;
        if outcome.store() != cut.store
            || outcome.position() != cut.position
            || outcome.highwater() != expected_h
            || outcome.coverage() != expected_cov
            || !outcome.fences().is_empty()
            || u128::from(allocations).checked_add(1) != Some(expected_h)
        {
            return Err(invalid());
        }
        let mut seen = 0u64;
        for op in history.operations() {
            step(g, c, 1)?;
            if matches!(op.outcome(), samueldb_checkpoint::MixedOutcome::Unknown) {
                return Err(unavailable());
            }
            seen = add(seen, 1)?;
        }
        if seen != outcomes {
            return Err(invalid());
        }
        // Proof owner validated actual old versions, original operation digest,
        // exact allocations and matching terminal outcome entries. No parsed
        // archive self-hash substitutes for that independently selected proof.
        let (outcome_digest, allocation_digest) =
            outcome_payloads(member.bytes, g, c, outcomes, allocations)?;
        let catalog = history.catalog_at(cut.position, g, c)?;
        let result = (|| {
            let descriptors = catalog.descriptors();
            let catalog_count = n(descriptors.len())?;
            if catalog.epoch() != cut.catalog_epoch || catalog_count != cut.catalog_epoch {
                return Err(invalid());
            }
            let mut previous = None;
            let mut catalog_size = 0u64;
            for d in descriptors {
                step(g, c, 1)?;
                if previous.is_some_and(|id| id >= d.object) {
                    return Err(invalid());
                }
                previous = Some(d.object);
                catalog_size = add(catalog_size, add(24, lp_size(d.bytes)?)?)?;
            }
            let catalog_digest = list_digest(
                DigestPurpose::B1Catalog,
                catalog_count,
                catalog_size,
                g,
                c,
                |out, g, c| {
                    for d in descriptors {
                        append(out, &d.object, g, c)?;
                        append(out, &d.created_at.to_le_bytes(), g, c)?;
                        lp(out, d.bytes, g, c)?
                    }
                    Ok(())
                },
            )?;
            let mut rows = g.try_retained_vector(n(history.rows().len())?)?;
            let row_result = (|| {
                let mut total = 0u64;
                for d in descriptors {
                    let inventory = history
                        .live_inventory_at(d.object, cut.position, g, c)?
                        .ok_or_else(invalid)?;
                    let copied = (|| {
                        if inventory.descriptor().object != d.object
                            || inventory.frontier() != cut.position
                        {
                            return Err(invalid());
                        }
                        for r in inventory.members() {
                            step(g, c, 1)?;
                            if r.object != d.object || r.position > cut.position {
                                return Err(invalid());
                            }
                            let val = r.value.ok_or_else(invalid)?;
                            total = add(total, add(24, add(lp_size(r.key)?, lp_size(val)?)?)?)?;
                            push(&mut rows, *r)?;
                        }
                        Ok(())
                    })();
                    inventory.release_checked()?;
                    copied?;
                }
                let count = n(rows.as_slice().len())?;
                let digest =
                    list_digest(DigestPurpose::B1Rows, count, total, g, c, |out, g, c| {
                        for r in rows.as_slice() {
                            append(out, &r.object, g, c)?;
                            lp(out, r.key, g, c)?;
                            append(out, &r.position.to_le_bytes(), g, c)?;
                            lp(out, r.value.ok_or_else(invalid)?, g, c)?
                        }
                        Ok(())
                    })?;
                Ok((count, digest))
            })();
            rows.release_checked()?;
            let (live_row_count, row_digest) = row_result?;
            let mut cov = [0; 33];
            cov[0] = 1;
            cov[1..17].copy_from_slice(&expected_cov.pair.writer);
            cov[17..25].copy_from_slice(&expected_cov.pair.object.to_le_bytes());
            cov[25..].copy_from_slice(&expected_cov.ordinal.to_le_bytes());
            let f = cut.position.to_le_bytes();
            let e = cut.catalog_epoch.to_le_bytes();
            let p = cut.policy_epoch.to_le_bytes();
            let h = expected_h.to_be_bytes();
            let parts: [&[u8]; 10] = [
                &cut.store,
                &f,
                &e,
                &p,
                &cov,
                &catalog_digest,
                &row_digest,
                &outcome_digest,
                &h,
                &allocation_digest,
            ];
            let size = parts.iter().try_fold(0u64, |s, b| add(s, n(b.len())?))?;
            let state_digest = samueldb_storage_api::structural_digest(
                DigestPurpose::B1Id1State,
                size,
                &parts,
                g,
                c,
            )?;
            if state_digest != cut.state_digest {
                return Err(error(ErrorCode::Corrupt));
            }
            Ok(TypedB1Facts {
                high_water: expected_h,
                coverage: expected_cov,
                catalog_count,
                live_row_count,
                outcome_count: outcomes,
                allocation_count: allocations,
                state_digest,
            })
        })();
        catalog.release_checked()?;
        result
    })();
    outcome.release_checked()?;
    result
}
