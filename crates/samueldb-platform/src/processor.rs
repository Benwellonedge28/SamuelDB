//! PLAT0 inert exact-context path qualification, no CPU/device execution.
#![forbid(unsafe_code)]

/// All identity dimensions are owner-supplied opaque fixture facts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Semantics {
    pub(crate) scope: [u8; 16],
    pub(crate) operation: [u8; 16],
    pub(crate) operation_version: u64,
    pub(crate) operand_domain: [u8; 16],
    pub(crate) numeric_context: [u8; 32],
    pub(crate) resource_profile: [u8; 16],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Context {
    pub(crate) semantics: Semantics,
    pub(crate) provider_build: [u8; 32],
    pub(crate) device_revision: [u8; 16],
    pub(crate) driver_revision: [u8; 16],
    pub(crate) capability_digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    Reference,
    Accelerated,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PathFact {
    pub(crate) context: Context,
    pub(crate) kind: Kind,
    pub(crate) qualified: bool,
    pub(crate) current: bool,
}
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Refusal {
    Work,
    Unavailable,
    Ambiguous,
    Cancelled,
}
pub(crate) fn select(
    requested: Context,
    kind: Kind,
    paths: &[PathFact],
    allowance: u64,
    cancelled: bool,
) -> Result<usize, Refusal> {
    if cancelled {
        return Err(Refusal::Cancelled);
    }
    if u64::try_from(paths.len()).map_err(|_| Refusal::Work)? > allowance {
        return Err(Refusal::Work);
    }
    let mut index = None;
    let mut ambiguous = false;
    for (i, fact) in paths.iter().enumerate() {
        if fact.context == requested && fact.kind == kind && fact.qualified && fact.current {
            if index.is_some() {
                ambiguous = true;
            } else {
                index = Some(i);
            }
        }
    }
    if ambiguous {
        Err(Refusal::Ambiguous)
    } else {
        index.ok_or(Refusal::Unavailable)
    }
}
#[cfg(test)]
pub(crate) fn context() -> Context {
    Context {
        semantics: Semantics {
            scope: [1; 16],
            operation: [2; 16],
            operation_version: 3,
            operand_domain: [4; 16],
            numeric_context: [5; 32],
            resource_profile: [6; 16],
        },
        provider_build: [7; 32],
        device_revision: [8; 16],
        driver_revision: [9; 16],
        capability_digest: [10; 32],
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_context_no_fallback_and_full_duplicate_check() {
        let c = context();
        let valid = PathFact {
            context: c,
            kind: Kind::Accelerated,
            qualified: true,
            current: true,
        };
        let reference = PathFact {
            kind: Kind::Reference,
            ..valid
        };
        let stale = PathFact {
            current: false,
            ..valid
        };
        let altered = PathFact {
            context: Context {
                semantics: Semantics {
                    numeric_context: [99; 32],
                    ..c.semantics
                },
                ..c
            },
            ..valid
        };
        assert_eq!(
            select(
                c,
                Kind::Accelerated,
                &[reference, altered, stale, valid],
                4,
                false
            ),
            Ok(3)
        );
        assert_eq!(
            select(c, Kind::Accelerated, &[reference, altered, stale], 3, false),
            Err(Refusal::Unavailable)
        );
        assert_eq!(
            select(c, Kind::Accelerated, &[valid, stale, valid], 3, false),
            Err(Refusal::Ambiguous)
        );
        assert_eq!(
            select(c, Kind::Accelerated, &[valid], 0, false),
            Err(Refusal::Work)
        );
        assert_eq!(
            select(c, Kind::Accelerated, &[valid], 0, true),
            Err(Refusal::Cancelled)
        );
    }
}
