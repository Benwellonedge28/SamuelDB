//! Registered G1-V defensive CV1 tests. Structural capability negotiation only;
//! no provider open or ordinary database access. Independent literal wire vectors.
#![forbid(unsafe_code)]

use samueldb_core::capability::{negotiate, Capability, CapabilityRequest};
use samueldb_encoding::{admit, CodecRequest, Direction, G1vTypedDecoder, ScopeStatus};
use samueldb_error::ErrorCode;
use samueldb_registry::{Descriptor, LocalScope, Registry, ReviewedStaticRecord, SemanticEvidence};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
use samueldb_types::{DeclaredType, TypeContext, TypeDescriptor, TypeRole, Value};

fn budget(input: u64, work: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, 4096)
        .with(Dimension::RetainedBytes, 4096)
        .with(Dimension::WorkUnits, work)
        .with(Dimension::InputBytes, input)
        .with(Dimension::NestingDepth, 4)
}

fn with_context(check: impl FnOnce(TypeContext)) {
    let q = budget(512, 8192);
    let ledger = ResourceLedger::new(
        budget(1024, 16_384)
            .with(Dimension::MemoryBytes, 8192)
            .with(Dimension::RetainedBytes, 8192),
    );
    let mut registry = Registry::new(ledger.admit(Estimate::known(q)).unwrap(), 1).unwrap();
    let mut owner = registry.bootstrap().unwrap();
    let scope = LocalScope::from_reviewed_label([7; 16]);
    let descriptor = Descriptor::local_g1v([1; 32], [2; 32]);
    // Reviewed inert test descriptor, not a callable provider. No lease acquired.
    let inert = ();
    let prepared = owner
        .prepare_static(
            &inert,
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
    let _binding = owner.bind_approved_static(prepared, 0).unwrap();
    let mut grant = ledger
        .admit(Estimate::known(
            Quantities::ZERO.with(Dimension::WorkUnits, 16),
        ))
        .unwrap();
    let caps = negotiate(
        CapabilityRequest::volatile(&[Capability::TypedRead, Capability::ExactKeys], &[]),
        scope,
        &owner.view().unwrap(),
        &mut grant,
    )
    .unwrap();
    let context = TypeContext::from_effective(caps.effective()).unwrap();
    grant.release_checked().unwrap();
    assert_eq!(owner.usage().unwrap().adopted, 0);
    check(context);
    assert_eq!(owner.usage().unwrap().adopted, 0);
    owner.retire(1).unwrap();
}

#[test]
fn independent_canonical_values_and_malformed_scalar_no_publication() {
    with_context(|ctx| {
        let decoder = admit(
            ScopeStatus::Admitted,
            CodecRequest::G1vScalar,
            Direction::Decode,
        )
        .unwrap();
        let q = budget(512, 8192);
        let ledger = ResourceLedger::new(budget(8192, 1_000_000));
        let descriptor = |kind| TypeDescriptor::bind(ctx, kind, TypeRole::KvValue).unwrap();
        for (kind, bytes) in [
            (DeclaredType::Integer, &[3, 1, 0][..]),
            (DeclaredType::Text, &[6, 2, b'a', b'b'][..]),
        ] {
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            let value =
                G1vTypedDecoder::decode_scalar(&decoder, descriptor(kind), bytes, &mut g).unwrap();
            assert_eq!(value.consumed(), bytes.len());
            match value.value() {
                Value::Integer(n) => assert!(n.is_zero()),
                Value::Text(t) => assert_eq!(t.as_bytes(), b"ab"),
                _ => panic!("unexpected typed scalar"),
            }
            value.into_value().release_checked().unwrap();
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }

        // Noncanonical zero, nonminimal length, truncated UTF-8 body, invalid UTF-8,
        // trailing bytes, wrong descriptor domain. No encoder-generated oracle.
        let cases = [
            (DeclaredType::Integer, &[3, 2, 0, 0][..]),
            (DeclaredType::Text, &[6, 0x81, 0, b'a'][..]),
            (DeclaredType::Text, &[6, 2, b'a'][..]),
            (DeclaredType::Text, &[6, 1, 0xff][..]),
            (DeclaredType::Text, &[6, 1, b'a', 0][..]),
            (DeclaredType::Integer, &[6, 1, b'a'][..]),
        ];
        for (kind, bytes) in cases {
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            let result = G1vTypedDecoder::decode_scalar(&decoder, descriptor(kind), bytes, &mut g);
            assert_eq!(result.err().unwrap().code(), ErrorCode::InvalidValue);
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    });
}

#[test]
fn huge_declared_length_requires_observed_prefix_and_never_allocates() {
    with_context(|ctx| {
        let decoder = admit(
            ScopeStatus::Admitted,
            CodecRequest::G1vScalar,
            Direction::Decode,
        )
        .unwrap();
        let text = TypeDescriptor::bind(ctx, DeclaredType::Text, TypeRole::KvValue).unwrap();
        let bytes = [6, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 2];
        let total = budget(512, 8192);
        let ledger = ResourceLedger::new(budget(8192, 1_000_000));
        for (q, expected) in [
            (total, ErrorCode::InvalidValue),
            (budget(4, 8192), ErrorCode::ResourceExhausted),
            (budget(512, 4), ErrorCode::ResourceExhausted),
        ] {
            let mut g = ledger.admit(Estimate::known(q)).unwrap();
            let result = G1vTypedDecoder::decode_scalar(&decoder, text, &bytes, &mut g);
            assert_eq!(result.err().unwrap().code(), expected);
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    });
}
