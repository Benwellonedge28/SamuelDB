//! Sterile local typed operand fixture, never AUTH1 permission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FactBasis {
    pub issuer: u64,
    pub audience: u64,
    pub policy_generation: u64,
    pub slot: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperandValue {
    Unsigned(u64),
    Boolean(bool),
    Null,
    TextUnsupported,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperandFact {
    Missing,
    Observed {
        basis: FactBasis,
        source_verified: bool,
        value: OperandValue,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Predicate {
    EqualUnsigned(u64),
    EqualBoolean(bool),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PredicateFact {
    KnownTrue,
    KnownFalse,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PredicateError {
    TypeMismatch,
    BudgetRefused,
}
pub fn compare_fact(
    basis: FactBasis,
    predicate: Predicate,
    fact: OperandFact,
    work: &mut u64,
) -> Result<PredicateFact, PredicateError> {
    *work = work.checked_sub(1).ok_or(PredicateError::BudgetRefused)?;
    let OperandFact::Observed {
        basis: observed,
        source_verified: true,
        value,
    } = fact
    else {
        return Ok(PredicateFact::Unknown);
    };
    if basis != observed {
        return Ok(PredicateFact::Unknown);
    }
    let equal = match (predicate, value) {
        (Predicate::EqualUnsigned(a), OperandValue::Unsigned(b)) => a == b,
        (Predicate::EqualBoolean(a), OperandValue::Boolean(b)) => a == b,
        _ => return Err(PredicateError::TypeMismatch),
    };
    Ok(if equal {
        PredicateFact::KnownTrue
    } else {
        PredicateFact::KnownFalse
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_typed_comparison_and_budget() {
        let basis = FactBasis {
            issuer: 1,
            audience: 2,
            policy_generation: 3,
            slot: 4,
        };
        for (v, expected) in [
            (OperandValue::Unsigned(0), Ok(PredicateFact::KnownTrue)),
            (OperandValue::Unsigned(1), Ok(PredicateFact::KnownFalse)),
            (
                OperandValue::Boolean(false),
                Err(PredicateError::TypeMismatch),
            ),
            (OperandValue::Null, Err(PredicateError::TypeMismatch)),
            (
                OperandValue::TextUnsupported,
                Err(PredicateError::TypeMismatch),
            ),
        ] {
            let mut w = 1;
            assert_eq!(
                compare_fact(
                    basis,
                    Predicate::EqualUnsigned(0),
                    OperandFact::Observed {
                        basis,
                        source_verified: true,
                        value: v
                    },
                    &mut w
                ),
                expected
            );
            assert_eq!(w, 0);
        }
        let mut w = 1;
        assert_eq!(
            compare_fact(
                basis,
                Predicate::EqualBoolean(false),
                OperandFact::Observed {
                    basis: FactBasis { slot: 9, ..basis },
                    source_verified: true,
                    value: OperandValue::Boolean(false)
                },
                &mut w
            ),
            Ok(PredicateFact::Unknown)
        );
        assert_eq!(
            compare_fact(
                basis,
                Predicate::EqualUnsigned(0),
                OperandFact::Missing,
                &mut w
            ),
            Err(PredicateError::BudgetRefused)
        );
    }
}
