#![forbid(unsafe_code)]
//! DOC1 typed carrier demonstration only: no Model patch or storage authority.
use samueldb_core::capability::{negotiate, CapabilityRequest};
use samueldb_error::Result;
use samueldb_numeric::BigInt;
use samueldb_registry::{Descriptor, LocalScope, Registry, ReviewedStaticRecord, SemanticEvidence};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
use samueldb_types::{
    CheckedText, DeclaredType, DocDescInput, DocDescInputKind, DocDescriptor, DocMemberInput,
    DocNodeInput, DocNodeState, DocObjectInput, DocState, DocValue, Presence, TypeContext,
    TypeDescriptor, TypeRole, Value,
};
fn quantities(n: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, n)
        .with(Dimension::RetainedBytes, n)
        .with(Dimension::WorkUnits, n)
        .with(Dimension::InputBytes, n)
}
fn main() -> Result<()> {
    let ledger = ResourceLedger::new(quantities(3_000_000));
    let mut registry = Registry::new(ledger.admit(Estimate::known(quantities(100_000)))?, 2)?;
    let mut auth = registry.bootstrap()?;
    let scope = LocalScope::from_reviewed_label([1; 16]);
    let descriptor = Descriptor::local_g1v([2; 32], [3; 32]);
    let reviewed = ReviewedStaticRecord {
        descriptor,
        scope,
        semantic_evidence: SemanticEvidence {
            read_semantics: true,
            write_semantics: true,
            key_order_semantics: true,
        },
    };
    let offer = auth.prepare_static(&(), descriptor, scope, reviewed)?;
    let _bound = auth.bind_approved_static(offer, 0)?;
    let mut g = ledger.admit(Estimate::known(quantities(1_000_000)))?;
    let context = TypeContext::from_effective(
        negotiate(
            CapabilityRequest::volatile(&[], &[]),
            scope,
            &auth.view()?,
            &mut g,
        )?
        .effective(),
    )?;
    let scalar = TypeDescriptor::bind(
        context,
        DeclaredType::Integer,
        TypeRole::Field { nullable: false },
    )?;
    let nullable = TypeDescriptor::bind(
        context,
        DeclaredType::Integer,
        TypeRole::Field { nullable: true },
    )?;
    let a = CheckedText::from_str("a", &mut g)?;
    let b = CheckedText::from_str("b", &mut g)?;
    let c = CheckedText::from_str("c", &mut g)?;
    let unknown = CheckedText::from_str("unknown", &mut g)?;
    let members = [
        DocMemberInput {
            name: &a,
            child: 0,
            optional: false,
        },
        DocMemberInput {
            name: &b,
            child: 1,
            optional: true,
        },
        DocMemberInput {
            name: &c,
            child: 3,
            optional: false,
        },
    ];
    let desc = DocDescriptor::new(
        context,
        &[
            DocDescInput {
                nullable: true,
                kind: DocDescInputKind::Scalar(nullable),
            },
            DocDescInput {
                nullable: false,
                kind: DocDescInputKind::Scalar(scalar),
            },
            DocDescInput {
                nullable: false,
                kind: DocDescInputKind::Scalar(scalar),
            },
            DocDescInput {
                nullable: false,
                kind: DocDescInputKind::Seq(2),
            },
            DocDescInput {
                nullable: false,
                kind: DocDescInputKind::Object(&members),
            },
        ],
        &mut g,
        &mut || Ok(()),
    )?;
    let seven = Value::Integer(BigInt::from_i64(7, &mut g)?);
    let wide = Value::Integer(BigInt::from_i64(9007199254740993, &mut g)?);
    let object = [
        DocObjectInput { name: &a, child: 0 },
        DocObjectInput { name: &c, child: 3 },
    ];
    let inputs = [
        DocNodeInput {
            descriptor: 0,
            state: DocNodeState::Null,
        },
        DocNodeInput {
            descriptor: 2,
            state: DocNodeState::Scalar(&seven),
        },
        DocNodeInput {
            descriptor: 2,
            state: DocNodeState::Scalar(&wide),
        },
        DocNodeInput {
            descriptor: 3,
            state: DocNodeState::Seq(&[1, 2]),
        },
        DocNodeInput {
            descriptor: 4,
            state: DocNodeState::Object(&object),
        },
    ];
    let tree = DocValue::new(&desc, &inputs, &mut g, &mut || Ok(()))?;
    let root = tree.root();
    let Presence::Present(a_view) = root.member(&a, &mut g)? else {
        panic!("a required")
    };
    assert!(matches!(a_view.state(), DocState::Null));
    assert!(matches!(root.member(&b, &mut g)?, Presence::Missing));
    assert!(root.member(&unknown, &mut g).is_err());
    let Presence::Present(seq) = root.member(&c, &mut g)? else {
        panic!("c required")
    };
    assert_eq!(seq.seq_len(&mut g)?, 2);
    let index = BigInt::from_u64(1, &mut g)?;
    let limit = BigInt::from_u64(2, &mut g)?;
    let Presence::Present(elem) = seq.seq_index(&index, &mut g)? else {
        panic!("index 1")
    };
    let DocState::Scalar(Value::Integer(value)) = elem.state() else {
        panic!("integer")
    };
    assert_eq!(value.limbs(), &[1, 2097152]);
    assert!(matches!(seq.seq_index(&limit, &mut g)?, Presence::Missing));
    index.release_checked()?;
    limit.release_checked()?;
    // Required member omitted; undeclared member is an error rather than absent.
    let bad_object = [DocObjectInput { name: &c, child: 3 }];
    let bad = [
        DocNodeInput {
            descriptor: 0,
            state: DocNodeState::Null,
        },
        DocNodeInput {
            descriptor: 2,
            state: DocNodeState::Scalar(&seven),
        },
        DocNodeInput {
            descriptor: 2,
            state: DocNodeState::Scalar(&wide),
        },
        DocNodeInput {
            descriptor: 3,
            state: DocNodeState::Seq(&[1, 2]),
        },
        DocNodeInput {
            descriptor: 4,
            state: DocNodeState::Object(&bad_object),
        },
    ];
    assert!(DocValue::new(&desc, &bad, &mut g, &mut || Ok(())).is_err());
    let bad_object = [
        DocObjectInput { name: &a, child: 0 },
        DocObjectInput {
            name: &unknown,
            child: 3,
        },
    ];
    let bad = [
        DocNodeInput {
            descriptor: 0,
            state: DocNodeState::Null,
        },
        DocNodeInput {
            descriptor: 2,
            state: DocNodeState::Scalar(&seven),
        },
        DocNodeInput {
            descriptor: 2,
            state: DocNodeState::Scalar(&wide),
        },
        DocNodeInput {
            descriptor: 3,
            state: DocNodeState::Seq(&[1, 2]),
        },
        DocNodeInput {
            descriptor: 4,
            state: DocNodeState::Object(&bad_object),
        },
    ];
    assert!(DocValue::new(&desc, &bad, &mut g, &mut || Ok(())).is_err());
    println!("synthetic a=Null, b=Missing, c[1]=9007199254740993, c[2]=Missing");
    tree.release_checked()?;
    desc.release_checked()?;
    seven.release_checked()?;
    wide.release_checked()?;
    for s in [a, b, c, unknown] {
        s.release_checked()?;
    }
    g.release_checked()?;
    Ok(())
}
