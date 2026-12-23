#![forbid(unsafe_code)]
// R192: independent actual Q0-ORDER1 reference host, no alternate authority.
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
    CheckedText, CreationSpec, DeclaredType, FieldDeclaration, FieldRole, FieldSpec, FieldValue,
    FieldValues, G1vWriteRequest, G1vWriteResult, ObjectRef, OwnedCreationSpec, Record,
    RecordLayout, RowOrValue, TypeContext, Value,
};
use samueldb_numeric::{BigDecimal, BigInt, Sign};
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
use samueldb_query::{
    Order1Intent, Order1ReferenceExecutor, Order1Statement, Q0CompareOp, Q0Domain, Q0Operand,
    Q0Predicate,
};
use samueldb_registry::{
    Descriptor, LocalScope, Q0OrderedConformanceEvidence, Registry, ReviewedQ0OrderedStaticRecord,
    Role, SemanticEvidence,
};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_security::{
    Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet, Q0FieldGrant, Q0FieldPolicy,
    Q0FieldUse, Q0FieldUses, Q0RelationGrant,
};
use samueldb_storage_api::BoundG1vEncoder;
use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};
use samueldb_transaction::{release_q0_rows, AdapterBudget, Q0OrderAdapter, VolatileAdapter};
use samueldb_types::LayoutIdentity;
const ID: [u8; 16] = 1_u128.to_be_bytes();
const N: [u8; 16] = 2_u128.to_be_bytes();
const DEC: [u8; 16] = 3_u128.to_be_bytes();
const HIDDEN: [u8; 16] = 4_u128.to_be_bytes();
const RELATION: [u8; 16] = 2_u128.to_be_bytes();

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

macro_rules! fixture {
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
        let hd = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
        let phost = VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory])
            .unwrap();
        let rights = $rights;
        let mut id_uses = Q0FieldUses::empty();
        if rights != 4 {
            id_uses = id_uses.with(Q0FieldUse::PrimaryOrder);
        }
        if rights != 5 {
            id_uses = id_uses.with(Q0FieldUse::Projection);
        }
        if rights != 6 {
            id_uses = id_uses.with(Q0FieldUse::Predicate);
        }
        let rank = if rights == 1 {
            Q0FieldUses::empty().with(Q0FieldUse::Projection)
        } else {
            Q0FieldUses::empty().with(Q0FieldUse::RankingKey)
        };
        let grants = [
            Q0FieldGrant::new(ID, id_uses),
            Q0FieldGrant::new(N, rank),
            Q0FieldGrant::new(DEC, Q0FieldUses::empty().with(Q0FieldUse::Projection)),
        ];
        let relation = [
            Q0RelationGrant::new(RELATION, rights != 3, rights != 7, &grants)
                .with_order_rights(rights != 2),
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
        let adapter = Q0OrderAdapter::new(base, Order1ReferenceExecutor::new())
            .with_synthetic_observer(&$observer)
            .unwrap();
        let semantics = SemanticEvidence {
            read_semantics: true,
            write_semantics: true,
            key_order_semantics: true,
        };
        let descriptor =
            Descriptor::local_q0_ordered_reference([9; 32], [10; 32], [15; 32], [12; 32]);
        let review = ReviewedQ0OrderedStaticRecord::new(
            &adapter,
            descriptor,
            scope,
            semantics,
            Q0OrderedConformanceEvidence {
                ordering_operand_output_permission_separation: true,
                exact_stable_null_last_order: true,
                exact_drain: true,
                disjoint_envelope_custody: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = $auth
            .prepare_q0_ordered_static(&adapter, descriptor, scope, review)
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
            FieldDeclaration::new("n", DeclaredType::Integer, true, false).unwrap(),
            FieldDeclaration::new("decimal", DeclaredType::Decimal, true, false).unwrap(),
            FieldDeclaration::new("hidden", DeclaredType::Integer, false, false).unwrap(),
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
        let ident = $db
            .identity()
            .project_for_host(&$auth.view().unwrap())
            .unwrap();
        let layout_id = LayoutIdentity::projected(
            &ident,
            TypeContext::from_effective($db.effective_capabilities()).unwrap(),
            RELATION,
            1,
        )
        .unwrap();
        let defs = [
            FieldSpec::projected(ID, DeclaredType::Integer, false, true).unwrap(),
            FieldSpec::projected(N, DeclaredType::Integer, true, false).unwrap(),
            FieldSpec::projected(DEC, DeclaredType::Decimal, true, false).unwrap(),
            FieldSpec::projected(HIDDEN, DeclaredType::Integer, false, false).unwrap(),
        ];
        let layout = RecordLayout::validate(&layout_id, &defs, &mut grant(&$l)).unwrap();
        let $put = |key_n, v| {
            let key = integer(&$l, key_n);
            let decimal = Value::Decimal(
                BigDecimal::new(
                    &BigInt::from_i64(123, &mut grant(&$l)).unwrap(),
                    &BigInt::from_i64(-1, &mut grant(&$l)).unwrap(),
                    &mut grant(&$l),
                )
                .unwrap(),
            );
            let mut vals = FieldValues::with_capacity(4, &mut grant(&$l)).unwrap();
            for (id, val) in [
                (ID, integer(&$l, key_n)),
                (N, v),
                (DEC, decimal),
                (HIDDEN, integer(&$l, 777)),
            ] {
                vals.push(FieldValue::new(
                    FieldRole::projected(&layout_id, id).unwrap(),
                    val,
                ))
                .unwrap();
            }
            let row = Record::checked(&layout, vals, &key, &mut grant(&$l)).unwrap();
            let mut w = $db.begin_write(grant(&$l)).unwrap();
            assert!(matches!(
                w.write(
                    G1vWriteRequest::Put {
                        object: object(&$l, "items"),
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

fn result_budget() -> Quantities {
    quantities(150_000)
        .with(Dimension::DurationTicks, 0)
        .with(Dimension::NestingDepth, 0)
}
const PROJECT: [[u8; 16]; 1] = [ID];
macro_rules! make {
    ($o:expr,$rank:expr,$projection:expr,$filter:expr,$capacity:expr) => {
        Order1Statement::new(
            Order1Intent::from_selector("q0-order1").unwrap(),
            $o,
            $rank,
            $projection,
            $filter,
            &[],
            &[],
            $capacity,
            result_budget(),
        )
        .unwrap()
    };
}
#[test]
fn actual_order1_null_last_exact_wide_stable_ties_and_original_snapshot() {
    fixture!(l, auth, db, put, observer, clock, 0);
    let o = object(&l, "items");
    let empty = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let result = empty
        .query_q0(make!(&o, N, &PROJECT, None, 0), grant(&l))
        .unwrap();
    assert!(result.as_slice().is_empty());
    release_q0_rows(result).unwrap();
    put(1, integer(&l, 9_007_199_254_740_993));
    put(2, Value::Null);
    put(3, integer(&l, 9_007_199_254_740_992));
    put(4, integer(&l, -1));
    put(5, Value::Null);
    put(6, integer(&l, 9_007_199_254_740_992));
    put(7, integer(&l, 0));
    let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let before = l.snapshot().unwrap().held();
    let result = old
        .query_q0(make!(&o, N, &PROJECT, None, 7), grant(&l))
        .unwrap();
    assert!(result.as_slice().iter().all(|r| r.as_slice().len() == 1));
    let expected = [4, 7, 3, 6, 1, 2, 5];
    assert_eq!(
        result
            .as_slice()
            .iter()
            .map(|row| integer_value(&row.as_slice()[0]))
            .collect::<Vec<_>>(),
        expected
    );
    release_q0_rows(result).unwrap();
    assert_eq!(l.snapshot().unwrap().held(), before);
    put(8, integer(&l, -2));
    let fresh = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let original = old
        .query_q0(make!(&o, N, &PROJECT, None, 7), grant(&l))
        .unwrap();
    assert_eq!(
        original
            .as_slice()
            .iter()
            .map(|r| integer_value(&r.as_slice()[0]))
            .collect::<Vec<_>>(),
        expected
    );
    release_q0_rows(original).unwrap();
    let current = fresh
        .query_q0(make!(&o, N, &PROJECT, None, 8), grant(&l))
        .unwrap();
    assert_eq!(
        current
            .as_slice()
            .iter()
            .map(|r| integer_value(&r.as_slice()[0]))
            .collect::<Vec<_>>(),
        [8, 4, 7, 3, 6, 1, 2, 5]
    );
    release_q0_rows(current).unwrap();
    fresh.end().unwrap();
    old.end().unwrap();
    empty.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}
#[test]
fn actual_order1_fixed_stage_filters_and_no_partial_prefix() {
    fixture!(l, auth, db, put, observer, clock, 0);
    let o = object(&l, "items");
    put(1, integer(&l, 2));
    put(2, Value::Null);
    put(3, integer(&l, -1));
    let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let cut = integer(&l, 1);
    let pred = [Q0Predicate::Compare(
        Q0CompareOp::Gt,
        Q0Operand::Field(ID),
        Q0Operand::Literal(
            Q0Domain {
                declared: DeclaredType::Integer,
                nullable: false,
            },
            &cut,
        ),
    )];
    let held = l.snapshot().unwrap().held();
    let result = read
        .query_q0(make!(&o, N, &PROJECT, Some(&pred), 2), grant(&l))
        .unwrap();
    assert_eq!(
        result
            .as_slice()
            .iter()
            .map(|r| integer_value(&r.as_slice()[0]))
            .collect::<Vec<_>>(),
        [3, 2]
    );
    release_q0_rows(result).unwrap();
    assert_eq!(l.snapshot().unwrap().held(), held);
    assert_eq!(
        read.query_q0(make!(&o, N, &PROJECT, None, 2), grant(&l))
            .err()
            .unwrap()
            .code(),
        ErrorCode::ResourceExhausted
    );
    assert_eq!(l.snapshot().unwrap().held(), held);
    let result = read
        .query_q0(make!(&o, N, &PROJECT, None, 3), grant(&l))
        .unwrap();
    assert_eq!(
        result
            .as_slice()
            .iter()
            .map(|r| integer_value(&r.as_slice()[0]))
            .collect::<Vec<_>>(),
        [3, 1, 2]
    );
    release_q0_rows(result).unwrap();
    assert_eq!(l.snapshot().unwrap().held(), held);
    read.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}
#[test]
fn actual_order1_independent_ranking_permissions_and_hidden_absent() {
    for rights in 1..=7 {
        fixture!(l, auth, db, put, observer, clock, rights);
        let o = object(&l, "items");
        put(1, integer(&l, 2));
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let cut = integer(&l, 0);
        let pred = [Q0Predicate::Compare(
            Q0CompareOp::Gt,
            Q0Operand::Field(ID),
            Q0Operand::Literal(
                Q0Domain {
                    declared: DeclaredType::Integer,
                    nullable: false,
                },
                &cut,
            ),
        )];
        let held = l.snapshot().unwrap().held();
        let err = read
            .query_q0(make!(&o, N, &PROJECT, Some(&pred), 2), grant(&l))
            .err()
            .unwrap();
        assert_eq!(err.code(), ErrorCode::Denied, "rights {rights}");
        assert_eq!(l.snapshot().unwrap().held(), held);
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    fixture!(l, auth, db, put, observer, clock, 0);
    let o = object(&l, "items");
    put(1, integer(&l, 2));
    let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let held = l.snapshot().unwrap().held();
    for work in 0..=350 {
        let check = |rank| {
            let before = l.snapshot().unwrap().consumed().get(Dimension::WorkUnits);
            let budget = l
                .admit(Estimate::known(
                    quantities(200_000).with(Dimension::WorkUnits, work),
                ))
                .unwrap();
            let err = read
                .query_q0(make!(&o, rank, &PROJECT, None, 2), budget)
                .err()
                .unwrap();
            let spent = l.snapshot().unwrap().consumed().get(Dimension::WorkUnits) - before;
            assert_eq!(l.snapshot().unwrap().held(), held);
            (err, spent)
        };
        assert_eq!(check(HIDDEN), check(99_u128.to_be_bytes()), "work {work}");
    }
    let ok = read
        .query_q0(make!(&o, N, &PROJECT, None, 1), grant(&l))
        .unwrap();
    assert_eq!(ok.as_slice().len(), 1);
    release_q0_rows(ok).unwrap();
    read.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}
#[test]
fn actual_order1_cancellation_during_source_and_before_transfer_and_transfer_won() {
    fixture!(l, auth, db, put, observer, clock, 0);
    put(1, integer(&l, 2));
    put(2, integer(&l, -1));
    put(3, Value::Null);
    let o = object(&l, "items");
    let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let held = l.snapshot().unwrap().held();
    let statement = || make!(&o, N, &PROJECT, None, 3);
    observer.arm_scan().unwrap();
    let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
    std::thread::scope(|s| {
        let worker = s.spawn(|| ticket.execute(statement()));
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
        let worker = s.spawn(|| ticket.execute(statement()));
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
    let result = std::thread::scope(|s| {
        let worker = s.spawn(|| ticket.execute(statement()));
        observer.wait_after().unwrap();
        assert_eq!(
            cancel.cancel().unwrap(),
            Q0CancellationObservation::TransferAlreadyWon
        );
        observer.release_after().unwrap();
        worker.join().unwrap().unwrap()
    });
    assert_eq!(
        result
            .as_slice()
            .iter()
            .map(|r| integer_value(&r.as_slice()[0]))
            .collect::<Vec<_>>(),
        [2, 1, 3]
    );
    assert_ne!(l.snapshot().unwrap().held(), held);
    release_q0_rows(result).unwrap();
    assert_eq!(l.snapshot().unwrap().held(), held);
    read.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}
#[test]
fn actual_order1_newer_root_before_original_transfer_cannot_retarget() {
    fixture!(l, auth, db, put, observer, clock, 0);
    put(1, integer(&l, 2));
    put(2, integer(&l, -1));
    let o = object(&l, "items");
    let original = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    observer.arm_before().unwrap();
    let (ticket, cancel) = original.prepare_q0(grant(&l)).unwrap();
    let rows = std::thread::scope(|s| {
        let request = make!(&o, N, &PROJECT, None, 3);
        let worker = s.spawn(|| ticket.execute(request));
        let witness = observer.wait_before().unwrap();
        assert_eq!(witness.stamp().frontier(), 3);
        // Actual new root published after original source began and drained,
        // before original complete result release; never re-open the source.
        assert_eq!(put(3, integer(&l, -2)), 4);
        observer.release_before().unwrap();
        drop(cancel);
        worker.join().unwrap().unwrap()
    });
    assert_eq!(
        rows.as_slice()
            .iter()
            .map(|r| integer_value(&r.as_slice()[0]))
            .collect::<Vec<_>>(),
        [2, 1]
    );
    release_q0_rows(rows).unwrap();
    let current = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let rows = current
        .query_q0(make!(&o, N, &PROJECT, None, 3), grant(&l))
        .unwrap();
    assert_eq!(
        rows.as_slice()
            .iter()
            .map(|r| integer_value(&r.as_slice()[0]))
            .collect::<Vec<_>>(),
        [3, 2, 1]
    );
    release_q0_rows(rows).unwrap();
    current.end().unwrap();
    original.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}
