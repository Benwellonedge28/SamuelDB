//! UNIT-MEAS-LOCAL1: private exact affine rules, explicit role and immutable
//! descriptor identities. No registry installation, unit algebra or coercion.
use crate::{integer_cmp, precision, BigInt, BigRational, Sign};
use core::cmp::Ordering;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};

pub(super) type Rat<'a> = BigRational<'a>;
type Id = [u8; 16];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum UnitRole {
    Linear,
    Point,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum QuantityRole {
    Point,
    Displacement,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Identity {
    pub scope: Id,
    pub reference: Id,
    pub basis: Id,
    pub unit: Id,
    pub revision: u64,
    pub version: u64,
}
pub(super) struct Descriptor<'a> {
    identity: Identity,
    role: UnitRole,
    dimensions: ChargedBuffer<'a, Vec<BigInt<'a>>>,
    scale: Rat<'a>,
    offset: Rat<'a>,
}
pub(super) fn copy_rat<'a>(v: &Rat<'_>, g: &mut RequestGrant<'a>, negate: bool) -> Result<Rat<'a>> {
    let mut n = v.numerator().copy_charged(g)?;
    if negate {
        let s = n.sign().negated();
        n = n.with_sign(s)?;
    }
    let d = match v.denominator().copy_charged(g) {
        Ok(d) => d,
        Err(e) => {
            n.release_checked()?;
            return Err(e);
        }
    };
    Rat::from_canonical_parts(n, d, g)
}
pub(super) fn minus<'a>(a: &Rat<'_>, b: &Rat<'_>, g: &mut RequestGrant<'a>) -> Result<Rat<'a>> {
    let neg = copy_rat(b, g, true)?;
    let result = a.add(&neg, g);
    neg.release_checked()?;
    result
}
impl<'a> Descriptor<'a> {
    // Move exact complete caller-owned witnesses under an independently
    // admitted local basis extent. No uncharged copies or mutable fields.
    pub(super) fn make(
        identity: Identity,
        role: UnitRole,
        dimensions: ChargedBuffer<'a, Vec<BigInt<'a>>>,
        basis_len: u64,
        map: (Rat<'a>, Rat<'a>),
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        let v = Self {
            identity,
            role,
            dimensions,
            scale: map.0,
            offset: map.1,
        };
        let checked = (|| {
            ck()?;
            v.validate(g)?;
            if precision::units(v.dimensions.as_slice().len())? != basis_len {
                return Err(precision::invalid());
            }
            ck()
        })();
        if let Err(e) = checked {
            v.release_checked()?;
            return Err(e);
        }
        Ok(v)
    }
    fn validate(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        g.consume_work(1)?;
        if self.identity.revision == 0
            || self.identity.version == 0
            || [
                self.identity.scope,
                self.identity.reference,
                self.identity.basis,
                self.identity.unit,
            ]
            .contains(&[0; 16])
            || !self.dimensions.same_ledger(g)
            || !self.scale.same_ledger(g)
            || !self.offset.same_ledger(g)
            || self.scale.numerator().sign() != Sign::Positive
            || (self.role == UnitRole::Linear && !self.offset.numerator().is_zero())
        {
            return Err(precision::invalid());
        }
        for x in self.dimensions.as_slice() {
            g.consume_work(1)?;
            if !x.same_ledger(g) {
                return Err(precision::invalid());
            }
        }
        Ok(())
    }
    pub(super) fn identity(&self) -> Identity {
        self.identity
    }
    pub(super) fn release_checked(mut self) -> Result<()> {
        let mut result = Ok(());
        while let Some(v) = self.dimensions.swap_remove_owned(0) {
            result = result.and(v.release_checked())
        }
        result
            .and(self.dimensions.release_checked())
            .and(self.scale.release_checked())
            .and(self.offset.release_checked())
    }
}
fn compatible(a: &Descriptor<'_>, b: &Descriptor<'_>, g: &mut RequestGrant<'_>) -> Result<bool> {
    g.consume_work(1)?;
    if a.identity.scope != b.identity.scope
        || a.identity.reference != b.identity.reference
        || a.identity.basis != b.identity.basis
        || a.identity.revision != b.identity.revision
        || a.dimensions.as_slice().len() != b.dimensions.as_slice().len()
    {
        return Ok(false);
    }
    for (x, y) in a.dimensions.as_slice().iter().zip(b.dimensions.as_slice()) {
        if integer_cmp(x, y, g)? != Ordering::Equal {
            return Ok(false);
        }
    }
    Ok(true)
}
fn unsupported() -> G1vError {
    G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Scope)
}
// The immutable bundle is the caller's admitted synthetic registry for this
// one local operation. Identity uniqueness is checked in complete inventory;
// references are selected by exact position, never caller labels alone.
pub(super) struct Bundle<'s, 'a> {
    descriptors: &'s [Descriptor<'a>],
}
impl<'s, 'a> Bundle<'s, 'a> {
    pub(super) fn admit(
        descriptors: &'s [Descriptor<'a>],
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        if descriptors.is_empty() {
            return Err(precision::invalid());
        }
        for (i, d) in descriptors.iter().enumerate() {
            ck()?;
            d.validate(g)?;
            for prior in &descriptors[..i] {
                g.consume_work(1)?;
                if prior.identity.scope == d.identity.scope
                    && prior.identity.unit == d.identity.unit
                    && prior.identity.version == d.identity.version
                {
                    return Err(precision::invalid());
                }
            }
        }
        ck()?;
        Ok(Self { descriptors })
    }
    pub(super) fn selected(&self, i: usize) -> Result<&'s Descriptor<'a>> {
        self.descriptors.get(i).ok_or_else(unsupported)
    }
}
fn base<'a>(
    x: &Rat<'_>,
    d: &Descriptor<'_>,
    role: QuantityRole,
    g: &mut RequestGrant<'a>,
) -> Result<Rat<'a>> {
    let scaled = x.mul(&d.scale, g)?;
    if role == QuantityRole::Displacement {
        return Ok(scaled);
    }
    let result = scaled.add(&d.offset, g);
    scaled.release_checked()?;
    result
}
fn inverse<'a>(
    x: &Rat<'_>,
    d: &Descriptor<'_>,
    role: QuantityRole,
    g: &mut RequestGrant<'a>,
) -> Result<Rat<'a>> {
    if role == QuantityRole::Displacement {
        return x.div(&d.scale, g);
    }
    let shifted = minus(x, &d.offset, g)?;
    let result = shifted.div(&d.scale, g);
    shifted.release_checked()?;
    result
}
pub(super) struct Converted<'s, 'a> {
    pub value: Rat<'a>,
    pub source: &'s Descriptor<'a>,
    pub target: &'s Descriptor<'a>,
}
impl<'s, 'a> Converted<'s, 'a> {
    pub(super) fn release_checked(self) -> Result<()> {
        self.value.release_checked()
    }
}
pub(super) fn validate_pair<'a>(
    a: &Descriptor<'a>,
    b: &Descriptor<'a>,
    role: QuantityRole,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    a.validate(g)?;
    b.validate(g)?;
    if !compatible(a, b, g)?
        || (role == QuantityRole::Point && (a.role != UnitRole::Point || b.role != UnitRole::Point))
    {
        return Err(unsupported());
    }
    Ok(())
}
pub(super) fn convert<'s, 'a>(
    x: &Rat<'_>,
    bundle: &Bundle<'s, 'a>,
    src: usize,
    dst: usize,
    role: QuantityRole,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<Converted<'s, 'a>> {
    ck()?;
    let a = bundle.selected(src)?;
    let b = bundle.selected(dst)?;
    validate_pair(a, b, role, g)?;
    let staged = base(x, a, role, g)?;
    let result = ck().and_then(|()| inverse(&staged, b, role, g));
    staged.release_checked()?;
    let value = result?;
    if let Err(e) = ck() {
        value.release_checked()?;
        return Err(e);
    }
    Ok(Converted {
        value,
        source: a,
        target: b,
    })
}
#[derive(Clone, Copy)]
enum AffineOp {
    Difference,
    PlusDisplacement,
    PlusPoint,
}
fn affine<'s, 'a>(
    x: &Rat<'_>,
    y: &Rat<'_>,
    bundle: &Bundle<'s, 'a>,
    indices: [usize; 3],
    op: AffineOp,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<(Rat<'a>, [&'s Descriptor<'a>; 3])> {
    ck()?;
    let a = bundle.selected(indices[0])?;
    let b = bundle.selected(indices[1])?;
    let dst = bundle.selected(indices[2])?;
    let (second, result) = match op {
        AffineOp::Difference => (QuantityRole::Point, QuantityRole::Displacement),
        AffineOp::PlusDisplacement => (QuantityRole::Displacement, QuantityRole::Point),
        AffineOp::PlusPoint => return Err(unsupported()),
    };
    a.validate(g)?;
    b.validate(g)?;
    dst.validate(g)?;
    if !compatible(a, b, g)?
        || !compatible(a, dst, g)?
        || a.role != UnitRole::Point
        || (second == QuantityRole::Point && b.role != UnitRole::Point)
        || (result == QuantityRole::Point && dst.role != UnitRole::Point)
        || (result == QuantityRole::Displacement && dst.role != UnitRole::Linear)
    {
        return Err(unsupported());
    }
    let left = base(x, a, QuantityRole::Point, g)?;
    let right = match ck().and_then(|()| base(y, b, second, g)) {
        Ok(v) => v,
        Err(e) => {
            left.release_checked()?;
            return Err(e);
        }
    };
    let combined = match op {
        AffineOp::Difference => minus(&left, &right, g),
        _ => left.add(&right, g),
    };
    left.release_checked().and(right.release_checked())?;
    let combined = combined?;
    let value = ck().and_then(|()| inverse(&combined, dst, result, g));
    combined.release_checked()?;
    let value = value?;
    if let Err(e) = ck() {
        value.release_checked()?;
        return Err(e);
    }
    Ok((value, [a, b, dst]))
}
#[cfg(all(test, feature = "numeric-unit-meas-local1"))]
#[path = "../../../tests/integration/exact_units_and_comparison.rs"]
mod exact_units_and_comparison;
