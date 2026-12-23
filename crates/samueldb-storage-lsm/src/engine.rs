//! Snapshot-visible scalar point lookup on exact closed verified run inventory.
use crate::{denied, invalid, live, Effect, Filter, Manifest, Record};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub fn lookup<'a>(
    m: &Manifest<'_, 'a>,
    key: u64,
    horizon: u64,
    filters: Option<&[Filter<'_, 'a>]>,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<Option<u64>> {
    if horizon < m.scope.floor {
        return Err(denied());
    }
    m.check(g)?;
    if filters.is_some_and(|f| f.len() != m.runs.len()) {
        return Err(invalid());
    }
    let mut best: Option<Record> = None;
    for (i, r) in m.runs.iter().enumerate() {
        live(stop)?;
        if let Some(f) = filters {
            if !f[i].possible(r, key, g)? {
                continue;
            }
        }
        for index in 0..r.len() {
            live(stop)?;
            let row = r.at(index, g)?.ok_or_else(invalid)?;
            if row.key > key {
                break;
            }
            if row.key == key && row.version <= horizon {
                if best.is_some_and(|p| p.version == row.version && p != row) {
                    return Err(invalid());
                }
                if best.is_none_or(|p| p.version < row.version) {
                    best = Some(row);
                }
                break;
            }
        }
    }
    live(stop)?;
    Ok(best.and_then(|r| match r.effect {
        Effect::Put(v) => Some(v),
        Effect::Delete => None,
    }))
}
