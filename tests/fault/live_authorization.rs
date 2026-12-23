#![forbid(unsafe_code)]
// Actual native Q0 result custody/owner-fence controls. The synthetic clock
// is the original Memory provider's clock; no surrogate EnginePort.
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
    FieldValues, G1vWriteRequest, ObjectRef, OwnedCreationSpec, Record, RecordLayout, RowOrValue,
    TypeContext, Value,
};
use samueldb_numeric::BigInt;
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
use samueldb_query::{Q0Intent, Q0ReferenceExecutor, Q0Statement};
use samueldb_registry::{
    Descriptor, LocalScope, Q0ConformanceEvidence, Registry, ReviewedQ0StaticRecord, Role,
    SemanticEvidence,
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

const ID: [u8; 16] = 1_u128.to_be_bytes();
const RELATION: [u8; 16] = 2_u128.to_be_bytes();
fn bound(n: u64) -> Quantities {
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
fn grant(ledger: &ResourceLedger) -> RequestGrant<'_> {
    ledger.admit(Estimate::known(bound(4_000_000))).unwrap()
}
fn object<'p, 'a>(l: &'a ResourceLedger) -> ObjectRef<'p, 'a> {
    ObjectRef::ExactName(CheckedText::from_str("items", &mut grant(l)).unwrap())
}
fn integer(l: &ResourceLedger, n: i64) -> Value<'_> {
    Value::Integer(BigInt::from_i64(n, &mut grant(l)).unwrap())
}
fn provider_bound(n: u64, ticks: u64) -> Quantities {
    bound(n)
        .with(Dimension::NestingDepth, 0)
        .with(Dimension::DurationTicks, ticks)
}
fn assert_42(rows: &[samueldb_resource::ChargedBuffer<'_, Vec<Value<'_>>>]) {
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].as_slice().len(), 1);
    assert!(matches!(&rows[0].as_slice()[0],Value::Integer(n) if n.limbs()==[42]));
}
#[derive(Clone, Copy)]
enum Scenario {
    ReleaseFirst,
    CloseFirst,
    PreparedClose,
    ClockUnavailable,
    PreparedClockUnavailable,
    CancelBeforeExecution,
    CancelBeforeTransfer,
    CancelDuringScan,
    CancelWithUnavailableClock,
    TransferBeforeCancel,
    DropPrepared,
    StaleSuccessor,
    ForeignOwner,
    StaleAfterParentEnd,
}
fn run(scenario: Scenario) {
    let l = ResourceLedger::new(
        bound(1_000_000_000)
            .with(Dimension::NestingDepth, 100_000)
            .with(Dimension::DurationTicks, 1_000_000),
    );
    {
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
        let desc = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
        let phost =
            VolatileHost::qualify(desc, desc, &[samueldb_platform::Capability::VolatileMemory])
                .unwrap();
        let actions = ActionSet::empty()
            .with(Action::OpenVolatile)
            .with(Action::BeginRead)
            .with(Action::BeginWrite)
            .with(Action::CreateRelation)
            .with(Action::Put)
            .with(Action::Scan)
            .with(Action::CommitWrite);
        let fields = [Q0FieldGrant::new(
            ID,
            Q0FieldUses::empty()
                .with(Q0FieldUse::PrimaryOrder)
                .with(Q0FieldUse::Projection),
        )];
        let relations = [Q0RelationGrant::new(RELATION, true, true, &fields)];
        let policy = LocalPolicy::new(ctx, PermissionSet::new(actions, ObjectScope::AllMain))
            .with_q0_fields(Q0FieldPolicy::new(&relations));
        let adapter = Q0Adapter::new(
            VolatileAdapter::new(
                store,
                HostRootIdentity::from_registry_view(&boot),
                policy,
                BoundG1vEncoder::new(phost.memory_provider()),
                AdapterBudget {
                    catalog_capacity: 4,
                    provider_open: provider_bound(100_000, 0),
                    provider_begin: provider_bound(10_000, 100),
                    member_read: provider_bound(100_000, 100),
                    provider_prepare: provider_bound(100_000, 100),
                    page_limit: 1,
                },
            ),
            Q0ReferenceExecutor::new(),
        )
        .with_synthetic_observer(&observer)
        .unwrap();
        let descriptor = Descriptor::local_q0_reference([9; 32], [10; 32], [11; 32], [12; 32]);
        let review = ReviewedQ0StaticRecord::new(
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
        let approved = auth
            .prepare_q0_static(&adapter, descriptor, scope, review)
            .unwrap();
        let binding = auth
            .bind_approved_static(approved, boot.generation())
            .unwrap();
        let view = auth.view().unwrap();
        let context = DatabaseBuilder::validate(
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
            bound(4_000_000),
            8,
            &mut grant(&l),
        )
        .unwrap();
        let port = binding
            .acquire(
                &view,
                context.capabilities().offer(),
                Role::LocalEnginePort,
                scope,
                grant(&l),
            )
            .unwrap();
        let db = open_volatile(context, port, grant(&l)).unwrap();

        let spec_fields =
            [FieldDeclaration::new("id", DeclaredType::Integer, false, true).unwrap()];
        let spec = OwnedCreationSpec::copy_from(
            CreationSpec::Relation {
                name: "items",
                fields: &spec_fields,
            },
            &mut grant(&l),
        )
        .unwrap();
        let mut w = db.begin_write(grant(&l)).unwrap();
        w.write(
            G1vWriteRequest::CreateRelation {
                spec,
                expected_epoch: 0,
            },
            grant(&l),
        )
        .unwrap();
        assert_eq!(w.commit(grant(&l)).unwrap().frontier(), 1);
        w.end_committed().unwrap();
        let id = db
            .identity()
            .project_for_host(&auth.view().unwrap())
            .unwrap();
        let layout_id = LayoutIdentity::projected(
            &id,
            TypeContext::from_effective(db.effective_capabilities()).unwrap(),
            RELATION,
            1,
        )
        .unwrap();
        let specs = [FieldSpec::projected(ID, DeclaredType::Integer, false, true).unwrap()];
        let layout = RecordLayout::validate(&layout_id, &specs, &mut grant(&l)).unwrap();
        let key = integer(&l, 42);
        let mut vals = FieldValues::with_capacity(1, &mut grant(&l)).unwrap();
        vals.push(FieldValue::new(
            FieldRole::projected(&layout_id, ID).unwrap(),
            integer(&l, 42),
        ))
        .unwrap();
        let row = Record::checked(&layout, vals, &key, &mut grant(&l)).unwrap();
        let mut w = db.begin_write(grant(&l)).unwrap();
        w.write(
            G1vWriteRequest::Put {
                object: object(&l),
                key,
                row_or_value: RowOrValue::Row(row),
            },
            grant(&l),
        )
        .unwrap();
        assert_eq!(w.commit(grant(&l)).unwrap().frontier(), 2);
        w.end_committed().unwrap();
        if matches!(scenario, Scenario::CancelDuringScan) {
            // Ensure unfinished physical inventory after one decoded member;
            // page_limit is independently fixed to one for this fixture.
            let key = integer(&l, 43);
            let mut vals = FieldValues::with_capacity(1, &mut grant(&l)).unwrap();
            vals.push(FieldValue::new(
                FieldRole::projected(&layout_id, ID).unwrap(),
                integer(&l, 43),
            ))
            .unwrap();
            let row = Record::checked(&layout, vals, &key, &mut grant(&l)).unwrap();
            let mut writer = db.begin_write(grant(&l)).unwrap();
            writer
                .write(
                    G1vWriteRequest::Put {
                        object: object(&l),
                        key,
                        row_or_value: RowOrValue::Row(row),
                    },
                    grant(&l),
                )
                .unwrap();
            assert_eq!(writer.commit(grant(&l)).unwrap().frontier(), 3);
            writer.end_committed().unwrap();
        }
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
        let object = object(&l);
        let projection = [ID];
        let statement = || {
            Q0Statement::new(
                Q0Intent::from_selector("q0-reference").unwrap(),
                &object,
                &projection,
                None,
                &[],
                &[],
            )
            .unwrap()
        };
        let baseline = l.snapshot().unwrap().held();
        match scenario {
            Scenario::ReleaseFirst => {
                observer.arm_after().unwrap();
                let result = std::thread::scope(|s| {
                    let work = s.spawn(|| read.query_q0(statement(), grant(&l)));
                    let witness = observer.wait_after().unwrap();
                    assert_eq!(
                        (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                        (2, 1)
                    );
                    assert!(witness.child_sequence() > 0 && witness.attempt_sequence() > 0);
                    assert!(!work.is_finished());
                    // Core's transfer is already known; close is ordered after
                    // release, but before the call returns to its caller.
                    assert_eq!(
                        db.close(CloseDeadline::Immediate).unwrap(),
                        DrainObservation::DrainIncomplete
                    );
                    observer.release_after().unwrap();
                    work.join().unwrap().unwrap()
                });
                assert_eq!(result.as_slice().len(), 1);
                assert!(
                    matches!(&result.as_slice()[0].as_slice()[0],Value::Integer(n) if n.limbs()==[42])
                );
                assert_ne!(l.snapshot().unwrap().held(), baseline);
                // Already closed admission must preserve original reader
                // obligation and recipient-owned result.
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
                assert!(
                    matches!(&result.as_slice()[0].as_slice()[0],Value::Integer(n) if n.limbs()==[42])
                );
                let held = l.snapshot().unwrap().held();
                drop(result);
                assert_ne!(l.snapshot().unwrap().held(), held);
            }
            Scenario::CloseFirst => {
                // Close before Q0 entry is an actual public negative control,
                // not a post-scan interlock; the real assembly cannot emit
                // either rows or a completed empty result.
                std::thread::scope(|s| {
                    assert_eq!(
                        s.spawn(|| db.close(CloseDeadline::Immediate).unwrap())
                            .join()
                            .unwrap(),
                        DrainObservation::DrainIncomplete
                    );
                });
                assert!(read.query_q0(statement(), grant(&l)).is_err());
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::PreparedClose => {
                observer.arm_before().unwrap();
                let refused = std::thread::scope(|s| {
                    let work = s.spawn(|| read.query_q0(statement(), grant(&l)));
                    let witness = observer.wait_before().unwrap();
                    assert_eq!(
                        (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                        (2, 1)
                    );
                    assert!(witness.child_sequence() > 0 && witness.attempt_sequence() > 0);
                    assert!(!work.is_finished());
                    assert_ne!(l.snapshot().unwrap().held(), baseline);
                    // Exact successful EOF/drain and staged output exist;
                    // close wins before sole Core logical transfer.
                    assert_eq!(
                        db.close(CloseDeadline::Immediate).unwrap(),
                        DrainObservation::DrainIncomplete
                    );
                    observer.release_before().unwrap();
                    work.join().unwrap().err().unwrap()
                });
                assert_eq!(refused.code(), ErrorCode::Unavailable);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::PreparedClockUnavailable => {
                observer.arm_before().unwrap();
                let refused = std::thread::scope(|s| {
                    let work = s.spawn(|| read.query_q0(statement(), grant(&l)));
                    let witness = observer.wait_before().unwrap();
                    assert_eq!(
                        (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                        (2, 1)
                    );
                    assert!(!work.is_finished());
                    clock.observe(None);
                    observer.release_before().unwrap();
                    work.join().unwrap().err().unwrap()
                });
                assert_eq!(refused.code(), ErrorCode::Unavailable);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                clock.observe(Some(2));
                assert!(read.query_q0(statement(), grant(&l)).is_err());
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::CancelBeforeExecution => {
                let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
                assert_ne!(l.snapshot().unwrap().held(), baseline);
                assert_eq!(
                    cancel.cancel().unwrap(),
                    Q0CancellationObservation::AppliedBeforeTransfer
                );
                assert_eq!(
                    ticket.execute(statement()).err().unwrap().code(),
                    ErrorCode::Cancelled
                );
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                // Cancellation is not parent Read cancellation or admission
                // closure: this independent successor returns the original row.
                let again = read.query_q0(statement(), grant(&l)).unwrap();
                assert_42(again.as_slice());
                drop(again);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::CancelBeforeTransfer => {
                observer.arm_before().unwrap();
                let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
                let refusal = std::thread::scope(|s| {
                    let work = s.spawn(|| ticket.execute(statement()));
                    let witness = observer.wait_before().unwrap();
                    assert_eq!(
                        (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                        (2, 1)
                    );
                    assert!(witness.child_sequence() > 0 && witness.attempt_sequence() > 0);
                    assert!(!work.is_finished());
                    assert_ne!(l.snapshot().unwrap().held(), baseline);
                    // Actual exact original private result is fully prepared
                    // after scan drain; cancel races the sole Core gate.
                    assert_eq!(
                        cancel.cancel().unwrap(),
                        Q0CancellationObservation::AppliedBeforeTransfer
                    );
                    observer.release_before().unwrap();
                    work.join().unwrap().err().unwrap()
                });
                assert_eq!(refusal.code(), ErrorCode::Cancelled);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                let again = read.query_q0(statement(), grant(&l)).unwrap();
                assert_42(again.as_slice());
                drop(again);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::CancelDuringScan => {
                observer.arm_scan().unwrap();
                let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
                let refused = std::thread::scope(|s| {
                    let worker = s.spawn(|| ticket.execute(statement()));
                    let witness = observer.wait_scan().unwrap();
                    assert_eq!(
                        (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                        (3, 1)
                    );
                    assert!(witness.child_sequence() > 0 && witness.attempt_sequence() > 0);
                    assert!(!worker.is_finished());
                    // Exact native member already decoded into private state
                    // while original ObjectData inventory borrow remains live.
                    // Cancel now, before reading the remaining row.
                    assert_ne!(l.snapshot().unwrap().held(), baseline);
                    assert_eq!(
                        cancel.cancel().unwrap(),
                        Q0CancellationObservation::AppliedBeforeTransfer
                    );
                    observer.release_scan().unwrap();
                    worker.join().unwrap().err().unwrap()
                });
                assert_eq!(refused.code(), ErrorCode::Cancelled);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                // Original Read remains valid; independent successor scans
                // both real rows under exactly the old pinned root.
                let again = read.query_q0(statement(), grant(&l)).unwrap();
                assert_eq!(again.as_slice().len(), 2);
                assert!(
                    matches!(&again.as_slice()[0].as_slice()[0],Value::Integer(n) if n.limbs()==[42])
                );
                assert!(
                    matches!(&again.as_slice()[1].as_slice()[0],Value::Integer(n) if n.limbs()==[43])
                );
                drop(again);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::CancelWithUnavailableClock => {
                observer.arm_before().unwrap();
                let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
                let refused = std::thread::scope(|s| {
                    let work = s.spawn(|| ticket.execute(statement()));
                    let witness = observer.wait_before().unwrap();
                    assert_eq!(
                        (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                        (2, 1)
                    );
                    assert!(!work.is_finished());
                    assert_eq!(
                        cancel.cancel().unwrap(),
                        Q0CancellationObservation::AppliedBeforeTransfer
                    );
                    clock.observe(None);
                    observer.release_before().unwrap();
                    work.join().unwrap().err().unwrap()
                });
                // Existing final precedence: current clock availability comes
                // before cancellation reason; never emit result in either case.
                assert_eq!(refused.code(), ErrorCode::Unavailable);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                clock.observe(Some(2));
                assert!(read.query_q0(statement(), grant(&l)).is_err());
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::TransferBeforeCancel => {
                observer.arm_after().unwrap();
                let (ticket, cancel) = read.prepare_q0(grant(&l)).unwrap();
                let result = std::thread::scope(|s| {
                    let work = s.spawn(|| ticket.execute(statement()));
                    let witness = observer.wait_after().unwrap();
                    assert_eq!(
                        (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                        (2, 1)
                    );
                    assert!(!work.is_finished());
                    assert_eq!(
                        cancel.cancel().unwrap(),
                        Q0CancellationObservation::TransferAlreadyWon
                    );
                    observer.release_after().unwrap();
                    work.join().unwrap().unwrap()
                });
                assert_42(result.as_slice());
                let kept = l.snapshot().unwrap().held();
                assert_ne!(kept, baseline);
                let again = read.query_q0(statement(), grant(&l)).unwrap();
                assert_42(again.as_slice());
                drop(again);
                assert_eq!(l.snapshot().unwrap().held(), kept);
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
                assert_42(result.as_slice());
                let held = l.snapshot().unwrap().held();
                drop(result);
                assert_ne!(l.snapshot().unwrap().held(), held);
            }
            Scenario::DropPrepared => {
                // Dropping a prepared, unstarted execution is exact known
                // cleanup. Dropping cancellation authority alone is not cancel.
                let (ticket, stale) = read.prepare_q0(grant(&l)).unwrap();
                drop(ticket);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                assert_eq!(stale.cancel().err().unwrap().code(), ErrorCode::Denied);
                let (ticket, unused) = read.prepare_q0(grant(&l)).unwrap();
                drop(unused);
                let result = ticket.execute(statement()).unwrap();
                assert_42(result.as_slice());
                drop(result);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::StaleSuccessor => {
                // Old unused cancel handle survives its first known result.
                let (ticket, stale) = read.prepare_q0(grant(&l)).unwrap();
                let previous = ticket.execute(statement()).unwrap();
                assert_42(previous.as_slice());
                let kept = l.snapshot().unwrap().held();
                let (next, next_cancel) = read.prepare_q0(grant(&l)).unwrap();
                assert_eq!(stale.cancel().err().unwrap().code(), ErrorCode::Denied);
                let result = next.execute(statement()).unwrap();
                assert_42(result.as_slice());
                drop(next_cancel);
                drop(result);
                assert_eq!(l.snapshot().unwrap().held(), kept);
                drop(previous);
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::StaleAfterParentEnd => {
                let (ticket, stale) = read.prepare_q0(grant(&l)).unwrap();
                let result = ticket.execute(statement()).unwrap();
                assert_42(result.as_slice());
                drop(result);
                read.end().unwrap();
                let resumed = db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
                let resumed_held = l.snapshot().unwrap().held();
                let (ticket2, right2) = resumed.prepare_q0(grant(&l)).unwrap();
                assert_eq!(stale.cancel().err().unwrap().code(), ErrorCode::Denied);
                let result2 = ticket2.execute(statement()).unwrap();
                assert_42(result2.as_slice());
                drop(result2);
                drop(right2);
                assert_eq!(l.snapshot().unwrap().held(), resumed_held);
                resumed.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::ForeignOwner => {
                // Distinct Registry and original host, but the same inert
                // labels and ResourceLedger. A foreign cancel may affect only
                // its bound gate, even as the original DB is fully prepared.
                let mut other_registry = Registry::new(grant(&l), 8).unwrap();
                let mut other_auth = other_registry.bootstrap().unwrap();
                let other_boot = other_auth.view().unwrap();
                let other_context = LocalContext::new(
                    SyntheticPrincipal::from_host_label([8; 16]).unwrap(),
                    scope,
                    Namespace::Main,
                    1,
                );
                let other_clock = SyntheticClock::new(1);
                let other_owner = ProviderOwner::new();
                let other_store = MemoryStore::new(
                    HostRootIdentity::from_registry_view(&other_boot),
                    &other_owner,
                    &other_clock,
                    MemoryCapacity {
                        roots: 8,
                        pins: 8,
                        borrows: 8,
                    },
                )
                .unwrap();
                let other_policy = LocalPolicy::new(
                    other_context,
                    PermissionSet::new(actions, ObjectScope::AllMain),
                )
                .with_q0_fields(Q0FieldPolicy::new(&relations));
                let other_adapter = Q0Adapter::new(
                    VolatileAdapter::new(
                        other_store,
                        HostRootIdentity::from_registry_view(&other_boot),
                        other_policy,
                        BoundG1vEncoder::new(phost.memory_provider()),
                        AdapterBudget {
                            catalog_capacity: 4,
                            provider_open: provider_bound(100_000, 0),
                            provider_begin: provider_bound(10_000, 100),
                            member_read: provider_bound(100_000, 100),
                            provider_prepare: provider_bound(100_000, 100),
                            page_limit: 1,
                        },
                    ),
                    Q0ReferenceExecutor::new(),
                );
                let reviewed = ReviewedQ0StaticRecord::new(
                    &other_adapter,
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
                let approved = other_auth
                    .prepare_q0_static(&other_adapter, descriptor, scope, reviewed)
                    .unwrap();
                let other_bound = other_auth
                    .bind_approved_static(approved, other_boot.generation())
                    .unwrap();
                let other_view = other_auth.view().unwrap();
                let validated = DatabaseBuilder::validate(
                    other_view.project_same_root(),
                    other_context,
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
                    bound(4_000_000),
                    8,
                    &mut grant(&l),
                )
                .unwrap();
                let other_port = other_bound
                    .acquire(
                        &other_view,
                        validated.capabilities().offer(),
                        Role::LocalEnginePort,
                        scope,
                        grant(&l),
                    )
                    .unwrap();
                let other_db = open_volatile(validated, other_port, grant(&l)).unwrap();
                assert_eq!(db.identity().sequence(), other_db.identity().sequence());
                assert!(!db.identity().same_instance(&other_db.identity()));
                // Match inert child ordinal by retiring two prior actual
                // read children, while keeping identities strictly separate.
                for _ in 0..2 {
                    other_db
                        .begin_read(ReadMode::Snapshot, grant(&l))
                        .unwrap()
                        .end()
                        .unwrap();
                }
                let foreign_read = other_db.begin_read(ReadMode::Snapshot, grant(&l)).unwrap();
                let foreign_object =
                    ObjectRef::ExactName(CheckedText::from_str("items", &mut grant(&l)).unwrap());
                let foreign_statement = Q0Statement::new(
                    Q0Intent::from_selector("q0-reference").unwrap(),
                    &foreign_object,
                    &projection,
                    None,
                    &[],
                    &[],
                )
                .unwrap();
                let both_baseline = l.snapshot().unwrap().held();
                let (foreign_ticket, foreign_cancel) = foreign_read.prepare_q0(grant(&l)).unwrap();
                observer.arm_before().unwrap();
                let (original_ticket, original_cancel) = read.prepare_q0(grant(&l)).unwrap();
                let original_result = std::thread::scope(|s| {
                    let worker = s.spawn(|| original_ticket.execute(statement()));
                    let witness = observer.wait_before().unwrap();
                    assert_eq!(
                        (witness.stamp().frontier(), witness.stamp().catalog_epoch()),
                        (2, 1)
                    );
                    assert_eq!(
                        foreign_cancel.cancel().unwrap(),
                        Q0CancellationObservation::AppliedBeforeTransfer
                    );
                    assert_eq!(
                        foreign_ticket
                            .execute(foreign_statement)
                            .err()
                            .unwrap()
                            .code(),
                        ErrorCode::Cancelled
                    );
                    observer.release_before().unwrap();
                    worker.join().unwrap().unwrap()
                });
                drop(original_cancel);
                assert_42(original_result.as_slice());
                drop(original_result);
                assert_eq!(l.snapshot().unwrap().held(), both_baseline);
                foreign_read.end().unwrap();
                assert_eq!(
                    other_db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(other_auth.usage().unwrap().adopted, 0);
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
            Scenario::ClockUnavailable => {
                // Actual original provider clock, not a detached substitute.
                clock.observe(None);
                let refused = read.query_q0(statement(), grant(&l)).err().unwrap();
                assert!(matches!(refused.code(), ErrorCode::Unavailable));
                assert_eq!(l.snapshot().unwrap().held(), baseline);
                // Scope remains fenced; restoring a hardware-like observation
                // cannot un-fence it or convert refusal into ordinary output.
                clock.observe(Some(2));
                assert!(read.query_q0(statement(), grant(&l)).is_err());
                read.end().unwrap();
                assert_eq!(
                    db.close(CloseDeadline::Immediate).unwrap(),
                    DrainObservation::Closed
                );
                assert_eq!(auth.usage().unwrap().adopted, 0);
            }
        }
    }
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn actual_q0_released_value_retains_charge_after_close_and_original_read_end() {
    run(Scenario::ReleaseFirst);
}
#[test]
fn actual_q0_close_first_refuses_new_query_without_result() {
    run(Scenario::CloseFirst);
}
#[test]
fn actual_q0_unavailable_original_clock_fences_query_and_refunds() {
    run(Scenario::ClockUnavailable);
}

#[test]
fn actual_q0_close_wins_after_prepared_scan_drain_before_final_transfer() {
    run(Scenario::PreparedClose);
}
#[test]
fn actual_q0_clock_unavailable_after_prepared_scan_drain_before_final_transfer() {
    run(Scenario::PreparedClockUnavailable);
}

#[test]
fn actual_q0_cancel_before_execution_releases_exact_private_registration() {
    run(Scenario::CancelBeforeExecution);
}
#[test]
fn actual_q0_cancel_after_prepared_drain_wins_before_transfer() {
    run(Scenario::CancelBeforeTransfer);
}
#[test]
fn actual_q0_transfer_wins_before_late_cancel_preserves_recipient_custody() {
    run(Scenario::TransferBeforeCancel);
}
#[test]
fn actual_q0_abandoned_ticket_and_unused_cancel_have_distinct_cleanup() {
    run(Scenario::DropPrepared);
}
#[test]
fn actual_q0_stale_cancel_cannot_retarget_successor_same_read() {
    run(Scenario::StaleSuccessor);
}
#[test]
fn actual_q0_stale_cancel_cannot_retarget_after_parent_end() {
    run(Scenario::StaleAfterParentEnd);
}
#[test]
fn actual_q0_foreign_same_label_cancel_does_not_retarget_bound_owner() {
    run(Scenario::ForeignOwner);
}

#[test]
fn actual_q0_cancel_during_native_member_scan_drains_and_preserves_parent() {
    run(Scenario::CancelDuringScan);
}
#[test]
fn actual_q0_cancel_and_unavailable_clock_preserve_clock_precedence() {
    run(Scenario::CancelWithUnavailableClock);
}
