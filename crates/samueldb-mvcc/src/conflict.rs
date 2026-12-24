//! One-writer G1-V exact predecessor comparison. This is not an optimistic
//! predicate journal or a second publication/decision gate.

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod owner_predecessor {
    use crate::{RootCut, VersionPosition};
    use samueldb_core::context::{OperationPermit, PortPhase};
    use samueldb_error::{ErrorCode, Result};

    /// Compare two exact provider-observed roots admitted within the same
    /// current authorized Commit operation. Foreign instance/permit is Denied;
    /// a proved same-instance differing predecessor is Serialization. Physical
    /// provider must still recheck its writer/root in the actual switch gate.
    pub fn require_current_preimage<'a>(
        permit: &OperationPermit<'_, 'a>,
        expected: &RootCut<'_, 'a>,
        current: &RootCut<'_, 'a>,
    ) -> Result<()> {
        permit.validate_current()?;
        if permit.phase() != PortPhase::Commit {
            return Err(crate::refusal(ErrorCode::Denied));
        }
        expected.validate_current(permit)?;
        current.validate_current(permit)?;
        if !expected.same_cut(current) {
            return Err(crate::refusal(ErrorCode::Serialization));
        }
        Ok(())
    }

    /// Compare owner-proved exact scoped key predecessor states for the same
    /// current root. None means positively verified scoped absence, never an
    /// incomplete inventory. This method does not infer membership or examine a
    /// journal; call require_current_preimage and verify complete scope first.
    pub fn require_expected_member<'a>(
        permit: &OperationPermit<'_, 'a>,
        cut: &RootCut<'_, 'a>,
        expected: Option<VersionPosition>,
        observed: Option<VersionPosition>,
    ) -> Result<()> {
        if permit.phase() != PortPhase::Commit {
            return Err(crate::refusal(ErrorCode::Denied));
        }
        cut.validate_current(permit)?;
        compare_member(cut.stamp().frontier(), expected, observed)
    }

    fn compare_member(
        frontier: u64,
        expected: Option<VersionPosition>,
        observed: Option<VersionPosition>,
    ) -> Result<()> {
        if let Some(v) = expected {
            VersionPosition::observed(v.get(), frontier)?;
        }
        if let Some(v) = observed {
            VersionPosition::observed(v.get(), frontier)?;
        }
        if expected != observed {
            return Err(crate::refusal(ErrorCode::Serialization));
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn exact_original_member_conflict_and_absence() {
            let v4 = VersionPosition::observed(4, 5).unwrap();
            let v5 = VersionPosition::observed(5, 5).unwrap();
            assert!(compare_member(5, Some(v4), Some(v4)).is_ok());
            assert!(compare_member(5, None, None).is_ok());
            assert_eq!(
                compare_member(5, Some(v4), Some(v5)).unwrap_err().code(),
                ErrorCode::Serialization
            );
            assert_eq!(
                compare_member(5, None, Some(v4)).unwrap_err().code(),
                ErrorCode::Serialization
            );
            assert_eq!(
                compare_member(4, Some(v5), Some(v5)).unwrap_err().code(),
                ErrorCode::Corrupt
            );
        }
    }
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use owner_predecessor::{require_current_preimage, require_expected_member};

/// Exact deterministic *synthetic* reference only, not an OCC commit gate.
#[cfg(feature = "predicate-fence0-reference")]
pub use predicate_fixture::*;
#[cfg(feature = "predicate-fence0-reference")]
mod predicate_fixture {
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_resource::RequestGrant;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct PredicateScope {
        pub tenant: [u8; 16],
        pub object: [u8; 16],
        pub schema_generation: u64,
        pub comparator_generation: u64,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum ReadFootprint {
        Point(i64),
        Range { lower: i64, upper: i64 },
        WholeObject,
    }
    #[derive(Clone, Copy, Debug)]
    pub struct SealedFootprints<'a> {
        pub scope: PredicateScope,
        pub snapshot: u64,
        pub complete: bool,
        pub metadata_dependency: bool,
        pub footprints: &'a [ReadFootprint],
    }
    #[derive(Clone, Copy, Debug)]
    pub struct ChangedRow {
        pub old: Option<i64>,
        pub new: Option<i64>,
    }
    #[derive(Clone, Copy, Debug)]
    pub struct JournalCommit<'a> {
        pub scope: PredicateScope,
        pub frontier: u64,
        pub complete: bool,
        /// Explicit proof of no changed rows in this supplied scope. Metadata
        /// change is classified independently; never a raw durable proof.
        pub complete_no_row_effect: bool,
        pub metadata_changed: bool,
        pub changed: &'a [ChangedRow],
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum PredicateCandidate {
        EligibleCandidate,
        Conflict,
    }
    fn refuse(code: ErrorCode) -> G1vError {
        G1vError::refusal(code, OperationPhase::Validation)
    }
    fn charge(g: &mut RequestGrant<'_>) -> Result<()> {
        g.consume_work(1)
    }
    fn hits(f: ReadFootprint, key: i64) -> bool {
        match f {
            ReadFootprint::Point(k) => k == key,
            ReadFootprint::Range { lower, upper } => lower <= key && key < upper,
            ReadFootprint::WholeObject => true,
        }
    }
    /// Compare every sealed read footprint with every complete old/new
    /// journal row. No result, including Conflict, leaves incomplete input.
    /// The input is inert fixture evidence and cannot authorize publication.
    pub fn evaluate_predicate_fences(
        captured: &SealedFootprints<'_>,
        decision_frontier: u64,
        journal: &[JournalCommit<'_>],
        g: &mut RequestGrant<'_>,
    ) -> Result<PredicateCandidate> {
        charge(g)?;
        let scope = captured.scope;
        if !captured.complete
            || scope.tenant == [0; 16]
            || scope.object == [0; 16]
            || scope.schema_generation == 0
            || scope.comparator_generation == 0
            || decision_frontier < captured.snapshot
        {
            return Err(refuse(ErrorCode::Unavailable));
        }
        charge(g)?; // footprint list
        let mut metadata_dependency = captured.metadata_dependency;
        for &f in captured.footprints {
            charge(g)?;
            match f {
                ReadFootprint::Range { lower, upper } => {
                    if lower > upper {
                        return Err(refuse(ErrorCode::InvalidValue));
                    }
                    metadata_dependency = true;
                }
                ReadFootprint::WholeObject => metadata_dependency = true,
                ReadFootprint::Point(_) => {}
            }
        }
        charge(g)?; // complete commit inventory
        let mut expected = captured.snapshot;
        let mut conflict = false;
        for commit in journal {
            charge(g)?;
            if expected == decision_frontier {
                return Err(refuse(ErrorCode::Unavailable));
            }
            expected = expected
                .checked_add(1)
                .ok_or_else(|| refuse(ErrorCode::Unavailable))?;
            if commit.frontier != expected || commit.scope != scope || !commit.complete {
                return Err(refuse(ErrorCode::Unavailable));
            }
            charge(g)?;
            if commit.changed.is_empty() != commit.complete_no_row_effect {
                return Err(refuse(ErrorCode::Unavailable));
            }
            if metadata_dependency && commit.metadata_changed {
                conflict = true;
            }
            for row in commit.changed {
                charge(g)?;
                if row.old.is_none() && row.new.is_none() {
                    return Err(refuse(ErrorCode::Unavailable));
                }
                for key in [row.old, row.new].into_iter().flatten() {
                    charge(g)?;
                    for &f in captured.footprints {
                        charge(g)?;
                        if hits(f, key) {
                            conflict = true;
                        }
                    }
                }
            }
        }
        charge(g)?;
        if expected != decision_frontier {
            return Err(refuse(ErrorCode::Unavailable));
        }
        Ok(if conflict {
            PredicateCandidate::Conflict
        } else {
            PredicateCandidate::EligibleCandidate
        })
    }
}
