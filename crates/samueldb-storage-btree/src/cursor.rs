//! Verified same immutable tree point and ordered range traversal.
use crate::{invalid, live, Row, Tree};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub(crate) fn point<'a>(
    t: &Tree<'a>,
    key: u64,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<Option<u64>> {
    let mut p = t.pages.as_slice().len() - 1;
    loop {
        live(stop)?;
        let page = &t.pages.as_slice()[p];
        let mut low = 0;
        let mut high = page.count;
        while low < high {
            live(stop)?;
            g.consume_work(1)?;
            let mid = low + (high - low) / 2;
            if page.record(mid)?.0 <= key {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        if low == 0 {
            return Ok(None);
        }
        let (k, v) = page.record(low - 1)?;
        if !page.branch {
            return Ok((k == key).then_some(v));
        }
        p = usize::try_from(v).map_err(|_| invalid())?;
    }
}
pub(crate) fn scan<'a>(
    t: &Tree<'a>,
    lower: Option<u64>,
    upper: Option<u64>,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
    mut emit: impl FnMut(Row) -> Result<()>,
) -> Result<()> {
    if lower.zip(upper).is_some_and(|(l, u)| l > u) {
        return Err(invalid());
    }
    let mut first_leaf = 0;
    let mut first_slot = 0;
    if let Some(key) = lower {
        let mut p = t.pages.as_slice().len() - 1;
        loop {
            live(stop)?;
            let page = &t.pages.as_slice()[p];
            let mut low = 0;
            let mut high = page.count;
            while low < high {
                live(stop)?;
                g.consume_work(1)?;
                let mid = low + (high - low) / 2;
                let k = page.record(mid)?.0;
                if if page.branch { k <= key } else { k < key } {
                    low = mid + 1;
                } else {
                    high = mid;
                }
            }
            if !page.branch {
                first_leaf = p;
                first_slot = low;
                break;
            }
            p = usize::try_from(page.record(low.saturating_sub(1))?.1).map_err(|_| invalid())?;
        }
    }
    for (j, p) in t.pages.as_slice()[first_leaf..t.leaves].iter().enumerate() {
        live(stop)?;
        g.consume_work(1)?;
        let start = if j == 0 { first_slot } else { 0 };
        for i in start..p.count {
            live(stop)?;
            g.consume_work(1)?;
            let r = p.record(i)?;
            if lower.is_some_and(|l| r.0 < l) {
                continue;
            }
            if upper.is_some_and(|u| r.0 >= u) {
                return Ok(());
            }
            emit(r)?;
        }
    }
    Ok(())
}
