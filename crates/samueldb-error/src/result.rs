//! Uniform native error side. Success carriers remain operation-owner defined.

use crate::G1vError;
pub type Result<T> = core::result::Result<T, G1vError>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_absence_is_success_not_error() {
        let result: Result<Option<u32>> = Ok(None);
        assert!(matches!(result, Ok(None)));
    }
}

/// Facts already established by the transaction owner; never a verifier,
/// operation identifier allocator, or blanket retry authorization. The caller
/// owns exact original attempt, authorization and digest verification.
#[cfg(feature = "d1c-id1")]
pub enum DurableOwnerObservation<'r, R> {
    FirstCallNotAdmitted,
    ReservationSubmittedOrUncertain,
    ReservedWithoutTerminal,
    DefinitelyAborted,
    CommittedUnapplied,
    CommittedApplied(&'r R),
    UnknownOutcome,
    OriginalDigestConflict,
}

/// Inert projection of the qualified original observation. A receipt is
/// borrowed, never created or reconstructed by Error. This enum grants no
/// retry advice or receipt authority.
#[cfg(feature = "d1c-id1")]
pub enum DurableProjection<'r, R> {
    NotAdmitted,
    UnknownOutcome,
    DefinitelyAborted,
    CommittedUnapplied,
    Committed(&'r R),
}

/// Scope and digest checks must be the transaction owner's current exact
/// original-operation observations. Scope refusal precedes all projection.
/// Receipt type and terminal provenance remain owner-defined.
#[cfg(feature = "d1c-id1")]
pub fn project_durable<'r, R>(
    authorized_original_scope: bool,
    exact_original_digest: bool,
    observation: DurableOwnerObservation<'r, R>,
) -> Result<DurableProjection<'r, R>> {
    use crate::{ErrorCode, OperationPhase};
    if !authorized_original_scope {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    if !exact_original_digest
        || matches!(observation, DurableOwnerObservation::OriginalDigestConflict)
    {
        return Err(G1vError::refusal(
            ErrorCode::DuplicateIdentity,
            OperationPhase::Scope,
        ));
    }
    use DurableOwnerObservation as O;
    use DurableProjection as P;
    Ok(match observation {
        O::FirstCallNotAdmitted => P::NotAdmitted,
        O::ReservationSubmittedOrUncertain | O::ReservedWithoutTerminal | O::UnknownOutcome => {
            P::UnknownOutcome
        }
        O::DefinitelyAborted => P::DefinitelyAborted,
        O::CommittedUnapplied => P::CommittedUnapplied,
        O::CommittedApplied(receipt) => P::Committed(receipt),
        O::OriginalDigestConflict => {
            return Err(G1vError::refusal(
                ErrorCode::DuplicateIdentity,
                OperationPhase::Scope,
            ))
        }
    })
}

#[cfg(all(test, feature = "d1c-id1"))]
mod durable_tests {
    use super::*;
    use crate::{ErrorCode, RetryAdvice};
    use DurableOwnerObservation as O;
    use DurableProjection as P;

    #[test]
    fn durable_projection_retains_unknown_and_original_receipt() {
        let receipt = [8u8; 32];
        assert!(matches!(
            project_durable::<[u8; 32]>(true, true, O::FirstCallNotAdmitted).unwrap(),
            P::NotAdmitted
        ));
        for o in [
            O::ReservationSubmittedOrUncertain,
            O::ReservedWithoutTerminal,
            O::UnknownOutcome,
        ] {
            assert!(matches!(
                project_durable::<[u8; 32]>(true, true, o).unwrap(),
                P::UnknownOutcome
            ));
        }
        assert!(matches!(
            project_durable::<[u8; 32]>(true, true, O::DefinitelyAborted).unwrap(),
            P::DefinitelyAborted
        ));
        assert!(matches!(
            project_durable::<[u8; 32]>(true, true, O::CommittedUnapplied).unwrap(),
            P::CommittedUnapplied
        ));
        assert!(
            matches!(project_durable(true,true,O::CommittedApplied(&receipt)).unwrap(),P::Committed(r) if core::ptr::eq(r,&receipt))
        );
    }

    #[test]
    fn foreign_scope_or_digest_refuses_without_retry_or_detail() {
        for (scope, digest, code) in [
            (false, false, ErrorCode::Denied),
            (false, true, ErrorCode::Denied),
            (true, false, ErrorCode::DuplicateIdentity),
        ] {
            let error =
                project_durable(scope, digest, O::CommittedApplied(&"private receipt path"))
                    .err()
                    .unwrap();
            assert_eq!(error.code(), code);
            assert_eq!(error.retry_advice(), RetryAdvice::Never);
            let rendered = format!("{error:?}");
            assert!(!rendered.contains("private"));
        }
        assert_eq!(
            project_durable::<()>(true, true, O::OriginalDigestConflict)
                .err()
                .unwrap()
                .code(),
            ErrorCode::DuplicateIdentity
        );
    }
}
