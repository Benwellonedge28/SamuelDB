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
    G1vWriteResult, ObjectRef, OwnedCreationSpec, RowOrValue, Value, Visibility,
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

#[test]
fn exact_original_relation_layout_and_refused_descriptor_change() {
    use samueldb_model::{
        FieldDeclaration, FieldRole, FieldSpec, FieldValue, FieldValues, Record, RecordLayout,
        TypeContext,
    };
    use samueldb_schema::{require_compatible_layout, require_operation, SchemaOperation};
    use samueldb_types::LayoutIdentity;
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
    let fields = [
        FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap(),
        FieldDeclaration::new("price", DeclaredType::Decimal, true, false).unwrap(),
    ];
    let mut w = db.begin_write(grant(&l)).unwrap();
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
    let created = w.commit(grant(&l)).unwrap();
    assert_eq!((created.frontier(), created.catalog_epoch()), (1, 1));
    w.end_committed().unwrap();
    let host_identity = db
        .identity()
        .project_for_host(&auth.view().unwrap())
        .unwrap();
    let context = TypeContext::from_effective(db.effective_capabilities()).unwrap();
    let layout_id =
        LayoutIdentity::projected(&host_identity, context, 2u128.to_be_bytes(), 1).unwrap();
    let defs = [
        FieldSpec::projected(1u128.to_be_bytes(), DeclaredType::Integer, false, true).unwrap(),
        FieldSpec::projected(2u128.to_be_bytes(), DeclaredType::Decimal, true, false).unwrap(),
    ];
    let wrong_ids = [
        defs[0],
        FieldSpec::projected(3u128.to_be_bytes(), DeclaredType::Decimal, true, false).unwrap(),
    ];
    let tightened = [
        defs[0],
        FieldSpec::projected(2u128.to_be_bytes(), DeclaredType::Decimal, false, false).unwrap(),
    ];
    let layout = RecordLayout::validate(&layout_id, &defs, &mut grant(&l)).unwrap();
    let wrong = RecordLayout::validate(&layout_id, &wrong_ids, &mut grant(&l)).unwrap();
    let nonnull = RecordLayout::validate(&layout_id, &tightened, &mut grant(&l)).unwrap();
    require_compatible_layout(&layout, &layout, &mut grant(&l)).unwrap();
    assert!(require_compatible_layout(&layout, &wrong, &mut grant(&l)).is_err());
    assert!(require_compatible_layout(&layout, &nonnull, &mut grant(&l)).is_err());
    assert_eq!(
        require_operation(SchemaOperation::Alter)
            .unwrap_err()
            .code(),
        ErrorCode::Unsupported
    );
    fn build_row<'p, 'a>(
        l: &'a ResourceLedger,
        layout: &RecordLayout<'p, 'a, '_>,
        second: u128,
    ) -> (Value<'a>, Record<'p, 'a>) {
        let key = integer(l, 7);
        let mut cells = FieldValues::with_capacity(2, &mut grant(l)).unwrap();
        cells
            .push(FieldValue::new(
                FieldRole::projected(layout.identity(), 1u128.to_be_bytes()).unwrap(),
                integer(l, 7),
            ))
            .unwrap();
        cells
            .push(FieldValue::new(
                FieldRole::projected(layout.identity(), second.to_be_bytes()).unwrap(),
                Value::Null,
            ))
            .unwrap();
        let row = Record::checked(layout, cells, &key, &mut grant(l)).unwrap();
        (key, row)
    }
    let mut w = db.begin_write(grant(&l)).unwrap();
    let (key, row) = build_row(&l, &layout, 2);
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
    let committed = w.commit(grant(&l)).unwrap();
    assert_eq!((committed.frontier(), committed.catalog_epoch()), (2, 1));
    w.end_committed().unwrap();
    let mut w = db.begin_write(grant(&l)).unwrap();
    let (key, row) = build_row(&l, &wrong, 3);
    assert!(w
        .write(
            G1vWriteRequest::Put {
                object: object(&l, "items"),
                key,
                row_or_value: RowOrValue::Row(row)
            },
            grant(&l)
        )
        .is_err());
    w.abort().unwrap();
    let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
    let G1vReadResult::Found(entry) = read
        .read(
            G1vReadRequest::Get {
                object: object(&l, "items"),
                key: integer(&l, 7),
            },
            grant(&l),
        )
        .unwrap()
    else {
        panic!("original row missing")
    };
    assert_eq!(entry.entry().visibility(), Visibility::Committed(2));
    let RowOrValue::Row(row) = entry.entry().value() else {
        panic!("wrong row shape")
    };
    assert_eq!(row.fields().len(), 2);
    assert_eq!(integer_value(row.fields()[0].value()), 7);
    assert!(matches!(row.fields()[1].value(), Value::Null));
    drop(entry);
    read.end().unwrap();
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
}
