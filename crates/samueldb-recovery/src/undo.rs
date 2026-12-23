//! An incomplete or uncertain original operation is never an abort, never an
//! allocation rollback, and cannot transfer writer authority.
use crate::recovery_state::RecoveryStatus;

pub(crate) fn unresolved_status(has_open_terminal: bool) -> RecoveryStatus {
    if has_open_terminal {
        RecoveryStatus::UnknownOutcome
    } else {
        RecoveryStatus::PrefixCandidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_terminal_is_not_an_abort() {
        assert_eq!(unresolved_status(true), RecoveryStatus::UnknownOutcome);
    }
}
