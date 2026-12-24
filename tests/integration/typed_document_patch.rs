use crate::fixture_verification::with_fixture;
use samueldb_core::RequestGrant;
use samueldb_numeric::BigInt;
use samueldb_types::{TypeDescriptor, Value};
use std::sync::atomic::AtomicBool;
fn val<'a>(n: i64, g: &mut RequestGrant<'a>) -> Value<'a> {
    Value::Integer(BigInt::from_i64(n, g).unwrap())
}
fn id(x: u8) -> [u8; 16] {
    [x; 16]
}
fn eq(v: &Value<'_>, n: i64, g: &mut RequestGrant<'_>, d: TypeDescriptor) {
    let x = val(n, g);
    assert!(samueldb_types::compare_keys(d, v, &x, g).unwrap().is_eq());
    x.release_checked().unwrap()
}
fn test(g: &mut RequestGrant<'_>, c: &AtomicBool, d: TypeDescriptor) {
    use crate::document::*;
    use samueldb_types::*;
    let name = CheckedText::from_str("n", g).unwrap();
    let leaf = CheckedText::from_str("k", g).unwrap();
    let name2 = CheckedText::from_str("x", g).unwrap();
    let v = val(1, g);
    let v2 = val(2, g);
    let v3 = val(3, g);
    let negative = val(-1, g);
    let scalar = TypeDescriptor::bind(
        d.context(),
        DeclaredType::Integer,
        TypeRole::Field { nullable: false },
    )
    .unwrap();
    let child = [DocMemberInput {
        name: &leaf,
        child: 0,
        optional: false,
    }];
    // Each descriptor child has a unique parent in the flat declared tree: separate x scalar.
    let root = [
        DocMemberInput {
            name: &name,
            child: 1,
            optional: false,
        },
        DocMemberInput {
            name: &name2,
            child: 2,
            optional: false,
        },
    ];
    let desc = DocDescriptor::new(
        d.context(),
        &[
            DocDescInput {
                nullable: false,
                kind: DocDescInputKind::Scalar(scalar),
            },
            DocDescInput {
                nullable: true,
                kind: DocDescInputKind::Object(&child),
            },
            DocDescInput {
                nullable: false,
                kind: DocDescInputKind::Scalar(scalar),
            },
            DocDescInput {
                nullable: false,
                kind: DocDescInputKind::Object(&root),
            },
        ],
        g,
        &mut || Ok(()),
    )
    .unwrap();
    let obj = [
        DocObjectInput {
            name: &name,
            child: 0,
        },
        DocObjectInput {
            name: &name2,
            child: 1,
        },
    ];
    let tree = DocValue::new(
        &desc,
        &[
            DocNodeInput {
                descriptor: 1,
                state: DocNodeState::Null,
            },
            DocNodeInput {
                descriptor: 2,
                state: DocNodeState::Scalar(&v),
            },
            DocNodeInput {
                descriptor: 3,
                state: DocNodeState::Object(&obj),
            },
        ],
        g,
        &mut || Ok(()),
    )
    .unwrap();
    let basis = DocumentBasis {
        scope: id(1),
        identity: id(2),
        revision: 3,
        descriptor: id(4),
        descriptor_version: 1,
    };
    let doc = Document::bind(basis, basis, &desc, &tree, g, c).unwrap();
    let n = [PathStep::Member(&name)];
    let nk = [PathStep::Member(&name), PathStep::Member(&leaf)];
    let x = [PathStep::Member(&name2)];

    let permissions = [
        PathPermission {
            basis,
            use_kind: PathUse::Read,
            allowed_prefix: &[],
        },
        PathPermission {
            basis,
            use_kind: PathUse::Read,
            allowed_prefix: &n,
        },
        PathPermission {
            basis,
            use_kind: PathUse::Read,
            allowed_prefix: &nk,
        },
        PathPermission {
            basis,
            use_kind: PathUse::Read,
            allowed_prefix: &x,
        },
    ];
    assert!(matches!(
        resolve(&doc, &n, &permissions, d, g, c).unwrap(),
        Presence::Null
    ));
    assert!(matches!(
        resolve(&doc, &nk, &permissions, d, g, c).unwrap(),
        Presence::Missing
    ));
    assert!(resolve(&doc, &nk, &permissions[..2], d, g, c).is_err());
    {
        let permissions_set = [
            PathPermission {
                basis,
                use_kind: PathUse::Set,
                allowed_prefix: &[],
            },
            PathPermission {
                basis,
                use_kind: PathUse::Set,
                allowed_prefix: &x,
            },
        ];
        let s = [
            Set {
                route: &x,
                replacement: &v2,
            },
            Set {
                route: &x,
                replacement: &v3,
            },
        ];
        let proposal = propose_set(&doc, basis, &s, &permissions_set, d, g, c).unwrap();
        let changed = Document::bind(basis, basis, &desc, proposal.value(), g, c).unwrap();
        let Presence::Present(vv) = resolve(&changed, &x, &permissions, d, g, c).unwrap() else {
            panic!()
        };
        let DocState::Scalar(vv) = vv.state() else {
            panic!()
        };
        eq(vv, 3, g, d);
        let Presence::Present(vv) = resolve(&doc, &x, &permissions, d, g, c).unwrap() else {
            panic!()
        };
        let DocState::Scalar(vv) = vv.state() else {
            panic!()
        };
        eq(vv, 1, g, d);
        let bad = [
            Set {
                route: &x,
                replacement: &Value::Null,
            },
            Set {
                route: &x,
                replacement: &v3,
            },
        ];
        assert!(propose_set(&doc, basis, &bad, &permissions_set, d, g, c).is_err());
        proposal.release_checked().unwrap();
    }
    tree.release_checked().unwrap();
    desc.release_checked().unwrap();
    for t in [name, leaf, name2] {
        t.release_checked().unwrap()
    }
    for x in [v, v2, v3, negative] {
        x.release_checked().unwrap()
    }
    println!("PASS typed DOC Null/Missing/denied full-prefix; selected Set ordered replacement preserves original and validates superseded invalid operation");
}
#[test]
fn actual_registered_model_fixture() {
    with_fixture(test);
}
