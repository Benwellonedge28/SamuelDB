//! G1-V logical classification of original owner-observed membership and
//! private writer overlay. Never probes another cut or decodes provider bytes.

use crate::{SnapshotView, VersionPosition};
use samueldb_error::{ErrorCode, Result};

/// Input after actual provider inventory and owner typed membership validation.
/// An incomplete or unavailable inventory MUST NOT be represented as absence.
pub enum MembershipObservation<'v, T> {
    Present {
        original_position: u64,
        value: &'v T,
    },
    /// Owner-observed absence under the complete scoped inventory of this cut,
    /// not absence of arbitrary provider bytes or a raw point lookup failure.
    AbsentComplete,
    Incomplete,
}

/// Actual private overlay observation for the exact admitted writer. A
/// tombstone is not a Null value and does not erase an old independent root.
pub enum OverlayObservation<'v, T> {
    Unchanged,
    StagedPut(&'v T),
    StagedDelete,
}

/// Inert typed membership classification. Caller owns original values and
/// final scoped release; this is not a public query result or commit receipt.
pub enum VisibilityCandidate<'v, T> {
    Retained {
        version: VersionPosition,
        value: &'v T,
    },
    PrivateStaged(&'v T),
    AbsentAtCut,
    PrivateDeleted,
}

fn classify_at_cut<T>(
    frontier: u64,
    membership: MembershipObservation<'_, T>,
) -> Result<VisibilityCandidate<'_, T>> {
    match membership {
        MembershipObservation::Present {
            original_position,
            value,
        } => Ok(VisibilityCandidate::Retained {
            version: VersionPosition::observed(original_position, frontier)?,
            value,
        }),
        MembershipObservation::AbsentComplete => Ok(VisibilityCandidate::AbsentAtCut),
        MembershipObservation::Incomplete => Err(crate::refusal(ErrorCode::Unavailable)),
    }
}

/// Classify typed owner-proved membership only for the original still current
/// logical operation and borrowed counted child. Provider and Security checks
/// remain mandatory independent of this classification.
pub fn visible_candidate<'v, T, P: ?Sized, B: ?Sized>(
    view: &'v SnapshotView<'_, '_, '_, '_, P, B>,
    membership: MembershipObservation<'v, T>,
) -> Result<VisibilityCandidate<'v, T>> {
    view.require_read_phase()?;
    classify_at_cut(view.stamp().frontier(), membership)
}

/// Resolve same-writer private overlay against the original base. This accepts
/// only the original Core Write phase; the transaction/provider must first
/// validate exact writer ownership and overlay membership. Other readers must
/// call only visible_candidate without the overlay.
pub fn writer_candidate<'v, T, P: ?Sized, B: ?Sized>(
    view: &'v SnapshotView<'_, '_, '_, '_, P, B>,
    overlay: OverlayObservation<'v, T>,
    base: MembershipObservation<'v, T>,
) -> Result<VisibilityCandidate<'v, T>> {
    view.require_writer_phase()?;
    // Do not infer absence or overwrite a corrupted/unavailable base when
    // evidence required by the caller is incomplete. Require complete
    // qualified base membership or absence before selecting a private stage.
    let prior = classify_at_cut(view.stamp().frontier(), base)?;
    Ok(match overlay {
        OverlayObservation::Unchanged => prior,
        OverlayObservation::StagedPut(value) => VisibilityCandidate::PrivateStaged(value),
        OverlayObservation::StagedDelete => VisibilityCandidate::PrivateDeleted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_absence_is_distinct_from_incomplete_and_null_payload() {
        let explicit_null = samueldb_types::Value::Null;
        assert!(matches!(
            classify_at_cut(
                4,
                MembershipObservation::Present {
                    original_position: 3,
                    value: &explicit_null,
                }
            )
            .unwrap(),
            VisibilityCandidate::Retained {
                value: samueldb_types::Value::Null,
                ..
            }
        ));
        assert!(matches!(
            classify_at_cut::<u64>(4, MembershipObservation::AbsentComplete).unwrap(),
            VisibilityCandidate::AbsentAtCut
        ));
        assert_eq!(
            classify_at_cut::<u64>(4, MembershipObservation::Incomplete)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Unavailable
        );
    }

    #[test]
    fn old_cut_does_not_expose_future_position() {
        let old = 7;
        let replacement = 8;
        assert!(matches!(
            classify_at_cut(
                4,
                MembershipObservation::Present {
                    original_position: 4,
                    value: &old
                }
            )
            .unwrap(),
            VisibilityCandidate::Retained { value: &7, .. }
        ));
        assert_eq!(
            classify_at_cut(
                4,
                MembershipObservation::Present {
                    original_position: 5,
                    value: &replacement
                }
            )
            .err()
            .unwrap()
            .code(),
            ErrorCode::Corrupt
        );
    }
}
