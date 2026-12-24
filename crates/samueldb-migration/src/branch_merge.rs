//! Complete inert three-way per-row proposals, explicit deletions only.
use crate::{error, invalid, shortage, ErrorCode, Result, Work};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RowState {
    Present(Option<i128>),
    Deleted,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MergeRow {
    pub id: u64,
    pub state: RowState,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MergeDecision {
    Proposed(RowState),
    Conflict,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MergeOutput {
    pub id: u64,
    pub decision: MergeDecision,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BranchContext {
    pub scope: u64,
    pub ancestry: u64,
    pub schema: u64,
    pub complete: bool,
    pub authorized: bool,
}
pub struct BranchInput<'a> {
    pub observed: BranchContext,
    pub affected: &'a [u64],
    pub base: &'a [MergeRow],
    pub branch: &'a [MergeRow],
    pub parent: &'a [MergeRow],
}
pub fn merge_rows<'o>(
    input: BranchInput<'_>,
    expected: BranchContext,
    buffer: &'o mut [MergeOutput],
    w: &mut Work<'_>,
) -> Result<&'o [MergeOutput]> {
    if !expected.authorized || !input.observed.authorized {
        return Err(error(ErrorCode::Denied));
    }
    if expected != input.observed
        || !expected.complete
        || expected.scope == 0
        || expected.ancestry == 0
        || expected.schema == 0
    {
        return Err(error(ErrorCode::Unavailable));
    }
    let n = input.affected.len();
    if [input.base.len(), input.branch.len(), input.parent.len()] != [n; 3] {
        return Err(error(ErrorCode::Unavailable));
    }
    let out = buffer.get_mut(..n).ok_or_else(shortage)?;
    let result = (|| {
        let mut prior = 0;
        for (i, &id) in input.affected.iter().enumerate() {
            w.step()?;
            if id == 0 || id <= prior {
                return Err(invalid());
            }
            prior = id;
            let b = input.base.get(i).ok_or_else(invalid)?;
            let c = input.branch.get(i).ok_or_else(invalid)?;
            let p = input.parent.get(i).ok_or_else(invalid)?;
            if [b.id, c.id, p.id] != [id; 3] {
                return Err(error(ErrorCode::Unavailable));
            }
            let decision = if c.state == p.state {
                MergeDecision::Proposed(c.state)
            } else if c.state == b.state {
                MergeDecision::Proposed(p.state)
            } else if p.state == b.state {
                MergeDecision::Proposed(c.state)
            } else {
                MergeDecision::Conflict
            };
            *out.get_mut(i).ok_or_else(invalid)? = MergeOutput { id, decision };
        }
        w.step()?;
        Ok(())
    })();
    if let Err(e) = result {
        out.fill(MergeOutput {
            id: 0,
            decision: MergeDecision::Conflict,
        });
        return Err(e);
    }
    Ok(out)
}
#[cfg(all(test, feature = "mig-plan-v1"))]
#[path = "../../../tests/integration/advanced_feature_contracts.rs"]
mod advanced_feature_contracts;
