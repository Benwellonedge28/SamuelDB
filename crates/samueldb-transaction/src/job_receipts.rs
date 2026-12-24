//! Reconcile inert exact job receipts, not a durable record or retry authority.
use crate::{plan_check, plan_exhausted, plan_invalid, plan_len, plan_step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub type Id = [u8; 16];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Job {
    pub id: Id,
    pub generation: Id,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Unit {
    pub id: Id,
    pub original_operation: Id,
    pub coordinate: Id,
    pub digest: [u8; 32],
    pub extent: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Confirmed,
    Unknown,
    Refused,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub job: Job,
    pub unit: Unit,
    pub operation: Id,
    pub status: Status,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Progress {
    pub prefix: u64,
    pub complete: bool,
    pub conflict: bool,
}

#[derive(Clone, Copy)]
struct Slot {
    prior: Option<Observation>,
    conflict: bool,
}

pub fn reconcile(
    job: Job,
    expected: &[Unit],
    observations: &[Observation],
    inventory_closed: bool,
    observations_closed: bool,
    cancel: &AtomicBool,
    g: &mut RequestGrant<'_>,
) -> Result<Progress> {
    plan_check(cancel)?;
    if job.id == [0; 16] || job.generation == [0; 16] {
        return Err(plan_invalid());
    }
    let mut slots = g.try_retained_vector::<Slot>(plan_len(expected.len())?)?;
    for (i, u) in expected.iter().enumerate() {
        plan_step(cancel, g)?;
        if u.id == [0; 16] || u.original_operation == [0; 16] {
            return Err(plan_invalid());
        }
        for earlier in &expected[..i] {
            plan_step(cancel, g)?;
            if earlier.id == u.id {
                return Err(plan_invalid());
            }
        }
        slots
            .try_push_owned(Slot {
                prior: None,
                conflict: false,
            })
            .map_err(|_| plan_exhausted())?;
    }
    let mut conflict = false;
    for o in observations {
        plan_step(cancel, g)?;
        if o.job != job || o.operation == [0; 16] {
            return Err(plan_invalid());
        }
        let mut found = None;
        for (i, u) in expected.iter().enumerate() {
            plan_step(cancel, g)?;
            if u.id == o.unit.id {
                if *u != o.unit || u.original_operation != o.operation {
                    return Err(plan_invalid());
                }
                found = Some(i);
                break;
            }
        }
        let i = found.ok_or_else(plan_invalid)?;
        let slot = &mut slots.as_mut_slice()[i];
        match slot.prior {
            None => slot.prior = Some(*o),
            Some(old) if old == *o => {}
            Some(_) => {
                slot.conflict = true;
                conflict = true;
            }
        }
    }
    let mut prefix = 0u64;
    for slot in slots.as_slice() {
        plan_step(cancel, g)?;
        if slot.conflict || !slot.prior.is_some_and(|o| o.status == Status::Confirmed) {
            break;
        }
        prefix = prefix.checked_add(1).ok_or_else(plan_exhausted)?;
    }
    slots.release_checked()?;
    plan_check(cancel)?;
    Ok(Progress {
        prefix,
        complete: prefix == plan_len(expected.len())?
            && !conflict
            && inventory_closed
            && observations_closed,
        conflict,
    })
}
