//! Opaque exact original source spans reconstructed with no interpretation.
use crate::{
    invalid, n, push, shortage, step, unavailable, AtomicBool, ChargedBuffer, RequestGrant, Result,
    Source, SourceIdentity, SourceMode,
};
#[derive(Clone, Copy)]
pub struct MediaPart<'b> {
    pub start: u64,
    pub length: u64,
    pub bytes: &'b [u8],
}
pub struct StagedMedia<'s, 'a> {
    source: &'s Source<'a>,
    data: ChargedBuffer<'a, Vec<u8>>,
}
impl StagedMedia<'_, '_> {
    pub fn identity(&self) -> SourceIdentity {
        self.source.identity()
    }
    pub fn bytes(&self) -> &[u8] {
        self.data.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.data.release_checked()
    }
}
pub fn stage_media<'s, 'a>(
    source: &'s Source<'a>,
    expected: SourceIdentity,
    total: u64,
    parts: &[MediaPart<'_>],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<StagedMedia<'s, 'a>> {
    if !source.same_ledger(g)
        || source.identity() != expected
        || source.mode() != SourceMode::OpaqueMediaV1
        || n(source.bytes().len())? != total
    {
        return Err(unavailable());
    }
    let mut end = 0;
    for p in parts {
        step(g, c, 1)?;
        if p.start != end
            || p.length == 0
            || p.length > total - end
            || p.length != n(p.bytes.len())?
        {
            return Err(invalid());
        }
        end = end.checked_add(p.length).ok_or_else(shortage)?;
        let expected = source
            .bytes()
            .get(
                usize::try_from(p.start).map_err(|_| shortage())?
                    ..usize::try_from(end).map_err(|_| shortage())?,
            )
            .ok_or_else(invalid)?;
        step(g, c, p.length)?;
        if !core::ptr::eq(expected, p.bytes) || expected != p.bytes {
            return Err(unavailable());
        }
    }
    if end != total {
        return Err(unavailable());
    }
    let mut data = g.try_retained_vector(total)?;
    let result = (|| {
        for p in parts {
            for chunk in p.bytes.chunks(64) {
                step(g, c, n(chunk.len())?)?;
                for &b in chunk {
                    push(&mut data, b)?;
                }
            }
        }
        step(g, c, 0)
    })();
    if let Err(e) = result {
        data.release_checked()?;
        return Err(e);
    }
    Ok(StagedMedia { source, data })
}
