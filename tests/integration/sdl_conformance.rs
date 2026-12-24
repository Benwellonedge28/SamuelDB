#![forbid(unsafe_code)]
// Independent selected SDL-only host acceptance. Uses the real immutable
// Registry/Transaction/Storage/Core path, not mocked metadata or result release.
#[cfg(feature = "sdl0-q0")]
use samueldb_core::{
    capability::{Capability, CapabilityRequest},
    context::{LocalContext, Namespace, SyntheticPrincipal},
    database::{open_volatile, ReadMode},
    database_builder::DatabaseBuilder,
    database_id::HostRootIdentity,
    lifecycle::{CloseDeadline, DrainObservation},
    Q0CancellationObservation, SyntheticQ0ReleaseObserver,
};
#[cfg(feature = "sdl0-q0")]
use samueldb_error::ErrorCode;
#[cfg(feature = "sdl0-q0")]
use samueldb_model::{
    CheckedText, CreationSpec, DeclaredType, FieldDeclaration, FieldRole, FieldSpec, FieldValue,
    FieldValues, G1vWriteRequest, G1vWriteResult, ObjectRef, OwnedCreationSpec, Record,
    RecordLayout, RowOrValue, TypeContext, Value,
};
#[cfg(feature = "sdl0-q0")]
use samueldb_numeric::{BigDecimal, BigInt, BigRational, Sign};
#[cfg(feature = "sdl0-q0")]
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
#[cfg(feature = "sdl0-q0")]
use samueldb_query::{Q0Domain, Q0NamedArgument, Q0ReferenceExecutor, Q0Statement};
#[cfg(feature = "sdl0-q0")]
use samueldb_registry::{
    Descriptor, LocalScope, Q0ConformanceEvidence, Registry, ReviewedQ0StaticRecord, Role,
    SemanticEvidence,
};
#[cfg(feature = "sdl0-q0")]
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
#[cfg(feature = "sdl0-q0")]
use samueldb_sdl::parse_sdl0;
#[cfg(feature = "sdl0-q0")]
use samueldb_security::{
    Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet, Q0FieldGrant, Q0FieldPolicy,
    Q0FieldUse, Q0FieldUses, Q0RelationGrant,
};
#[cfg(feature = "sdl0-q0")]
use samueldb_storage_api::BoundG1vEncoder;
#[cfg(feature = "sdl0-q0")]
use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};
#[cfg(feature = "sdl0-q0")]
use samueldb_transaction::{AdapterBudget, Q0Adapter, VolatileAdapter};
#[cfg(feature = "sdl0-q0")]
use samueldb_types::LayoutIdentity;

#[cfg(feature = "sdl0-q0")]
fn quantities(n: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, n)
        .with(Dimension::RetainedBytes, n)
        .with(Dimension::InputBytes, n)
        .with(Dimension::OutputBytes, n)
        .with(Dimension::BufferedRows, n)
        .with(Dimension::WorkUnits, n)
        .with(Dimension::NestingDepth, 64)
        .with(Dimension::DurationTicks, 1000)
}
#[cfg(feature = "sdl0-q0")]
fn ledger() -> ResourceLedger {
    ResourceLedger::new(
        quantities(1_000_000_000)
            .with(Dimension::NestingDepth, 100_000)
            .with(Dimension::DurationTicks, 1_000_000),
    )
}
#[cfg(feature = "sdl0-q0")]
fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
    l.admit(Estimate::known(quantities(4_000_000))).unwrap()
}
#[cfg(feature = "sdl0-q0")]
fn object<'p, 'a>(l: &'a ResourceLedger, name: &str) -> ObjectRef<'p, 'a> {
    ObjectRef::ExactName(CheckedText::from_str(name, &mut grant(l)).unwrap())
}
#[cfg(feature = "sdl0-q0")]
fn integer(l: &ResourceLedger, n: i64) -> Value<'_> {
    Value::Integer(BigInt::from_i64(n, &mut grant(l)).unwrap())
}
#[cfg(feature = "sdl0-q0")]
fn integer_value(v: &Value<'_>) -> i128 {
    let Value::Integer(n) = v else {
        panic!("expected integer")
    };
    let magnitude = n
        .limbs()
        .iter()
        .rev()
        .fold(0_i128, |m, &x| (m << 32) + i128::from(x));
    if n.sign() == Sign::Negative {
        -magnitude
    } else {
        magnitude
    }
}
#[cfg(feature = "sdl0-q0")]
fn full_actions() -> ActionSet {
    ActionSet::empty()
        .with(Action::OpenVolatile)
        .with(Action::BeginRead)
        .with(Action::BeginWrite)
        .with(Action::CreateRelation)
        .with(Action::CreateKV)
        .with(Action::Get)
        .with(Action::Scan)
        .with(Action::Put)
        .with(Action::Delete)
        .with(Action::CommitWrite)
}

#[cfg(feature = "sdl0-q0")]
fn decimal(l: &ResourceLedger, c: i64, e: i64) -> Value<'_> {
    Value::Decimal(
        BigDecimal::new(
            &BigInt::from_i64(c, &mut grant(l)).unwrap(),
            &BigInt::from_i64(e, &mut grant(l)).unwrap(),
            &mut grant(l),
        )
        .unwrap(),
    )
}
#[cfg(feature = "sdl0-q0")]
fn rational(l: &ResourceLedger, n: i64, d: i64) -> Value<'_> {
    Value::Rational(
        BigRational::new(
            &BigInt::from_i64(n, &mut grant(l)).unwrap(),
            &BigInt::from_i64(d, &mut grant(l)).unwrap(),
            &mut grant(l),
        )
        .unwrap(),
    )
}
#[cfg(feature = "sdl0-q0")]
fn text<'v>(v: &'v Value<'_>) -> &'v [u8] {
    match v {
        Value::Text(t) => t.as_bytes(),
        _ => panic!("expected text"),
    }
}

// Test-only static owner fixture. No replacement EnginePort or metadata,
// evaluator, authority callback, result gate, or alternative scanner.
#[cfg(feature = "sdl0-q0")]
macro_rules! fixture {
    ($l:ident,$auth:ident,$db:ident,$old:ident,$read:ident,$observer:ident,$allow_active:expr) => {
        let $l = ledger();
        let mut registry = Registry::new(grant(&$l), 8).unwrap();
        let mut $auth = registry.bootstrap().unwrap();
        let boot = $auth.view().unwrap();
        let scope = LocalScope::from_reviewed_label([7; 16]);
        let ctx = LocalContext::new(
            SyntheticPrincipal::from_host_label([8; 16]).unwrap(),
            scope,
            Namespace::Main,
            1,
        );
        let clock = SyntheticClock::new(1);
        let owner = ProviderOwner::new();
        let $observer = SyntheticQ0ReleaseObserver::new(std::time::Duration::from_secs(5));
        let store = MemoryStore::new(
            HostRootIdentity::from_registry_view(&boot),
            &owner,
            &clock,
            MemoryCapacity {
                roots: 16,
                pins: 16,
                borrows: 16,
            },
        )
        .unwrap();
        let hd = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
        let phost = VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory])
            .unwrap();
        let pr = Q0FieldUses::empty()
            .with(Q0FieldUse::Projection)
            .with(Q0FieldUse::Predicate);
        let fields_grant = [
            Q0FieldGrant::new(1_u128.to_be_bytes(), pr.with(Q0FieldUse::PrimaryOrder)),
            Q0FieldGrant::new(2_u128.to_be_bytes(), pr),
            Q0FieldGrant::new(3_u128.to_be_bytes(), pr),
            Q0FieldGrant::new(4_u128.to_be_bytes(), pr),
            Q0FieldGrant::new(5_u128.to_be_bytes(), pr),
        ];
        let visible_fields = if $allow_active {
            &fields_grant[..]
        } else {
            &fields_grant[..4]
        };
        let relations = [Q0RelationGrant::new(
            2_u128.to_be_bytes(),
            true,
            true,
            visible_fields,
        )];
        let policy = LocalPolicy::new(
            ctx,
            PermissionSet::new(full_actions(), ObjectScope::AllMain),
        )
        .with_q0_fields(Q0FieldPolicy::new(&relations));
        let budget = |n, ticks| {
            quantities(n)
                .with(Dimension::NestingDepth, 0)
                .with(Dimension::DurationTicks, ticks)
        };
        let adapter = Q0Adapter::new(
            VolatileAdapter::new(
                store,
                HostRootIdentity::from_registry_view(&boot),
                policy,
                BoundG1vEncoder::new(phost.memory_provider()),
                AdapterBudget {
                    catalog_capacity: 8,
                    provider_open: budget(100_000, 0),
                    provider_begin: budget(10_000, 100),
                    member_read: budget(100_000, 100),
                    provider_prepare: budget(100_000, 100),
                    page_limit: 1,
                },
            ),
            Q0ReferenceExecutor::new(),
        )
        .with_synthetic_observer(&$observer)
        .unwrap();
        let descriptor = Descriptor::local_q0_reference([9; 32], [10; 32], [11; 32], [12; 32]);
        let reviewed = ReviewedQ0StaticRecord::new(
            &adapter,
            descriptor,
            scope,
            SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
            Q0ConformanceEvidence {
                field_rights: true,
                exact_drain: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = $auth
            .prepare_q0_static(&adapter, descriptor, scope, reviewed)
            .unwrap();
        let binding = $auth
            .bind_approved_static(approved, boot.generation())
            .unwrap();
        let view = $auth.view().unwrap();
        let open = DatabaseBuilder::validate(
            view.project_same_root(),
            ctx,
            CapabilityRequest::volatile(
                &[
                    Capability::Volatile,
                    Capability::TypedRead,
                    Capability::TypedWrite,
                    Capability::ExactKeys,
                    Capability::TypedQuery,
                ],
                &[],
            ),
            quantities(4_000_000),
            8,
            &mut grant(&$l),
        )
        .unwrap();
        let port = binding
            .acquire(
                &view,
                open.capabilities().offer(),
                Role::LocalEnginePort,
                scope,
                grant(&$l),
            )
            .unwrap();
        let $db = open_volatile(open, port, grant(&$l)).unwrap();

        let columns = [
            FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap(),
            FieldDeclaration::new("price", DeclaredType::Decimal, true, false).unwrap(),
            FieldDeclaration::new("ratio", DeclaredType::Rational, false, false).unwrap(),
            FieldDeclaration::new("label", DeclaredType::Text, false, false).unwrap(),
            FieldDeclaration::new("active", DeclaredType::Boolean, true, false).unwrap(),
        ];
        let spec = OwnedCreationSpec::copy_from(
            CreationSpec::Relation {
                name: "items",
                fields: &columns,
            },
            &mut grant(&$l),
        )
        .unwrap();
        let mut w = $db.begin_write(grant(&$l)).unwrap();
        assert!(matches!(
            w.write(
                G1vWriteRequest::CreateRelation {
                    spec,
                    expected_epoch: 0
                },
                grant(&$l)
            )
            .unwrap(),
            G1vWriteResult::Staged(_)
        ));
        assert_eq!(w.commit(grant(&$l)).unwrap().frontier(), 1);
        w.end_committed().unwrap();

        let identity = $db
            .identity()
            .project_for_host(&$auth.view().unwrap())
            .unwrap();
        let layout_id = LayoutIdentity::projected(
            &identity,
            TypeContext::from_effective($db.effective_capabilities()).unwrap(),
            2_u128.to_be_bytes(),
            1,
        )
        .unwrap();
        let defs = [
            FieldSpec::projected(1_u128.to_be_bytes(), DeclaredType::Integer, false, true).unwrap(),
            FieldSpec::projected(2_u128.to_be_bytes(), DeclaredType::Decimal, true, false).unwrap(),
            FieldSpec::projected(3_u128.to_be_bytes(), DeclaredType::Rational, false, false)
                .unwrap(),
            FieldSpec::projected(4_u128.to_be_bytes(), DeclaredType::Text, false, false).unwrap(),
            FieldSpec::projected(5_u128.to_be_bytes(), DeclaredType::Boolean, true, false).unwrap(),
        ];
        let layout = RecordLayout::validate(&layout_id, &defs, &mut grant(&$l)).unwrap();
        let insert = |key_n, values| {
            let key = integer(&$l, key_n);
            let mut fields = FieldValues::with_capacity(5, &mut grant(&$l)).unwrap();
            fields
                .push(FieldValue::new(
                    FieldRole::projected(&layout_id, 1_u128.to_be_bytes()).unwrap(),
                    integer(&$l, key_n),
                ))
                .unwrap();
            for (i, v) in (2_u128..=5).zip(values) {
                fields
                    .push(FieldValue::new(
                        FieldRole::projected(&layout_id, i.to_be_bytes()).unwrap(),
                        v,
                    ))
                    .unwrap();
            }
            let rec = Record::checked(&layout, fields, &key, &mut grant(&$l)).unwrap();
            let mut w = $db.begin_write(grant(&$l)).unwrap();
            assert!(matches!(
                w.write(
                    G1vWriteRequest::Put {
                        object: object(&$l, "items"),
                        key,
                        row_or_value: RowOrValue::Row(rec)
                    },
                    grant(&$l)
                )
                .unwrap(),
                G1vWriteResult::Staged(_)
            ));
            let f = w.commit(grant(&$l)).unwrap().frontier();
            w.end_committed().unwrap();
            f
        };
        let label = |s: &str| Value::Text(CheckedText::from_str(s, &mut grant(&$l)).unwrap());
        // deliberately non-key-order insertion, with historical cut pre-wide key
        assert_eq!(
            insert(
                256,
                [
                    decimal(&$l, -125, -3),
                    rational(&$l, 1, 2),
                    label("É"),
                    Value::Boolean(false)
                ]
            ),
            2
        );
        assert_eq!(
            insert(
                -1,
                [
                    decimal(&$l, 1230, -2),
                    rational(&$l, 1, 3),
                    label("z"),
                    Value::Boolean(true)
                ]
            ),
            3
        );
        assert_eq!(
            insert(
                2,
                [Value::Null, rational(&$l, -3, 4), label("aa"), Value::Null]
            ),
            4
        );
        let $old = $db.begin_read(ReadMode::Snapshot, grant(&$l)).unwrap();
        assert_eq!(
            insert(
                9_007_199_254_740_993,
                [
                    decimal(&$l, 123, -1),
                    rational(&$l, 1, 3),
                    label("é"),
                    Value::Boolean(true)
                ]
            ),
            5
        );
        let $read = $db.begin_read(ReadMode::Snapshot, grant(&$l)).unwrap();
    };
}
#[cfg(feature = "sdl0-q0")]
macro_rules! finish {
    ($auth:ident,$db:ident,$old:ident,$read:ident) => {{
        $old.end().unwrap();
        $read.end().unwrap();
        assert_eq!(
            $db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!($auth.usage().unwrap().adopted, 0);
    }};
}

// This text-entry macro owns the parser/neutral lifetime and never accepts
// caller-supplied neutral syntax as proof that SDL parsed the text.
#[cfg(feature = "sdl0-q0")]
macro_rules! request {
    ($r:ident,$l:ident,$relation:ident,$text:expr,$args:expr,$budget:expr) => {{
        (|| -> samueldb_error::Result<_> {
            let mut frontend = grant(&$l);
            let parsed = parse_sdl0($text, &mut frontend).map_err(|d| d.error())?;
            let result = (|| {
                let neutral = parsed.lower(&mut frontend).map_err(|d| d.error())?;
                let statement = Q0Statement::from_sdl0_neutral(
                    &$relation,
                    2_u128.to_be_bytes(),
                    &neutral,
                    $args,
                )?;
                $r.query_q0(statement, $budget)
            })();
            let disposed = parsed.release_checked();
            let granted = frontend.release_checked();
            match (result, disposed.and(granted)) {
                (Ok(rows), Ok(())) => Ok(rows),
                (Err(e), Ok(())) => Err(e),
                (Ok(rows), Err(e)) => {
                    samueldb_transaction::release_q0_rows(rows)?;
                    Err(e)
                }
                (_, Err(e)) => Err(e),
            }
        })()
    }};
}

#[test]
#[cfg(feature = "sdl0-q0")]
fn actual_sdl0_exact_numeric_named_order_and_historical_cut() {
    fixture!(l, auth, db, old, read, observer, true);
    let relation = object(&l, "items");
    let price = decimal(&l, 123, -1);
    let lower = integer(&l, 0);
    // Host order x,z differs from syntax occurrence z,x,z.
    let args = [
        Q0NamedArgument {
            name: "x",
            domain: Q0Domain {
                declared: DeclaredType::Integer,
                nullable: false,
            },
            value: &lower,
        },
        Q0NamedArgument {
            name: "z",
            domain: Q0Domain {
                declared: DeclaredType::Decimal,
                nullable: false,
            },
            value: &price,
        },
    ];
    let initial = l.snapshot().unwrap().held();
    let source =
        "FROM ITEMS WHERE (price = $z AND id > $x AND price = $z) OR NOT active SELECT id,label;";
    let rows = request!(read, l, relation, source, &args, grant(&l)).unwrap();
    assert_eq!(rows.as_slice().len(), 2);
    assert_eq!(integer_value(&rows.as_slice()[0].as_slice()[0]), 256);
    assert_eq!(text(&rows.as_slice()[0].as_slice()[1]), "É".as_bytes());
    assert_eq!(
        integer_value(&rows.as_slice()[1].as_slice()[0]),
        9_007_199_254_740_993
    );
    assert_eq!(text(&rows.as_slice()[1].as_slice()[1]), "é".as_bytes());
    drop(rows);
    assert_eq!(l.snapshot().unwrap().held(), initial);
    let prior = request!(old, l, relation, source, &args, grant(&l)).unwrap();
    assert_eq!(prior.as_slice().len(), 1);
    assert_eq!(integer_value(&prior.as_slice()[0].as_slice()[0]), 256);
    drop(prior);
    for (text, key) in [
        ("FROM items WHERE price IS NULL SELECT id", 2_i128),
        (
            "FROM items WHERE id = INT \"9007199254740993\" AND price = DEC \"12.30\" AND label = \"é\" SELECT id",
            9_007_199_254_740_993,
        ),
        ("FROM `items` WHERE ratio = RAT \"2/4\" SELECT id", 256),
    ] {
        let result = request!(read, l, relation, text, &[], grant(&l)).unwrap();
        assert_eq!(result.as_slice().len(), 1);
        assert_eq!(integer_value(&result.as_slice()[0].as_slice()[0]), key);
        drop(result);
        assert_eq!(l.snapshot().unwrap().held(), initial);
    }
    let empty = request!(
        read,
        l,
        relation,
        "FROM items WHERE price = NULL SELECT id",
        &[],
        grant(&l)
    )
    .unwrap();
    assert!(empty.as_slice().is_empty());
    drop(empty);
    assert_eq!(l.snapshot().unwrap().held(), initial);
    finish!(auth, db, old, read);
}

#[test]
#[cfg(feature = "sdl0-q0")]
fn actual_sdl0_pre_scan_refusals_are_atomic_and_policy_private() {
    fixture!(l, auth, db, old, read, observer, false);
    let relation = object(&l, "items");
    let val = integer(&l, 2);
    let args = [Q0NamedArgument {
        name: "x",
        domain: Q0Domain {
            declared: DeclaredType::Integer,
            nullable: false,
        },
        value: &val,
    }];
    let baseline = l.snapshot().unwrap().held();
    for (source, expected) in [
        ("FROM items SELECT id LIMIT", ErrorCode::InvalidValue),
        (
            "FROM items SELECT id; FROM items SELECT id",
            ErrorCode::InvalidValue,
        ),
        ("FROM items SELECT id ORDER BY id", ErrorCode::Unsupported),
        ("FROM items SELECT id LIMIT 0", ErrorCode::Unsupported),
        (
            "FROM items WHERE FALSE AND active SELECT id",
            ErrorCode::Denied,
        ),
        (
            "FROM items WHERE FALSE AND absent SELECT id",
            ErrorCode::Denied,
        ),
        ("FROM `Items` SELECT id", ErrorCode::Denied),
        ("FROM missing SELECT id", ErrorCode::Denied),
        (
            "FROM items WHERE price = INT \"12\" SELECT id",
            ErrorCode::InvalidValue,
        ),
        (
            "FROM items WHERE ratio = RAT \"1/0\" SELECT id",
            ErrorCode::InvalidValue,
        ),
        (
            "FROM items WHERE id = $X SELECT id",
            ErrorCode::InvalidValue,
        ),
    ] {
        let short = l.admit(Estimate::known(quantities(20_000))).unwrap();
        let error = request!(read, l, relation, source, &[], short)
            .err()
            .unwrap();
        assert_eq!(error.code(), expected, "{source}");
        assert_eq!(l.snapshot().unwrap().held(), baseline);
    }
    let baseline = l.snapshot().unwrap().held();
    let hidden = request!(
        read,
        l,
        relation,
        "FROM items WHERE FALSE AND active SELECT id",
        &[],
        grant(&l)
    )
    .err()
    .unwrap();
    let absent = request!(
        read,
        l,
        relation,
        "FROM items WHERE FALSE AND absent SELECT id",
        &[],
        grant(&l)
    )
    .err()
    .unwrap();
    assert_eq!(hidden, absent);
    let duplicate = [
        Q0NamedArgument {
            name: "x",
            domain: Q0Domain {
                declared: DeclaredType::Integer,
                nullable: false,
            },
            value: &val,
        },
        Q0NamedArgument {
            name: "x",
            domain: Q0Domain {
                declared: DeclaredType::Integer,
                nullable: false,
            },
            value: &val,
        },
    ];
    for (src, bindings) in [
        ("FROM items WHERE id = $X SELECT id", &args[..]),
        ("FROM items WHERE id = $x SELECT id", &duplicate[..]),
        ("FROM items SELECT id", &args[..]),
        (
            "FROM items WHERE price = $x AND id = $x SELECT id",
            &args[..],
        ),
    ] {
        let error = request!(read, l, relation, src, bindings, grant(&l))
            .err()
            .unwrap();
        assert_eq!(error.code(), ErrorCode::InvalidValue);
        assert_eq!(l.snapshot().unwrap().held(), baseline);
    }
    let foreign = ledger();
    let foreign_parsed = parse_sdl0("FROM items SELECT id", &mut grant(&foreign)).unwrap();
    assert_eq!(
        foreign_parsed
            .lower(&mut grant(&l))
            .err()
            .unwrap()
            .error()
            .code(),
        ErrorCode::Denied
    );
    foreign_parsed.release_checked().unwrap();
    assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    let valid = request!(read, l, relation, "FROM items SELECT id", &[], grant(&l)).unwrap();
    assert_eq!(valid.as_slice().len(), 4);
    drop(valid);
    assert_eq!(l.snapshot().unwrap().held(), baseline);
    finish!(auth, db, old, read);
}

#[test]
#[cfg(feature = "sdl0-q0")]
fn actual_sdl0_cancel_before_dispatch_and_after_drain_preserves_owner() {
    fixture!(l, auth, db, old, read, observer, true);
    let relation = object(&l, "items");
    let mut frontend = grant(&l);
    let parsed = parse_sdl0("FROM items SELECT id", &mut frontend).unwrap();
    let neutral = parsed.lower(&mut frontend).unwrap();
    let create =
        || Q0Statement::from_sdl0_neutral(&relation, 2_u128.to_be_bytes(), &neutral, &[]).unwrap();
    let before = l.snapshot().unwrap().held();
    let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
    assert_eq!(
        cancel.cancel().unwrap(),
        Q0CancellationObservation::AppliedBeforeTransfer
    );
    assert_eq!(
        ticket.execute(create()).err().unwrap().code(),
        ErrorCode::Cancelled
    );
    assert_eq!(l.snapshot().unwrap().held(), before);
    observer.arm_before().unwrap();
    let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
    std::thread::scope(|s| {
        let statement = create();
        let worker = s.spawn(|| ticket.execute(statement));
        let witness = observer.wait_before().unwrap();
        assert_eq!(
            (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
            (5, 1)
        );
        assert_eq!(
            cancel.cancel().unwrap(),
            Q0CancellationObservation::AppliedBeforeTransfer
        );
        observer.release_before().unwrap();
        assert_eq!(
            worker.join().unwrap().err().unwrap().code(),
            ErrorCode::Cancelled
        );
    });
    assert_eq!(l.snapshot().unwrap().held(), before);
    let valid = read.query_q0(create(), grant(&l)).unwrap();
    assert_eq!(valid.as_slice().len(), 4);
    drop(valid);
    parsed.release_checked().unwrap();
    frontend.release_checked().unwrap();
    finish!(auth, db, old, read);
}

#[test]
#[cfg(feature = "sdl0-q0")]
fn actual_sdl0_mid_scan_cancel_and_transfer_won_keep_exact_custody() {
    fixture!(l, auth, db, old, read, observer, true);
    let relation = object(&l, "items");
    let mut frontend = grant(&l);
    let parsed = parse_sdl0("FROM items SELECT id", &mut frontend).unwrap();
    let neutral = parsed.lower(&mut frontend).unwrap();
    let make =
        || Q0Statement::from_sdl0_neutral(&relation, 2_u128.to_be_bytes(), &neutral, &[]).unwrap();
    let baseline = l.snapshot().unwrap().held();
    observer.arm_scan().unwrap();
    let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
    std::thread::scope(|s| {
        let statement = make();
        let worker = s.spawn(|| ticket.execute(statement));
        let witness = observer.wait_scan().unwrap();
        assert_eq!(
            (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
            (5, 1)
        );
        assert!(!worker.is_finished());
        assert_ne!(l.snapshot().unwrap().held(), baseline);
        assert_eq!(
            cancel.cancel().unwrap(),
            Q0CancellationObservation::AppliedBeforeTransfer
        );
        observer.release_scan().unwrap();
        assert_eq!(
            worker.join().unwrap().err().unwrap().code(),
            ErrorCode::Cancelled
        );
    });
    assert_eq!(l.snapshot().unwrap().held(), baseline);
    let again = read.query_q0(make(), grant(&l)).unwrap();
    assert_eq!(again.as_slice().len(), 4);
    drop(again);
    assert_eq!(l.snapshot().unwrap().held(), baseline);
    observer.arm_after().unwrap();
    let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
    let received = std::thread::scope(|s| {
        let statement = make();
        let worker = s.spawn(|| ticket.execute(statement));
        let witness = observer.wait_after().unwrap();
        assert_eq!(
            (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
            (5, 1)
        );
        assert!(!worker.is_finished());
        assert_eq!(
            cancel.cancel().unwrap(),
            Q0CancellationObservation::TransferAlreadyWon
        );
        observer.release_after().unwrap();
        worker.join().unwrap().unwrap()
    });
    assert_eq!(received.as_slice().len(), 4);
    assert_ne!(l.snapshot().unwrap().held(), baseline);
    drop(received);
    assert_eq!(l.snapshot().unwrap().held(), baseline);
    parsed.release_checked().unwrap();
    frontend.release_checked().unwrap();
    finish!(auth, db, old, read);
}

#[test]
#[cfg(feature = "sdl0-q0")]
fn actual_sdl0_hidden_absent_names_have_same_budget_refusals() {
    fixture!(l, auth, db, old, read, observer, false);
    let relation = object(&l, "items");
    let baseline = l.snapshot().unwrap().held();
    for work in 0..=350 {
        let measure = |s: &str| {
            let initial = l.snapshot().unwrap().consumed().get(Dimension::WorkUnits);
            let budget = l
                .admit(Estimate::known(
                    quantities(100_000).with(Dimension::WorkUnits, work),
                ))
                .unwrap();
            let result = request!(read, l, relation, s, &[], budget).err().unwrap();
            let spent = l.snapshot().unwrap().consumed().get(Dimension::WorkUnits) - initial;
            assert_eq!(l.snapshot().unwrap().held(), baseline);
            (result, spent)
        };
        let a = measure("FROM items WHERE FALSE AND active SELECT id");
        let b = measure("FROM items WHERE FALSE AND absent SELECT id");
        assert_eq!(a, b, "work {work}");
        let x = measure("FROM items SELECT active");
        let y = measure("FROM items SELECT absent");
        assert_eq!(x, y, "work {work}");
    }
    finish!(auth, db, old, read);
}

#[cfg(feature = "sdl-k1-local")]
mod k1 {
    use samueldb_core::{
        capability::{Capability, CapabilityRequest},
        context::{LocalContext, Namespace, SyntheticPrincipal},
        database::{open_volatile, ReadMode},
        database_builder::DatabaseBuilder,
        database_id::HostRootIdentity,
        lifecycle::{CloseDeadline, DrainObservation},
        Q0CancellationObservation, SyntheticQ0ReleaseObserver,
    };
    use samueldb_error::ErrorCode;
    use samueldb_model::{
        CheckedBytes, CheckedText, CreationSpec, DeclaredType, G1vReadResult, G1vWriteRequest,
        G1vWriteResult, ObjectRef, OwnedCreationSpec, RowOrValue, Value,
    };
    use samueldb_numeric::{BigInt, BigRational};
    use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
    use samueldb_query::{K1Intent, K1NamedArgument, K1ReferenceExecutor, K1Statement, Q0Domain};
    use samueldb_registry::{
        Descriptor, K1PointConformanceEvidence, LocalScope, Registry, ReviewedK1PointStaticRecord,
        Role, SemanticEvidence,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    use samueldb_sdl::parse_sdl_k1;
    use samueldb_security::{
        Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet, Q0FieldPolicy, Q0RelationGrant,
    };
    use samueldb_storage_api::BoundG1vEncoder;
    use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};
    use samueldb_transaction::{release_k1_point, AdapterBudget, K1Adapter, VolatileAdapter};
    fn quantities(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::InputBytes, n)
            .with(Dimension::OutputBytes, n)
            .with(Dimension::BufferedRows, n)
            .with(Dimension::WorkUnits, n)
            .with(Dimension::NestingDepth, 64)
            .with(Dimension::DurationTicks, 1000)
    }
    fn ledger() -> ResourceLedger {
        ResourceLedger::new(
            quantities(1_000_000_000)
                .with(Dimension::NestingDepth, 100_000)
                .with(Dimension::DurationTicks, 1_000_000),
        )
    }
    fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
        l.admit(Estimate::known(quantities(4_000_000))).unwrap()
    }
    fn object<'p, 'a>(l: &'a ResourceLedger, name: &str) -> ObjectRef<'p, 'a> {
        ObjectRef::ExactName(CheckedText::from_str(name, &mut grant(l)).unwrap())
    }
    fn integer(l: &ResourceLedger, n: i64) -> Value<'_> {
        Value::Integer(BigInt::from_i64(n, &mut grant(l)).unwrap())
    }
    fn full_actions() -> ActionSet {
        ActionSet::empty()
            .with(Action::OpenVolatile)
            .with(Action::BeginRead)
            .with(Action::BeginWrite)
            .with(Action::CreateRelation)
            .with(Action::CreateKV)
            .with(Action::Get)
            .with(Action::Scan)
            .with(Action::Put)
            .with(Action::Delete)
            .with(Action::CommitWrite)
    }

    fn rational(l: &ResourceLedger, n: i64, d: i64) -> Value<'_> {
        Value::Rational(
            BigRational::new(
                &BigInt::from_i64(n, &mut grant(l)).unwrap(),
                &BigInt::from_i64(d, &mut grant(l)).unwrap(),
                &mut grant(l),
            )
            .unwrap(),
        )
    }
    fn text<'a>(l: &'a ResourceLedger, s: &str) -> Value<'a> {
        Value::Text(CheckedText::from_str(s, &mut grant(l)).unwrap())
    }
    fn bytes<'a>(l: &'a ResourceLedger, b: &[u8]) -> Value<'a> {
        Value::Bytes(CheckedBytes::from_bytes(b, &mut grant(l)).unwrap())
    }
    macro_rules! fixture {
        ($l:ident,$auth:ident,$db:ident,$old:ident,$read:ident,$observer:ident,$rights:expr) => {
            let $l = ledger();
            let mut registry = Registry::new(grant(&$l), 8).unwrap();
            let mut $auth = registry.bootstrap().unwrap();
            let boot = $auth.view().unwrap();
            let scope = LocalScope::from_reviewed_label([7; 16]);
            let ctx = LocalContext::new(
                SyntheticPrincipal::from_host_label([8; 16]).unwrap(),
                scope,
                Namespace::Main,
                1,
            );
            let clock = SyntheticClock::new(1);
            let owner = ProviderOwner::new();
            let $observer = SyntheticQ0ReleaseObserver::new(std::time::Duration::from_secs(5));
            let store = MemoryStore::new(
                HostRootIdentity::from_registry_view(&boot),
                &owner,
                &clock,
                MemoryCapacity {
                    roots: 16,
                    pins: 16,
                    borrows: 16,
                },
            )
            .unwrap();
            let hd =
                HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
            let phost =
                VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory])
                    .unwrap();
            let (lookup, key_use, disclose) = $rights;
            let relations = [2_u128, 3, 4].map(|id| {
                Q0RelationGrant::new(id.to_be_bytes(), false, false, &[])
                    .with_k1_rights(lookup, key_use, disclose)
            });
            let policy = LocalPolicy::new(
                ctx,
                PermissionSet::new(full_actions(), ObjectScope::AllMain),
            )
            .with_q0_fields(Q0FieldPolicy::new(&relations));
            let budget = |n, ticks| {
                quantities(n)
                    .with(Dimension::NestingDepth, 0)
                    .with(Dimension::DurationTicks, ticks)
            };
            let adapter = K1Adapter::new(
                VolatileAdapter::new(
                    store,
                    HostRootIdentity::from_registry_view(&boot),
                    policy,
                    BoundG1vEncoder::new(phost.memory_provider()),
                    AdapterBudget {
                        catalog_capacity: 8,
                        provider_open: budget(100_000, 0),
                        provider_begin: budget(10_000, 100),
                        member_read: budget(100_000, 100),
                        provider_prepare: budget(100_000, 100),
                        page_limit: 1,
                    },
                ),
                K1ReferenceExecutor::new(),
            )
            .with_synthetic_observer(&$observer)
            .unwrap();
            let descriptor =
                Descriptor::local_k1_point_reference([9; 32], [10; 32], [11; 32], [12; 32]);
            let reviewed = ReviewedK1PointStaticRecord::new(
                &adapter,
                descriptor,
                scope,
                SemanticEvidence {
                    read_semantics: true,
                    write_semantics: true,
                    key_order_semantics: true,
                },
                K1PointConformanceEvidence {
                    exact_descriptor_key_rights: true,
                    exact_single_point_resolution: true,
                    distinct_point_child_drain: true,
                    disjoint_envelope_custody: true,
                    final_transfer: true,
                    no_pre_release_disclosure: true,
                },
            );
            let approved = $auth
                .prepare_k1_point_static(&adapter, descriptor, scope, reviewed)
                .unwrap();
            let binding = $auth
                .bind_approved_static(approved, boot.generation())
                .unwrap();
            let view = $auth.view().unwrap();
            let open = DatabaseBuilder::validate(
                view.project_same_root(),
                ctx,
                CapabilityRequest::volatile(
                    &[
                        Capability::Volatile,
                        Capability::TypedRead,
                        Capability::TypedWrite,
                        Capability::ExactKeys,
                        Capability::TypedQuery,
                    ],
                    &[],
                ),
                quantities(4_000_000),
                8,
                &mut grant(&$l),
            )
            .unwrap();
            let port = binding
                .acquire(
                    &view,
                    open.capabilities().offer(),
                    Role::LocalEnginePort,
                    scope,
                    grant(&$l),
                )
                .unwrap();
            let $db = open_volatile(open, port, grant(&$l)).unwrap();

            for (expected_epoch, (name, key, value)) in [
                ("ratios", DeclaredType::Text, DeclaredType::Rational),
                ("blobs", DeclaredType::Bytes, DeclaredType::Bytes),
                ("integers", DeclaredType::Integer, DeclaredType::Text),
                ("hidden", DeclaredType::Text, DeclaredType::Rational),
            ]
            .into_iter()
            .enumerate()
            {
                let spec = OwnedCreationSpec::copy_from(
                    CreationSpec::Kv { name, key, value },
                    &mut grant(&$l),
                )
                .unwrap();
                let mut w = $db.begin_write(grant(&$l)).unwrap();
                assert!(matches!(
                    w.write(
                        G1vWriteRequest::CreateKV {
                            spec,
                            expected_epoch: expected_epoch as u64
                        },
                        grant(&$l)
                    )
                    .unwrap(),
                    G1vWriteResult::Staged(_)
                ));
                w.commit(grant(&$l)).unwrap();
                w.end_committed().unwrap();
            }
            let $old = $db.begin_read(ReadMode::Snapshot, grant(&$l)).unwrap();
            for (name, key, value) in [
                ("ratios", text(&$l, "one-third"), rational(&$l, 1, 3)),
                ("ratios", text(&$l, "e\u{301}"), rational(&$l, -3, 4)),
                ("blobs", bytes(&$l, &[]), bytes(&$l, &[255])),
                ("blobs", bytes(&$l, &[122]), bytes(&$l, &[])),
                (
                    "integers",
                    integer(&$l, 9007199254740993),
                    text(&$l, "wide"),
                ),
                ("hidden", text(&$l, "one-third"), rational(&$l, 1, 3)),
            ] {
                let mut w = $db.begin_write(grant(&$l)).unwrap();
                assert!(matches!(
                    w.write(
                        G1vWriteRequest::Put {
                            object: object(&$l, name),
                            key,
                            row_or_value: RowOrValue::Value(value)
                        },
                        grant(&$l)
                    )
                    .unwrap(),
                    G1vWriteResult::Staged(_)
                ));
                w.commit(grant(&$l)).unwrap();
                w.end_committed().unwrap();
            }
            let $read = $db.begin_read(ReadMode::Snapshot, grant(&$l)).unwrap();
        };
    }
    macro_rules! finish {
        ($auth:ident,$db:ident,$old:ident,$read:ident) => {{
            $old.end().unwrap();
            $read.end().unwrap();
            assert_eq!(
                $db.close(CloseDeadline::Immediate).unwrap(),
                DrainObservation::Closed
            );
            assert_eq!($auth.usage().unwrap().adopted, 0);
        }};
    }

    macro_rules! request {
        ($r:ident,$l:ident,$id:expr,$text:expr,$args:expr,$budget:expr) => {{
            (|| -> samueldb_error::Result<_> {
                let mut frontend = grant(&$l);
                let parsed = parse_sdl_k1($text, &mut frontend).map_err(|d| d.error())?;
                let result = (|| {
                    let neutral = parsed.lower(&mut frontend).map_err(|d| d.error())?;
                    let statement = K1Statement::from_sdl_k1_neutral(
                        K1Intent::from_selector("sdl-k1-local")?,
                        $id.to_be_bytes(),
                        neutral,
                        $args,
                    )?;
                    $r.query_q0(statement, $budget)
                })();
                let disposed = parsed.release_checked();
                let granted = frontend.release_checked();
                match (result, disposed.and(granted)) {
                    (Ok(rows), Ok(())) => Ok(rows),
                    (Err(e), Ok(())) => Err(e),
                    (Ok(rows), Err(e)) => {
                        release_k1_point(rows)?;
                        Err(e)
                    }
                    (_, Err(e)) => Err(e),
                }
            })()
        }};
    }

    #[test]
    fn exact_k1_point_domains_and_old_new_cuts() {
        fixture!(l, auth, db, old, read, observer, (true, true, true));

        let point = request!(
            old,
            l,
            2_u128,
            "LOOKUP ratios KEY \"one-third\" RETURN VALUE",
            &[],
            grant(&l)
        )
        .unwrap();
        assert!(matches!(point.as_slice(), [G1vReadResult::NotFound]));
        release_k1_point(point).unwrap();
        let point = request!(
            read,
            l,
            2_u128,
            "LOOKUP ratios KEY \"one-third\" RETURN VALUE",
            &[],
            grant(&l)
        )
        .unwrap();
        assert!(
            matches!(point.as_slice(),[G1vReadResult::Found(entry)] if matches!(entry.entry().value(),RowOrValue::Value(Value::Rational(r)) if r.numerator().limbs()==[1] && r.denominator().limbs()==[3]))
        );
        release_k1_point(point).unwrap();
        for (raw, found) in [("e\u{301}", true), ("é", false)] {
            let key = text(&l, raw);
            let args = [K1NamedArgument {
                name: "k",
                domain: Q0Domain {
                    declared: DeclaredType::Text,
                    nullable: false,
                },
                value: &key,
            }];
            let point = request!(
                read,
                l,
                2_u128,
                "LOOKUP ratios KEY $k RETURN VALUE",
                &args,
                grant(&l)
            )
            .unwrap();
            assert_eq!(matches!(point.as_slice(), [G1vReadResult::Found(_)]), found);
            release_k1_point(point).unwrap();
        }
        for (raw, expected) in [(&[][..], &[255][..]), (&[122][..], &[][..])] {
            let key = bytes(&l, raw);
            let args = [K1NamedArgument {
                name: "k",
                domain: Q0Domain {
                    declared: DeclaredType::Bytes,
                    nullable: false,
                },
                value: &key,
            }];
            let point = request!(
                read,
                l,
                3_u128,
                "LOOKUP blobs KEY $k RETURN VALUE",
                &args,
                grant(&l)
            )
            .unwrap();
            assert!(
                matches!(point.as_slice(),[G1vReadResult::Found(entry)] if matches!(entry.entry().value(),RowOrValue::Value(Value::Bytes(b)) if b.as_bytes()==expected))
            );
            release_k1_point(point).unwrap();
        }
        for (text, found) in [
            (
                "LOOKUP integers KEY INT \"9007199254740993\" RETURN VALUE",
                true,
            ),
            (
                "LOOKUP integers KEY INT \"9007199254740992\" RETURN VALUE",
                false,
            ),
        ] {
            let point = request!(read, l, 4_u128, text, &[], grant(&l)).unwrap();
            assert_eq!(matches!(point.as_slice(), [G1vReadResult::Found(_)]), found);
            release_k1_point(point).unwrap();
        }
        finish!(auth, db, old, read);
    }
    #[test]
    fn k1_hidden_absent_and_rights_refuse_without_result() {
        for rights in [
            (false, true, true),
            (true, false, true),
            (true, true, false),
            (true, true, true),
        ] {
            fixture!(l, auth, db, old, read, observer, rights);

            let baseline = l.snapshot().unwrap().held();
            let h = request!(
                read,
                l,
                5_u128,
                "LOOKUP hidden KEY \"one-third\" RETURN VALUE",
                &[],
                grant(&l)
            )
            .err()
            .unwrap();
            let a = request!(
                read,
                l,
                6_u128,
                "LOOKUP absent KEY \"one-third\" RETURN VALUE",
                &[],
                grant(&l)
            )
            .err()
            .unwrap();
            assert_eq!((h.code(), h.phase()), (a.code(), a.phase()));
            if rights != (true, true, true) {
                assert_eq!(
                    request!(
                        read,
                        l,
                        2_u128,
                        "LOOKUP ratios KEY \"one-third\" RETURN VALUE",
                        &[],
                        grant(&l)
                    )
                    .err()
                    .unwrap()
                    .code(),
                    ErrorCode::Denied
                );
            }
            assert_eq!(l.snapshot().unwrap().held(), baseline);
            finish!(auth, db, old, read);
        }
    }
    #[test]
    fn actual_k1_final_cancellation_and_receiver_custody() {
        fixture!(l, auth, db, old, read, observer, (true, true, true));

        let mut frontend = grant(&l);
        let parsed = parse_sdl_k1(
            "LOOKUP ratios KEY \"one-third\" RETURN VALUE",
            &mut frontend,
        )
        .unwrap();
        let neutral = parsed.lower(&mut frontend).unwrap();
        let make = || {
            K1Statement::from_sdl_k1_neutral(
                K1Intent::from_selector("sdl-k1-local").unwrap(),
                2_u128.to_be_bytes(),
                neutral,
                &[],
            )
            .unwrap()
        };
        let baseline = l.snapshot().unwrap().held();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        assert_eq!(
            cancel.cancel().unwrap(),
            Q0CancellationObservation::AppliedBeforeTransfer
        );
        assert_eq!(
            ticket.execute(make()).err().unwrap().code(),
            ErrorCode::Cancelled
        );
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        observer.arm_before().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        std::thread::scope(|s| {
            let statement = make();
            let worker = s.spawn(|| ticket.execute(statement));
            let witness = observer.wait_before().unwrap();
            assert_eq!(
                (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                (10, 4)
            );
            assert_eq!(
                cancel.cancel().unwrap(),
                Q0CancellationObservation::AppliedBeforeTransfer
            );
            observer.release_before().unwrap();
            assert_eq!(
                worker.join().unwrap().err().unwrap().code(),
                ErrorCode::Cancelled
            );
        });
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        observer.arm_after().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        let received = std::thread::scope(|s| {
            let statement = make();
            let worker = s.spawn(|| ticket.execute(statement));
            observer.wait_after().unwrap();
            assert_eq!(
                cancel.cancel().unwrap(),
                Q0CancellationObservation::TransferAlreadyWon
            );
            observer.release_after().unwrap();
            worker.join().unwrap().unwrap()
        });
        assert!(matches!(received.as_slice(), [G1vReadResult::Found(_)]));
        assert_ne!(l.snapshot().unwrap().held(), baseline);
        release_k1_point(received).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        parsed.release_checked().unwrap();
        frontend.release_checked().unwrap();
        finish!(auth, db, old, read);
    }
}
