//! Private candidate composition and complete copied scalar results.
use crate::{cursor, denied, invalid, live, n, tree, Edit, Row, Tree};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub struct RangeResult<'a>(ChargedBuffer<'a, Vec<Row>>);
impl RangeResult<'_> {
    pub fn rows(&self) -> &[Row] {
        self.0.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.0.release_checked()
    }
}
pub fn point<'a>(
    t: &Tree<'a>,
    generation: u64,
    key: u64,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<Option<u64>> {
    t.check(g)?;
    if t.generation() != generation {
        return Err(denied());
    }
    let result = cursor::point(t, key, g, stop)?;
    live(stop)?;
    Ok(result)
}
pub fn range<'a>(
    t: &Tree<'a>,
    generation: u64,
    lower: Option<u64>,
    upper: Option<u64>,
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<RangeResult<'a>> {
    t.check(g)?;
    if t.generation() != generation {
        return Err(denied());
    }
    let mut count = 0u64;
    cursor::scan(t, lower, upper, g, stop, |_| {
        count = count.checked_add(1).ok_or_else(invalid)?;
        Ok(())
    })?;
    let mut rows = g.try_retained_vector(count)?;
    cursor::scan(t, lower, upper, g, stop, |r| rows.try_push(r))?;
    if n(rows.as_slice().len())? != count {
        return Err(invalid());
    }
    live(stop)?;
    Ok(RangeResult(rows))
}
pub fn prepare<'a>(
    old: &Tree<'a>,
    expected: u64,
    next: u64,
    edits: &[Edit],
    g: &mut RequestGrant<'a>,
    stop: &AtomicBool,
) -> Result<Tree<'a>> {
    old.check(g)?;
    if old.generation() != expected || next <= expected {
        return Err(denied());
    }
    tree::validate_edits(edits, g, stop)?;
    let mut count = 0u64;
    tree::merge(old, edits, g, stop, |_| {
        count = count.checked_add(1).ok_or_else(invalid)?;
        Ok(())
    })?;
    let mut rows = g.try_retained_vector(count)?;
    tree::merge(old, edits, g, stop, |r| rows.try_push(r))?;
    if n(rows.as_slice().len())? != count {
        return Err(invalid());
    }
    let result = Tree::build(next, old.bound, rows.as_slice(), g, stop)?;
    rows.release_checked()?;
    live(stop)?;
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn immutable_balanced_edit_range_and_bad_frames() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000000)
            .with(Dimension::RetainedBytes, 1000000)
            .with(Dimension::WorkUnits, 1000000)
            .with(Dimension::InputBytes, 1000000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let stop = AtomicBool::new(false);
        let old = Tree::build(1, 80, &[(1, 10), (3, 30), (5, 50)], &mut g, &stop).unwrap();
        let new = prepare(
            &old,
            1,
            2,
            &[
                Edit::Put(2, 20),
                Edit::Delete(3),
                Edit::Put(5, 55),
                Edit::Put(6, 60),
            ],
            &mut g,
            &stop,
        )
        .unwrap();
        assert_eq!(new.page_count(), 3);
        let r = range(&old, 1, Some(2), Some(6), &mut g, &stop).unwrap();
        assert_eq!(r.rows(), &[(3, 30), (5, 50)]);
        r.release_checked().unwrap();
        let r = range(&new, 2, Some(2), Some(6), &mut g, &stop).unwrap();
        assert_eq!(r.rows(), &[(2, 20), (5, 55)]);
        r.release_checked().unwrap();
        assert_eq!(point(&new, 2, 3, &mut g, &stop).unwrap(), None);
        assert_eq!(point(&new, 2, 5, &mut g, &stop).unwrap(), Some(55));
        let max = prepare(&new, 2, 3, &[Edit::Put(u64::MAX, 9)], &mut g, &stop).unwrap();
        assert_eq!(point(&max, 3, u64::MAX, &mut g, &stop).unwrap(), Some(9));
        max.release_checked().unwrap();
        let empty = Tree::build(1, 80, &[], &mut g, &stop).unwrap();
        assert_eq!(empty.page_count(), 1);
        empty.release_checked().unwrap();
        let a = new.frame(0, &g).unwrap().unwrap();
        let b = new.frame(1, &g).unwrap().unwrap();
        let c = new.frame(2, &g).unwrap().unwrap();
        let checked = Tree::from_frames(2, 80, &[a, b, c], &mut g, &stop).unwrap();
        checked.release_checked().unwrap();
        let mut wrong = c.to_vec();
        wrong[56..64].copy_from_slice(&0u64.to_be_bytes());
        assert!(Tree::from_frames(2, 80, &[a, b, &wrong], &mut g, &stop).is_err());
        stop.store(true, core::sync::atomic::Ordering::Release);
        assert!(range(&new, 2, None, None, &mut g, &stop).is_err());
        new.release_checked().unwrap();
        old.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
