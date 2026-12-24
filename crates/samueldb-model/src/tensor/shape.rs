//! Rank-preserving dense checked cardinality, independent exact sparse shape.
#[cfg(feature = "model-tensor1-shape-pure")]
use super::dimension::{DenseAxis, Slice};
use super::{check, extent};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[cfg(feature = "model-tensor1-shape-pure")]
pub fn dense_cardinality(
    axes: &[DenseAxis],
    g: &mut RequestGrant<'_>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<u128> {
    extent::<DenseAxis>(axes.len(), g)?;
    let mut zero = false;
    for a in axes {
        check(cancel, g)?;
        zero |= a.extent == 0;
    }
    if zero {
        check(cancel, g)?;
        return Ok(0);
    }
    let mut total = 1u128;
    for a in axes {
        check(cancel, g)?;
        total = total.checked_mul(a.extent).ok_or_else(crate::exhausted)?;
    }
    check(cancel, g)?;
    Ok(total)
}
#[cfg(feature = "model-tensor1-shape-pure")]
pub(super) fn slice_counts<'a>(
    axes: &[DenseAxis],
    slices: &[Slice],
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<(samueldb_core::ChargedBuffer<'a, Vec<DenseAxis>>, u128)> {
    if axes.is_empty() || axes.len() != slices.len() {
        return Err(crate::invalid());
    }
    extent::<Slice>(slices.len(), g)?;
    let mut counts = g.try_retained_vector(super::units(axes.len())?)?;
    let result = (|| -> Result<u128> {
        let mut zero = false;
        for (a, s) in axes.iter().zip(slices) {
            check(cancel, g)?;
            let n = s.count(*a)?;
            zero |= n == 0;
            counts.try_push(DenseAxis {
                label: a.label,
                extent: n,
            })?;
        }
        if zero {
            return Ok(0);
        }
        let mut total = 1u128;
        for n in counts.as_slice() {
            check(cancel, g)?;
            total = total.checked_mul(n.extent).ok_or_else(crate::exhausted)?;
        }
        Ok(total)
    })();
    match result {
        Ok(n) => Ok((counts, n)),
        Err(e) => {
            counts.release_checked()?;
            Err(e)
        }
    }
}
#[cfg(feature = "model-coo1-lookup-pure")]
use super::{dimension::ExactAxis, integer};
#[cfg(feature = "model-coo1-lookup-pure")]
use samueldb_types::{compare_keys, TypeDescriptor, Value};
#[cfg(feature = "model-coo1-lookup-pure")]
pub struct ExactShape<'v, 'a> {
    pub axes: &'v [ExactAxis<'v, 'a>],
    pub descriptor: TypeDescriptor,
    pub zero: &'v Value<'a>,
}
#[cfg(feature = "model-coo1-lookup-pure")]
impl<'a> ExactShape<'_, 'a> {
    pub(super) fn validate(
        &self,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<()> {
        extent::<ExactAxis<'_, '_>>(self.axes.len(), g)?;
        integer(self.descriptor, self.zero, g, cancel)?;
        if !matches!(self.zero,Value::Integer(n) if n.is_zero()) {
            return Err(crate::invalid());
        }
        for a in self.axes {
            integer(self.descriptor, a.extent, g, cancel)?;
            if compare_keys(self.descriptor, a.extent, self.zero, g)?.is_lt() {
                return Err(crate::invalid());
            }
        }
        Ok(())
    }
    pub(super) fn coordinate(
        &self,
        coordinate: &[Value<'a>],
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<()> {
        if self.axes.len() != coordinate.len() {
            return Err(crate::invalid());
        }
        extent::<Value<'_>>(coordinate.len(), g)?;
        for (a, c) in self.axes.iter().zip(coordinate) {
            integer(self.descriptor, c, g, cancel)?;
            if compare_keys(self.descriptor, c, self.zero, g)?.is_lt()
                || !compare_keys(self.descriptor, c, a.extent, g)?.is_lt()
            {
                return Err(crate::invalid());
            }
        }
        check(cancel, g)
    }
}
