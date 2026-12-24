//! G1-V checked scalar decoder finite corpus; no product calls, grants or live data.
#![forbid(unsafe_code)]
#[cfg(any(
    feature = "fuzz-g1v-numeric",
    feature = "fuzz-w1-inert",
    feature = "fuzz-sdl0"
))]
compile_error!("Select exactly one reference fuzz cell");
use samueldb_core::capability::{negotiate, Capability, CapabilityRequest};
use samueldb_encoding::{
    admit, AdmittedCodec, CodecRequest, Direction, G1vTypedDecoder, ScopeStatus,
};
use samueldb_error::ErrorCode;
use samueldb_numeric::Sign;
use samueldb_registry::{Descriptor, LocalScope, Registry, ReviewedStaticRecord, SemanticEvidence};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_types::{DeclaredType, TypeContext, TypeDescriptor, TypeRole, Value};

fn bounds(input: u64, work: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::InputBytes, input)
        .with(Dimension::WorkUnits, work)
        .with(Dimension::MemoryBytes, 32768)
        .with(Dimension::RetainedBytes, 32768)
        .with(Dimension::NestingDepth, 8)
}
fn with_context(run: impl FnOnce(TypeContext)) {
    let q = bounds(64, 10000);
    let ledger = ResourceLedger::new(q);
    let bytes = Registry::required_book_bytes(1).unwrap();
    let book = ledger
        .admit(Estimate::known(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, bytes)
                .with(Dimension::RetainedBytes, bytes)
                .with(Dimension::WorkUnits, 1),
        ))
        .unwrap();
    let mut registry = Registry::new(book, 1).unwrap();
    let mut bootstrap = registry.bootstrap().unwrap();
    let scope = LocalScope::from_reviewed_label([7; 16]);
    let descriptor = Descriptor::local_g1v([8; 32], [9; 32]);
    // Same inert reviewed static fixture as Core owner tests. The marker is
    // never opened as an EnginePort or used to authorize a live operation.
    let marker = ();
    let approved = bootstrap
        .prepare_static(
            &marker,
            descriptor,
            scope,
            ReviewedStaticRecord {
                descriptor,
                scope,
                semantic_evidence: SemanticEvidence {
                    read_semantics: true,
                    write_semantics: true,
                    key_order_semantics: true,
                },
            },
        )
        .unwrap();
    let binding = bootstrap.bind_approved_static(approved, 0).unwrap();
    let view = bootstrap.view().unwrap();
    let mut g = ledger
        .admit(Estimate::known(
            Quantities::ZERO.with(Dimension::WorkUnits, 2),
        ))
        .unwrap();
    let selected = negotiate(
        CapabilityRequest::volatile(&[Capability::TypedRead, Capability::ExactKeys], &[]),
        scope,
        &view,
        &mut g,
    )
    .unwrap();
    let ctx = TypeContext::from_effective(selected.effective()).unwrap();
    g.release_checked().unwrap();
    run(ctx);
    bootstrap.retire(binding.generation()).unwrap();
}
#[derive(Clone, Copy)]
enum Oracle {
    Zero,
    Wide,
    Third,
    Text,
}
const CASES: &[(&[u8], DeclaredType, Oracle)] = &[
    (&[3, 1, 0], DeclaredType::Integer, Oracle::Zero),
    (
        &[3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1],
        DeclaredType::Integer,
        Oracle::Wide,
    ),
    (
        &[5, 8, 3, 2, 1, 1, 3, 2, 1, 3],
        DeclaredType::Rational,
        Oracle::Third,
    ),
    (&[6, 2, b'a', b'b'], DeclaredType::Text, Oracle::Text),
];
fn check(value: &Value<'_>, oracle: Oracle, g: &mut RequestGrant<'_>) {
    match (value, oracle) {
        (Value::Integer(n), Oracle::Zero) => {
            assert_eq!(n.sign(), Sign::Zero);
            assert!(n.limbs().is_empty());
        }
        (Value::Integer(n), Oracle::Wide) => {
            assert_eq!(n.sign(), Sign::Positive);
            assert_eq!(n.limbs(), &[1, 0x00200000]);
        }
        (Value::Rational(r), Oracle::Third) => {
            assert_eq!(r.numerator().sign(), Sign::Positive);
            assert_eq!(r.numerator().limbs(), &[1]);
            assert_eq!(r.denominator().sign(), Sign::Positive);
            assert_eq!(r.denominator().limbs(), &[3]);
        }
        (Value::Text(t), Oracle::Text) => assert_eq!(t.as_str(g).unwrap(), "ab"),
        _ => panic!("unexpected scalar"),
    }
}
enum Expect {
    Valid(Oracle),
    Invalid,
    Resource,
    Mutated,
}
fn observe(
    route: &AdmittedCodec,
    desc: TypeDescriptor,
    bytes: &[u8],
    expect: Expect,
    input: u64,
    work: u64,
) {
    let q = bounds(input, work);
    let ledger = ResourceLedger::new(q);
    let mut g = ledger.admit(Estimate::known(q)).unwrap();
    let result = G1vTypedDecoder::decode_scalar(route, desc, bytes, &mut g);
    match (result, expect) {
        (Ok(v), Expect::Valid(o)) => {
            assert_eq!(v.consumed(), bytes.len());
            check(v.value(), o, &mut g);
            v.into_value().release_checked().unwrap();
        }
        (Ok(v), Expect::Mutated) => {
            assert_eq!(v.consumed(), bytes.len());
            v.into_value().release_checked().unwrap();
        }
        (Err(e), Expect::Invalid) => assert_eq!(e.code(), ErrorCode::InvalidValue),
        (Err(e), Expect::Resource) => assert_eq!(e.code(), ErrorCode::ResourceExhausted),
        (Err(_), Expect::Mutated) => {}
        _ => panic!("unexpected classification: {bytes:?}"),
    }
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn literal_full_extent_and_finite_mutations() {
    with_context(corpus);
}
fn corpus(ctx: TypeContext) {
    let budget = bounds(64, 10000);
    let ledger = ResourceLedger::new(budget);
    let mut generation = ledger.admit(Estimate::known(budget)).unwrap();
    let route = admit(
        ScopeStatus::Admitted,
        CodecRequest::G1vScalar,
        Direction::Decode,
    )
    .unwrap();
    for &(seed, ty, oracle) in CASES {
        let desc = TypeDescriptor::bind(ctx, ty, TypeRole::KvValue).unwrap();
        observe(&route, desc, seed, Expect::Valid(oracle), 64, 10000);
        for n in 0..seed.len() {
            observe(&route, desc, &seed[..n], Expect::Invalid, 64, 10000);
        }
        generation.consume_work((seed.len() + 1) as u64).unwrap();
        let mut extended = [0u8; 16];
        extended[..seed.len()].copy_from_slice(seed);
        observe(
            &route,
            desc,
            &extended[..seed.len() + 1],
            Expect::Invalid,
            64,
            10000,
        );
        for n in 0..seed.len() {
            for bit in 0..8 {
                generation.consume_work((seed.len() + 1) as u64).unwrap();
                let mut mutation = [0u8; 16];
                mutation[..seed.len()].copy_from_slice(seed);
                mutation[n] ^= 1 << bit;
                observe(
                    &route,
                    desc,
                    &mutation[..seed.len()],
                    Expect::Mutated,
                    64,
                    10000,
                );
            }
        }
        observe(
            &route,
            desc,
            seed,
            Expect::Resource,
            (seed.len() - 1) as u64,
            10000,
        );
    }
    let integer = TypeDescriptor::bind(ctx, DeclaredType::Integer, TypeRole::KvValue).unwrap();
    observe(&route, integer, &[3, 2, 0, 0], Expect::Invalid, 64, 10000);
    observe(&route, integer, &[9, 0], Expect::Invalid, 64, 10000);
    let text = TypeDescriptor::bind(ctx, DeclaredType::Text, TypeRole::KvValue).unwrap();
    observe(
        &route,
        text,
        &[6, 0x81, 0, b'a'],
        Expect::Invalid,
        64,
        10000,
    );
    assert_eq!(
        admit(
            ScopeStatus::Admitted,
            CodecRequest::WiderMap,
            Direction::Decode
        )
        .unwrap_err()
        .code(),
        ErrorCode::Unsupported
    );
    generation.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
