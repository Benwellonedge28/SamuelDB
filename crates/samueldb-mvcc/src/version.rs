//! Immutable observed position of a member under one admitted volatile root.
//! No new logical commit, version history or persistent record is minted.

use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};

/// Nonzero original visible commit coordinate. Meaning is scoped by its
/// separately retained exact root/instance/member observation; equal numbers
/// from different roots alone do not certify value equality.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VersionPosition(u64);
impl VersionPosition {
    /// Pure shape/upper-bound check on already observed member coordinates.
    /// It is not proof that this member exists in the root.
    pub fn observed(position: u64, frontier: u64) -> Result<Self> {
        if position == 0 || position > frontier {
            return Err(crate::refusal(ErrorCode::Corrupt));
        }
        Ok(Self(position))
    }
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// The next possible native coordinate, not an instruction to publish.
/// Last representable value remains representable; never wraps.
pub fn checked_successor(frontier: u64) -> Result<u64> {
    frontier
        .checked_add(1)
        .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Validation))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_positions_preserve_original_and_refuse_future() {
        assert_eq!(VersionPosition::observed(4, 4).unwrap().get(), 4);
        // Copying untouched membership to a later root preserves original
        // position; byte-identical new Put can carry a different position.
        assert_eq!(VersionPosition::observed(4, 5).unwrap().get(), 4);
        assert_ne!(
            VersionPosition::observed(4, 5).unwrap(),
            VersionPosition::observed(5, 5).unwrap()
        );
        assert_eq!(
            VersionPosition::observed(0, 4).unwrap_err().code(),
            ErrorCode::Corrupt
        );
        assert_eq!(
            VersionPosition::observed(5, 4).unwrap_err().code(),
            ErrorCode::Corrupt
        );
    }
    #[test]
    fn representational_exhaustion_never_wraps() {
        assert_eq!(checked_successor(u64::MAX - 1).unwrap(), u64::MAX);
        assert_eq!(
            checked_successor(u64::MAX).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            VersionPosition::observed(u64::MAX, u64::MAX).unwrap().get(),
            u64::MAX
        );
    }
}

/// Inert logical successor arithmetic. A plan is not a commit, allocation,
/// visible member, recovered root or authorization; actual owners must prove
/// that the original complete coherent preimage and durable install match it.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DurableCoordinates {
    pub frontier: u64,
    pub epoch: u64,
    pub high_water: u128,
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DurableTransition {
    ReserveCreate,
    Abort,
    CommitCreate,
    CommitRow,
}
#[cfg(feature = "d1c-id1")]
impl DurableCoordinates {
    pub fn plan_successor(self, transition: DurableTransition) -> Result<Self> {
        if self.epoch > self.frontier || self.high_water == 0 {
            return Err(crate::refusal(ErrorCode::Corrupt));
        }
        let overflow = || G1vError::checked_bound_overflow(OperationPhase::Validation);
        match transition {
            DurableTransition::ReserveCreate => Ok(Self {
                high_water: self.high_water.checked_add(1).ok_or_else(overflow)?,
                ..self
            }),
            DurableTransition::Abort => Ok(self),
            DurableTransition::CommitCreate => Ok(Self {
                frontier: checked_successor(self.frontier)?,
                epoch: self.epoch.checked_add(1).ok_or_else(overflow)?,
                ..self
            }),
            DurableTransition::CommitRow => Ok(Self {
                frontier: checked_successor(self.frontier)?,
                ..self
            }),
        }
    }
}
#[cfg(all(test, feature = "d1c-id1"))]
mod durable_tests {
    use super::*;
    #[test]
    fn reservation_burn_survives_abort_and_commit_keeps_h() {
        let original = DurableCoordinates {
            frontier: 4,
            epoch: 2,
            high_water: 12,
        };
        let reserved = original
            .plan_successor(DurableTransition::ReserveCreate)
            .unwrap();
        assert_eq!(
            reserved,
            DurableCoordinates {
                high_water: 13,
                ..original
            }
        );
        assert_eq!(
            reserved.plan_successor(DurableTransition::Abort).unwrap(),
            reserved
        );
        assert_eq!(
            reserved
                .plan_successor(DurableTransition::CommitCreate)
                .unwrap(),
            DurableCoordinates {
                frontier: 5,
                epoch: 3,
                high_water: 13
            }
        );
        assert_eq!(
            reserved
                .plan_successor(DurableTransition::CommitRow)
                .unwrap(),
            DurableCoordinates {
                frontier: 5,
                epoch: 2,
                high_water: 13
            }
        );
    }
    #[test]
    fn allocation_and_frontier_overflow_are_independent() {
        let extreme = DurableCoordinates {
            frontier: u64::MAX,
            epoch: 0,
            high_water: u128::MAX - 1,
        };
        let reserve = extreme
            .plan_successor(DurableTransition::ReserveCreate)
            .unwrap();
        assert_eq!(reserve.high_water, u128::MAX);
        assert_eq!(
            reserve
                .plan_successor(DurableTransition::ReserveCreate)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            reserve
                .plan_successor(DurableTransition::CommitCreate)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            reserve.plan_successor(DurableTransition::Abort).unwrap(),
            reserve
        );
        assert_eq!(
            DurableCoordinates {
                epoch: 2,
                frontier: 1,
                high_water: 1
            }
            .plan_successor(DurableTransition::Abort)
            .unwrap_err()
            .code(),
            ErrorCode::Corrupt
        );
    }
}
