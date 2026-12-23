//! Private same-process fresh-lease resume reference.
use crate::*;
use core::sync::atomic::AtomicBool;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn resume_original_frontier_and_fresh_receipt() {
    let q = Quantities::ZERO.with(Dimension::WorkUnits, 1000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let stop = AtomicBool::new(false);
    let b = Binding {
        scope: Scope {
            store: [1; 16],
            source: [2; 16],
            subscription: [3; 16],
            process: 1,
            policy_epoch: 1,
            definition: [4; 32],
        },
        lease: 1,
    };
    let state = State::new(
        b,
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
            binding: b,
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
        binding: b,
        id: [1; 32],
        predecessor: 40,
        next: 41,
        bytes: 60,
        authorized: true,
        coverage: true,
    };
    let (delivered, status) = step(state, Event::Deliver(batch), &mut g, &stop).unwrap();
    let Status::Delivered(old) = status else {
        panic!("delivery")
    };
    let (closed, _) = step(
        delivered,
        Event::Terminate {
            binding: b,
            reason: Reason::Close,
        },
        &mut g,
        &stop,
    )
    .unwrap();
    let next = Binding { lease: 2, ..b };
    assert_eq!(
        resume(closed, next, false, true, &mut g, &stop).unwrap(),
        (closed, Status::Gap)
    );
    let (resumed, status) = resume(closed, next, true, true, &mut g, &stop).unwrap();
    assert_eq!((frontier(resumed), status), (40, Status::Resumed));
    assert_eq!(
        resumed.credits(),
        Credits {
            bytes: 0,
            batches: 0
        }
    );
    assert_eq!(
        step(resumed, Event::Ack(old), &mut g, &stop).unwrap(),
        (resumed, Status::Refused)
    );
    let (resumed, _) = step(
        resumed,
        Event::Grant {
            binding: next,
            credit: Credits {
                bytes: 70,
                batches: 1,
            },
        },
        &mut g,
        &stop,
    )
    .unwrap();
    let (_, status) = step(
        resumed,
        Event::Deliver(Batch {
            binding: next,
            ..batch
        }),
        &mut g,
        &stop,
    )
    .unwrap();
    let Status::Delivered(new) = status else {
        panic!("redelivery")
    };
    assert_eq!(new.id, old.id);
    assert_ne!(new, old);
    g.release_checked().unwrap();
}
