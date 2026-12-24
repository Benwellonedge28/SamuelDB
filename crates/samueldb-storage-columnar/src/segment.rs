//! Complete aligned immutable columnar candidate.
use crate::{column::Column, denied, encoding, invalid, live, n, Chunk};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub struct FieldInput<'a> {
    pub field: u64,
    pub values: &'a [Option<i128>],
}
pub struct FieldFrames<'a> {
    pub field: u64,
    pub frames: &'a [&'a [u8]],
}
pub struct Segment<'a> {
    pub(crate) generation: u64,
    pub(crate) rows: ChargedBuffer<'a, Vec<u64>>,
    pub(crate) columns: ChargedBuffer<'a, Vec<Column<'a>>>,
}
fn base<'a>(
    generation: u64,
    rows: &[u64],
    fields: &[u64],
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<Segment<'a>> {
    if generation == 0 || fields.is_empty() {
        return Err(invalid());
    }
    for (i, &field) in fields.iter().enumerate() {
        if field == 0 {
            return Err(invalid());
        }
        for p in &fields[..i] {
            g.consume_work(1)?;
            if *p == field {
                return Err(invalid());
            }
        }
    }
    let mut row_buffer = g.try_retained_vector(n(rows.len())?)?;
    for (i, &r) in rows.iter().enumerate() {
        live(stop)?;
        g.consume_work(1)?;
        if i > 0 && rows[i - 1] >= r {
            return Err(invalid());
        }
        row_buffer.try_push(r)?;
    }
    Ok(Segment {
        generation,
        rows: row_buffer,
        columns: g.try_retained_vector(n(fields.len())?)?,
    })
}
impl<'a> Segment<'a> {
    pub fn build(
        generation: u64,
        rows: &[u64],
        fields: &[u64],
        inputs: &[FieldInput<'_>],
        bound: usize,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        if inputs.len() != fields.len() {
            return Err(invalid());
        }
        let mut seg = base(generation, rows, fields, g, stop)?;
        let mut low = 0;
        let mut high = rows.len();
        while low < high {
            let middle = low + (high - low) / 2 + 1;
            if encoding::length(middle).is_ok_and(|v| v <= bound) {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        let max = low;
        if !rows.is_empty() && max == 0 {
            return Err(denied());
        }
        let count = if rows.is_empty() {
            0
        } else {
            rows.len() / max + usize::from(!rows.len().is_multiple_of(max))
        };
        for (input, &field) in inputs.iter().zip(fields) {
            if input.field != field || input.values.len() != rows.len() {
                return Err(invalid());
            }
            let mut chunks = g.try_retained_vector(n(count)?)?;
            let mut at = 0;
            while at < rows.len() {
                live(stop)?;
                let end = at + max.min(rows.len() - at);
                let chunk = Chunk::encode(
                    generation,
                    field,
                    at,
                    &rows[at..end],
                    &input.values[at..end],
                    bound,
                    g,
                    stop,
                )?;
                if let Err(c) = chunks.try_push_owned(chunk) {
                    c.release_checked()?;
                    return Err(denied());
                }
                at = end;
            }
            if let Err(c) = seg.columns.try_push_owned(Column { field, chunks }) {
                c.release_checked()?;
                return Err(denied());
            }
        }
        live(stop)?;
        Ok(seg)
    }
    pub fn from_frames(
        generation: u64,
        rows: &[u64],
        fields: &[u64],
        inputs: &[FieldFrames<'_>],
        bound: usize,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        if inputs.len() != fields.len() {
            return Err(invalid());
        }
        let mut seg = base(generation, rows, fields, g, stop)?;
        for (input, &field) in inputs.iter().zip(fields) {
            if input.field != field {
                return Err(invalid());
            }
            let c = Column::verify(generation, field, rows, input.frames, bound, g, stop)?;
            if let Err(c) = seg.columns.try_push_owned(c) {
                c.release_checked()?;
                return Err(denied());
            }
        }
        live(stop)?;
        Ok(seg)
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn rows(&self) -> &[u64] {
        self.rows.as_slice()
    }
    pub fn frame(&self, field: usize, chunk: usize, g: &RequestGrant<'a>) -> Result<Option<&[u8]>> {
        if !self.rows.same_ledger(g) {
            return Err(denied());
        }
        Ok(self
            .columns
            .as_slice()
            .get(field)
            .and_then(|c| c.chunks.as_slice().get(chunk))
            .map(Chunk::bytes))
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut result = Ok(());
        while let Some(c) = self.columns.swap_remove_owned(0) {
            result = result.and(c.release_checked());
        }
        result
            .and(self.columns.release_checked())
            .and(self.rows.release_checked())
    }
}
