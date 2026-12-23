//! Exact dense row-major slices and separate complete sparse lookup delegates.
#[cfg(feature = "model-tensor1-shape-pure")]
use super::{
    check,
    dimension::{DenseAxis, Slice},
    extent, integer,
    shape::{dense_cardinality, slice_counts},
    units,
};
#[cfg(feature = "model-tensor1-shape-pure")]
use samueldb_core::ChargedBuffer;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[cfg(feature = "model-tensor1-shape-pure")]
use samueldb_types::TypeDescriptor;
use samueldb_types::Value;
#[cfg(feature = "model-tensor1-shape-pure")]
pub struct DenseSlice<'a> {
    shape: ChargedBuffer<'a, Vec<DenseAxis>>,
    values: ChargedBuffer<'a, Vec<Value<'a>>>,
}
#[cfg(feature = "model-tensor1-shape-pure")]
impl<'a> DenseSlice<'a> {
    pub fn shape(&self) -> &[DenseAxis] {
        self.shape.as_slice()
    }
    pub fn values(&self) -> &[Value<'a>] {
        self.values.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.shape
            .release_checked()
            .and(release_values(self.values))
    }
}
#[cfg(feature = "model-tensor1-shape-pure")]
fn release_values(mut v: ChargedBuffer<'_, Vec<Value<'_>>>) -> Result<()> {
    let mut status = Ok(());
    while let Some(value) = v.swap_remove_owned(0) {
        let result = value.release_checked();
        if status.is_ok() {
            status = result;
        }
    }
    status.and(v.release_checked())
}
#[cfg(feature = "model-tensor1-shape-pure")]
pub fn validate_dense<'a>(
    descriptor: TypeDescriptor,
    axes: &[DenseAxis],
    values: &[Value<'a>],
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    let n = dense_cardinality(axes, g, cancel)?;
    let count = usize::try_from(n).map_err(|_| crate::exhausted())?;
    if count != values.len() {
        return Err(crate::invalid());
    }
    extent::<Value<'_>>(count, g)?;
    if descriptor.declared() != samueldb_types::DeclaredType::Integer
        || descriptor.role() != samueldb_types::TypeRole::Key
    {
        return Err(crate::invalid());
    }
    for v in values {
        integer(descriptor, v, g, cancel)?;
    }
    check(cancel, g)
}
#[cfg(feature = "model-tensor1-shape-pure")]
pub fn slice_dense<'a>(
    descriptor: TypeDescriptor,
    axes: &[DenseAxis],
    values: &[Value<'a>],
    slices: &[Slice],
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<DenseSlice<'a>> {
    validate_dense(descriptor, axes, values, g, cancel)?;
    let (shape, n) = slice_counts(axes, slices, g, cancel)?;
    let count = match u64::try_from(n) {
        Ok(v) => v,
        Err(_) => {
            shape.release_checked()?;
            return Err(crate::exhausted());
        }
    };
    let mut out = match g.try_retained_vector::<Value<'a>>(count) {
        Ok(v) => v,
        Err(e) => {
            shape.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| -> Result<()> {
        if n == 0 {
            return check(cancel, g);
        }
        let mut cursor = g.try_retained_vector::<u128>(units(axes.len())?)?;
        let run = (|| -> Result<()> {
            for _ in axes {
                check(cancel, g)?;
                cursor.try_push(0)?;
            }
            for ordinal in 0..n {
                check(cancel, g)?;
                let mut source = 0u128;
                for ((a, s), digit) in axes.iter().zip(slices).zip(cursor.as_slice()) {
                    check(cancel, g)?;
                    let coordinate = s
                        .start
                        .checked_add(s.step.checked_mul(*digit).ok_or_else(crate::exhausted)?)
                        .ok_or_else(crate::exhausted)?;
                    if coordinate >= a.extent {
                        return Err(crate::invalid());
                    }
                    source = source
                        .checked_mul(a.extent)
                        .and_then(|v| v.checked_add(coordinate))
                        .ok_or_else(crate::exhausted)?;
                }
                let index = usize::try_from(source).map_err(|_| crate::exhausted())?;
                let copy = values
                    .get(index)
                    .ok_or_else(crate::invalid)?
                    .copy_charged(g)?;
                if let Err(v) = out.try_push_owned(copy) {
                    v.release_checked()?;
                    return Err(crate::exhausted());
                }
                if ordinal + 1 < n {
                    for (d, limit) in cursor.as_mut_slice().iter_mut().zip(shape.as_slice()).rev() {
                        check(cancel, g)?;
                        *d = d.checked_add(1).ok_or_else(crate::exhausted)?;
                        if *d < limit.extent {
                            break;
                        }
                        *d = 0;
                    }
                }
            }
            check(cancel, g)
        })();
        run.and(cursor.release_checked())
    })();
    match result.and_then(|()| check(cancel, g)) {
        Ok(()) => Ok(DenseSlice { shape, values: out }),
        Err(e) => {
            shape.release_checked().and(release_values(out))?;
            Err(e)
        }
    }
}
#[cfg(feature = "model-coo1-lookup-pure")]
pub fn lookup_sparse<'v, 'a>(
    f: &'v super::sparsity::CooFixture<'v, 'a>,
    coordinate: &[Value<'a>],
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<&'v Value<'a>> {
    f.lookup(coordinate, g, cancel)
}
