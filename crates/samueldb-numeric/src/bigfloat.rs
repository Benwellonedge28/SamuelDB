//! BF-LOCAL1 finite binary context, exact Rational operation then one rounding.
//! No public P003 type, NaN, infinity, signed zero, subnormal or wire encoding.
use crate::{
    integer_add, integer_cmp, integer_div_rem, integer_sub, limb, precision,
    rounding::{decide_increment, RoundMode},
    BigInt, BigRational, Sign,
};
use core::cmp::Ordering;
use samueldb_error::Result;
use samueldb_resource::{Dimension, RequestGrant};
type Rat<'a> = BigRational<'a>;
struct Context<'s, 'a> {
    p: &'s BigInt<'a>,
    min: &'s BigInt<'a>,
    max: &'s BigInt<'a>,
    mode: RoundMode,
}
#[allow(clippy::large_enum_variant)] // exact inline owner; no uncharged Box
enum LocalBF<'s, 'a> {
    Zero(&'s Context<'s, 'a>),
    Finite {
        context: &'s Context<'s, 'a>,
        sign: Sign,
        significand: BigInt<'a>,
        exponent: BigInt<'a>,
    },
}
#[derive(Debug, PartialEq, Eq)]
struct LocalStatus {
    inexact: bool,
    rounded: bool,
}
fn bits(v: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<u64> {
    g.consume_work(1)?;
    match v.limbs().last() {
        None => Ok(0),
        Some(top) => precision::units(v.limbs().len() - 1)?
            .checked_mul(32)
            .and_then(|n| n.checked_add(u64::from(32 - top.leading_zeros())))
            .ok_or_else(precision::overflow),
    }
}
fn checked_shift<'a>(
    v: &BigInt<'_>,
    count: &BigInt<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<BigInt<'a>> {
    g.consume_work(1)?;
    if count.sign() == Sign::Negative {
        return Err(precision::corrupt());
    }
    if v.is_zero() {
        return Ok(BigInt::zero());
    }
    // Compare exact count to policy memory capacity before native conversion, then prove
    // complete physical output span; no arbitrary precision ceiling.
    let available = g
        .held()
        .get(Dimension::MemoryBytes)
        .min(g.held().get(Dimension::RetainedBytes));
    let bound = BigInt::from_u64(available.saturating_mul(8), g)?;
    let cmp = integer_cmp(count, &bound, g);
    bound.release_checked()?;
    if cmp? == Ordering::Greater {
        return Err(precision::exhausted());
    }
    precision::work(g, count.limbs().len())?;
    let count = count
        .as_nonnegative_u64()
        .ok_or_else(precision::exhausted)?;
    let base = usize::try_from(count / 32).map_err(|_| precision::overflow())?;
    let tail = (count % 32) as u32;
    let n = v
        .limbs()
        .len()
        .checked_add(base)
        .and_then(|n| n.checked_add(usize::from(tail != 0)))
        .ok_or_else(precision::overflow)?;
    let mut out = limb::allocate(g, n)?;
    let mut carry = 0u64;
    for (i, &word) in v.limbs().iter().enumerate() {
        g.consume_work(1)?;
        let shifted = (u64::from(word) << tail) | carry;
        out.as_mut_slice()[base + i] = shifted as u32;
        carry = shifted >> 32;
    }
    if tail != 0 {
        out.as_mut_slice()[n - 1] = carry as u32;
    }
    BigInt::from_private(v.sign(), out, g)
}
fn signed_count<'a>(bits_a: u64, bits_b: u64, g: &mut RequestGrant<'a>) -> Result<BigInt<'a>> {
    let left = BigInt::from_u64(bits_a, g)?;
    let right = match BigInt::from_u64(bits_b, g) {
        Ok(v) => v,
        Err(e) => {
            left.release_checked()?;
            return Err(e);
        }
    };
    let result = integer_sub(&left, &right, g);
    left.release_checked().and(right.release_checked())?;
    result
}
fn with_int<'a, T>(
    v: BigInt<'a>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&BigInt<'a>, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    let r = f(&v, g);
    v.release_checked()?;
    r
}
fn with_rat<'a, T>(
    v: Rat<'a>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&Rat<'a>, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    let r = f(&v, g);
    v.release_checked()?;
    r
}
fn one<'a>(g: &mut RequestGrant<'a>) -> Result<BigInt<'a>> {
    BigInt::from_u64(1, g)
}
impl Context<'_, '_> {
    fn validate(&self, g: &mut RequestGrant<'_>) -> Result<()> {
        g.consume_work(1)?;
        if self.p.sign() != Sign::Positive
            || self.p.limbs() == [1]
            || integer_cmp(self.min, self.max, g)? == Ordering::Greater
        {
            return Err(precision::invalid());
        }
        Ok(())
    }
    fn top(&self, e: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<()> {
        if integer_cmp(e, self.min, g)? == Ordering::Less
            || integer_cmp(e, self.max, g)? == Ordering::Greater
        {
            return Err(precision::invalid());
        }
        Ok(())
    }
}
impl<'s, 'a> LocalBF<'s, 'a> {
    fn release_checked(self) -> Result<()> {
        match self {
            Self::Zero(_) => Ok(()),
            Self::Finite {
                significand,
                exponent,
                ..
            } => significand
                .release_checked()
                .and(exponent.release_checked()),
        }
    }
    fn validate(&self, c: &Context<'_, '_>, g: &mut RequestGrant<'a>) -> Result<()> {
        c.validate(g)?;
        g.consume_work(1)?;
        let original = match self {
            Self::Zero(context) | Self::Finite { context, .. } => *context,
        };
        if !core::ptr::eq(original, c) {
            return Err(precision::invalid());
        }
        let Self::Finite {
            sign,
            significand,
            exponent,
            ..
        } = self
        else {
            return Ok(());
        };
        g.consume_work(1)?;
        if *sign == Sign::Zero
            || significand.sign() != Sign::Positive
            || significand.limbs().first().is_none_or(|v| v & 1 == 0)
        {
            return Err(precision::invalid());
        }
        let width = bits(significand, g)?;
        let width_int = BigInt::from_u64(width, g)?;
        let cmp = integer_cmp(&width_int, c.p, g);
        width_int.release_checked()?;
        if cmp? == Ordering::Greater {
            return Err(precision::invalid());
        }
        let adjust = BigInt::from_u64(width - 1, g)?;
        let top = with_int(adjust, g, |v, g| integer_add(exponent, v, g))?;
        with_int(top, g, |v, g| c.top(v, g))
    }
    fn exact_rational(
        &self,
        c: &Context<'_, '_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Rat<'a>> {
        ck()?;
        self.validate(c, g)?;
        let Self::Finite {
            sign,
            significand,
            exponent,
            ..
        } = self
        else {
            let d = one(g)?;
            return Rat::from_canonical_parts(BigInt::zero(), d, g);
        };
        // odd significand and dyadic denominator are already reduced.
        let (n, d) = if exponent.sign() == Sign::Negative {
            let count = exponent.abs_copy(g)?;
            let unit = one(g)?;
            let shifted = with_int(count, g, |count, g| {
                with_int(unit, g, |u, g| checked_shift(u, count, g))
            })?;
            let n = match significand.copy_charged(g).and_then(|x| x.with_sign(*sign)) {
                Ok(v) => v,
                Err(e) => {
                    shifted.release_checked()?;
                    return Err(e);
                }
            };
            (n, shifted)
        } else {
            let n = checked_shift(significand, exponent, g)?.with_sign(*sign)?;
            let d = match one(g) {
                Ok(d) => d,
                Err(e) => {
                    n.release_checked()?;
                    return Err(e);
                }
            };
            (n, d)
        };
        if let Err(e) = ck() {
            n.release_checked().and(d.release_checked())?;
            return Err(e);
        }
        Rat::from_canonical_parts(n, d, g)
    }
}
fn estimate<'a>(n: &BigInt<'_>, d: &BigInt<'_>, g: &mut RequestGrant<'a>) -> Result<BigInt<'a>> {
    let nb = bits(n, g)?;
    let db = bits(d, g)?;
    let e0 = signed_count(nb, db, g)?;
    let comparison = if e0.sign() == Sign::Negative {
        let s = e0.abs_copy(g)?;
        let scaled = with_int(s, g, |s, g| checked_shift(n, s, g))?;
        with_int(scaled, g, |v, g| integer_cmp(v, d, g))
    } else {
        let scaled = checked_shift(d, &e0, g)?;
        with_int(scaled, g, |v, g| integer_cmp(n, v, g))
    };
    let comparison = match comparison {
        Ok(v) => v,
        Err(e) => {
            e0.release_checked()?;
            return Err(e);
        }
    };
    if comparison == Ordering::Less {
        let u = one(g)?;
        let e = integer_sub(&e0, &u, g);
        e0.release_checked().and(u.release_checked())?;
        e
    } else {
        Ok(e0)
    }
}
fn quantum<'a>(e: &BigInt<'_>, p: &BigInt<'_>, g: &mut RequestGrant<'a>) -> Result<BigInt<'a>> {
    let u = one(g)?;
    let delta = with_int(u, g, |v, g| integer_sub(p, v, g))?;
    with_int(delta, g, |v, g| integer_sub(e, v, g))
}
fn round<'s, 'a>(
    value: &Rat<'_>,
    c: &'s Context<'s, 'a>,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<(LocalBF<'s, 'a>, LocalStatus)> {
    ck()?;
    c.validate(g)?;
    g.consume_work(1)?;
    if value.numerator().is_zero() {
        ck()?;
        return Ok((
            LocalBF::Zero(c),
            LocalStatus {
                inexact: false,
                rounded: false,
            },
        ));
    }
    let sign = value.numerator().sign();
    let n = value.numerator().abs_copy(g)?;
    with_int(n, g, |n, g| {
        let d = value.denominator();
        let e = estimate(n, d, g)?;
        let t = with_int(e, g, |e, g| {
            c.top(e, g)?;
            quantum(e, c.p, g)
        })?;
        with_int(t, g, |t, g| {
            ck()?;
            let (q, r, den) = if t.sign() == Sign::Negative {
                let count = t.abs_copy(g)?;
                let scaled = with_int(count, g, |v, g| checked_shift(n, v, g))?;
                let pair = with_int(scaled, g, |v, g| integer_div_rem(v, d, g))?;
                (pair.0, pair.1, d.copy_charged(g)?)
            } else {
                let den = checked_shift(d, t, g)?;
                let pair = match integer_div_rem(n, &den, g) {
                    Ok(v) => v,
                    Err(e) => {
                        den.release_checked()?;
                        return Err(e);
                    }
                };
                (pair.0, pair.1, den)
            };
            let decision = decide_increment(&q, &r, &den, sign == Sign::Negative, c.mode, g, ck);
            r.release_checked().and(den.release_checked())?;
            let decision = match decision {
                Ok(v) => v,
                Err(e) => {
                    q.release_checked()?;
                    return Err(e);
                }
            };
            let q = if decision.increment {
                let u = one(g)?;
                let result = integer_add(&q, &u, g);
                q.release_checked().and(u.release_checked())?;
                result?
            } else {
                q
            };
            let mut scratch = limb::allocate(g, q.limbs().len())?;
            let normalized = (|| {
                precision::work(g, q.limbs().len())?;
                scratch.as_mut_slice().copy_from_slice(q.limbs());
                limb::strip_factors(&mut scratch, 2, g)
            })();
            q.release_checked()?;
            let removed = match normalized {
                Ok(v) => v,
                Err(e) => {
                    scratch.release_checked()?;
                    return Err(e);
                }
            };
            let significand = BigInt::from_private(Sign::Positive, scratch, g)?;
            let count = BigInt::from_u64(removed, g)?;
            let exponent = match with_int(count, g, |v, g| integer_add(t, v, g)) {
                Ok(v) => v,
                Err(e) => {
                    significand.release_checked()?;
                    return Err(e);
                }
            };
            let result = LocalBF::Finite {
                context: c,
                sign,
                significand,
                exponent,
            };
            if let Err(e) = result.validate(c, g).and_then(|()| ck()) {
                result.release_checked()?;
                return Err(e);
            }
            Ok((
                result,
                LocalStatus {
                    inexact: decision.inexact,
                    rounded: decision.inexact,
                },
            ))
        })
    })
}
#[derive(Clone, Copy)]
enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}
fn operation<'s, 'a>(
    a: &LocalBF<'s, 'a>,
    b: &LocalBF<'s, 'a>,
    op: Operation,
    c: &'s Context<'s, 'a>,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<(LocalBF<'s, 'a>, LocalStatus)> {
    ck()?;
    a.validate(c, g)?;
    b.validate(c, g)?;
    if matches!(op, Operation::Divide) && matches!(b, LocalBF::Zero(_)) {
        return Err(precision::division_zero());
    }
    let x = a.exact_rational(c, g, ck)?;
    with_rat(x, g, |x, g| {
        let y = b.exact_rational(c, g, ck)?;
        with_rat(y, g, |y, g| {
            let exact = match op {
                Operation::Add => x.add(y, g),
                Operation::Multiply => x.mul(y, g),
                Operation::Divide => x.div(y, g),
                Operation::Subtract => {
                    let n = y.numerator().copy_charged(g)?;
                    let sign = n.sign().negated();
                    let n = n.with_sign(sign)?;
                    let d = y.denominator().copy_charged(g)?;
                    let neg = Rat::from_canonical_parts(n, d, g)?;
                    with_rat(neg, g, |y, g| x.add(y, g))
                }
            }?;
            with_rat(exact, g, |v, g| round(v, c, g, ck))
        })
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    fn fraction<'a>(n: i64, d: u64, g: &mut RequestGrant<'a>) -> Rat<'a> {
        let a = BigInt::from_i64(n, g).unwrap();
        let b = BigInt::from_u64(d, g).unwrap();
        let r = Rat::new(&a, &b, g).unwrap();
        a.release_checked().unwrap();
        b.release_checked().unwrap();
        r
    }
    fn assert_bf(v: &LocalBF<'_, '_>, m: u32, e: i64, sign: Sign) {
        let LocalBF::Finite {
            sign: s,
            significand,
            exponent,
            ..
        } = v
        else {
            panic!("finite")
        };
        assert_eq!(*s, sign);
        assert_eq!(significand.limbs(), &[m]);
        assert_eq!(
            exponent.sign(),
            if e < 0 {
                Sign::Negative
            } else if e == 0 {
                Sign::Zero
            } else {
                Sign::Positive
            }
        );
        if e != 0 {
            assert_eq!(exponent.limbs(), &[e.unsigned_abs() as u32])
        }
    }
    #[test]
    fn bf01_exact_lattice_and_bounded_refusals() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000000)
            .with(Dimension::RetainedBytes, 1000000)
            .with(Dimension::WorkUnits, 10000000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let mut ck = || Ok(());
        let p = BigInt::from_u64(3, &mut g).unwrap();
        let min = BigInt::from_i64(-5, &mut g).unwrap();
        let max = BigInt::from_u64(5, &mut g).unwrap();
        let c = Context {
            p: &p,
            min: &min,
            max: &max,
            mode: RoundMode::HalfEven,
        };
        for (n, d, m, e, flag) in [
            (13, 8, 3, -1, true),
            (15, 8, 1, 1, true),
            (7, 4, 7, -2, false),
            (-13, 8, 3, -1, true),
            (-15, 8, 1, 1, true),
        ] {
            let input = fraction(n, d, &mut g);
            let (v, status) = round(&input, &c, &mut g, &mut ck).unwrap();
            assert_bf(
                &v,
                m,
                e,
                if n < 0 {
                    Sign::Negative
                } else {
                    Sign::Positive
                },
            );
            assert_eq!(
                status,
                LocalStatus {
                    inexact: flag,
                    rounded: flag
                }
            );
            v.release_checked().unwrap();
            input.release_checked().unwrap();
        }
        let zero = BigInt::zero();
        let c2 = Context {
            p: &p,
            min: &min,
            max: &zero,
            mode: RoundMode::HalfEven,
        };
        let input = fraction(15, 8, &mut g);
        assert!(round(&input, &c2, &mut g, &mut ck).is_err());
        input.release_checked().unwrap();
        let min2 = BigInt::from_i64(-2, &mut g).unwrap();
        let c3 = Context {
            p: &p,
            min: &min2,
            max: &max,
            mode: RoundMode::HalfEven,
        };
        let input = fraction(1, 8, &mut g);
        assert!(round(&input, &c3, &mut g, &mut ck).is_err());
        input.release_checked().unwrap();
        let a = fraction(3, 2, &mut g);
        let b = fraction(1, 4, &mut g);
        let (a_bf, _) = round(&a, &c, &mut g, &mut ck).unwrap();
        let (b_bf, _) = round(&b, &c, &mut g, &mut ck).unwrap();
        let (result, status) =
            operation(&a_bf, &b_bf, Operation::Add, &c, &mut g, &mut ck).unwrap();
        assert_bf(&result, 7, -2, Sign::Positive);
        assert!(!status.inexact);
        result.release_checked().unwrap();
        let (result, status) =
            operation(&a_bf, &a_bf, Operation::Multiply, &c, &mut g, &mut ck).unwrap();
        assert_bf(&result, 1, 1, Sign::Positive);
        assert!(status.inexact);
        result.release_checked().unwrap();
        let (result, _) =
            operation(&a_bf, &b_bf, Operation::Subtract, &c, &mut g, &mut ck).unwrap();
        assert_bf(&result, 5, -2, Sign::Positive);
        result.release_checked().unwrap();
        // Same numeric shape under a different context object is not the
        // original immutable context witness.
        assert!(operation(&a_bf, &b_bf, Operation::Add, &c2, &mut g, &mut ck).is_err());
        let negative = fraction(-13, 8, &mut g);
        for (mode, m, e) in [
            (RoundMode::Floor, 7, -2),
            (RoundMode::Ceiling, 3, -1),
            (RoundMode::HalfAway, 7, -2),
        ] {
            let other = Context {
                p: &p,
                min: &min,
                max: &max,
                mode,
            };
            let (v, status) = round(&negative, &other, &mut g, &mut ck).unwrap();
            assert_bf(&v, m, e, Sign::Negative);
            assert!(status.inexact);
            v.release_checked().unwrap();
        }
        let mut calls = 0;
        let stopped = round(&negative, &c, &mut g, &mut || {
            calls += 1;
            if calls == 5 {
                Err(samueldb_error::G1vError::refusal(
                    samueldb_error::ErrorCode::Cancelled,
                    samueldb_error::OperationPhase::Validation,
                ))
            } else {
                Ok(())
            }
        });
        assert_eq!(
            stopped.err().unwrap().code(),
            samueldb_error::ErrorCode::Cancelled
        );
        negative.release_checked().unwrap();
        assert!(operation(
            &a_bf,
            &LocalBF::Zero(&c),
            Operation::Divide,
            &c,
            &mut g,
            &mut ck
        )
        .is_err());
        let (result, _) = operation(&a_bf, &b_bf, Operation::Divide, &c, &mut g, &mut ck).unwrap();
        assert_bf(&result, 3, 1, Sign::Positive);
        result.release_checked().unwrap();
        for v in [a_bf, b_bf] {
            v.release_checked().unwrap()
        }
        for v in [a, b] {
            v.release_checked().unwrap()
        }
        for v in [p, min, max, min2] {
            v.release_checked().unwrap()
        }
        assert_eq!(l.snapshot().unwrap().held(), g.held());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
