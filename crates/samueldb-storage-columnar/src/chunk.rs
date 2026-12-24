//! Private CLV1 chunk canonical frame and exact independent row proof.
use crate::{denied, encoding, invalid, live, n};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub struct Chunk<'a> {
    pub(crate) start: usize,
    pub(crate) count: usize,
    bytes: ChargedBuffer<'a, Vec<u8>>,
}
fn be(b: &[u8]) -> Result<u64> {
    Ok(u64::from_be_bytes(b.try_into().map_err(|_| invalid())?))
}
fn validate(
    generation: u64,
    field: u64,
    start: usize,
    rows: &[u64],
    frame: &[u8],
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<()> {
    live(stop)?;
    if generation == 0
        || field == 0
        || rows.is_empty()
        || frame.len() != encoding::length(rows.len())?
        || &frame[..4] != b"CLV1"
        || frame[4..8] != [1, 0, 0, 0]
        || be(&frame[8..16])? != generation
        || be(&frame[16..24])? != field
        || be(&frame[24..32])? != n(start)?
        || be(&frame[32..40])? != n(rows.len())?
    {
        return Err(invalid());
    }
    let at = 40 + rows.len() * 8;
    let split = at + encoding::bitmap_len(rows.len());
    let bitmap = &frame[at..split];
    encoding::check_bitmap(bitmap, rows.len())?;
    for (i, &row) in rows.iter().enumerate() {
        live(stop)?;
        g.consume_work(1)?;
        if (i > 0 && rows[i - 1] >= row) || be(&frame[40 + i * 8..48 + i * 8])? != row {
            return Err(invalid());
        }
        encoding::value(bitmap, &frame[split..], i)?;
    }
    Ok(())
}
impl<'a> Chunk<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn from_bytes(
        generation: u64,
        field: u64,
        start: usize,
        rows: &[u64],
        frame: &[u8],
        bound: usize,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        if frame.len() > bound {
            return Err(denied());
        }
        validate(generation, field, start, rows, frame, g, stop)?;
        g.check_input_bytes(n(frame.len())?)?;
        let mut bytes = g.try_retained_vector(n(frame.len())?)?;
        for &b in frame {
            live(stop)?;
            g.consume_work(1)?;
            bytes.try_push(b)?;
        }
        Ok(Self {
            start,
            count: rows.len(),
            bytes,
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub fn encode(
        generation: u64,
        field: u64,
        start: usize,
        rows: &[u64],
        values: &[Option<i128>],
        bound: usize,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        if rows.len() != values.len() || rows.is_empty() {
            return Err(invalid());
        }
        let size = encoding::length(rows.len())?;
        if size > bound {
            return Err(denied());
        }
        let mut bytes = g.try_retained_vector(n(size)?)?;
        for b in *b"CLV1" {
            bytes.try_push(b)?;
        }
        for b in [1, 0, 0, 0] {
            bytes.try_push(b)?;
        }
        for x in [generation, field, n(start)?, n(rows.len())?] {
            for b in x.to_be_bytes() {
                bytes.try_push(b)?;
            }
        }
        for &r in rows {
            live(stop)?;
            g.consume_work(1)?;
            for b in r.to_be_bytes() {
                bytes.try_push(b)?;
            }
        }
        for group in values.chunks(8) {
            let mut byte = 0;
            for (i, v) in group.iter().enumerate() {
                if v.is_some() {
                    byte |= 1 << i;
                }
            }
            bytes.try_push(byte)?;
        }
        for v in values {
            live(stop)?;
            g.consume_work(1)?;
            for b in v.unwrap_or(0).to_be_bytes() {
                bytes.try_push(b)?;
            }
        }
        validate(generation, field, start, rows, bytes.as_slice(), g, stop)?;
        Ok(Self {
            start,
            count: rows.len(),
            bytes,
        })
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub(crate) fn at(&self, i: usize, g: &mut RequestGrant<'a>) -> Result<Option<i128>> {
        if !self.bytes.same_ledger(g) || i >= self.count {
            return Err(denied());
        }
        g.consume_work(1)?;
        let at = 40 + self.count * 8;
        let split = at + encoding::bitmap_len(self.count);
        encoding::value(&self.bytes()[at..split], &self.bytes()[split..], i)
    }
    pub fn release_checked(self) -> Result<()> {
        self.bytes.release_checked()
    }
}
