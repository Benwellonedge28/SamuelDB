//! Private local synthetic delivery/ACK checks.
use crate::*;
use core::sync::atomic::AtomicBool;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
pub(crate) fn b() -> Binding {
    Binding {
        scope: Scope {
            store: [1; 16],
            source: [2; 16],
            subscription: [3; 16],
            process: 1,
            policy_epoch: 1,
            definition: [4; 32],
        },
        lease: 1,
    }
}
#[test]
fn exact_credit_ack_and_terminal() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 1000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let stop = AtomicBool::new(false);
    let state = State::new(
        b(),
        Credits {
            bytes: 100,
            batches: 2,
        },
        40,
        &mut g,
        &stop,
    )
    .unwrap();
    let (state, _) = step(
        state,
        Event::Grant {
            binding: b(),
            credit: Credits {
                bytes: 70,
                batches: 1,
            },
        },
        &mut g,
        &stop,
    )
    .unwrap();
    let batch = Batch {
        binding: b(),
        id: [1; 32],
        predecessor: 40,
        next: 41,
        bytes: 71,
        authorized: true,
        coverage: true,
    };
    assert_eq!(
        step(state, Event::Deliver(batch), &mut g, &stop).unwrap(),
        (state, Status::Pause)
    );
    let (delivered, status) = step(
        state,
        Event::Deliver(Batch { bytes: 60, ..batch }),
        &mut g,
        &stop,
    )
    .unwrap();
    let Status::Delivered(r) = status else {
        panic!("delivery")
    };
    assert_eq!(
        delivered.credits(),
        Credits {
            bytes: 10,
            batches: 0
        }
    );
    let (acked, status) = step(delivered, Event::Ack(r), &mut g, &stop).unwrap();
    assert_eq!((frontier(acked), status), (41, Status::Acknowledged));
    assert_eq!(acked.credits(), delivered.credits());
    assert_eq!(
        step(acked, Event::Ack(r), &mut g, &stop).unwrap(),
        (acked, Status::Existing)
    );
    assert_eq!(
        step(
            acked,
            Event::Grant {
                binding: b(),
                credit: Credits {
                    bytes: u64::MAX,
                    batches: 1
                }
            },
            &mut g,
            &stop
        )
        .unwrap(),
        (acked, Status::Exhausted)
    );
    let (closed, status) = step(
        delivered,
        Event::Terminate {
            binding: b(),
            reason: Reason::Cancel,
        },
        &mut g,
        &stop,
    )
    .unwrap();
    assert_eq!(
        status,
        Status::Closed {
            release: Some(r),
            reason: Reason::Cancel
        }
    );
    assert_eq!(frontier(closed), 40);
    assert_eq!(
        step(
            closed,
            Event::Terminate {
                binding: b(),
                reason: Reason::End
            },
            &mut g,
            &stop
        )
        .unwrap(),
        (closed, Status::Refused)
    );
    g.release_checked().unwrap();
}
