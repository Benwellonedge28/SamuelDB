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
    ObjectRef, OwnedCreationSpec, PageTerminal, Range, Value,
};
use samueldb_numeric::BigInt;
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

#[test]
fn explicit_genesis_create_close_and_fresh_incarnation() {
    let l = ledger();
    host_on_ledger!(
        l,
        registry,
        auth,
        adapter,
        db,
        clock,
        full_actions(),
        ObjectScope::AllMain
    );
    let genesis = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let mut w = db.begin_write(grant(&l)).unwrap();
    let fields = [
        samueldb_model::FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap(),
        samueldb_model::FieldDeclaration::new("price", DeclaredType::Decimal, true, false).unwrap(),
    ];
    w.write(
        G1vWriteRequest::CreateRelation {
            spec: OwnedCreationSpec::copy_from(
                CreationSpec::Relation {
                    name: "items",
                    fields: &fields,
                },
                &mut grant(&l),
            )
            .unwrap(),
            expected_epoch: 0,
        },
        grant(&l),
    )
    .unwrap();
    let created = w.commit(grant(&l)).unwrap();
    assert_eq!((created.frontier(), created.catalog_epoch()), (1, 1));
    w.end_committed().unwrap();
    assert!(matches!(
        get!(genesis, l, "items", 1).unwrap(),
        G1vReadResult::NotFound
    ));
    let fresh = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let result = fresh
        .read(
            G1vReadRequest::Scan {
                object: object(&l, "items"),
                range: Range::new(integer(&l, 0), integer(&l, 2)),
                requested_page_size: 1,
                continuation: None,
            },
            grant(&l),
        )
        .unwrap();
    let G1vReadResult::Page(page) = result else {
        panic!("fresh descriptor not admitted")
    };
    assert!(page.entries().is_empty());
    assert!(matches!(page.terminal(), PageTerminal::Complete));
    drop(page);
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::DrainIncomplete
    );
    assert_eq!(auth.usage().unwrap().adopted, 1);
    assert!(db.begin_write(grant(&l)).is_err());
    assert!(get!(fresh, l, "items", 1).is_err());
    fresh.end().unwrap();
    genesis.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
    host_on_ledger!(
        l,
        registry2,
        auth2,
        adapter2,
        db2,
        clock2,
        full_actions(),
        ObjectScope::AllMain
    );
    assert!(!db.identity().same_instance(&db2.identity()));
    assert_eq!(db.identity().sequence(), db2.identity().sequence());
    let reopened = db2.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    assert!(matches!(
        get!(reopened, l, "items", 1).unwrap(),
        G1vReadResult::NotFound
    ));
    reopened.end().unwrap();
    assert_eq!(
        db2.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth2.usage().unwrap().adopted, 0);
}
