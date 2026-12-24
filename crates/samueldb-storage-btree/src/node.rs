//! Bottom-up complete balanced tree topology proof, no recursion.
use crate::{invalid, live, n, page::Page};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
struct Meta {
    incoming: u8,
    min: Option<u64>,
    max: Option<u64>,
    depth: u64,
    first: usize,
    end: usize,
}
pub(crate) fn verify<'a>(
    pages: &[Page<'a>],
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<usize> {
    if pages.is_empty() {
        return Err(invalid());
    }
    let mut meta = g.try_retained_vector(n(pages.len())?)?;
    let mut leaves = 0;
    let mut previous = None;
    let mut branch = false;
    for (i, p) in pages.iter().enumerate() {
        live(stop)?;
        g.consume_work(1)?;
        if !p.branch {
            if branch || p.count == 0 && pages.len() != 1 {
                return Err(invalid());
            }
            let min = if p.count == 0 {
                None
            } else {
                Some(p.record(0)?.0)
            };
            let max = if p.count == 0 {
                None
            } else {
                Some(p.record(p.count - 1)?.0)
            };
            if previous.zip(min).is_some_and(|(p, m)| p >= m) {
                return Err(invalid());
            }
            previous = max;
            leaves += 1;
            meta.try_push(Meta {
                incoming: 0,
                min,
                max,
                depth: 0,
                first: i,
                end: i + 1,
            })?;
        } else {
            branch = true;
            let mut combined: Option<Meta> = None;
            for j in 0..p.count {
                live(stop)?;
                g.consume_work(1)?;
                let (key, child) = p.record(j)?;
                let child = usize::try_from(child).map_err(|_| invalid())?;
                let c = meta.as_mut_slice().get_mut(child).ok_or_else(invalid)?;
                if c.incoming != 0 || c.min != Some(key) || c.max.is_none() {
                    return Err(invalid());
                }
                c.incoming = 1;
                if let Some(m) = combined.as_mut() {
                    if m.depth != c.depth || m.end != c.first || m.max >= c.min {
                        return Err(invalid());
                    }
                    m.max = c.max;
                    m.end = c.end;
                } else {
                    combined = Some(Meta { incoming: 0, ..*c });
                }
            }
            let mut m = combined.ok_or_else(invalid)?;
            m.depth = m.depth.checked_add(1).ok_or_else(invalid)?;
            meta.try_push(m)?;
        }
    }
    let root = *meta.as_slice().last().ok_or_else(invalid)?;
    if root.first != 0
        || root.end != leaves
        || root.incoming != 0
        || meta.as_slice()[..pages.len() - 1]
            .iter()
            .any(|m| m.incoming != 1)
    {
        return Err(invalid());
    }
    meta.release_checked()?;
    Ok(leaves)
}
