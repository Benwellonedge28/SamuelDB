//! Pure bounded diagnostic projection from independent fixture admission and
//! observed owner outcome. Not evidence of append, barrier or logical decision.

use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Validate,
    Append,
    Barrier,
    Resolve,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Disposition {
    RejectedBeforeEffect,
    Confirmed,
    UnknownOutcome,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Detail {
    InvalidInput,
    Unavailable,
    Denied,
    None,
}

/// The private local fixture scope is borrowed, not serialized or promoted to
/// an operational Security/Transaction capability. The non-ZST marker gives
/// independent live scopes distinct identities even with equal contents.
pub struct FixtureScope {
    _marker: u8,
}

impl FixtureScope {
    pub const fn new() -> Self {
        Self { _marker: 0 }
    }
}

impl Default for FixtureScope {
    fn default() -> Self {
        Self::new()
    }
}

/// Inert fixture admission; independent expected stage/disposition and detail
/// policy. No caller-provided status by itself grants diagnostic disclosure.
pub struct DiagnosticAdmission<'s> {
    scope: &'s FixtureScope,
    stage: Stage,
    disposition: Disposition,
    detail: Detail,
    correlation_permitted: bool,
}

impl<'s> DiagnosticAdmission<'s> {
    pub const fn synthetic(
        scope: &'s FixtureScope,
        stage: Stage,
        disposition: Disposition,
        detail: Detail,
        correlation_permitted: bool,
    ) -> Self {
        Self {
            scope,
            stage,
            disposition,
            detail,
            correlation_permitted,
        }
    }
}

/// Observed fixture input, not an operational outcome receipt or proof.
/// No debug or serialization surface; optional stage denotes unselected stage.
pub struct ObservedOutcome<'s> {
    scope: &'s FixtureScope,
    stage: Option<Stage>,
    disposition: Disposition,
    error: Option<G1vError>,
    correlation: Option<[u8; 16]>,
}

impl<'s> ObservedOutcome<'s> {
    pub const fn synthetic(
        scope: &'s FixtureScope,
        stage: Option<Stage>,
        disposition: Disposition,
        error: Option<G1vError>,
        correlation: Option<[u8; 16]>,
    ) -> Self {
        Self {
            scope,
            stage,
            disposition,
            error,
            correlation,
        }
    }
}

/// Only these four typed fields can leave the projection. No sink state or
/// authority constructor.
#[derive(Eq, PartialEq)]
pub struct DiagnosticRecord {
    stage: Stage,
    disposition: Disposition,
    detail: Detail,
    correlation: Option<[u8; 16]>,
}

impl DiagnosticRecord {
    pub const fn stage(&self) -> Stage {
        self.stage
    }
    pub const fn disposition(&self) -> Disposition {
        self.disposition
    }
    pub const fn detail(&self) -> Detail {
        self.detail
    }
    pub const fn correlation(&self) -> Option<[u8; 16]> {
        self.correlation
    }
}

fn detail(error: Option<G1vError>) -> Detail {
    match error.map(|error| error.code()) {
        Some(ErrorCode::InvalidValue) => Detail::InvalidInput,
        Some(ErrorCode::Unavailable) => Detail::Unavailable,
        Some(ErrorCode::Denied) => Detail::Denied,
        _ => Detail::None,
    }
}

/// Fixed one-record result with checked work and retained custody. The
/// original outcome remains borrowed and unchanged even if admission fails
/// or downstream delivery refuses. Policy may suppress, never invent detail.
pub fn project<'a>(
    admission: &DiagnosticAdmission<'_>,
    observed: &ObservedOutcome<'_>,
    grant: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<DiagnosticRecord>>> {
    grant.consume_work(1)?;
    if !core::ptr::eq(admission.scope, observed.scope)
        || observed.stage != Some(admission.stage)
        || observed.disposition != admission.disposition
    {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }

    let mut output = grant.try_retained_vector::<DiagnosticRecord>(1)?;
    let observed_detail = detail(observed.error);
    let detail = if observed_detail == admission.detail {
        observed_detail
    } else {
        Detail::None
    };
    let correlation = if admission.correlation_permitted {
        observed.correlation
    } else {
        None
    };
    let record = DiagnosticRecord {
        stage: admission.stage,
        disposition: observed.disposition,
        detail,
        correlation,
    };
    if output.try_push_owned(record).is_err() {
        output.release_checked()?;
        return Err(G1vError::budget_exceeded(OperationPhase::Admission));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    fn bounds(bytes: u64, work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, bytes)
            .with(Dimension::WorkUnits, work)
    }

    #[test]
    fn unknown_preserved_and_correlation_independently_redacted() {
        let scope = FixtureScope::new();
        let ledger = ResourceLedger::new(bounds(1024, 100));
        let before = ledger.snapshot().unwrap().held();
        let original = ObservedOutcome::synthetic(
            &scope,
            Some(Stage::Resolve),
            Disposition::UnknownOutcome,
            Some(G1vError::unavailable_fence(OperationPhase::Cleanup)),
            Some([9; 16]),
        );
        for correlation in [false, true] {
            let admitted = DiagnosticAdmission::synthetic(
                &scope,
                Stage::Resolve,
                Disposition::UnknownOutcome,
                Detail::Unavailable,
                correlation,
            );
            let mut grant = ledger.admit(Estimate::known(bounds(256, 1))).unwrap();
            let report = project(&admitted, &original, &mut grant).unwrap();
            assert_eq!(report.as_slice().len(), 1);
            let row = &report.as_slice()[0];
            assert_eq!(row.stage(), Stage::Resolve);
            assert_eq!(row.disposition(), Disposition::UnknownOutcome);
            assert_eq!(row.detail(), Detail::Unavailable);
            assert_eq!(row.correlation(), correlation.then_some([9; 16]));
            // A synthetic sink refusal simply disposes the report. It cannot
            // mutate the borrowed original outcome or issue another append.
            report.release_checked().unwrap();
            grant.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), before);
        }
        assert_eq!(original.disposition, Disposition::UnknownOutcome);
    }

    #[test]
    fn positive_confirmed_fixture_remains_inert_and_exact() {
        let scope = FixtureScope::new();
        let ledger = ResourceLedger::new(bounds(1024, 100));
        let held = ledger.snapshot().unwrap().held();
        for stage in [
            Stage::Validate,
            Stage::Append,
            Stage::Barrier,
            Stage::Resolve,
        ] {
            let admission = DiagnosticAdmission::synthetic(
                &scope,
                stage,
                Disposition::Confirmed,
                Detail::None,
                true,
            );
            let observation =
                ObservedOutcome::synthetic(&scope, Some(stage), Disposition::Confirmed, None, None);
            let mut grant = ledger.admit(Estimate::known(bounds(256, 1))).unwrap();
            let report = project(&admission, &observation, &mut grant).unwrap();
            let row = &report.as_slice()[0];
            assert_eq!(row.stage(), stage);
            assert_eq!(row.disposition(), Disposition::Confirmed);
            assert_eq!(row.correlation(), None);
            assert_eq!(row.detail(), Detail::None);
            report.release_checked().unwrap();
            grant.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), held);
        }
    }

    #[test]
    fn scope_stage_and_disposition_mismatch_refuse_without_output() {
        let scope = FixtureScope::new();
        let foreign_scope = FixtureScope::new();
        let ledger = ResourceLedger::new(bounds(1024, 100));
        let admission = DiagnosticAdmission::synthetic(
            &scope,
            Stage::Append,
            Disposition::Confirmed,
            Detail::None,
            true,
        );
        for (scope, stage, disposition) in [
            (&foreign_scope, Some(Stage::Append), Disposition::Confirmed),
            (&scope, None, Disposition::Confirmed),
            (&scope, Some(Stage::Barrier), Disposition::Confirmed),
            (&scope, Some(Stage::Append), Disposition::UnknownOutcome),
        ] {
            let observed = ObservedOutcome::synthetic(scope, stage, disposition, None, None);
            let before = ledger.snapshot().unwrap().held();
            let mut grant = ledger.admit(Estimate::known(bounds(0, 1))).unwrap();
            assert!(
                matches!(project(&admission, &observed, &mut grant), Err(e) if e.code() == ErrorCode::Denied)
            );
            grant.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), before);
        }
    }

    #[test]
    fn detail_allowlist_and_budget_refusals() {
        let scope = FixtureScope::new();
        let ledger = ResourceLedger::new(bounds(1024, 100));
        let admission = DiagnosticAdmission::synthetic(
            &scope,
            Stage::Validate,
            Disposition::RejectedBeforeEffect,
            Detail::Denied,
            false,
        );
        for (code, expected) in [
            (ErrorCode::Denied, Detail::Denied),
            (ErrorCode::Corrupt, Detail::None),
            (ErrorCode::InvalidValue, Detail::None),
        ] {
            let observed = ObservedOutcome::synthetic(
                &scope,
                Some(Stage::Validate),
                Disposition::RejectedBeforeEffect,
                Some(G1vError::refusal(code, OperationPhase::Validation)),
                Some([5; 16]),
            );
            let before = ledger.snapshot().unwrap().held();
            for budget in [bounds(256, 0), bounds(0, 1)] {
                let mut grant = ledger.admit(Estimate::known(budget)).unwrap();
                assert!(
                    matches!(project(&admission, &observed, &mut grant), Err(e) if e.code() == ErrorCode::ResourceExhausted)
                );
                grant.release_checked().unwrap();
                assert_eq!(ledger.snapshot().unwrap().held(), before);
            }
            let mut grant = ledger.admit(Estimate::known(bounds(256, 1))).unwrap();
            let report = project(&admission, &observed, &mut grant).unwrap();
            assert_eq!(report.as_slice()[0].detail(), expected);
            assert_eq!(report.as_slice()[0].correlation(), None);
            report.release_checked().unwrap();
            grant.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), before);
        }
    }
}
