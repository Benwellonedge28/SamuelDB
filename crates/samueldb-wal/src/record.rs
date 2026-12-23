//! Exact D1C-ID1 WAL payloads; not logical effects or authority.
use crate::{exhausted, invalid, n, step};
use core::sync::atomic::AtomicBool;
use samueldb_encoding::{verify_f1_frame, FileKind};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

pub type Id = [u8; 16];
pub type Digest = [u8; 32];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationKey<'p> {
    pub tenant: Id,
    pub kind: &'p str,
    pub client: Id,
    pub key: &'p [u8],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reservation<'p> {
    pub store: Id,
    pub tx: Id,
    pub object: Id,
    pub window: u64,
    pub key: OperationKey<'p>,
    pub digest: Digest,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Begin<'p> {
    pub tx: Id,
    pub snapshot: u64,
    pub catalog_epoch: u64,
    pub policy_epoch: u64,
    pub window: u64,
    pub digest: Digest,
    pub key: Option<OperationKey<'p>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mutation<'p> {
    pub tx: Id,
    pub object: Id,
    pub kind: u8,
    pub key: &'p [u8],
    pub old_position: Option<u64>,
    pub value_kind: u8,
    pub value: &'p [u8],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Intent<'p> {
    pub tx: Id,
    pub kind: u16,
    pub local_ordinal: u64,
    pub payload: &'p [u8],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Commit {
    pub tx: Id,
    pub position: u64,
    pub first: u64,
    pub last: u64,
    pub count: u32,
    pub digest: Digest,
    pub batch_digest: Digest,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Abort<'p> {
    pub tx: Id,
    pub window: u64,
    pub key: OperationKey<'p>,
    pub digest: Digest,
    pub reason: u8,
    pub trace: Option<&'p str>,
    pub begin: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct End {
    pub last_ordinal: u64,
    pub last_commit: u64,
    pub preceding_sealed_digest: Digest,
    pub prefix_digest: Digest,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record<'p> {
    Reservation(Reservation<'p>),
    Begin(Begin<'p>),
    Mutation(Mutation<'p>),
    Intent(Intent<'p>),
    Commit(Commit),
    Abort(Abort<'p>),
    End(End),
}
pub struct CheckedRecord<'p> {
    ordinal: u64,
    record: Record<'p>,
    raw: &'p [u8],
    offset: u64,
    end: u64,
}
impl<'p> CheckedRecord<'p> {
    pub fn ordinal(&self) -> u64 {
        self.ordinal
    }
    pub fn record(&self) -> Record<'p> {
        self.record
    }
    pub fn extent(&self) -> (u64, u64) {
        (self.offset, self.end)
    }
    pub fn payload(&self) -> &'p [u8] {
        &self.raw[16..self.raw.len() - 4]
    }
    pub fn raw(&self) -> &'p [u8] {
        self.raw
    }
}
pub(crate) fn equal_bytes(
    a: &[u8],
    b: &[u8],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<bool> {
    let work = n(a.len())?.checked_add(n(b.len())?).ok_or_else(exhausted)?;
    step(g, cancel, work)?;
    if a.len() != b.len() {
        return Ok(false);
    }
    let mut equal = true;
    for (x, y) in a.chunks(64).zip(b.chunks(64)) {
        crate::check_cancel(cancel)?;
        equal &= x == y;
    }
    Ok(equal)
}
pub(crate) fn same_key(
    a: OperationKey<'_>,
    b: OperationKey<'_>,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<bool> {
    let kind = equal_bytes(a.kind.as_bytes(), b.kind.as_bytes(), g, cancel)?;
    let key = equal_bytes(a.key, b.key, g, cancel)?;
    Ok(kind && key && a.tenant == b.tenant && a.client == b.client)
}
pub(crate) fn same_optional_key(
    a: Option<OperationKey<'_>>,
    b: Option<OperationKey<'_>>,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<bool> {
    match (a, b) {
        (Some(a), Some(b)) => same_key(a, b, g, cancel),
        (None, None) => Ok(true),
        _ => Ok(false),
    }
}
struct Cursor<'p> {
    data: &'p [u8],
}
impl<'p> Cursor<'p> {
    fn take(&mut self, len: usize) -> Result<&'p [u8]> {
        let (x, r) = self.data.split_at_checked(len).ok_or_else(invalid)?;
        self.data = r;
        Ok(x)
    }
    fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| invalid())
    }
    fn id(&mut self) -> Result<Id> {
        let id = self.fixed()?;
        if id == [0; 16] {
            return Err(invalid());
        }
        Ok(id)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.fixed::<1>()?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.fixed()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.fixed()?))
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.fixed()?))
    }
    fn lp(&mut self) -> Result<&'p [u8]> {
        let n = usize::try_from(self.u32()?).map_err(|_| exhausted())?;
        self.take(n)
    }
    fn optional<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<Option<T>> {
        match self.u8()? {
            0 => Ok(None),
            1 => f(self).map(Some),
            _ => Err(invalid()),
        }
    }
    fn empty(&self) -> bool {
        self.data.is_empty()
    }
}
// Borrow exact CV1 framing from Encoding. Typed logical value validation remains model owner.
fn atom<'p>(
    bytes: &'p [u8],
    expected: Option<u8>,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<&'p [u8]> {
    samueldb_encoding::verify_cv1_atom(bytes, expected, g, cancel)
}
/// Borrow exact CV1 Bytes payload from the admitted WAL record field.
/// Does not confer typed target identity or logical applicability.
pub fn decode_bytes_atom<'p>(
    bytes: &'p [u8],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<&'p [u8]> {
    atom(bytes, Some(7), g, cancel)
}
fn text<'p>(bytes: &'p [u8], g: &mut RequestGrant<'_>, cancel: &AtomicBool) -> Result<&'p str> {
    core::str::from_utf8(atom(bytes, Some(6), g, cancel)?).map_err(|_| invalid())
}
fn key<'p>(
    c: &mut Cursor<'p>,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<OperationKey<'p>> {
    let tenant = c.id()?;
    let kind = text(c.lp()?, g, cancel)?;
    let client = c.id()?;
    let key = atom(c.lp()?, Some(7), g, cancel)?;
    if kind.is_empty() || key.is_empty() {
        return Err(invalid());
    }
    Ok(OperationKey {
        tenant,
        kind,
        client,
        key,
    })
}
// Structural ChunkRef carrier only; actual chunk file membership, digest and
// reassembled typed CV1 validity remain independent storage/model evidence.
fn checked_chunk_ref(bytes: &[u8], g: &mut RequestGrant<'_>, cancel: &AtomicBool) -> Result<()> {
    let mut c = Cursor { data: bytes };
    let total = c.u64()?;
    let _digest = c.fixed::<32>()?;
    let count = c.u32()?;
    let extent = u64::from(count).checked_mul(28).ok_or_else(exhausted)?;
    if total == 0 || count == 0 || n(c.data.len())? != extent {
        return Err(invalid());
    }
    let original = c.data;
    let mut sum = 0u64;
    for i in 0..count {
        step(g, cancel, 1)?;
        let writer = c.id()?;
        let object = c.u64()?;
        let length = c.u32()?;
        if object == 0 || length == 0 {
            return Err(invalid());
        }
        let prefix = usize::try_from(u64::from(i).checked_mul(28).ok_or_else(exhausted)?)
            .map_err(|_| exhausted())?;
        for p in original[..prefix].chunks_exact(28) {
            step(g, cancel, 1)?;
            if p[..16] == writer && p[16..24] == object.to_le_bytes() {
                return Err(invalid());
            }
        }
        sum = sum.checked_add(u64::from(length)).ok_or_else(exhausted)?;
    }
    if sum != total || !c.empty() {
        return Err(invalid());
    }
    Ok(())
}
pub fn parse_reservation_body<'p>(
    bytes: &'p [u8],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<Reservation<'p>> {
    g.check_input_bytes(n(bytes.len())?)?;
    step(g, cancel, n(bytes.len())?)?;
    let mut c = Cursor { data: bytes };
    let res = Reservation {
        store: c.id()?,
        tx: c.id()?,
        object: c.id()?,
        window: c.u64()?,
        key: key(&mut c, g, cancel)?,
        digest: c.fixed()?,
    };
    if u128::from_be_bytes(res.object) < 2
        || res.window != 1
        || res.key.kind != "d1c.create"
        || !c.empty()
    {
        return Err(invalid());
    }
    crate::check_cancel(cancel)?;
    Ok(res)
}
pub fn parse_frame<'p>(
    bytes: &'p [u8],
    ordinal: u64,
    offset: u64,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<CheckedRecord<'p>> {
    let f = verify_f1_frame(FileKind::Wal, ordinal, bytes, g, cancel)?;
    step(g, cancel, n(f.payload().len())?)?;
    let mut c = Cursor { data: f.payload() };
    let record = match f.kind() {
        0x16 => {
            let res = parse_reservation_body(c.data, g, cancel)?;
            c.data = &[];
            Record::Reservation(res)
        }
        0x10 => {
            let begin = Begin {
                tx: c.id()?,
                snapshot: c.u64()?,
                catalog_epoch: c.u64()?,
                policy_epoch: c.u64()?,
                window: c.u64()?,
                digest: c.fixed()?,
                key: c.optional(|c| key(c, g, cancel))?,
            };
            if begin.catalog_epoch > begin.snapshot || (begin.key.is_some() != (begin.window != 0))
            {
                return Err(invalid());
            }
            Record::Begin(begin)
        }
        0x11 => {
            let m = Mutation {
                tx: c.id()?,
                object: c.id()?,
                kind: c.u8()?,
                key: c.lp()?,
                old_position: c.optional(Cursor::u64)?,
                value_kind: c.u8()?,
                value: c.lp()?,
            };
            atom(m.key, None, g, cancel)?;
            if m.old_position == Some(0) {
                return Err(invalid());
            }
            match (m.kind, m.value_kind) {
                (2, 0) if m.value.is_empty() => {}
                (1, 1) => {
                    atom(m.value, None, g, cancel)?;
                }
                (1, 2) => checked_chunk_ref(m.value, g, cancel)?,
                _ => return Err(invalid()),
            }
            Record::Mutation(m)
        }
        0x12 => {
            let i = Intent {
                tx: c.id()?,
                kind: c.u16()?,
                local_ordinal: c.u64()?,
                payload: c.lp()?,
            };
            if i.kind != 1 {
                return Err(invalid());
            }
            atom(i.payload, None, g, cancel)?;
            Record::Intent(i)
        }
        0x13 => {
            let x = Commit {
                tx: c.id()?,
                position: c.u64()?,
                first: c.u64()?,
                last: c.u64()?,
                count: c.u32()?,
                digest: c.fixed()?,
                batch_digest: c.fixed()?,
            };
            if x.position == 0
                || x.count == 0
                || x.last.checked_sub(x.first).and_then(|v| v.checked_add(1))
                    != Some(u64::from(x.count))
                || x.last.checked_add(1) != Some(ordinal)
            {
                return Err(invalid());
            }
            Record::Commit(x)
        }
        0x15 => {
            let tx = c.id()?;
            let tenant = c.id()?;
            let window = c.u64()?;
            let kind = text(c.lp()?, g, cancel)?;
            let client = c.id()?;
            let k = atom(c.lp()?, Some(7), g, cancel)?;
            let x = Abort {
                tx,
                window,
                key: OperationKey {
                    tenant,
                    kind,
                    client,
                    key: k,
                },
                digest: c.fixed()?,
                reason: c.u8()?,
                trace: c.optional(|c| text(c.lp()?, g, cancel))?,
                begin: c.optional(Cursor::u64)?,
            };
            if x.window == 0
                || kind.is_empty()
                || k.is_empty()
                || !matches!(x.reason, 1..=5)
                || x.begin.is_some_and(|o| o >= ordinal)
            {
                return Err(invalid());
            }
            Record::Abort(x)
        }
        0x14 => {
            let x = End {
                last_ordinal: c.u64()?,
                last_commit: c.u64()?,
                preceding_sealed_digest: c.fixed()?,
                prefix_digest: c.fixed()?,
            };
            if x.last_ordinal.checked_add(1) != Some(ordinal) {
                return Err(invalid());
            }
            Record::End(x)
        }
        _ => return Err(invalid()),
    };
    if !c.empty() {
        return Err(invalid());
    }
    crate::check_cancel(cancel)?;
    Ok(CheckedRecord {
        ordinal,
        record,
        raw: bytes,
        offset,
        end: offset.checked_add(n(bytes.len())?).ok_or_else(exhausted)?,
    })
}

#[cfg(all(test, feature = "d1c-id1"))]
#[path = "../../../fuzz/fuzz_targets/wal_replay.rs"]
mod wal_replay;
