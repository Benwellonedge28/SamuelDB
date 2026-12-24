//! Exact finite k-way coalescing and retained-floor compaction.
use crate::{denied, invalid, live, n, Manifest, Record, Run};
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub(crate) fn merge<'a>(
    m: &Manifest<'_, 'a>,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
    mut emit: impl FnMut(Record, &mut RequestGrant<'a>) -> Result<()>,
) -> Result<()> {
    let mut cursor = g.try_retained_vector(n(m.runs.len())?)?;
    for _ in m.runs {
        cursor.try_push(0usize)?;
    }
    loop {
        live(stop)?;
        let mut best: Option<Record> = None;
        for (i, r) in m.runs.iter().enumerate() {
            if let Some(h) = r.at(cursor.as_slice()[i], g)? {
                if best.is_none_or(|p| h.cmp(p) == Ordering::Less) {
                    best = Some(h);
                }
            }
        }
        let Some(best) = best else {
            break;
        };
        for (i, r) in m.runs.iter().enumerate() {
            if let Some(h) = r.at(cursor.as_slice()[i], g)? {
                if h.cmp(best) == Ordering::Equal {
                    if h != best {
                        return Err(invalid());
                    }
                    cursor.as_mut_slice()[i] += 1;
                }
            }
        }
        emit(best, g)?;
    }
    cursor.release_checked()
}
fn retained<'a>(
    m: &Manifest<'_, 'a>,
    floor: u64,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
    mut emit: impl FnMut(Record, &mut RequestGrant<'a>) -> Result<()>,
) -> Result<()> {
    let mut key = None;
    let mut predecessor = false;
    merge(m, g, stop, |r, g| {
        if key != Some(r.key) {
            key = Some(r.key);
            predecessor = false;
        }
        if r.version >= floor || !predecessor {
            if r.version < floor {
                predecessor = true;
            }
            emit(r, g)?;
        }
        Ok(())
    })
}
pub fn compact<'a>(
    m: &Manifest<'_, 'a>,
    generation: u64,
    floor: u64,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<Run<'a>> {
    if generation <= m.scope.generation || floor < m.scope.floor {
        return Err(denied());
    }
    m.check(g)?;
    let mut count = 0u64;
    retained(m, floor, g, stop, |_, _| {
        count = count.checked_add(1).ok_or_else(invalid)?;
        Ok(())
    })?;
    let mut records = g.try_retained_vector(count)?;
    retained(m, floor, g, stop, |r, g| {
        g.consume_work(1)?;
        records.try_push(r)
    })?;
    if n(records.as_slice().len())? != count {
        return Err(invalid());
    }
    let mut result = Run::encode(generation, 0, records.as_slice(), g, stop)?;
    records.release_checked()?;
    result.minimum_floor = floor;
    live(stop)?;
    Ok(result)
}
#[cfg(test)]
#[path = "../../../tests/integration/storage_reorganization_and_repair.rs"]
mod storage_reorganization_and_repair;
