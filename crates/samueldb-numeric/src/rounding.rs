//! RND-Q1 private exact increment decision. No rounded value construction,
//! external mode identity, codec, or public quantization activation.
use crate::{integer_cmp, integer_sub, precision, BigInt, Sign};
use core::cmp::Ordering;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

#[derive(Clone, Copy)]
pub(super) enum RoundMode {
    TowardZero,
    Floor,
    Ceiling,
    HalfEven,
    HalfAway,
}
#[derive(Debug, PartialEq, Eq)]
pub(super) struct RoundDecision {
    pub(super) increment: bool,
    pub(super) inexact: bool,
}
pub(super) fn decide_increment(
    q: &BigInt<'_>,
    r: &BigInt<'_>,
    d: &BigInt<'_>,
    negative: bool,
    mode: RoundMode,
    g: &mut RequestGrant<'_>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<RoundDecision> {
    checkpoint()?;
    g.consume_work(3)?;
    if q.sign() == Sign::Negative || r.sign() == Sign::Negative || d.sign() != Sign::Positive {
        return Err(precision::invalid());
    }
    if integer_cmp(r, d, g)? != Ordering::Less {
        return Err(precision::invalid());
    }
    let inexact = !r.is_zero();
    let increment = if !inexact {
        false
    } else {
        match mode {
            RoundMode::TowardZero => false,
            RoundMode::Floor => negative,
            RoundMode::Ceiling => !negative,
            RoundMode::HalfEven | RoundMode::HalfAway => {
                checkpoint()?;
                let midpoint = integer_sub(d, r, g)?;
                let cmp = integer_cmp(r, &midpoint, g);
                midpoint.release_checked()?;
                match cmp? {
                    Ordering::Less => false,
                    Ordering::Greater => true,
                    Ordering::Equal => {
                        if matches!(mode, RoundMode::HalfAway) {
                            true
                        } else {
                            g.consume_work(1)?;
                            q.limbs().first().is_some_and(|v| v & 1 == 1)
                        }
                    }
                }
            }
        }
    };
    checkpoint()?;
    Ok(RoundDecision { increment, inexact })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::{ErrorCode, G1vError, OperationPhase};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const MODES: [RoundMode; 5] = [
        RoundMode::TowardZero,
        RoundMode::Floor,
        RoundMode::Ceiling,
        RoundMode::HalfEven,
        RoundMode::HalfAway,
    ];
    fn bounds(n: u64, w: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::InputBytes, 1024)
            .with(Dimension::WorkUnits, w)
    }
    #[test]
    fn qd01_exhaustive_integer_oracle() {
        let b = bounds(100000, 1000000);
        let l = ResourceLedger::new(b);
        let mut g = l.admit(Estimate::known(b)).unwrap();
        let mut count = 0;
        for q in 0..8 {
            for d in 1..10 {
                for r in 0..d {
                    for negative in [false, true] {
                        let a = BigInt::from_u64(q, &mut g).unwrap();
                        let b = BigInt::from_u64(r, &mut g).unwrap();
                        let c = BigInt::from_u64(d, &mut g).unwrap();
                        for mode in MODES {
                            let oracle = r != 0
                                && match mode {
                                    RoundMode::TowardZero => false,
                                    RoundMode::Floor => negative,
                                    RoundMode::Ceiling => !negative,
                                    RoundMode::HalfAway => 2 * r >= d,
                                    RoundMode::HalfEven => 2 * r > d || (2 * r == d && q % 2 == 1),
                                };
                            assert_eq!(
                                decide_increment(
                                    &a,
                                    &b,
                                    &c,
                                    negative,
                                    mode,
                                    &mut g,
                                    &mut || Ok(())
                                )
                                .unwrap(),
                                RoundDecision {
                                    increment: oracle,
                                    inexact: r != 0
                                }
                            );
                            count += 1;
                        }
                        a.release_checked().unwrap();
                        b.release_checked().unwrap();
                        c.release_checked().unwrap();
                    }
                }
            }
        }
        assert_eq!(count, 3600);
        assert_eq!(l.snapshot().unwrap().held(), g.held());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn qd02_wide_ties_qd03_invalid_cancellation_and_scratch() {
        let b = bounds(10000, 100000);
        let l = ResourceLedger::new(b);
        let mut g = l.admit(Estimate::known(b)).unwrap();
        let q = BigInt::from_limbs(Sign::Positive, &[1, 0, 0, 0, 1], &mut g).unwrap();
        let even = BigInt::from_limbs(Sign::Positive, &[0, 0, 0, 0, 1], &mut g).unwrap();
        let r = BigInt::from_limbs(Sign::Positive, &[0, 0, 0, 0, 2], &mut g).unwrap();
        let d = BigInt::from_limbs(Sign::Positive, &[0, 0, 0, 0, 4], &mut g).unwrap();
        assert!(
            decide_increment(
                &q,
                &r,
                &d,
                true,
                RoundMode::HalfEven,
                &mut g,
                &mut || Ok(())
            )
            .unwrap()
            .increment
        );
        assert!(
            !decide_increment(
                &even,
                &r,
                &d,
                true,
                RoundMode::HalfEven,
                &mut g,
                &mut || Ok(())
            )
            .unwrap()
            .increment
        );
        let z = BigInt::zero();
        let one = BigInt::from_u64(1, &mut g).unwrap();
        let neg = BigInt::from_i64(-1, &mut g).unwrap();
        for m in MODES {
            assert_eq!(
                decide_increment(&z, &z, &one, true, m, &mut g, &mut || Ok(())).unwrap(),
                RoundDecision {
                    increment: false,
                    inexact: false
                }
            );
            for (a, b, c) in [
                (&neg, &r, &d),
                (&q, &neg, &d),
                (&q, &r, &z),
                (&q, &r, &neg),
                (&q, &d, &d),
            ] {
                assert_eq!(
                    decide_increment(a, b, c, true, m, &mut g, &mut || Ok(()))
                        .unwrap_err()
                        .code(),
                    ErrorCode::InvalidValue
                );
            }
        }
        let lim = bounds(0, 100);
        let other = ResourceLedger::new(lim);
        let mut only = other.admit(Estimate::known(lim)).unwrap();
        assert!(
            decide_increment(
                &q,
                &r,
                &d,
                true,
                RoundMode::Floor,
                &mut only,
                &mut || Ok(())
            )
            .unwrap()
            .increment
        );
        assert_eq!(
            decide_increment(
                &q,
                &r,
                &d,
                true,
                RoundMode::HalfEven,
                &mut only,
                &mut || Ok(())
            )
            .unwrap_err()
            .code(),
            ErrorCode::ResourceExhausted
        );
        only.release_checked().unwrap();
        let mut count = 0;
        assert_eq!(
            decide_increment(&q, &r, &d, true, RoundMode::HalfEven, &mut g, &mut || {
                count += 1;
                if count == 3 {
                    Err(G1vError::refusal(
                        ErrorCode::Cancelled,
                        OperationPhase::Validation,
                    ))
                } else {
                    Ok(())
                }
            })
            .unwrap_err()
            .code(),
            ErrorCode::Cancelled
        );
        for v in [q, even, r, d, one, neg] {
            v.release_checked().unwrap();
        }
        assert_eq!(l.snapshot().unwrap().held(), g.held());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
