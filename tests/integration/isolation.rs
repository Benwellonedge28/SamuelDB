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
    CheckedText, CreationSpec, DeclaredType, G1vReadRequest, G1vReadResult, G1vWriteRequest,
    G1vWriteResult, ObjectRef, OwnedCreationSpec, PageTerminal, Range, RowOrValue, Value,
    Visibility,
};
use samueldb_numeric::{BigInt, Sign};
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
use samueldb_registry::{
    Descriptor, LocalScope, Registry, ReviewedStaticRecord, Role, SemanticEvidence,
};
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
fn assert_entry(e: &samueldb_model::Entry<'_, '_>, key: i128, value: i128, vis: Visibility) {
    assert_eq!(integer_value(e.key()), key);
    let RowOrValue::Value(v) = e.value() else {
        panic!("expected KV")
    };
    assert_eq!(integer_value(v), value);
    assert_eq!(e.visibility(), vis);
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
macro_rules! host {
    ($l:ident,$registry:ident,$auth:ident,$adapter:ident,$db:ident,$actions:expr,$objects:expr) => {
        let $l = ledger();
        host_on_ledger!($l, $registry, $auth, $adapter, $db, clock, $actions, $objects);
    };
}
macro_rules! host_on_ledger {
    ($l:ident,$registry:ident,$auth:ident,$adapter:ident,$db:ident,$clock:ident,$actions:expr,$objects:expr) => {
        let mut $registry = Registry::new(grant(&$l), 8).unwrap();
        let mut $auth = $registry.bootstrap().unwrap();
        let boot_view = $auth.view().unwrap();
        let scope = LocalScope::from_reviewed_label([7; 16]);
        let ctx = LocalContext::new(
            SyntheticPrincipal::from_host_label([8; 16]).unwrap(),
            scope,
            Namespace::Main,
            1,
        );
        let desc = Descriptor::local_g1v([9; 32], [10; 32]);
        let owner = ProviderOwner::new();
        let $clock = SyntheticClock::new(1);
        let store = MemoryStore::new(
            HostRootIdentity::from_registry_view(&boot_view),
            &owner,
            &$clock,
            MemoryCapacity {
                roots: 16,
                pins: 16,
                borrows: 16,
            },
        )
        .unwrap();
        let hdesc = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
        let phost = VolatileHost::qualify(
            hdesc,
            hdesc,
            &[samueldb_platform::Capability::VolatileMemory],
        )
        .unwrap();
        let $adapter = VolatileAdapter::new(
            store,
            HostRootIdentity::from_registry_view(&boot_view),
            LocalPolicy::new(ctx, PermissionSet::new($actions, $objects)),
            BoundG1vEncoder::new(phost.memory_provider()),
            AdapterBudget {
                catalog_capacity: 8,
                provider_open: quantities(100_000)
                    .with(Dimension::NestingDepth, 0)
                    .with(Dimension::DurationTicks, 0),
                provider_begin: quantities(10_000)
                    .with(Dimension::NestingDepth, 0)
                    .with(Dimension::DurationTicks, 100),
                member_read: quantities(100_000)
                    .with(Dimension::NestingDepth, 0)
                    .with(Dimension::DurationTicks, 100),
                provider_prepare: quantities(100_000)
                    .with(Dimension::NestingDepth, 0)
                    .with(Dimension::DurationTicks, 100),
                page_limit: 8,
            },
        );
        let reviewed = ReviewedStaticRecord {
            descriptor: desc,
            scope,
            semantic_evidence: SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
        };
        let binding = $auth
            .prepare_static(&$adapter, desc, scope, reviewed)
            .unwrap();
        let binding = $auth
            .bind_approved_static(binding, boot_view.generation())
            .unwrap();
        let view = $auth.view().unwrap();
        // Unsupported before provider opening, not a durability test.
        let before = $auth.usage().unwrap();
        let unsupported = DatabaseBuilder::validate(
            view.project_same_root(),
            ctx,
            CapabilityRequest::volatile(&[Capability::Durability], &[]),
            quantities(4_000_000),
            8,
            &mut grant(&$l),
        );
        assert_eq!(unsupported.err().unwrap().code(), ErrorCode::Unsupported);
        let after = $auth.usage().unwrap();
        assert_eq!(before.pending, after.pending);
        assert_eq!(before.adopted, after.adopted);
        let open = DatabaseBuilder::validate(
            view.project_same_root(),
            ctx,
            CapabilityRequest::volatile(
                &[
                    Capability::Volatile,
                    Capability::TypedRead,
                    Capability::TypedWrite,
                    Capability::ExactKeys,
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
        assert_eq!($db.opening_stamp().frontier(), 0);
        assert_eq!($db.opening_stamp().catalog_epoch(), 0);
        assert_eq!($auth.usage().unwrap().adopted, 1);
    };
}
macro_rules! create_kv {
    ($w:ident,$l:ident,$name:expr,$epoch:expr) => {
        $w.write(
            G1vWriteRequest::CreateKV {
                spec: OwnedCreationSpec::copy_from(
                    CreationSpec::Kv {
                        name: $name,
                        key: DeclaredType::Integer,
                        value: DeclaredType::Integer,
                    },
                    &mut grant(&$l),
                )
                .unwrap(),
                expected_epoch: $epoch,
            },
            grant(&$l),
        )
        .unwrap()
    };
}
macro_rules! get {
    ($r:ident,$l:ident,$name:expr,$key:expr) => {
        $r.read(
            G1vReadRequest::Get {
                object: object(&$l, $name),
                key: integer(&$l, $key),
            },
            grant(&$l),
        )
    };
}
macro_rules! put {
    ($w:ident,$l:ident,$name:expr,$key:expr,$value:expr) => {
        $w.write(
            G1vWriteRequest::Put {
                object: object(&$l, $name),
                key: integer(&$l, $key),
                row_or_value: RowOrValue::Value(integer(&$l, $value)),
            },
            grant(&$l),
        )
    };
}
#[test]
fn real_volatile_kv_snapshot_publication_abort() {
    host!(
        l,
        registry,
        auth,
        adapter,
        db,
        full_actions(),
        ObjectScope::AllMain
    );
    let genesis = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let mut w = db.begin_write(grant(&l)).unwrap();
    assert!(matches!(
        create_kv!(w, l, "items", 0),
        G1vWriteResult::Staged(_)
    ));
    let create = w.commit(grant(&l)).unwrap();
    assert_eq!((create.frontier(), create.catalog_epoch()), (1, 1));
    assert_eq!(create.stamp().database_id(), db.identity().database_id());
    w.end_committed().unwrap();
    assert!(matches!(
        get!(genesis, l, "items", 9007199254740993).unwrap(),
        G1vReadResult::NotFound
    ));
    genesis.end().unwrap();

    let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    assert!(matches!(
        get!(old, l, "items", 9007199254740993).unwrap(),
        G1vReadResult::NotFound
    ));
    let mut w = db.begin_write(grant(&l)).unwrap();
    assert_eq!(
        db.begin_write(grant(&l)).err().unwrap().code(),
        ErrorCode::Busy
    );
    let staged = put!(w, l, "items", 9007199254740993, 123).unwrap();
    assert!(matches!(staged, G1vWriteResult::Staged(_)));
    match w
        .write(
            G1vWriteRequest::Get {
                object: object(&l, "items"),
                key: integer(&l, 9007199254740993),
            },
            grant(&l),
        )
        .unwrap()
    {
        G1vWriteResult::Found(e) => assert_entry(&e, 9007199254740993, 123, Visibility::Staged),
        _ => panic!("writer lost staged value"),
    }
    assert!(matches!(
        get!(old, l, "items", 9007199254740993).unwrap(),
        G1vReadResult::NotFound
    ));
    let commit = w.commit(grant(&l)).unwrap();
    assert_eq!((commit.frontier(), commit.catalog_epoch()), (2, 1));
    assert_eq!(commit.stamp().database_id(), db.identity().database_id());
    w.end_committed().unwrap();
    assert!(matches!(
        get!(old, l, "items", 9007199254740993).unwrap(),
        G1vReadResult::NotFound
    ));
    let new = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    match get!(new, l, "items", 9007199254740993).unwrap() {
        G1vReadResult::Found(e) => {
            assert_entry(e.entry(), 9007199254740993, 123, Visibility::Committed(2))
        }
        _ => panic!("expected committed value"),
    }
    old.end().unwrap();
    new.end().unwrap();

    let mut w = db.begin_write(grant(&l)).unwrap();
    assert!(matches!(
        put!(w, l, "items", 9007199254740993, 999).unwrap(),
        G1vWriteResult::Staged(_)
    ));
    w.abort().unwrap();
    let fresh = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    match get!(fresh, l, "items", 9007199254740993).unwrap() {
        G1vReadResult::Found(e) => {
            assert_entry(e.entry(), 9007199254740993, 123, Visibility::Committed(2))
        }
        _ => panic!("aborted value escaped"),
    }
    fresh.end().unwrap();

    // Exact order, coverage and original cursor binding across two public reads.
    let mut w = db.begin_write(grant(&l)).unwrap();
    for n in [-1, 2, 256] {
        assert!(matches!(
            put!(w, l, "items", n, n).unwrap(),
            G1vWriteResult::Staged(_)
        ));
    }
    w.commit(grant(&l)).unwrap();
    w.end_committed().unwrap();
    let r = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let other = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    macro_rules! scan_req {
        ($continuation:expr) => {
            G1vReadRequest::Scan {
                object: object(&l, "items"),
                range: Range::new(integer(&l, -2), integer(&l, 257)),
                requested_page_size: 2,
                continuation: $continuation,
            }
        };
    }
    let G1vReadResult::Page(page) = r.read(scan_req!(None), grant(&l)).unwrap() else {
        panic!("expected first page")
    };
    let (entries, terminal) = page.into_page().into_parts();
    assert_eq!(entries.as_slice().len(), 2);
    assert_entry(&entries.as_slice()[0], -1, -1, Visibility::Committed(3));
    assert_entry(&entries.as_slice()[1], 2, 2, Visibility::Committed(3));
    let PageTerminal::More(cursor) = terminal else {
        panic!("missing continuation")
    };
    drop(entries);
    let G1vReadResult::Page(page) = r.read(scan_req!(Some(cursor)), grant(&l)).unwrap() else {
        panic!("expected second page")
    };
    assert_eq!(page.entries().len(), 1);
    assert_entry(&page.entries()[0], 256, 256, Visibility::Committed(3));
    assert!(matches!(page.terminal(), PageTerminal::Complete));
    drop(page);
    let G1vReadResult::Page(page) = r.read(scan_req!(None), grant(&l)).unwrap() else {
        panic!("expected page")
    };
    let (_, terminal) = page.into_page().into_parts();
    let PageTerminal::More(cursor) = terminal else {
        panic!("missing continuation")
    };
    assert_eq!(
        other
            .read(scan_req!(Some(cursor)), grant(&l))
            .err()
            .unwrap()
            .code(),
        ErrorCode::Denied
    );

    // Same writer, different overlay generation: stale continuation, no replay.
    let mut overlay = db.begin_write(grant(&l)).unwrap();
    let G1vWriteResult::Page(page) = overlay
        .write(
            G1vWriteRequest::Scan {
                object: object(&l, "items"),
                range: Range::new(integer(&l, -2), integer(&l, 257)),
                requested_page_size: 2,
                continuation: None,
            },
            grant(&l),
        )
        .unwrap()
    else {
        panic!("expected writer page")
    };
    let (_, terminal) = page.into_parts();
    let PageTerminal::More(cursor) = terminal else {
        panic!("expected writer cursor")
    };
    put!(overlay, l, "items", 1, 1).unwrap();
    assert_eq!(
        overlay
            .write(
                G1vWriteRequest::Scan {
                    object: object(&l, "items"),
                    range: Range::new(integer(&l, -2), integer(&l, 257)),
                    requested_page_size: 2,
                    continuation: Some(cursor)
                },
                grant(&l)
            )
            .err()
            .unwrap()
            .code(),
        ErrorCode::StaleCursor
    );
    overlay.abort().unwrap();

    // Deletion commits once; original readers still observe previous version.
    let mut w = db.begin_write(grant(&l)).unwrap();
    assert!(matches!(
        w.write(
            G1vWriteRequest::Delete {
                object: object(&l, "items"),
                key: integer(&l, 2)
            },
            grant(&l)
        )
        .unwrap(),
        G1vWriteResult::Staged(_)
    ));
    assert!(matches!(
        w.write(
            G1vWriteRequest::Get {
                object: object(&l, "items"),
                key: integer(&l, 2)
            },
            grant(&l)
        )
        .unwrap(),
        G1vWriteResult::NotFound
    ));
    w.commit(grant(&l)).unwrap();
    w.end_committed().unwrap();
    assert!(matches!(
        get!(r, l, "items", 2).unwrap(),
        G1vReadResult::Found(_)
    ));
    let post_delete = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    assert!(matches!(
        get!(post_delete, l, "items", 2).unwrap(),
        G1vReadResult::NotFound
    ));
    r.end().unwrap();
    other.end().unwrap();
    post_delete.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}
#[test]
fn real_relation_exact_decimal_row() {
    use samueldb_model::{
        FieldDeclaration, FieldRole, FieldSpec, FieldValue, FieldValues, Record, RecordLayout,
        TypeContext,
    };
    use samueldb_numeric::BigDecimal;
    use samueldb_types::LayoutIdentity;
    host!(
        l,
        registry,
        auth,
        adapter,
        db,
        full_actions(),
        ObjectScope::AllMain
    );
    let genesis = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let mut w = db.begin_write(grant(&l)).unwrap();
    let fields = [
        FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap(),
        FieldDeclaration::new("price", DeclaredType::Decimal, true, false).unwrap(),
    ];
    let spec = OwnedCreationSpec::copy_from(
        CreationSpec::Relation {
            name: "items",
            fields: &fields,
        },
        &mut grant(&l),
    )
    .unwrap();
    assert!(matches!(
        w.write(
            G1vWriteRequest::CreateRelation {
                spec,
                expected_epoch: 0
            },
            grant(&l)
        )
        .unwrap(),
        G1vWriteResult::Staged(_)
    ));
    let create = w.commit(grant(&l)).unwrap();
    assert_eq!((create.frontier(), create.catalog_epoch()), (1, 1));
    w.end_committed().unwrap();
    assert!(matches!(
        get!(genesis, l, "items", 9007199254740993).unwrap(),
        G1vReadResult::NotFound
    ));
    genesis.end().unwrap();
    // Expected first descriptor metadata is an inert caller-projected input,
    // not a manufactured result or authorization. Actual owner must validate it.
    let host_identity = db
        .identity()
        .project_for_host(&auth.view().unwrap())
        .unwrap();
    let layout_id = LayoutIdentity::projected(
        &host_identity,
        TypeContext::from_effective(db.effective_capabilities()).unwrap(),
        2_u128.to_be_bytes(),
        1,
    )
    .unwrap();
    let defs = [
        FieldSpec::projected(1_u128.to_be_bytes(), DeclaredType::Integer, false, true).unwrap(),
        FieldSpec::projected(2_u128.to_be_bytes(), DeclaredType::Decimal, true, false).unwrap(),
    ];
    let layout = RecordLayout::validate(&layout_id, &defs, &mut grant(&l)).unwrap();
    let key = integer(&l, 9007199254740993);
    let mut cells = FieldValues::with_capacity(2, &mut grant(&l)).unwrap();
    cells
        .push(FieldValue::new(
            FieldRole::projected(&layout_id, 1_u128.to_be_bytes()).unwrap(),
            integer(&l, 9007199254740993),
        ))
        .unwrap();
    let price = BigDecimal::new(
        &BigInt::from_i64(1230, &mut grant(&l)).unwrap(),
        &BigInt::from_i64(-2, &mut grant(&l)).unwrap(),
        &mut grant(&l),
    )
    .unwrap();
    cells
        .push(FieldValue::new(
            FieldRole::projected(&layout_id, 2_u128.to_be_bytes()).unwrap(),
            Value::Decimal(price),
        ))
        .unwrap();
    let row = Record::checked(&layout, cells, &key, &mut grant(&l)).unwrap();
    let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let mut w = db.begin_write(grant(&l)).unwrap();
    assert!(matches!(
        w.write(
            G1vWriteRequest::Put {
                object: object(&l, "items"),
                key,
                row_or_value: RowOrValue::Row(row)
            },
            grant(&l)
        )
        .unwrap(),
        G1vWriteResult::Staged(_)
    ));
    fn v(n: &BigInt<'_>) -> i128 {
        let m = n
            .limbs()
            .iter()
            .rev()
            .fold(0_i128, |x, &y| (x << 32) + i128::from(y));
        if n.sign() == Sign::Negative {
            -m
        } else {
            m
        }
    }
    fn check(e: &samueldb_model::Entry<'_, '_>, vis: Visibility) {
        assert_eq!(e.visibility(), vis);
        assert_eq!(integer_value(e.key()), 9007199254740993);
        let RowOrValue::Row(row) = e.value() else {
            panic!("expected relation")
        };
        let fields = row.fields();
        assert_eq!(fields.len(), 2);
        assert_eq!(integer_value(fields[0].value()), 9007199254740993);
        let Value::Decimal(d) = fields[1].value() else {
            panic!("expected exact decimal")
        };
        assert_eq!((v(d.coefficient()), v(d.exponent())), (123, -1));
    }
    let G1vWriteResult::Found(e) = w
        .write(
            G1vWriteRequest::Get {
                object: object(&l, "items"),
                key: integer(&l, 9007199254740993),
            },
            grant(&l),
        )
        .unwrap()
    else {
        panic!("staged row lost")
    };
    check(&e, Visibility::Staged);
    drop(e);
    assert!(matches!(
        get!(old, l, "items", 9007199254740993).unwrap(),
        G1vReadResult::NotFound
    ));
    let committed = w.commit(grant(&l)).unwrap();
    assert_eq!((committed.frontier(), committed.catalog_epoch()), (2, 1));
    w.end_committed().unwrap();
    let new = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let G1vReadResult::Found(e) = get!(new, l, "items", 9007199254740993).unwrap() else {
        panic!("committed row lost")
    };
    check(e.entry(), Visibility::Committed(2));
    drop(e);
    assert!(matches!(
        get!(old, l, "items", 9007199254740993).unwrap(),
        G1vReadResult::NotFound
    ));
    old.end().unwrap();
    new.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}

// R168 uses the existing isolation target and the statically registered local
// Q0 adapter. The original four typed fixture rows are independent SQL oracles.
#[cfg(feature = "sql0-q0")]
mod sql0_q0 {
    use super::*;
    use samueldb_core::{Q0CancellationObservation, SyntheticQ0ReleaseObserver};
    use samueldb_model::{
        FieldDeclaration, FieldRole, FieldSpec, FieldValue, FieldValues, Record, RecordLayout,
        TypeContext,
    };
    use samueldb_numeric::{BigDecimal, BigRational};
    use samueldb_query::{
        language::sql::parse_sql0, Q0Argument, Q0Domain, Q0ReferenceExecutor, Q0Statement,
    };
    use samueldb_registry::{Q0ConformanceEvidence, ReviewedQ0StaticRecord};
    use samueldb_security::{
        Q0FieldGrant, Q0FieldPolicy, Q0FieldUse, Q0FieldUses, Q0RelationGrant,
    };
    use samueldb_transaction::Q0Adapter;
    use samueldb_types::LayoutIdentity;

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
    fn text<'v>(v: &'v Value<'_>) -> &'v [u8] {
        match v {
            Value::Text(t) => t.as_bytes(),
            _ => panic!("expected text"),
        }
    }

    // Test-only static owner fixture. No replacement EnginePort or metadata,
    // evaluator, authority callback, result gate, or alternative scanner.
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
            let hd =
                HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
            let phost =
                VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory])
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
                FieldSpec::projected(1_u128.to_be_bytes(), DeclaredType::Integer, false, true)
                    .unwrap(),
                FieldSpec::projected(2_u128.to_be_bytes(), DeclaredType::Decimal, true, false)
                    .unwrap(),
                FieldSpec::projected(3_u128.to_be_bytes(), DeclaredType::Rational, false, false)
                    .unwrap(),
                FieldSpec::projected(4_u128.to_be_bytes(), DeclaredType::Text, false, false)
                    .unwrap(),
                FieldSpec::projected(5_u128.to_be_bytes(), DeclaredType::Boolean, true, false)
                    .unwrap(),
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
    macro_rules! request {
        ($r:ident,$l:ident,$relation:ident,$text:expr,$args:expr,$budget:expr) => {{
            (|| -> samueldb_error::Result<_> {
                let parsed = parse_sql0($text, &mut grant(&$l))?;
                let result =
                    Q0Statement::from_sql0(&$relation, 2_u128.to_be_bytes(), &parsed, $args)
                        .and_then(|statement| $r.query_q0(statement, $budget));
                parsed.release_checked()?;
                result
            })()
        }};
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

    #[test]
    fn actual_sql0_exact_goldens_projection_and_historical_cut() {
        fixture!(l, auth, db, old, read, observer, true);
        let relation = object(&l, "items");
        let price = decimal(&l, 123, -1);
        let lower = integer(&l, 0);
        let args = [
            Q0Argument {
                slot: 1,
                domain: Q0Domain {
                    declared: DeclaredType::Decimal,
                    nullable: false,
                },
                value: &price,
            },
            Q0Argument {
                slot: 2,
                domain: Q0Domain {
                    declared: DeclaredType::Integer,
                    nullable: false,
                },
                value: &lower,
            },
        ];
        let initial = l.snapshot().unwrap().held();
        let query = "SELECT id, label FROM items WHERE NOT active OR price = $1 AND id > $2;";
        let result = request!(read, l, relation, query, &args, grant(&l)).unwrap();
        let rows = result.as_slice();
        assert_eq!(rows.len(), 2);
        assert_eq!(integer_value(&rows[0].as_slice()[0]), 256);
        assert_eq!(text(&rows[0].as_slice()[1]), "É".as_bytes());
        assert_eq!(integer_value(&rows[1].as_slice()[0]), 9_007_199_254_740_993);
        assert_eq!(text(&rows[1].as_slice()[1]), "é".as_bytes());
        assert_ne!(l.snapshot().unwrap().held(), initial);
        drop(result);
        assert_eq!(l.snapshot().unwrap().held(), initial);
        let prior = request!(old, l, relation, query, &args, grant(&l)).unwrap();
        assert_eq!(prior.as_slice().len(), 1);
        assert_eq!(integer_value(&prior.as_slice()[0].as_slice()[0]), 256);
        drop(prior);
        assert_eq!(l.snapshot().unwrap().held(), initial);

        let half = rational(&l, 1, 2);
        let half_arg = [Q0Argument {
            slot: 1,
            domain: Q0Domain {
                declared: DeclaredType::Rational,
                nullable: false,
            },
            value: &half,
        }];
        let result = request!(
            read,
            l,
            relation,
            "SELECT label, id FROM items WHERE ratio < $1",
            &half_arg,
            grant(&l)
        )
        .unwrap();
        let rows = result.as_slice();
        assert_eq!(rows.len(), 3);
        for (row, (label, key)) in
            rows.iter()
                .zip([("z", -1), ("aa", 2), ("é", 9_007_199_254_740_993)])
        {
            assert_eq!(text(&row.as_slice()[0]), label.as_bytes());
            assert_eq!(integer_value(&row.as_slice()[1]), key);
        }
        drop(result);
        let empty = request!(
            read,
            l,
            relation,
            "SELECT id FROM items WHERE price = NULL",
            &[],
            grant(&l)
        )
        .unwrap();
        assert!(empty.as_slice().is_empty());
        drop(empty);
        let only_null = request!(
            read,
            l,
            relation,
            "SELECT id FROM ITEMS WHERE price IS NULL",
            &[],
            grant(&l)
        )
        .unwrap();
        assert_eq!(only_null.as_slice().len(), 1);
        assert_eq!(integer_value(&only_null.as_slice()[0].as_slice()[0]), 2);
        drop(only_null);
        let exact = request!(
            read,
            l,
            relation,
            "SELECT id FROM items WHERE label = 'é' AND price = 12.30",
            &[],
            grant(&l)
        )
        .unwrap();
        assert_eq!(exact.as_slice().len(), 1);
        assert_eq!(
            integer_value(&exact.as_slice()[0].as_slice()[0]),
            9_007_199_254_740_993
        );
        drop(exact);
        let typed_null = Value::Null;
        let null_arg = [Q0Argument {
            slot: 1,
            domain: Q0Domain {
                declared: DeclaredType::Decimal,
                nullable: true,
            },
            value: &typed_null,
        }];
        let exact_null = request!(
            read,
            l,
            relation,
            "SELECT id FROM \"items\" WHERE price = $1 OR price IS NULL",
            &null_arg,
            grant(&l)
        )
        .unwrap();
        assert_eq!(exact_null.as_slice().len(), 1);
        assert_eq!(integer_value(&exact_null.as_slice()[0].as_slice()[0]), 2);
        drop(exact_null);
        finish!(auth, db, old, read);
    }

    #[test]
    fn actual_sql0_refusals_are_atomic_and_hidden_names_indistinguishable() {
        let foreign = ledger();
        fixture!(l, auth, db, old, read, observer, false);
        let relation = object(&l, "items");
        let baseline = l.snapshot().unwrap().held();
        for (source, expected) in [
            (
                "SELECT id FROM items WHERE label = 'z",
                ErrorCode::InvalidValue,
            ),
            ("SELECT id FROM items LIMIT", ErrorCode::InvalidValue),
            (
                "SELECT id FROM items; SELECT id FROM items",
                ErrorCode::InvalidValue,
            ),
            ("SELECT * FROM items", ErrorCode::Unsupported),
            (
                "SELECT id FROM items ORDER BY id ASC",
                ErrorCode::Unsupported,
            ),
            ("SELECT id FROM items LIMIT 0", ErrorCode::Unsupported),
            (
                "SELECT id FROM items WHERE FALSE AND active",
                ErrorCode::Denied,
            ),
            (
                "SELECT id FROM items WHERE FALSE AND nonexistent",
                ErrorCode::Denied,
            ),
            ("SELECT id FROM other", ErrorCode::Denied),
            ("SELECT id FROM \"Items\"", ErrorCode::Denied),
            (
                "SELECT id FROM items WHERE price = 12",
                ErrorCode::InvalidValue,
            ),
            (
                "SELECT id FROM items WHERE NULL = NULL",
                ErrorCode::InvalidValue,
            ),
            (
                "SELECT id FROM items WHERE price = $2",
                ErrorCode::InvalidValue,
            ),
        ] {
            // This short original grant cannot satisfy the configured physical
            // member reservation; each refusal must happen before that stage.
            let short = l.admit(Estimate::known(quantities(20_000))).unwrap();
            let refusal = request!(read, l, relation, source, &[], short)
                .err()
                .unwrap();
            assert_eq!(refusal.code(), expected, "{source}");
            assert_eq!(l.snapshot().unwrap().held(), baseline);
        }
        let hidden = request!(
            read,
            l,
            relation,
            "SELECT id FROM items WHERE FALSE AND active",
            &[],
            grant(&l)
        )
        .err()
        .unwrap();
        let missing = request!(
            read,
            l,
            relation,
            "SELECT id FROM items WHERE FALSE AND nonexistent",
            &[],
            grant(&l)
        )
        .err()
        .unwrap();
        assert_eq!(
            (hidden.code(), hidden.phase(), hidden.disposition()),
            (missing.code(), missing.phase(), missing.disposition())
        );
        assert_eq!(l.snapshot().unwrap().held(), baseline);

        let parsed = parse_sql0("SELECT id FROM items", &mut grant(&l)).unwrap();
        let wrong_id =
            Q0Statement::from_sql0(&relation, 3_u128.to_be_bytes(), &parsed, &[]).unwrap();
        assert_eq!(
            read.query_q0(wrong_id, grant(&l)).err().unwrap().code(),
            ErrorCode::Denied
        );
        parsed.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        let foreign_parsed = parse_sql0("SELECT id FROM items", &mut grant(&foreign)).unwrap();
        let foreign_before = foreign.snapshot().unwrap().held();
        let foreign_request =
            Q0Statement::from_sql0(&relation, 2_u128.to_be_bytes(), &foreign_parsed, &[]).unwrap();
        assert_eq!(
            read.query_q0(foreign_request, grant(&l))
                .err()
                .unwrap()
                .code(),
            ErrorCode::Denied
        );
        assert_eq!(foreign.snapshot().unwrap().held(), foreign_before);
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        foreign_parsed.release_checked().unwrap();
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
        let short = l.admit(Estimate::known(quantities(20_000))).unwrap();
        let error = request!(read, l, relation, "SELECT id FROM items", &[], short)
            .err()
            .unwrap();
        assert_eq!(error.code(), ErrorCode::ResourceExhausted);
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        let valid = request!(read, l, relation, "SELECT id FROM items", &[], grant(&l)).unwrap();
        assert_eq!(valid.as_slice().len(), 4);
        drop(valid);
        assert_eq!(l.snapshot().unwrap().held(), baseline);

        // At a later independent fixture cut, "other" really exists. SQL text
        // cannot swap the explicitly selected original items descriptor for it.
        let cols = [FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap()];
        let spec = OwnedCreationSpec::copy_from(
            CreationSpec::Relation {
                name: "other",
                fields: &cols,
            },
            &mut grant(&l),
        )
        .unwrap();
        let mut writer = db.begin_write(grant(&l)).unwrap();
        assert!(matches!(
            writer
                .write(
                    G1vWriteRequest::CreateRelation {
                        spec,
                        expected_epoch: 1
                    },
                    grant(&l)
                )
                .unwrap(),
            G1vWriteResult::Staged(_)
        ));
        let commitment = writer.commit(grant(&l)).unwrap();
        assert_eq!((commitment.frontier(), commitment.catalog_epoch()), (6, 2));
        writer.end_committed().unwrap();
        let later = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let before = l.snapshot().unwrap().held();
        let actual = request!(later, l, relation, "SELECT id FROM other", &[], grant(&l))
            .err()
            .unwrap();
        let absent = request!(later, l, relation, "SELECT id FROM absent", &[], grant(&l))
            .err()
            .unwrap();
        assert_eq!(actual.code(), ErrorCode::Denied);
        assert_eq!(
            (actual.code(), actual.phase(), actual.disposition()),
            (absent.code(), absent.phase(), absent.disposition())
        );
        assert_eq!(l.snapshot().unwrap().held(), before);
        later.end().unwrap();
        finish!(auth, db, old, read);
    }

    #[test]
    fn actual_sql0_cancel_after_complete_drain_refuses_and_restores_custody() {
        fixture!(l, auth, db, old, read, observer, true);
        let relation = object(&l, "items");
        let parsed = parse_sql0("SELECT id FROM items", &mut grant(&l)).unwrap();
        let initial = l.snapshot().unwrap().held();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        let hidden_or_absent =
            Q0Statement::from_sql0(&relation, 2_u128.to_be_bytes(), &parsed, &[]).unwrap();
        assert_eq!(
            cancel.cancel().unwrap(),
            Q0CancellationObservation::AppliedBeforeTransfer
        );
        assert_eq!(
            ticket.execute(hidden_or_absent).err().unwrap().code(),
            ErrorCode::Cancelled
        );
        assert_eq!(l.snapshot().unwrap().held(), initial);
        let statement =
            Q0Statement::from_sql0(&relation, 2_u128.to_be_bytes(), &parsed, &[]).unwrap();
        observer.arm_before().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        let refusal = std::thread::scope(|s| {
            let worker = s.spawn(|| ticket.execute(statement));
            let witness = observer.wait_before().unwrap();
            assert_eq!(
                (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                (5, 1)
            );
            assert!(!worker.is_finished());
            assert_eq!(
                cancel.cancel().unwrap(),
                Q0CancellationObservation::AppliedBeforeTransfer
            );
            observer.release_before().unwrap();
            worker.join().unwrap().err().unwrap()
        });
        assert_eq!(refusal.code(), ErrorCode::Cancelled);
        assert_eq!(l.snapshot().unwrap().held(), initial);
        let valid = request!(read, l, relation, "SELECT id FROM items", &[], grant(&l)).unwrap();
        assert_eq!(valid.as_slice().len(), 4);
        drop(valid);
        assert_eq!(l.snapshot().unwrap().held(), initial);
        parsed.release_checked().unwrap();
        finish!(auth, db, old, read);
    }
}

// R171: explicit typed global aggregation, independently wired through the
// exact registered adapter and original owner gate. No text front-end,
// alternative scanner, physical count oracle, or synthetic EnginePort.
#[cfg(feature = "agg0-global")]
mod agg0_global {
    use super::*;
    use samueldb_core::{Q0CancellationObservation, SyntheticQ0ReleaseObserver};
    use samueldb_model::{
        FieldDeclaration, FieldRole, FieldSpec, FieldValue, FieldValues, Record, RecordLayout,
        TypeContext,
    };
    use samueldb_numeric::BigDecimal;
    use samueldb_query::{
        release_aggregate, Agg0Intent, Agg0Reducer, Agg0ReferenceExecutor, Agg0Statement,
        AggregateOutputRow, Q0Intent, Q0ReferenceExecutor, Q0Statement,
    };
    use samueldb_registry::{
        Q0AggregateConformanceEvidence, Q0ConformanceEvidence, ReviewedQ0AggregateStaticRecord,
        ReviewedQ0StaticRecord,
    };
    use samueldb_security::{
        Q0FieldGrant, Q0FieldPolicy, Q0FieldUse, Q0FieldUses, Q0RelationGrant,
    };
    use samueldb_transaction::{Q0Adapter, Q0AggregateAdapter};
    use samueldb_types::LayoutIdentity;

    const ID: [u8; 16] = 1_u128.to_be_bytes();
    const N: [u8; 16] = 2_u128.to_be_bytes();
    const DEC: [u8; 16] = 3_u128.to_be_bytes();
    const HIDDEN: [u8; 16] = 4_u128.to_be_bytes();
    const RELATION: [u8; 16] = 2_u128.to_be_bytes();

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Rights {
        AggregateOnly,
        ProjectionOnly,
        NoAggregateRows,
        NoEnumerate,
        NoOperand,
        NoPrimary,
        NoDisclosure,
    }
    impl Rights {
        fn enumerate(self) -> bool {
            self != Self::NoEnumerate
        }
        fn aggregate_rows(self) -> bool {
            !matches!(self, Self::NoAggregateRows | Self::ProjectionOnly)
        }
        fn aggregate_output(self) -> bool {
            self != Self::NoDisclosure && self != Self::ProjectionOnly
        }
        fn projection(self) -> bool {
            self == Self::ProjectionOnly
        }
    }
    macro_rules! wrap {
        (aggregate,$base:expr,$observer:ident) => {
            Q0AggregateAdapter::new($base, Agg0ReferenceExecutor::new())
                .with_synthetic_observer(&$observer)
                .unwrap()
        };
        (projection,$base:expr,$observer:ident) => {
            Q0Adapter::new($base, Q0ReferenceExecutor::new())
                .with_synthetic_observer(&$observer)
                .unwrap()
        };
    }
    macro_rules! register {
        (aggregate,$auth:ident,$adapter:ident,$scope:ident,$semantics:ident) => {{
            let descriptor =
                Descriptor::local_q0_aggregate_reference([9; 32], [10; 32], [13; 32], [12; 32]);
            let review = ReviewedQ0AggregateStaticRecord::new(
                &$adapter,
                descriptor,
                $scope,
                $semantics,
                Q0AggregateConformanceEvidence {
                    operand_output_permission_separation: true,
                    count_only_zero_operand: true,
                    exact_drain: true,
                    disjoint_envelope_custody: true,
                    final_transfer: true,
                    no_pre_release_disclosure: true,
                },
            );
            // Copying only ordinary Q0 conformance cannot qualify the distinct
            // reviewed aggregate specialization, even at the same scope.
            let projection_review = ReviewedQ0StaticRecord::new(
                &$adapter,
                descriptor,
                $scope,
                $semantics,
                Q0ConformanceEvidence {
                    field_rights: true,
                    exact_drain: true,
                    final_transfer: true,
                    no_pre_release_disclosure: true,
                },
            );
            assert!($auth
                .prepare_q0_static(&$adapter, descriptor, $scope, projection_review)
                .is_err());
            $auth
                .prepare_q0_aggregate_static(&$adapter, descriptor, $scope, review)
                .unwrap()
        }};
        (projection,$auth:ident,$adapter:ident,$scope:ident,$semantics:ident) => {{
            let descriptor = Descriptor::local_q0_reference([9; 32], [10; 32], [11; 32], [12; 32]);
            let review = ReviewedQ0StaticRecord::new(
                &$adapter,
                descriptor,
                $scope,
                $semantics,
                Q0ConformanceEvidence {
                    field_rights: true,
                    exact_drain: true,
                    final_transfer: true,
                    no_pre_release_disclosure: true,
                },
            );
            $auth
                .prepare_q0_static(&$adapter, descriptor, $scope, review)
                .unwrap()
        }};
    }
    // The caller owns the original typed host and chooses fixtures before
    // dispatch. One schema; reducers never create a database or a transaction.
    macro_rules! fixture {
        ($mode:ident,$l:ident,$auth:ident,$db:ident,$put:ident,$observer:ident,$clock:ident,$rights:expr) => {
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
            let id_uses = if rights == Rights::NoPrimary {
                Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand)
            } else {
                Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder)
            };
            let operand = if rights == Rights::ProjectionOnly || rights == Rights::NoOperand {
                Q0FieldUses::empty().with(Q0FieldUse::Projection)
            } else {
                Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand)
            };
            let grants = [
                Q0FieldGrant::new(ID, id_uses),
                Q0FieldGrant::new(N, operand),
                Q0FieldGrant::new(DEC, operand),
            ];
            let relation =
                [
                    Q0RelationGrant::new(
                        RELATION,
                        rights.enumerate(),
                        rights.projection(),
                        &grants,
                    )
                    .with_aggregate_rights(rights.aggregate_rows(), rights.aggregate_output()),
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
            let adapter = wrap!($mode, base, $observer);
            let semantics = SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            };
            let approved = register!($mode, $auth, adapter, scope, semantics);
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

    const REDUCERS: [Agg0Reducer; 4] = [
        Agg0Reducer::CountRows,
        Agg0Reducer::SumInteger(N),
        Agg0Reducer::CountField(N),
        Agg0Reducer::SumInteger(N),
    ];
    fn assert_output(
        rows: &[AggregateOutputRow<'_>],
        expected: &[Option<i128>],
        nullable: &[bool],
    ) {
        assert_eq!(rows.len(), 1);
        let d = rows[0].descriptors();
        let values = rows[0].values();
        assert_eq!(d.len(), expected.len());
        assert_eq!(values.len(), expected.len());
        for (i, ((desc, value), &want)) in d.iter().zip(values).zip(expected).enumerate() {
            assert_eq!(desc.position(), i as u64);
            assert_eq!(desc.declared_type(), DeclaredType::Integer);
            assert_eq!(desc.nullable(), nullable[i]);
            match want {
                Some(n) => assert_eq!(integer_value(value), n),
                None => assert!(matches!(value, Value::Null)),
            }
        }
    }
    fn result4(rows: &[AggregateOutputRow<'_>], expected: [Option<i128>; 4]) {
        assert_output(rows, &expected, &[false, true, false, true])
    }
    macro_rules! req {
        ($read:ident,$l:ident,$object:ident,$reducers:expr,$grant:expr) => {
            $read.query_q0(
                Agg0Statement::new(
                    Agg0Intent::from_selector("agg0-global").unwrap(),
                    &$object,
                    $reducers,
                )
                .unwrap(),
                $grant,
            )
        };
    }
    macro_rules! close {
        ($db:ident,$auth:ident) => {{
            assert_eq!(
                $db.close(CloseDeadline::Immediate).unwrap(),
                DrainObservation::Closed
            );
            assert_eq!($auth.usage().unwrap().adopted, 0);
        }};
    }
    #[test]
    fn actual_agg0_exact_golden_empty_all_null_and_historical_read() {
        fixture!(
            aggregate,
            l,
            auth,
            db,
            put,
            observer,
            clock,
            Rights::AggregateOnly
        );
        let o = object(&l, "items");
        let empty = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let seed = |n| integer(&l, n);
        assert_eq!(put(20, Value::Null), 2);
        let all_null = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        assert_eq!(put(2, seed(3)), 3);
        let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        assert_eq!(put(-1, seed(3)), 4);
        let current = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let baseline = l.snapshot().unwrap().held();
        for (read, expect) in [
            (&empty, [Some(0), None, Some(0), None]),
            (&all_null, [Some(1), None, Some(0), None]),
            (&old, [Some(2), Some(3), Some(1), Some(3)]),
            (&current, [Some(3), Some(6), Some(2), Some(6)]),
        ] {
            let out = req!(read, l, o, &REDUCERS, grant(&l)).unwrap();
            result4(out.as_slice(), expect);
            assert_ne!(l.snapshot().unwrap().held(), baseline);
            release_aggregate(out).unwrap();
            assert_eq!(l.snapshot().unwrap().held(), baseline);
        }
        let only = [Agg0Reducer::CountRows];
        let counted = req!(current, l, o, &only, grant(&l)).unwrap();
        assert_output(counted.as_slice(), &[Some(3)], &[false]);
        release_aggregate(counted).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        empty.end().unwrap();
        all_null.end().unwrap();
        old.end().unwrap();
        current.end().unwrap();
        close!(db, auth);
    }

    #[test]
    fn actual_agg0_exact_wide_integer_cancellation_to_zero_and_non_integer_count() {
        fixture!(
            aggregate,
            l,
            auth,
            db,
            put,
            observer,
            clock,
            Rights::AggregateOnly
        );
        let o = object(&l, "items");
        let x = [0, 0, 0, 16]; // 2^100 exactly (little-endian 32-bit limbs)
        let large = |sign| Value::Integer(BigInt::from_limbs(sign, &x, &mut grant(&l)).unwrap());
        assert_eq!(put(10, large(Sign::Positive)), 2);
        let positive = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        assert_eq!(put(-5, large(Sign::Negative)), 3);
        let zero = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let baseline = l.snapshot().unwrap().held();
        let before = req!(positive, l, o, &REDUCERS, grant(&l)).unwrap();
        result4(
            before.as_slice(),
            [Some(1), Some(1_i128 << 100), Some(1), Some(1_i128 << 100)],
        );
        release_aggregate(before).unwrap();
        let result = req!(zero, l, o, &REDUCERS, grant(&l)).unwrap();
        result4(result.as_slice(), [Some(2), Some(0), Some(2), Some(0)]);
        release_aggregate(result).unwrap();
        let count_dec = [Agg0Reducer::CountField(DEC)];
        let decimal = req!(zero, l, o, &count_dec, grant(&l)).unwrap();
        assert_output(decimal.as_slice(), &[Some(2)], &[false]);
        release_aggregate(decimal).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        positive.end().unwrap();
        zero.end().unwrap();
        close!(db, auth);
    }

    #[test]
    fn actual_agg0_each_independent_permission_denies_before_physical_member_reservation() {
        for rights in [
            Rights::ProjectionOnly,
            Rights::NoAggregateRows,
            Rights::NoEnumerate,
            Rights::NoOperand,
            Rights::NoPrimary,
            Rights::NoDisclosure,
        ] {
            fixture!(aggregate, l, auth, db, put, observer, clock, rights);
            assert_eq!(put(1, integer(&l, 3)), 2);
            let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
            let o = object(&l, "items");
            let baseline = l.snapshot().unwrap().held();
            // Every host budget here cannot fund the configured 100000
            // member read. Denied rather than exhaustion proves role refusal
            // occurred before physical acquire or enumeration.
            let short = l.admit(Estimate::known(quantities(20_000))).unwrap();
            let e = req!(read, l, o, &REDUCERS, short).err().unwrap();
            assert_eq!(e.code(), ErrorCode::Denied, "{rights:?}");
            assert_eq!(l.snapshot().unwrap().held(), baseline);
            if rights == Rights::NoOperand {
                // Zero-operand COUNT(*) is admitted without any field operand,
                // even when both nonprimary declared fields are projection-only.
                let only = [Agg0Reducer::CountRows];
                let yes = req!(read, l, o, &only, grant(&l)).unwrap();
                assert_output(yes.as_slice(), &[Some(1)], &[false]);
                release_aggregate(yes).unwrap();
                assert_eq!(l.snapshot().unwrap().held(), baseline);
            }
            read.end().unwrap();
            close!(db, auth);
        }
    }

    #[test]
    fn actual_agg0_aggregate_only_policy_does_not_grant_projection() {
        fixture!(
            projection,
            l,
            auth,
            db,
            put,
            observer,
            clock,
            Rights::AggregateOnly
        );
        assert_eq!(put(1, integer(&l, 3)), 2);
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let o = object(&l, "items");
        let baseline = l.snapshot().unwrap().held();
        let fields = [N];
        let statement = Q0Statement::new(
            Q0Intent::from_selector("q0-reference").unwrap(),
            &o,
            &fields,
            None,
            &[],
            &[],
        )
        .unwrap();
        let e = read.query_q0(statement, grant(&l)).err().unwrap();
        assert_eq!(e.code(), ErrorCode::Denied);
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        read.end().unwrap();
        close!(db, auth);
    }

    #[test]
    fn actual_agg0_hidden_absent_type_and_resource_refusals_do_not_publish() {
        fixture!(
            aggregate,
            l,
            auth,
            db,
            put,
            observer,
            clock,
            Rights::AggregateOnly
        );
        assert_eq!(put(1, integer(&l, 3)), 2);
        let cols = [FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap()];
        let spec = OwnedCreationSpec::copy_from(
            CreationSpec::Relation {
                name: "hidden_relation",
                fields: &cols,
            },
            &mut grant(&l),
        )
        .unwrap();
        let mut w = db.begin_write(grant(&l)).unwrap();
        assert!(matches!(
            w.write(
                G1vWriteRequest::CreateRelation {
                    spec,
                    expected_epoch: 1
                },
                grant(&l)
            )
            .unwrap(),
            G1vWriteResult::Staged(_)
        ));
        let committed = w.commit(grant(&l)).unwrap();
        assert_eq!((committed.frontier(), committed.catalog_epoch()), (3, 2));
        w.end_committed().unwrap();
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let o = object(&l, "items");
        let absent_relation = object(&l, "absent");
        let hidden_relation = object(&l, "hidden_relation");
        let baseline = l.snapshot().unwrap().held();
        let short = || l.admit(Estimate::known(quantities(20_000))).unwrap();
        let hidden = req!(read, l, o, &[Agg0Reducer::CountField(HIDDEN)], short())
            .err()
            .unwrap();
        let missing = req!(
            read,
            l,
            o,
            &[Agg0Reducer::CountField(99_u128.to_be_bytes())],
            short()
        )
        .err()
        .unwrap();
        assert_eq!(hidden.code(), ErrorCode::Denied);
        assert_eq!(
            (hidden.code(), hidden.phase(), hidden.disposition()),
            (missing.code(), missing.phase(), missing.disposition())
        );
        let denied_relation = req!(read, l, hidden_relation, &REDUCERS, short())
            .err()
            .unwrap();
        let missing_relation = req!(read, l, absent_relation, &REDUCERS, short())
            .err()
            .unwrap();
        assert_eq!(denied_relation.code(), ErrorCode::Denied);
        assert_eq!(
            (
                denied_relation.code(),
                denied_relation.phase(),
                denied_relation.disposition()
            ),
            (
                missing_relation.code(),
                missing_relation.phase(),
                missing_relation.disposition()
            )
        );
        assert_eq!(
            req!(read, l, o, &[Agg0Reducer::SumInteger(DEC)], short())
                .err()
                .unwrap()
                .code(),
            ErrorCode::InvalidValue
        );
        assert!(
            Agg0Statement::new(Agg0Intent::from_selector("agg0-global").unwrap(), &o, &[]).is_err()
        );
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        assert_eq!(
            req!(read, l, o, &REDUCERS, short()).err().unwrap().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        let out = req!(read, l, o, &REDUCERS, grant(&l)).unwrap();
        result4(out.as_slice(), [Some(1), Some(3), Some(1), Some(3)]);
        release_aggregate(out).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        read.end().unwrap();
        close!(db, auth);
    }

    #[test]
    fn actual_agg0_cancel_predispatch_live_page_and_after_drain_then_transfer_wins() {
        fixture!(
            aggregate,
            l,
            auth,
            db,
            put,
            observer,
            clock,
            Rights::AggregateOnly
        );
        assert_eq!(put(2, integer(&l, 3)), 2);
        assert_eq!(put(-1, integer(&l, 3)), 3);
        assert_eq!(put(20, Value::Null), 4);
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let o = object(&l, "items");
        let make = || {
            Agg0Statement::new(
                Agg0Intent::from_selector("agg0-global").unwrap(),
                &o,
                &REDUCERS,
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
        for midscan in [true, false] {
            if midscan {
                observer.arm_scan().unwrap()
            } else {
                observer.arm_before().unwrap()
            }
            let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
            let e = std::thread::scope(|s| {
                let worker = s.spawn(|| ticket.execute(make()));
                let witness = if midscan {
                    observer.wait_scan().unwrap()
                } else {
                    observer.wait_before().unwrap()
                };
                assert_eq!(
                    (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                    (4, 1)
                );
                assert!(
                    witness.child_sequence() > 0
                        && witness.attempt_sequence() > 0
                        && !worker.is_finished()
                );
                assert_eq!(
                    cancel.cancel().unwrap(),
                    Q0CancellationObservation::AppliedBeforeTransfer
                );
                if midscan {
                    observer.release_scan().unwrap()
                } else {
                    observer.release_before().unwrap()
                }
                worker.join().unwrap().err().unwrap()
            });
            assert_eq!(e.code(), ErrorCode::Cancelled);
            assert_eq!(l.snapshot().unwrap().held(), baseline);
            let next = read.query_q0(make(), grant(&l)).unwrap();
            result4(next.as_slice(), [Some(3), Some(6), Some(2), Some(6)]);
            release_aggregate(next).unwrap();
            assert_eq!(l.snapshot().unwrap().held(), baseline);
        }
        observer.arm_after().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        let out = std::thread::scope(|s| {
            let worker = s.spawn(|| ticket.execute(make()));
            observer.wait_after().unwrap();
            assert_eq!(
                cancel.cancel().unwrap(),
                Q0CancellationObservation::TransferAlreadyWon
            );
            observer.release_after().unwrap();
            worker.join().unwrap().unwrap()
        });
        result4(out.as_slice(), [Some(3), Some(6), Some(2), Some(6)]);
        assert_ne!(l.snapshot().unwrap().held(), baseline);
        read.end().unwrap();
        close!(db, auth);
        // Closing and ending never recalls receiver-owned complete aggregate.
        result4(out.as_slice(), [Some(3), Some(6), Some(2), Some(6)]);
        let after = l.snapshot().unwrap().held();
        release_aggregate(out).unwrap();
        assert_ne!(l.snapshot().unwrap().held(), after);
    }

    #[test]
    fn actual_agg0_unavailable_clock_or_pending_close_before_final_gate_refuses() {
        for mode in [0, 1, 2] {
            fixture!(
                aggregate,
                l,
                auth,
                db,
                put,
                observer,
                clock,
                Rights::AggregateOnly
            );
            assert_eq!(put(1, integer(&l, 3)), 2);
            let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
            let o = object(&l, "items");
            let make = || {
                Agg0Statement::new(
                    Agg0Intent::from_selector("agg0-global").unwrap(),
                    &o,
                    &REDUCERS,
                )
                .unwrap()
            };
            let before = l.snapshot().unwrap().held();
            observer.arm_before().unwrap();
            let refused = std::thread::scope(|s| {
                let work = s.spawn(|| read.query_q0(make(), grant(&l)));
                let witness = observer.wait_before().unwrap();
                assert_eq!(
                    (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                    (2, 1)
                );
                assert!(!work.is_finished());
                match mode {
                    0 => clock.observe(None),
                    1 => clock.observe(Some(0)),
                    _ => assert_eq!(
                        db.close(CloseDeadline::Immediate).unwrap(),
                        DrainObservation::DrainIncomplete
                    ),
                }
                observer.release_before().unwrap();
                work.join().unwrap().err().unwrap()
            });
            assert_eq!(refused.code(), ErrorCode::Unavailable);
            assert_eq!(l.snapshot().unwrap().held(), before);
            clock.observe(Some(2));
            assert!(read.query_q0(make(), grant(&l)).is_err());
            read.end().unwrap();
            close!(db, auth);
        }
    }

    #[test]
    fn actual_agg0_wrong_static_wrapper_class_cannot_initialize_typed_query() {
        // A trusted host can make a mismatched review by mistake; the actual
        // checked adapter class must still refuse, not initialize a provider
        // with an ordinary projection descriptor for aggregate semantics.
        macro_rules! mismatch {
            ($kind:ident,$wrong:ident) => {{
                let l = ledger();
                let mut registry = Registry::new(grant(&l), 8).unwrap();
                let mut auth = registry.bootstrap().unwrap();
                let boot = auth.view().unwrap();
                let scope = LocalScope::from_reviewed_label([7; 16]);
                let ctx = LocalContext::new(
                    SyntheticPrincipal::from_host_label([8; 16]).unwrap(),
                    scope,
                    Namespace::Main,
                    1,
                );
                let clock = SyntheticClock::new(1);
                let observer = SyntheticQ0ReleaseObserver::new(std::time::Duration::from_secs(5));
                let owner = ProviderOwner::new();
                let store = MemoryStore::new(
                    HostRootIdentity::from_registry_view(&boot),
                    &owner,
                    &clock,
                    MemoryCapacity {
                        roots: 8,
                        pins: 8,
                        borrows: 8,
                    },
                )
                .unwrap();
                let hd =
                    HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
                let phost =
                    VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory])
                        .unwrap();
                let bound = |n, t| {
                    quantities(n)
                        .with(Dimension::NestingDepth, 0)
                        .with(Dimension::DurationTicks, t)
                };
                let policy = LocalPolicy::new(
                    ctx,
                    PermissionSet::new(full_actions(), ObjectScope::AllMain),
                );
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
                let adapter = wrap!($kind, base, observer);
                let semantic = SemanticEvidence {
                    read_semantics: true,
                    write_semantics: true,
                    key_order_semantics: true,
                };
                let reviewed = register!($wrong, auth, adapter, scope, semantic);
                let bound = auth
                    .bind_approved_static(reviewed, boot.generation())
                    .unwrap();
                let view = auth.view().unwrap();
                let baseline = l.snapshot().unwrap().held();
                let open = DatabaseBuilder::validate(
                    view.project_same_root(),
                    ctx,
                    CapabilityRequest::volatile(
                        &[
                            Capability::Volatile,
                            Capability::TypedRead,
                            Capability::TypedQuery,
                        ],
                        &[],
                    ),
                    quantities(4_000_000),
                    8,
                    &mut grant(&l),
                )
                .unwrap();
                let port = bound
                    .acquire(
                        &view,
                        open.capabilities().offer(),
                        Role::LocalEnginePort,
                        scope,
                        grant(&l),
                    )
                    .unwrap();
                let result = open_volatile(open, port, grant(&l));
                assert_eq!(result.err().unwrap().code(), ErrorCode::Denied);
                let usage = auth.usage().unwrap();
                assert_eq!((usage.pending, usage.adopted), (0, 0));
                assert_eq!(l.snapshot().unwrap().held(), baseline);
            }};
        }
        mismatch!(aggregate, projection);
        mismatch!(projection, aggregate);
    }

    #[test]
    fn actual_agg0_late_work_exhaustion_after_real_page_is_atomic() {
        fixture!(
            aggregate,
            l,
            auth,
            db,
            put,
            observer,
            clock,
            Rights::AggregateOnly
        );
        let x = [0, 0, 0, 16];
        assert_eq!(
            put(
                -2,
                Value::Integer(BigInt::from_limbs(Sign::Positive, &x, &mut grant(&l)).unwrap())
            ),
            2
        );
        assert_eq!(put(1, integer(&l, 3)), 3);
        assert_eq!(
            put(
                99,
                Value::Integer(BigInt::from_limbs(Sign::Negative, &x, &mut grant(&l)).unwrap())
            ),
            4
        );
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let o = object(&l, "items");
        let baseline = l.snapshot().unwrap().held();
        // Calibrate the smallest passing WorkUnits bound against this actual
        // pinned source and fixed original resource policy. Avoid assuming a
        // hardcoded resource number or inferring completion from compact size.
        let budget = |n| {
            l.admit(Estimate::known(
                quantities(4_000_000).with(Dimension::WorkUnits, n),
            ))
            .unwrap()
        };
        let execute = |n| {
            let result = req!(read, l, o, &REDUCERS, budget(n));
            let pass = match result {
                Ok(out) => {
                    result4(out.as_slice(), [Some(3), Some(3), Some(3), Some(3)]);
                    release_aggregate(out).unwrap();
                    true
                }
                Err(e) => {
                    assert_eq!(e.code(), ErrorCode::ResourceExhausted);
                    false
                }
            };
            assert_eq!(l.snapshot().unwrap().held(), baseline);
            pass
        };
        let mut low = 0;
        let mut high = 4_000_000;
        assert!(!execute(low));
        assert!(execute(high));
        while high - low > 1 {
            let mid = low + (high - low) / 2;
            if execute(mid) {
                high = mid
            } else {
                low = mid
            }
        }
        assert!(!execute(low));
        assert!(execute(high));
        observer.arm_scan().unwrap();
        let e = std::thread::scope(|s| {
            let worker = s.spawn(|| req!(read, l, o, &REDUCERS, budget(low)));
            let witness = observer.wait_scan().unwrap();
            assert_eq!(
                (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                (4, 1)
            );
            assert!(!worker.is_finished());
            observer.release_scan().unwrap();
            worker.join().unwrap().err().unwrap()
        });
        assert_eq!(e.code(), ErrorCode::ResourceExhausted);
        assert_eq!(l.snapshot().unwrap().held(), baseline);
        assert!(execute(high));
        read.end().unwrap();
        close!(db, auth);
    }
}

// R172: strictly separate GROUP0 typed host and actual registered owner.
#[cfg(feature = "agg0-grouped")]
mod grouped {
    use super::*;
    use samueldb_core::{Q0CancellationObservation, SyntheticQ0ReleaseObserver};
    use samueldb_model::{
        FieldDeclaration, FieldRole, FieldSpec, FieldValue, FieldValues, Record, RecordLayout,
        TypeContext,
    };
    use samueldb_numeric::BigDecimal;
    use samueldb_query::{
        release_grouped_aggregate, Agg0Reducer, Group0Intent, Group0ReferenceExecutor,
        Group0Statement,
    };
    use samueldb_registry::{Q0GroupedConformanceEvidence, ReviewedQ0GroupedStaticRecord};
    use samueldb_security::{
        Q0FieldGrant, Q0FieldPolicy, Q0FieldUse, Q0FieldUses, Q0RelationGrant,
    };
    use samueldb_transaction::Q0GroupedAdapter;
    use samueldb_types::LayoutIdentity;
    const ID: [u8; 16] = 1_u128.to_be_bytes();
    const N: [u8; 16] = 2_u128.to_be_bytes();
    const DEC: [u8; 16] = 3_u128.to_be_bytes();
    const HIDDEN: [u8; 16] = 4_u128.to_be_bytes();
    const RELATION: [u8; 16] = 2_u128.to_be_bytes();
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
            let hd =
                HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
            let phost =
                VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory])
                    .unwrap();
            let rights = $rights;
            let id_uses = if rights == 8 {
                Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand)
            } else {
                Q0FieldUses::empty()
                    .with(Q0FieldUse::PrimaryOrder)
                    .with(Q0FieldUse::AggregateOperand)
            };
            let mut group_uses = Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand);
            if rights != 1 {
                group_uses = group_uses.with(Q0FieldUse::GroupingKey);
            }
            let operand = if rights == 7 {
                Q0FieldUses::empty().with(Q0FieldUse::Projection)
            } else {
                Q0FieldUses::empty().with(Q0FieldUse::AggregateOperand)
            };
            let grants = [
                Q0FieldGrant::new(ID, id_uses),
                Q0FieldGrant::new(N, group_uses),
                Q0FieldGrant::new(DEC, operand),
            ];
            let relation = [Q0RelationGrant::new(RELATION, rights != 9, false, &grants)
                .with_aggregate_rights(rights == 10, rights == 10)
                .with_grouped_rights(
                    rights != 2 && rights != 10,
                    rights != 3,
                    rights != 4,
                    rights != 5,
                    rights != 6,
                )];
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
            let adapter = Q0GroupedAdapter::new(base, Group0ReferenceExecutor::new())
                .with_synthetic_observer(&$observer)
                .unwrap();
            let semantics = SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            };
            let descriptor =
                Descriptor::local_q0_grouped_reference([9; 32], [10; 32], [14; 32], [12; 32]);
            let review = ReviewedQ0GroupedStaticRecord::new(
                &adapter,
                descriptor,
                scope,
                semantics,
                Q0GroupedConformanceEvidence {
                    grouping_operand_output_permission_separation: true,
                    nullable_key_exact_order: true,
                    exact_drain: true,
                    disjoint_envelope_custody: true,
                    final_transfer: true,
                    no_pre_release_disclosure: true,
                },
            );
            let approved = $auth
                .prepare_q0_grouped_static(&adapter, descriptor, scope, review)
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

    const REDUCERS: [Agg0Reducer; 4] = [
        Agg0Reducer::CountRows,
        Agg0Reducer::CountField(DEC),
        Agg0Reducer::SumInteger(N),
        Agg0Reducer::SumInteger(N),
    ];
    macro_rules! request {
        ($read:ident,$object:ident,$key:expr,$reducers:expr,$capacity:expr,$grant:expr) => {{
            let intent = Group0Intent::from_selector("agg0-grouped").unwrap();
            $read.query_q0(
                Group0Statement::new(intent, &$object, $key, $reducers, $capacity).unwrap(),
                $grant,
            )
        }};
    }
    #[test]
    fn actual_group0_exact_null_last_sorted_repeated_and_empty_schema() {
        fixture!(l, auth, db, put, observer, clock, 0);
        let o = object(&l, "items");
        let empty = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let hold = l.snapshot().unwrap().held();
        let value = request!(empty, o, N, &REDUCERS, 0, grant(&l)).unwrap();
        assert_eq!(value.as_slice().len(), 1);
        let envelope = &value.as_slice()[0];
        assert!(envelope.rows().is_empty());
        assert_eq!(envelope.descriptors().len(), 5);
        assert!(envelope.descriptors()[0].nullable());
        release_grouped_aggregate(value).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), hold);
        assert_eq!(put(1, integer(&l, 3)), 2);
        assert_eq!(put(2, Value::Null), 3);
        assert_eq!(put(3, integer(&l, -2)), 4);
        let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        assert_eq!(put(4, integer(&l, -2)), 5);
        assert_eq!(put(5, Value::Null), 6);
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let held = l.snapshot().unwrap().held();
        let result = request!(read, o, N, &REDUCERS, 3, grant(&l)).unwrap();
        let group = &result.as_slice()[0];
        assert_eq!(group.rows().len(), 3);
        for (i, (row, expected)) in group
            .rows()
            .iter()
            .zip([
                [Some(-2), Some(2), Some(2), Some(-4), Some(-4)],
                [Some(3), Some(1), Some(1), Some(3), Some(3)],
                [None, Some(2), Some(2), None, None],
            ])
            .enumerate()
        {
            assert_eq!(row.values().len(), 5, "{i}");
            for (v, want) in row.values().iter().zip(expected) {
                match want {
                    Some(n) => assert_eq!(integer_value(v), n),
                    None => assert!(matches!(v, Value::Null)),
                }
            }
        }
        for (i, d) in group.descriptors().iter().enumerate() {
            assert_eq!(d.position(), i as u64);
            assert_eq!(d.declared_type(), DeclaredType::Integer);
            assert_eq!(d.nullable(), matches!(i, 0 | 3 | 4));
        }
        release_grouped_aggregate(result).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), held);
        let older = request!(old, o, N, &REDUCERS, 3, grant(&l)).unwrap();
        assert_eq!(older.as_slice()[0].rows().len(), 3);
        assert!(older.as_slice()[0]
            .rows()
            .iter()
            .all(|r| integer_value(&r.values()[1]) == 1));
        release_grouped_aggregate(older).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), held);
        let denied = request!(read, o, N, &REDUCERS, 2, grant(&l)).err().unwrap();
        assert_eq!(denied.code(), ErrorCode::ResourceExhausted);
        assert_eq!(l.snapshot().unwrap().held(), held);
        read.end().unwrap();
        old.end().unwrap();
        empty.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    #[test]
    fn actual_group0_repeated_full_table_accepts_equal_keys_and_refuses_new_key() {
        fixture!(l, auth, db, put, observer, clock, 0);
        let o = object(&l, "items");
        put(1, integer(&l, 2));
        put(2, integer(&l, -1));
        put(3, integer(&l, 2));
        let prior = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let result = request!(prior, o, N, &REDUCERS, 2, grant(&l)).unwrap();
        assert_eq!(result.as_slice()[0].rows().len(), 2);
        assert_eq!(
            integer_value(&result.as_slice()[0].rows()[1].values()[1]),
            2
        );
        release_grouped_aggregate(result).unwrap();
        put(4, integer(&l, 0));
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let held = l.snapshot().unwrap().held();
        assert_eq!(
            request!(read, o, N, &REDUCERS, 2, grant(&l))
                .err()
                .unwrap()
                .code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(l.snapshot().unwrap().held(), held);
        let ok = request!(read, o, N, &REDUCERS, 3, grant(&l)).unwrap();
        assert_eq!(ok.as_slice()[0].rows().len(), 3);
        release_grouped_aggregate(ok).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), held);
        read.end().unwrap();
        prior.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    #[test]
    fn actual_group0_permission_matrix_and_hidden_absent_refusals() {
        for rights in 1..=10 {
            fixture!(l, auth, db, put, observer, clock, rights);
            put(1, Value::Null);
            let o = object(&l, "items");
            let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
            let held = l.snapshot().unwrap().held();
            let short = l.admit(Estimate::known(quantities(20_000))).unwrap();
            let err = request!(read, o, N, &REDUCERS, 2, short).err().unwrap();
            assert_eq!(err.code(), ErrorCode::Denied, "rights={rights}");
            assert_eq!(l.snapshot().unwrap().held(), held);
            read.end().unwrap();
            assert_eq!(
                db.close(CloseDeadline::Immediate).unwrap(),
                DrainObservation::Closed
            );
            assert_eq!(auth.usage().unwrap().adopted, 0);
        }
        fixture!(l, auth, db, put, observer, clock, 0);
        put(1, Value::Null);
        let o = object(&l, "items");
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let held = l.snapshot().unwrap().held();
        for work in 0..=350 {
            let run = |id| {
                let before = l.snapshot().unwrap().consumed().get(Dimension::WorkUnits);
                let budget = l
                    .admit(Estimate::known(
                        quantities(100_000).with(Dimension::WorkUnits, work),
                    ))
                    .unwrap();
                let error = request!(read, o, id, &REDUCERS, 1, budget).err().unwrap();
                let spent = l.snapshot().unwrap().consumed().get(Dimension::WorkUnits) - before;
                assert_eq!(l.snapshot().unwrap().held(), held);
                (error, spent)
            };
            assert_eq!(run(HIDDEN), run(99_u128.to_be_bytes()), "work={work}");
        }
        let ok = request!(read, o, N, &REDUCERS, 1, grant(&l)).unwrap();
        assert_eq!(ok.as_slice()[0].rows().len(), 1);
        release_grouped_aggregate(ok).unwrap();
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    #[test]
    fn actual_group0_mid_scan_and_before_release_cancel_no_group_prefix() {
        fixture!(l, auth, db, put, observer, clock, 0);
        put(1, integer(&l, 2));
        put(2, integer(&l, -1));
        put(3, Value::Null);
        let o = object(&l, "items");
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let held = l.snapshot().unwrap().held();
        let make = || {
            Group0Statement::new(
                Group0Intent::from_selector("agg0-grouped").unwrap(),
                &o,
                N,
                &REDUCERS,
                3,
            )
            .unwrap()
        };
        observer.arm_scan().unwrap();
        let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
        std::thread::scope(|s| {
            let worker = s.spawn(|| ticket.execute(make()));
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
            let worker = s.spawn(|| ticket.execute(make()));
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
        let received = std::thread::scope(|s| {
            let worker = s.spawn(|| ticket.execute(make()));
            observer.wait_after().unwrap();
            assert_eq!(
                cancel.cancel().unwrap(),
                Q0CancellationObservation::TransferAlreadyWon
            );
            observer.release_after().unwrap();
            worker.join().unwrap().unwrap()
        });
        assert_eq!(received.as_slice()[0].rows().len(), 3);
        assert_ne!(l.snapshot().unwrap().held(), held);
        release_grouped_aggregate(received).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), held);
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
    #[test]
    fn actual_group0_arbitrary_width_integer_key_and_sum() {
        fixture!(l, auth, db, put, observer, clock, 0);
        let o = object(&l, "items");
        let high = || {
            Value::Integer(
                BigInt::from_limbs(Sign::Positive, &[0, 0, 0, 16], &mut grant(&l)).unwrap(),
            )
        };
        let low = || {
            Value::Integer(
                BigInt::from_limbs(Sign::Negative, &[0, 0, 0, 16], &mut grant(&l)).unwrap(),
            )
        };
        put(1, high());
        put(2, low());
        put(3, Value::Null);
        put(4, high());
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let before = l.snapshot().unwrap().held();
        let output = request!(read, o, N, &REDUCERS, 3, grant(&l)).unwrap();
        let rows = output.as_slice()[0].rows();
        assert_eq!(rows.len(), 3);
        assert_eq!(integer_value(&rows[0].values()[0]), -(1_i128 << 100));
        assert_eq!(integer_value(&rows[0].values()[3]), -(1_i128 << 100));
        assert_eq!(integer_value(&rows[1].values()[0]), 1_i128 << 100);
        assert_eq!(integer_value(&rows[1].values()[3]), 1_i128 << 101);
        assert_eq!(integer_value(&rows[1].values()[1]), 2);
        assert!(matches!(rows[2].values()[0], Value::Null));
        release_grouped_aggregate(output).unwrap();
        assert_eq!(l.snapshot().unwrap().held(), before);
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(auth.usage().unwrap().adopted, 0);
    }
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
