//! One complete synthetic coalesced BEFORE/AFTER row transition.
use crate::fixture::*;
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_numeric::{integer_cmp, BigInt};
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Basis {
    pub scope: [u8; 16],
    pub descriptor: [u8; 32],
    pub allowed: bool,
    pub complete: bool,
}
pub enum Image<'v, 'a> {
    Absent,
    Present(Row<'v, 'a>),
    Missing,
}
pub enum Transition<'a> {
    None,
    Enter(ResultRows<'a>),
    Exit(ResultRows<'a>),
    Update {
        before: ResultRows<'a>,
        after: ResultRows<'a>,
    },
}
#[allow(clippy::too_many_arguments)]
pub fn evaluate<'a>(
    expected: Basis,
    actual: Basis,
    key: &BigInt<'a>,
    before: Image<'_, 'a>,
    after: Image<'_, 'a>,
    decl: &[Field],
    project: &[usize],
    predicate: Option<Predicate<'_, 'a>>,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<Transition<'a>> {
    step(g, s)?;
    if expected != actual || !actual.allowed || !actual.complete || !key.same_ledger(g) {
        return Err(denied());
    }
    fields(decl, project, predicate, g, s)?;
    let membership = |im: &Image<'_, 'a>, g: &mut RequestGrant<'a>| -> Result<bool> {
        match im {
            Image::Absent => Ok(false),
            Image::Missing => Err(denied()),
            Image::Present(row) => {
                validate_row(row, decl, g, s)?;
                if integer_cmp(row.key, key, g)? != Ordering::Equal {
                    return Err(invalid());
                }
                pass(row, decl, predicate, g, s)
            }
        }
    };
    let b = membership(&before, g)?;
    let a = membership(&after, g)?;
    let copy = |im: &Image<'_, 'a>, g: &mut RequestGrant<'a>| -> Result<ResultRows<'a>> {
        let Image::Present(row) = im else {
            return Err(invalid());
        };
        let mut out = ResultRows(g.try_retained_vector(1)?);
        append(&mut out, row, project, [0; 16], 0, g, s)?;
        Ok(out)
    };
    let result = match (b, a) {
        (false, false) => Transition::None,
        (false, true) => Transition::Enter(copy(&after, g)?),
        (true, false) => Transition::Exit(copy(&before, g)?),
        (true, true) => Transition::Update {
            before: copy(&before, g)?,
            after: copy(&after, g)?,
        },
    };
    step(g, s)?;
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{DeclaredType, Value};
    #[test]
    fn exact_before_after_transitions_and_missing() {
        let q = Quantities::ZERO
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::InputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let key = BigInt::zero();
        let values = [Value::Boolean(true)];
        let no = [Value::Boolean(false)];
        let basis = Basis {
            scope: [1; 16],
            descriptor: [2; 32],
            allowed: true,
            complete: true,
        };
        let decl = [Field {
            id: [1; 16],
            ty: DeclaredType::Boolean,
            nullable: false,
            readable: true,
        }];
        let yes = || {
            Image::Present(Row {
                key: &key,
                values: &values,
            })
        };
        let no = || {
            Image::Present(Row {
                key: &key,
                values: &no,
            })
        };
        let pred = Some(Predicate {
            field: 0,
            value: &values[0],
        });
        let result = evaluate(
            basis,
            basis,
            &key,
            no(),
            yes(),
            &decl,
            &[0],
            pred,
            &mut g,
            &s,
        )
        .unwrap();
        let Transition::Enter(r) = result else {
            panic!()
        };
        r.release_checked().unwrap();
        let result = evaluate(
            basis,
            basis,
            &key,
            yes(),
            Image::Absent,
            &decl,
            &[0],
            pred,
            &mut g,
            &s,
        )
        .unwrap();
        let Transition::Exit(r) = result else {
            panic!()
        };
        r.release_checked().unwrap();
        let result = evaluate(
            basis,
            basis,
            &key,
            yes(),
            yes(),
            &decl,
            &[0],
            pred,
            &mut g,
            &s,
        )
        .unwrap();
        let Transition::Update { before, after } = result else {
            panic!()
        };
        before.release_checked().unwrap();
        after.release_checked().unwrap();
        assert!(evaluate(
            basis,
            basis,
            &key,
            Image::Missing,
            yes(),
            &decl,
            &[0],
            pred,
            &mut g,
            &s
        )
        .is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
