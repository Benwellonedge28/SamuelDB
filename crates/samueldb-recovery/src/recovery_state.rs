//! Private replay carrier and independent readiness distinctions. No recovered
//! provider-instance/fence handoff can be fabricated from structural replay.
use crate::analysis::RecoveryCut;
use samueldb_error::Result;
use samueldb_transaction::ReplayState;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryStatus {
    PrefixCandidate,
    TornSuffix,
    Incomplete,
    UnknownOutcome,
    Fenced,
}

/// Inert aggregate of original reservation/terminal replay evidence; unknown
/// is never synthesized as an abort. No operation-binding disclosure.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TerminalInventory {
    pub committed: u64,
    pub aborted: u64,
    pub unknown: u64,
}
/// Owns only a Transaction replay candidate, never usable writer/registry
/// authority. Real RecoveredStateSource adoption remains held pending original
/// verified live provider identity and owned retention transfer.
/// ```compile_fail
/// use samueldb_recovery::RecoveryState;
/// fn promote(r: RecoveryState<'_>) { r.into_live_writer(); }
/// ```
pub struct RecoveryState<'a> {
    pub(crate) replay: ReplayState<'a>,
    pub(crate) status: RecoveryStatus,
    pub(crate) cut: RecoveryCut,
    pub(crate) prefix_verified: bool,
    pub(crate) all_terminal_known: bool,
    pub(crate) terminals: Option<TerminalInventory>,
}
impl<'a> RecoveryState<'a> {
    pub const fn status(&self) -> RecoveryStatus {
        self.status
    }
    pub const fn cut(&self) -> RecoveryCut {
        self.cut
    }
    pub const fn prefix_verified(&self) -> bool {
        self.prefix_verified
    }
    pub const fn allocation_ledger_verified(&self) -> bool {
        self.prefix_verified
    }
    pub const fn writer_ready(&self) -> bool {
        false
    }
    /// Independent terminal completeness, not a receipt or permission to
    /// disclose a particular operation identity.
    pub const fn terminal_outcomes_known(&self) -> bool {
        self.all_terminal_known
    }
    /// None on an incomplete/fenced prefix; never a receipt or query authority.
    pub const fn terminal_inventory(&self) -> Option<TerminalInventory> {
        self.terminals
    }
    pub fn release_checked(self) -> Result<()> {
        self.replay.release_checked()
    }
}
