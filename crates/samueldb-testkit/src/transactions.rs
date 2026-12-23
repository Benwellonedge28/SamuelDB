//! Actual generic Core public invocation checks. A host fixture supplies the
//! real qualified adapter, separate request grants and deterministic inputs.
//! No fake port, replay key, recovered receipt, or logical authority.
use crate::{CheckFailure, CheckResult, ObservationMismatch as M};
use samueldb_core::{DatabaseHandle, EnginePort, ReadMode, WriteTxn};
use samueldb_error::{ErrorCode, OperationPhase, Result};
use samueldb_resource::{Quantities, RequestGrant, ResourceLedger, UsageSnapshot};

/// A baseline tied to the exact Resource ledger, not equal numeric totals
/// from a different fixture. Observe only after known fixture checkpoints;
/// concurrent unrelated work can change totals and must not be inferred away.
pub struct ResourceObservation<'a> {
    ledger: &'a ResourceLedger,
    before: UsageSnapshot,
}
impl<'a> ResourceObservation<'a> {
    pub fn capture(ledger: &'a ResourceLedger) -> CheckResult<Self> {
        Ok(Self {
            ledger,
            before: ledger.snapshot()?,
        })
    }
    pub const fn before(&self) -> UsageSnapshot {
        self.before
    }
    pub fn require_held(
        &self,
        ledger: &ResourceLedger,
        expected: Quantities,
    ) -> CheckResult<UsageSnapshot> {
        if !core::ptr::eq(ledger, self.ledger) {
            return Err(CheckFailure::Mismatch(M::ResourceLedger));
        }
        let after = ledger.snapshot()?;
        if after.limit() != self.before.limit() {
            return Err(CheckFailure::Mismatch(M::ResourceLimit));
        }
        if after.held() != expected {
            return Err(CheckFailure::Mismatch(M::HeldResources));
        }
        // Cumulative work never gets refunded with held grants.
        if !self.before.consumed().fits(after.consumed()) {
            return Err(CheckFailure::Mismatch(M::ConsumedResources));
        }
        Ok(after)
    }
    pub fn require_restored(&self, ledger: &ResourceLedger) -> CheckResult<UsageSnapshot> {
        self.require_held(ledger, self.before.held())
    }
}

/// Retains read value/refusal separately from explicit end evidence. A failed
/// Begin has no fabricated successful End. Cannot prove cut/coverage from a
/// generic result; the host fixture compares the actual typed result.
/// ```compile_fail
/// use samueldb_testkit::transactions::ReadObservation;
/// let fabricated = ReadObservation::<u64> { begin: Ok(()), read: Some(Ok(0)), end: Some(Ok(())) };
/// ```
pub struct ReadObservation<R> {
    begin: Result<()>,
    read: Option<Result<R>>,
    end: Option<Result<()>>,
}
impl<R> ReadObservation<R> {
    pub const fn begin(&self) -> Result<()> {
        self.begin
    }
    pub fn read(&self) -> Option<&Result<R>> {
        self.read.as_ref()
    }
    pub const fn end(&self) -> Option<Result<()>> {
        self.end
    }
    pub fn require_complete(self) -> CheckResult<R> {
        self.begin?;
        let value = self
            .read
            .ok_or(CheckFailure::Mismatch(M::MissingObservation))??;
        self.end
            .ok_or(CheckFailure::Mismatch(M::MissingObservation))??;
        Ok(value)
    }
}
pub fn observe_read<'a, P: EnginePort<'a>>(
    db: &DatabaseHandle<'_, 'a, '_, P>,
    mode: ReadMode,
    begin: RequestGrant<'a>,
    request: P::ReadRequest,
    read: RequestGrant<'a>,
) -> ReadObservation<P::ReadResult> {
    match db.begin_read(mode, begin) {
        Ok(txn) => {
            let result = txn.read(request, read);
            ReadObservation {
                begin: Ok(()),
                read: Some(result),
                end: Some(txn.end()),
            }
        }
        Err(error) => ReadObservation {
            begin: Err(error),
            read: None,
            end: None,
        },
    }
}

/// Preserve early owner failure and exact original known receipt regardless
/// of later repeat refusal/disposal. No fresh transaction is admitted.
pub struct CommitObservation<C> {
    first: Result<C>,
    repeat: Option<Result<C>>,
    end: Result<()>,
}
impl<C> CommitObservation<C> {
    pub const fn first(&self) -> &Result<C> {
        &self.first
    }
    pub fn repeat(&self) -> Option<&Result<C>> {
        self.repeat.as_ref()
    }
    pub const fn end(&self) -> Result<()> {
        self.end
    }
    /// Inspect the original known receipt, exact nondisclosing repeat rejection
    /// and separately observed owner drain. Does not inspect latest root; host
    /// must independently read that root and compare a real typed value/stamp.
    pub fn require_known_once(&self) -> CheckResult<&C> {
        let receipt = self.first.as_ref().map_err(|e| CheckFailure::Owner(*e))?;
        match self.repeat.as_ref() {
            Some(Err(e)) if e.code() == ErrorCode::Denied && e.phase() == OperationPhase::Scope => {
            }
            _ => return Err(CheckFailure::Mismatch(M::RepeatOutcome)),
        }
        self.end?;
        Ok(receipt)
    }
}
pub fn observe_commit_once<'a, P: EnginePort<'a>>(
    mut writer: WriteTxn<'_, '_, 'a, '_, P>,
    first: RequestGrant<'a>,
    repeat: RequestGrant<'a>,
) -> CommitObservation<P::VolatileCommit> {
    let first = writer.commit(first);
    let repeat = if first.is_ok() {
        // Negative control on the SAME live transaction only.
        Some(writer.commit(repeat))
    } else {
        None
    };
    CommitObservation {
        first,
        repeat,
        end: writer.end_committed(),
    }
}

/// Exactly the original admitted private writer is consumed; no replacement
/// writer/compensation is started. The host checks unchanged pinned/fresh
/// actual reads and settled ledger after this distinct owner result.
pub fn observe_abort<'a, P: EnginePort<'a>>(
    writer: WriteTxn<'_, '_, 'a, '_, P>,
) -> Result<P::VolatileAbort> {
    writer.abort()
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate};

    #[test]
    fn exact_held_restoration_keeps_consumed_work_and_refuses_foreign_ledger() {
        let bound = Quantities::ZERO.with(Dimension::WorkUnits, 12);
        let ledger = ResourceLedger::new(bound);
        let foreign = ResourceLedger::new(bound);
        let before = ResourceObservation::capture(&ledger).unwrap();
        assert_eq!(
            before.require_restored(&foreign),
            Err(CheckFailure::Mismatch(M::ResourceLedger))
        );
        let mut g = ledger.admit(Estimate::known(bound)).unwrap();
        assert_eq!(
            before.require_restored(&ledger),
            Err(CheckFailure::Mismatch(M::HeldResources))
        );
        g.consume_work(3).unwrap();
        g.release_checked().unwrap();
        let observed = before.require_restored(&ledger).unwrap();
        assert_eq!(observed.consumed().get(Dimension::WorkUnits), 3);
    }
}
