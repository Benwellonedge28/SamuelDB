//! Exact canonical LSV1 sealed frame, borrowed record decoding.
use crate::{denied, invalid, live, n, Effect, Record};
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub struct Run<'a> {
    generation: u64,
    ordinal: u64,
    count: usize,
    pub(crate) minimum_floor: u64,
    bytes: ChargedBuffer<'a, Vec<u8>>,
}
fn be(b: &[u8]) -> Result<u64> {
    Ok(u64::from_be_bytes(b.try_into().map_err(|_| invalid())?))
}
fn decode(b: &[u8]) -> Result<Record> {
    if b.len() != 32 || b[17..24] != [0; 7] {
        return Err(invalid());
    }
    let key = be(&b[..8])?;
    let version = be(&b[8..16])?;
    let value = be(&b[24..])?;
    if version == 0 {
        return Err(invalid());
    }
    let effect = match b[16] {
        0 if value == 0 => Effect::Delete,
        1 => Effect::Put(value),
        _ => return Err(invalid()),
    };
    Ok(Record {
        key,
        version,
        effect,
    })
}
fn validate(
    generation: u64,
    ordinal: u64,
    b: &[u8],
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<usize> {
    live(stop)?;
    if generation == 0
        || b.len() < 32
        || &b[..4] != b"LSV1"
        || b[4..8] != [0; 4]
        || be(&b[8..16])? != generation
        || be(&b[16..24])? != ordinal
    {
        return Err(invalid());
    }
    let count = usize::try_from(be(&b[24..32])?).map_err(|_| invalid())?;
    if count.checked_mul(32).and_then(|v| v.checked_add(32)) != Some(b.len()) {
        return Err(invalid());
    }
    let mut previous: Option<Record> = None;
    for raw in b[32..].chunks_exact(32) {
        live(stop)?;
        g.consume_work(1)?;
        let r = decode(raw)?;
        if previous.is_some_and(|p| p.cmp(r) != Ordering::Less) {
            return Err(invalid());
        }
        previous = Some(r);
    }
    Ok(count)
}
impl<'a> Run<'a> {
    pub fn from_bytes(
        generation: u64,
        ordinal: u64,
        source: &[u8],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let count = validate(generation, ordinal, source, g, stop)?;
        g.check_input_bytes(n(source.len())?)?;
        let mut bytes = g.try_retained_vector(n(source.len())?)?;
        for &b in source {
            g.consume_work(1)?;
            live(stop)?;
            bytes.try_push(b)?;
        }
        live(stop)?;
        Ok(Self {
            generation,
            ordinal,
            count,
            minimum_floor: 0,
            bytes,
        })
    }
    pub fn encode(
        generation: u64,
        ordinal: u64,
        rows: &[Record],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let length = n(rows.len())?
            .checked_mul(32)
            .and_then(|x| x.checked_add(32))
            .ok_or_else(invalid)?;
        let mut bytes = g.try_retained_vector(length)?;
        for b in [*b"LSV1", [0; 4]].into_iter().flatten() {
            bytes.try_push(b)?;
        }
        for x in [generation, ordinal, n(rows.len())?] {
            for b in x.to_be_bytes() {
                bytes.try_push(b)?;
            }
        }
        for &r in rows {
            live(stop)?;
            g.consume_work(1)?;
            for x in [r.key, r.version] {
                for b in x.to_be_bytes() {
                    bytes.try_push(b)?;
                }
            }
            let (kind, value) = match r.effect {
                Effect::Delete => (0, 0),
                Effect::Put(v) => (1, v),
            };
            bytes.try_push(kind)?;
            for b in [0; 7] {
                bytes.try_push(b)?;
            }
            for b in value.to_be_bytes() {
                bytes.try_push(b)?;
            }
        }
        let count = validate(generation, ordinal, bytes.as_slice(), g, stop)?;
        Ok(Self {
            generation,
            ordinal,
            count,
            minimum_floor: 0,
            bytes,
        })
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    pub const fn ordinal(&self) -> u64 {
        self.ordinal
    }
    pub const fn len(&self) -> usize {
        self.count
    }
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }
    pub(crate) fn check(&self, g: &RequestGrant<'a>) -> Result<()> {
        if !self.bytes.same_ledger(g) {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub(crate) fn at(&self, i: usize, g: &mut RequestGrant<'a>) -> Result<Option<Record>> {
        self.check(g)?;
        g.consume_work(1)?;
        if i >= self.count {
            return Ok(None);
        }
        let start = 32 + 32 * i;
        Ok(Some(decode(&self.bytes()[start..start + 32])?))
    }
    pub fn release_checked(self) -> Result<()> {
        self.bytes.release_checked()
    }
}
