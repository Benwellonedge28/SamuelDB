//! Reusable first-profile volatile transaction coordinator. The provider owns
//! physical root/pin/writer custody; catalog/model/security retain respective
//! typed authority; only the coordinator maps installed physical evidence to
//! a known volatile logical result. No durable retry or raw storage API.
#![forbid(unsafe_code)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod commit;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod durability;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod isolation;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod manager;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod rollback;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod state;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod transaction;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod transaction_id;
#[cfg(feature = "g1-v")]
pub use commit::CommittedVolatile;
#[cfg(feature = "g1-v")]
pub use manager::AdapterBudget;
#[cfg(feature = "g1-v")]
pub use rollback::AbortedVolatile;
#[cfg(feature = "g1-v")]
pub use transaction::VolatileAdapter;
#[cfg(feature = "g1-v")]
pub use transaction_id::TxnCursor;
#[cfg(feature = "g1-v")]
fn denied() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::Denied,
        samueldb_error::OperationPhase::Scope,
    )
}
#[cfg(feature = "g1-v")]
fn unavailable() -> samueldb_error::G1vError {
    samueldb_error::G1vError::unavailable_fence(samueldb_error::OperationPhase::Cleanup)
}
#[cfg(feature = "g1-v")]
fn exhausted() -> samueldb_error::G1vError {
    samueldb_error::G1vError::budget_exceeded(samueldb_error::OperationPhase::Admission)
}
#[cfg(feature = "g1-v")]
fn invalid() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::InvalidValue,
        samueldb_error::OperationPhase::Validation,
    )
}

#[cfg(feature = "q0-read-extension")]
pub use transaction::{
    release_q0_row, release_q0_rows, Q0Adapter, Q0AggregateAdapter, Q0AggregateEvaluator,
    Q0AggregateScanRow, Q0AggregateScanner, Q0Evaluator, Q0GroupedAdapter, Q0GroupedEvaluator,
    Q0GroupedScanRow, Q0GroupedScanner, Q0OrderAdapter, Q0OrderCheckpoint, Q0OrderEvaluator,
    Q0OrderScanRow, Q0OrderScanner, Q0Row, Q0ScanRow, Q0Scanner,
};

#[cfg(feature = "k1-read-extension")]
pub use transaction::{release_k1_point, K1Adapter, K1Evaluator, K1PointBacking};
#[cfg(feature = "join-read-extension")]
pub use transaction::{Q0JoinAdapter, Q0JoinEvaluator, Q0JoinScanRow, Q0JoinScanner};

#[cfg(all(feature = "tx-plan-v1", feature = "g1-v"))]
compile_error!("Select tx-plan-v1 independently of operational transaction profiles");

/// Pure synthetic plans, disjoint from any operational authority.
#[cfg(feature = "tx-plan-v1")]
pub mod deadlock;
#[cfg(feature = "tx-plan-v1")]
pub mod job_receipts;
#[cfg(feature = "tx-plan-v1")]
pub mod savepoint;
#[cfg(feature = "tx-plan-v1")]
fn plan_invalid() -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(
        samueldb_error::ErrorCode::InvalidValue,
        samueldb_error::OperationPhase::Validation,
    )
}
#[cfg(feature = "tx-plan-v1")]
fn plan_exhausted() -> samueldb_error::G1vError {
    samueldb_error::G1vError::budget_exceeded(samueldb_error::OperationPhase::Admission)
}
#[cfg(feature = "tx-plan-v1")]
fn plan_len(n: usize) -> samueldb_error::Result<u64> {
    u64::try_from(n).map_err(|_| plan_exhausted())
}

#[cfg(feature = "tx-plan-v1")]
fn plan_check(cancel: &core::sync::atomic::AtomicBool) -> samueldb_error::Result<()> {
    if cancel.load(core::sync::atomic::Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    Ok(())
}
#[cfg(feature = "tx-plan-v1")]
fn plan_step(
    cancel: &core::sync::atomic::AtomicBool,
    g: &mut samueldb_resource::RequestGrant<'_>,
) -> samueldb_error::Result<()> {
    plan_check(cancel)?;
    g.consume_work(1)
}

#[cfg(all(test, feature = "tx-plan-v1"))]
mod plan_tests {
    use super::{deadlock as d, job_receipts as j, savepoint as s};
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    fn id(n: u8) -> [u8; 16] {
        [n; 16]
    }
    fn budget(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::WorkUnits, work)
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
    }
    fn grant(l: &ResourceLedger, work: u64) -> RequestGrant<'_> {
        l.admit(Estimate::known(budget(work))).unwrap()
    }
    #[test]
    fn tp02_cycle_selection_and_incomplete_refusal() {
        let l = ResourceLedger::new(budget(100000));
        let mut v = [
            d::Vertex {
                id: id(1),
                priority: 0,
                ordinal: 9,
                eligibility: d::Eligibility::Predecision,
            },
            d::Vertex {
                id: id(2),
                priority: 0,
                ordinal: 10,
                eligibility: d::Eligibility::Predecision,
            },
            d::Vertex {
                id: id(3),
                priority: -1,
                ordinal: 99,
                eligibility: d::Eligibility::Predecision,
            },
            d::Vertex {
                id: id(4),
                priority: -1,
                ordinal: 100,
                eligibility: d::Eligibility::Predecision,
            },
        ];
        let edges = [
            d::Edge {
                from: 0,
                to: 1,
                nonce: id(1),
                generation: id(9),
            },
            d::Edge {
                from: 1,
                to: 0,
                nonce: id(2),
                generation: id(9),
            },
            d::Edge {
                from: 2,
                to: 3,
                nonce: id(3),
                generation: id(9),
            },
        ];
        fn graph<'v>(vertices: &'v [d::Vertex], edges: &'v [d::Edge]) -> d::Graph<'v> {
            d::Graph {
                source: id(7),
                generation: id(9),
                vertices,
                edges,
                complete: true,
            }
        }

        for (eligibility, expected) in [
            (d::Eligibility::Predecision, id(2)),
            (d::Eligibility::Protected, id(1)),
        ] {
            v[1].eligibility = eligibility;
            let mut g = grant(&l, 1000);
            let d::Decision::Proposal(p) = d::plan(
                graph(&v, &edges),
                &core::sync::atomic::AtomicBool::new(false),
                &mut g,
            )
            .unwrap() else {
                panic!("no candidate")
            };
            assert_eq!(p.id(), expected);
            assert_eq!(p.witness_reverse().len(), 2);
            p.release_checked().unwrap();
            g.release_checked().unwrap();
        }
        v[0].eligibility = d::Eligibility::Uncertain;
        let mut g = grant(&l, 1000);
        assert!(matches!(
            d::plan(
                graph(&v, &edges),
                &core::sync::atomic::AtomicBool::new(false),
                &mut g
            )
            .unwrap(),
            d::Decision::NoSafeVictim
        ));
        g.release_checked().unwrap();
        let mut g = grant(&l, 1);
        assert!(d::plan(
            graph(&v, &edges),
            &core::sync::atomic::AtomicBool::new(false),
            &mut g
        )
        .is_err());
        g.release_checked().unwrap();
    }
    #[test]
    fn tp03_exact_prefix_and_conflict() {
        let l = ResourceLedger::new(budget(100000));
        let job = j::Job {
            id: id(8),
            generation: id(9),
        };
        let units = core::array::from_fn::<_, 4, _>(|i| j::Unit {
            id: id((i + 1) as u8),
            original_operation: id((i + 1) as u8),
            coordinate: id(6),
            digest: [7; 32],
            extent: 2,
        });
        let obs = |i: usize| j::Observation {
            job,
            unit: units[i],
            operation: id((i + 1) as u8),
            status: j::Status::Confirmed,
        };
        let mut receipts = [obs(2), obs(0), obs(3), obs(2), obs(1), obs(1)];
        receipts[5].status = j::Status::Refused;
        for (n, p) in [(1, 0), (2, 1), (3, 1), (4, 1), (5, 4)] {
            let mut g = grant(&l, 1000);
            let out = j::reconcile(
                job,
                &units,
                &receipts[..n],
                true,
                true,
                &core::sync::atomic::AtomicBool::new(false),
                &mut g,
            )
            .unwrap();
            assert_eq!(out.prefix, p);
            assert_eq!(out.complete, n == 5);
            g.release_checked().unwrap();
        }
        let mut g = grant(&l, 1000);
        let out = j::reconcile(
            job,
            &units,
            &receipts,
            true,
            true,
            &core::sync::atomic::AtomicBool::new(false),
            &mut g,
        )
        .unwrap();
        assert!(out.conflict && !out.complete);
        assert_eq!(out.prefix, 1);
        let mut foreign = receipts[0];
        foreign.operation = id(42);
        assert!(j::reconcile(
            job,
            &units,
            &[foreign],
            true,
            true,
            &core::sync::atomic::AtomicBool::new(false),
            &mut g
        )
        .is_err());
        foreign.operation = foreign.unit.original_operation;
        let mut altered = foreign;
        altered.unit.original_operation = id(42);
        altered.operation = id(42);
        assert!(j::reconcile(
            job,
            &units,
            &[altered],
            true,
            true,
            &core::sync::atomic::AtomicBool::new(false),
            &mut g
        )
        .is_err());
        receipts[4].job.generation = id(7);
        assert!(j::reconcile(
            job,
            &units,
            &receipts,
            true,
            true,
            &core::sync::atomic::AtomicBool::new(false),
            &mut g
        )
        .is_err());
    }
    #[test]
    fn tp04_rollback_retains_read_and_checks_borrowers() {
        let l = ResourceLedger::new(budget(100000));
        let edits = [
            s::Edit {
                seq: 1,
                key: id(1),
                token: id(3),
            },
            s::Edit {
                seq: 2,
                key: id(2),
                token: id(4),
            },
        ];
        let m = s::Marker {
            root: id(7),
            id: 1,
            frontier: 1,
        };
        let markers = [m];
        let deps = [s::Dependency { observation: id(9) }];
        let root = s::Root {
            incarnation: id(7),
            live: true,
            sealed: false,
            mutation_sequence: 2,
            last_marker: 1,
            edits: &edits,
            markers: &markers,
            dependencies: &deps,
        };
        for complete in [false, true] {
            let mut g = grant(&l, 1000);
            let p = s::plan(
                root,
                s::Action::RollbackTo(m),
                s::Borrowers {
                    root: root.incarnation,
                    mutation_sequence: root.mutation_sequence,
                    complete,
                    live_tokens: &[],
                },
                &core::sync::atomic::AtomicBool::new(false),
                &mut g,
            )
            .unwrap();
            assert_eq!(p.edits(), &edits[..1]);
            assert_eq!(p.markers(), &[m]);
            assert_eq!(p.dependencies(), &deps);
            assert_eq!(p.unreachable().len(), usize::from(complete));
            let repeated = s::Root {
                edits: p.edits(),
                markers: p.markers(),
                dependencies: p.dependencies(),
                ..root
            };
            let q = s::plan(
                repeated,
                s::Action::RollbackTo(m),
                s::Borrowers {
                    root: root.incarnation,
                    mutation_sequence: root.mutation_sequence,
                    complete: true,
                    live_tokens: &[],
                },
                &core::sync::atomic::AtomicBool::new(false),
                &mut g,
            )
            .unwrap();
            assert!(q.unreachable().is_empty());
            q.release_checked().unwrap();
            p.release_checked().unwrap();
            g.release_checked().unwrap();
        }
        let mut g = grant(&l, 1000);
        let p = s::plan(
            root,
            s::Action::Release(m),
            s::Borrowers {
                root: root.incarnation,
                mutation_sequence: root.mutation_sequence,
                complete: true,
                live_tokens: &[],
            },
            &core::sync::atomic::AtomicBool::new(false),
            &mut g,
        )
        .unwrap();
        assert_eq!(p.edits(), &edits);
        assert!(p.markers().is_empty());
        assert!(s::plan(
            s::Root {
                markers: p.markers(),
                ..root
            },
            s::Action::RollbackTo(m),
            s::Borrowers {
                root: root.incarnation,
                mutation_sequence: root.mutation_sequence,
                complete: true,
                live_tokens: &[]
            },
            &core::sync::atomic::AtomicBool::new(false),
            &mut g
        )
        .is_err());
        p.release_checked().unwrap();
    }

    #[test]
    fn cancelled_plans_never_return_success() {
        let l = ResourceLedger::new(budget(100000));
        let prior = l.snapshot().unwrap().held();
        let mut g = grant(&l, 1000);
        let cancelled = core::sync::atomic::AtomicBool::new(true);
        let graph = d::Graph {
            source: id(1),
            generation: id(2),
            vertices: &[],
            edges: &[],
            complete: true,
        };
        let job = j::Job {
            id: id(1),
            generation: id(2),
        };
        let root = s::Root {
            incarnation: id(1),
            live: true,
            sealed: false,
            mutation_sequence: 0,
            last_marker: 0,
            edits: &[],
            markers: &[],
            dependencies: &[],
        };
        assert!(
            matches!(d::plan(graph,&cancelled,&mut g),Err(e) if e.code()==samueldb_error::ErrorCode::Cancelled)
        );
        assert!(
            matches!(j::reconcile(job,&[],&[],true,true,&cancelled,&mut g),Err(e) if e.code()==samueldb_error::ErrorCode::Cancelled)
        );
        assert!(
            matches!(s::plan(root,s::Action::Save,s::Borrowers{root:id(1),mutation_sequence:0,complete:true,live_tokens:&[]},&cancelled,&mut g),Err(e) if e.code()==samueldb_error::ErrorCode::Cancelled)
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), prior);
    }
}

#[cfg(feature = "d1c-id1")]
mod closed_scope;
#[cfg(feature = "d1c-id1")]
mod retry;
#[cfg(all(feature = "d1c-id1", any(feature = "g1-v", feature = "tx-plan-v1")))]
compile_error!("Select d1c-id1 independently of volatile and synthetic transaction-plan modes");
#[cfg(feature = "d1c-id1")]
pub use manager::Id1AllocationCandidate;
#[cfg(feature = "d1c-id1")]
pub use retry::{
    PreparedReservation, PreparedRowTerminal, PreparedTerminal, ReplayBinding, ReplayEntry,
    ReplayKey, ReplayLookup, ReplayState, ReservationCandidateProgress, ReservationLocation,
    RowOutcomeLedger, RowReplayBinding, TerminalCandidate, TerminalCandidateProgress, WindowFence,
};
#[cfg(feature = "private-staging-settlement-fixture")]
pub use state::PrivateImportSettlementDisposition;
#[cfg(feature = "private-staging-successor-fixture")]
pub use state::PrivateNextStageIntent;
#[cfg(feature = "d1c-id1")]
pub use state::{
    PlannedPrivateImportOperation, PreparedPrivateImportPlan, PrivateCreateTerminal,
    PrivateImportStage, ProspectivePrivateImportImage, RecoveredImportStageCandidate,
    RecoveredStateCandidate, RecoveredStateSource,
};
#[cfg(feature = "private-staging-dispatch-fixture")]
pub use state::{PreparedPrivateNextExtent, PrivateStageReplayCandidate};
#[cfg(feature = "private-staging-settlement-fixture")]
pub use transaction::PrivateOriginalLogicalDrain;
#[cfg(feature = "d1c-id1")]
pub use transaction::{
    DurableCreateStage, LocalCreateCoordinator, LocalCreateProgress, LocalPointResult,
    LocalRowCoordinator, LocalScanResult, LocalScanRow, LocalWalTarget,
};
#[cfg(feature = "d1c-id1")]
pub use transaction_id::ReplayTxId;
#[cfg(feature = "d1c-id1")]
fn replay_error(code: samueldb_error::ErrorCode) -> samueldb_error::G1vError {
    samueldb_error::G1vError::refusal(code, samueldb_error::OperationPhase::Validation)
}
#[cfg(feature = "d1c-id1")]
fn replay_corrupt() -> samueldb_error::G1vError {
    replay_error(samueldb_error::ErrorCode::Corrupt)
}
#[cfg(feature = "d1c-id1")]
fn replay_denied() -> samueldb_error::G1vError {
    replay_error(samueldb_error::ErrorCode::Denied)
}
#[cfg(feature = "d1c-id1")]
fn replay_exhausted() -> samueldb_error::G1vError {
    samueldb_error::G1vError::budget_exceeded(samueldb_error::OperationPhase::Admission)
}
#[cfg(feature = "d1c-id1")]
pub use durability::{assess_reservation_stage, assess_terminal_stage, DurableStageAssessment};

#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub use state::{PrivateImportDisposition, RetainedPrivateImportPlan};

#[cfg(feature = "private-staging-next-owner-fixture")]
pub use state::RetargetedPrivateImportIntent;

#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub use state::{PrivateFollowingDispatchExtent, PrivateFollowingStageReplayCandidate};
