//! Exact inert codec route and caller-supplied scope/checkpoint validation.
//! No access to a database, principal minting, or security grant issuance.
use crate::format_version::{select, unsupported, CodecRequest, Direction, SelectedFormat};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{AdmissionCheckpoint, ClockState, Deadlines};
/// Inert upstream observation for pure processing of caller-owned bytes.
/// This does not grant access to protected data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeStatus {
    Admitted,
    Denied,
}
/// Checked non-authority codec role. Actual authorization/liveness and
/// evolving stop evidence remain the caller's obligation at each invocation.
#[derive(Debug)]
pub struct AdmittedCodec {
    selected: SelectedFormat,
}
impl AdmittedCodec {
    pub fn require(&self, request: CodecRequest, direction: Direction) -> Result<()> {
        if self.selected.request() != request || self.selected.direction() != direction {
            return Err(unsupported());
        }
        Ok(())
    }
}
fn require_scope(scope: ScopeStatus) -> Result<()> {
    if scope != ScopeStatus::Admitted {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    Ok(())
}
/// Pure route selection; no content is inspected, no provider initialized.
pub fn admit(
    scope: ScopeStatus,
    request: CodecRequest,
    direction: Direction,
) -> Result<AdmittedCodec> {
    require_scope(scope)?;
    Ok(AdmittedCodec {
        selected: select(request, direction)?,
    })
}
/// Real Resource-owner checkpoint over injected observations. No ambient
/// clock; earlier successful observation is not continuously live permission.
pub fn admit_with_checkpoint(
    scope: ScopeStatus,
    request: CodecRequest,
    direction: Direction,
    clock: &mut ClockState,
    observation: AdmissionCheckpoint,
    deadlines: Deadlines,
) -> Result<AdmittedCodec> {
    require_scope(scope)?;
    if !observation.authorized {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    let route = admit(scope, request, direction)?;
    clock.check(observation, deadlines)?;
    Ok(route)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn denied_and_unsupported_before_clock_and_body() {
        let mut clock = ClockState::new();
        let d = Deadlines::from_relative(100, 10, Some(109)).unwrap();
        let mut observed = AdmissionCheckpoint {
            authorized: false,
            supported_profile: false,
            observed_tick: None,
            cancelled: true,
        };
        assert_eq!(
            admit_with_checkpoint(
                ScopeStatus::Denied,
                CodecRequest::WiderMap,
                Direction::Decode,
                &mut clock,
                observed,
                d
            )
            .unwrap_err()
            .code(),
            ErrorCode::Denied
        );
        observed.authorized = true;
        assert_eq!(
            admit_with_checkpoint(
                ScopeStatus::Admitted,
                CodecRequest::WiderMap,
                Direction::Decode,
                &mut clock,
                observed,
                d
            )
            .unwrap_err()
            .code(),
            ErrorCode::Unsupported
        );
        observed.supported_profile = true;
        observed.observed_tick = Some(108);
        assert_eq!(
            admit_with_checkpoint(
                ScopeStatus::Admitted,
                CodecRequest::G1vScalar,
                Direction::Decode,
                &mut clock,
                observed,
                d
            )
            .unwrap_err()
            .code(),
            ErrorCode::Cancelled
        );
        observed.cancelled = false;
        let route = admit_with_checkpoint(
            ScopeStatus::Admitted,
            CodecRequest::G1vScalar,
            Direction::Decode,
            &mut clock,
            observed,
            d,
        )
        .unwrap();
        assert!(route
            .require(CodecRequest::G1vScalar, Direction::Decode)
            .is_ok());
        assert!(route
            .require(CodecRequest::G1vDescriptorRow, Direction::Decode)
            .is_err());
        assert!(route
            .require(CodecRequest::G1vScalar, Direction::Encode)
            .is_err());
        observed.observed_tick = Some(109);
        assert_eq!(
            admit_with_checkpoint(
                ScopeStatus::Admitted,
                CodecRequest::G1vScalar,
                Direction::Decode,
                &mut clock,
                observed,
                d
            )
            .unwrap_err()
            .code(),
            ErrorCode::Expired
        );
    }
}
