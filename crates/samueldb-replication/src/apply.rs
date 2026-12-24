//! Exact next committed synthetic stamp and separately bound completed event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Applied {
    pub group: [u8; 16],
    pub incarnation: u64,
    pub cursor: u64,
    pub digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub group: [u8; 16],
    pub incarnation: u64,
    pub index: u64,
    pub digest: [u8; 32],
    pub committed: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApplyEvent {
    pub stamp: Stamp,
    pub completed: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplyStatus {
    Existing,
    IntegrityFault,
    Unresolved,
    Gap,
    Exhausted,
    CandidateApply,
    ObservedApplied,
}
pub fn apply(old: Applied, stamp: Stamp, event: Option<ApplyEvent>) -> (Applied, ApplyStatus) {
    if old.group != stamp.group || old.incarnation != stamp.incarnation || !stamp.committed {
        return (old, ApplyStatus::Unresolved);
    }
    if stamp.index == old.cursor {
        return (
            old,
            if stamp.digest == old.digest {
                ApplyStatus::Existing
            } else {
                ApplyStatus::IntegrityFault
            },
        );
    }
    if stamp.index < old.cursor {
        return (old, ApplyStatus::Unresolved);
    }
    let Some(next) = old.cursor.checked_add(1) else {
        return (old, ApplyStatus::Exhausted);
    };
    if stamp.index != next {
        return (old, ApplyStatus::Gap);
    }
    if let Some(e) = event {
        if e.stamp != stamp || !e.completed {
            return (old, ApplyStatus::Unresolved);
        }
        return (
            Applied {
                cursor: stamp.index,
                digest: stamp.digest,
                ..old
            },
            ApplyStatus::ObservedApplied,
        );
    }
    (old, ApplyStatus::CandidateApply)
}
