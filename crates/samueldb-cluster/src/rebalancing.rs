//! Exact original advisory movement identity; no dispatch or substitution.
use crate::step;
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub id: [u8; 16],
    pub range: [u8; 16],
    pub target: [u8; 16],
    pub incarnation: u64,
    pub epoch: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Planned,
    PossiblyHandedOff,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Terminal {
    pub original: Move,
    pub observed_complete: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveState {
    Proposed(Move),
    Obsolete(Move),
    Unresolved(Move),
    TerminalFixture(Move),
}
pub fn reconcile_move(
    original: Move,
    stage: Stage,
    current_epoch: u64,
    terminal: Option<Terminal>,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<MoveState> {
    step(g, stop)?;
    let state = match stage {
        Stage::Planned if current_epoch == original.epoch => MoveState::Proposed(original),
        Stage::Planned => MoveState::Obsolete(original),
        Stage::PossiblyHandedOff
            if terminal.is_some_and(|m| m.original == original && m.observed_complete) =>
        {
            MoveState::TerminalFixture(original)
        }
        Stage::PossiblyHandedOff => MoveState::Unresolved(original),
    };
    step(g, stop)?;
    Ok(state)
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn original_move_never_retargeted() {
        let q = Quantities::ZERO.with(Dimension::WorkUnits, 100);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let m = Move {
            id: [1; 16],
            range: [2; 16],
            target: [3; 16],
            incarnation: 1,
            epoch: 8,
        };
        assert_eq!(
            reconcile_move(m, Stage::Planned, 9, None, &mut g, &s).unwrap(),
            MoveState::Obsolete(m)
        );
        let wrong = Terminal {
            original: Move {
                target: [4; 16],
                ..m
            },
            observed_complete: true,
        };
        assert_eq!(
            reconcile_move(m, Stage::PossiblyHandedOff, 9, Some(wrong), &mut g, &s).unwrap(),
            MoveState::Unresolved(m)
        );
        assert_eq!(
            reconcile_move(
                m,
                Stage::PossiblyHandedOff,
                9,
                Some(Terminal {
                    original: m,
                    observed_complete: true
                }),
                &mut g,
                &s
            )
            .unwrap(),
            MoveState::TerminalFixture(m)
        );
        g.release_checked().unwrap();
    }
}
