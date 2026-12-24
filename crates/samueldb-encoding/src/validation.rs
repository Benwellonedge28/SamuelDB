//! Exact inert codec route and caller-supplied scope/checkpoint validation.
//! No access to a database, principal minting, or security grant issuance.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::format_version::{select, unsupported, CodecRequest, Direction, SelectedFormat};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_resource::{AdmissionCheckpoint, ClockState, Deadlines};
/// Inert upstream observation for pure processing of caller-owned bytes.
/// This does not grant access to protected data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub enum ScopeStatus {
    Admitted,
    Denied,
}
/// Checked non-authority codec role. Actual authorization/liveness and
/// evolving stop evidence remain the caller's obligation at each invocation.
#[derive(Debug)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub struct AdmittedCodec {
    selected: SelectedFormat,
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
impl AdmittedCodec {
    pub fn require(&self, request: CodecRequest, direction: Direction) -> Result<()> {
        if self.selected.request() != request || self.selected.direction() != direction {
            return Err(unsupported());
        }
        Ok(())
    }
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn require_scope(scope: ScopeStatus) -> Result<()> {
    if scope != ScopeStatus::Admitted {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    Ok(())
}
/// Pure route selection; no content is inspected, no provider initialized.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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

#[cfg(feature = "cv1-hello-map0-reference")]
pub(crate) fn hello_units(n: usize) -> samueldb_error::Result<u64> {
    u64::try_from(n).map_err(|_| {
        samueldb_error::G1vError::checked_bound_overflow(samueldb_error::OperationPhase::Admission)
    })
}
#[cfg(feature = "cv1-hello-map0-reference")]
pub(crate) fn hello_add(a: usize, b: usize) -> samueldb_error::Result<usize> {
    a.checked_add(b).ok_or_else(|| {
        samueldb_error::G1vError::checked_bound_overflow(samueldb_error::OperationPhase::Admission)
    })
}
#[cfg(feature = "cv1-hello-map0-reference")]
pub(crate) fn hello_text<'b>(
    bytes: &'b [u8],
    g: &mut samueldb_resource::RequestGrant<'_>,
) -> samueldb_error::Result<&'b str> {
    g.consume_work(hello_units(bytes.len())?)?;
    core::str::from_utf8(bytes).map_err(|_| crate::canonical::invalid())
}
#[cfg(feature = "cv1-hello-map0-reference")]
pub(crate) fn hello_key_order(
    previous: Option<&str>,
    current: &str,
    g: &mut samueldb_resource::RequestGrant<'_>,
) -> samueldb_error::Result<()> {
    if let Some(previous) = previous {
        g.consume_work(hello_units(previous.len().min(current.len()))?)?;
        if previous.as_bytes() >= current.as_bytes() {
            return Err(crate::canonical::invalid());
        }
    }
    Ok(())
}
