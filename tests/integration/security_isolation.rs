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
    FieldValues, G1vReadRequest, G1vReadResult, G1vWriteRequest, G1vWriteResult, ObjectRef,
    OwnedCreationSpec, Record, RecordLayout, RowOrValue, TypeContext, Value,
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
    NoQ0,
    NoPredicate,
    NoOrder,
}
fn run_case(rights: Rights, preflight: bool) {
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
        let order_or_predicate = match rights {
            Rights::All | Rights::NoQ0 => Q0FieldUses::empty()
                .with(Q0FieldUse::PrimaryOrder)
                .with(Q0FieldUse::Predicate),
            Rights::NoPredicate => Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder),
            Rights::NoOrder => Q0FieldUses::empty().with(Q0FieldUse::Predicate),
        };
        let fields = [
            Q0FieldGrant::new(ID, order_or_predicate),
            Q0FieldGrant::new(VALUE, Q0FieldUses::empty().with(Q0FieldUse::Projection)),
        ];
        let relations = [Q0RelationGrant::new(RELATION, true, true, &fields)];
        let policy = LocalPolicy::new(context, PermissionSet::new(actions, ObjectScope::AllMain));
        let policy = if rights == Rights::NoQ0 {
            policy
        } else {
            policy.with_q0_fields(Q0FieldPolicy::new(&relations))
        };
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
            FieldDeclaration::new("value", DeclaredType::Integer, false, false).unwrap(),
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
        assert_eq!(put(2, 20), 2);
        assert_eq!(put(-1, 10), 3);
        let old = db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap();
        assert_eq!(put(WIDE, 30), 4);
        let read = db.begin_read(ReadMode::Snapshot, grant(&ledger)).unwrap();
        // Ordinary typed Get remains independently authorized even when an
        // explicit field role necessary for Q0 is absent.
        assert!(matches!(
            read.read(
                G1vReadRequest::Get {
                    object: object(&ledger),
                    key: integer(&ledger, WIDE)
                },
                grant(&ledger)
            )
            .unwrap(),
            G1vReadResult::Found(_)
        ));

        let object = object(&ledger);
        let projection = [VALUE];
        let lower = integer(&ledger, -1);
        let predicate = [Q0Predicate::Compare(
            Q0CompareOp::Ge,
            Q0Operand::Field(ID),
            Q0Operand::Literal(
                Q0Domain {
                    declared: DeclaredType::Integer,
                    nullable: false,
                },
                &lower,
            ),
        )];
        let intent = Q0Intent::from_selector("q0-reference").unwrap();
        let statement =
            || Q0Statement::new(intent, &object, &projection, Some(&predicate), &[], &[]).unwrap();
        let before = ledger.snapshot().unwrap().held();
        if preflight {
            assert_eq!(rights, Rights::All);
            // Metadata/field authorization and type validation fit, but this
            // original grant cannot fund the configured 100,000-unit member
            // acquisition in Memory. Invalid typed expression MUST refuse
            // before that physical-resource failure.
            let short_grant = || ledger.admit(Estimate::known(quantities(20_000))).unwrap();
            let boolean = Value::Boolean(true);
            let malformed = [Q0Predicate::Compare(
                Q0CompareOp::Eq,
                Q0Operand::Field(ID),
                Q0Operand::Literal(
                    Q0Domain {
                        declared: DeclaredType::Boolean,
                        nullable: false,
                    },
                    &boolean,
                ),
            )];
            let bad =
                Q0Statement::new(intent, &object, &projection, Some(&malformed), &[], &[]).unwrap();
            assert_eq!(
                read.query_q0(bad, short_grant()).err().unwrap().code(),
                ErrorCode::InvalidValue
            );
            assert_eq!(ledger.snapshot().unwrap().held(), before);
            // Independently identical short budget with valid typed predicate
            // reaches the next admitted stage and fails for resources instead.
            assert_eq!(
                read.query_q0(statement(), short_grant())
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::ResourceExhausted
            );
            assert_eq!(ledger.snapshot().unwrap().held(), before);
            let good = read.query_q0(statement(), grant(&ledger)).unwrap();
            assert_eq!(
                good.as_slice()
                    .iter()
                    .map(|r| integer_value(&r.as_slice()[0]))
                    .collect::<Vec<_>>(),
                [10, 20, 30]
            );
            drop(good);
            assert_eq!(ledger.snapshot().unwrap().held(), before);
        } else if rights == Rights::All {
            let historical = old.query_q0(statement(), grant(&ledger)).unwrap();
            assert_eq!(
                historical
                    .as_slice()
                    .iter()
                    .map(|r| integer_value(&r.as_slice()[0]))
                    .collect::<Vec<_>>(),
                [10, 20]
            );
            drop(historical);
            assert_eq!(ledger.snapshot().unwrap().held(), before);
            let current = read.query_q0(statement(), grant(&ledger)).unwrap();
            assert_eq!(
                current
                    .as_slice()
                    .iter()
                    .map(|r| integer_value(&r.as_slice()[0]))
                    .collect::<Vec<_>>(),
                [10, 20, 30]
            );
            assert_ne!(ledger.snapshot().unwrap().held(), before);
            // Same original Read can admit a later distinct attempt, without
            // borrowing the earlier recipient-owned result ticket.
            let held_with_current = ledger.snapshot().unwrap().held();
            let again = read.query_q0(statement(), grant(&ledger)).unwrap();
            assert_eq!(
                again
                    .as_slice()
                    .iter()
                    .map(|r| integer_value(&r.as_slice()[0]))
                    .collect::<Vec<_>>(),
                [10, 20, 30]
            );
            drop(again);
            assert_eq!(ledger.snapshot().unwrap().held(), held_with_current);
            drop(current);
            assert_eq!(ledger.snapshot().unwrap().held(), before);

            // Projection grant excludes primary key even when implicit ordering
            // and predicate rights exist. Rights are not interchangeable.
            let forbidden = [ID];
            let denied = Q0Statement::new(intent, &object, &forbidden, None, &[], &[]).unwrap();
            assert_eq!(
                read.query_q0(denied, grant(&ledger)).err().unwrap().code(),
                ErrorCode::Denied
            );
            assert_eq!(ledger.snapshot().unwrap().held(), before);

            // Separate ledger grants are not substitute authority/custody.
            assert_eq!(
                read.query_q0(statement(), grant(&foreign))
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(ledger.snapshot().unwrap().held(), before);
        } else {
            // AllMain and ordinary Scan permission still do not imply Q0.
            assert_eq!(
                read.query_q0(statement(), grant(&ledger))
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::Denied
            );
            assert_eq!(ledger.snapshot().unwrap().held(), before);
            if rights == Rights::NoPredicate {
                // The right branch is logically unreachable after false;
                // complete field-use preauthorization still denies it.
                let no = Value::Boolean(false);
                let hidden = [
                    Q0Predicate::Bool(Q0Operand::Literal(
                        Q0Domain {
                            declared: DeclaredType::Boolean,
                            nullable: false,
                        },
                        &no,
                    )),
                    predicate[0],
                    Q0Predicate::And(0, 1),
                ];
                let request =
                    Q0Statement::new(intent, &object, &projection, Some(&hidden), &[], &[])
                        .unwrap();
                assert_eq!(
                    read.query_q0(request, grant(&ledger)).err().unwrap().code(),
                    ErrorCode::Denied
                );
                assert_eq!(ledger.snapshot().unwrap().held(), before);
            }
        }
        old.end().unwrap();
        read.end().unwrap();
        assert_eq!(
            db.close(CloseDeadline::Immediate).unwrap(),
            DrainObservation::Closed
        );
        assert_eq!(authority.usage().unwrap().adopted, 0);
    }
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}

#[test]
fn q0_real_owner_exact_order_pinned_cut_and_independent_charged_attempts() {
    run_case(Rights::All, false);
}
#[test]
fn q0_scan_and_all_main_without_q0_policy_are_denied() {
    run_case(Rights::NoQ0, false);
}
#[test]
fn q0_projection_does_not_imply_predicate_authority() {
    run_case(Rights::NoPredicate, false);
}
#[test]
fn q0_predicate_does_not_imply_primary_order_authority() {
    run_case(Rights::NoOrder, false);
}

#[test]
fn q0_invalid_typed_predicate_precedes_member_resource_refusal() {
    run_case(Rights::All, true);
}
