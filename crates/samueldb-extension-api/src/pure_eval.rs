//! Deterministic explicit frame-stack local Boolean evaluation. No recursion,
//! heap, host effects, unselected branches, partial results or fallback.
use crate::{pure_validation::ValidatedGraph, LocalBudget, LocalError, Node};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Memo {
    Unseen,
    False,
    True,
}
/// Opaque caller-owned scratch slot. Internal memo state cannot be supplied.
/// ```compile_fail
/// use samueldb_extension_api::MemoSlot;
/// let _ = MemoSlot(unreachable!());
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoSlot(Memo);
impl MemoSlot {
    pub const fn empty() -> Self {
        Self(Memo::Unseen)
    }
    pub fn is_empty(&self) -> bool {
        self.0 == Memo::Unseen
    }
    fn value(self) -> Option<bool> {
        match self.0 {
            Memo::Unseen => None,
            Memo::False => Some(false),
            Memo::True => Some(true),
        }
    }
    fn put(&mut self, value: bool) {
        self.0 = if value { Memo::True } else { Memo::False };
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Start,
    AfterLeftOrCondition,
    AfterRightOrBranch,
}
/// Opaque caller-owned frame slot. Only empty initialization is public.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameSlot {
    node: usize,
    phase: Phase,
}
impl FrameSlot {
    pub const fn empty() -> Self {
        Self {
            node: 0,
            phase: Phase::Start,
        }
    }
    pub fn is_empty(&self) -> bool {
        *self == Self::empty()
    }
}

fn index(edge: u64) -> Result<usize, LocalError> {
    usize::try_from(edge).map_err(|_| LocalError::Invariant)
}
fn read(memo: &[MemoSlot], edge: u64) -> Result<bool, LocalError> {
    memo.get(index(edge)?)
        .and_then(|slot| slot.value())
        .ok_or(LocalError::Invariant)
}
fn push(frames: &mut [FrameSlot], top: &mut usize, node: usize) -> Result<(), LocalError> {
    let next = top.checked_add(1).ok_or(LocalError::Invariant)?;
    *frames.get_mut(*top).ok_or(LocalError::Invariant)? = FrameSlot {
        node,
        phase: Phase::Start,
    };
    *top = next;
    Ok(())
}
fn run(
    graph: &ValidatedGraph<'_>,
    arguments: &[bool],
    budget: &mut LocalBudget,
    memo: &mut [MemoSlot],
    frames: &mut [FrameSlot],
) -> Result<bool, LocalError> {
    let nodes = graph.nodes();
    let root = nodes.len().checked_sub(1).ok_or(LocalError::Invariant)?;
    let mut top = 0;
    push(frames, &mut top, root)?;
    while top != 0 {
        let frame_index = top.checked_sub(1).ok_or(LocalError::Invariant)?;
        let frame = *frames.get(frame_index).ok_or(LocalError::Invariant)?;
        let node = *nodes.get(frame.node).ok_or(LocalError::Invariant)?;
        let slot = memo.get(frame.node).ok_or(LocalError::Invariant)?;
        if slot.value().is_some() {
            top = frame_index;
            continue;
        }
        let resolved = match frame.phase {
            Phase::Start => {
                budget.charge_visit()?;
                match node {
                    Node::Const(v) => Some(v),
                    Node::Argument(i) => {
                        Some(*arguments.get(index(i)?).ok_or(LocalError::Invariant)?)
                    }
                    Node::Equal(left, _)
                    | Node::If {
                        condition: left, ..
                    } => {
                        frames[frame_index].phase = Phase::AfterLeftOrCondition;
                        push(frames, &mut top, index(left)?)?;
                        None
                    }
                }
            }
            Phase::AfterLeftOrCondition => {
                let next = match node {
                    Node::Equal(left, right) => {
                        read(memo, left)?;
                        right
                    }
                    Node::If {
                        condition,
                        then_node,
                        else_node,
                    } => {
                        if read(memo, condition)? {
                            then_node
                        } else {
                            else_node
                        }
                    }
                    _ => return Err(LocalError::Invariant),
                };
                frames[frame_index].phase = Phase::AfterRightOrBranch;
                push(frames, &mut top, index(next)?)?;
                None
            }
            Phase::AfterRightOrBranch => match node {
                Node::Equal(left, right) => Some(read(memo, left)? == read(memo, right)?),
                Node::If {
                    condition,
                    then_node,
                    else_node,
                } => Some(read(
                    memo,
                    if read(memo, condition)? {
                        then_node
                    } else {
                        else_node
                    },
                )?),
                _ => return Err(LocalError::Invariant),
            },
        };
        if let Some(value) = resolved {
            memo.get_mut(frame.node)
                .ok_or(LocalError::Invariant)?
                .put(value);
            top = frame_index;
        }
    }
    memo.get(root)
        .and_then(|slot| slot.value())
        .ok_or(LocalError::Invariant)
}

pub(crate) fn evaluate(
    graph: &ValidatedGraph<'_>,
    arguments: &[bool],
    budget: &mut LocalBudget,
    memo: &mut [MemoSlot],
    frames: &mut [FrameSlot],
) -> Result<bool, LocalError> {
    if arguments.len() != graph.arguments() {
        return Err(LocalError::InvalidShape);
    }
    if memo.len() != graph.nodes().len() || frames.len() != graph.nodes().len() {
        return Err(LocalError::ScratchMismatch);
    }
    // No root can execute on zero fuel. Unadmitted storage stays untouched.
    if budget.fuel_remaining() == 0 {
        return Err(LocalError::FuelExhausted);
    }
    memo.fill(MemoSlot::empty());
    frames.fill(FrameSlot::empty());
    let result = run(graph, arguments, budget, memo, frames);
    // Copy bool result out before settling every slot, on success or failure.
    memo.fill(MemoSlot::empty());
    frames.fill(FrameSlot::empty());
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{evaluate_local, ExtBoolDescR1};

    #[test]
    fn lazy_conditional_and_shared_memo_exact_visit_budget() {
        let nodes = [
            Node::Const(true),
            Node::Const(false),
            Node::Argument(0),
            Node::If {
                condition: 0,
                then_node: 2,
                else_node: 1,
            },
        ];
        let desc = ExtBoolDescR1::effect_free(1, 4);
        let mut memo = [MemoSlot::empty(); 4];
        let mut frames = [FrameSlot::empty(); 4];
        let mut budget = LocalBudget::new(4, 3);
        assert_eq!(
            evaluate_local(&desc, &nodes, &[true], &mut budget, &mut memo, &mut frames),
            Ok(true)
        );
        assert_eq!(budget, LocalBudget::new(0, 0));
        assert!(memo.iter().all(MemoSlot::is_empty) && frames.iter().all(FrameSlot::is_empty));
        let mut budget = LocalBudget::new(4, 2);
        assert_eq!(
            evaluate_local(&desc, &nodes, &[true], &mut budget, &mut memo, &mut frames),
            Err(LocalError::FuelExhausted)
        );
        assert_eq!(budget, LocalBudget::new(0, 0));
        assert!(memo.iter().all(MemoSlot::is_empty) && frames.iter().all(FrameSlot::is_empty));

        let nodes = [Node::Const(false), Node::Equal(0, 0), Node::Equal(1, 1)];
        let desc = ExtBoolDescR1::effect_free(0, 3);
        let mut memo = [MemoSlot::empty(); 3];
        let mut frames = [FrameSlot::empty(); 3];
        let mut budget = LocalBudget::new(3, 3);
        assert_eq!(
            evaluate_local(&desc, &nodes, &[], &mut budget, &mut memo, &mut frames),
            Ok(true)
        );
        assert_eq!(budget, LocalBudget::new(0, 0));
    }

    #[test]
    fn structural_and_capacity_refusals_preserve_unadmitted_scratch() {
        let nodes = [
            Node::Const(true),
            Node::Argument(0),
            Node::If {
                condition: 0,
                then_node: 1,
                else_node: 2,
            },
        ];
        let desc = ExtBoolDescR1::effect_free(1, 3);
        let mut memo = [MemoSlot(Memo::True); 3];
        let mut frames = [FrameSlot {
            node: 23,
            phase: Phase::AfterRightOrBranch,
        }; 3];
        let mut budget = LocalBudget::new(2, 3);
        assert_eq!(
            evaluate_local(&desc, &nodes, &[true], &mut budget, &mut memo, &mut frames),
            Err(LocalError::ValidationExhausted)
        );
        assert_eq!(budget, LocalBudget::new(2, 3));
        let mut budget = LocalBudget::new(3, 3);
        assert_eq!(
            evaluate_local(&desc, &nodes, &[true], &mut budget, &mut memo, &mut frames),
            Err(LocalError::InvalidNode { index: 2 })
        );
        assert_eq!(budget, LocalBudget::new(0, 3));
        let valid = [
            Node::Const(true),
            Node::Argument(0),
            Node::If {
                condition: 0,
                then_node: 1,
                else_node: 0,
            },
        ];
        let mut budget = LocalBudget::new(3, 3);
        assert_eq!(
            evaluate_local(
                &desc,
                &valid,
                &[true],
                &mut budget,
                &mut memo[..2],
                &mut frames
            ),
            Err(LocalError::ScratchMismatch)
        );
        assert_eq!(budget, LocalBudget::new(0, 3));
        assert!(memo.iter().all(|m| m.0 == Memo::True));
        assert!(frames.iter().all(|f| f.node == 23));
    }

    #[test]
    fn deep_chain_no_recursion_and_exact_capacity() {
        const N: usize = 2048; // test-only fixture size, not semantic limit
        let mut nodes = [Node::Const(false); N];
        for (i, node) in nodes.iter_mut().enumerate().skip(1) {
            let child = u64::try_from(i - 1).unwrap();
            *node = Node::Equal(child, child);
        }
        let n = u64::try_from(N).unwrap();
        let mut memo = [MemoSlot::empty(); N];
        let mut frames = [FrameSlot::empty(); N];
        let mut budget = LocalBudget::new(n, n);
        assert_eq!(
            evaluate_local(
                &ExtBoolDescR1::effect_free(0, n),
                &nodes,
                &[],
                &mut budget,
                &mut memo,
                &mut frames
            ),
            Ok(true)
        );
        assert_eq!(budget, LocalBudget::new(0, 0));
        assert!(memo.iter().all(MemoSlot::is_empty) && frames.iter().all(FrameSlot::is_empty));
    }
    // Independent tiny truth evaluator, test-only recursion with a fixed
    // three-node oracle input; records distinct nodes actually selected.
    fn oracle(nodes: &[Node; 3], i: usize, args: [bool; 2], seen: &mut [bool; 3]) -> bool {
        seen[i] = true;
        match nodes[i] {
            Node::Const(v) => v,
            Node::Argument(n) => args[usize::try_from(n).unwrap()],
            Node::Equal(l, r) => {
                let l = oracle(nodes, usize::try_from(l).unwrap(), args, seen);
                let r = oracle(nodes, usize::try_from(r).unwrap(), args, seen);
                l == r
            }
            Node::If {
                condition,
                then_node,
                else_node,
            } => {
                let cond = oracle(nodes, usize::try_from(condition).unwrap(), args, seen);
                oracle(
                    nodes,
                    usize::try_from(if cond { then_node } else { else_node }).unwrap(),
                    args,
                    seen,
                )
            }
        }
    }
    fn oracle_node(index: usize, variant: usize) -> Node {
        match variant {
            0 => Node::Const(false),
            1 => Node::Const(true),
            2 => Node::Argument(0),
            3 => Node::Argument(1),
            v if v < 4 + index * index => {
                let p = v - 4;
                Node::Equal((p / index) as u64, (p % index) as u64)
            }
            v => {
                let p = v - 4 - index * index;
                Node::If {
                    condition: (p / (index * index)) as u64,
                    then_node: ((p / index) % index) as u64,
                    else_node: (p % index) as u64,
                }
            }
        }
    }
    #[test]
    fn all_three_node_dags_against_independent_boolean_oracle() {
        let desc = ExtBoolDescR1::effect_free(2, 3);
        let mut tested = 0;
        for a in 0..4 {
            for b in 0..6 {
                for c in 0..16 {
                    let nodes = [oracle_node(0, a), oracle_node(1, b), oracle_node(2, c)];
                    for args in [[false, false], [false, true], [true, false], [true, true]] {
                        let mut seen = [false; 3];
                        let expected = oracle(&nodes, 2, args, &mut seen);
                        let visits = u64::try_from(seen.iter().filter(|v| **v).count()).unwrap();
                        let mut memo = [MemoSlot::empty(); 3];
                        let mut frames = [FrameSlot::empty(); 3];
                        let mut budget = LocalBudget::new(3, visits);
                        assert_eq!(
                            evaluate_local(
                                &desc,
                                &nodes,
                                &args,
                                &mut budget,
                                &mut memo,
                                &mut frames
                            ),
                            Ok(expected)
                        );
                        assert_eq!(budget, LocalBudget::new(0, 0));
                        assert!(
                            memo.iter().all(MemoSlot::is_empty)
                                && frames.iter().all(FrameSlot::is_empty)
                        );
                        let mut too_short = LocalBudget::new(3, visits - 1);
                        assert_eq!(
                            evaluate_local(
                                &desc,
                                &nodes,
                                &args,
                                &mut too_short,
                                &mut memo,
                                &mut frames
                            ),
                            Err(LocalError::FuelExhausted)
                        );
                        assert!(
                            memo.iter().all(MemoSlot::is_empty)
                                && frames.iter().all(FrameSlot::is_empty)
                        );
                        tested += 1;
                    }
                }
            }
        }
        assert_eq!(tested, 1536);
    }
}
