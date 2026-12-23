//! Deterministic complete finite BFS distinct reachability using Model validation.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::graph::{validate_path, Fixture, Id, Scope};
use samueldb_resource::{ChargedBuffer, RequestGrant};
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn step(g: &mut RequestGrant<'_>, s: &AtomicBool) -> Result<()> {
    if s.load(Ordering::Acquire) {
        return Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
#[allow(clippy::too_many_arguments)]
pub fn reachable<'a>(
    expected: Scope,
    f: &Fixture<'_, 'a>,
    seed: Id,
    include_seed: bool,
    depth: Option<u64>,
    complete: bool,
    eligible: bool,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<Id>>> {
    step(g, s)?;
    if expected != f.scope || !complete || !eligible {
        return Err(invalid());
    }
    // Model validates every graph edge/node and exact identity/incidence; no
    // independent duplicate model validator or provider.
    validate_path(f, seed, &[], g, s)?.release_checked()?;
    let mut order = g.try_retained_vector(u64::try_from(f.edges.len()).map_err(|_| invalid())?)?;
    for i in 0..f.edges.len() {
        step(g, s)?;
        order.try_push(i)?;
    }
    for i in 1..order.as_slice().len() {
        let mut j = i;
        while j > 0 {
            step(g, s)?;
            if f.edges[order.as_slice()[j - 1]].id < f.edges[order.as_slice()[j]].id {
                break;
            }
            order.as_mut_slice().swap(j - 1, j);
            j -= 1;
        }
    }
    let count = u64::try_from(f.nodes.len()).map_err(|_| invalid())?;
    let mut queue = g.try_retained_vector(count)?;
    queue.try_push((seed, 0u64))?;
    let mut cursor = 0;
    while let Some((node, d)) = queue.as_slice().get(cursor).copied() {
        step(g, s)?;
        cursor += 1;
        if depth.is_some_and(|n| d >= n) {
            continue;
        }
        for &i in order.as_slice() {
            step(g, s)?;
            let e = &f.edges[i];
            if e.from != node {
                continue;
            }
            let mut seen = false;
            for (id, _) in queue.as_slice() {
                step(g, s)?;
                if *id == e.to {
                    seen = true;
                    break;
                }
            }
            if !seen {
                queue.try_push((e.to, d.checked_add(1).ok_or_else(invalid)?))?;
            }
        }
    }
    let mut output = g.try_retained_vector(
        u64::try_from(queue.as_slice().len() - usize::from(!include_seed))
            .map_err(|_| invalid())?,
    )?;
    for &(id, _) in queue.as_slice() {
        step(g, s)?;
        if id != seed || include_seed {
            output.try_push(id)?;
        }
    }
    for i in 1..output.as_slice().len() {
        let mut j = i;
        while j > 0 {
            step(g, s)?;
            if output.as_slice()[j - 1] < output.as_slice()[j] {
                break;
            }
            output.as_mut_slice().swap(j - 1, j);
            j -= 1;
        }
    }
    order.release_checked().and(queue.release_checked())?;
    step(g, s)?;
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_model::graph::{Edge, Kind, Node};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn deterministic_distinct_bfs_cycle_and_depth() {
        let q = Quantities::ZERO
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::InputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let scope = Scope {
            graph: [1; 16],
            provenance: [2; 16],
            generation: 1,
        };
        let kinds = [Kind {
            id: [9; 16],
            fields: &[],
        }];
        let nodes = [1, 2, 3, 4].map(|x| Node {
            scope,
            id: [x; 16],
            kind: [9; 16],
            properties: &[],
        });
        let e = |id, from, to| Edge {
            scope,
            id: [id; 16],
            kind: [8; 16],
            from: [from; 16],
            to: [to; 16],
        };
        let edges = [e(4, 3, 4), e(2, 2, 3), e(1, 1, 2), e(3, 3, 1), e(5, 1, 2)];
        let f = Fixture {
            scope,
            kinds: &kinds,
            edge_kinds: &[[8; 16]],
            nodes: &nodes,
            edges: &edges,
        };
        let out = reachable(scope, &f, [1; 16], false, None, true, true, &mut g, &s).unwrap();
        assert_eq!(out.as_slice(), &[[2; 16], [3; 16], [4; 16]]);
        out.release_checked().unwrap();
        let out = reachable(scope, &f, [1; 16], true, Some(1), true, true, &mut g, &s).unwrap();
        assert_eq!(out.as_slice(), &[[1; 16], [2; 16]]);
        out.release_checked().unwrap();
        assert!(reachable(scope, &f, [1; 16], true, Some(1), false, true, &mut g, &s).is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
