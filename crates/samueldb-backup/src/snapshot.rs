//! Independent original expected snapshot binding; provenance and live pins not inferred.
use crate::*;
#[derive(Clone, Copy)]
pub struct SnapshotExpectation<'b> {
    pub cut: B1Cut,
    pub members: &'b [ExpectedMember<'b>],
}
pub struct BoundSnapshot<'s, 'b, 'a> {
    archive: &'s B1Archive<'b, 'a>,
    high_water: u128,
    allocation_count: u64,
    coverage: Option<samueldb_checkpoint::WalCoordinate>,
    state_checked: bool,
}
impl<'s, 'b, 'a> BoundSnapshot<'s, 'b, 'a> {
    pub fn archive(&self) -> &'s B1Archive<'b, 'a> {
        self.archive
    }
    pub fn high_water(&self) -> u128 {
        self.high_water
    }
    pub fn allocation_count(&self) -> u64 {
        self.allocation_count
    }
    pub fn empty_state_checked(&self) -> bool {
        self.state_checked
    }
    pub fn coverage(&self) -> Option<samueldb_checkpoint::WalCoordinate> {
        self.coverage
    }
}
pub fn compare_snapshot<'s, 'b, 'a>(
    archive: &'s B1Archive<'b, 'a>,
    expected: SnapshotExpectation<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<BoundSnapshot<'s, 'b, 'a>> {
    step(g, c, 1)?;
    if !archive.same_ledger(g)
        || archive.cut() != expected.cut
        || archive.members().len() != expected.members.len()
    {
        return Err(error(ErrorCode::Denied));
    }
    for (a, b) in archive.members().iter().zip(expected.members) {
        step(g, c, 1)?;
        if (a.kind, a.writer, a.object) != (b.kind, b.writer, b.object)
            || a.bytes.len() != b.bytes.len()
        {
            return Err(error(ErrorCode::Denied));
        }
        for (x, y) in a.bytes.iter().zip(b.bytes) {
            step(g, c, 2)?;
            if x != y {
                return Err(error(ErrorCode::Denied));
            }
        }
    }
    let (high_water, allocation_count, coverage) =
        crate::verification::verify_metadata(archive, g, c)?;
    let state_checked = crate::verification::verify_empty_state(archive, g, c)?;
    step(g, c, 1)?;
    Ok(BoundSnapshot {
        archive,
        high_water,
        allocation_count,
        coverage,
        state_checked,
    })
}

use samueldb_storage_api::{MediaTuple, ReopenedMaterialization};
/// Original observed bytes are borrowed; the source trait is deliberately not
/// a protected proof of provider identity, publication, live pin or authority.
pub(crate) fn reopened_members<'s, 'a>(
    source: &'s impl ReopenedMaterialization,
    media: MediaTuple,
    cut: B1Cut,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<ExpectedMember<'s>>>> {
    step(g, c, 1)?;
    if !media.valid() || source.media() != media || media.store != cut.store {
        return Err(error(ErrorCode::Denied));
    }
    source.recheck(g)?;
    let meta = source.store_meta_bytes().ok_or_else(unavailable)?;
    let current = source.current_descriptor_bytes().ok_or_else(unavailable)?;
    let raw = source.selected_manifest();
    let active = source.active_bytes();
    // Never truncate later WAL bytes to fabricate a clean captured B1 cut.
    if active.len() != 64 {
        return Err(unavailable());
    }
    let m = samueldb_checkpoint::parse_manifest(raw, g, c)?;
    let out = (|| {
        if m.store() != cut.store
            || m.generation() != cut.generation
            || m.position() != cut.position
            || m.catalog_epoch() != cut.catalog_epoch
            || m.policy_epoch() != cut.policy_epoch
            || m.payload_digest() != cut.manifest_digest
            || source.required_count() != m.objects().len()
        {
            return Err(error(ErrorCode::Denied));
        }
        let count = n(m.objects().len())?.checked_add(4).ok_or_else(shortage)?;
        let mut out = g.try_retained_vector(count)?;
        let checked = (|| {
            push(
                &mut out,
                ExpectedMember {
                    kind: 1,
                    writer: [0; 16],
                    object: 0,
                    bytes: meta,
                },
            )?;
            push(
                &mut out,
                ExpectedMember {
                    kind: 2,
                    writer: [0; 16],
                    object: 0,
                    bytes: current,
                },
            )?;
            push(
                &mut out,
                ExpectedMember {
                    kind: 3,
                    writer: m.identity().writer,
                    object: m.identity().object,
                    bytes: raw,
                },
            )?;
            for (i, object) in m.objects().iter().enumerate() {
                step(g, c, 1)?;
                let kind = match object.kind {
                    2 => 5,
                    4 => 4,
                    5 => 6,
                    _ => return Err(error(ErrorCode::Unsupported)),
                };
                let bytes = source.required_bytes(i).ok_or_else(unavailable)?;
                push(
                    &mut out,
                    ExpectedMember {
                        kind,
                        writer: object.pair.writer,
                        object: object.pair.object,
                        bytes,
                    },
                )?;
                let mut j = out.as_slice().len() - 1;
                while j > 3 {
                    step(g, c, 1)?;
                    let left = out.as_slice()[j - 1];
                    let right = out.as_slice()[j];
                    if (left.kind, left.writer, left.object)
                        < (right.kind, right.writer, right.object)
                    {
                        break;
                    }
                    out.as_mut_slice().swap(j - 1, j);
                    j -= 1;
                }
            }
            push(
                &mut out,
                ExpectedMember {
                    kind: 7,
                    writer: m.active().pair.writer,
                    object: m.active().pair.object,
                    bytes: active,
                },
            )?;
            source.recheck(g)?;
            if source.media() != media {
                return Err(error(ErrorCode::Denied));
            }
            step(g, c, 1)
        })();
        if let Err(e) = checked {
            out.release_checked()?;
            return Err(e);
        }
        Ok(out)
    })();
    m.release_checked()?;
    out
}

/// Bound observation of a detached archive against the exact original source
/// view, with independent expected media/cut. Rechecking never reopens a path.
pub struct ReopenedSnapshot<'s, 'b, 'a, S> {
    source: &'s S,
    media: MediaTuple,
    bound: BoundSnapshot<'s, 'b, 'a>,
}
impl<'s, 'b, 'a, S: ReopenedMaterialization> ReopenedSnapshot<'s, 'b, 'a, S> {
    /// The detached bound remains read-only fixture evidence; source freshness
    /// must be checked again immediately before another observation.
    pub fn bound(&self) -> &BoundSnapshot<'s, 'b, 'a> {
        &self.bound
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        compare_reopened_snapshot(
            self.bound.archive(),
            self.source,
            self.media,
            self.bound.archive().cut(),
            g,
            c,
        )
        .map(|_| ())
    }
}
pub fn compare_reopened_snapshot<'s, 'b, 'a, S: ReopenedMaterialization>(
    archive: &'s B1Archive<'b, 'a>,
    source: &'s S,
    expected_media: MediaTuple,
    expected_cut: B1Cut,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ReopenedSnapshot<'s, 'b, 'a, S>> {
    if archive.cut() != expected_cut {
        return Err(error(ErrorCode::Denied));
    }
    let members = reopened_members(source, expected_media, expected_cut, g, c)?;
    let verified = compare_snapshot(
        archive,
        SnapshotExpectation {
            cut: expected_cut,
            members: members.as_slice(),
        },
        g,
        c,
    );
    members.release_checked()?;
    let bound = verified?;
    if !bound.empty_state_checked() {
        return Err(error(ErrorCode::Unsupported));
    }
    source.recheck(g)?;
    if source.media() != expected_media {
        return Err(error(ErrorCode::Denied));
    }
    step(g, c, 1)?;
    Ok(ReopenedSnapshot {
        source,
        media: expected_media,
        bound,
    })
}

/// Independent expected selected metadata/state and exact physical coverage.
/// No positive authority is provided by these fixture inputs.
#[derive(Clone, Copy)]
pub struct TypedSnapshotExpectation {
    pub media: MediaTuple,
    pub cut: B1Cut,
    pub high_water: u128,
    pub coverage: samueldb_checkpoint::WalCoordinate,
}
/// Typed state observation retains the exact same owner proof and reopened source.
/// This is not an authorized read, receipt, or an installed root.
pub struct TypedReopenedSnapshot<'s, 'p, 'b, 'a, S> {
    source: &'s S,
    proof: &'p samueldb_checkpoint::MaterializedCutProof<'p, 'b, 'a>,
    archive: &'s B1Archive<'s, 'a>,
    expected: TypedSnapshotExpectation,
    facts: TypedB1Facts,
}
impl<'s, 'p, 'b, 'a, S: ReopenedMaterialization> TypedReopenedSnapshot<'s, 'p, 'b, 'a, S> {
    pub(crate) fn archive(&self) -> &'s B1Archive<'s, 'a> {
        self.archive
    }
    #[cfg(feature = "archive-typed-fixture")]
    pub(crate) fn proof(&self) -> &'p samueldb_checkpoint::MaterializedCutProof<'p, 'b, 'a> {
        self.proof
    }
    pub fn facts(&self) -> TypedB1Facts {
        self.facts
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<()> {
        let again =
            verify_reopened_typed_b1(self.archive, self.source, self.proof, self.expected, g, c)?;
        if again.facts != self.facts {
            return Err(invalid());
        }
        Ok(())
    }
}
pub fn verify_reopened_typed_b1<'s, 'p, 'b, 'a, S: ReopenedMaterialization>(
    archive: &'s B1Archive<'s, 'a>,
    source: &'s S,
    proof: &'p samueldb_checkpoint::MaterializedCutProof<'p, 'b, 'a>,
    expected: TypedSnapshotExpectation,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<TypedReopenedSnapshot<'s, 'p, 'b, 'a, S>> {
    proof.compare_reopened(source, expected.media, g, c)?;
    let members = reopened_members(source, expected.media, expected.cut, g, c)?;
    let verified = compare_snapshot(
        archive,
        SnapshotExpectation {
            cut: expected.cut,
            members: members.as_slice(),
        },
        g,
        c,
    );
    members.release_checked()?;
    let bound = verified?;
    if bound.high_water() != expected.high_water || bound.coverage() != Some(expected.coverage) {
        return Err(invalid());
    }
    let history = proof.verify_selected_mixed_history(g, c)?;
    let checked = crate::verification::typed_state(
        archive,
        &history,
        expected.high_water,
        expected.coverage,
        g,
        c,
    );
    history.release_checked()?;
    let facts = checked?;
    proof.compare_reopened(source, expected.media, g, c)?;
    step(g, c, 1)?;
    Ok(TypedReopenedSnapshot {
        source,
        proof,
        archive,
        expected,
        facts,
    })
}
