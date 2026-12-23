//! Exact dense tensor Model slice and scalar Integer reducers.
use core::{
    cmp::Ordering,
    sync::atomic::{AtomicBool, Ordering as AtomicOrdering},
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::tensor::{slice_dense, DenseAxis, DenseSlice, Slice};
use samueldb_numeric::{integer_add, integer_cmp, BigInt};
use samueldb_resource::RequestGrant;
use samueldb_types::{TypeDescriptor, Value};
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Basis {
    pub scope: [u8; 16],
    pub source: [u8; 16],
    pub generation: u64,
    pub descriptor: TypeDescriptor,
    pub allowed: bool,
    pub complete: bool,
    pub additive: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Values,
    Count,
    Sum,
    Min,
    Max,
}
pub enum TensorResult<'a> {
    Values(DenseSlice<'a>),
    Scalar(Value<'a>),
}
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn live(s: &AtomicBool) -> Result<()> {
    if s.load(AtomicOrdering::Acquire) {
        Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Validation,
        ))
    } else {
        Ok(())
    }
}
#[allow(clippy::too_many_arguments)]
pub fn evaluate<'a>(
    expected: Basis,
    actual: Basis,
    axes: &[DenseAxis],
    values: &[Value<'a>],
    slices: &[Slice],
    op: Operation,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<TensorResult<'a>> {
    live(s)?;
    g.consume_work(1)?;
    if expected != actual
        || !expected.allowed
        || !expected.complete
        || axes.is_empty()
        || op == Operation::Sum && !expected.additive
    {
        return Err(invalid());
    }
    let selected = slice_dense(expected.descriptor, axes, values, slices, g, s)?;
    if op == Operation::Values {
        live(s)?;
        return Ok(TensorResult::Values(selected));
    }
    let result = match op {
        Operation::Count => Value::Integer(BigInt::from_u64(
            u64::try_from(selected.values().len()).map_err(|_| invalid())?,
            g,
        )?),
        Operation::Sum => {
            let mut acc = BigInt::zero();
            let mut seen = false;
            for v in selected.values() {
                live(s)?;
                let Value::Integer(v) = v else {
                    return Err(invalid());
                };
                let next = integer_add(&acc, v, g)?;
                acc.release_checked()?;
                acc = next;
                seen = true;
            }
            if seen {
                Value::Integer(acc)
            } else {
                acc.release_checked()?;
                Value::Null
            }
        }
        Operation::Min | Operation::Max => {
            let mut best: Option<&BigInt<'_>> = None;
            for v in selected.values() {
                live(s)?;
                let Value::Integer(v) = v else {
                    return Err(invalid());
                };
                if let Some(p) = best {
                    let o = integer_cmp(v, p, g)?;
                    if op == Operation::Min && o == Ordering::Less
                        || op == Operation::Max && o == Ordering::Greater
                    {
                        best = Some(v);
                    }
                } else {
                    best = Some(v);
                }
            }
            if let Some(v) = best {
                Value::Integer(v.copy_charged(g)?)
            } else {
                Value::Null
            }
        }
        Operation::Values => return Err(invalid()),
    };
    selected.release_checked()?;
    live(s)?;
    Ok(TensorResult::Scalar(result))
}
