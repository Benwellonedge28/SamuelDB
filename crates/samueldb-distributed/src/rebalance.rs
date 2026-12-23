//! Exact synthetic reshaping geometry and monotone evidence phase transitions.
use crate::{invalid, step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub id: [u8; 16],
    pub object: [u8; 16],
    pub class: [u8; 32],
    pub lo: i64,
    pub hi: i64,
}
pub fn split(
    old: Shape,
    middle: i64,
    left: [u8; 16],
    right: [u8; 16],
    placement: bool,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Option<(Shape, Shape)>> {
    step(g, s)?;
    if old.lo >= middle || middle >= old.hi || left == right || left == old.id || right == old.id {
        return Err(invalid());
    }
    step(g, s)?;
    Ok(placement.then_some((
        Shape {
            id: left,
            hi: middle,
            ..old
        },
        Shape {
            id: right,
            lo: middle,
            ..old
        },
    )))
}
pub fn merge(
    a: Shape,
    b: Shape,
    target: [u8; 16],
    compatible: bool,
    placement: bool,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Option<Shape>> {
    step(g, s)?;
    if a.lo >= a.hi
        || b.lo >= b.hi
        || a.hi != b.lo
        || a.id == b.id
        || a.id == target
        || b.id == target
        || a.object != b.object
        || a.class != b.class
    {
        return Err(invalid());
    }
    step(g, s)?;
    Ok((compatible && placement).then_some(Shape {
        id: target,
        hi: b.hi,
        ..a
    }))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Planned,
    Copying,
    CatchingUp,
    Fenced,
    Published,
    Retired,
    Unknown,
    DisposalCandidate,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceFrontier {
    pub source: [u8; 16],
    pub frontier: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: [u8; 32],
    pub epoch: u64,
    pub phase: Phase,
}
#[derive(Clone, Copy)]
pub struct MoveEvidence<'a> {
    pub id: [u8; 32],
    pub epoch: u64,
    pub target_epoch: u64,
    pub expected: &'a [SourceFrontier],
    pub observed: &'a [SourceFrontier],
    pub target_complete: bool,
    pub drained: bool,
    pub fence: bool,
    pub placement: bool,
    pub committed_map: bool,
    pub cleanup: bool,
    pub retention_release: bool,
    pub definitely_no_publication: bool,
    pub uncertain: bool,
    pub cancel: bool,
}
pub fn advance(
    plan: Plan,
    e: MoveEvidence<'_>,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Plan> {
    step(g, s)?;
    if plan.id != e.id || plan.epoch != e.epoch {
        return Ok(plan);
    }
    if matches!(plan.phase, Phase::Retired | Phase::DisposalCandidate) {
        return Ok(plan);
    }
    if plan.phase == Phase::Published {
        return Ok(Plan {
            phase: if e.cleanup && e.retention_release {
                Phase::Retired
            } else {
                Phase::Published
            },
            ..plan
        });
    }
    if e.uncertain {
        return Ok(Plan {
            phase: Phase::Unknown,
            ..plan
        });
    }
    if e.cancel && e.definitely_no_publication && !e.committed_map {
        return Ok(Plan {
            phase: Phase::DisposalCandidate,
            ..plan
        });
    }
    let mut prev = None;
    let mut full = !e.expected.is_empty() && e.expected.len() == e.observed.len();
    for (i, a) in e.expected.iter().enumerate() {
        step(g, s)?;
        if prev.is_some_and(|p| p >= a.source) {
            return Err(invalid());
        }
        prev = Some(a.source);
        full &= e.observed.get(i) == Some(a);
    }
    prev = None;
    for a in e.observed {
        step(g, s)?;
        if prev.is_some_and(|p| p >= a.source) {
            return Err(invalid());
        }
        prev = Some(a.source);
    }
    let ready = full && e.target_complete && e.drained && e.fence && e.placement;
    let published = ready && e.committed_map && plan.epoch.checked_add(1) == Some(e.target_epoch);
    let phase = match plan.phase {
        Phase::Planned => Phase::Copying,
        Phase::Copying if e.target_complete => Phase::CatchingUp,
        Phase::CatchingUp if ready => Phase::Fenced,
        Phase::Fenced if published => Phase::Published,
        Phase::Unknown if published => Phase::Published,
        _ => plan.phase,
    };
    step(g, s)?;
    Ok(Plan { phase, ..plan })
}
#[cfg(test)]
#[path = "../../../tests/integration/distributed_faults.rs"]
mod distributed_faults;
