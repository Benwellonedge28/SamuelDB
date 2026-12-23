//! Independent inert CDC and C1 reference fixtures. No actual delivery or durable authority.
#![forbid(unsafe_code)]
#[cfg(all(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
compile_error!("CDC fixture profiles are independent");
#[cfg(feature = "c1-struct0-reference")]
mod checkpoint_format;
#[cfg(feature = "c1-struct0-reference")]
pub use checkpoint_format::{decode_c1_structural, encode_fixture_c1, C1Cut, C1Record, C1Status};
#[cfg(feature = "cdc-frontier0-reference")]
mod change_feed;
#[cfg(feature = "cdc-frontier0-reference")]
mod change_record;
#[cfg(feature = "cdc-frontier0-reference")]
mod cursor;
#[cfg(feature = "cdc-frontier0-reference")]
mod durable_checkpoint;
#[cfg(feature = "cdc-frontier0-reference")]
mod retention;
#[cfg(feature = "cdc-frontier0-reference")]
pub use change_feed::{project_batch, BatchInput, BatchProjection};
#[cfg(feature = "cdc-frontier0-reference")]
pub use change_record::{
    project_change, Change, ChangeOutcome, ChangeScope, Image, RowChange, Truth,
};
#[cfg(feature = "cdc-frontier0-reference")]
pub use cursor::{AckObservation, CursorDisposition, FixtureCursor, ScanKind, ScanObservation};
#[cfg(feature = "cdc-frontier0-reference")]
pub use durable_checkpoint::{
    classify_slots, SlotCut, SlotDescriptor, SlotDisposition, SlotInput, SlotObservation,
    SlotStatus,
};
#[cfg(feature = "cdc-frontier0-reference")]
pub use retention::{replacement_eligible, retention_floor, Pin, PinOwner, RetentionOutcome};
#[cfg(any(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Slot {
    A,
    B,
}
#[cfg(any(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
impl Slot {
    fn parity(self, generation: u64) -> bool {
        matches!((self, generation % 2), (Self::A, 0) | (Self::B, 1))
    }
}
#[cfg(any(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scope {
    pub store: [u8; 16],
    pub tenant: [u8; 16],
    pub subscription: [u8; 16],
    pub definition: [u8; 32],
    pub base: [u8; 32],
    pub catalog: u64,
    pub policy: u64,
    pub base_position: u64,
}
#[cfg(any(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(any(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(any(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
use samueldb_resource::RequestGrant;
#[cfg(any(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
fn error(code: ErrorCode) -> G1vError {
    G1vError::refusal(
        code,
        match code {
            ErrorCode::Cancelled | ErrorCode::ResourceExhausted => OperationPhase::Admission,
            ErrorCode::Denied => OperationPhase::Scope,
            _ => OperationPhase::Validation,
        },
    )
}
#[cfg(feature = "c1-struct0-reference")]
fn invalid() -> G1vError {
    error(ErrorCode::InvalidValue)
}
#[cfg(any(feature = "cdc-frontier0-reference", feature = "c1-struct0-reference"))]
fn step(g: &mut RequestGrant<'_>, c: &AtomicBool, n: u64) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(error(ErrorCode::Cancelled));
    }
    g.consume_work(n)
}

#[cfg(all(test, feature = "cdc-frontier0-reference"))]
mod frontier_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const S: Scope = Scope {
        store: [1; 16],
        tenant: [2; 16],
        subscription: [3; 16],
        definition: [4; 32],
        base: [5; 32],
        catalog: 7,
        policy: 9,
        base_position: 40,
    };
    const CS: ChangeScope = ChangeScope {
        store: S.store,
        tenant: S.tenant,
        object: [8; 16],
        definition: S.definition,
        policy: S.policy,
        position: 43,
    };
    fn budget() -> Quantities {
        Quantities::ZERO.with(Dimension::WorkUnits, 10000)
    }
    fn row(key: u64, before: Image, after: Image) -> RowChange {
        RowChange {
            key,
            scope: CS,
            committed: true,
            complete: true,
            filter_use: true,
            projection: true,
            before,
            after,
        }
    }
    fn image(value: i64, predicate: Truth) -> Image {
        Image::Present { value, predicate }
    }
    #[test]
    fn complete_batch_and_membership_truth_table() {
        let q = budget();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        for (a, b, out) in [
            (
                Image::Absent,
                image(9, Truth::True),
                ChangeOutcome::Visible(Change::Enter(9)),
            ),
            (
                image(8, Truth::True),
                image(9, Truth::False),
                ChangeOutcome::Visible(Change::Exit(8)),
            ),
            (
                image(7, Truth::True),
                image(7, Truth::True),
                ChangeOutcome::Visible(Change::Update(7, 7)),
            ),
            (
                image(8, Truth::Unknown),
                image(9, Truth::False),
                ChangeOutcome::None,
            ),
            (Image::Missing, Image::Absent, ChangeOutcome::Gap),
        ] {
            assert_eq!(project_change(CS, row(1, a, b), &mut g, &c).unwrap(), out);
        }
        let mut rows = [
            row(1, Image::Absent, Image::Absent),
            row(2, Image::Absent, image(9, Truth::True)),
            row(3, image(7, Truth::True), image(7, Truth::True)),
        ];
        assert_eq!(
            project_batch(
                CS,
                BatchInput {
                    scope: CS,
                    ordered_complete: true,
                    rows: &rows
                },
                1,
                &mut g,
                &c
            )
            .unwrap(),
            BatchProjection::Complete {
                visible: 2,
                nth: Some(Change::Update(7, 7))
            }
        );
        rows[2].after = Image::Missing;
        assert_eq!(
            project_batch(
                CS,
                BatchInput {
                    scope: CS,
                    ordered_complete: true,
                    rows: &rows
                },
                0,
                &mut g,
                &c
            )
            .unwrap(),
            BatchProjection::Gap
        );
        rows[2].projection = false;
        assert_eq!(
            project_batch(
                CS,
                BatchInput {
                    scope: CS,
                    ordered_complete: true,
                    rows: &rows
                },
                0,
                &mut g,
                &c
            )
            .unwrap(),
            BatchProjection::Refused
        );
        let mut tiny = g
            .split(Quantities::ZERO.with(Dimension::WorkUnits, 15))
            .unwrap();
        assert!(project_batch(
            CS,
            BatchInput {
                scope: CS,
                ordered_complete: true,
                rows: &rows
            },
            0,
            &mut tiny,
            &c
        )
        .is_err());
        tiny.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn scan_ack_independent_and_stale_refusal() {
        let q = budget();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let mut cursor = FixtureCursor::new(S, 1, 40).unwrap();
        let scan = |predecessor, position, kind| ScanObservation {
            scope: S,
            lease: 1,
            predecessor,
            position,
            complete_committed: true,
            kind,
            span_complete: true,
        };
        assert_eq!(
            cursor
                .scan(scan(40, 42, ScanKind::Nonmatch), &mut g, &c)
                .unwrap(),
            CursorDisposition::Advanced
        );
        assert_eq!(
            cursor
                .scan(
                    scan(42, 43, ScanKind::Visible { batch: [9; 32] }),
                    &mut g,
                    &c
                )
                .unwrap(),
            CursorDisposition::Advanced
        );
        assert_eq!((cursor.acknowledged(), cursor.scanned()), (40, 43));
        let ack = AckObservation {
            scope: S,
            lease: 1,
            position: 43,
            batch: [9; 32],
            whole_receipt: true,
            span_from: 40,
            span_complete: true,
        };
        assert_eq!(
            cursor
                .acknowledge(AckObservation { lease: 2, ..ack }, &mut g, &c)
                .unwrap(),
            CursorDisposition::Refused
        );
        assert_eq!(
            cursor
                .acknowledge(
                    AckObservation {
                        span_complete: false,
                        ..ack
                    },
                    &mut g,
                    &c
                )
                .unwrap(),
            CursorDisposition::Gap
        );
        assert_eq!(cursor.acknowledged(), 40);
        assert_eq!(
            cursor.acknowledge(ack, &mut g, &c).unwrap(),
            CursorDisposition::Advanced
        );
        assert_eq!(
            cursor.acknowledge(ack, &mut g, &c).unwrap(),
            CursorDisposition::Existing
        );
        assert_eq!(cursor.acknowledged(), 43);
        g.release_checked().unwrap();
    }
    #[test]
    fn independent_backup_pin_survives_expiry() {
        let q = budget();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let a = Pin {
            identity: 1,
            scope: S,
            owner: PinOwner::Cdc,
            floor: 30,
            expiration: Some(2),
            retired_proof: false,
        };
        let b = Pin {
            identity: 2,
            owner: PinOwner::Backup,
            floor: 22,
            ..a
        };
        assert_eq!(
            retention_floor(S, &[a, b], 1, 2, &mut g, &c).unwrap(),
            RetentionOutcome::Floor(22)
        );
        assert!(!replacement_eligible(
            S,
            a,
            Pin {
                identity: 3,
                expiration: None,
                ..a
            },
            false,
            2,
            &mut g,
            &c
        )
        .unwrap());
        assert_eq!(
            retention_floor(S, &[a, b], 3, 2, &mut g, &c).unwrap(),
            RetentionOutcome::Refused
        );
        g.release_checked().unwrap();
    }
    #[test]
    fn conservative_exact_slot_candidate() {
        let q = budget();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let genesis = SlotDescriptor {
            scope: S,
            slot: Slot::A,
            generation: 0,
            status: SlotStatus::Active,
            cut: SlotCut::Base,
            position: 40,
        };
        let present = |descriptor| SlotObservation::Present {
            descriptor,
            custody: true,
            coverage: true,
        };
        let mut input = SlotInput {
            a: present(genesis),
            b: SlotObservation::ProvedAbsent,
            known_acknowledged_generation: 0,
            enrollment: true,
        };
        assert_eq!(
            classify_slots(S, SlotInput { ..input }, &mut g, &c).unwrap(),
            SlotDisposition::Candidate(genesis)
        );
        let a = SlotDescriptor {
            generation: 6,
            ..genesis
        };
        let b = SlotDescriptor {
            generation: 7,
            slot: Slot::B,
            cut: SlotCut::Commit {
                extent: [8; 32],
                writer: [7; 16],
                file: 1,
                ordinal: 2,
                batch: [6; 32],
            },
            position: 44,
            ..genesis
        };
        input.a = present(a);
        input.b = present(b);
        input.known_acknowledged_generation = 7;
        assert_eq!(
            classify_slots(S, SlotInput { ..input }, &mut g, &c).unwrap(),
            SlotDisposition::Candidate(b)
        );
        assert_eq!(
            classify_slots(
                S,
                SlotInput {
                    known_acknowledged_generation: 8,
                    ..input
                },
                &mut g,
                &c
            )
            .unwrap(),
            SlotDisposition::Gap
        );
        assert_eq!(
            classify_slots(
                S,
                SlotInput {
                    b: SlotObservation::Present {
                        descriptor: b,
                        custody: true,
                        coverage: false
                    },
                    ..input
                },
                &mut g,
                &c
            )
            .unwrap(),
            SlotDisposition::Gap
        );
        assert_eq!(
            classify_slots(
                S,
                SlotInput {
                    a: present(SlotDescriptor {
                        status: SlotStatus::Retired,
                        ..a
                    }),
                    ..input
                },
                &mut g,
                &c
            )
            .unwrap(),
            SlotDisposition::Conflict
        );
        assert_eq!(
            classify_slots(
                S,
                SlotInput {
                    b: SlotObservation::ProvedAbsent,
                    known_acknowledged_generation: 6,
                    ..input
                },
                &mut g,
                &c
            )
            .unwrap(),
            SlotDisposition::NeedsEvidence
        );
        g.release_checked().unwrap();
    }
}
