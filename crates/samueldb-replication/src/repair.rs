//! Inert quarantined/staged/catch-up comparison; no serving role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub group: [u8; 16],
    pub config: u64,
    pub attempt: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repair {
    Quarantined { group: [u8; 16], config: u64 },
    Staged(Attempt),
    CatchUpVerified(Attempt),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairEvent {
    Stage(Attempt),
    Installed { attempt: Attempt, complete: bool },
}
pub fn repair(
    old: Repair,
    current_group: [u8; 16],
    current_config: u64,
    event: RepairEvent,
) -> Repair {
    match (old, event) {
        (Repair::Quarantined { group, config }, RepairEvent::Stage(a))
            if group == current_group
                && config == current_config
                && a.group == group
                && a.config == config
                && a.attempt != 0 =>
        {
            Repair::Staged(a)
        }
        (
            Repair::Staged(a),
            RepairEvent::Installed {
                attempt,
                complete: true,
            },
        ) if a == attempt && a.group == current_group && a.config == current_config => {
            Repair::CatchUpVerified(a)
        }
        _ => old,
    }
}
