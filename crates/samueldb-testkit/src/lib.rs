//! Developer-only first-profile verification helpers. No release authorization,
//! provider substitution, network/durable activation or fixture-generated receipts.
#![forbid(unsafe_code)]

#[cfg(feature = "g1-v")]
pub mod contract_lint;
#[cfg(feature = "g1-v")]
pub mod database;
#[cfg(feature = "g1-v")]
pub mod fault_injection;
#[cfg(feature = "g1-v")]
pub mod fixtures;
#[cfg(feature = "g1-v")]
pub mod property;
#[cfg(feature = "g1-v")]
pub mod safe_rust_gate;
#[cfg(feature = "g1-v")]
pub mod storage;
#[cfg(feature = "g1-v")]
pub mod transactions;

/// A harness can preserve distinct evidence, not promote a design/build result
/// into runtime success. The identity strings are observations supplied by the
/// test runner, not authority for the selected cell.
#[cfg(feature = "g1-v")]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum EvidenceKind {
    Design,
    Build,
    Runtime,
}
#[cfg(feature = "g1-v")]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum EvidenceState {
    NotRun,
    Blocked,
    Failed,
    Interrupted,
    Pass,
}
#[cfg(feature = "g1-v")]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Cell<'a> {
    pub target: &'a str,
    pub ordered_features: &'a [&'a str],
    pub lock_digest: &'a str,
    pub toolchain: &'a str,
}
#[cfg(feature = "g1-v")]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Evidence<'a> {
    pub cell: Cell<'a>,
    pub kind: EvidenceKind,
    pub state: EvidenceState,
}
#[cfg(feature = "g1-v")]
impl Evidence<'_> {
    /// Exact supplied record match only, never an attestation or aggregate pass.
    pub fn is_pass_for(&self, cell: Cell<'_>, kind: EvidenceKind) -> bool {
        self.cell == cell && self.kind == kind && self.state == EvidenceState::Pass
    }
}

#[cfg(feature = "g1-v")]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ObservationMismatch {
    Identity,
    Lifecycle,
    Capability,
    Genesis,
    ResourceLedger,
    HeldResources,
    ConsumedResources,
    ResourceLimit,
    RepeatOutcome,
    MissingObservation,
    Value,
}
#[cfg(feature = "g1-v")]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum CheckFailure {
    Owner(samueldb_error::G1vError),
    Mismatch(ObservationMismatch),
}
#[cfg(feature = "g1-v")]
impl From<samueldb_error::G1vError> for CheckFailure {
    fn from(error: samueldb_error::G1vError) -> Self {
        Self::Owner(error)
    }
}
#[cfg(feature = "g1-v")]
pub type CheckResult<T> = core::result::Result<T, CheckFailure>;

#[cfg(all(test, feature = "g1-v"))]
mod tests {
    use super::*;

    #[test]
    fn design_pass_is_not_runtime_pass_nor_other_cell_pass() {
        let cell = Cell {
            target: "fixture-A",
            ordered_features: &["g1-v"],
            lock_digest: "test digest",
            toolchain: "test toolchain",
        };
        let record = Evidence {
            cell,
            kind: EvidenceKind::Design,
            state: EvidenceState::Pass,
        };
        assert!(record.is_pass_for(cell, EvidenceKind::Design));
        assert!(!record.is_pass_for(cell, EvidenceKind::Runtime));
        assert!(!record.is_pass_for(
            Cell {
                target: "fixture-B",
                ..cell
            },
            EvidenceKind::Design
        ));
    }
}

#[cfg(feature = "d1c-recovery-fixture")]
pub mod recovery;
#[cfg(all(feature = "d1c-recovery-fixture", feature = "g1-v"))]
compile_error!("Select D1C recovery fixture independently of G1-V");
