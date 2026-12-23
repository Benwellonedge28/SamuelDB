#![forbid(unsafe_code)]
// Independent synthetic host wiring only. Production Core/Registry/StorageMemory
// and transaction adapter are used directly; no EnginePort implementation here.
use samueldb_core::{
    capability::{Capability, CapabilityRequest},
    context::{LocalContext, Namespace, SyntheticPrincipal},
    database::{open_volatile, ReadMode},
    database_builder::DatabaseBuilder,
    database_id::HostRootIdentity,
    lifecycle::{CloseDeadline, DrainObservation},
};
use samueldb_error::ErrorCode;
use samueldb_model::{
    CheckedText, CreationSpec, DeclaredType, G1vWriteRequest, G1vWriteResult, ObjectRef,
    OwnedCreationSpec, RowOrValue, Value,
};
use samueldb_numeric::{BigInt, Sign};
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
use samueldb_registry::{Descriptor, LocalScope, Registry, Role, SemanticEvidence};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_security::{Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet};
use samueldb_storage_api::BoundG1vEncoder;
use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};
use samueldb_transaction::{AdapterBudget, VolatileAdapter};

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
#[cfg(feature = "sqlj1-local")]
mod sqlj1 {
    use super::*;
    use samueldb_core::{Q0CancellationObservation, SyntheticQ0ReleaseObserver};
    use samueldb_model::{
        FieldDeclaration, FieldRole, FieldSpec, FieldValue, FieldValues, Record, RecordLayout,
        TypeContext,
    };
    use samueldb_numeric::BigDecimal;
    use samueldb_query::{
        language::sql::parse_sqlj1, release_join, SqlJ1ReferenceExecutor, SqlJ1Statement,
    };
    use samueldb_registry::{Q0JoinConformanceEvidence, ReviewedQ0JoinStaticRecord};
    use samueldb_security::{
        JoinRole, Q0FieldPolicy, Q0JoinFieldGrant, Q0JoinFieldUse, Q0JoinFieldUses,
        Q0JoinRoleGrant, Q0RelationGrant,
    };
    use samueldb_transaction::Q0JoinAdapter;
    use samueldb_types::LayoutIdentity;
    const ID: [u8; 16] = 1_u128.to_be_bytes();
    const K: [u8; 16] = 2_u128.to_be_bytes();
    const OK: [u8; 16] = 3_u128.to_be_bytes();
    const NOTE: [u8; 16] = 4_u128.to_be_bytes();
    const HIDDEN: [u8; 16] = 5_u128.to_be_bytes();
    const SECRET: [u8; 16] = 6_u128.to_be_bytes();
    const LEFT: [u8; 16] = 2_u128.to_be_bytes();
    const RIGHT: [u8; 16] = 3_u128.to_be_bytes();
    macro_rules! join_fixture {
        ($l:ident,$auth:ident,$db:ident,$put:ident,$observer:ident,$clock:ident,$rights:expr) => {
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
            let $clock = SyntheticClock::new(1);
            let $observer = SyntheticQ0ReleaseObserver::new(std::time::Duration::from_secs(5));
            let owner = ProviderOwner::new();
            let store = MemoryStore::new(
                HostRootIdentity::from_registry_view(&boot),
                &owner,
                &$clock,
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
            let rights = $rights;
            let all_id = Q0JoinFieldUses::empty()
                .with(Q0JoinFieldUse::PrimaryOrder)
                .with(Q0JoinFieldUse::Projection)
                .with(Q0JoinFieldUse::Predicate)
                .with(Q0JoinFieldUse::Equality);
            let left_fields = [
                Q0JoinFieldGrant::new(ID, all_id),
                Q0JoinFieldGrant::new(K, Q0JoinFieldUses::empty().with(Q0JoinFieldUse::Equality)),
                Q0JoinFieldGrant::new(
                    OK,
                    Q0JoinFieldUses::empty()
                        .with(Q0JoinFieldUse::Residual)
                        .with(Q0JoinFieldUse::Predicate),
                ),
                Q0JoinFieldGrant::new(
                    NOTE,
                    Q0JoinFieldUses::empty()
                        .with(Q0JoinFieldUse::Predicate)
                        .with(Q0JoinFieldUse::Projection),
                ),
            ];
            let right_fields = [
                Q0JoinFieldGrant::new(
                    ID,
                    if rights == 2 {
                        Q0JoinFieldUses::empty()
                            .with(Q0JoinFieldUse::Projection)
                            .with(Q0JoinFieldUse::Predicate)
                    } else {
                        all_id
                    },
                ),
                Q0JoinFieldGrant::new(
                    K,
                    if rights == 3 {
                        Q0JoinFieldUses::empty().with(Q0JoinFieldUse::Projection)
                    } else {
                        Q0JoinFieldUses::empty().with(Q0JoinFieldUse::Equality)
                    },
                ),
                Q0JoinFieldGrant::new(
                    OK,
                    Q0JoinFieldUses::empty()
                        .with(Q0JoinFieldUse::Residual)
                        .with(Q0JoinFieldUse::Predicate),
                ),
                Q0JoinFieldGrant::new(
                    NOTE,
                    Q0JoinFieldUses::empty()
                        .with(Q0JoinFieldUse::Predicate)
                        .with(Q0JoinFieldUse::Projection),
                ),
            ];
            let left_grant = Q0JoinRoleGrant::new(true, true, true, false, &left_fields);
            let right_grant =
                Q0JoinRoleGrant::new(rights != 1, true, true, rights != 4, &right_fields);
            let relation = [
                Q0RelationGrant::new(LEFT, true, true, &[])
                    .with_join_role(JoinRole::Left, left_grant)
                    .with_join_role(JoinRole::Right, right_grant),
                Q0RelationGrant::new(RIGHT, true, true, &[])
                    .with_join_role(JoinRole::Right, right_grant),
            ];
            let policy = LocalPolicy::new(
                ctx,
                PermissionSet::new(full_actions(), ObjectScope::AllMain),
            )
            .with_q0_fields(Q0FieldPolicy::new(&relation));
            let bound = |n, t| {
                quantities(n)
                    .with(Dimension::NestingDepth, 0)
                    .with(Dimension::DurationTicks, t)
            };
            let base = VolatileAdapter::new(
                store,
                HostRootIdentity::from_registry_view(&boot),
                policy,
                BoundG1vEncoder::new(phost.memory_provider()),
                AdapterBudget {
                    catalog_capacity: 8,
                    provider_open: bound(100_000, 0),
                    provider_begin: bound(10_000, 100),
                    member_read: bound(100_000, 100),
                    provider_prepare: bound(100_000, 100),
                    page_limit: 1,
                },
            );
            let adapter = Q0JoinAdapter::new(base, SqlJ1ReferenceExecutor::new())
                .with_synthetic_observer(&$observer)
                .unwrap();
            let semantics = SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            };
            let descriptor =
                Descriptor::local_q0_join_reference([9; 32], [10; 32], [15; 32], [12; 32]);
            let review = ReviewedQ0JoinStaticRecord::new(
                &adapter,
                descriptor,
                scope,
                semantics,
                Q0JoinConformanceEvidence {
                    distinct_role_permission_separation: true,
                    exact_role_pass_completion: true,
                    exact_drain: true,
                    disjoint_envelope_custody: true,
                    final_transfer: true,
                    no_pre_release_disclosure: true,
                },
            );
            let approved = $auth
                .prepare_q0_join_static(&adapter, descriptor, scope, review)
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
                FieldDeclaration::new("k", DeclaredType::Decimal, true, false).unwrap(),
                FieldDeclaration::new("ok", DeclaredType::Boolean, true, false).unwrap(),
                FieldDeclaration::new("note", DeclaredType::Text, true, false).unwrap(),
                FieldDeclaration::new("hidden", DeclaredType::Integer, false, false).unwrap(),
                FieldDeclaration::new("secret", DeclaredType::Integer, false, false).unwrap(),
            ];
            for (epoch, name) in [(0, "lsrc"), (1, "rsrc")] {
                let spec = OwnedCreationSpec::copy_from(
                    CreationSpec::Relation {
                        name,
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
                            expected_epoch: epoch
                        },
                        grant(&$l)
                    )
                    .unwrap(),
                    G1vWriteResult::Staged(_)
                ));
                w.commit(grant(&$l)).unwrap();
                w.end_committed().unwrap();
            }
            let identity = $db
                .identity()
                .project_for_host(&$auth.view().unwrap())
                .unwrap();
            let context = TypeContext::from_effective($db.effective_capabilities()).unwrap();
            let left_layout = LayoutIdentity::projected(&identity, context, LEFT, 2).unwrap();
            let right_layout = LayoutIdentity::projected(&identity, context, RIGHT, 2).unwrap();
            let defs = [
                FieldSpec::projected(ID, DeclaredType::Integer, false, true).unwrap(),
                FieldSpec::projected(K, DeclaredType::Decimal, true, false).unwrap(),
                FieldSpec::projected(OK, DeclaredType::Boolean, true, false).unwrap(),
                FieldSpec::projected(NOTE, DeclaredType::Text, true, false).unwrap(),
                FieldSpec::projected(HIDDEN, DeclaredType::Integer, false, false).unwrap(),
                FieldSpec::projected(SECRET, DeclaredType::Integer, false, false).unwrap(),
            ];
            let left = RecordLayout::validate(&left_layout, &defs, &mut grant(&$l)).unwrap();
            let right = RecordLayout::validate(&right_layout, &defs, &mut grant(&$l)).unwrap();
            let $put = |is_left: bool,
                        key_n: i64,
                        decimal: Option<(i64, i64)>,
                        flag: Option<bool>,
                        note: Option<&str>| {
                let key = integer(&$l, key_n);
                let k = match decimal {
                    Some((coefficient, exponent)) => Value::Decimal(
                        BigDecimal::new(
                            &BigInt::from_i64(coefficient, &mut grant(&$l)).unwrap(),
                            &BigInt::from_i64(exponent, &mut grant(&$l)).unwrap(),
                            &mut grant(&$l),
                        )
                        .unwrap(),
                    ),
                    None => Value::Null,
                };
                let flag = flag.map_or(Value::Null, Value::Boolean);
                let note = note.map_or(Value::Null, |v| {
                    Value::Text(CheckedText::from_str(v, &mut grant(&$l)).unwrap())
                });
                let (layout_id, layout, name) = if is_left {
                    (&left_layout, &left, "lsrc")
                } else {
                    (&right_layout, &right, "rsrc")
                };
                let mut vals = FieldValues::with_capacity(6, &mut grant(&$l)).unwrap();
                for (id, val) in [
                    (ID, integer(&$l, key_n)),
                    (K, k),
                    (OK, flag),
                    (NOTE, note),
                    (HIDDEN, integer(&$l, 777)),
                    (SECRET, integer(&$l, 888)),
                ] {
                    vals.push(FieldValue::new(
                        FieldRole::projected(layout_id, id).unwrap(),
                        val,
                    ))
                    .unwrap();
                }
                let row = Record::checked(layout, vals, &key, &mut grant(&$l)).unwrap();
                let mut w = $db.begin_write(grant(&$l)).unwrap();
                assert!(matches!(
                    w.write(
                        G1vWriteRequest::Put {
                            object: object(&$l, name),
                            key,
                            row_or_value: RowOrValue::Row(row)
                        },
                        grant(&$l)
                    )
                    .unwrap(),
                    G1vWriteResult::Staged(_)
                ));
                let receipt = w.commit(grant(&$l)).unwrap();
                w.end_committed().unwrap();
                receipt.frontier()
            };
        };
    }

    const INNER: &str = "SELECT l.id,r.id FROM lsrc AS l INNER JOIN rsrc AS r ON l.k=r.k";
    const LEFT_SQL: &str = "SELECT l.id,r.id FROM lsrc AS l LEFT JOIN rsrc AS r ON l.k=r.k";
    const WIDE: i64 = 9007199254740993;
    fn pairs(
        result: &samueldb_resource::ChargedBuffer<'_, samueldb_query::CompleteJoin<'_>>,
    ) -> Vec<(i128, Option<i128>)> {
        assert_eq!(result.as_slice().len(), 1);
        result.as_slice()[0]
            .rows()
            .iter()
            .map(|row| {
                let v = row.values();
                assert_eq!(v.len(), 2);
                (
                    integer_value(&v[0]),
                    if matches!(&v[1], Value::Null) {
                        None
                    } else {
                        Some(integer_value(&v[1]))
                    },
                )
            })
            .collect()
    }
    macro_rules! seed {
        ($put:ident) => {
            $put(true, 8, Some((4, -1)), None, None);
            $put(true, -1, Some((30, -2)), None, None);
            $put(true, WIDE, Some((3, -1)), None, None);
            $put(true, 2, None, None, None);
            $put(false, 21, Some((7, -1)), Some(true), Some("q"));
            $put(false, 10, Some((3, -1)), Some(true), None);
            $put(false, 20, Some((40, -2)), None, Some("v"));
            $put(false, 12, None, Some(true), Some("n"));
            $put(false, 11, Some((300, -3)), Some(false), Some("b"));
        };
    }
    #[test]
    fn actual_sqlj1_lj1_to_lj6_exact_order_null_extension_and_same_cut() {
        join_fixture!(l, auth, db, put, observer, clock, 0);
        let before = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        seed!(put);
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let left = object(&l, "lsrc");
        let right = object(&l, "rsrc");
        let wide = i128::from(WIDE);
        let cases = [
            (
                INNER.to_owned(),
                vec![
                    (-1, Some(10)),
                    (-1, Some(11)),
                    (8, Some(20)),
                    (wide, Some(10)),
                    (wide, Some(11)),
                ],
            ),
            (
                LEFT_SQL.to_owned(),
                vec![
                    (-1, Some(10)),
                    (-1, Some(11)),
                    (2, None),
                    (8, Some(20)),
                    (wide, Some(10)),
                    (wide, Some(11)),
                ],
            ),
            (
                format!("{LEFT_SQL} AND (r.ok)"),
                vec![(-1, Some(10)), (2, None), (8, None), (wide, Some(10))],
            ),
            (
                format!("{LEFT_SQL} WHERE r.ok"),
                vec![(-1, Some(10)), (wide, Some(10))],
            ),
            (format!("{LEFT_SQL} WHERE r.id IS NULL"), vec![(2, None)]),
            (
                format!("{LEFT_SQL} WHERE r.note IS NULL"),
                vec![(-1, Some(10)), (2, None), (wide, Some(10))],
            ),
            (format!("{INNER} WHERE r.ok IS NULL"), vec![(8, Some(20))]),
            (
                format!("{LEFT_SQL} AND (r.ok) WHERE r.id IS NULL"),
                vec![(2, None), (8, None)],
            ),
        ];
        for (text, expected) in cases {
            let parsed = parse_sqlj1(&text, &mut grant(&l)).unwrap();
            let request = || SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap();
            let held = l.snapshot().unwrap().held();
            let empty = before.query_q0(request(), grant(&l)).unwrap();
            assert!(pairs(&empty).is_empty());
            assert_eq!(empty.as_slice()[0].descriptors().len(), 2);
            release_join(empty).unwrap();
            assert_eq!(l.snapshot().unwrap().held(), held);
            let result = read.query_q0(request(), grant(&l)).unwrap();
            assert_eq!(pairs(&result), expected, "{text}");
            let d = result.as_slice()[0].descriptors();
            assert_eq!(
                (
                    d[0].role(),
                    d[0].alias(),
                    d[0].field_name(),
                    d[0].nullable()
                ),
                (JoinRole::Left, b"l".as_slice(), b"id".as_slice(), false)
            );
            assert_eq!(
                (
                    d[1].role(),
                    d[1].alias(),
                    d[1].field_name(),
                    d[1].nullable()
                ),
                (
                    JoinRole::Right,
                    b"r".as_slice(),
                    b"id".as_slice(),
                    text.contains(" LEFT ")
                )
            );
            assert_ne!(l.snapshot().unwrap().held(), held);
            release_join(result).unwrap();
            assert_eq!(l.snapshot().unwrap().held(), held);
            parsed.release_checked().unwrap();
        }
        before.end().unwrap();
        // Actual concurrent publication while a private counted page has
        // been consumed but the original joined source is still open.
        let parsed = parse_sqlj1(INNER, &mut grant(&l)).unwrap();
        observer.arm_scan().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        let original = std::thread::scope(|scope| {
            let request = SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap();
            let worker = scope.spawn(|| ticket.execute(request));
            observer.wait_scan().unwrap();
            put(false, 9, Some((3, -1)), Some(true), Some("new"));
            observer.release_scan().unwrap();
            drop(cancel);
            worker.join().unwrap().unwrap()
        });
        assert_eq!(pairs(&original).len(), 5);
        release_join(original).unwrap();
        read.end().unwrap();
        let current = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let newer = current
            .query_q0(
                SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap(),
                grant(&l),
            )
            .unwrap();
        assert_eq!(
            pairs(&newer),
            [
                (-1, Some(9)),
                (-1, Some(10)),
                (-1, Some(11)),
                (8, Some(20)),
                (wide, Some(9)),
                (wide, Some(10)),
                (wide, Some(11))
            ]
        );
        release_join(newer).unwrap();
        parsed.release_checked().unwrap();
        current.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    #[test]
    fn actual_sqlj1_self_join_different_roles_and_replay_refusal() {
        join_fixture!(l, auth, db, put, observer, clock, 0);
        seed!(put);
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let left = object(&l, "lsrc");
        let right = object(&l, "rsrc");
        let parsed = parse_sqlj1(
            "SELECT L.id,r.id FROM lsrc AS L LEFT JOIN lsrc AS r ON r.k=l.k",
            &mut grant(&l),
        )
        .unwrap();
        let held = l.snapshot().unwrap().held();
        let result = read
            .query_q0(
                SqlJ1Statement::new(&left, LEFT, &left, LEFT, &parsed, &[]).unwrap(),
                grant(&l),
            )
            .unwrap();
        let wide = i128::from(WIDE);
        assert_eq!(
            pairs(&result),
            [
                (-1, Some(-1)),
                (-1, Some(wide)),
                (2, None),
                (8, Some(8)),
                (wide, Some(-1)),
                (wide, Some(wide))
            ]
        );
        release_join(result).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), held);
        let e = read
            .query_q0(
                SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap(),
                grant(&l),
            )
            .err()
            .unwrap();
        assert_eq!(e.code(), ErrorCode::Denied);
        assert_eq!(l.snapshot().unwrap().held(), held);
        parsed.release_checked().unwrap();
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    #[test]
    fn actual_sqlj1_role_denials_even_empty_left_and_broader_refusal() {
        for rights in 1..=4 {
            join_fixture!(l, auth, db, put, observer, clock, rights);
            // Both permissions are mandatory before any cursor, even with empty left.
            let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
            let left = object(&l, "lsrc");
            let right = object(&l, "rsrc");
            let text = format!("{LEFT_SQL} WHERE FALSE");
            let parsed = parse_sqlj1(&text, &mut grant(&l)).unwrap();
            let held = l.snapshot().unwrap().held();
            let error = read
                .query_q0(
                    SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap(),
                    grant(&l),
                )
                .err()
                .unwrap();
            assert_eq!(error.code(), ErrorCode::Denied, "rights {rights}");
            assert_eq!(l.snapshot().unwrap().held(), held);
            parsed.release_checked().unwrap();
            for suffix in [" LIMIT 0", " ORDER BY l.id ASC,r.id ASC"] {
                let text = format!("{LEFT_SQL}{suffix}");
                let parsed = parse_sqlj1(&text, &mut grant(&l)).unwrap();
                assert_eq!(
                    SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[])
                        .err()
                        .unwrap()
                        .code(),
                    ErrorCode::Unsupported
                );
                parsed.release_checked().unwrap();
            }
            read.end().unwrap();
            assert_eq!(
                db.close(CloseDeadline::Immediate).unwrap(),
                DrainObservation::Closed
            );
            assert_eq!(auth.usage().unwrap().adopted, 0);
            let _ = put;
        }
    }
    #[test]
    fn actual_sqlj1_cancellation_keeps_one_original_transfer_and_restores_backing() {
        join_fixture!(l, auth, db, put, observer, clock, 0);
        seed!(put);
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let left = object(&l, "lsrc");
        let right = object(&l, "rsrc");
        let parsed = parse_sqlj1(LEFT_SQL, &mut grant(&l)).unwrap();
        let request = || SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap();
        let held = l.snapshot().unwrap().held();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        assert_eq!(
            cancel.cancel().unwrap(),
            Q0CancellationObservation::AppliedBeforeTransfer
        );
        assert_eq!(
            ticket.execute(request()).err().unwrap().code(),
            ErrorCode::Cancelled
        );
        assert_eq!(l.snapshot().unwrap().held(), held);
        observer.arm_scan().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        std::thread::scope(|s| {
            let worker = s.spawn(|| ticket.execute(request()));
            observer.wait_scan().unwrap();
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
        assert_eq!(l.snapshot().unwrap().held(), held);
        observer.arm_before().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        std::thread::scope(|s| {
            let worker = s.spawn(|| ticket.execute(request()));
            observer.wait_before().unwrap();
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
        assert_eq!(l.snapshot().unwrap().held(), held);
        observer.arm_after().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        let output = std::thread::scope(|s| {
            let worker = s.spawn(|| ticket.execute(request()));
            observer.wait_after().unwrap();
            assert_eq!(
                cancel.cancel().unwrap(),
                Q0CancellationObservation::TransferAlreadyWon
            );
            observer.release_after().unwrap();
            worker.join().unwrap().unwrap()
        });
        assert_eq!(pairs(&output).len(), 6);
        release_join(output).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), held);
        parsed.release_checked().unwrap();
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    #[test]
    fn actual_sqlj1_typed_slot_projection_and_budget_refusals() {
        use samueldb_query::{Q0Argument, Q0Domain};
        join_fixture!(l, auth, db, put, observer, clock, 0);
        seed!(put);
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let left = object(&l, "lsrc");
        let right = object(&l, "rsrc");
        let value = integer(&l, 10);
        let args = [Q0Argument {
            slot: 1,
            domain: Q0Domain {
                declared: DeclaredType::Integer,
                nullable: false,
            },
            value: &value,
        }];
        let text = format!("{LEFT_SQL} WHERE r.id > $1");
        let parsed = parse_sqlj1(&text, &mut grant(&l)).unwrap();
        let held = l.snapshot().unwrap().held();
        let result = read
            .query_q0(
                SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &args).unwrap(),
                grant(&l),
            )
            .unwrap();
        assert_eq!(
            pairs(&result),
            [(-1, Some(11)), (8, Some(20)), (i128::from(WIDE), Some(11))]
        );
        release_join(result).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), held);
        assert_eq!(
            read.query_q0(
                SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap(),
                grant(&l)
            )
            .err()
            .unwrap()
            .code(),
            ErrorCode::InvalidValue
        );
        assert_eq!(l.snapshot().unwrap().held(), held);
        parsed.release_checked().unwrap();
        let text = LEFT_SQL.replace("l.id,r.id", "l.id");
        let parsed = parse_sqlj1(&text, &mut grant(&l)).unwrap();
        let result = read
            .query_q0(
                SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap(),
                grant(&l),
            )
            .unwrap();
        assert_eq!(result.as_slice()[0].descriptors().len(), 1);
        assert_eq!(
            result.as_slice()[0]
                .rows()
                .iter()
                .map(|r| integer_value(&r.values()[0]))
                .collect::<Vec<_>>(),
            [-1, -1, 2, 8, i128::from(WIDE), i128::from(WIDE)]
        );
        release_join(result).unwrap();
        parsed.release_checked().unwrap();
        for (text, code) in [
            (
                INNER.replace("l.k=r.k", "l.id=r.k"),
                ErrorCode::InvalidValue,
            ),
            (
                format!("{INNER} WHERE FALSE AND r.hidden = 1"),
                ErrorCode::Denied,
            ),
            (
                format!("{INNER} WHERE FALSE AND r.absent = 1"),
                ErrorCode::Denied,
            ),
        ] {
            let parsed = parse_sqlj1(&text, &mut grant(&l)).unwrap();
            let held = l.snapshot().unwrap().held();
            assert_eq!(
                read.query_q0(
                    SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap(),
                    grant(&l)
                )
                .err()
                .unwrap()
                .code(),
                code
            );
            assert_eq!(l.snapshot().unwrap().held(), held);
            parsed.release_checked().unwrap();
        }
        let parsed = parse_sqlj1(INNER, &mut grant(&l)).unwrap();
        let held = l.snapshot().unwrap().held();
        for dimension in [
            Dimension::WorkUnits,
            Dimension::OutputBytes,
            Dimension::BufferedRows,
        ] {
            let budget = quantities(4_000_000).with(dimension, 1);
            let short = l.admit(Estimate::known(budget)).unwrap();
            assert_eq!(
                read.query_q0(
                    SqlJ1Statement::new(&left, LEFT, &right, RIGHT, &parsed, &[]).unwrap(),
                    short
                )
                .err()
                .unwrap()
                .code(),
                ErrorCode::ResourceExhausted,
                "{dimension:?}"
            );
            assert_eq!(l.snapshot().unwrap().held(), held);
        }
        parsed.release_checked().unwrap();
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    #[test]
    fn actual_sqlj1_distinct_hidden_absent_pairs_keep_equal_budget_and_custody() {
        join_fixture!(l, auth, db, put, observer, clock, 0);
        seed!(put);
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let left = object(&l, "lsrc");
        let right = object(&l, "rsrc");
        let hidden = format!("{INNER} WHERE FALSE AND r.hidden = 1 AND r.secret = 1");
        let absent = format!("{INNER} WHERE FALSE AND r.absent = 1 AND r.missed = 1");
        let p1 = parse_sqlj1(&hidden, &mut grant(&l)).unwrap();
        let p2 = parse_sqlj1(&absent, &mut grant(&l)).unwrap();
        let baseline = l.snapshot().unwrap().held();
        let measure = |parsed, work| {
            let initial = l.snapshot().unwrap().consumed().get(Dimension::WorkUnits);
            let budget = l
                .admit(Estimate::known(
                    quantities(100_000).with(Dimension::WorkUnits, work),
                ))
                .unwrap();
            let e = read
                .query_q0(
                    SqlJ1Statement::new(&left, LEFT, &right, RIGHT, parsed, &[]).unwrap(),
                    budget,
                )
                .err()
                .unwrap();
            let spent = l.snapshot().unwrap().consumed().get(Dimension::WorkUnits) - initial;
            assert_eq!(l.snapshot().unwrap().held(), baseline);
            (e, spent)
        };
        for work in 0..=700 {
            assert_eq!(measure(&p1, work), measure(&p2, work), "work {work}");
        }
        assert_eq!(measure(&p1, 100_000).0.code(), ErrorCode::Denied);
        assert_eq!(measure(&p1, 100_000), measure(&p2, 100_000));
        p1.release_checked().unwrap();
        p2.release_checked().unwrap();
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
}
