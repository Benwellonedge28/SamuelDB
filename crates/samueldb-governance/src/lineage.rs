//! Exact direct occurrence inventory, not graph traversal.
use crate::*;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LineageEdge {
    pub origin: u64,
    pub transform: u64,
    pub occurrence: u64,
    pub basis: Basis,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LineageCount {
    pub count: u64,
    pub complete: bool,
}
pub(crate) fn reduce(
    basis: Basis,
    edges: &[LineageEdge],
    complete: bool,
    work: &mut u64,
) -> Result<LineageCount, EvidenceError> {
    let n = units(edges.len())?;
    let k = n.saturating_sub(1);
    let pairs = if n % 2 == 0 {
        (n / 2).checked_mul(k)
    } else {
        n.checked_mul(k / 2)
    }
    .ok_or(EvidenceError::Exhausted)?;
    charge(work, n.checked_add(pairs).ok_or(EvidenceError::Exhausted)?)?;
    for edge in edges {
        same_basis(basis, edge.basis)?;
    }
    for (i, edge) in edges.iter().enumerate() {
        for prior in &edges[..i] {
            if edge.occurrence == prior.occurrence {
                return Err(EvidenceError::DuplicateOccurrence);
            }
        }
    }
    Ok(LineageCount { count: n, complete })
}
