//! D1C-ID1 conservative fixture-only retention proposal. The caller supplies
//! independently admitted original and successor owner evidence; this is not a
//! root gate, actual allocation ledger, authority grant, or physical GC.
use samueldb_error::{G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Protection {
    Clear,
    Present,
    Unknown,
}
/// Independent protection observations, not counters managed by this module.
#[derive(Clone, Copy)]
pub struct ProtectionObservations {
    pub readers: Protection,
    pub children: Protection,
    pub writer: Protection,
    pub backup: Protection,
    pub outcome: Protection,
    pub range: Protection,
    pub custody: Protection,
}
/// Original owner-qualified structural tuple and reservation-origin bytes are
/// borrowed without interpreting a new serialization format; receipt/manifest
/// verification belongs to the actual successor owner, not this fixture.
#[derive(Clone, Copy)]
pub struct Coverage<'a> {
    pub tuple: &'a [u8],
    pub origin: &'a [u8],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DetachmentProposal {
    Retain,
    EligibleForOwnerReview,
}
fn exact(a: &[u8], b: &[u8], grant: &mut RequestGrant<'_>) -> Result<bool> {
    grant.consume_work(1)?;
    if a.is_empty() || a.len() != b.len() {
        return Ok(false);
    }
    let count = u64::try_from(a.len())
        .map_err(|_| G1vError::checked_bound_overflow(OperationPhase::Admission))?;
    grant.consume_work(count)?;
    Ok(a == b)
}
/// Unknown origin, incomplete independent pins, or an exact mismatch retains
/// the original. No actual reclamation/refund. The owner evaluates freshness
/// of this proposal at the actual gate before any physical effects.
pub fn assess_detachment(
    expected: Coverage<'_>,
    successor: Option<Coverage<'_>>,
    protections: ProtectionObservations,
    grant: &mut RequestGrant<'_>,
) -> Result<DetachmentProposal> {
    grant.consume_work(1)?;
    let Some(successor) = successor else {
        return Ok(DetachmentProposal::Retain);
    };
    grant.consume_work(7)?;
    if [
        protections.readers,
        protections.children,
        protections.writer,
        protections.backup,
        protections.outcome,
        protections.range,
        protections.custody,
    ]
    .iter()
    .any(|p| *p != Protection::Clear)
    {
        return Ok(DetachmentProposal::Retain);
    }
    if !exact(expected.tuple, successor.tuple, grant)?
        || !exact(expected.origin, successor.origin, grant)?
    {
        return Ok(DetachmentProposal::Retain);
    }
    Ok(DetachmentProposal::EligibleForOwnerReview)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn origin_and_each_independent_protection_required() {
        use Protection::*;
        let q = Quantities::ZERO.with(Dimension::WorkUnits, 1000);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let clear = ProtectionObservations {
            readers: Clear,
            children: Clear,
            writer: Clear,
            backup: Clear,
            outcome: Clear,
            range: Clear,
            custody: Clear,
        };
        let expected = Coverage {
            tuple: b"H=2 count=1",
            origin: b"origin02",
        };
        let matched = assess_detachment(expected, Some(expected), clear, &mut g).unwrap();
        assert_eq!(matched, DetachmentProposal::EligibleForOwnerReview);
        assert_eq!(
            assess_detachment(
                expected,
                Some(Coverage {
                    origin: b"",
                    ..expected
                }),
                clear,
                &mut g
            )
            .unwrap(),
            DetachmentProposal::Retain
        );
        assert_eq!(
            assess_detachment(expected, None, clear, &mut g).unwrap(),
            DetachmentProposal::Retain
        );
        for protection in [
            ProtectionObservations {
                readers: Present,
                ..clear
            },
            ProtectionObservations {
                children: Unknown,
                ..clear
            },
            ProtectionObservations {
                writer: Present,
                ..clear
            },
            ProtectionObservations {
                backup: Present,
                ..clear
            },
            ProtectionObservations {
                outcome: Present,
                ..clear
            },
            ProtectionObservations {
                range: Unknown,
                ..clear
            },
            ProtectionObservations {
                custody: Unknown,
                ..clear
            },
        ] {
            assert_eq!(
                assess_detachment(expected, Some(expected), protection, &mut g).unwrap(),
                DetachmentProposal::Retain
            );
        }
    }
}
