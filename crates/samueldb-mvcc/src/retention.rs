//! Conservative classification of provider-observed exact dependencies.
//! No independent counters, root inventory, ticket handback or memory disposal.

use crate::RootCut;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RootStatus {
    Current,
    Retired,
    PrivateInstallation,
    DetachedCleanup,
    Uncertain,
}

/// Observed by the single authoritative provider registry, not an MVCC lease
/// book. registered_pins includes all still-accounted records, even closed
/// parents awaiting child drain, and any counted writer-base pin. Child
/// borrows and private/uncertain custody are independently protective.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct DependencyCounts {
    pub registered_pins: u64,
    pub registered_children: u64,
    pub writer_base_live: bool,
    pub private_or_uncertain_custody: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetentionDecision {
    Keep,
    /// Logical eligibility only, not authority to detach or refund. The
    /// original provider must re-evaluate at its own exact root gate, move
    /// payload to cleanup owner, and dispose outside the lock. Resource
    /// owner then settles its ticket independently.
    EligibleForOwnerDetach,
}

/// Pure decision for a single already observed root: caller retains exact
/// root identity and complete provider observations. No new pin, numeric
/// frontier floor, reclamation engine or early refund is produced.
pub fn classify_retention(
    _root: &RootCut<'_, '_>,
    status: RootStatus,
    dependencies: DependencyCounts,
) -> RetentionDecision {
    classify(status, dependencies)
}

/// Inert exact cut identity comparison for a detached-root cleanup
/// observation. True is not proof of disposal, nor a reusable refund receipt.
/// A successor using the same slot cannot match a different original root ID.
pub fn matches_detached_root<'a>(original: &RootCut<'_, 'a>, cleanup: &RootCut<'_, 'a>) -> bool {
    original.same_cut(cleanup)
}

fn classify(status: RootStatus, deps: DependencyCounts) -> RetentionDecision {
    if status == RootStatus::Retired
        && deps.registered_pins == 0
        && deps.registered_children == 0
        && !deps.writer_base_live
        && !deps.private_or_uncertain_custody
    {
        RetentionDecision::EligibleForOwnerDetach
    } else {
        RetentionDecision::Keep
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_or_private_or_unconfirmed_cleanup_stays_protected() {
        let zero = DependencyCounts::default();
        for status in [
            RootStatus::Current,
            RootStatus::PrivateInstallation,
            RootStatus::DetachedCleanup,
            RootStatus::Uncertain,
        ] {
            assert_eq!(classify(status, zero), RetentionDecision::Keep);
        }
        assert_eq!(
            classify(RootStatus::Retired, zero),
            RetentionDecision::EligibleForOwnerDetach
        );
    }
    #[test]
    fn each_independent_dependency_prevents_retirement() {
        let zero = DependencyCounts::default();
        for dependency in [
            DependencyCounts {
                registered_pins: 1,
                ..zero
            },
            DependencyCounts {
                registered_children: 1,
                ..zero
            },
            DependencyCounts {
                writer_base_live: true,
                ..zero
            },
            DependencyCounts {
                private_or_uncertain_custody: true,
                ..zero
            },
            DependencyCounts {
                registered_pins: u64::MAX,
                registered_children: u64::MAX,
                ..zero
            },
        ] {
            assert_eq!(
                classify(RootStatus::Retired, dependency),
                RetentionDecision::Keep
            );
        }
    }
}
