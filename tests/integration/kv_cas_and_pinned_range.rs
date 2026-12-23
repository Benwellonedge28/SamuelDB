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
    ObjectRef, OwnedCreationSpec, PageTerminal, Range, RowOrValue, Value,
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
fn text<'a>(l: &'a ResourceLedger, key: &str) -> Value<'a> {
    Value::Text(CheckedText::from_str(key, &mut grant(l)).unwrap())
}
#[test]
fn text_key_old_cursor_retains_original_cut_across_independent_write() {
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
    w.write(
        G1vWriteRequest::CreateKV {
            spec: OwnedCreationSpec::copy_from(
                CreationSpec::Kv {
                    name: "items",
                    key: DeclaredType::Text,
                    value: DeclaredType::Integer,
                },
                &mut grant(&l),
            )
            .unwrap(),
            expected_epoch: 0,
        },
        grant(&l),
    )
    .unwrap();
    w.commit(grant(&l)).unwrap();
    w.end_committed().unwrap();
    macro_rules! put_text {
        ($w:ident,$k:expr,$v:expr) => {{
            $w.write(
                G1vWriteRequest::Put {
                    object: object(&l, "items"),
                    key: text(&l, $k),
                    row_or_value: RowOrValue::Value(integer(&l, $v)),
                },
                grant(&l),
            )
            .unwrap();
        }};
    }
    let mut w = db.begin_write(grant(&l)).unwrap();
    put_text!(w, "b", 7);
    put_text!(w, "c", 9);
    put_text!(w, "d", 12);
    assert_eq!(w.commit(grant(&l)).unwrap().frontier(), 2);
    w.end_committed().unwrap();
    macro_rules! scan {
        ($r:ident,$lo:expr,$hi:expr,$n:expr,$cursor:expr) => {
            $r.read(
                G1vReadRequest::Scan {
                    object: object(&l, "items"),
                    range: Range::new(text(&l, $lo), text(&l, $hi)),
                    requested_page_size: $n,
                    continuation: $cursor,
                },
                grant(&l),
            )
        };
    }
    let claim = |e: &samueldb_model::Entry<'_, '_>, k: &[u8], v: i128| {
        let Value::Text(key) = e.key() else {
            panic!("nontext key")
        };
        assert_eq!(key.as_bytes(), k);
        let RowOrValue::Value(value) = e.value() else {
            panic!("non KV")
        };
        assert_eq!(integer_value(value), v);
    };
    let old = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let G1vReadResult::Page(page) = scan!(old, "b", "d", 1, None).unwrap() else {
        panic!("no page")
    };
    assert_eq!(page.entries().len(), 1);
    claim(&page.entries()[0], b"b", 7);
    let (entries, terminal) = page.into_page().into_parts();
    drop(entries);
    let PageTerminal::More(cursor) = terminal else {
        panic!("no continuation")
    };
    let mut w = db.begin_write(grant(&l)).unwrap();
    put_text!(w, "c", 99);
    put_text!(w, "bb", 8);
    assert_eq!(w.commit(grant(&l)).unwrap().frontier(), 3);
    w.end_committed().unwrap();
    let G1vReadResult::Page(page) = scan!(old, "b", "d", 1, Some(cursor)).unwrap() else {
        panic!("no page")
    };
    assert_eq!(page.entries().len(), 1);
    claim(&page.entries()[0], b"c", 9);
    let (entries, terminal) = page.into_page().into_parts();
    drop(entries);
    if let PageTerminal::More(cursor) = terminal {
        let G1vReadResult::Page(page) = scan!(old, "b", "d", 1, Some(cursor)).unwrap() else {
            panic!("no final")
        };
        assert!(page.entries().is_empty());
        assert!(matches!(page.terminal(), PageTerminal::Complete));
    }
    let fresh = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let G1vReadResult::Page(page) = scan!(fresh, "b", "d", 8, None).unwrap() else {
        panic!("no page")
    };
    assert_eq!(page.entries().len(), 3);
    for (e, (k, v)) in page.entries().iter().zip([
        (b"b".as_slice(), 7),
        (b"bb".as_slice(), 8),
        (b"c".as_slice(), 99),
    ]) {
        claim(e, k, v);
    }
    assert!(matches!(page.terminal(), PageTerminal::Complete));
    drop(page);
    let G1vReadResult::Page(page) = scan!(old, "b", "d", 1, None).unwrap() else {
        panic!("no page")
    };
    let (_, terminal) = page.into_page().into_parts();
    let PageTerminal::More(cursor) = terminal else {
        panic!("no cursor")
    };
    assert_eq!(
        scan!(fresh, "b", "d", 1, Some(cursor))
            .err()
            .unwrap()
            .code(),
        ErrorCode::Denied
    );
    let G1vReadResult::Page(page) = scan!(fresh, "b", "b", 1, None).unwrap() else {
        panic!("no equal-range page")
    };
    assert!(page.entries().is_empty());
    assert!(matches!(page.terminal(), PageTerminal::Complete));
    drop(page);
    assert!(scan!(fresh, "d", "b", 1, None).is_err());
    assert!(scan!(fresh, "b", "d", 0, None).is_err());
    fresh.end().unwrap();
    old.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
}
