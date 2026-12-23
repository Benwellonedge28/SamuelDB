//! Scoped private synthetic governance evidence and release-intent metadata.
//! No publication, policy authority, placement, erasure or privacy mechanism.
#![forbid(unsafe_code)]
#![no_std]
#[cfg(all(feature = "gov0-evidence", feature = "gov1-release-resolve"))]
compile_error!("Select one independent governance candidate");

#[cfg(feature = "gov0-evidence")]
mod classification;
#[cfg(feature = "gov0-evidence")]
mod evidence_scope;
#[cfg(feature = "gov0-evidence")]
mod lineage;
#[cfg(feature = "gov0-evidence")]
mod provenance;
#[cfg(feature = "gov0-evidence")]
mod quality;
#[cfg(feature = "gov0-evidence")]
mod residency;
#[cfg(feature = "gov0-evidence")]
mod retention;
#[cfg(feature = "gov0-evidence")]
pub use classification::{EffectiveLabel, Label};
#[cfg(feature = "gov0-evidence")]
pub use evidence_scope::{Projection, ProjectionInput};
#[cfg(feature = "gov0-evidence")]
pub use lineage::{LineageCount, LineageEdge};
#[cfg(feature = "gov0-evidence")]
pub use provenance::{ProvenanceResult, ProvenanceTuple, ProvenanceWitness};
#[cfg(feature = "gov0-evidence")]
pub use quality::{CollectorState, QualityInput, QualityResult};
#[cfg(feature = "gov0-evidence")]
pub use residency::{HopEligibility, ResidencyResult};
#[cfg(feature = "gov0-evidence")]
pub use retention::{CopyState, RetentionInput, RetentionResult};

#[cfg(feature = "gov0-evidence")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Basis {
    pub scope: u64,
    pub cut: u64,
    pub revision: u64,
}
#[cfg(feature = "gov0-evidence")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Known<T> {
    Present(T),
    Unknown,
}
#[cfg(feature = "gov0-evidence")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fact<T> {
    pub basis: Basis,
    pub value: T,
}
#[cfg(feature = "gov0-evidence")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceError {
    BasisMismatch,
    DuplicateOccurrence,
    BudgetRefused,
    Exhausted,
}
#[cfg(feature = "gov0-evidence")]
pub(crate) fn units(n: usize) -> Result<u64, EvidenceError> {
    u64::try_from(n).map_err(|_| EvidenceError::Exhausted)
}
#[cfg(feature = "gov0-evidence")]
pub(crate) fn charge(work: &mut u64, n: u64) -> Result<(), EvidenceError> {
    *work = work.checked_sub(n).ok_or(EvidenceError::BudgetRefused)?;
    Ok(())
}
#[cfg(feature = "gov0-evidence")]
pub(crate) fn same_basis(expected: Basis, observed: Basis) -> Result<(), EvidenceError> {
    if expected == observed {
        Ok(())
    } else {
        Err(EvidenceError::BasisMismatch)
    }
}
#[cfg(feature = "gov0-evidence")]
pub enum EvidenceRequest<'a> {
    Classification(&'a [Fact<Known<Label>>]),
    Projection(ProjectionInput<'a>),
    Lineage {
        edges: &'a [LineageEdge],
        complete: bool,
    },
    Provenance {
        expected: ProvenanceTuple,
        witness: Known<ProvenanceWitness>,
    },
    Quality(QualityInput),
    Residency {
        hops: &'a [Fact<HopEligibility>],
        complete: bool,
    },
    Retention(RetentionInput<'a>),
}
#[cfg(feature = "gov0-evidence")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceResult {
    Classification(EffectiveLabel),
    Projection(Projection),
    Lineage(LineageCount),
    Provenance(ProvenanceResult),
    Quality(QualityResult),
    Residency(ResidencyResult),
    Retention(RetentionResult),
}
#[cfg(feature = "gov0-evidence")]
pub fn reduce(
    basis: Basis,
    request: EvidenceRequest<'_>,
    work: &mut u64,
) -> Result<EvidenceResult, EvidenceError> {
    match request {
        EvidenceRequest::Classification(facts) => {
            classification::reduce(basis, facts, work).map(EvidenceResult::Classification)
        }
        EvidenceRequest::Projection(input) => {
            evidence_scope::reduce(basis, input, work).map(EvidenceResult::Projection)
        }
        EvidenceRequest::Lineage { edges, complete } => {
            lineage::reduce(basis, edges, complete, work).map(EvidenceResult::Lineage)
        }
        EvidenceRequest::Provenance { expected, witness } => {
            provenance::reduce(basis, expected, witness, work).map(EvidenceResult::Provenance)
        }
        EvidenceRequest::Quality(input) => {
            quality::reduce(basis, input, work).map(EvidenceResult::Quality)
        }
        EvidenceRequest::Residency { hops, complete } => {
            residency::reduce(basis, hops, complete, work).map(EvidenceResult::Residency)
        }
        EvidenceRequest::Retention(input) => {
            retention::reduce(basis, input, work).map(EvidenceResult::Retention)
        }
    }
}
#[cfg(all(test, feature = "gov0-evidence"))]
#[path = "../../../tests/integration/governance_authority.rs"]
mod governance_authority;
#[cfg(feature = "gov1-release-resolve")]
mod private_releases;
#[cfg(feature = "gov1-release-resolve")]
pub use private_releases::*;
#[cfg(all(test, feature = "gov0-evidence"))]
mod tests {
    use super::*;
    const B: Basis = Basis {
        scope: 1,
        cut: 2,
        revision: 3,
    };
    fn f<T>(value: T) -> Fact<T> {
        Fact { basis: B, value }
    }
    #[test]
    fn complete_extent_basis_unknown_and_precharge() {
        let edges = [
            LineageEdge {
                origin: 1,
                transform: 9,
                occurrence: 10,
                basis: B,
            },
            LineageEdge {
                origin: 2,
                transform: 9,
                occurrence: 11,
                basis: B,
            },
        ];
        let mut work = 2;
        assert_eq!(
            reduce(
                B,
                EvidenceRequest::Lineage {
                    edges: &edges,
                    complete: true
                },
                &mut work
            ),
            Err(EvidenceError::BudgetRefused)
        );
        assert_eq!(work, 2);
        work = 3;
        assert_eq!(
            reduce(
                B,
                EvidenceRequest::Lineage {
                    edges: &edges,
                    complete: false
                },
                &mut work
            ),
            Ok(EvidenceResult::Lineage(LineageCount {
                count: 2,
                complete: false
            }))
        );
        let duplicate = [
            edges[0],
            LineageEdge {
                occurrence: 10,
                ..edges[1]
            },
        ];
        work = 3;
        assert_eq!(
            reduce(
                B,
                EvidenceRequest::Lineage {
                    edges: &duplicate,
                    complete: true
                },
                &mut work
            ),
            Err(EvidenceError::DuplicateOccurrence)
        );
        let facts = [
            f(Known::Present(true)),
            f(Known::Present(false)),
            f(Known::Unknown),
            f(Known::Unknown),
        ];
        work = 4;
        assert_eq!(
            reduce(
                B,
                EvidenceRequest::Projection(ProjectionInput {
                    basis: B,
                    source_members: [true, true, true, false],
                    selected: [true, false, true, true],
                    facts: &facts
                }),
                &mut work
            ),
            Ok(EvidenceResult::Projection(Projection([
                Some(Known::Present(true)),
                None,
                Some(Known::Unknown),
                None
            ])))
        );
        let hops = [
            f(HopEligibility::Prohibited),
            Fact {
                basis: Basis { cut: 4, ..B },
                value: HopEligibility::Unknown,
            },
        ];
        work = 2;
        assert_eq!(
            reduce(
                B,
                EvidenceRequest::Residency {
                    hops: &hops,
                    complete: true
                },
                &mut work
            ),
            Err(EvidenceError::BasisMismatch)
        );
    }
    #[test]
    fn closure_and_quality_precedence_matrix() {
        let cases = [Known::Unknown, Known::Present(false), Known::Present(true)];
        let states = [CopyState::Removed, CopyState::Retained, CopyState::Unknown];
        let mut count = 0;
        for hold in cases {
            for pin in cases {
                for a in states {
                    for b in states {
                        for complete in [false, true] {
                            let facts = [f(a), f(b)];
                            let mut w = 4;
                            let expected =
                                if hold == Known::Present(true) || pin == Known::Present(true) {
                                    RetentionResult::Blocked
                                } else if hold == Known::Unknown
                                    || pin == Known::Unknown
                                    || !complete
                                    || a == CopyState::Unknown
                                    || b == CopyState::Unknown
                                {
                                    RetentionResult::Unresolved
                                } else if a == CopyState::Retained || b == CopyState::Retained {
                                    RetentionResult::ResidualCopies
                                } else {
                                    RetentionResult::ObservedClosed
                                };
                            assert_eq!(
                                reduce(
                                    B,
                                    EvidenceRequest::Retention(RetentionInput {
                                        copies: &facts,
                                        complete,
                                        hold: f(hold),
                                        pin: f(pin)
                                    }),
                                    &mut w
                                ),
                                Ok(EvidenceResult::Retention(expected))
                            );
                            assert_eq!(w, 0);
                            count += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(count, 162);
        let mut w = 1;
        assert_eq!(
            reduce(
                B,
                EvidenceRequest::Quality(QualityInput {
                    basis: B,
                    expected_fixture: 1,
                    actual_fixture: 1,
                    expected_oracle: 2,
                    actual_oracle: 2,
                    observed_violation: true,
                    collector: CollectorState::Interrupted,
                    all_required_pass: false
                }),
                &mut w
            ),
            Ok(EvidenceResult::Quality(QualityResult::Fail))
        );
        let expected = ProvenanceTuple {
            basis: B,
            digest: [1; 32],
            transform: 2,
            origin: 3,
        };
        w = 1;
        assert_eq!(
            reduce(
                B,
                EvidenceRequest::Provenance {
                    expected,
                    witness: Known::Present(ProvenanceWitness {
                        observed: ProvenanceTuple {
                            origin: 4,
                            ..expected
                        },
                        verified: true
                    })
                },
                &mut w
            ),
            Ok(EvidenceResult::Provenance(ProvenanceResult::Mismatch))
        );
    }
}
