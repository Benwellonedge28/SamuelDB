//! Exact field interval and row identity closure.
use crate::{denied, invalid, live, n, Chunk};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub(crate) struct Column<'a> {
    pub(crate) field: u64,
    pub(crate) chunks: ChargedBuffer<'a, Vec<Chunk<'a>>>,
}
impl<'a> Column<'a> {
    pub(crate) fn verify(
        generation: u64,
        field: u64,
        rows: &[u64],
        frames: &[&[u8]],
        bound: usize,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let mut chunks = g.try_retained_vector(n(frames.len())?)?;
        let mut p = 0usize;
        for frame in frames {
            live(stop)?;
            if frame.len() < 40 {
                return Err(invalid());
            }
            let count = usize::try_from(u64::from_be_bytes(
                frame[32..40].try_into().map_err(|_| invalid())?,
            ))
            .map_err(|_| invalid())?;
            let end = p.checked_add(count).ok_or_else(invalid)?;
            let chunk = Chunk::from_bytes(
                generation,
                field,
                p,
                rows.get(p..end).ok_or_else(invalid)?,
                frame,
                bound,
                g,
                stop,
            )?;
            if let Err(chunk) = chunks.try_push_owned(chunk) {
                chunk.release_checked()?;
                return Err(denied());
            }
            p = end;
        }
        if p != rows.len() {
            return Err(invalid());
        }
        Ok(Self { field, chunks })
    }
    pub(crate) fn release_checked(mut self) -> Result<()> {
        let mut result = Ok(());
        while let Some(c) = self.chunks.swap_remove_owned(0) {
            result = result.and(c.release_checked());
        }
        result.and(self.chunks.release_checked())
    }
}
