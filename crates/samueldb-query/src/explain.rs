//! Complete redacted deterministic preorder fixture explanation.
use crate::optimizer::{count, denied, invalid, step, Choice, ChoiceReason, PlanBasis};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    ReferenceScan,
    AlternativeScan,
    Filter,
    Projection,
    Join,
    Sort,
    Aggregate,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostLabel {
    Estimate,
    Observation,
}
#[derive(Clone, Copy)]
pub struct Node {
    pub parent: Option<usize>,
    pub operator: Operator,
    pub safe_operator: bool,
    pub safe_cost_label: bool,
    pub cost_label: Option<CostLabel>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub operator: Operator,
    pub cost_label: Option<CostLabel>,
    pub reason: Option<ChoiceReason>,
}
pub struct Explanation<'a>(ChargedBuffer<'a, Vec<Line>>);
impl Explanation<'_> {
    pub fn lines(&self) -> &[Line] {
        self.0.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.0.release_checked()
    }
}
#[allow(clippy::too_many_arguments)] // Independent fixture basis, selection and custody.
pub fn explain<'a>(
    expected: PlanBasis,
    actual: PlanBasis,
    choice: Choice,
    selected: [u8; 16],
    nodes: &[Node],
    safe_reason: bool,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Explanation<'a>> {
    step(g, s)?;
    if expected != actual || choice.id != selected || nodes.is_empty() || !safe_reason {
        return Err(denied());
    }
    // Input encoded in preorder. Validate each parent against the open ancestor
    // chain using one charged stack; descendants must not return to closed subtree.
    let mut stack = g.try_retained_vector(count(nodes.len())?)?;
    let mut output = g.try_retained_vector(count(nodes.len())?)?;
    for (i, node) in nodes.iter().enumerate() {
        step(g, s)?;
        if !node.safe_operator {
            return Err(denied());
        }
        if i == 0 {
            if node.parent.is_some() {
                return Err(invalid());
            }
        } else {
            let Some(parent) = node.parent else {
                return Err(invalid());
            };
            while stack.as_slice().last() != Some(&parent) {
                step(g, s)?;
                let len = stack.as_slice().len();
                if len == 0 {
                    return Err(invalid());
                }
                stack.truncate(len - 1);
            }
        }
        stack.try_push(i)?;
        output.try_push(Line {
            operator: node.operator,
            cost_label: if node.safe_cost_label {
                node.cost_label
            } else {
                None
            },
            reason: (i == 0).then_some(choice.reason),
        })?;
    }
    stack.release_checked()?;
    step(g, s)?;
    Ok(Explanation(output))
}
