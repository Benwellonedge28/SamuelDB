//! Exact checked complete row-major selected projection.
use crate::{denied, invalid, live, n, Segment};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub struct Projection<'a> {
    rows: ChargedBuffer<'a, Vec<u64>>,
    fields: ChargedBuffer<'a, Vec<u64>>,
    values: ChargedBuffer<'a, Vec<Option<i128>>>,
}
impl Projection<'_> {
    pub fn rows(&self) -> &[u64] {
        self.rows.as_slice()
    }
    pub fn fields(&self) -> &[u64] {
        self.fields.as_slice()
    }
    pub fn values(&self) -> &[Option<i128>] {
        self.values.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows
            .release_checked()
            .and(self.fields.release_checked())
            .and(self.values.release_checked())
    }
}
pub fn project<'a>(
    segment: &Segment<'a>,
    generation: u64,
    fields: &[u64],
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<Projection<'a>> {
    if !segment.rows.same_ledger(g) || segment.generation() != generation {
        return Err(denied());
    }
    if fields.is_empty() {
        return Err(invalid());
    }
    let mut cursors = g.try_retained_vector(n(fields.len())?)?;
    let mut selected = g.try_retained_vector(n(fields.len())?)?;
    for (i, &field) in fields.iter().enumerate() {
        live(stop)?;
        for prior in &fields[..i] {
            g.consume_work(1)?;
            if *prior == field {
                return Err(invalid());
            }
        }
        let mut index = None;
        for (j, c) in segment.columns.as_slice().iter().enumerate() {
            g.consume_work(1)?;
            if c.field == field {
                index = Some(j);
                break;
            }
        }
        selected.try_push(field)?;
        cursors.try_push((index.ok_or_else(invalid)?, 0usize))?;
    }
    let mut rows = g.try_retained_vector(n(segment.rows().len())?)?;
    let mut values = g.try_retained_vector(
        n(segment.rows().len())?
            .checked_mul(n(fields.len())?)
            .ok_or_else(invalid)?,
    )?;
    for (i, &row) in segment.rows().iter().enumerate() {
        live(stop)?;
        rows.try_push(row)?;
        for cursor in cursors.as_mut_slice() {
            live(stop)?;
            let chunks = segment.columns.as_slice()[cursor.0].chunks.as_slice();
            let mut c = chunks.get(cursor.1).ok_or_else(invalid)?;
            if i >= c.start + c.count {
                cursor.1 += 1;
                c = chunks.get(cursor.1).ok_or_else(invalid)?;
            }
            values.try_push(c.at(i - c.start, g)?)?;
        }
    }
    cursors.release_checked()?;
    live(stop)?;
    Ok(Projection {
        rows,
        fields: selected,
        values,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Chunk, FieldFrames, FieldInput};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn exact_projection_codec_and_coverage() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::InputBytes, 100000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let stop = AtomicBool::new(false);
        let rows = [10, 20, 30];
        let inputs = [
            FieldInput {
                field: 9,
                values: &[Some(0), None, Some(i128::MIN)],
            },
            FieldInput {
                field: 2,
                values: &[Some(-1), Some(7), Some(i128::MAX)],
            },
        ];
        let seg = Segment::build(1, &rows, &[9, 2], &inputs, 89, &mut g, &stop).unwrap();
        assert_eq!(seg.frame(0, 0, &g).unwrap().unwrap().len(), 89);
        assert_eq!(seg.frame(0, 1, &g).unwrap().unwrap().len(), 65);
        let r = project(&seg, 1, &[2, 9], &mut g, &stop).unwrap();
        assert_eq!(
            r.values(),
            &[
                Some(-1),
                Some(0),
                Some(7),
                None,
                Some(i128::MAX),
                Some(i128::MIN)
            ]
        );
        r.release_checked().unwrap();
        assert!(project(&seg, 2, &[2], &mut g, &stop).is_err());
        assert!(project(&seg, 1, &[8], &mut g, &stop).is_err());
        let frames1 = [
            seg.frame(0, 0, &g).unwrap().unwrap(),
            seg.frame(0, 1, &g).unwrap().unwrap(),
        ];
        let frames2 = [
            seg.frame(1, 0, &g).unwrap().unwrap(),
            seg.frame(1, 1, &g).unwrap().unwrap(),
        ];
        let restored = Segment::from_frames(
            1,
            &rows,
            &[9, 2],
            &[
                FieldFrames {
                    field: 9,
                    frames: &frames1,
                },
                FieldFrames {
                    field: 2,
                    frames: &frames2,
                },
            ],
            89,
            &mut g,
            &stop,
        )
        .unwrap();
        restored.release_checked().unwrap();
        assert!(Segment::from_frames(
            1,
            &rows,
            &[9, 2],
            &[
                FieldFrames {
                    field: 9,
                    frames: &frames1[..1]
                },
                FieldFrames {
                    field: 2,
                    frames: &frames2
                }
            ],
            89,
            &mut g,
            &stop
        )
        .is_err());
        assert!(Segment::build(1, &rows, &[9, 2], &inputs, 64, &mut g, &stop).is_err());
        let chunk = Chunk::encode(
            1,
            1,
            0,
            &[1, 2, 3, 4],
            &[Some(-1), None, Some(0), Some(9007199254740993)],
            200,
            &mut g,
            &stop,
        )
        .unwrap();
        assert_eq!(chunk.bytes()[72], 13);
        let mut wrong = chunk.bytes().to_vec();
        wrong[72] |= 128;
        assert!(Chunk::from_bytes(1, 1, 0, &[1, 2, 3, 4], &wrong, 200, &mut g, &stop).is_err());
        chunk.release_checked().unwrap();
        seg.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
