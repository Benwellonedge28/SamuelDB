//! Retained predecessor reference only; no peer traffic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Predecessor {
    StageSnapshot,
    ProbeRetained,
    IntegrityFault,
}
pub fn predecessor(requested: u64, floor: u64, committed_conflict: bool) -> Predecessor {
    if committed_conflict {
        Predecessor::IntegrityFault
    } else if requested < floor {
        Predecessor::StageSnapshot
    } else {
        Predecessor::ProbeRetained
    }
}
