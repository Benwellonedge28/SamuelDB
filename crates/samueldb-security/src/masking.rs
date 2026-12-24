//! Fixed local projection, no suppressed values inspected or output authority.
use crate::{FactBasis, Handling, HandlingFact};
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum FieldValue {
    Absent,
    Null,
    Unsigned(u64),
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum ProjectedValue {
    Omitted,
    Absent,
    Null,
    Unsigned(u64),
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Projection {
    pub public: ProjectedValue,
    pub protected: ProjectedValue,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionError {
    Denied,
}
fn selected(value: &FieldValue) -> ProjectedValue {
    match *value {
        FieldValue::Absent => ProjectedValue::Absent,
        FieldValue::Null => ProjectedValue::Null,
        FieldValue::Unsigned(v) => ProjectedValue::Unsigned(v),
    }
}
pub fn project(
    basis: FactBasis,
    mask: [bool; 2],
    public: &FieldValue,
    protected: &FieldValue,
    handling: HandlingFact,
) -> Result<Projection, ProjectionError> {
    if mask[1]
        && (handling.basis() != basis || handling.disposition() != Handling::CandidateEligible)
    {
        return Err(ProjectionError::Denied);
    }
    Ok(Projection {
        public: if mask[0] {
            selected(public)
        } else {
            ProjectedValue::Omitted
        },
        protected: if mask[1] {
            selected(protected)
        } else {
            ProjectedValue::Omitted
        },
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{handling, FixtureLabel, LabelFact};
    #[test]
    fn protected_gate_and_omission_matrix() {
        let b = FactBasis {
            issuer: 1,
            audience: 2,
            policy_generation: 3,
            slot: 4,
        };
        let labels = [
            FixtureLabel::Public,
            FixtureLabel::Internal,
            FixtureLabel::Confidential,
            FixtureLabel::Restricted,
        ];
        let mut n = 0;
        for clearance in labels {
            for label in labels {
                for complete in [false, true] {
                    for verified in [false, true] {
                        for select in [false, true] {
                            let h = handling(
                                b,
                                clearance,
                                LabelFact::Observed {
                                    basis: b,
                                    verified,
                                    complete,
                                    label,
                                },
                            );
                            let allowed = verified && complete && label <= clearance;
                            let result = project(
                                b,
                                [true, select],
                                &FieldValue::Null,
                                &FieldValue::Unsigned(0),
                                h,
                            );
                            if select && !allowed {
                                assert!(result.is_err());
                            } else {
                                assert!(
                                    matches!(result,Ok(p) if p.public==ProjectedValue::Null&&p.protected==if select{ProjectedValue::Unsigned(0)}else{ProjectedValue::Omitted})
                                );
                            }
                            n += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(n, 128);
        let h = handling(
            b,
            FixtureLabel::Public,
            LabelFact::Observed {
                basis: b,
                verified: true,
                complete: true,
                label: FixtureLabel::Public,
            },
        );
        assert!(project(
            FactBasis { slot: 9, ..b },
            [false, true],
            &FieldValue::Absent,
            &FieldValue::Unsigned(u64::MAX),
            h
        )
        .is_err());
    }
}
