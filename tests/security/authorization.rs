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
    ObjectRef, OwnedCreationSpec, RowOrValue, Value, Visibility,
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
    let RowOrValue::Row(row) = e.value() else {
        panic!("expected relation")
    };
    assert_eq!(integer_value(row.fields()[0].value()), key);
    assert_eq!(integer_value(row.fields()[1].value()), value);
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
fn same_shape_different_scoped_action_denies_without_data_disclosure() {
    host!(
        a,
        registry_a,
        auth_a,
        adapter_a,
        db_a,
        full_actions(),
        ObjectScope::AllMain
    );
    let actions = ActionSet::empty()
        .with(Action::OpenVolatile)
        .with(Action::BeginRead)
        .with(Action::BeginWrite)
        .with(Action::CreateRelation)
        .with(Action::Put)
        .with(Action::CommitWrite);
    host!(
        b,
        registry_b,
        auth_b,
        adapter_b,
        db_b,
        actions,
        ObjectScope::AllMain
    );
    macro_rules! setup {
        ($db:ident,$l:ident,$auth:ident) => {{
            use samueldb_model::{
                FieldDeclaration, FieldRole, FieldSpec, FieldValue, FieldValues, Record,
                RecordLayout, TypeContext,
            };
            use samueldb_types::LayoutIdentity;
            let mut w = $db.begin_write(grant(&$l)).unwrap();
            let defs = [
                FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap(),
                FieldDeclaration::new("amount", DeclaredType::Integer, false, false).unwrap(),
            ];
            w.write(
                G1vWriteRequest::CreateRelation {
                    spec: OwnedCreationSpec::copy_from(
                        CreationSpec::Relation {
                            name: "items",
                            fields: &defs,
                        },
                        &mut grant(&$l),
                    )
                    .unwrap(),
                    expected_epoch: 0,
                },
                grant(&$l),
            )
            .unwrap();
            w.commit(grant(&$l)).unwrap();
            w.end_committed().unwrap();
            let host = $db
                .identity()
                .project_for_host(&$auth.view().unwrap())
                .unwrap();
            let id = LayoutIdentity::projected(
                &host,
                TypeContext::from_effective($db.effective_capabilities()).unwrap(),
                2_u128.to_be_bytes(),
                1,
            )
            .unwrap();
            let specs = [
                FieldSpec::projected(1_u128.to_be_bytes(), DeclaredType::Integer, false, true)
                    .unwrap(),
                FieldSpec::projected(2_u128.to_be_bytes(), DeclaredType::Integer, false, false)
                    .unwrap(),
            ];
            let layout = RecordLayout::validate(&id, &specs, &mut grant(&$l)).unwrap();
            let key = integer(&$l, 7);
            let mut fields = FieldValues::with_capacity(2, &mut grant(&$l)).unwrap();
            fields
                .push(FieldValue::new(
                    FieldRole::projected(&id, 1_u128.to_be_bytes()).unwrap(),
                    integer(&$l, 7),
                ))
                .unwrap();
            fields
                .push(FieldValue::new(
                    FieldRole::projected(&id, 2_u128.to_be_bytes()).unwrap(),
                    integer(&$l, 12),
                ))
                .unwrap();
            let row = Record::checked(&layout, fields, &key, &mut grant(&$l)).unwrap();
            let mut w = $db.begin_write(grant(&$l)).unwrap();
            w.write(
                G1vWriteRequest::Put {
                    object: object(&$l, "items"),
                    key,
                    row_or_value: RowOrValue::Row(row),
                },
                grant(&$l),
            )
            .unwrap();
            w.commit(grant(&$l)).unwrap();
            w.end_committed().unwrap();
        }};
    }
    setup!(db_a, a, auth_a);
    setup!(db_b, b, auth_b);
    let r = db_a.begin_read(ReadMode::Snapshot, grant(&a)).unwrap();
    let G1vReadResult::Found(e) = get!(r, a, "items", 7).unwrap() else {
        panic!("authorized read refused")
    };
    assert_entry(e.entry(), 7, 12, Visibility::Committed(2));
    drop(e);
    r.end().unwrap();
    let denied = db_b.begin_read(ReadMode::Snapshot, grant(&b)).unwrap();
    for name in ["items", "not_present"] {
        assert_eq!(
            get!(denied, b, name, 7).err().unwrap().code(),
            ErrorCode::Denied
        );
    }
    denied.end().unwrap();
    // Separate denied admission: a read-only local policy cannot begin a writer.
    let readonly = ActionSet::empty()
        .with(Action::OpenVolatile)
        .with(Action::BeginRead)
        .with(Action::Get);
    host!(
        c,
        registry_c,
        auth_c,
        adapter_c,
        db_c,
        readonly,
        ObjectScope::AllMain
    );
    assert_eq!(
        db_c.begin_write(grant(&c)).err().unwrap().code(),
        ErrorCode::Denied
    );
    assert_eq!(
        db_c.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(
        db_a.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(
        db_b.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
}
