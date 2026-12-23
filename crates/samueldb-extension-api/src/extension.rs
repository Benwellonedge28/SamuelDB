//! Compose checked inert descriptor, structural proof and local typed evaluator.
use crate::{
    portable_function, pure_validation, ExtBoolDescR1, FrameSlot, LocalBudget, LocalError,
    MemoSlot, Node,
};

/// Evaluate caller-provided public synthetic Boolean graph; no artifact load,
/// runtime permission, mutation, external callback or production activation.
pub fn evaluate_local(
    descriptor: &ExtBoolDescR1,
    nodes: &[Node],
    arguments: &[bool],
    budget: &mut LocalBudget,
    memo: &mut [MemoSlot],
    frames: &mut [FrameSlot],
) -> Result<bool, LocalError> {
    let no_effects = descriptor.check_lengths(arguments.len(), nodes.len())?;
    let graph = pure_validation::validate(&no_effects, nodes, arguments.len(), budget)?;
    portable_function::evaluate(&graph, arguments, budget, memo, frames)
}
