//! Private original release intent and historical receipt resolution only.
//! No privacy mechanism, sampling, spend admission, data or release authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Intent {
    pub operation: u128,
    pub domain: u128,
    pub audience: u128,
    pub template: u128,
    pub data_epoch: u64,
    pub mechanism: u64,
    pub parameter_digest: [u8; 32],
    pub template_digest: [u8; 32],
    pub group_digest: [u8; 32],
    pub budget_domain: u128,
}
impl Intent {
    fn valid(self) -> bool {
        self.operation != 0
            && self.domain != 0
            && self.audience != 0
            && self.template != 0
            && self.budget_domain != 0
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lookup {
    Missing,
    Unavailable,
    Pending {
        intent: Intent,
        reservation_ref: u128,
    },
    Committed {
        intent: Intent,
        reservation_ref: u128,
        spend_ref: u128,
        result_ref: u128,
        terminal_ref: u128,
    },
    Aborted {
        intent: Intent,
        terminal_ref: u128,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeFact {
    Missing,
    Observed {
        domain: u128,
        audience: u128,
        data_epoch: u64,
        template: u128,
        mechanism: u64,
        policy_generation: u64,
        eligible: bool,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QualificationFact {
    Missing,
    Observed {
        intent: Intent,
        mechanism_qualified: bool,
        composition_qualified: bool,
        budget_authority_qualified: bool,
    },
}
/// Original candidate reservation proposal only, not budget or release authority.
/// ```compile_fail
/// use samueldb_governance::ReserveProposal;
/// let _ = ReserveProposal(unreachable!());
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReserveProposal(Intent);
impl ReserveProposal {
    pub fn original(&self) -> Intent {
        self.0
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseDisposition {
    Conflict,
    Denied,
    Unresolved,
    ResolveOriginal {
        reservation_ref: u128,
    },
    HistoricalCommitted {
        reservation_ref: u128,
        spend_ref: u128,
        result_ref: u128,
        terminal_ref: u128,
    },
    HistoricalAborted {
        terminal_ref: u128,
    },
    CandidateReserve(ReserveProposal),
}
pub fn resolve_release(
    intent: Intent,
    lookup: Lookup,
    scope: ScopeFact,
    policy_generation: u64,
    qualification: QualificationFact,
) -> ReleaseDisposition {
    use ReleaseDisposition::*;
    if !intent.valid() {
        return Denied;
    }
    let prior = match lookup {
        Lookup::Pending { intent, .. }
        | Lookup::Committed { intent, .. }
        | Lookup::Aborted { intent, .. } => Some(intent),
        _ => None,
    };
    if prior.is_some_and(|old| old != intent) {
        return Conflict;
    }
    if lookup == Lookup::Unavailable {
        return Unresolved;
    }
    match scope {
        ScopeFact::Missing => return Unresolved,
        ScopeFact::Observed {
            domain,
            audience,
            data_epoch,
            template,
            mechanism,
            policy_generation: g,
            eligible,
        } if domain == intent.domain
            && audience == intent.audience
            && data_epoch == intent.data_epoch
            && template == intent.template
            && mechanism == intent.mechanism
            && g == policy_generation
            && eligible => {}
        _ => return Denied,
    }
    match lookup {
        Lookup::Pending {
            reservation_ref, ..
        } if reservation_ref != 0 => ResolveOriginal { reservation_ref },
        Lookup::Committed {
            reservation_ref,
            spend_ref,
            result_ref,
            terminal_ref,
            ..
        } if reservation_ref != 0 && spend_ref != 0 && result_ref != 0 && terminal_ref != 0 => {
            HistoricalCommitted {
                reservation_ref,
                spend_ref,
                result_ref,
                terminal_ref,
            }
        }
        Lookup::Aborted { terminal_ref, .. } if terminal_ref != 0 => {
            HistoricalAborted { terminal_ref }
        }
        Lookup::Missing => match qualification {
            QualificationFact::Missing => Unresolved,
            QualificationFact::Observed {
                intent: observed,
                mechanism_qualified: true,
                composition_qualified: true,
                budget_authority_qualified: true,
            } if observed == intent => CandidateReserve(ReserveProposal(intent)),
            _ => Denied,
        },
        _ => Unresolved,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_true_missing_can_propose_original_reservation() {
        let intent = Intent {
            operation: 1,
            domain: 2,
            audience: 3,
            template: 4,
            data_epoch: 5,
            mechanism: 6,
            parameter_digest: [7; 32],
            template_digest: [8; 32],
            group_digest: [9; 32],
            budget_domain: 10,
        };
        let scope = ScopeFact::Observed {
            domain: 2,
            audience: 3,
            data_epoch: 5,
            template: 4,
            mechanism: 6,
            policy_generation: 11,
            eligible: true,
        };
        let qual = QualificationFact::Observed {
            intent,
            mechanism_qualified: true,
            composition_qualified: true,
            budget_authority_qualified: true,
        };
        assert_eq!(
            resolve_release(
                intent,
                Lookup::Pending {
                    intent,
                    reservation_ref: 12
                },
                scope,
                11,
                qual
            ),
            ReleaseDisposition::ResolveOriginal {
                reservation_ref: 12
            }
        );
        assert_eq!(
            resolve_release(
                Intent {
                    group_digest: [0; 32],
                    ..intent
                },
                Lookup::Pending {
                    intent,
                    reservation_ref: 12
                },
                scope,
                11,
                qual
            ),
            ReleaseDisposition::Conflict
        );
        assert_eq!(
            resolve_release(intent, Lookup::Unavailable, scope, 11, qual),
            ReleaseDisposition::Unresolved
        );
        assert_eq!(
            resolve_release(
                intent,
                Lookup::Committed {
                    intent,
                    reservation_ref: 12,
                    spend_ref: 13,
                    result_ref: 14,
                    terminal_ref: 15
                },
                scope,
                11,
                qual
            ),
            ReleaseDisposition::HistoricalCommitted {
                reservation_ref: 12,
                spend_ref: 13,
                result_ref: 14,
                terminal_ref: 15
            }
        );
        assert_eq!(
            resolve_release(
                intent,
                Lookup::Aborted {
                    intent,
                    terminal_ref: 15
                },
                scope,
                11,
                qual
            ),
            ReleaseDisposition::HistoricalAborted { terminal_ref: 15 }
        );
        assert_eq!(
            resolve_release(
                intent,
                Lookup::Missing,
                scope,
                11,
                QualificationFact::Missing
            ),
            ReleaseDisposition::Unresolved
        );
        let ReleaseDisposition::CandidateReserve(proposal) =
            resolve_release(intent, Lookup::Missing, scope, 11, qual)
        else {
            panic!("missing proposal")
        };
        assert_eq!(proposal.original(), intent);
        assert_eq!(
            resolve_release(intent, Lookup::Missing, scope, 12, qual),
            ReleaseDisposition::Denied
        );
    }
}
