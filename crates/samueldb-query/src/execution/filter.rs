//! Exact private filter decision for the Q0 reference pipeline.
//! The caller must supply only the immutable already-authorized field vector
//! of the same checked descriptor and original attempt. This leaf owns no
//! permission, row retrieval, ordering, completion, or public result.
use crate::expression::{CheckedExpression, Truth};
use core::borrow::Borrow;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use samueldb_types::Value;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FilterDecision {
    Retain,
    DiscardFalse,
    DiscardUnknown,
}

/// One row, exactly once, with no side effects. Iteration and projection stay
/// with their owners; the filter never stages or releases an accepted row.
/// The complete field vector must correspond to the expression's frozen
/// binding. A typed failure propagates, it is not a discard decision.
pub(crate) fn filter<'a, R: Borrow<Value<'a>>>(
    predicate: &CheckedExpression<'_, 'a>,
    authorized_fields: &[R],
    grant: &mut RequestGrant<'a>,
) -> Result<FilterDecision> {
    Ok(match predicate.evaluate(authorized_fields, grant)? {
        Truth::True => FilterDecision::Retain,
        Truth::False => FilterDecision::DiscardFalse,
        Truth::Unknown => FilterDecision::DiscardUnknown,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        expression::{CompareOp, FieldBinding, Operand, Predicate},
        parameter::{Domain, FrozenParameters},
    };
    use samueldb_error::ErrorCode;
    use samueldb_numeric::BigInt;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::DeclaredType;
    #[test]
    fn explicit_integer_filter_order_and_errors() {
        let q = Quantities::ZERO
            .with(Dimension::WorkUnits, 10_000)
            .with(Dimension::MemoryBytes, 100_000)
            .with(Dimension::RetainedBytes, 100_000)
            .with(Dimension::NestingDepth, 10);
        let ledger = ResourceLedger::new(q);
        let mut grant = ledger.admit(Estimate::known(q)).unwrap();
        let int = Domain {
            declared: DeclaredType::Integer,
            nullable: true,
        };
        let id = [7; 16];
        let fields = [FieldBinding { id, domain: int }];
        let three = Value::Integer(BigInt::from_i64(3, &mut grant).unwrap());
        let ast = [Predicate::Compare(
            CompareOp::Eq,
            Operand::Field(id),
            Operand::Literal(int, &three),
        )];
        let params = FrozenParameters::bind(&[], &[], &mut grant).unwrap();
        let checked = CheckedExpression::check(&ast, &fields, params, &mut grant).unwrap();
        // Test-only caller fixture; no Security permission or source proof.
        let rows = [
            Value::Integer(BigInt::from_i64(3, &mut grant).unwrap()),
            Value::Integer(BigInt::from_i64(4, &mut grant).unwrap()),
            Value::Null,
        ];
        let expected = [
            FilterDecision::Retain,
            FilterDecision::DiscardFalse,
            FilterDecision::DiscardUnknown,
        ];
        for (row, expected) in rows.iter().zip(expected) {
            assert_eq!(
                filter(&checked, core::slice::from_ref(row), &mut grant).unwrap(),
                expected
            );
        }
        assert_eq!(
            filter(&checked, &[Value::Boolean(true)], &mut grant)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidValue
        );
        assert_eq!(
            filter::<Value<'_>>(&checked, &[], &mut grant)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidValue
        );
    }
}
