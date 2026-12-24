#![forbid(unsafe_code)]
// Local synthetic Q0 fixture, actual registered Query/Transaction/Core and
// native Memory owner. No substitute EnginePort or user-selected evaluator.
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
    CheckedText, CreationSpec, DeclaredType, FieldDeclaration, FieldRole, FieldSpec, FieldValue,
    FieldValues, G1vWriteRequest, G1vWriteResult, ObjectRef, OwnedCreationSpec, Record,
    RecordLayout, RowOrValue, TypeContext, Value,
};
use samueldb_numeric::{BigInt, Sign};
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
use samueldb_query::{
    Q0CompareOp, Q0Domain, Q0Intent, Q0Operand, Q0Predicate, Q0ReferenceExecutor, Q0Statement,
};
use samueldb_registry::{
    Descriptor, LocalScope, Q0ConformanceEvidence, Registry, ReviewedQ0StaticRecord,
    ReviewedStaticRecord, Role, SemanticEvidence,
};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_security::{
    Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet, Q0FieldGrant, Q0FieldPolicy,
    Q0FieldUse, Q0FieldUses, Q0RelationGrant,
};
use samueldb_storage_api::BoundG1vEncoder;
use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};
use samueldb_transaction::{AdapterBudget, Q0Adapter, VolatileAdapter};
use samueldb_types::LayoutIdentity;

const RELATION: [u8; 16] = 2_u128.to_be_bytes();
const ID: [u8; 16] = 1_u128.to_be_bytes();
const VALUE: [u8; 16] = 2_u128.to_be_bytes();
const WIDE: i64 = 9_007_199_254_740_993;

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
fn object<'p, 'a>(l: &'a ResourceLedger) -> ObjectRef<'p, 'a> {
    ObjectRef::ExactName(CheckedText::from_str("items", &mut grant(l)).unwrap())
}
fn integer(l: &ResourceLedger, n: i64) -> Value<'_> {
    Value::Integer(BigInt::from_i64(n, &mut grant(l)).unwrap())
}
fn integer_value(v: &Value<'_>) -> i128 {
    let Value::Integer(n) = v else {
        panic!("expected integer");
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
fn provider_budget(n: u64, ticks: u64) -> Quantities {
    quantities(n)
        .with(Dimension::NestingDepth, 0)
        .with(Dimension::DurationTicks, ticks)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Rights {
    All,
    NoTotal,
}
fn run_case(rights: Rights) {
    let ledger = ledger();
    let foreign = ResourceLedger::new(quantities(4_000_000));
    {
        let mut registry = Registry::new(grant(&ledger), 8).unwrap();
        let mut authority = registry.bootstrap().unwrap();
        let boot = authority.view().unwrap();
        let scope = LocalScope::from_reviewed_label([7; 16]);
        let context = LocalContext::new(
            SyntheticPrincipal::from_host_label([8; 16]).unwrap(),
            scope,
            Namespace::Main,
            1,
        );
        let owner = ProviderOwner::new();
        let clock = SyntheticClock::new(1);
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
        let desc = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
        let host =
            VolatileHost::qualify(desc, desc, &[samueldb_platform::Capability::VolatileMemory])
                .unwrap();
        let actions = ActionSet::empty()
            .with(Action::OpenVolatile)
            .with(Action::BeginRead)
            .with(Action::BeginWrite)
            .with(Action::CreateRelation)
            .with(Action::Get)
            .with(Action::Scan)
            .with(Action::Put)
            .with(Action::CommitWrite);
        let id_rights = Q0FieldUses::empty()
            .with(Q0FieldUse::PrimaryOrder)
            .with(Q0FieldUse::Predicate)
            .with(Q0FieldUse::Projection);
        let fields = [
            Q0FieldGrant::new(ID, id_rights),
            Q0FieldGrant::new(VALUE, Q0FieldUses::empty().with(Q0FieldUse::Projection)),
        ];
        let active_fields = if rights == Rights::All {
            &fields[..]
        } else {
            &fields[..1]
        };
        let relations = [Q0RelationGrant::new(RELATION, true, true, active_fields)];
        let policy = LocalPolicy::new(context, PermissionSet::new(actions, ObjectScope::AllMain))
            .with_q0_fields(Q0FieldPolicy::new(&relations));
        let adapter = Q0Adapter::new(
            VolatileAdapter::new(
                store,
                HostRootIdentity::from_registry_view(&boot),
                policy,
                BoundG1vEncoder::new(host.memory_provider()),
                AdapterBudget {
                    catalog_capacity: 8,
                    provider_open: provider_budget(100_000, 0),
                    provider_begin: provider_budget(10_000, 100),
                    member_read: provider_budget(100_000, 100),
                    provider_prepare: provider_budget(100_000, 100),
                    page_limit: 2,
                },
            ),
            Q0ReferenceExecutor::new(),
        );
        let descriptor = Descriptor::local_q0_reference([9; 32], [10; 32], [11; 32], [12; 32]);
        let semantic = SemanticEvidence {
            read_semantics: true,
            write_semantics: true,
            key_order_semantics: true,
        };
        // Mere ordinary reviewed metadata cannot qualify a Q0 descriptor.
        assert!(authority
            .prepare_static(
                &adapter,
                descriptor,
                scope,
                ReviewedStaticRecord {
                    descriptor,
                    scope,
                    semantic_evidence: semantic
                }
            )
            .is_err());
        let review = ReviewedQ0StaticRecord::new(
            &adapter,
            descriptor,
            scope,
            semantic,
            Q0ConformanceEvidence {
                field_rights: true,
                exact_drain: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = authority
            .prepare_q0_static(&adapter, descriptor, scope, review)
            .unwrap();
        let bound = authority
            .bind_approved_static(approved, boot.generation())
            .unwrap();
        let view = authority.view().unwrap();
        let context = DatabaseBuilder::validate(
            view.project_same_root(),
            context,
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
            &mut grant(&ledger),
        )
        .unwrap();
        let port = bound
            .acquire(
                &view,
                context.capabilities().offer(),
                Role::LocalEnginePort,
                scope,
                grant(&ledger),
            )
            .unwrap();
        let db = open_volatile(context, port, grant(&ledger)).unwrap();
        assert!(db.effective_capabilities().supports(Capability::TypedQuery));

        let fields = [
            FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap(),
            FieldDeclaration::new("total", DeclaredType::Integer, false, false).unwrap(),
        ];
        let spec = OwnedCreationSpec::copy_from(
            CreationSpec::Relation {
                name: "items",
                fields: &fields,
            },
            &mut grant(&ledger),
        )
        .unwrap();
        let mut w = db.begin_write(grant(&ledger)).unwrap();
        assert!(matches!(
            w.write(
                G1vWriteRequest::CreateRelation {
                    spec,
                    expected_epoch: 0
                },
                grant(&ledger)
            )
            .unwrap(),
            G1vWriteResult::Staged(_)
        ));
        assert_eq!(w.commit(grant(&ledger)).unwrap().frontier(), 1);
        w.end_committed().unwrap();

        let instance = db
            .identity()
            .project_for_host(&authority.view().unwrap())
            .unwrap();
        let layout_id = LayoutIdentity::projected(
            &instance,
            TypeContext::from_effective(db.effective_capabilities()).unwrap(),
            RELATION,
            1,
        )
        .unwrap();
        let definitions = [
            FieldSpec::projected(ID, DeclaredType::Integer, false, true).unwrap(),
            FieldSpec::projected(VALUE, DeclaredType::Integer, false, false).unwrap(),
        ];
        let layout = RecordLayout::validate(&layout_id, &definitions, &mut grant(&ledger)).unwrap();
        // Non-key-order insertion; reference must still produce canonical order.
        let put = |key_n, val_n| {
            let key = integer(&ledger, key_n);
            let mut f = FieldValues::with_capacity(2, &mut grant(&ledger)).unwrap();
            f.push(FieldValue::new(
                FieldRole::projected(&layout_id, ID).unwrap(),
                integer(&ledger, key_n),
            ))
            .unwrap();
            f.push(FieldValue::new(
                FieldRole::projected(&layout_id, VALUE).unwrap(),
                integer(&ledger, val_n),
            ))
            .unwrap();
            let row = Record::checked(&layout, f, &key, &mut grant(&ledger)).unwrap();
            let mut w = db.begin_write(grant(&ledger)).unwrap();
            assert!(matches!(
                w.write(
                    G1vWriteRequest::Put {
                        object: object(&ledger),
                        key,
                        row_or_value: RowOrValue::Row(row)
                    },
                    grant(&ledger)
                )
                .unwrap(),
                G1vWriteResult::Staged(_)
            ));
            let result = w.commit(grant(&ledger)).unwrap();
            w.end_committed().unwrap();
            result.frontier()
        };
        assert_eq!(put(1, 7), 2);
        assert_eq!(put(2, WIDE), 3);
        assert_eq!(put(3, 9), 4);
        let read = db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap();
        use samueldb_query::language::sql::parse_sql0;
        let selected = object(&ledger);
        let parsed = parse_sql0(
            "SELECT id, total FROM items WHERE id = 2",
            &mut grant(&ledger),
        )
        .unwrap();
        let stmt = Q0Statement::from_sql0(&selected, RELATION, &parsed, &[]).unwrap();
        if rights == Rights::All {
            let result = read.query_q0(stmt, grant(&ledger)).unwrap();
            assert_eq!(result.as_slice().len(), 1);
            assert_eq!(result.as_slice()[0].as_slice().len(), 2);
            assert_eq!(integer_value(&result.as_slice()[0].as_slice()[0]), 2);
            assert_eq!(
                integer_value(&result.as_slice()[0].as_slice()[1]),
                i128::from(WIDE)
            );
            drop(result);
            let p = [ID, VALUE];
            let lit = integer(&ledger, 2);
            let predicate = [Q0Predicate::Compare(
                Q0CompareOp::Eq,
                Q0Operand::Field(ID),
                Q0Operand::Literal(
                    Q0Domain {
                        declared: DeclaredType::Integer,
                        nullable: false,
                    },
                    &lit,
                ),
            )];
            let direct = Q0Statement::new(
                Q0Intent::from_selector("q0-reference").unwrap(),
                &selected,
                &p,
                Some(&predicate),
                &[],
                &[],
            )
            .unwrap();
            let result = read.query_q0(direct, grant(&ledger)).unwrap();
            assert_eq!(result.as_slice().len(), 1);
            assert_eq!(result.as_slice()[0].as_slice().len(), 2);
            assert_eq!(integer_value(&result.as_slice()[0].as_slice()[0]), 2);
            assert_eq!(
                integer_value(&result.as_slice()[0].as_slice()[1]),
                i128::from(WIDE)
            );
            drop(result);
            let absent = parse_sql0(
                "SELECT id,total FROM items WHERE id = 8",
                &mut grant(&ledger),
            )
            .unwrap();
            let result = read
                .query_q0(
                    Q0Statement::from_sql0(&selected, RELATION, &absent, &[]).unwrap(),
                    grant(&ledger),
                )
                .unwrap();
            assert!(result.as_slice().is_empty());
            drop(result);
            absent.release_checked().unwrap();
            let wrong = parse_sql0(
                "SELECT id,total FROM another WHERE id = 2",
                &mut grant(&ledger),
            )
            .unwrap();
            assert_eq!(
                read.query_q0(
                    Q0Statement::from_sql0(&selected, RELATION, &wrong, &[]).unwrap(),
                    grant(&ledger)
                )
                .err()
                .unwrap()
                .code(),
                ErrorCode::Denied
            );
            wrong.release_checked().unwrap();
            // Malformed and unsupported grammar cannot reach the owner query path.
            for sql in [
                "SELECT id,total FROM items ORDER BY id ASC",
                "SELECT id,total FROM items LIMIT 0",
                "SELECT * FROM items",
            ] {
                let parsed = parse_sql0(sql, &mut grant(&ledger)).unwrap();
                assert_eq!(
                    Q0Statement::from_sql0(&selected, RELATION, &parsed, &[])
                        .err()
                        .unwrap()
                        .code(),
                    ErrorCode::Unsupported
                );
                parsed.release_checked().unwrap();
            }
            assert!(matches!(
                parse_sql0(
                    "SELECT id,total FROM items; SELECT id FROM items",
                    &mut grant(&ledger)
                ),
                Err(samueldb_query::language::sql::SqlError::Syntax(_))
            ));
            for sql in [
                "{ items { id } }",
                "SELECT ?x WHERE { ?x ?y ?z }",
                "MATCH (n) RETURN n",
            ] {
                assert!(parse_sql0(sql, &mut grant(&ledger)).is_err());
            }
        } else {
            assert_eq!(
                read.query_q0(stmt, grant(&ledger)).err().unwrap().code(),
                ErrorCode::Denied
            );
            let absent = parse_sql0(
                "SELECT id,total FROM items WHERE id = 8",
                &mut grant(&ledger),
            )
            .unwrap();
            assert_eq!(
                read.query_q0(
                    Q0Statement::from_sql0(&selected, RELATION, &absent, &[]).unwrap(),
                    grant(&ledger)
                )
                .err()
                .unwrap()
                .code(),
                ErrorCode::Denied
            );
            absent.release_checked().unwrap();
        }
        parsed.release_checked().unwrap();
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(authority.usage().unwrap().adopted, 0);
    }
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn exact_sql0_adapter_matches_actual_typed_same_snapshot_and_preserves_scope() {
    run_case(Rights::All);
    run_case(Rights::NoTotal);
}
