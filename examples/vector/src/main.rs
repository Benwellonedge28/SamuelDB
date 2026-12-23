#![forbid(unsafe_code)]
//! Exact typed vector pair synthetic example, no ANN or live provider.
use samueldb_numeric::BigInt;
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_types::{DeclaredType, TypeContext, TypeDescriptor, TypeRole, Value};
use std::sync::atomic::AtomicBool;
fn val<'a>(n: i64, g: &mut RequestGrant<'a>) -> Value<'a> {
    Value::Integer(BigInt::from_i64(n, g).unwrap())
}
fn id(x: u8) -> [u8; 16] {
    [x; 16]
}
fn budget(n: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, n)
        .with(Dimension::RetainedBytes, n)
        .with(Dimension::WorkUnits, n)
        .with(Dimension::InputBytes, n)
}
fn eq(v: &Value<'_>, n: i64, g: &mut RequestGrant<'_>, d: TypeDescriptor) {
    let x = Value::Integer(BigInt::from_i64(n, g).unwrap());
    assert!(samueldb_types::compare_keys(d, v, &x, g).unwrap().is_eq());
    x.release_checked().unwrap()
}
fn test(g: &mut RequestGrant<'_>, c: &AtomicBool, d: TypeDescriptor) {
    use samueldb_model::vector::*;
    let a = [val(9007199254740993, g), val(-1, g)];
    let b = [val(9007199254740992, g), val(3, g)];
    let zero = val(0, g);
    let axes = [id(3), id(4)];
    let s = Space {
        scope: id(1),
        identity: id(2),
        version: 1,
        coordinate: d,
        axes: &axes,
    };
    let v = construct(s, s, &a, g, c).unwrap();
    let w = construct(s, s, &b, g, c).unwrap();
    let score = squared_l2(&v, &w, &zero, g, c).unwrap();
    eq(&score, 17, g, d);
    score.release_checked().unwrap();
    assert!(construct(s, s, &a[..1], g, c).is_err());
    let p = EmbeddingSource {
        scope: id(1),
        identity: id(8),
        version: 1,
        model: id(9),
        model_version: 2,
    };
    assert!(attach(
        &s,
        p,
        EmbeddingSource {
            model_version: 3,
            ..p
        },
        &v,
        g,
        c
    )
    .is_err());
    assert_eq!(attach(&s, p, p, &v, g, c).unwrap().source(), p);
    c.store(true, std::sync::atomic::Ordering::Release);
    assert!(squared_l2(&v, &w, &zero, g, c).is_err());
    c.store(false, std::sync::atomic::Ordering::Release);
    v.release_checked().unwrap();
    w.release_checked().unwrap();
    for x in a.into_iter().chain(b).chain([zero]) {
        x.release_checked().unwrap()
    }
    println!("PASS exact wide Integer L2=17, shape mismatch, provenance and cancellation");
}
fn main() {
    let ledger = ResourceLedger::new(budget(10_000_000));
    let mut g = ledger.admit(Estimate::known(budget(1_000_000))).unwrap();
    let c = AtomicBool::new(false);
    {
        use samueldb_core::capability::{negotiate, CapabilityRequest};
        use samueldb_registry::{
            Descriptor, LocalScope, Registry, ReviewedStaticRecord, SemanticEvidence,
        };
        let rg = ledger.admit(Estimate::known(budget(100_000))).unwrap();
        let mut registry = Registry::new(rg, 2).unwrap();
        let mut auth = registry.bootstrap().unwrap();
        let descriptor = Descriptor::local_g1v([1; 32], [2; 32]);
        let scope = LocalScope::from_reviewed_label([3; 16]);
        let reviewed = ReviewedStaticRecord {
            descriptor,
            scope,
            semantic_evidence: SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
        };
        let a = auth
            .prepare_static(&(), descriptor, scope, reviewed)
            .unwrap();
        let _b = auth.bind_approved_static(a, 0).unwrap();
        let effective = negotiate(
            CapabilityRequest::volatile(&[], &[]),
            scope,
            &auth.view().unwrap(),
            &mut g,
        )
        .unwrap()
        .effective();
        let d = TypeDescriptor::bind(
            TypeContext::from_effective(effective).unwrap(),
            DeclaredType::Integer,
            TypeRole::Key,
        )
        .unwrap();
        test(&mut g, &c, d);
    }
    g.release_checked().unwrap();
}
