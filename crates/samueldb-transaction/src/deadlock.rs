//! Complete immutable synthetic graph plans; never nominate from incomplete work.
use crate::{plan_check, plan_exhausted, plan_invalid, plan_len, plan_step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};

pub type Id = [u8; 16];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eligibility {
    Predecision,
    Protected,
    Uncertain,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vertex {
    pub id: Id,
    pub priority: i64,
    pub ordinal: u64,
    pub eligibility: Eligibility,
}
/// Indices identify exact immutable vertices (in ascending canonical ID order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub nonce: Id,
    pub generation: Id,
}

#[derive(Clone, Copy)]
pub struct Graph<'g> {
    pub source: Id,
    pub generation: Id,
    pub vertices: &'g [Vertex],
    pub edges: &'g [Edge],
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WitnessEdge {
    pub from_id: Id,
    pub to_id: Id,
    pub original: Edge,
}

pub struct Victim<'a> {
    id: Id,
    source: Id,
    generation: Id,
    // Original cycle edge records from return edge back toward the start.
    witness: ChargedBuffer<'a, Vec<WitnessEdge>>,
}
impl<'a> Victim<'a> {
    pub fn id(&self) -> Id {
        self.id
    }
    pub fn source(&self) -> Id {
        self.source
    }
    pub fn generation(&self) -> Id {
        self.generation
    }
    pub fn witness_reverse(&self) -> &[WitnessEdge] {
        self.witness.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.witness.release_checked()
    }
}
pub enum Decision<'a> {
    NoCycle,
    NoSafeVictim,
    Proposal(Victim<'a>),
}

fn push<T>(b: &mut ChargedBuffer<'_, Vec<T>>, v: T) -> Result<()> {
    b.try_push_owned(v).map_err(|_| plan_exhausted())
}
#[derive(Clone, Copy)]
struct Node {
    first: usize,
    end: usize,
    pred: Option<usize>,
    seen: bool,
}

fn search<'a>(
    graph: Graph<'_>,
    nodes: &mut [Node],
    queue: &mut [usize],
    start: usize,
    cancel: &AtomicBool,
    g: &mut RequestGrant<'a>,
) -> Result<Option<usize>> {
    for n in nodes.iter_mut() {
        plan_step(cancel, g)?;
        n.pred = None;
        n.seen = false;
    }
    nodes[start].seen = true;
    queue[0] = start;
    let (mut read, mut end) = (0usize, 1usize);
    while read < end {
        plan_step(cancel, g)?;
        let node = nodes[queue[read]];
        read += 1;
        for idx in node.first..node.end {
            plan_step(cancel, g)?;
            let edge = graph.edges[idx];
            if edge.to == start {
                return Ok(Some(idx));
            }
            if !nodes[edge.to].seen {
                nodes[edge.to].seen = true;
                nodes[edge.to].pred = Some(idx);
                queue[end] = edge.to;
                end += 1;
            }
        }
    }
    Ok(None)
}

/// Fully observed graph only. Every failure returns refusal, not NoCycle.
pub fn plan<'a>(
    graph: Graph<'_>,
    cancel: &AtomicBool,
    g: &mut RequestGrant<'a>,
) -> Result<Decision<'a>> {
    plan_check(cancel)?;
    if !graph.complete || graph.source == [0; 16] || graph.generation == [0; 16] {
        return Err(plan_invalid());
    }
    let verts = graph.vertices;
    let n = plan_len(verts.len())?;
    let mut nodes = g.try_retained_vector(n)?;
    let mut queue = g.try_retained_vector(n)?;
    let mut prior = None;
    for v in verts {
        plan_step(cancel, g)?;
        if v.id == [0; 16] || prior.is_some_and(|p| p >= v.id) {
            return Err(plan_invalid());
        }
        prior = Some(v.id);
        push(
            &mut nodes,
            Node {
                first: 0,
                end: 0,
                pred: None,
                seen: false,
            },
        )?;
        push(&mut queue, 0usize)?;
    }
    let mut prev = None;
    for (i, e) in graph.edges.iter().enumerate() {
        plan_step(cancel, g)?;
        if e.from >= verts.len()
            || e.to >= verts.len()
            || e.from == e.to
            || e.nonce == [0; 16]
            || e.generation != graph.generation
            || prev.is_some_and(|p| p >= *e)
        {
            return Err(plan_invalid());
        }
        let node = &mut nodes.as_mut_slice()[e.from];
        if node.first == node.end {
            node.first = i;
        }
        node.end = i + 1;
        prev = Some(*e);
    }
    let mut cycle = false;
    let mut chosen: Option<usize> = None;
    for i in 0..verts.len() {
        plan_step(cancel, g)?;
        if search(
            graph,
            nodes.as_mut_slice(),
            queue.as_mut_slice(),
            i,
            cancel,
            g,
        )?
        .is_some()
        {
            cycle = true;
            let v = verts[i];
            if v.eligibility == Eligibility::Predecision
                && chosen.is_none_or(|j| {
                    let old = verts[j];
                    (
                        v.priority,
                        core::cmp::Reverse(v.ordinal),
                        core::cmp::Reverse(v.id),
                    ) < (
                        old.priority,
                        core::cmp::Reverse(old.ordinal),
                        core::cmp::Reverse(old.id),
                    )
                })
            {
                chosen = Some(i);
            }
        }
    }
    let result = if let Some(i) = chosen {
        let mut idx = search(
            graph,
            nodes.as_mut_slice(),
            queue.as_mut_slice(),
            i,
            cancel,
            g,
        )?
        .ok_or_else(plan_invalid)?;
        let mut witness = g.try_retained_vector(n)?;
        loop {
            plan_step(cancel, g)?;
            let e = graph.edges[idx];
            push(
                &mut witness,
                WitnessEdge {
                    from_id: verts[e.from].id,
                    to_id: verts[e.to].id,
                    original: e,
                },
            )?;
            if e.from == i {
                break;
            }
            idx = nodes.as_slice()[e.from].pred.ok_or_else(plan_invalid)?;
        }
        Decision::Proposal(Victim {
            id: verts[i].id,
            source: graph.source,
            generation: graph.generation,
            witness,
        })
    } else if cycle {
        Decision::NoSafeVictim
    } else {
        Decision::NoCycle
    };
    nodes.release_checked()?;
    queue.release_checked()?;
    plan_check(cancel)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn no_cycle_only_after_complete_and_canonical() {
        let budget = Quantities::ZERO
            .with(Dimension::WorkUnits, 100)
            .with(Dimension::MemoryBytes, 1000)
            .with(Dimension::RetainedBytes, 1000);
        let ledger = ResourceLedger::new(budget);
        let vertices = [
            Vertex {
                id: [1; 16],
                priority: 0,
                ordinal: 1,
                eligibility: Eligibility::Predecision,
            },
            Vertex {
                id: [2; 16],
                priority: 0,
                ordinal: 2,
                eligibility: Eligibility::Predecision,
            },
        ];
        let edges = [Edge {
            from: 0,
            to: 1,
            nonce: [1; 16],
            generation: [9; 16],
        }];
        let graph = Graph {
            source: [7; 16],
            generation: [9; 16],
            vertices: &vertices,
            edges: &edges,
            complete: true,
        };
        let prior = ledger.snapshot().unwrap().held();
        let mut g = ledger.admit(Estimate::known(budget)).unwrap();
        assert!(matches!(
            plan(graph, &AtomicBool::new(false), &mut g).unwrap(),
            Decision::NoCycle
        ));
        assert!(plan(
            Graph {
                complete: false,
                ..graph
            },
            &AtomicBool::new(false),
            &mut g
        )
        .is_err());
        assert!(plan(
            Graph {
                edges: &[edges[0], edges[0]],
                ..graph
            },
            &AtomicBool::new(false),
            &mut g
        )
        .is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), prior);
    }
}
