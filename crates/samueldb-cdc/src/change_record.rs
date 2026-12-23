//! Inert authorized scalar row-membership transition table.
use crate::{step, AtomicBool, RequestGrant, Result};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Truth {
    True,
    False,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Image {
    Missing,
    Absent,
    Present { value: i64, predicate: Truth },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    Enter(i64),
    Exit(i64),
    Update(i64, i64),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeOutcome {
    Visible(Change),
    None,
    Gap,
    Refused,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChangeScope {
    pub store: [u8; 16],
    pub tenant: [u8; 16],
    pub object: [u8; 16],
    pub definition: [u8; 32],
    pub policy: u64,
    pub position: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RowChange {
    pub key: u64,
    pub scope: ChangeScope,
    pub committed: bool,
    pub complete: bool,
    pub filter_use: bool,
    pub projection: bool,
    pub before: Image,
    pub after: Image,
}
fn member(image: Image) -> Option<i64> {
    match image {
        Image::Present {
            value,
            predicate: Truth::True,
        } => Some(value),
        _ => None,
    }
}
pub fn project_change(
    expected: ChangeScope,
    row: RowChange,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<ChangeOutcome> {
    step(g, c, 3)?;
    if row.scope != expected || !row.filter_use || !row.projection {
        return Ok(ChangeOutcome::Refused);
    }
    step(g, c, 4)?;
    if !row.committed
        || !row.complete
        || row.before == Image::Missing
        || row.after == Image::Missing
    {
        return Ok(ChangeOutcome::Gap);
    }
    step(g, c, 1)?;
    Ok(match (member(row.before), member(row.after)) {
        (None, None) => ChangeOutcome::None,
        (None, Some(a)) => ChangeOutcome::Visible(Change::Enter(a)),
        (Some(b), None) => ChangeOutcome::Visible(Change::Exit(b)),
        (Some(b), Some(a)) => ChangeOutcome::Visible(Change::Update(b, a)),
    })
}
