//! CRAT-LOCAL1: private exact rational Cartesian arithmetic. No public type,
//! transcendentals, rendering, ordering or storage authority.
use crate::{precision, rational_cmp, BigInt, BigRational};
use core::cmp::Ordering;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;

type Rat<'a> = BigRational<'a>;
struct ComplexPair<'a> {
    re: Rat<'a>,
    im: Rat<'a>,
}
fn copy_rat<'a>(x: &Rat<'_>, g: &mut RequestGrant<'a>, negate: bool) -> Result<Rat<'a>> {
    let mut n = x.numerator().copy_charged(g)?;
    if negate {
        let s = n.sign().negated();
        n = n.with_sign(s)?;
    }
    let d = match x.denominator().copy_charged(g) {
        Ok(d) => d,
        Err(e) => {
            n.release_checked()?;
            return Err(e);
        }
    };
    Rat::from_canonical_parts(n, d, g)
}
fn zero<'a>(g: &mut RequestGrant<'a>) -> Result<Rat<'a>> {
    let d = BigInt::from_u64(1, g)?;
    Rat::from_canonical_parts(BigInt::zero(), d, g)
}
fn use_rat<'a, T>(
    owned: Rat<'a>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&Rat<'a>, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    let result = f(&owned, g);
    owned.release_checked()?;
    result
}
fn sub<'a>(a: &Rat<'_>, b: &Rat<'_>, g: &mut RequestGrant<'a>) -> Result<Rat<'a>> {
    let negative = copy_rat(b, g, true)?;
    use_rat(negative, g, |n, g| a.add(n, g))
}
fn two_products<'a>(
    a: &Rat<'_>,
    b: &Rat<'_>,
    c: &Rat<'_>,
    d: &Rat<'_>,
    subtract: bool,
    g: &mut RequestGrant<'a>,
) -> Result<Rat<'a>> {
    let p = a.mul(b, g)?;
    use_rat(p, g, |p, g| {
        let q = c.mul(d, g)?;
        use_rat(
            q,
            g,
            |q, g| if subtract { sub(p, q, g) } else { p.add(q, g) },
        )
    })
}
impl<'a> ComplexPair<'a> {
    fn release_checked(self) -> Result<()> {
        self.re.release_checked().and(self.im.release_checked())
    }
    fn build(
        g: &mut RequestGrant<'a>,
        checkpoint: &mut impl FnMut() -> Result<()>,
        real: impl FnOnce(&mut RequestGrant<'a>) -> Result<Rat<'a>>,
        imag: impl FnOnce(&mut RequestGrant<'a>) -> Result<Rat<'a>>,
    ) -> Result<Self> {
        checkpoint()?;
        let re = real(g)?;
        let im = match checkpoint().and_then(|()| imag(g)) {
            Ok(im) => im,
            Err(e) => {
                re.release_checked()?;
                return Err(e);
            }
        };
        let result = Self { re, im };
        if let Err(e) = checkpoint() {
            result.release_checked()?;
            return Err(e);
        }
        Ok(result)
    }
    fn make(
        re: &Rat<'_>,
        im: &Rat<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        Self::build(
            g,
            ck,
            |g| copy_rat(re, g, false),
            |g| copy_rat(im, g, false),
        )
    }
    fn embed(
        re: &Rat<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        Self::build(g, ck, |g| copy_rat(re, g, false), zero)
    }
    fn narrow(
        &self,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Rat<'a>> {
        ck()?;
        g.consume_work(1)?;
        if !self.im.numerator().is_zero() {
            return Err(G1vError::refusal(
                ErrorCode::Inexact,
                OperationPhase::Validation,
            ));
        }
        let r = copy_rat(&self.re, g, false)?;
        if let Err(e) = ck() {
            r.release_checked()?;
            return Err(e);
        }
        Ok(r)
    }
    fn equal(
        &self,
        b: &ComplexPair<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<bool> {
        ck()?;
        let equal = rational_cmp(&self.re, &b.re, g)? == Ordering::Equal
            && rational_cmp(&self.im, &b.im, g)? == Ordering::Equal;
        ck()?;
        Ok(equal)
    }
    fn add(
        &self,
        b: &ComplexPair<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        Self::build(g, ck, |g| self.re.add(&b.re, g), |g| self.im.add(&b.im, g))
    }
    fn subtract(
        &self,
        b: &ComplexPair<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        Self::build(
            g,
            ck,
            |g| sub(&self.re, &b.re, g),
            |g| sub(&self.im, &b.im, g),
        )
    }
    fn conjugate(
        &self,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        Self::build(
            g,
            ck,
            |g| copy_rat(&self.re, g, false),
            |g| copy_rat(&self.im, g, true),
        )
    }
    fn multiply(
        &self,
        b: &ComplexPair<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        Self::build(
            g,
            ck,
            |g| two_products(&self.re, &b.re, &self.im, &b.im, true, g),
            |g| two_products(&self.re, &b.im, &self.im, &b.re, false, g),
        )
    }
    fn norm_squared(
        &self,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Rat<'a>> {
        ck()?;
        let result = two_products(&self.re, &self.re, &self.im, &self.im, false, g)?;
        if let Err(e) = ck() {
            result.release_checked()?;
            return Err(e);
        }
        Ok(result)
    }
    fn divide(
        &self,
        b: &ComplexPair<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(2)?;
        if b.re.numerator().is_zero() && b.im.numerator().is_zero() {
            return Err(precision::division_zero());
        }
        let denominator = two_products(&b.re, &b.re, &b.im, &b.im, false, g)?;
        use_rat(denominator, g, |d, g| {
            Self::build(
                g,
                ck,
                |g| {
                    let n = two_products(&self.re, &b.re, &self.im, &b.im, false, g)?;
                    use_rat(n, g, |n, g| n.div(d, g))
                },
                |g| {
                    let n = two_products(&self.im, &b.re, &self.re, &b.im, true, g)?;
                    use_rat(n, g, |n, g| n.div(d, g))
                },
            )
        })
    }
}

#[cfg(all(test, feature = "numeric-crat-local1"))]
#[path = "../../../tests/integration/numeric_extended_profiles.rs"]
mod numeric_extended_profiles;
