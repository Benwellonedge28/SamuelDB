use crate::fixture_verification::with_fixture;
use samueldb_core::RequestGrant;
use std::sync::atomic::AtomicBool;
fn test(g: &mut RequestGrant<'_>, c: &AtomicBool) {
    use crate::graph::*;
    let id = |x| [x; 16];
    let scope = Scope {
        graph: id(1),
        provenance: id(2),
        generation: 1,
    };
    let kinds = [Kind {
        id: id(7),
        fields: &[],
    }];
    let nodes = [1, 2, 3, 4].map(|n| Node {
        scope,
        id: id(n),
        kind: id(7),
        properties: &[],
    });
    let edge = |i, a, b| Edge {
        scope,
        id: id(i),
        kind: id(8),
        from: id(a),
        to: id(b),
    };
    let edges = [
        edge(5, 2, 4),
        edge(4, 3, 4),
        edge(1, 1, 2),
        edge(6, 1, 1),
        edge(2, 1, 3),
        edge(3, 2, 4),
    ];
    let edge_kinds = [id(8)];
    let f = Fixture {
        scope,
        kinds: &kinds,
        edge_kinds: &edge_kinds,
        nodes: &nodes,
        edges: &edges,
    };
    let p = enumerate(&f, id(1), id(4), 2, 2, g, c).unwrap();
    assert_eq!(p.paths().len(), 3);
    for (i, expected) in [[id(1), id(3)], [id(1), id(5)], [id(2), id(4)]]
        .iter()
        .enumerate()
    {
        assert_eq!(p.paths()[i].edges(), expected);
    }
    p.release_checked().unwrap();
    let direct = validate_path(&f, id(1), &[id(1), id(3)], g, c).unwrap();
    assert_eq!(direct.nodes(), &[id(1), id(2), id(4)]);
    direct.release_checked().unwrap();
    assert!(validate_path(&f, id(1), &[id(1), id(4)], g, c).is_err());
    assert!(validate_path(&f, id(1), &[id(6)], g, c).is_err());
    let p = enumerate(&f, id(1), id(1), 0, 100, g, c).unwrap();
    assert_eq!(p.paths().len(), 1);
    assert!(p.paths()[0].edges().is_empty());
    p.release_checked().unwrap();
    let p = enumerate(&f, id(1), id(1), 1, 100, g, c).unwrap();
    assert!(p.paths().is_empty());
    p.release_checked().unwrap();
    let mut bad_edges = edges;
    bad_edges[0].to = id(99);
    let bad = Fixture {
        edges: &bad_edges,
        ..f
    };
    assert!(enumerate(&bad, id(1), id(4), 2, 2, g, c).is_err());
    println!(
        "PASS graph exact diamond parallel path order, incidence, zero hop, dangling rejection"
    );
}
#[test]
fn actual_registered_model_fixture() {
    with_fixture(|g, c, _| test(g, c));
}
