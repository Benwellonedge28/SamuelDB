//! Inert two-slot descriptor candidate; never publication/slot authority.
use crate::{step, AtomicBool, RequestGrant, Result, Scope, Slot};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotStatus {
    Active,
    Retired,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotCut {
    Base,
    Commit {
        extent: [u8; 32],
        writer: [u8; 16],
        file: u64,
        ordinal: u64,
        batch: [u8; 32],
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SlotDescriptor {
    pub scope: Scope,
    pub slot: Slot,
    pub generation: u64,
    pub status: SlotStatus,
    pub cut: SlotCut,
    pub position: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
// Deliberately fixed inert stack record; boxing would add forbidden allocation.
#[allow(clippy::large_enum_variant)]
pub enum SlotObservation {
    ProvedAbsent,
    Unknown,
    Invalid,
    Present {
        descriptor: SlotDescriptor,
        custody: bool,
        coverage: bool,
    },
}
#[derive(Clone, Copy)]
pub struct SlotInput {
    pub a: SlotObservation,
    pub b: SlotObservation,
    pub known_acknowledged_generation: u64,
    pub enrollment: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
// Fixed copied output retains complete descriptor without allocation.
#[allow(clippy::large_enum_variant)]
pub enum SlotDisposition {
    Candidate(SlotDescriptor),
    NeedsEvidence,
    Gap,
    Conflict,
}
fn valid(d: SlotDescriptor, slot: Slot, scope: Scope) -> bool {
    d.scope == scope
        && d.slot == slot
        && d.slot.parity(d.generation)
        && match d.cut {
            SlotCut::Base => d.position == scope.base_position,
            SlotCut::Commit { extent, .. } => extent != [0; 32],
        }
        && (d.generation != 0 || d.status == SlotStatus::Active && d.cut == SlotCut::Base)
}
pub fn classify_slots(
    expected: Scope,
    input: SlotInput,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<SlotDisposition> {
    use SlotDisposition as D;
    use SlotObservation as O;
    step(g, c, 6)?;
    if expected.subscription == [0; 16] {
        return Ok(D::Conflict);
    }
    for (slot, o) in [(Slot::A, input.a), (Slot::B, input.b)] {
        step(g, c, 1)?;
        if let O::Present { descriptor, .. } = o {
            if !valid(descriptor, slot, expected) {
                return Ok(D::Conflict);
            }
        }
    }
    let (older, newer, custody, coverage) = match (input.a, input.b) {
        (
            O::Present {
                descriptor: a,
                custody: ac,
                coverage: av,
            },
            O::Present {
                descriptor: b,
                custody: bc,
                coverage: bv,
            },
        ) => {
            if a.generation > b.generation {
                (b, a, ac, av)
            } else {
                (a, b, bc, bv)
            }
        }
        (
            O::Present {
                descriptor: d,
                custody,
                coverage,
            },
            O::ProvedAbsent,
        ) if d.generation == 0 && input.enrollment => {
            step(g, c, 2)?;
            return Ok(
                if input.known_acknowledged_generation > 0 || !custody || !coverage {
                    D::Gap
                } else {
                    D::Candidate(d)
                },
            );
        }
        (O::Present { descriptor, .. }, _) | (_, O::Present { descriptor, .. }) => {
            return Ok(
                if input.known_acknowledged_generation > descriptor.generation {
                    D::Gap
                } else {
                    D::NeedsEvidence
                },
            );
        }
        _ => return Ok(D::Gap),
    };
    step(g, c, 7)?;
    if older.generation.checked_add(1) != Some(newer.generation)
        || older.status == SlotStatus::Retired && newer.status == SlotStatus::Active
        || newer.position < older.position
        || newer.status == SlotStatus::Retired
            && (newer.cut != older.cut || newer.position != older.position)
    {
        return Ok(D::Conflict);
    }
    if !custody || !coverage || input.known_acknowledged_generation > newer.generation {
        return Ok(D::Gap);
    }
    step(g, c, 1)?;
    Ok(D::Candidate(newer))
}
