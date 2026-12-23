//! First-profile structural constraint admission. No cross-row uniqueness/FK
//! decision or CHECK evaluator; these require independent qualified profiles.

use samueldb_error::Result;

/// Explicitly identify requested semantics instead of silently ignoring them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConstraintKind {
    PrimaryKey,
    NotNull,
    Unique,
    ForeignKey,
    Check,
    Default,
    Deferred,
    Cascade,
}

pub fn require_constraint(kind: ConstraintKind) -> Result<()> {
    match kind {
        ConstraintKind::PrimaryKey | ConstraintKind::NotNull => Ok(()),
        _ => Err(crate::unsupported()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    #[test]
    fn unsupported_constraints_never_silently_ignored() {
        assert!(require_constraint(ConstraintKind::PrimaryKey).is_ok());
        assert!(require_constraint(ConstraintKind::NotNull).is_ok());
        for k in [
            ConstraintKind::Unique,
            ConstraintKind::ForeignKey,
            ConstraintKind::Check,
            ConstraintKind::Default,
            ConstraintKind::Deferred,
            ConstraintKind::Cascade,
        ] {
            assert_eq!(
                require_constraint(k).unwrap_err().code(),
                ErrorCode::Unsupported
            );
        }
    }
}
