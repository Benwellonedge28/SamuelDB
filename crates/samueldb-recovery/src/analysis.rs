//! Select only the independently identified authority; distinguish physical
//! coverage from logical commit/catalog and allocation frontiers.
use crate::validation::PhysicalCoordinate;

/// Inert independently supplied recovery cut. No authority can be inferred
/// from equality of numeric coordinates alone. Physical coverage is inclusive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecoveryCut {
    pub frontier: u64,
    pub catalog_epoch: u64,
    pub high_water: u128,
    pub physical: Option<PhysicalCoordinate>,
}
impl RecoveryCut {
    pub(crate) fn structurally_valid(self) -> bool {
        self.catalog_epoch <= self.frontier
            && self.high_water >= 1
            && self
                .physical
                .is_none_or(|p| p.writer != [0; 16] && p.object != 0)
            && (self.physical.is_some()
                || (self.frontier == 0 && self.catalog_epoch == 0 && self.high_water == 1))
    }
}
/// Caller supplies observation after independent authority-selection proof;
/// structural classification cannot mint selected root/permission evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthorityObservation {
    CurrentIntact,
    CurrentTornOlderCandidate,
    CurrentIntactMissingDependency,
    ConflictingAuthority,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthorityDisposition {
    CurrentCandidate,
    OlderNeedsContinuity,
    FencedIncomplete,
    Corrupt,
    Unknown,
}
pub const fn classify_selected_authority(observed: AuthorityObservation) -> AuthorityDisposition {
    match observed {
        AuthorityObservation::CurrentIntact => AuthorityDisposition::CurrentCandidate,
        AuthorityObservation::CurrentTornOlderCandidate => {
            AuthorityDisposition::OlderNeedsContinuity
        }
        AuthorityObservation::CurrentIntactMissingDependency => {
            AuthorityDisposition::FencedIncomplete
        }
        AuthorityObservation::ConflictingAuthority => AuthorityDisposition::Corrupt,
        AuthorityObservation::Unknown => AuthorityDisposition::Unknown,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intact_higher_missing_dependency_never_falls_back() {
        assert_eq!(
            classify_selected_authority(AuthorityObservation::CurrentIntactMissingDependency),
            AuthorityDisposition::FencedIncomplete
        );
        assert_eq!(
            classify_selected_authority(AuthorityObservation::CurrentTornOlderCandidate),
            AuthorityDisposition::OlderNeedsContinuity
        );
        assert_eq!(
            classify_selected_authority(AuthorityObservation::ConflictingAuthority),
            AuthorityDisposition::Corrupt
        );
        assert_eq!(
            classify_selected_authority(AuthorityObservation::Unknown),
            AuthorityDisposition::Unknown
        );
    }
}
