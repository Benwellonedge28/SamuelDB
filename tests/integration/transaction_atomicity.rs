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
    ObjectRef, OwnedCreationSpec, PageTerminal, Range, RowOrValue, Value, Visibility,
};
use samueldb_numeric::{BigInt, Sign};
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
use samueldb_registry::{
    Descriptor, LocalScope, Registry, ReviewedStaticRecord, Role, SemanticEvidence,
};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_security::{Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet};
use samueldb_storage_api::BoundG1vEncoder;
use samueldb_storage_memory::{
    MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock, SyntheticPublicationObserver,
};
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
macro_rules! memory_store {
    ($host:expr,$owner:expr,$clock:expr,$capacity:expr) => {
        MemoryStore::new($host, $owner, $clock, $capacity)
    };
    ($host:expr,$owner:expr,$clock:expr,$capacity:expr,$observer:ident) => {
        MemoryStore::new_with_observer($host, $owner, $clock, $capacity, &$observer)
    };
}
macro_rules! host {
    ($l:ident,$registry:ident,$auth:ident,$adapter:ident,$db:ident,$actions:expr,$objects:expr $(,$observer:ident)?) => {
        let $l = ledger();
        host_on_ledger!($l,$registry,$auth,$adapter,$db,$actions,$objects $(,$observer)?);
    };
}
macro_rules! host_on_ledger {
    ($l:ident,$registry:ident,$auth:ident,$adapter:ident,$db:ident,$actions:expr,$objects:expr $(,$observer:ident)?) => {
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
        let clock = SyntheticClock::new(1);
        let store = memory_store!(
            HostRootIdentity::from_registry_view(&boot_view),
            &owner,
            &clock,
            MemoryCapacity {
                roots: 16,
                pins: 16,
                borrows: 16,
            } $(,$observer)?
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
fn complete_successor_preserves_unrelated_objects_and_exact_order() {
    host!(
        l,
        registry,
        auth,
        adapter,
        db,
        full_actions(),
        ObjectScope::AllMain
    );
    let mut first = db.begin_write(grant(&l)).unwrap();
    create_kv!(first, l, "alpha", 0);
    assert_eq!(first.commit(grant(&l)).unwrap().frontier(), 1);
    first.end_committed().unwrap();
    let mut second = db.begin_write(grant(&l)).unwrap();
    create_kv!(second, l, "beta", 1);
    assert_eq!(second.commit(grant(&l)).unwrap().frontier(), 2);
    second.end_committed().unwrap();
    let mut insert = db.begin_write(grant(&l)).unwrap();
    for (name, k, v) in [
        ("beta", 7, 70),
        ("alpha", 9007199254740993, 91),
        ("alpha", -2, 20),
        ("alpha", 9007199254740992, 90),
        ("beta", -1, 10),
    ] {
        put!(insert, l, name, k, v).unwrap();
    }
    assert_eq!(insert.commit(grant(&l)).unwrap().frontier(), 3);
    insert.end_committed().unwrap();
    let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let mut update = db.begin_write(grant(&l)).unwrap();
    put!(update, l, "alpha", 9007199254740993, 92).unwrap();
    put!(update, l, "alpha", 0, 5).unwrap();
    update
        .write(
            G1vWriteRequest::Delete {
                object: object(&l, "alpha"),
                key: integer(&l, -2),
            },
            grant(&l),
        )
        .unwrap();
    let receipt = update.commit(grant(&l)).unwrap();
    assert_eq!((receipt.frontier(), receipt.catalog_epoch()), (4, 2));
    update.end_committed().unwrap();
    let newest = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    match get!(newest, l, "beta", 7).unwrap() {
        G1vReadResult::Found(e) => assert_entry(e.entry(), 7, 70, Visibility::Committed(3)),
        _ => panic!("untouched beta lost"),
    }
    match get!(newest, l, "beta", -1).unwrap() {
        G1vReadResult::Found(e) => assert_entry(e.entry(), -1, 10, Visibility::Committed(3)),
        _ => panic!("untouched beta negative lost"),
    }
    match get!(old, l, "alpha", 9007199254740993).unwrap() {
        G1vReadResult::Found(e) => {
            assert_entry(e.entry(), 9007199254740993, 91, Visibility::Committed(3))
        }
        _ => panic!("old snapshot lost"),
    }
    match get!(old, l, "alpha", -2).unwrap() {
        G1vReadResult::Found(e) => assert_entry(e.entry(), -2, 20, Visibility::Committed(3)),
        _ => panic!("deleted old value lost"),
    }
    assert!(matches!(
        get!(newest, l, "alpha", -2).unwrap(),
        G1vReadResult::NotFound
    ));
    let G1vReadResult::Page(page) = newest
        .read(
            G1vReadRequest::Scan {
                object: object(&l, "alpha"),
                range: Range::new(integer(&l, -10), integer(&l, 9007199254740994)),
                requested_page_size: 8,
                continuation: None,
            },
            grant(&l),
        )
        .unwrap()
    else {
        panic!("expected complete sorted page")
    };
    assert_eq!(page.entries().len(), 3);
    assert_entry(&page.entries()[0], 0, 5, Visibility::Committed(4));
    assert_entry(
        &page.entries()[1],
        9007199254740992,
        90,
        Visibility::Committed(3),
    );
    assert_entry(
        &page.entries()[2],
        9007199254740993,
        92,
        Visibility::Committed(4),
    );
    assert!(matches!(page.terminal(), PageTerminal::Complete));
    drop(page);
    newest.end().unwrap();
    old.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
}

#[test]
fn malformed_stage_keeps_prior_effect_and_empty_effect_refuses() {
    host!(
        l,
        registry,
        auth,
        adapter,
        db,
        full_actions(),
        ObjectScope::AllMain
    );
    let mut w = db.begin_write(grant(&l)).unwrap();
    create_kv!(w, l, "items", 0);
    w.commit(grant(&l)).unwrap();
    w.end_committed().unwrap();
    let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let mut w = db.begin_write(grant(&l)).unwrap();
    put!(w, l, "items", 1, 10).unwrap();
    let bad = w.write(
        G1vWriteRequest::Put {
            object: object(&l, "items"),
            key: integer(&l, 2),
            row_or_value: RowOrValue::Value(Value::Boolean(true)),
        },
        grant(&l),
    );
    assert_eq!(bad.err().unwrap().code(), ErrorCode::InvalidValue);
    assert!(matches!(
        get!(old, l, "items", 1).unwrap(),
        G1vReadResult::NotFound
    ));
    assert!(matches!(
        get!(old, l, "items", 2).unwrap(),
        G1vReadResult::NotFound
    ));
    let receipt = w.commit(grant(&l)).unwrap();
    assert_eq!((receipt.frontier(), receipt.catalog_epoch()), (2, 1));
    w.end_committed().unwrap();
    let fresh = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let G1vReadResult::Found(e) = get!(fresh, l, "items", 1).unwrap() else {
        panic!("previous valid stage lost")
    };
    assert_entry(e.entry(), 1, 10, Visibility::Committed(2));
    drop(e);
    assert!(matches!(
        get!(fresh, l, "items", 2).unwrap(),
        G1vReadResult::NotFound
    ));
    fresh.end().unwrap();
    assert!(matches!(
        get!(old, l, "items", 1).unwrap(),
        G1vReadResult::NotFound
    ));
    old.end().unwrap();
    let mut w = db.begin_write(grant(&l)).unwrap();
    put!(w, l, "items", 99, 1).unwrap();
    w.write(
        G1vWriteRequest::Delete {
            object: object(&l, "items"),
            key: integer(&l, 99),
        },
        grant(&l),
    )
    .unwrap();
    assert_eq!(
        w.commit(grant(&l)).err().unwrap().code(),
        ErrorCode::Constraint
    );
    w.end_committed().unwrap();
    let mut w = db.begin_write(grant(&l)).unwrap();
    put!(w, l, "items", 1, 10).unwrap();
    let exact = w.commit(grant(&l)).unwrap();
    assert_eq!(exact.frontier(), 3);
    w.end_committed().unwrap();
    let final_reader = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let G1vReadResult::Found(e) = get!(final_reader, l, "items", 1).unwrap() else {
        panic!("equal put lost")
    };
    assert_entry(e.entry(), 1, 10, Visibility::Committed(3));
    drop(e);
    assert!(matches!(
        get!(final_reader, l, "items", 99).unwrap(),
        G1vReadResult::NotFound
    ));
    final_reader.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}

#[test]
fn lv5_cancel_before_actual_swap_and_after_actual_swap() {
    use samueldb_core::CancellationObservation;
    let observer = SyntheticPublicationObserver::new(std::time::Duration::from_secs(10));
    host!(
        l,
        registry,
        auth,
        adapter,
        db,
        full_actions(),
        ObjectScope::AllMain,
        observer
    );
    let mut baseline = db.begin_write(grant(&l)).unwrap();
    create_kv!(baseline, l, "items", 0);
    let genesis = baseline.commit(grant(&l)).unwrap();
    assert_eq!((genesis.frontier(), genesis.catalog_epoch()), (1, 1));
    baseline.end_committed().unwrap();
    let mut seed = db.begin_write(grant(&l)).unwrap();
    put!(seed, l, "items", 1, 1).unwrap();
    put!(seed, l, "items", 2, 2).unwrap();
    let seed_receipt = seed.commit(grant(&l)).unwrap();
    assert_eq!(
        (seed_receipt.frontier(), seed_receipt.catalog_epoch()),
        (2, 1)
    );
    seed.end_committed().unwrap();
    let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let held_before = l.snapshot().unwrap().held();
    let mut a = db.begin_write(grant(&l)).unwrap();
    put!(a, l, "items", 1, 7).unwrap();
    put!(a, l, "items", 2, 9).unwrap();
    assert_eq!(
        db.begin_write(grant(&l)).err().unwrap().code(),
        ErrorCode::Busy
    );
    let cancel_a = a.request_cancel().unwrap();
    assert!(
        a.request_cancel().is_err(),
        "one original writer control, no duplicate issuance"
    );
    observer.arm_before().unwrap();
    // Control thread waits for the actual provider prepared-before-swap
    // observation. The main thread calls the real ordinary Commit, no test
    // adapter or fake EnginePort. No provider mutex held while observer waits.
    let (pre, result) = std::thread::scope(|s| {
        let observer_ref = &observer;
        let worker = s.spawn(move || {
            let witnessed = observer_ref.wait_before().unwrap();
            let observation = cancel_a.cancel();
            // Always release the latch before asserting the result.
            observer_ref.release_before().unwrap();
            assert_eq!(
                observation.unwrap(),
                CancellationObservation::AppliedBeforePublication
            );
            witnessed
        });
        let result = a.commit(grant(&l));
        (worker.join().unwrap(), result)
    });
    assert_eq!((pre.frontier(), pre.catalog_epoch()), (3, 1));
    assert_ne!(pre.root_id(), pre.base_root_id());
    assert_eq!(result.err().unwrap().code(), ErrorCode::Cancelled);
    assert!(a.commit(grant(&l)).is_err());
    a.end_committed().unwrap();
    for dim in [Dimension::MemoryBytes, Dimension::RetainedBytes] {
        assert_eq!(
            l.snapshot().unwrap().held().get(dim),
            held_before.get(dim),
            "private canceled candidate must dispose exactly"
        );
    }
    let after_a = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    for (key, value) in [(1, 1), (2, 2)] {
        let G1vReadResult::Found(e) = get!(old, l, "items", key).unwrap() else {
            panic!("old value lost before publication")
        };
        assert_entry(e.entry(), i128::from(key), value, Visibility::Committed(2));
        let G1vReadResult::Found(e) = get!(after_a, l, "items", key).unwrap() else {
            panic!("fresh value lost after cancellation")
        };
        assert_entry(e.entry(), i128::from(key), value, Visibility::Committed(2));
    }
    // An independently admitted writer on the same provider must prepare
    // from exactly the original uncanceled root, not the canceled candidate.
    let mut b = db.begin_write(grant(&l)).unwrap();
    put!(b, l, "items", 1, 7).unwrap();
    put!(b, l, "items", 2, 9).unwrap();
    let cancel_b = b.request_cancel().unwrap();
    observer.arm_after().unwrap();
    let (post, result) = std::thread::scope(|s| {
        let observer_ref = &observer;
        let worker = s.spawn(move || {
            let witnessed = observer_ref.wait_after().unwrap();
            let observation = cancel_b.cancel();
            observer_ref.release_after().unwrap();
            assert_eq!(
                observation.unwrap(),
                CancellationObservation::PublicationAlreadyWon
            );
            witnessed
        });
        let result = b.commit(grant(&l));
        (worker.join().unwrap(), result)
    });
    let receipt = result.expect("installation already won; cancellation cannot erase success");
    assert_eq!((receipt.frontier(), receipt.catalog_epoch()), (3, 1));
    assert_eq!(
        receipt.stamp().database_id(),
        seed_receipt.stamp().database_id()
    );
    assert_eq!(
        receipt.stamp().scope_revision(),
        seed_receipt.stamp().scope_revision()
    );
    assert_eq!((post.frontier(), post.catalog_epoch()), (3, 1));
    assert_eq!(
        post.base_root_id(),
        pre.base_root_id(),
        "canceled root must never become current"
    );
    assert_ne!(
        post.root_id(),
        pre.root_id(),
        "discarded private root identity cannot be reused"
    );
    assert_ne!(post.writer_id(), pre.writer_id());
    assert_ne!(post.child_sequence(), pre.child_sequence());
    assert!(
        b.commit(grant(&l)).is_err(),
        "known result is exactly once, not a second commit"
    );
    b.end_committed().unwrap();
    let latest = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    for (key, old_value, new_value) in [(1, 1, 7), (2, 2, 9)] {
        let G1vReadResult::Found(e) = get!(old, l, "items", key).unwrap() else {
            panic!("old pin lost")
        };
        assert_entry(
            e.entry(),
            i128::from(key),
            old_value,
            Visibility::Committed(2),
        );
        let G1vReadResult::Found(e) = get!(after_a, l, "items", key).unwrap() else {
            panic!("post-A pin lost")
        };
        assert_entry(
            e.entry(),
            i128::from(key),
            old_value,
            Visibility::Committed(2),
        );
        let G1vReadResult::Found(e) = get!(latest, l, "items", key).unwrap() else {
            panic!("installed value lost")
        };
        assert_entry(
            e.entry(),
            i128::from(key),
            new_value,
            Visibility::Committed(3),
        );
    }
    latest.end().unwrap();
    after_a.end().unwrap();
    old.end().unwrap();
    assert_eq!((receipt.frontier(), receipt.catalog_epoch()), (3, 1));
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}

#[test]
fn lv5_control_never_retargets_foreign_or_reused_writer() {
    use samueldb_core::CancellationObservation;
    let left_l = ledger();
    host_on_ledger!(
        left_l,
        left_registry,
        left_auth,
        left_adapter,
        left_db,
        full_actions(),
        ObjectScope::AllMain
    );
    let mut left_init = left_db.begin_write(grant(&left_l)).unwrap();
    create_kv!(left_init, left_l, "items", 0);
    left_init.commit(grant(&left_l)).unwrap();
    left_init.end_committed().unwrap();
    host_on_ledger!(
        left_l,
        right_registry,
        right_auth,
        right_adapter,
        right_db,
        full_actions(),
        ObjectScope::AllMain
    );
    let mut right_init = right_db.begin_write(grant(&left_l)).unwrap();
    create_kv!(right_init, left_l, "items", 0);
    right_init.commit(grant(&left_l)).unwrap();
    right_init.end_committed().unwrap();
    // Identical inert labels and opening ordinals from distinct Registry roots.
    assert_eq!(
        left_db.identity().sequence(),
        right_db.identity().sequence()
    );
    assert!(!left_db.identity().same_instance(&right_db.identity()));
    let mut l = left_db.begin_write(grant(&left_l)).unwrap();
    let mut r = right_db.begin_write(grant(&left_l)).unwrap();
    put!(l, left_l, "items", 1, 7).unwrap();
    put!(r, left_l, "items", 1, 9).unwrap();
    let control = l.request_cancel().unwrap();
    assert_eq!(l.request_cancel().err().unwrap().code(), ErrorCode::Denied);
    assert_eq!(
        control.cancel().unwrap(),
        CancellationObservation::AppliedBeforePublication
    );
    let right_receipt = r.commit(grant(&left_l)).unwrap();
    assert_eq!(
        (right_receipt.frontier(), right_receipt.catalog_epoch()),
        (2, 1)
    );
    assert!(r.request_cancel().is_err());
    r.end_committed().unwrap();
    assert_eq!(
        l.commit(grant(&left_l)).err().unwrap().code(),
        ErrorCode::Cancelled
    );
    l.end_committed().unwrap();
    let left_before = left_db
        .begin_read(ReadMode::Snapshot, grant(&left_l))
        .unwrap();
    assert!(matches!(
        get!(left_before, left_l, "items", 1).unwrap(),
        G1vReadResult::NotFound
    ));
    left_before.end().unwrap();

    // A stale ticket remains bound to its original ended child; a later live
    // writer uses the same provider/book but must not inherit old authority.
    let mut old = left_db.begin_write(grant(&left_l)).unwrap();
    let stale = old.request_cancel().unwrap();
    old.abort().unwrap();
    let mut new = left_db.begin_write(grant(&left_l)).unwrap();
    put!(new, left_l, "items", 1, 11).unwrap();
    assert_eq!(stale.cancel().err().unwrap().code(), ErrorCode::Denied);
    let left_receipt = new.commit(grant(&left_l)).unwrap();
    assert_eq!(
        (left_receipt.frontier(), left_receipt.catalog_epoch()),
        (2, 1)
    );
    new.end_committed().unwrap();
    let left_latest = left_db
        .begin_read(ReadMode::Snapshot, grant(&left_l))
        .unwrap();
    let right_latest = right_db
        .begin_read(ReadMode::Snapshot, grant(&left_l))
        .unwrap();
    let G1vReadResult::Found(l) = get!(left_latest, left_l, "items", 1).unwrap() else {
        panic!("left replacement affected by stale ticket")
    };
    let G1vReadResult::Found(r) = get!(right_latest, left_l, "items", 1).unwrap() else {
        panic!("foreign writer affected")
    };
    assert_entry(l.entry(), 1, 11, Visibility::Committed(2));
    assert_entry(r.entry(), 1, 9, Visibility::Committed(2));
    drop(l);
    drop(r);
    left_latest.end().unwrap();
    right_latest.end().unwrap();
    assert_eq!(
        left_db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(
        right_db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(left_auth.usage().unwrap().adopted, 0);
    assert_eq!(right_auth.usage().unwrap().adopted, 0);
}

#[test]
fn lv5_cancelled_writer_refuses_put_and_delete_before_stage() {
    use samueldb_core::CancellationObservation;
    host!(
        l,
        registry,
        auth,
        adapter,
        db,
        full_actions(),
        ObjectScope::AllMain
    );
    let mut create = db.begin_write(grant(&l)).unwrap();
    create_kv!(create, l, "items", 0);
    create.commit(grant(&l)).unwrap();
    create.end_committed().unwrap();
    let mut seed = db.begin_write(grant(&l)).unwrap();
    put!(seed, l, "items", 1, 10).unwrap();
    let stamp = seed.commit(grant(&l)).unwrap();
    assert_eq!((stamp.frontier(), stamp.catalog_epoch()), (2, 1));
    seed.end_committed().unwrap();
    let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let held = l.snapshot().unwrap().held();
    let mut put = db.begin_write(grant(&l)).unwrap();
    assert_eq!(
        put.request_cancel().unwrap().cancel().unwrap(),
        CancellationObservation::AppliedBeforePublication
    );
    assert_eq!(
        put!(put, l, "items", 1, 20).err().unwrap().code(),
        ErrorCode::Cancelled
    );
    assert_eq!(
        put.commit(grant(&l)).err().unwrap().code(),
        ErrorCode::Denied
    );
    put.end_committed().unwrap();
    let mut delete = db.begin_write(grant(&l)).unwrap();
    assert_eq!(
        delete.request_cancel().unwrap().cancel().unwrap(),
        CancellationObservation::AppliedBeforePublication
    );
    assert_eq!(
        delete
            .write(
                G1vWriteRequest::Delete {
                    object: object(&l, "items"),
                    key: integer(&l, 1)
                },
                grant(&l)
            )
            .err()
            .unwrap()
            .code(),
        ErrorCode::Cancelled
    );
    assert_eq!(
        delete.commit(grant(&l)).err().unwrap().code(),
        ErrorCode::Denied
    );
    delete.end_committed().unwrap();
    for dim in [Dimension::MemoryBytes, Dimension::RetainedBytes] {
        assert_eq!(l.snapshot().unwrap().held().get(dim), held.get(dim));
    }
    let fresh = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let G1vReadResult::Found(entry) = get!(fresh, l, "items", 1).unwrap() else {
        panic!("cancelled stage changed committed row")
    };
    assert_entry(entry.entry(), 1, 10, Visibility::Committed(2));
    drop(entry);
    let mut successor = db.begin_write(grant(&l)).unwrap();
    put!(successor, l, "items", 2, 42).unwrap();
    let result = successor.commit(grant(&l)).unwrap();
    assert_eq!((result.frontier(), result.catalog_epoch()), (3, 1));
    successor.end_committed().unwrap();
    let latest = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let G1vReadResult::Found(entry) = get!(latest, l, "items", 1).unwrap() else {
        panic!("original row lost")
    };
    assert_entry(entry.entry(), 1, 10, Visibility::Committed(2));
    drop(entry);
    let G1vReadResult::Found(entry) = get!(latest, l, "items", 2).unwrap() else {
        panic!("replacement writer lost")
    };
    assert_entry(entry.entry(), 2, 42, Visibility::Committed(3));
    drop(entry);
    assert!(matches!(
        get!(old, l, "items", 2).unwrap(),
        G1vReadResult::NotFound
    ));
    latest.end().unwrap();
    fresh.end().unwrap();
    old.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}
