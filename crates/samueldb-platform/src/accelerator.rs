//! PLAT0 compares already computed independent exact outcomes. Not a kernel,
//! quarantine actuator or authorization to release a result.
#![forbid(unsafe_code)]
use super::processor::{Context, Kind, PathFact, Refusal};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Outcome<'a> {
    Value(&'a [u8]),
    Failure { code: u64, args: &'a [u8] },
}
impl Outcome<'_> {
    fn size(self) -> usize {
        match self {
            Self::Value(v) => v.len(),
            Self::Failure { args, .. } => args.len(),
        }
    }
}
// The exact fixed-width context is retained inline; boxing would add an
// unadmitted allocation to this zero-allocation evidence cell.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Parity<'a> {
    Observed,
    Quarantine {
        device: Context,
        reference_candidate: Option<Outcome<'a>>,
    },
}
pub(crate) struct Observed<'a> {
    pub(crate) fact: PathFact,
    pub(crate) outcome: Outcome<'a>,
}
pub(crate) struct Request {
    pub(crate) reference: Context,
    pub(crate) device: Context,
    pub(crate) optional: bool,
    pub(crate) current_release_basis: Option<Context>,
    pub(crate) cancelled: bool,
    pub(crate) allowance: u64,
}

pub(crate) fn parity<'a>(
    request: Request,
    reference: Observed<'a>,
    device: Observed<'a>,
) -> Result<Parity<'a>, Refusal> {
    if request.cancelled {
        return Err(Refusal::Cancelled);
    }
    if request.reference.semantics != request.device.semantics
        || reference.fact.context != request.reference
        || device.fact.context != request.device
        || reference.fact.kind != Kind::Reference
        || device.fact.kind != Kind::Accelerated
        || !reference.fact.current
        || !device.fact.current
        || !reference.fact.qualified
        || !device.fact.qualified
    {
        return Err(Refusal::Unavailable);
    }
    let units = reference
        .outcome
        .size()
        .checked_add(device.outcome.size())
        .and_then(|n| n.checked_add(1))
        .and_then(|n| u64::try_from(n).ok())
        .ok_or(Refusal::Work)?;
    if units > request.allowance {
        return Err(Refusal::Work);
    }
    if reference.outcome == device.outcome {
        Ok(Parity::Observed)
    } else {
        let candidate = (request.optional
            && request.current_release_basis == Some(request.reference))
        .then_some(reference.outcome);
        Ok(Parity::Quarantine {
            device: request.device,
            reference_candidate: candidate,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::processor::context;
    fn evidence(context: Context, kind: Kind, outcome: Outcome<'_>) -> Observed<'_> {
        Observed {
            fact: PathFact {
                context,
                kind,
                current: true,
                qualified: true,
            },
            outcome,
        }
    }
    #[test]
    fn exact_result_failure_parity_and_inert_optional_candidate() {
        let reference = context();
        let device = Context {
            device_revision: [11; 16],
            ..reference
        };
        let run = |optional, basis, cancelled, allowance, a, b| {
            parity(
                Request {
                    reference,
                    device,
                    optional,
                    current_release_basis: basis,
                    cancelled,
                    allowance,
                },
                evidence(reference, Kind::Reference, a),
                evidence(device, Kind::Accelerated, b),
            )
        };
        let a = Outcome::Value(b"A");
        let b = Outcome::Value(b"B");
        assert_eq!(
            run(true, Some(reference), false, 3, a, a),
            Ok(Parity::Observed)
        );
        assert_eq!(
            run(true, Some(reference), false, 3, a, b),
            Ok(Parity::Quarantine {
                device,
                reference_candidate: Some(a)
            })
        );
        assert_eq!(
            run(false, Some(reference), false, 3, a, b),
            Ok(Parity::Quarantine {
                device,
                reference_candidate: None
            })
        );
        assert_eq!(
            run(true, Some(device), false, 3, a, b),
            Ok(Parity::Quarantine {
                device,
                reference_candidate: None
            })
        );
        assert_eq!(
            run(true, Some(reference), true, 0, a, b),
            Err(Refusal::Cancelled)
        );
        assert_eq!(
            run(true, Some(reference), false, 2, a, b),
            Err(Refusal::Work)
        );
        let failure = Outcome::Failure {
            code: 5,
            args: b"x",
        };
        assert_eq!(
            run(false, None, false, 3, failure, failure),
            Ok(Parity::Observed)
        );
        assert_eq!(
            run(false, None, false, 3, a, failure),
            Ok(Parity::Quarantine {
                device,
                reference_candidate: None
            })
        );
        assert_eq!(
            run(
                false,
                None,
                false,
                3,
                failure,
                Outcome::Failure {
                    code: 5,
                    args: b"y"
                }
            ),
            Ok(Parity::Quarantine {
                device,
                reference_candidate: None
            })
        );
    }
    #[test]
    fn scope_and_qualification_refused_before_outcome() {
        let reference = context();
        let device = Context {
            device_revision: [11; 16],
            ..reference
        };
        let mut d = evidence(device, Kind::Accelerated, Outcome::Value(b"B"));
        d.fact.current = false;
        assert_eq!(
            parity(
                Request {
                    reference,
                    device,
                    optional: true,
                    current_release_basis: Some(reference),
                    cancelled: false,
                    allowance: 0
                },
                evidence(reference, Kind::Reference, Outcome::Value(b"A")),
                d
            ),
            Err(Refusal::Unavailable)
        );
    }
}
