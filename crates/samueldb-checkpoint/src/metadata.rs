//! Exact mode3 manifest payload/order and structural F1 identity.
use crate::{invalid, n64, push, shortage, step, Cursor};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_storage_api::{
    structural_digest, verify_f1_frame, verify_f1_header, DigestPurpose, F1Header, FileKind,
};
use std::sync::atomic::AtomicBool;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct ObjectPair {
    pub writer: [u8; 16],
    pub object: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectDescriptor {
    pub pair: ObjectPair,
    pub kind: u16,
    pub length: u64,
    pub digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SealedEntry {
    pub descriptor: ObjectDescriptor,
    pub first: u64,
    pub last: u64,
    pub predecessor: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActiveDescriptor {
    pub pair: ObjectPair,
    pub first_ordinal: u64,
    pub predecessor: [u8; 32],
}
pub struct Manifest<'b, 'a> {
    identity: F1Header,
    raw: &'b [u8],
    payload: &'b [u8],
    store: [u8; 16],
    generation: u64,
    parent: [u8; 32],
    position: u64,
    catalog: u64,
    policy: u64,
    outcome: Option<ObjectPair>,
    objects: ChargedBuffer<'a, Vec<ObjectDescriptor>>,
    sealed: ChargedBuffer<'a, Vec<SealedEntry>>,
    active: ActiveDescriptor,
    digest: [u8; 32],
}
impl<'b, 'a> Manifest<'b, 'a> {
    pub(crate) fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.objects.same_ledger(g) && self.sealed.same_ledger(g)
    }
    pub fn identity(&self) -> F1Header {
        self.identity
    }
    pub fn bytes(&self) -> &'b [u8] {
        self.raw
    }
    pub fn payload(&self) -> &'b [u8] {
        self.payload
    }
    pub fn store(&self) -> [u8; 16] {
        self.store
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn parent_digest(&self) -> [u8; 32] {
        self.parent
    }
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn catalog_epoch(&self) -> u64 {
        self.catalog
    }
    pub fn policy_epoch(&self) -> u64 {
        self.policy
    }
    pub fn outcome_ref(&self) -> Option<ObjectPair> {
        self.outcome
    }
    pub fn objects(&self) -> &[ObjectDescriptor] {
        self.objects.as_slice()
    }
    pub fn sealed(&self) -> &[SealedEntry] {
        self.sealed.as_slice()
    }
    pub fn active(&self) -> ActiveDescriptor {
        self.active
    }
    pub fn payload_digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn release_checked(self) -> Result<()> {
        let a = self.objects.release_checked();
        let b = self.sealed.release_checked();
        a.and(b)
    }
}
pub(crate) fn read_pair(
    r: &mut Cursor<'_>,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<ObjectPair> {
    let pair = ObjectPair {
        writer: r.id(g, c)?,
        object: r.u64(g, c)?,
    };
    if pair.object == 0 {
        return Err(invalid());
    }
    Ok(pair)
}
fn object(
    r: &mut Cursor<'_>,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<ObjectDescriptor> {
    let x = ObjectDescriptor {
        pair: read_pair(r, g, c)?,
        kind: r.u16(g, c)?,
        length: r.u64(g, c)?,
        digest: r.array(g, c)?,
    };
    if !(2..=5).contains(&x.kind) || x.length < 64 {
        return Err(invalid());
    }
    Ok(x)
}
pub fn parse_manifest<'b, 'a>(
    bytes: &'b [u8],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Manifest<'b, 'a>> {
    g.check_input_bytes(n64(bytes.len())?)?;
    let identity = verify_f1_header(
        FileKind::Manifest,
        bytes.get(..64).ok_or_else(invalid)?,
        g,
        c,
    )?;
    let frame = verify_f1_frame(
        FileKind::Manifest,
        0,
        bytes.get(64..).ok_or_else(invalid)?,
        g,
        c,
    )?;
    let payload = frame.payload();
    let mut r = Cursor::new(payload);
    let store = r.id(g, c)?;
    let generation = r.u64(g, c)?;
    let parent = r.array(g, c)?;
    let position = r.u64(g, c)?;
    let catalog = r.u64(g, c)?;
    let policy = r.u64(g, c)?;
    let outcome = match r.u8(g, c)? {
        0 => None,
        1 => Some(read_pair(&mut r, g, c)?),
        _ => return Err(invalid()),
    };
    let count = r.u32(g, c)?;
    if u64::from(count) > n64(r.remaining() / 66)? {
        return Err(invalid());
    }
    let mut objects = g.try_retained_vector::<ObjectDescriptor>(u64::from(count))?;
    for _ in 0..count {
        let x = object(&mut r, g, c)?;
        if objects
            .as_slice()
            .last()
            .is_some_and(|old| (old.kind, old.pair) >= (x.kind, x.pair))
        {
            return Err(invalid());
        }
        for old in objects.as_slice() {
            step(g, c, 1)?;
            if old.pair == x.pair {
                return Err(invalid());
            }
        }
        push(&mut objects, x)?;
    }
    let count = r.u32(g, c)?;
    if u64::from(count) > n64(r.remaining() / 114)? {
        return Err(invalid());
    }
    let mut sealed = g.try_retained_vector::<SealedEntry>(u64::from(count))?;
    for _ in 0..count {
        let descriptor = object(&mut r, g, c)?;
        let first = r.u64(g, c)?;
        let last = r.u64(g, c)?;
        let predecessor = r.array(g, c)?;
        if descriptor.kind != 5 || (first == 0) != (last == 0) || last < first {
            return Err(invalid());
        }
        let mut matched = false;
        for obj in objects.as_slice() {
            step(g, c, 1)?;
            matched |= *obj == descriptor;
        }
        if !matched {
            return Err(invalid());
        }
        for prior in sealed.as_slice() {
            step(g, c, 1)?;
            if prior.descriptor.pair == descriptor.pair {
                return Err(invalid());
            }
        }
        if sealed
            .as_slice()
            .last()
            .is_some_and(|old| old.descriptor.digest != predecessor)
        {
            return Err(invalid());
        }
        push(
            &mut sealed,
            SealedEntry {
                descriptor,
                first,
                last,
                predecessor,
            },
        )?;
    }
    let active = ActiveDescriptor {
        pair: read_pair(&mut r, g, c)?,
        first_ordinal: r.u64(g, c)?,
        predecessor: r.array(g, c)?,
    };
    r.end()?;
    if active.pair
        == (ObjectPair {
            writer: identity.writer,
            object: identity.object,
        })
        || active.first_ordinal != 0
        || sealed
            .as_slice()
            .last()
            .is_some_and(|x| x.descriptor.digest != active.predecessor)
    {
        return Err(invalid());
    }
    let mut found_outcome = 0;
    let mut wal_count = 0_usize;
    for obj in objects.as_slice() {
        step(g, c, 1)?;
        if obj.pair == active.pair
            || obj.pair
                == (ObjectPair {
                    writer: identity.writer,
                    object: identity.object,
                })
        {
            return Err(invalid());
        }
        if obj.kind == 4 {
            if outcome != Some(obj.pair) {
                return Err(invalid());
            }
            found_outcome += 1;
        }
        if obj.kind == 5 {
            wal_count = wal_count.checked_add(1).ok_or_else(shortage)?;
        }
    }
    if found_outcome != usize::from(outcome.is_some()) || wal_count != sealed.as_slice().len() {
        return Err(invalid());
    }
    if generation == 0 {
        if parent != [0; 32]
            || position != 0
            || catalog != 0
            || outcome.is_some()
            || !objects.as_slice().is_empty()
            || active.predecessor != [0; 32]
        {
            return Err(invalid());
        }
    } else if parent == [0; 32] || outcome.is_none() {
        return Err(invalid());
    }
    let digest = structural_digest(
        DigestPurpose::Manifest,
        n64(payload.len())?,
        &[payload],
        g,
        c,
    )?;
    Ok(Manifest {
        identity,
        raw: bytes,
        payload,
        store,
        generation,
        parent,
        position,
        catalog,
        policy,
        outcome,
        objects,
        sealed,
        active,
        digest,
    })
}

/// Inert writer inputs; successful encoding is exact structure only and does
/// not certify the named objects/coverage or a live publication.
pub struct ManifestDraft<'r> {
    pub identity: ObjectPair,
    pub store: [u8; 16],
    pub generation: u64,
    pub parent_digest: [u8; 32],
    pub position: u64,
    pub catalog_epoch: u64,
    pub policy_epoch: u64,
    pub outcome: Option<ObjectPair>,
    pub objects: &'r [ObjectDescriptor],
    pub sealed: &'r [SealedEntry],
    pub active: ActiveDescriptor,
}
pub(crate) fn put_pair<'a>(
    w: &mut crate::ByteWriter<'a>,
    pair: ObjectPair,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<()> {
    w.write(&pair.writer, g, c)?;
    w.u64(pair.object, g, c)
}
fn put_descriptor<'a>(
    w: &mut crate::ByteWriter<'a>,
    x: ObjectDescriptor,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<()> {
    put_pair(w, x.pair, g, c)?;
    w.write(&x.kind.to_le_bytes(), g, c)?;
    w.u64(x.length, g, c)?;
    w.write(&x.digest, g, c)
}
/// Write the exact R160 F1 Manifest from ordered declared data, charging
/// complete payload and result, and independently reparse before return.
pub fn encode_manifest<'a>(
    d: ManifestDraft<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    use crate::{add_len, output_allowed, ByteWriter};
    use samueldb_storage_api::{encode_f1_frame, encode_f1_header};
    let object_count = u32::try_from(d.objects.len()).map_err(|_| invalid())?;
    let sealed_count = u32::try_from(d.sealed.len()).map_err(|_| invalid())?;
    let mut n = 153_u64;
    if d.outcome.is_some() {
        n = add_len(n, 24)?;
    }
    n = add_len(
        n,
        u64::from(object_count)
            .checked_mul(66)
            .ok_or_else(shortage)?,
    )?;
    n = add_len(
        n,
        u64::from(sealed_count)
            .checked_mul(114)
            .ok_or_else(shortage)?,
    )?;
    u32::try_from(n).map_err(|_| invalid())?;
    let total = add_len(n, 84)?;
    output_allowed(total, g)?;
    let mut payload = ByteWriter::new(n, g)?;
    payload.write(&d.store, g, c)?;
    payload.u64(d.generation, g, c)?;
    payload.write(&d.parent_digest, g, c)?;
    payload.u64(d.position, g, c)?;
    payload.u64(d.catalog_epoch, g, c)?;
    payload.u64(d.policy_epoch, g, c)?;
    if let Some(pair) = d.outcome {
        payload.write(&[1], g, c)?;
        put_pair(&mut payload, pair, g, c)?;
    } else {
        payload.write(&[0], g, c)?;
    }
    payload.u32(object_count, g, c)?;
    for x in d.objects {
        put_descriptor(&mut payload, *x, g, c)?;
    }
    payload.u32(sealed_count, g, c)?;
    for x in d.sealed {
        put_descriptor(&mut payload, x.descriptor, g, c)?;
        payload.u64(x.first, g, c)?;
        payload.u64(x.last, g, c)?;
        payload.write(&x.predecessor, g, c)?;
    }
    put_pair(&mut payload, d.active.pair, g, c)?;
    payload.u64(d.active.first_ordinal, g, c)?;
    payload.write(&d.active.predecessor, g, c)?;
    let payload = payload.finish()?;
    let header = encode_f1_header(
        F1Header {
            kind: FileKind::Manifest,
            writer: d.identity.writer,
            object: d.identity.object,
        },
        g,
        c,
    )?;
    let frame = encode_f1_frame(FileKind::Manifest, 1, 0, payload.as_slice(), g, c)?;
    let mut output = ByteWriter::new(total, g)?;
    output.write(&header, g, c)?;
    output.write(frame.as_slice(), g, c)?;
    frame.release_checked()?;
    payload.release_checked()?;
    let complete = output.finish()?;
    let verified = parse_manifest(complete.as_slice(), g, c)?;
    verified.release_checked()?;
    Ok(complete)
}
