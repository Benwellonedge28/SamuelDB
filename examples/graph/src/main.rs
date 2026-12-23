#![forbid(unsafe_code)]
//! Exact local complete synthetic graph example; no graph database/provider.
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_model::graph::{enumerate, Edge, Fixture, Kind, Node, Scope};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
fn id(n: u8) -> [u8; 16] {
    [n; 16]
}
fn main() -> Result<()> {
    let budget = Quantities::ZERO
        .with(Dimension::MemoryBytes, 100_000)
        .with(Dimension::RetainedBytes, 100_000)
        .with(Dimension::WorkUnits, 100_000)
        .with(Dimension::InputBytes, 100_000);
    let ledger = ResourceLedger::new(budget);
    let mut g = ledger.admit(Estimate::known(budget))?;
    let c = AtomicBool::new(false);
    let scope = Scope {
        graph: id(1),
        provenance: id(2),
        generation: 1,
    };
    let kinds = [Kind {
        id: id(3),
        fields: &[],
    }];
    let nodes = [10, 11, 12, 13].map(|n| Node {
        scope,
        id: id(n),
        kind: id(3),
        properties: &[],
    });
    let edge = |n, from, to| Edge {
        scope,
        id: id(n),
        kind: id(4),
        from: id(from),
        to: id(to),
    };
    // Diamond with distinct parallel A->B edges, supplied deliberately unordered.
    let edges = [
        edge(24, 12, 13),
        edge(22, 10, 12),
        edge(21, 10, 11),
        edge(23, 11, 13),
        edge(20, 10, 11),
    ];
    let graph = Fixture {
        scope,
        kinds: &kinds,
        edge_kinds: &[id(4)],
        nodes: &nodes,
        edges: &edges,
    };
    let output = enumerate(&graph, id(10), id(13), 2, 2, &mut g, &c)?;
    let expected = [[id(20), id(23)], [id(21), id(23)], [id(22), id(24)]];
    assert_eq!(output.paths().len(), expected.len());
    for (p, oracle) in output.paths().iter().zip(expected) {
        assert_eq!(p.edges(), oracle);
    }
    for p in output.paths() {
        println!(
            "synthetic path edge IDs: {:?}",
            p.edges().iter().map(|v| v[0]).collect::<Vec<_>>()
        );
    }
    output.release_checked()?;
    g.release_checked()?;
    Ok(())
}
