//! Canonical private BTV1 frames. No unchecked/public page structure.
use crate::{denied, invalid, live, n};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub(crate) struct Page<'a> {
    pub(crate) branch: bool,
    pub(crate) count: usize,
    pub(crate) bytes: ChargedBuffer<'a, Vec<u8>>,
}
pub(crate) fn capacity(bound: usize) -> Result<usize> {
    let k = bound.checked_sub(32).ok_or_else(invalid)? / 16;
    if k < 3 {
        return Err(invalid());
    }
    Ok(k)
}
fn be(b: &[u8]) -> Result<u64> {
    Ok(u64::from_be_bytes(b.try_into().map_err(|_| invalid())?))
}
fn validate(
    generation: u64,
    ordinal: u64,
    b: &[u8],
    bound: usize,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<(bool, usize)> {
    let k = capacity(bound)?;
    live(stop)?;
    if generation == 0
        || b.len() < 32
        || b.len() > bound
        || &b[..4] != b"BTV1"
        || b[5..8] != [0; 3]
        || be(&b[8..16])? != generation
        || be(&b[16..24])? != ordinal
    {
        return Err(invalid());
    }
    let branch = match b[4] {
        0 => false,
        1 => true,
        _ => return Err(invalid()),
    };
    let count = usize::try_from(be(&b[24..32])?).map_err(|_| invalid())?;
    if count > k
        || (branch && count < 2)
        || count.checked_mul(16).and_then(|x| x.checked_add(32)) != Some(b.len())
    {
        return Err(invalid());
    }
    let mut previous = None;
    for r in b[32..].chunks_exact(16) {
        live(stop)?;
        g.consume_work(1)?;
        let key = be(&r[..8])?;
        if previous.is_some_and(|p| p >= key) {
            return Err(invalid());
        }
        previous = Some(key);
    }
    Ok((branch, count))
}
impl<'a> Page<'a> {
    pub(crate) fn read(
        generation: u64,
        ordinal: u64,
        source: &[u8],
        bound: usize,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let (branch, count) = validate(generation, ordinal, source, bound, g, stop)?;
        g.check_input_bytes(n(source.len())?)?;
        let mut bytes = g.try_retained_vector(n(source.len())?)?;
        for &b in source {
            live(stop)?;
            g.consume_work(1)?;
            bytes.try_push(b)?;
        }
        Ok(Self {
            branch,
            count,
            bytes,
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn encode(
        generation: u64,
        ordinal: u64,
        branch: bool,
        count: usize,
        bound: usize,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
        mut record: impl FnMut(usize) -> Result<(u64, u64)>,
    ) -> Result<Self> {
        let size = n(count)?
            .checked_mul(16)
            .and_then(|x| x.checked_add(32))
            .ok_or_else(invalid)?;
        let mut bytes = g.try_retained_vector(size)?;
        for b in *b"BTV1" {
            bytes.try_push(b)?;
        }
        for b in [u8::from(branch), 0, 0, 0] {
            bytes.try_push(b)?;
        }
        for v in [generation, ordinal, n(count)?] {
            for b in v.to_be_bytes() {
                bytes.try_push(b)?;
            }
        }
        for i in 0..count {
            live(stop)?;
            g.consume_work(1)?;
            let (a, b) = record(i)?;
            for x in [a, b] {
                for b in x.to_be_bytes() {
                    bytes.try_push(b)?;
                }
            }
        }
        let (branch, count) = validate(generation, ordinal, bytes.as_slice(), bound, g, stop)?;
        Ok(Self {
            branch,
            count,
            bytes,
        })
    }
    pub(crate) fn record(&self, i: usize) -> Result<(u64, u64)> {
        if i >= self.count {
            return Err(denied());
        }
        let a = 32 + i * 16;
        Ok((
            be(&self.bytes.as_slice()[a..a + 8])?,
            be(&self.bytes.as_slice()[a + 8..a + 16])?,
        ))
    }
}
