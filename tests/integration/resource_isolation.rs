#![forbid(unsafe_code)]
// Independent synthetic host wiring only. Production Core/Registry/StorageMemory
// and transaction adapter are used directly; no EnginePort implementation here.
use samueldb_core::{
    capability::{Capability, CapabilityRequest},
    context::{LocalContext, Namespace, SyntheticPrincipal},
    database::open_volatile,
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
fn retained_pin_headroom_and_refused_successor_accounting() {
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
    let mut w = db.begin_write(grant(&l)).unwrap();
    put!(w, l, "items", 1, 10).unwrap();
    w.commit(grant(&l)).unwrap();
    w.end_committed().unwrap();
    let evidence = samueldb_testkit::storage::verify_retained_swap(
        &db,
        &l,
        samueldb_testkit::storage::RetentionBudget {
            begin: quantities(4_000_000),
            read: quantities(4_000_000),
            stage: quantities(4_000_000),
            refused_commit: quantities(100),
            commit: quantities(4_000_000),
        },
        &samueldb_testkit::storage::RetentionOracle {
            old: (1, 10, Visibility::Committed(2)),
            new: (1, 30, Visibility::Committed(3)),
            refused_code: ErrorCode::ResourceExhausted,
            next_frontier: 3,
            next_catalog_epoch: 1,
            scope_revision: 1,
        },
        |g| {
            Ok(G1vReadRequest::Get {
                object: ObjectRef::ExactName(CheckedText::from_str("items", g)?),
                key: Value::Integer(BigInt::from_i64(1, g)?),
            })
        },
        |g| {
            Ok(G1vWriteRequest::Put {
                object: ObjectRef::ExactName(CheckedText::from_str("items", g)?),
                key: Value::Integer(BigInt::from_i64(1, g)?),
                row_or_value: RowOrValue::Value(Value::Integer(BigInt::from_i64(30, g)?)),
            })
        },
        |r| match r {
            G1vReadResult::Found(e) => {
                let e = e.entry();
                let RowOrValue::Value(v) = e.value() else {
                    panic!("expected KV")
                };
                Ok((integer_value(e.key()), integer_value(v), e.visibility()))
            }
            _ => panic!("missing committed entry"),
        },
        |receipt| Ok(receipt.stamp()),
    )
    .unwrap();
    assert!(
        evidence
            .held_after_old_release
            .get(Dimension::RetainedBytes)
            < evidence
                .held_before_old_release
                .get(Dimension::RetainedBytes)
    );
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}
