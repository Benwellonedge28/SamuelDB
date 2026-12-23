//! Complete independent reference generations and deterministic balanced rebuild.
use crate::{
    denied, invalid, live, n, node,
    page::{capacity, Page},
};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub type Row = (u64, u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Put(u64, u64),
    Delete(u64),
}
impl Edit {
    fn key(self) -> u64 {
        match self {
            Self::Put(k, _) | Self::Delete(k) => k,
        }
    }
}
pub struct Tree<'a> {
    pub(crate) generation: u64,
    pub(crate) bound: usize,
    pub(crate) pages: ChargedBuffer<'a, Vec<Page<'a>>>,
    pub(crate) leaves: usize,
}
fn groups(count: usize, k: usize) -> usize {
    count.div_ceil(k)
}
fn group_size(count: usize, g: usize, i: usize) -> usize {
    count / g + usize::from(i < count % g)
}
fn push<'a>(pages: &mut ChargedBuffer<'a, Vec<Page<'a>>>, p: Page<'a>) -> Result<()> {
    if let Err(p) = pages.try_push_owned(p) {
        p.bytes.release_checked()?;
        return Err(denied());
    }
    Ok(())
}
impl<'a> Tree<'a> {
    pub fn from_frames(
        generation: u64,
        bound: usize,
        frames: &[&[u8]],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let mut pages = g.try_retained_vector(n(frames.len())?)?;
        for (i, f) in frames.iter().enumerate() {
            let p = Page::read(generation, n(i)?, f, bound, g, stop)?;
            push(&mut pages, p)?;
        }
        let leaves = node::verify(pages.as_slice(), g, stop)?;
        live(stop)?;
        Ok(Self {
            generation,
            bound,
            pages,
            leaves,
        })
    }
    pub fn build(
        generation: u64,
        bound: usize,
        rows: &[Row],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let k = capacity(bound)?;
        if generation == 0 {
            return Err(invalid());
        }
        for (i, r) in rows.iter().enumerate() {
            live(stop)?;
            g.consume_work(1)?;
            if i > 0 && rows[i - 1].0 >= r.0 {
                return Err(invalid());
            }
        }
        let first = groups(rows.len(), k).max(1);
        let mut total = first;
        let mut level = first;
        while level > 1 {
            level = groups(level, k);
            total = total.checked_add(level).ok_or_else(invalid)?;
        }
        let mut pages = g.try_retained_vector(n(total)?)?;
        let mut at = 0;
        for i in 0..first {
            let size = group_size(rows.len(), first, i);
            let p = Page::encode(generation, n(i)?, false, size, bound, g, stop, |j| {
                Ok(rows[at + j])
            })?;
            push(&mut pages, p)?;
            at += size;
        }
        let mut level_start = 0;
        let mut count = first;
        while count > 1 {
            let next = groups(count, k);
            let new_start = pages.as_slice().len();
            let mut child = level_start;
            for i in 0..next {
                let size = group_size(count, next, i);
                let p = Page::encode(
                    generation,
                    n(new_start + i)?,
                    true,
                    size,
                    bound,
                    g,
                    stop,
                    |j| {
                        let ord = child + j;
                        Ok((pages.as_slice()[ord].record(0)?.0, n(ord)?))
                    },
                )?;
                push(&mut pages, p)?;
                child += size;
            }
            level_start = new_start;
            count = next;
        }
        let leaves = node::verify(pages.as_slice(), g, stop)?;
        live(stop)?;
        Ok(Self {
            generation,
            bound,
            pages,
            leaves,
        })
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn frame(&self, ordinal: usize, g: &RequestGrant<'a>) -> Result<Option<&[u8]>> {
        self.check(g)?;
        Ok(self
            .pages
            .as_slice()
            .get(ordinal)
            .map(|p| p.bytes.as_slice()))
    }
    pub fn page_count(&self) -> usize {
        self.pages.as_slice().len()
    }
    pub(crate) fn check(&self, g: &RequestGrant<'a>) -> Result<()> {
        if !self.pages.same_ledger(g) {
            Err(denied())
        } else {
            Ok(())
        }
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut result = Ok(());
        while let Some(p) = self.pages.swap_remove_owned(0) {
            result = result.and(p.bytes.release_checked());
        }
        result.and(self.pages.release_checked())
    }
}
pub(crate) fn merge<'a>(
    old: &Tree<'a>,
    edits: &[Edit],
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
    mut emit: impl FnMut(Row) -> Result<()>,
) -> Result<()> {
    let mut p = 0;
    let mut s = 0;
    let mut e = 0;
    loop {
        live(stop)?;
        g.consume_work(1)?;
        while p < old.leaves && s == old.pages.as_slice()[p].count {
            p += 1;
            s = 0;
        }
        let row = if p < old.leaves {
            Some(old.pages.as_slice()[p].record(s)?)
        } else {
            None
        };
        match (row, edits.get(e).copied()) {
            (None, None) => break,
            (Some(r), None) => {
                emit(r)?;
                s += 1;
            }
            (None, Some(ed)) => {
                if let Edit::Put(k, v) = ed {
                    emit((k, v))?;
                }
                e += 1;
            }
            (Some(r), Some(ed)) => match r.0.cmp(&ed.key()) {
                core::cmp::Ordering::Less => {
                    emit(r)?;
                    s += 1;
                }
                core::cmp::Ordering::Greater => {
                    if let Edit::Put(k, v) = ed {
                        emit((k, v))?;
                    }
                    e += 1;
                }
                core::cmp::Ordering::Equal => {
                    if let Edit::Put(k, v) = ed {
                        emit((k, v))?;
                    }
                    e += 1;
                    s += 1;
                }
            },
        }
    }
    Ok(())
}
pub(crate) fn validate_edits(
    edits: &[Edit],
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<()> {
    for (i, &e) in edits.iter().enumerate() {
        live(stop)?;
        g.consume_work(1)?;
        if i > 0 && edits[i - 1].key() >= e.key() {
            return Err(invalid());
        }
    }
    Ok(())
}
