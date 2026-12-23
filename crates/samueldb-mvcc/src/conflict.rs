//! One-writer G1-V exact predecessor comparison. This is not an optimistic
//! predicate journal or a second publication/decision gate.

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
