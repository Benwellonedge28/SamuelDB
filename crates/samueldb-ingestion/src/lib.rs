//! Scoped synthetic ingestion/opaque media proposals, default inert.
#![forbid(unsafe_code)]
#[cfg(feature = "ingest-v1")]
mod bulk;
#[cfg(feature = "ingest-v1")]
mod import;
#[cfg(feature = "ingest-v1")]
mod media_extract_job;
#[cfg(feature = "ingest-v1")]
mod media_stage;
#[cfg(feature = "ingest-v1")]
mod pipeline;
#[cfg(feature = "ingest-v1")]
mod source;
#[cfg(feature = "ingest-v1")]
mod validation;
#[cfg(feature = "ingest-v1")]
pub use bulk::{plan_batches, reconcile_progress, Batch, BatchPlan, BatchReceipt};
#[cfg(feature = "ingest-v1")]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "ingest-v1")]
pub use import::{prepare_import, ImportCandidate, ImportContext};
#[cfg(feature = "ingest-v1")]
pub use media_extract_job::{admit_job, Job, JobIdentity, JobState, ResultObservation};
#[cfg(feature = "ingest-v1")]
pub use media_stage::{stage_media, MediaPart, StagedMedia};
#[cfg(feature = "ingest-v1")]
pub use pipeline::{parse_rows, ParsedRows, Row};
#[cfg(feature = "ingest-v1")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "ingest-v1")]
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[cfg(feature = "ingest-v1")]
pub use source::{seal_source, Source, SourceIdentity, SourceMode};
#[cfg(feature = "ingest-v1")]
fn error(code: ErrorCode) -> G1vError {
    G1vError::refusal(
        code,
        match code {
            ErrorCode::ResourceExhausted | ErrorCode::Cancelled => OperationPhase::Admission,
            ErrorCode::Denied => OperationPhase::Scope,
            _ => OperationPhase::Validation,
        },
    )
}
#[cfg(feature = "ingest-v1")]
fn invalid() -> G1vError {
    error(ErrorCode::InvalidValue)
}
#[cfg(feature = "ingest-v1")]
fn shortage() -> G1vError {
    error(ErrorCode::ResourceExhausted)
}
#[cfg(feature = "ingest-v1")]
fn unavailable() -> G1vError {
    error(ErrorCode::Unavailable)
}
#[cfg(feature = "ingest-v1")]
fn n(v: usize) -> Result<u64> {
    u64::try_from(v).map_err(|_| shortage())
}
#[cfg(feature = "ingest-v1")]
fn step(g: &mut RequestGrant<'_>, c: &AtomicBool, units: u64) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(error(ErrorCode::Cancelled));
    }
    g.consume_work(units)
}
#[cfg(feature = "ingest-v1")]
fn push<T>(b: &mut ChargedBuffer<'_, Vec<T>>, v: T) -> Result<()> {
    b.try_push_owned(v).map_err(|_| shortage())
}

#[cfg(all(test, feature = "ingest-v1"))]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const S: SourceIdentity = SourceIdentity {
        capture: [1; 16],
        generation: 1,
    };
    fn budget(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 100_000)
            .with(Dimension::RetainedBytes, 100_000)
            .with(Dimension::InputBytes, 100_000)
            .with(Dimension::WorkUnits, work)
    }
    #[test]
    fn canonical_rows_batch_and_import_exact() {
        let q = budget(100_000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let bytes =
            b"1\tNULL\n2\t0\n3\t-170141183460469231731687303715884105728\n4\t9\n5\t5\n6\t6\n7\t7\n";
        let source = seal_source(
            S,
            SourceMode::RowsTsvV1,
            bytes.len() as u64,
            bytes,
            &mut g,
            &c,
        )
        .unwrap();
        assert!(parse_rows(&source, SourceIdentity { generation: 2, ..S }, &mut g, &c).is_err());
        let parsed = parse_rows(&source, S, &mut g, &c).unwrap();
        assert_eq!(parsed.rows()[0].value, None);
        assert_eq!(parsed.rows()[1].value, Some(0));
        assert_eq!(parsed.rows()[2].value, Some(i128::MIN));
        let plan = plan_batches(&parsed, [5; 16], 3, &mut g, &c).unwrap();
        assert_eq!(
            plan.batches()
                .iter()
                .map(|x| (x.start, x.end))
                .collect::<Vec<_>>(),
            [(0, 3), (3, 6), (6, 7)]
        );
        let receipt = BatchReceipt {
            source: S,
            plan_id: [5; 16],
            batch: plan.batches()[0],
            digest: [2; 32],
            coordinate: 1,
        };
        assert_eq!(
            reconcile_progress(&plan, &[receipt], &[receipt], &mut g, &c).unwrap(),
            3
        );
        assert!(reconcile_progress(
            &plan,
            &[receipt],
            &[BatchReceipt {
                coordinate: 2,
                ..receipt
            }],
            &mut g,
            &c
        )
        .is_err());
        plan.release_checked().unwrap();
        let ctx = ImportContext {
            source: S,
            target: [2; 16],
            target_generation: 1,
            plan_id: [6; 16],
            nullable_i128: true,
            mapped_fields: 1,
            admitted: true,
        };
        let candidate = prepare_import(&parsed, ctx, ctx, 3, &mut g, &c).unwrap();
        assert_eq!(candidate.rows(), parsed.rows());
        candidate.release_checked().unwrap();
        assert!(prepare_import(
            &parsed,
            ctx,
            ImportContext {
                target_generation: 2,
                ..ctx
            },
            3,
            &mut g,
            &c
        )
        .is_err());
        assert!(plan_batches(&parsed, [5; 16], 0, &mut g, &c).is_err());
        parsed.release_checked().unwrap();
        source.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn malformed_rows_no_partial_and_cancellation_cleanup() {
        let q = budget(100_000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        for bytes in [
            b"1\t+1\n".as_slice(),
            b"1\t-0\n",
            b"1\t01\n",
            b"1\t170141183460469231731687303715884105728\n",
            b"1\t0",
            b"0\t0\n",
            b"1\t0\r\n",
            b"1\t0\n1\t1\n",
        ] {
            let s = seal_source(
                S,
                SourceMode::RowsTsvV1,
                bytes.len() as u64,
                bytes,
                &mut g,
                &c,
            )
            .unwrap();
            assert!(parse_rows(&s, S, &mut g, &c).is_err());
            s.release_checked().unwrap();
        }
        let s = seal_source(S, SourceMode::RowsTsvV1, 8, b"1\t0\n2\t0\n", &mut g, &c).unwrap();
        let mut tiny = g
            .split(
                Quantities::ZERO
                    .with(Dimension::WorkUnits, 17)
                    .with(Dimension::MemoryBytes, 1000)
                    .with(Dimension::RetainedBytes, 1000),
            )
            .unwrap();
        assert!(parse_rows(&s, S, &mut tiny, &c).is_err());
        tiny.release_checked().unwrap();
        c.store(true, Ordering::Release);
        assert!(parse_rows(&s, S, &mut g, &c).is_err());
        c.store(false, Ordering::Release);
        s.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn empty_closed_rows_and_extent_mismatch() {
        let q = budget(10_000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        assert!(seal_source(S, SourceMode::RowsTsvV1, 1, &[], &mut g, &c).is_err());
        assert!(seal_source(S, SourceMode::Unsupported, 0, &[], &mut g, &c).is_err());
        let s = seal_source(S, SourceMode::RowsTsvV1, 0, &[], &mut g, &c).unwrap();
        let rows = parse_rows(&s, S, &mut g, &c).unwrap();
        let batches = plan_batches(&rows, [3; 16], 5, &mut g, &c).unwrap();
        assert!(batches.batches().is_empty());
        batches.release_checked().unwrap();
        rows.release_checked().unwrap();
        s.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_opaque_parts_and_empty() {
        let q = budget(10_000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let s = seal_source(
            S,
            SourceMode::OpaqueMediaV1,
            5,
            &[1, 2, 3, 4, 5],
            &mut g,
            &c,
        )
        .unwrap();
        let parts = [
            MediaPart {
                start: 0,
                length: 2,
                bytes: &s.bytes()[..2],
            },
            MediaPart {
                start: 2,
                length: 3,
                bytes: &s.bytes()[2..],
            },
        ];
        let staged = stage_media(&s, S, 5, &parts, &mut g, &c).unwrap();
        assert_eq!(staged.bytes(), &[1, 2, 3, 4, 5]);
        staged.release_checked().unwrap();
        assert!(stage_media(&s, S, 5, &parts[..1], &mut g, &c).is_err());
        assert!(stage_media(
            &s,
            S,
            5,
            &[
                MediaPart {
                    bytes: &[1, 2],
                    ..parts[0]
                },
                parts[1]
            ],
            &mut g,
            &c
        )
        .is_err());
        assert!(stage_media(
            &s,
            S,
            5,
            &[
                parts[0],
                MediaPart {
                    start: 1,
                    ..parts[1]
                }
            ],
            &mut g,
            &c
        )
        .is_err());
        s.release_checked().unwrap();
        let empty = seal_source(S, SourceMode::OpaqueMediaV1, 0, &[], &mut g, &c).unwrap();
        stage_media(&empty, S, 0, &[], &mut g, &c)
            .unwrap()
            .release_checked()
            .unwrap();
        empty.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_job_original_lease_and_no_reissue() {
        let q = budget(1000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let id = JobIdentity {
            job: [1; 16],
            source: S,
            processor: [3; 16],
            lease: 1,
            operation: [4; 16],
        };
        let next = JobIdentity { lease: 2, ..id };
        let working = admit_job(id, id, true).unwrap().working(id).unwrap();
        let obs = || ResultObservation {
            identity: id,
            result: [5; 16],
            metadata: b"result",
            expected_extent: 6,
            independent_admission: true,
            complete: true,
        };
        let completed = working.complete(obs(), &mut g, &c).unwrap();
        assert_eq!(completed.complete(obs(), &mut g, &c).unwrap(), completed);
        let successor = working.propose_later_lease(id, next, true).unwrap();
        assert_eq!(successor.state(), JobState::Unknown);
        assert!(successor.working(next).is_err());
        assert!(successor.complete(obs(), &mut g, &c).is_err());
        assert!(successor
            .complete(
                ResultObservation {
                    identity: next,
                    ..obs()
                },
                &mut g,
                &c
            )
            .is_err());
        let completed = successor
            .reconcile_original(next, obs(), &mut g, &c)
            .unwrap();
        assert!(completed
            .reconcile_original(
                next,
                ResultObservation {
                    result: [6; 16],
                    ..obs()
                },
                &mut g,
                &c
            )
            .is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
