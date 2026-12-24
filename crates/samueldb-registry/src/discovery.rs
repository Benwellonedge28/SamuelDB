//! REG0 passive normalized discovery observation. No live provider enrollment,
//! origin verification, clock, connection or registry mutation.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Context {
    pub(crate) issuer: [u8; 16],
    pub(crate) scope: [u8; 16],
    pub(crate) generation: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RawObservation {
    pub(crate) context: Context,
    pub(crate) candidate: [u8; 16],
    pub(crate) locator: [u8; 16],
    pub(crate) observed: u64,
    pub(crate) valid_through: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Normalized(RawObservation);
impl Normalized {
    pub(crate) const fn observation(&self) -> RawObservation {
        self.0
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Refusal {
    Invalid,
    Foreign,
    Unverified,
    NotCurrent,
}
pub(crate) fn normalize(
    expected: Context,
    received: RawObservation,
    origin_verified: bool,
    current: u64,
) -> Result<Normalized, Refusal> {
    if expected.issuer == [0; 16]
        || expected.scope == [0; 16]
        || received.context.issuer == [0; 16]
        || received.context.scope == [0; 16]
        || received.candidate == [0; 16]
    {
        return Err(Refusal::Invalid);
    }
    if expected != received.context {
        return Err(Refusal::Foreign);
    }
    // This supplied independent fact is required but never created here.
    if !origin_verified {
        return Err(Refusal::Unverified);
    }
    if received.observed > current || current > received.valid_through {
        return Err(Refusal::NotCurrent);
    }
    Ok(Normalized(received))
}

#[cfg(test)]
mod tests {
    use super::*;
    const CTX: Context = Context {
        issuer: [1; 16],
        scope: [2; 16],
        generation: 3,
    };
    const FACT: RawObservation = RawObservation {
        context: CTX,
        candidate: [4; 16],
        locator: [5; 16],
        observed: 5,
        valid_through: 10,
    };
    #[test]
    fn strict_context_and_reused_locator() {
        let a = normalize(CTX, FACT, true, 8).unwrap();
        let b = normalize(
            CTX,
            RawObservation {
                candidate: [6; 16],
                ..FACT
            },
            true,
            8,
        )
        .unwrap();
        assert_ne!(a, b);
        assert_eq!(a.observation().locator, b.observation().locator);
        assert_eq!(a.observation(), FACT);
        assert_eq!(
            normalize(
                Context {
                    generation: 4,
                    ..CTX
                },
                FACT,
                true,
                8
            ),
            Err(Refusal::Foreign)
        );
        assert_eq!(normalize(CTX, FACT, false, 8), Err(Refusal::Unverified));
        assert_eq!(normalize(CTX, FACT, true, 11), Err(Refusal::NotCurrent));
        assert_eq!(normalize(CTX, FACT, true, 4), Err(Refusal::NotCurrent));
        assert_eq!(
            normalize(
                CTX,
                RawObservation {
                    candidate: [0; 16],
                    ..FACT
                },
                true,
                8
            ),
            Err(Refusal::Invalid)
        );
    }
    #[test]
    fn exhaustive_small_interval_oracle() {
        for start in 0..=5 {
            for end in 0..=5 {
                for current in 0..=5 {
                    let actual = normalize(
                        CTX,
                        RawObservation {
                            observed: start,
                            valid_through: end,
                            ..FACT
                        },
                        true,
                        current,
                    );
                    assert_eq!(actual.is_ok(), start <= current && current <= end);
                }
            }
        }
    }
}
