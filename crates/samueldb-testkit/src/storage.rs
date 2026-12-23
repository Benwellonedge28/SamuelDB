//! Testkit-owned volatile retention schedule. It exercises the supplied actual
//! Core handle, never composes another transaction implementation or calls
//! storage-only proof constructors. The caller supplies independent typed
//! requests and expected values; no test result qualifies a durable provider.
use samueldb_core::{
    database_id::HostRootIdentity, DatabaseHandle, EnginePort, ReadMode, SnapshotStamp,
};
use samueldb_error::{ErrorCode, G1vError, Result};
use samueldb_resource::{Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};

/// Real owner assembly, not a fake backend. Root identity must already have
/// been projected by the qualified host. ProviderOwner is consumed once by
/// MemoryStore admission; constructing this does not open a database.
pub fn memory_candidate<'h, 'a>(
    root: HostRootIdentity<'h, 'a>,
    owner: &'h ProviderOwner,
    clock: &'h SyntheticClock,
    capacity: MemoryCapacity,
) -> Result<MemoryStore<'h, 'a>> {
    MemoryStore::new(root, owner, clock, capacity)
}

#[derive(Clone, Copy, Debug)]
pub struct RetentionBudget {
    pub begin: Quantities,
    pub read: Quantities,
    pub stage: Quantities,
    /// Deliberately insufficient candidate budget selected by the fixture.
    pub refused_commit: Quantities,
    pub commit: Quantities,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetentionStep {
    AdmitOldReader,
    OldBefore,
    AdmitFailedWriter,
    StageFailedWriter,
    RefusedCommit,
    DrainFailedWriter,
    OldAfterRefusal,
    FreshAfterRefusal,
    AdmitWriter,
    StageWriter,
    Install,
    DrainWriter,
    OldAfterInstall,
    FreshAfterInstall,
    EndOldReader,
    LedgerObservation,
}
#[derive(Debug)]
pub enum RetentionFailure {
    Operation {
        step: RetentionStep,
        error: G1vError,
    },
    UnexpectedRefusal {
        expected: ErrorCode,
        actual: ErrorCode,
    },
    UnexpectedInstall,
    ValueMismatch(RetentionStep),
    CutMismatch,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetentionEvidence {
    /// Actual coherent owner observation obtained from the original successful
    /// CommitWrite result, compared to the independently expected coordinates.
    pub installed: SnapshotStamp,
    pub refused: ErrorCode,
    /// Actual owner accounting observations, NOT an exact pin count or proof
    /// of physical root destruction. The provider owns that distinction.
    pub held_before_old_release: Quantities,
    pub held_after_old_release: Quantities,
}
fn at<T>(step: RetentionStep, r: Result<T>) -> core::result::Result<T, RetentionFailure> {
    r.map_err(|error| RetentionFailure::Operation { step, error })
}
fn grant<'a>(
    ledger: &'a ResourceLedger,
    b: Quantities,
    step: RetentionStep,
) -> core::result::Result<RequestGrant<'a>, RetentionFailure> {
    at(step, ledger.admit(Estimate::known(b)))
}

/// Independent expected outcomes, supplied BEFORE actually invoking the
/// operations; the answer is never used to create its own expected value.
pub struct RetentionOracle<V> {
    pub old: V,
    pub new: V,
    pub refused_code: ErrorCode,
    pub next_frontier: u64,
    pub next_catalog_epoch: u64,
    pub scope_revision: u64,
}
/// Execute real Core snapshot/write/commit paths in this order:
/// old reader, candidate with deliberate admission refusal, fresh reader
/// (unchanged), second distinct writer successful install, old and new readers.
/// The caller must supply actual qualified EnginePort and exact same Resource
/// ledger; read/stage builders construct independent typed requests. Inspectors
/// project owner results to the oracle's comparable values, never assign
/// terminal state. A returned success proves only these observed operations,
/// not an injected hook inside publication.
#[allow(clippy::too_many_arguments)]
pub fn verify_retained_swap<'h, 'a, 'c, P, V>(
    db: &DatabaseHandle<'h, 'a, 'c, P>,
    ledger: &'a ResourceLedger,
    budget: RetentionBudget,
    expected: &RetentionOracle<V>,
    mut make_read: impl FnMut(&mut RequestGrant<'a>) -> Result<P::ReadRequest>,
    mut make_stage: impl FnMut(&mut RequestGrant<'a>) -> Result<P::WriteRequest>,
    mut value: impl FnMut(P::ReadResult) -> Result<V>,
    mut installed_stamp: impl FnMut(P::VolatileCommit) -> Result<SnapshotStamp>,
) -> core::result::Result<RetentionEvidence, RetentionFailure>
where
    P: EnginePort<'a>,
    V: PartialEq,
{
    let old = at(
        RetentionStep::AdmitOldReader,
        db.begin_read(
            ReadMode::Snapshot,
            grant(ledger, budget.begin, RetentionStep::AdmitOldReader)?,
        ),
    )?;
    let mut check = |reader: &samueldb_core::ReadTxn<'_, 'h, 'a, 'c, P>, step, oracle: &V| {
        let mut g = grant(ledger, budget.read, step)?;
        let req = at(step, make_read(&mut g))?;
        let actual = at(step, reader.read(req, g))?;
        if &at(step, value(actual))? != oracle {
            return Err(RetentionFailure::ValueMismatch(step));
        }
        Ok(())
    };
    check(&old, RetentionStep::OldBefore, &expected.old)?;
    let mut failed = at(
        RetentionStep::AdmitFailedWriter,
        db.begin_write(grant(
            ledger,
            budget.begin,
            RetentionStep::AdmitFailedWriter,
        )?),
    )?;
    let mut g = grant(ledger, budget.stage, RetentionStep::StageFailedWriter)?;
    let req = at(RetentionStep::StageFailedWriter, make_stage(&mut g))?;
    at(RetentionStep::StageFailedWriter, failed.write(req, g))?;
    let observed = failed.commit(grant(
        ledger,
        budget.refused_commit,
        RetentionStep::RefusedCommit,
    )?);
    // Core terminalizes actual CommitWrite invocation independently of the
    // outcome; dispose exact original writer on both branches.
    at(RetentionStep::DrainFailedWriter, failed.end_committed())?;
    let refusal = match observed {
        Ok(_) => return Err(RetentionFailure::UnexpectedInstall),
        Err(e) if e.code() != expected.refused_code => {
            return Err(RetentionFailure::UnexpectedRefusal {
                expected: expected.refused_code,
                actual: e.code(),
            })
        }
        Err(e) => e.code(),
    };
    check(&old, RetentionStep::OldAfterRefusal, &expected.old)?;
    let fresh = at(
        RetentionStep::FreshAfterRefusal,
        db.begin_read(
            ReadMode::Snapshot,
            grant(ledger, budget.begin, RetentionStep::FreshAfterRefusal)?,
        ),
    )?;
    check(&fresh, RetentionStep::FreshAfterRefusal, &expected.old)?;
    at(RetentionStep::FreshAfterRefusal, fresh.end())?;

    let mut writer = at(
        RetentionStep::AdmitWriter,
        db.begin_write(grant(ledger, budget.begin, RetentionStep::AdmitWriter)?),
    )?;
    let mut g = grant(ledger, budget.stage, RetentionStep::StageWriter)?;
    let req = at(RetentionStep::StageWriter, make_stage(&mut g))?;
    at(RetentionStep::StageWriter, writer.write(req, g))?;
    let commit = at(
        RetentionStep::Install,
        writer.commit(grant(ledger, budget.commit, RetentionStep::Install)?),
    )?;
    let installed = at(RetentionStep::Install, installed_stamp(commit))?;
    at(RetentionStep::DrainWriter, writer.end_committed())?;
    if installed.database_id() != db.identity().database_id()
        || installed.frontier() != expected.next_frontier
        || installed.catalog_epoch() != expected.next_catalog_epoch
        || installed.scope_revision() != expected.scope_revision
    {
        return Err(RetentionFailure::CutMismatch);
    }
    check(&old, RetentionStep::OldAfterInstall, &expected.old)?;
    let fresh = at(
        RetentionStep::FreshAfterInstall,
        db.begin_read(
            ReadMode::Snapshot,
            grant(ledger, budget.begin, RetentionStep::FreshAfterInstall)?,
        ),
    )?;
    check(&fresh, RetentionStep::FreshAfterInstall, &expected.new)?;
    at(RetentionStep::FreshAfterInstall, fresh.end())?;
    let held_before_old_release = at(RetentionStep::LedgerObservation, ledger.snapshot())?.held();
    at(RetentionStep::EndOldReader, old.end())?;
    let held_after_old_release = at(RetentionStep::LedgerObservation, ledger.snapshot())?.held();
    Ok(RetentionEvidence {
        installed,
        refused: refusal,
        held_before_old_release,
        held_after_old_release,
    })
}
