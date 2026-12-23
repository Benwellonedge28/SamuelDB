//! IRAT-LOCAL1 private finite exact rational intervals. No split/unbounded
//! result, rounded endpoint, implicit scalar conversion or public ordering.
use crate::{precision, rational_cmp, BigInt, BigRational, Sign};
use core::cmp::Ordering;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;
type Rat<'a> = BigRational<'a>;
pub(super) struct Bounds<'a> {
    pub(super) lower: Rat<'a>,
    pub(super) upper: Rat<'a>,
    pub(super) include_lower: bool,
    pub(super) include_upper: bool,
}
// Explicit closed inline result shape. Box would create an uncharged allocation;
// all variable-width endpoint backing is already Resource-owned.
#[allow(clippy::large_enum_variant)]
pub(super) enum FiniteInterval<'a> {
    Empty,
    Bounds(Bounds<'a>),
}
// Same fixed envelope, with a distinct no-payload mathematical disposition.
#[allow(clippy::large_enum_variant)]
enum UnionResult<'a> {
    Single(FiniteInterval<'a>),
    DisjointResult,
}
fn copy<'a>(r: &Rat<'_>, g: &mut RequestGrant<'a>, negative: bool) -> Result<Rat<'a>> {
    let mut n = r.numerator().copy_charged(g)?;
    if negative {
        let s = n.sign().negated();
        n = n.with_sign(s)?;
    }
    let d = match r.denominator().copy_charged(g) {
        Ok(d) => d,
        Err(e) => {
            n.release_checked()?;
            return Err(e);
        }
    };
    Rat::from_canonical_parts(n, d, g)
}
fn sub<'a>(a: &Rat<'_>, b: &Rat<'_>, g: &mut RequestGrant<'a>) -> Result<Rat<'a>> {
    let neg = copy(b, g, true)?;
    let result = a.add(&neg, g);
    neg.release_checked()?;
    result
}
fn one<'a>(g: &mut RequestGrant<'a>) -> Result<Rat<'a>> {
    let n = BigInt::from_u64(1, g)?;
    let d = match BigInt::from_u64(1, g) {
        Ok(d) => d,
        Err(e) => {
            n.release_checked()?;
            return Err(e);
        }
    };
    Rat::from_canonical_parts(n, d, g)
}
// Borrowed endpoint plus inclusion; choose topology under exact comparison.
type End<'s, 'a> = (&'s Rat<'a>, bool);
fn minimum<'s, 'a>(
    a: End<'s, 'a>,
    b: End<'s, 'a>,
    join: bool,
    g: &mut RequestGrant<'_>,
) -> Result<End<'s, 'a>> {
    Ok(match rational_cmp(a.0, b.0, g)? {
        Ordering::Less => a,
        Ordering::Greater => b,
        Ordering::Equal => (a.0, if join { a.1 || b.1 } else { a.1 && b.1 }),
    })
}
fn maximum<'s, 'a>(
    a: End<'s, 'a>,
    b: End<'s, 'a>,
    join: bool,
    g: &mut RequestGrant<'_>,
) -> Result<End<'s, 'a>> {
    Ok(match rational_cmp(a.0, b.0, g)? {
        Ordering::Less => b,
        Ordering::Greater => a,
        Ordering::Equal => (a.0, if join { a.1 || b.1 } else { a.1 && b.1 }),
    })
}
impl Bounds<'_> {
    fn zero_member(&self, g: &mut RequestGrant<'_>) -> Result<bool> {
        g.consume_work(2)?;
        let l = self.lower.numerator().sign();
        let h = self.upper.numerator().sign();
        Ok(
            (l == Sign::Negative || (l == Sign::Zero && self.include_lower))
                && (h == Sign::Positive || (h == Sign::Zero && self.include_upper)),
        )
    }
    fn lower(&self) -> End<'_, '_> {
        (&self.lower, self.include_lower)
    }
    fn upper(&self) -> End<'_, '_> {
        (&self.upper, self.include_upper)
    }
}
impl<'a> FiniteInterval<'a> {
    pub(super) fn release_checked(self) -> Result<()> {
        match self {
            Self::Empty => Ok(()),
            Self::Bounds(b) => b.lower.release_checked().and(b.upper.release_checked()),
        }
    }
    fn finish(result: Self, ck: &mut impl FnMut() -> Result<()>) -> Result<Self> {
        if let Err(e) = ck() {
            result.release_checked()?;
            return Err(e);
        }
        Ok(result)
    }
    fn stage(
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
        il: bool,
        ih: bool,
        low: impl FnOnce(&mut RequestGrant<'a>) -> Result<Rat<'a>>,
        high: impl FnOnce(&mut RequestGrant<'a>) -> Result<Rat<'a>>,
    ) -> Result<Self> {
        ck()?;
        let lower = low(g)?;
        let upper = match ck().and_then(|()| high(g)) {
            Ok(v) => v,
            Err(e) => {
                lower.release_checked()?;
                return Err(e);
            }
        };
        Self::finish(
            Self::Bounds(Bounds {
                lower,
                upper,
                include_lower: il,
                include_upper: ih,
            }),
            ck,
        )
    }
    pub(super) fn make(
        l: &Rat<'_>,
        h: &Rat<'_>,
        il: bool,
        ih: bool,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        match rational_cmp(l, h, g)? {
            Ordering::Greater => Err(precision::invalid()),
            Ordering::Equal if !il || !ih => Self::finish(Self::Empty, ck),
            _ => Self::stage(g, ck, il, ih, |g| copy(l, g, false), |g| copy(h, g, false)),
        }
    }
    fn copy(&self, g: &mut RequestGrant<'a>, ck: &mut impl FnMut() -> Result<()>) -> Result<Self> {
        match self {
            Self::Empty => Self::finish(Self::Empty, ck),
            Self::Bounds(b) => Self::stage(
                g,
                ck,
                b.include_lower,
                b.include_upper,
                |g| copy(&b.lower, g, false),
                |g| copy(&b.upper, g, false),
            ),
        }
    }
    pub(super) fn contains(
        &self,
        x: &Rat<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<bool> {
        ck()?;
        g.consume_work(1)?;
        let result = match self {
            Self::Empty => false,
            Self::Bounds(b) => {
                let lo = rational_cmp(x, &b.lower, g)?;
                let hi = rational_cmp(x, &b.upper, g)?;
                (lo == Ordering::Greater || (lo == Ordering::Equal && b.include_lower))
                    && (hi == Ordering::Less || (hi == Ordering::Equal && b.include_upper))
            }
        };
        ck()?;
        Ok(result)
    }
    fn intersection(
        &self,
        b: &FiniteInterval<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        let (Self::Bounds(a), FiniteInterval::Bounds(b)) = (self, b) else {
            return Self::finish(Self::Empty, ck);
        };
        let lo = maximum(a.lower(), b.lower(), false, g)?;
        let hi = minimum(a.upper(), b.upper(), false, g)?;
        if rational_cmp(lo.0, hi.0, g)? == Ordering::Greater {
            return Self::finish(Self::Empty, ck);
        }
        Self::make(lo.0, hi.0, lo.1, hi.1, g, ck)
    }
    fn hull(
        &self,
        b: &FiniteInterval<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        match (self, b) {
            (Self::Empty, _) => copy_interval(b, g, ck),
            (_, FiniteInterval::Empty) => self.copy(g, ck),
            (Self::Bounds(a), FiniteInterval::Bounds(b)) => {
                let lo = minimum(a.lower(), b.lower(), true, g)?;
                let hi = maximum(a.upper(), b.upper(), true, g)?;
                Self::stage(
                    g,
                    ck,
                    lo.1,
                    hi.1,
                    |g| copy(lo.0, g, false),
                    |g| copy(hi.0, g, false),
                )
            }
        }
    }
    fn union(
        &self,
        b: &FiniteInterval<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<UnionResult<'a>> {
        ck()?;
        g.consume_work(1)?;
        if let (Self::Bounds(a), FiniteInterval::Bounds(b)) = (self, b) {
            let (earlier, later) = if rational_cmp(&a.lower, &b.lower, g)? == Ordering::Greater {
                (b, a)
            } else {
                (a, b)
            };
            let cmp = rational_cmp(&later.lower, &earlier.upper, g)?;
            if cmp == Ordering::Greater
                || (cmp == Ordering::Equal && !later.include_lower && !earlier.include_upper)
            {
                ck()?;
                return Ok(UnionResult::DisjointResult);
            }
        }
        Ok(UnionResult::Single(self.hull(b, g, ck)?))
    }
    fn add(
        &self,
        b: &FiniteInterval<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        let (Self::Bounds(a), FiniteInterval::Bounds(b)) = (self, b) else {
            return Self::finish(Self::Empty, ck);
        };
        Self::stage(
            g,
            ck,
            a.include_lower && b.include_lower,
            a.include_upper && b.include_upper,
            |g| a.lower.add(&b.lower, g),
            |g| a.upper.add(&b.upper, g),
        )
    }
    fn subtract(
        &self,
        b: &FiniteInterval<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        let (Self::Bounds(a), FiniteInterval::Bounds(b)) = (self, b) else {
            return Self::finish(Self::Empty, ck);
        };
        Self::stage(
            g,
            ck,
            a.include_lower && b.include_upper,
            a.include_upper && b.include_lower,
            |g| sub(&a.lower, &b.upper, g),
            |g| sub(&a.upper, &b.lower, g),
        )
    }
    fn multiply(
        &self,
        b: &FiniteInterval<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        let (Self::Bounds(a), FiniteInterval::Bounds(b)) = (self, b) else {
            return Self::finish(Self::Empty, ck);
        };
        let zero = a.zero_member(g)? || b.zero_member(g)?;
        let mut products: [Option<(Rat<'a>, bool)>; 4] = [None, None, None, None];
        let combinations = [
            (a.lower(), b.lower()),
            (a.lower(), b.upper()),
            (a.upper(), b.lower()),
            (a.upper(), b.upper()),
        ];
        let result = (|| {
            for (slot, (x, y)) in products.iter_mut().zip(combinations) {
                ck()?;
                *slot = Some((x.0.mul(y.0, g)?, x.1 && y.1));
            }
            let mut ends = products
                .iter()
                .filter_map(Option::as_ref)
                .map(|(v, i)| (v, *i));
            let first = ends.next().ok_or_else(precision::corrupt)?;
            let mut lo = first;
            let mut hi = first;
            for e in ends {
                ck()?;
                lo = minimum(lo, e, true, g)?;
                hi = maximum(hi, e, true, g)?
            }
            let il = lo.1 || (zero && lo.0.numerator().is_zero());
            let ih = hi.1 || (zero && hi.0.numerator().is_zero());
            Self::make(lo.0, hi.0, il, ih, g, ck)
        })();
        let mut disposal = Ok(());
        for (v, _) in products.into_iter().flatten() {
            disposal = disposal.and(v.release_checked());
        }
        if let Err(e) = disposal {
            if let Ok(v) = result {
                v.release_checked()?;
            }
            return Err(e);
        }
        result
    }
    fn divide(
        &self,
        b: &FiniteInterval<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        let FiniteInterval::Bounds(b) = b else {
            return Self::finish(Self::Empty, ck);
        };
        if b.zero_member(g)? {
            return Err(precision::division_zero());
        }
        if matches!(self, Self::Empty) {
            return Self::finish(Self::Empty, ck);
        }
        g.consume_work(2)?;
        if b.lower.numerator().is_zero() || b.upper.numerator().is_zero() {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ));
        }
        let unit = one(g)?;
        let reciprocal = Self::stage(
            g,
            ck,
            b.include_upper,
            b.include_lower,
            |g| unit.div(&b.upper, g),
            |g| unit.div(&b.lower, g),
        );
        unit.release_checked()?;
        let reciprocal = reciprocal?;
        let result = self.multiply(&reciprocal, g, ck);
        reciprocal.release_checked()?;
        result
    }
}
// Copy output into a new grant, independent of the original borrowed lifetime.
fn copy_interval<'a>(
    x: &FiniteInterval<'_>,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<FiniteInterval<'a>> {
    match x {
        FiniteInterval::Empty => FiniteInterval::finish(FiniteInterval::Empty, ck),
        FiniteInterval::Bounds(b) => FiniteInterval::stage(
            g,
            ck,
            b.include_lower,
            b.include_upper,
            |g| copy(&b.lower, g, false),
            |g| copy(&b.upper, g, false),
        ),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn bounds(n: u64, w: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::WorkUnits, w)
    }
    fn rat<'a>(n: i64, d: i64, g: &mut RequestGrant<'a>) -> Rat<'a> {
        let n = BigInt::from_i64(n, g).unwrap();
        let d = BigInt::from_i64(d, g).unwrap();
        let r = Rat::new(&n, &d, g).unwrap();
        n.release_checked().unwrap();
        d.release_checked().unwrap();
        r
    }
    fn make<'a>(
        l: i64,
        h: i64,
        il: bool,
        ih: bool,
        g: &mut RequestGrant<'a>,
    ) -> FiniteInterval<'a> {
        let l = rat(l, 1, g);
        let h = rat(h, 1, g);
        let i = FiniteInterval::make(&l, &h, il, ih, g, &mut || Ok(())).unwrap();
        l.release_checked().unwrap();
        h.release_checked().unwrap();
        i
    }
    fn check_rat(x: &Rat<'_>, n: i64, d: u32) {
        assert_eq!(
            x.numerator().sign(),
            if n < 0 {
                Sign::Negative
            } else if n == 0 {
                Sign::Zero
            } else {
                Sign::Positive
            }
        );
        if n == 0 {
            assert!(x.numerator().limbs().is_empty())
        } else {
            assert_eq!(x.numerator().limbs(), &[n.unsigned_abs() as u32])
        }
        assert_eq!(x.denominator().limbs(), &[d]);
    }
    fn check(i: FiniteInterval<'_>, l: (i64, u32), h: (i64, u32), il: bool, ih: bool) {
        let FiniteInterval::Bounds(b) = &i else {
            panic!("unexpected empty")
        };
        check_rat(&b.lower, l.0, l.1);
        check_rat(&b.upper, h.0, h.1);
        assert_eq!((b.include_lower, b.include_upper), (il, ih));
        i.release_checked().unwrap();
    }
    fn single(i: UnionResult<'_>) -> FiniteInterval<'_> {
        let UnionResult::Single(v) = i else {
            panic!("unexpected disjoint")
        };
        v
    }
    #[test]
    fn ir01_06_exact_topology_arithmetic_divisor_precedence() {
        let budget = bounds(1000000, 10000000);
        let l = ResourceLedger::new(budget);
        let mut g = l.admit(Estimate::known(budget)).unwrap();
        let mut ck = || Ok(());
        let one = rat(1, 1, &mut g);
        let two = rat(2, 1, &mut g);
        assert_eq!(
            FiniteInterval::make(&two, &one, true, true, &mut g, &mut ck)
                .err()
                .unwrap()
                .code(),
            ErrorCode::InvalidValue
        );
        assert!(matches!(
            make(1, 1, true, false, &mut g),
            FiniteInterval::Empty
        ));
        check(make(1, 1, true, true, &mut g), (1, 1), (1, 1), true, true);
        let a = make(1, 2, true, false, &mut g);
        assert!(a.contains(&one, &mut g, &mut ck).unwrap());
        assert!(!a.contains(&two, &mut g, &mut ck).unwrap());
        let x = make(0, 1, true, false, &mut g);
        let y = make(1, 2, true, true, &mut g);
        let z = make(1, 2, false, true, &mut g);
        assert!(matches!(
            x.intersection(&y, &mut g, &mut ck).unwrap(),
            FiniteInterval::Empty
        ));
        check(
            single(x.union(&y, &mut g, &mut ck).unwrap()),
            (0, 1),
            (2, 1),
            true,
            true,
        );
        assert!(matches!(
            x.union(&z, &mut g, &mut ck).unwrap(),
            UnionResult::DisjointResult
        ));
        check(
            x.hull(&z, &mut g, &mut ck).unwrap(),
            (0, 1),
            (2, 1),
            true,
            true,
        );
        let e = make(0, 2, false, true, &mut g);
        check(
            single(e.union(&x, &mut g, &mut ck).unwrap()),
            (0, 1),
            (2, 1),
            true,
            true,
        );
        let p = make(1, 3, false, true, &mut g);
        let q = make(2, 4, true, false, &mut g);
        check(
            p.add(&q, &mut g, &mut ck).unwrap(),
            (3, 1),
            (7, 1),
            false,
            false,
        );
        check(
            p.subtract(&q, &mut g, &mut ck).unwrap(),
            (-3, 1),
            (1, 1),
            false,
            true,
        );
        let m = make(-2, 2, false, true, &mut g);
        let n = make(-1, 1, true, true, &mut g);
        check(
            m.multiply(&n, &mut g, &mut ck).unwrap(),
            (-2, 1),
            (2, 1),
            true,
            true,
        );
        let zero = make(0, 0, true, true, &mut g);
        let open = make(1, 2, false, false, &mut g);
        check(
            open.multiply(&zero, &mut g, &mut ck).unwrap(),
            (0, 1),
            (0, 1),
            true,
            true,
        );
        let numer = make(2, 4, true, true, &mut g);
        let denom = make(1, 2, false, true, &mut g);
        check(
            numer.divide(&denom, &mut g, &mut ck).unwrap(),
            (1, 1),
            (4, 1),
            true,
            false,
        );
        let negative = make(-4, -2, true, true, &mut g);
        check(
            numer.divide(&negative, &mut g, &mut ck).unwrap(),
            (-2, 1),
            (-1, 2),
            true,
            true,
        );
        let empty = FiniteInterval::Empty;
        let touch = make(0, 1, false, true, &mut g);
        assert_eq!(
            empty.divide(&n, &mut g, &mut ck).err().unwrap().code(),
            ErrorCode::InvalidValue
        );
        assert!(matches!(
            empty.divide(&touch, &mut g, &mut ck).unwrap(),
            FiniteInterval::Empty
        ));
        assert!(matches!(
            numer.divide(&empty, &mut g, &mut ck).unwrap(),
            FiniteInterval::Empty
        ));
        assert_eq!(
            numer.divide(&touch, &mut g, &mut ck).err().unwrap().code(),
            ErrorCode::Unsupported
        );
        let mut calls = 0;
        assert_eq!(
            m.multiply(&n, &mut g, &mut || {
                calls += 1;
                if calls == 4 {
                    Err(G1vError::refusal(
                        ErrorCode::Cancelled,
                        OperationPhase::Validation,
                    ))
                } else {
                    Ok(())
                }
            })
            .err()
            .unwrap()
            .code(),
            ErrorCode::Cancelled
        );
        for i in [
            a, x, y, z, e, p, q, m, n, zero, open, numer, denom, negative, touch,
        ] {
            i.release_checked().unwrap()
        }
        one.release_checked().unwrap();
        two.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), g.held());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn ir_private_late_work_refusal_never_returns_endpoint_prefix() {
        let q = samueldb_resource::Quantities::ZERO
            .with(samueldb_resource::Dimension::MemoryBytes, 100000)
            .with(samueldb_resource::Dimension::RetainedBytes, 100000)
            .with(samueldb_resource::Dimension::WorkUnits, 100000);
        let total = q
            .with(samueldb_resource::Dimension::MemoryBytes, 300000)
            .with(samueldb_resource::Dimension::RetainedBytes, 300000)
            .with(samueldb_resource::Dimension::WorkUnits, 300000);
        let source = samueldb_resource::ResourceLedger::new(total);
        let mut g = source.admit(samueldb_resource::Estimate::known(q)).unwrap();
        let first = make(-2, 3, true, true, &mut g);
        let second = make(-4, 5, true, true, &mut g);
        let mut work = source.admit(samueldb_resource::Estimate::known(q)).unwrap();
        let value = first.multiply(&second, &mut work, &mut || Ok(())).unwrap();
        let used = q.get(samueldb_resource::Dimension::WorkUnits)
            - work.held().get(samueldb_resource::Dimension::WorkUnits);
        value.release_checked().unwrap();
        work.release_checked().unwrap();
        let limited = q.with(samueldb_resource::Dimension::WorkUnits, used - 1);
        let mut restricted = source
            .admit(samueldb_resource::Estimate::known(limited))
            .unwrap();
        assert_eq!(
            first
                .multiply(&second, &mut restricted, &mut || Ok(()))
                .err()
                .unwrap()
                .code(),
            ErrorCode::ResourceExhausted
        );
        restricted.release_checked().unwrap();
        first.release_checked().unwrap();
        second.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(
            source.snapshot().unwrap().held(),
            samueldb_resource::Quantities::ZERO
        );
    }
}
