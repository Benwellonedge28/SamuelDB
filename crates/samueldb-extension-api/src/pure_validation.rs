//! All-node structural validation, including untaken branches. The private
//! proof borrows the exact immutable graph; it is not execution authority.
use crate::{capability::NoEffects, LocalBudget, LocalError, Node};

pub(crate) struct ValidatedGraph<'g> {
    nodes: &'g [Node],
    arguments: usize,
}
impl<'g> ValidatedGraph<'g> {
    pub(crate) fn nodes(&self) -> &'g [Node] {
        self.nodes
    }
    pub(crate) fn arguments(&self) -> usize {
        self.arguments
    }
}

pub(crate) fn validate<'g>(
    effect_free: &NoEffects<'_>,
    nodes: &'g [Node],
    arguments: usize,
    budget: &mut LocalBudget,
) -> Result<ValidatedGraph<'g>, LocalError> {
    let desc = effect_free.descriptor();
    if nodes.is_empty()
        || u64::try_from(nodes.len()).ok() != Some(desc.node_count)
        || u64::try_from(arguments).ok() != Some(desc.argument_count)
    {
        return Err(LocalError::InvalidShape);
    }
    // Charge the complete structural pass before reading even node zero.
    budget.charge_validation(desc.node_count)?;
    for (i, node) in nodes.iter().enumerate() {
        let earlier = |edge| usize::try_from(edge).is_ok_and(|edge| edge < i);
        let valid = match *node {
            Node::Const(_) => true,
            Node::Argument(index) => usize::try_from(index).is_ok_and(|index| index < arguments),
            Node::Equal(left, right) => earlier(left) && earlier(right),
            Node::If {
                condition,
                then_node,
                else_node,
            } => earlier(condition) && earlier(then_node) && earlier(else_node),
        };
        if !valid {
            return Err(LocalError::InvalidNode {
                index: u64::try_from(i).map_err(|_| LocalError::InvalidShape)?,
            });
        }
    }
    Ok(ValidatedGraph { nodes, arguments })
}
