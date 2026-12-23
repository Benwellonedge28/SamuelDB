//! COLLECTION-LOCAL1 private immutable scalar Array/List. Exact extents and
//! ordinal access; no tensor reshape, nested Value, codec or public type.
#[cfg(feature = "types-collection-local1")]
use crate::{validate_value, TypeDescriptor, TypeRole, Value};
#[cfg(feature = "types-collection-local1")]
use core::cmp::Ordering;
#[cfg(feature = "types-collection-local1")]
use samueldb_core::{ChargedBuffer, RequestGrant};
#[cfg(feature = "types-collection-local1")]
use samueldb_error::Result;
#[cfg(feature = "types-collection-local1")]
use samueldb_numeric::{integer_cmp, integer_mul, BigInt, Sign};
#[cfg(feature = "types-collection-local1")]
type Buf<'a, T> = ChargedBuffer<'a, Vec<T>>;

#[cfg(feature = "types-collection-local1")]
pub(super) fn scalar(desc: TypeDescriptor, v: &Value<'_>, g: &mut RequestGrant<'_>) -> Result<()> {
    g.consume_work(1)?;
    if desc.role() == TypeRole::Key {
        return Err(crate::unsupported());
    }
    validate_value(desc, v)
}
#[cfg(feature = "types-collection-local1")]
pub(super) fn release_values(mut values: Buf<'_, Value<'_>>) -> Result<()> {
    let mut result = Ok(());
    while let Some(v) = values.swap_remove_owned(0) {
        result = result.and(v.release_checked())
    }
    result.and(values.release_checked())
}
#[cfg(feature = "types-collection-local1")]
pub(super) fn ordinal(v: &BigInt<'_>, len: usize, g: &mut RequestGrant<'_>) -> Result<usize> {
    g.consume_work(1)?;
    if v.sign() == Sign::Negative {
        return Err(crate::invalid());
    }
    let bound = BigInt::from_u64(crate::units(len)?, g)?;
    let cmp = integer_cmp(v, &bound, g);
    bound.release_checked()?;
    if cmp? != Ordering::Less {
        return Err(crate::invalid());
    }
    g.consume_work(crate::units(v.limbs().len())?)?;
    let limbs = v.limbs();
    let count =
        u64::from(*limbs.first().unwrap_or(&0)) | (u64::from(*limbs.get(1).unwrap_or(&0)) << 32);
    usize::try_from(count).map_err(|_| crate::exhausted())
}
#[cfg(feature = "types-collection-local1")]
enum Shape<'a> {
    List,
    Array(Buf<'a, BigInt<'a>>),
}
#[cfg(feature = "types-collection-local1")]
struct Collection<'a> {
    descriptor: TypeDescriptor,
    shape: Shape<'a>,
    values: Buf<'a, Value<'a>>,
}
#[cfg(feature = "types-collection-local1")]
fn release_shape(shape: Shape<'_>) -> Result<()> {
    if let Shape::Array(mut dims) = shape {
        let mut result = Ok(());
        while let Some(v) = dims.swap_remove_owned(0) {
            result = result.and(v.release_checked())
        }
        result.and(dims.release_checked())
    } else {
        Ok(())
    }
}
#[cfg(feature = "types-collection-local1")]
fn check_shape(dims: &[BigInt<'_>], count: usize, g: &mut RequestGrant<'_>) -> Result<()> {
    if dims.is_empty() {
        return Err(crate::invalid());
    }
    let mut zero = false;
    for d in dims {
        g.consume_work(1)?;
        if d.sign() == Sign::Negative {
            return Err(crate::invalid());
        }
        zero |= d.is_zero()
    }
    if zero {
        return if count == 0 {
            Ok(())
        } else {
            Err(crate::invalid())
        };
    }
    let mut product = BigInt::from_u64(1, g)?;
    for d in dims {
        let next = integer_mul(&product, d, g);
        product.release_checked()?;
        product = next?
    }
    let bound = BigInt::from_u64(crate::units(count)?, g)?;
    let cmp = integer_cmp(&product, &bound, g);
    product.release_checked().and(bound.release_checked())?;
    if cmp? != Ordering::Equal {
        return Err(crate::invalid());
    }
    Ok(())
}
#[cfg(feature = "types-collection-local1")]
impl<'a> Collection<'a> {
    fn new(
        desc: TypeDescriptor,
        dims: Option<&[BigInt<'_>]>,
        input: &[Value<'_>],
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        if desc.role() == TypeRole::Key {
            return Err(crate::unsupported());
        }
        if let Some(dims) = dims {
            check_shape(dims, input.len(), g)?
        }
        // Complete type validation precedes all retained output.
        for v in input {
            ck()?;
            scalar(desc, v, g)?
        }
        let shape = if let Some(dims) = dims {
            let mut owned = g.try_retained_vector(crate::units(dims.len())?)?;
            let filled = (|| {
                for d in dims {
                    ck()?;
                    let copy = d.copy_charged(g)?;
                    if let Err(v) = owned.try_push_owned(copy) {
                        v.release_checked()?;
                        return Err(crate::exhausted());
                    }
                }
                Ok(())
            })();
            let shape = Shape::Array(owned);
            if let Err(e) = filled {
                release_shape(shape)?;
                return Err(e);
            }
            shape
        } else {
            Shape::List
        };
        let mut values = match g.try_retained_vector(crate::units(input.len())?) {
            Ok(v) => v,
            Err(e) => {
                release_shape(shape)?;
                return Err(e);
            }
        };
        let filled = (|| {
            for v in input {
                ck()?;
                let owned = v.copy_charged(g)?;
                if let Err(v) = values.try_push_owned(owned) {
                    v.release_checked()?;
                    return Err(crate::exhausted());
                }
            }
            ck()
        })();
        if let Err(e) = filled {
            release_values(values).and(release_shape(shape))?;
            return Err(e);
        }
        Ok(Self {
            descriptor: desc,
            shape,
            values,
        })
    }
    fn get(
        &self,
        i: &BigInt<'_>,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<&Value<'a>> {
        ck()?;
        let i = ordinal(i, self.values.as_slice().len(), g)?;
        let v = &self.values.as_slice()[i];
        scalar(self.descriptor, v, g)?;
        ck()?;
        Ok(v)
    }
    fn shape(&self) -> Option<&[BigInt<'a>]> {
        match &self.shape {
            Shape::List => None,
            Shape::Array(d) => Some(d.as_slice()),
        }
    }
    fn release_checked(self) -> Result<()> {
        release_values(self.values).and(release_shape(self.shape))
    }
}

/// Descriptor-only index validation, including behind an absent ancestor.
#[cfg(feature = "doc1-typed")]
pub(super) fn doc_validate_index(
    i: &samueldb_numeric::BigInt<'_>,
    g: &mut samueldb_core::RequestGrant<'_>,
) -> samueldb_error::Result<()> {
    g.consume_work(1)?;
    if i.sign() == samueldb_numeric::Sign::Negative {
        return Err(crate::invalid());
    }
    Ok(())
}
/// Compare an exact nonnegative mathematical index to an admitted actual
/// sequence extent before converting it to a native ordinal.
#[cfg(feature = "doc1-typed")]
pub(super) fn doc_index(
    i: &samueldb_numeric::BigInt<'_>,
    len: usize,
    g: &mut samueldb_core::RequestGrant<'_>,
) -> samueldb_error::Result<Option<usize>> {
    use samueldb_numeric::{integer_cmp, BigInt, Sign};
    g.consume_work(1)?;
    if i.sign() == Sign::Negative {
        return Err(crate::invalid());
    }
    let count = BigInt::from_u64(crate::units(len)?, g)?;
    let cmp = integer_cmp(i, &count, g);
    count.release_checked()?;
    if !cmp?.is_lt() {
        return Ok(None);
    }
    g.consume_work(crate::units(i.limbs().len())?)?;
    let a = i.limbs();
    let n = u64::from(*a.first().unwrap_or(&0)) | (u64::from(*a.get(1).unwrap_or(&0)) << 32);
    Ok(Some(usize::try_from(n).map_err(|_| crate::exhausted())?))
}
