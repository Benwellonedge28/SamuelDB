//! Canonical fixture assembly into charged private bytes; no destination or publication.
use crate::*;
use samueldb_storage_api::DigestPurpose;
pub fn assemble_b1<'a>(
    expected: SnapshotExpectation<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let total = expected.members.iter().try_fold(168u64, |acc, m| {
        acc.checked_add(68)
            .and_then(|a| a.checked_add(u64::try_from(m.bytes.len()).ok()?))
            .ok_or_else(shortage)
    })?;
    g.check_input_bytes(total)?;
    let mut out = g.try_retained_vector(total)?;
    let result = (|| {
        let cut = expected.cut;
        let count = u32::try_from(expected.members.len()).map_err(|_| shortage())?;
        let mut header = [0; 136];
        header[..8].copy_from_slice(b"SDBBKP01");
        header[8..10].copy_from_slice(&1u16.to_le_bytes());
        header[10..12].copy_from_slice(&1u16.to_le_bytes());
        header[12..16].copy_from_slice(&1u32.to_le_bytes());
        header[16..32].copy_from_slice(&cut.store);
        for (at, v) in [
            (32, cut.generation),
            (40, cut.position),
            (48, cut.catalog_epoch),
            (56, cut.policy_epoch),
        ] {
            header[at..at + 8].copy_from_slice(&v.to_le_bytes())
        }
        header[64..96].copy_from_slice(&cut.manifest_digest);
        header[96..128].copy_from_slice(&cut.state_digest);
        header[128..132].copy_from_slice(&count.to_le_bytes());
        fn append(
            out: &mut ChargedBuffer<'_, Vec<u8>>,
            b: &[u8],
            g: &mut RequestGrant<'_>,
            c: &AtomicBool,
        ) -> Result<()> {
            for x in b {
                step(g, c, 1)?;
                push(out, *x)?
            }
            Ok(())
        }
        append(&mut out, &header, g, c)?;
        for m in expected.members {
            let mut p = [0; 68];
            p[..2].copy_from_slice(&m.kind.to_le_bytes());
            p[4..20].copy_from_slice(&m.writer);
            p[20..28].copy_from_slice(&m.object.to_le_bytes());
            p[28..36].copy_from_slice(&n(m.bytes.len())?.to_le_bytes());
            p[36..].copy_from_slice(&hash(DigestPurpose::B1Member, m.bytes, g, c)?);
            append(&mut out, &p, g, c)?;
            append(&mut out, m.bytes, g, c)?;
        }
        let footer = hash(DigestPurpose::B1Bundle, out.as_slice(), g, c)?;
        append(&mut out, &footer, g, c)?;
        let a = inspect_b1(out.as_slice(), g, c)?;
        let validated = compare_snapshot(&a, expected, g, c).map(|_| ());
        a.release_checked()?;
        validated
    })();
    if let Err(e) = result {
        out.release_checked()?;
        return Err(e);
    }
    Ok(out)
}

/// Assemble from the exact observed retained source bytes, not from synthesized
/// CURRENT or Store.meta. The independent expected B1 state digest and cut are
/// mandatory. Result remains detached, not an authorized backup publication.
pub fn assemble_reopened_b1<'a>(
    source: &impl samueldb_storage_api::ReopenedMaterialization,
    expected_media: samueldb_storage_api::MediaTuple,
    expected_cut: B1Cut,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let members = crate::snapshot::reopened_members(source, expected_media, expected_cut, g, c)?;
    let prepared = assemble_b1(
        SnapshotExpectation {
            cut: expected_cut,
            members: members.as_slice(),
        },
        g,
        c,
    );
    members.release_checked()?;
    let prepared = prepared?;
    let checked = (|| {
        let archive = inspect_b1(prepared.as_slice(), g, c)?;
        let verified =
            compare_reopened_snapshot(&archive, source, expected_media, expected_cut, g, c)
                .map(|_| ());
        archive.release_checked()?;
        verified
    })();
    if let Err(e) = checked {
        prepared.release_checked()?;
        return Err(e);
    }
    Ok(prepared)
}

/// Separate typed mode3 preparation from already accepted exact owner proof.
/// Caller must provide independent state digest, H and physical cut; detached
/// structural-only nonempty bytes never become a qualified typed observation.
pub fn assemble_reopened_typed_b1<'a>(
    source: &impl samueldb_storage_api::ReopenedMaterialization,
    proof: &samueldb_checkpoint::MaterializedCutProof<'_, '_, 'a>,
    expected: TypedSnapshotExpectation,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    proof.compare_reopened(source, expected.media, g, c)?;
    let members = crate::snapshot::reopened_members(source, expected.media, expected.cut, g, c)?;
    let prepared = assemble_b1(
        SnapshotExpectation {
            cut: expected.cut,
            members: members.as_slice(),
        },
        g,
        c,
    );
    members.release_checked()?;
    let prepared = prepared?;
    let checked = (|| {
        let archive = inspect_b1(prepared.as_slice(), g, c)?;
        let verified =
            verify_reopened_typed_b1(&archive, source, proof, expected, g, c).map(|_| ());
        archive.release_checked()?;
        verified
    })();
    if let Err(e) = checked {
        prepared.release_checked()?;
        return Err(e);
    }
    Ok(prepared)
}
