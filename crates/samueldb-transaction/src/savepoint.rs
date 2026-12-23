//! Private synthetic immutable savepoint proposals; no effects or refunds.
use crate::{plan_check, plan_exhausted, plan_invalid, plan_len, plan_step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};

pub type Id = [u8; 16];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Edit {
    pub seq: u64,
    pub key: Id,
    pub token: Id,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Marker {
    pub root: Id,
    pub id: u64,
    pub frontier: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Dependency {
    pub observation: Id,
}
#[derive(Clone, Copy)]
pub struct Root<'r> {
    pub incarnation: Id,
    pub live: bool,
    pub sealed: bool,
    pub mutation_sequence: u64,
    pub last_marker: u64,
    pub edits: &'r [Edit],
    pub markers: &'r [Marker],
    pub dependencies: &'r [Dependency],
}
#[derive(Clone, Copy)]
pub struct Borrowers<'r> {
    pub root: Id,
    pub mutation_sequence: u64,
    pub complete: bool,
    pub live_tokens: &'r [Id],
}
#[derive(Clone, Copy)]
pub enum Action {
    Save,
    RollbackTo(Marker),
    Release(Marker),
}
pub struct Proposal<'a> {
    root: Id,
    mutation_sequence: u64,
    last_marker: u64,
    created: Option<Marker>,
    edits: ChargedBuffer<'a, Vec<Edit>>,
    markers: ChargedBuffer<'a, Vec<Marker>>,
    dependencies: ChargedBuffer<'a, Vec<Dependency>>,
    unreachable: ChargedBuffer<'a, Vec<Id>>,
}
impl<'a> Proposal<'a> {
    pub fn root(&self) -> Id {
        self.root
    }
    pub fn mutation_sequence(&self) -> u64 {
        self.mutation_sequence
    }
    pub fn last_marker(&self) -> u64 {
        self.last_marker
    }
    pub fn created(&self) -> Option<Marker> {
        self.created
    }
    pub fn edits(&self) -> &[Edit] {
        self.edits.as_slice()
    }
    pub fn markers(&self) -> &[Marker] {
        self.markers.as_slice()
    }
    pub fn dependencies(&self) -> &[Dependency] {
        self.dependencies.as_slice()
    }
    pub fn unreachable(&self) -> &[Id] {
        self.unreachable.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.edits
            .release_checked()
            .and(self.markers.release_checked())
            .and(self.dependencies.release_checked())
            .and(self.unreachable.release_checked())
    }
}
fn push<T>(b: &mut ChargedBuffer<'_, Vec<T>>, v: T) -> Result<()> {
    b.try_push_owned(v).map_err(|_| plan_exhausted())
}

pub fn plan<'a>(
    root: Root<'_>,
    action: Action,
    borrowers: Borrowers<'_>,
    cancel: &AtomicBool,
    g: &mut RequestGrant<'a>,
) -> Result<Proposal<'a>> {
    plan_check(cancel)?;
    if root.incarnation == [0; 16]
        || !root.live
        || root.sealed
        || borrowers.root != root.incarnation
        || borrowers.mutation_sequence != root.mutation_sequence
    {
        return Err(plan_invalid());
    }
    let mut previous = 0u64;
    for e in root.edits {
        plan_step(cancel, g)?;
        if e.seq <= previous
            || e.seq > root.mutation_sequence
            || e.key == [0; 16]
            || e.token == [0; 16]
        {
            return Err(plan_invalid());
        }
        previous = e.seq;
    }
    let mut previous = 0u64;
    let mut frontier = 0usize;
    for m in root.markers {
        plan_step(cancel, g)?;
        if m.root != root.incarnation
            || m.id <= previous
            || m.id > root.last_marker
            || m.frontier < frontier
            || m.frontier > root.edits.len()
        {
            return Err(plan_invalid());
        }
        previous = m.id;
        frontier = m.frontier;
    }
    for d in root.dependencies {
        plan_step(cancel, g)?;
        if d.observation == [0; 16] {
            return Err(plan_invalid());
        }
    }
    let mut last_marker = root.last_marker;
    let mut created = None;
    let mut keep = root.edits.len();
    let mut target = None;
    match action {
        Action::Save => {
            last_marker = last_marker.checked_add(1).ok_or_else(plan_exhausted)?;
            created = Some(Marker {
                root: root.incarnation,
                id: last_marker,
                frontier: keep,
            });
        }
        Action::RollbackTo(m) | Action::Release(m) => {
            for (i, old) in root.markers.iter().enumerate() {
                plan_step(cancel, g)?;
                if *old == m {
                    target = Some(i);
                    break;
                }
            }
            if target.is_none() {
                return Err(plan_invalid());
            }
            if matches!(action, Action::RollbackTo(_)) {
                keep = m.frontier;
            }
        }
    }
    let mut edits = g.try_retained_vector(plan_len(keep)?)?;
    let mut markers = g.try_retained_vector(
        plan_len(root.markers.len())?
            .checked_add(u64::from(created.is_some()))
            .ok_or_else(plan_exhausted)?,
    )?;
    let mut dependencies = g.try_retained_vector(plan_len(root.dependencies.len())?)?;
    let mut unreachable = g.try_retained_vector(plan_len(root.edits.len() - keep)?)?;
    for e in &root.edits[..keep] {
        plan_step(cancel, g)?;
        push(&mut edits, *e)?;
    }
    for (i, m) in root.markers.iter().enumerate() {
        plan_step(cancel, g)?;
        let retained = match action {
            Action::Save => true,
            Action::RollbackTo(_) => target.is_some_and(|x| i <= x),
            Action::Release(_) => target != Some(i),
        };
        if retained {
            push(&mut markers, *m)?;
        }
    }
    if let Some(m) = created {
        push(&mut markers, m)?;
    }
    for d in root.dependencies {
        plan_step(cancel, g)?;
        push(&mut dependencies, *d)?;
    }
    if borrowers.complete {
        for e in &root.edits[keep..] {
            plan_step(cancel, g)?;
            let mut retained = false;
            for survivor in edits.as_slice() {
                plan_step(cancel, g)?;
                retained |= survivor.token == e.token;
            }
            for token in borrowers.live_tokens {
                plan_step(cancel, g)?;
                retained |= *token == e.token;
            }
            for token in unreachable.as_slice() {
                plan_step(cancel, g)?;
                retained |= *token == e.token;
            }
            if !retained {
                push(&mut unreachable, e.token)?;
            }
        }
    }
    plan_check(cancel)?;
    Ok(Proposal {
        root: root.incarnation,
        mutation_sequence: root.mutation_sequence,
        last_marker,
        created,
        edits,
        markers,
        dependencies,
        unreachable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn retained_token_and_counter_controls() {
        let b = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::WorkUnits, 1000);
        let l = ResourceLedger::new(b);
        let prior = l.snapshot().unwrap().held();
        let edits = [
            Edit {
                seq: 1,
                key: [1; 16],
                token: [2; 16],
            },
            Edit {
                seq: 2,
                key: [3; 16],
                token: [2; 16],
            },
            Edit {
                seq: 3,
                key: [4; 16],
                token: [5; 16],
            },
        ];
        let m = Marker {
            root: [7; 16],
            id: 1,
            frontier: 1,
        };
        let markers = [m];
        let root = Root {
            incarnation: [7; 16],
            live: true,
            sealed: false,
            mutation_sequence: 3,
            last_marker: 1,
            edits: &edits,
            markers: &markers,
            dependencies: &[],
        };
        let live = [[5; 16]];
        let mut g = l.admit(Estimate::known(b)).unwrap();
        for (incarnation, seq) in [([8; 16], 3), ([7; 16], 2)] {
            assert!(plan(
                root,
                Action::RollbackTo(m),
                Borrowers {
                    root: incarnation,
                    mutation_sequence: seq,
                    complete: true,
                    live_tokens: &[]
                },
                &AtomicBool::new(false),
                &mut g
            )
            .is_err());
        }

        let p = plan(
            root,
            Action::RollbackTo(m),
            Borrowers {
                root: root.incarnation,
                mutation_sequence: root.mutation_sequence,
                complete: true,
                live_tokens: &live,
            },
            &AtomicBool::new(false),
            &mut g,
        )
        .unwrap();
        assert!(p.unreachable().is_empty());
        p.release_checked().unwrap();
        assert!(plan(
            root,
            Action::RollbackTo(Marker { root: [8; 16], ..m }),
            Borrowers {
                root: root.incarnation,
                mutation_sequence: root.mutation_sequence,
                complete: true,
                live_tokens: &[]
            },
            &AtomicBool::new(false),
            &mut g
        )
        .is_err());
        assert!(plan(
            Root {
                last_marker: u64::MAX,
                ..root
            },
            Action::Save,
            Borrowers {
                root: root.incarnation,
                mutation_sequence: root.mutation_sequence,
                complete: true,
                live_tokens: &[]
            },
            &AtomicBool::new(false),
            &mut g
        )
        .is_err());
        let p = plan(
            root,
            Action::Save,
            Borrowers {
                root: root.incarnation,
                mutation_sequence: root.mutation_sequence,
                complete: true,
                live_tokens: &[],
            },
            &AtomicBool::new(false),
            &mut g,
        )
        .unwrap();
        assert_eq!(p.created().unwrap().id, 2);
        assert_eq!(p.created().unwrap().frontier, 3);
        p.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), prior);
    }
}
