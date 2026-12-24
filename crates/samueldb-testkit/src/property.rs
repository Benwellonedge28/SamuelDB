//! Reproducible actual Numeric-owner probes against independently computed
//! native exact bounded oracles. Fixture bounds constrain test inputs only,
//! never production precision. A stopped or zero-case run cannot be Pass.
use crate::fixtures::matches_i128;
use core::cmp::Ordering;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_numeric::{
    integer_add, integer_cmp, integer_div_rem, integer_mul, integer_sub, BigInt, BigRational,
};
use samueldb_resource::RequestGrant;

/// Exact independent assertion selected before a case runs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NumericProperty {
    Add,
    Subtract,
    Multiply,
    Compare,
    QuotientRemainder,
    RationalSum,
}
/// One deterministic case, independently generated without candidate output.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PropertyCase {
    pub property: NumericProperty,
    pub operands: [i64; 4],
}
/// Independent numeric expectation; two entries mean quotient/remainder or
/// canonical rational numerator/denominator, not two alternative answers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Expected {
    Integer(i128),
    Pair(i128, i128),
    Ordering(Ordering),
}
/// Shrinking is a separate observed step. Resource refusal is not proof that
/// the shrunk candidate satisfies or fails the original assertion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShrinkObservation {
    Unchanged,
    SameFailure {
        case: PropertyCase,
        expected: Expected,
    },
    NoMismatch {
        case: PropertyCase,
        expected: Expected,
    },
    Blocked {
        case: PropertyCase,
        code: ErrorCode,
    },
}
/// Failure preserves its original case and expected oracle; optional shrink
/// is a separately recomputed case retaining the identical assertion failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PropertyFailure {
    pub seed: u64,
    pub case_index: u64,
    pub original: PropertyCase,
    pub expected: Expected,
    pub shrunk: ShrinkObservation,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PropertyObservation {
    NotRun {
        seed: u64,
    },
    Pass {
        seed: u64,
        cases: u64,
    },
    Fail(PropertyFailure),
    /// Valid selected-domain case returned a contradictory owner refusal,
    /// preserving the complete original expectation instead of a skip.
    OwnerRefusal {
        seed: u64,
        case_index: u64,
        case: PropertyCase,
        expected: Expected,
        code: ErrorCode,
    },
    Blocked {
        seed: u64,
        case_index: u64,
        property: NumericProperty,
        code: ErrorCode,
    },
}
/// Explicit test-only deterministic LCG; wrapping is intentional generator
/// arithmetic and never used for numerical expected results.
struct Generator(u64);
impl Generator {
    fn draw(&mut self) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 as i64
    }
    fn case(&mut self, index: u64) -> PropertyCase {
        let p = match index % 6 {
            0 => NumericProperty::Add,
            1 => NumericProperty::Subtract,
            2 => NumericProperty::Multiply,
            3 => NumericProperty::Compare,
            4 => NumericProperty::QuotientRemainder,
            _ => NumericProperty::RationalSum,
        };
        let (a, b, c, d) = (self.draw(), self.draw(), self.draw(), self.draw());
        let operands = match p {
            NumericProperty::QuotientRemainder => [a, if b == 0 { 1 } else { b }, 0, 0],
            // Small exact signed numerators/positive denominators bound cross
            // products for the independent i128 oracle, not the candidate.
            NumericProperty::RationalSum => [
                a % 1000,
                (b.unsigned_abs() % 99 + 1) as i64,
                c % 1000,
                (d.unsigned_abs() % 99 + 1) as i64,
            ],
            _ => [a, b, 0, 0],
        };
        PropertyCase {
            property: p,
            operands,
        }
    }
}
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}
impl PropertyCase {
    /// Full independent i128 domain for two i64 integer operands, and an
    /// explicitly bounded positive-denominator oracle for rational cases.
    pub fn expected(self) -> Result<Expected> {
        let [a, b, c, d] = self.operands.map(i128::from);
        Ok(match self.property {
            NumericProperty::Add => Expected::Integer(a + b),
            NumericProperty::Subtract => Expected::Integer(a - b),
            NumericProperty::Multiply => Expected::Integer(a * b),
            NumericProperty::Compare => Expected::Ordering(a.cmp(&b)),
            NumericProperty::QuotientRemainder => {
                if b == 0 {
                    return Err(invalid());
                }
                Expected::Pair(a / b, a % b)
            }
            NumericProperty::RationalSum => {
                if b <= 0 || d <= 0 {
                    return Err(invalid());
                }
                let n = a
                    .checked_mul(d)
                    .and_then(|v| c.checked_mul(b).and_then(|x| v.checked_add(x)))
                    .ok_or_else(invalid)?;
                let denominator = b.checked_mul(d).ok_or_else(invalid)?;
                let divisor = i128::try_from(gcd(n.unsigned_abs(), denominator.unsigned_abs()))
                    .map_err(|_| invalid())?;
                Expected::Pair(n / divisor, denominator / divisor)
            }
        })
    }
    fn shrink_once(self) -> Self {
        let mut result = self;
        result.operands = result.operands.map(|v| v / 2);
        match self.property {
            NumericProperty::QuotientRemainder => {
                if result.operands[1] == 0 {
                    result.operands[1] = self.operands[1]
                }
            }
            NumericProperty::RationalSum => {
                result.operands[1] = result.operands[1].max(1);
                result.operands[3] = result.operands[3].max(1);
            }
            _ => (),
        }
        result
    }
}
/// One actual candidate check. No use of expected-result reconstruction from
/// Numeric's algorithms; bounded oracle uses only independent native arithmetic.
fn check(case: PropertyCase, expected: Expected, g: &mut RequestGrant<'_>) -> Result<bool> {
    let [a, b, c, d] = case.operands;
    g.consume_work(1)?;
    let x = BigInt::from_i64(a, g)?;
    let y = BigInt::from_i64(b, g)?;
    let correct = match (case.property, expected) {
        (NumericProperty::Compare, Expected::Ordering(order)) => integer_cmp(&x, &y, g)? == order,
        (NumericProperty::QuotientRemainder, Expected::Pair(q, r)) => {
            let (actual_q, actual_r) = integer_div_rem(&x, &y, g)?;
            let ok = matches_i128(&actual_q, q, g)? && matches_i128(&actual_r, r, g)?;
            actual_q.release_checked()?;
            actual_r.release_checked()?;
            ok
        }
        (NumericProperty::RationalSum, Expected::Pair(n, den)) => {
            let z = BigInt::from_i64(c, g)?;
            let w = BigInt::from_i64(d, g)?;
            let left = BigRational::new(&x, &y, g)?;
            let right = BigRational::new(&z, &w, g)?;
            let sum = left.add(&right, g)?;
            let ok =
                matches_i128(sum.numerator(), n, g)? && matches_i128(sum.denominator(), den, g)?;
            z.release_checked()?;
            w.release_checked()?;
            left.release_checked()?;
            right.release_checked()?;
            sum.release_checked()?;
            ok
        }
        (property, Expected::Integer(integer)) => {
            let value = match property {
                NumericProperty::Add => integer_add(&x, &y, g)?,
                NumericProperty::Subtract => integer_sub(&x, &y, g)?,
                NumericProperty::Multiply => integer_mul(&x, &y, g)?,
                _ => return Err(invalid()),
            };
            let ok = matches_i128(&value, integer, g)?;
            value.release_checked()?;
            ok
        }
        _ => return Err(invalid()),
    };
    x.release_checked()?;
    y.release_checked()?;
    Ok(correct)
}
/// Deterministic finite caller-selected case count; actual work and backing
/// are charged by the caller's original grant. First observed mismatch or
/// resource stop ends the run, preserving exact seed and case index.
pub fn run_numeric_properties(
    seed: u64,
    cases: u64,
    g: &mut RequestGrant<'_>,
) -> PropertyObservation {
    if cases == 0 {
        return PropertyObservation::NotRun { seed };
    }
    let mut generator = Generator(seed);
    for case_index in 0..cases {
        let case = generator.case(case_index);
        let expected = match case.expected() {
            Ok(v) => v,
            Err(err) => {
                return PropertyObservation::Blocked {
                    seed,
                    case_index,
                    property: case.property,
                    code: err.code(),
                }
            }
        };
        match check(case, expected, g) {
            Ok(true) => (),
            Ok(false) => {
                let candidate = case.shrink_once();
                let shrunk = if candidate != case {
                    match candidate.expected() {
                        Ok(expected) => match check(candidate, expected, g) {
                            Ok(false) => ShrinkObservation::SameFailure {
                                case: candidate,
                                expected,
                            },
                            Ok(true) => ShrinkObservation::NoMismatch {
                                case: candidate,
                                expected,
                            },
                            Err(err) => ShrinkObservation::Blocked {
                                case: candidate,
                                code: err.code(),
                            },
                        },
                        Err(err) => ShrinkObservation::Blocked {
                            case: candidate,
                            code: err.code(),
                        },
                    }
                } else {
                    ShrinkObservation::Unchanged
                };
                return PropertyObservation::Fail(PropertyFailure {
                    seed,
                    case_index,
                    original: case,
                    expected,
                    shrunk,
                });
            }
            Err(err) => {
                return match err.code() {
                    ErrorCode::ResourceExhausted
                    | ErrorCode::Cancelled
                    | ErrorCode::Deadline
                    | ErrorCode::Expired
                    | ErrorCode::Unavailable => PropertyObservation::Blocked {
                        seed,
                        case_index,
                        property: case.property,
                        code: err.code(),
                    },
                    _ => PropertyObservation::OwnerRefusal {
                        seed,
                        case_index,
                        case,
                        expected,
                        code: err.code(),
                    },
                };
            }
        }
    }
    PropertyObservation::Pass { seed, cases }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn actual_seeded_numeric_lanes_reproduce_and_no_budget_is_not_pass() {
        let limits = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8_000_000)
            .with(Dimension::RetainedBytes, 8_000_000)
            .with(Dimension::InputBytes, 256)
            .with(Dimension::WorkUnits, 20_000_000);
        let first = ResourceLedger::new(limits);
        let second = ResourceLedger::new(limits);
        let mut a = first.admit(Estimate::known(limits)).unwrap();
        let mut b = second.admit(Estimate::known(limits)).unwrap();
        let expected = PropertyObservation::Pass {
            seed: 0x9e37,
            cases: 120,
        };
        assert_eq!(run_numeric_properties(0x9e37, 120, &mut a), expected);
        assert_eq!(run_numeric_properties(0x9e37, 120, &mut b), expected);
        let empty = ResourceLedger::new(Quantities::ZERO);
        let mut g = empty.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert_eq!(
            run_numeric_properties(0, 0, &mut g),
            PropertyObservation::NotRun { seed: 0 }
        );
        assert!(matches!(
            run_numeric_properties(0, 3, &mut g),
            PropertyObservation::Blocked {
                seed: 0,
                case_index: 0,
                code: ErrorCode::ResourceExhausted,
                ..
            }
        ));
        drop(a);
        drop(b);
        drop(g);
        assert_eq!(first.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(second.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn native_oracle_edge_values_and_reduced_rational() {
        let case = PropertyCase {
            property: NumericProperty::QuotientRemainder,
            operands: [i64::MIN, -1, 0, 0],
        };
        assert_eq!(case.expected().unwrap(), Expected::Pair(1i128 << 63, 0));
        let case = PropertyCase {
            property: NumericProperty::RationalSum,
            operands: [1, 3, 2, 3],
        };
        assert_eq!(case.expected().unwrap(), Expected::Pair(1, 1));
        let case = PropertyCase {
            property: NumericProperty::RationalSum,
            operands: [-1, 3, 1, 3],
        };
        assert_eq!(case.expected().unwrap(), Expected::Pair(0, 1));
    }
}
