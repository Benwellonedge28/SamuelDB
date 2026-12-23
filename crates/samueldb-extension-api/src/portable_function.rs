//! Local typed Boolean adaptation only, no callable artifact or result receipt.
use crate::{
    pure_eval, pure_validation::ValidatedGraph, FrameSlot, LocalBudget, LocalError, MemoSlot,
};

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
    pure_eval::evaluate(graph, arguments, budget, memo, frames)
}

#[cfg(test)]
#[path = "../../../tests/integration/portable_functions.rs"]
mod portable_functions;
