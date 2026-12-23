//! Finite neutral SDL0 syntax campaign. No Query or provider edge.
#![forbid(unsafe_code)]
#[cfg(any(
    feature = "fuzz-g1v-cv1",
    feature = "fuzz-w1-inert",
    feature = "fuzz-g1v-numeric"
))]
compile_error!("Select exactly one reference fuzz cell");
use samueldb_error::ErrorCode;
use samueldb_language_api::{AtomKind, ExprKind, Source};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
use samueldb_sdl::parse_sdl0;
const SOURCE: &str = "FROM items WHERE id = $Key OR id = $key OR id = $Key SELECT id";

fn bounds(input: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::InputBytes, input)
        .with(Dimension::MemoryBytes, 1_000_000)
        .with(Dimension::RetainedBytes, 1_000_000)
        .with(Dimension::WorkUnits, 100_000)
        .with(Dimension::NestingDepth, 128)
}
#[test]
fn exact_case_sensitive_references() {
    let q = bounds(1024);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    assert_eq!(SOURCE.len(), 62);
    let p = parse_sdl0(SOURCE, &mut g).unwrap();
    let view = p.lower(&mut g).unwrap();
    assert!(view.source().same(Source::new(SOURCE)));
    assert_eq!(view.relation().span.raw(), "items");
    assert_eq!(view.projection().len(), 1);
    assert_eq!(view.projection()[0].span.raw(), "id");
    let mut observed = [("", (0, 0)); 3];
    let mut n = 0;
    for e in view.predicates() {
        if let ExprKind::Compare(_, _, arg) = e.kind {
            assert!(matches!(arg.kind, AtomKind::Parameter));
            observed[n] = (arg.body.unwrap().raw(), arg.span.offsets());
            n += 1;
        }
    }
    assert_eq!(n, 3);
    assert_eq!(
        observed,
        [("Key", (22, 26)), ("key", (35, 39)), ("Key", (48, 52))]
    );
    // Neutral syntax preserves the occurrences that Query's separate owner
    // later resolves; this oracle does not claim actual Query binding.
    let mut map = [0; 3];
    let mut first = [""; 3];
    let mut used = 0;
    for (i, (name, _)) in observed.iter().enumerate() {
        g.consume_work(4).unwrap();
        let slot = first[..used]
            .iter()
            .position(|x| x == name)
            .unwrap_or_else(|| {
                first[used] = name;
                used += 1;
                used - 1
            });
        map[i] = slot + 1;
    }
    assert_eq!(map, [1, 2, 1]);
    p.release_checked().unwrap();
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn malformed_and_unobserved_tail() {
    for source in [
        "FROM items SELECT id; FROM items SELECT id",
        "FROM items SELECT id @",
    ] {
        let q = bounds(1024);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let err = parse_sdl0(source, &mut g).err().expect("no prefix success");
        assert_eq!(err.error().code(), ErrorCode::InvalidValue);
        assert!(err.location(Source::new(source)).is_some());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    let q = bounds(12);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let err = parse_sdl0("FROM items SELECT id @", &mut g).err().unwrap();
    assert_eq!(err.error().code(), ErrorCode::ResourceExhausted);
    assert!(err
        .location(Source::new("FROM items SELECT id @"))
        .is_none());
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
fn weak_mutation(source: &str) {
    let q = bounds(1024);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    g.consume_work(source.len() as u64).unwrap();
    if let Ok(p) = parse_sdl0(source, &mut g) {
        if let Ok(n) = p.lower(&mut g) {
            assert!(n.source().same(Source::new(source)));
            assert!(!n.projection().is_empty());
            for e in n.predicates() {
                assert!(e.span.source_matches(Source::new(source)));
            }
        }
        p.release_checked().unwrap();
    }
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn deterministic_mutations_without_unjustified_grammar_oracle() {
    for i in 0..SOURCE.len() {
        weak_mutation(&SOURCE[..i]);
    }
    for i in 0..SOURCE.len() {
        for bit in 0..7 {
            let mut bytes = [0; 62];
            bytes.copy_from_slice(SOURCE.as_bytes());
            bytes[i] ^= 1 << bit;
            weak_mutation(core::str::from_utf8(&bytes).unwrap());
        }
    }
}
