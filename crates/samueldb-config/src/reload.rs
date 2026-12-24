//! Synchronous fixture-state transition. Not runtime ConfigEpoch.
use crate::loader::{decode, FixtureSource};
use crate::{inspect_complete, project, BudgetReport, InspectionRequest, Projection, Refusal};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixtureRefusal {
    Interrupted,
    ReadError,
    ByteAllowance,
    LayerShape,
    UnsupportedField,
    DuplicateField,
    InvalidSyntax,
    RangeOverflow,
    Inspection(Refusal),
    IncompleteProjection,
    ForeignState,
    StaleState,
    GenerationOverflow,
}
pub struct FixtureMarker {
    _byte: u8,
}
impl FixtureMarker {
    pub const fn new() -> Self {
        Self { _byte: 0 }
    }
}
impl Default for FixtureMarker {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixtureReport {
    pub generation: u64,
    pub budgets: BudgetReport,
}
/// Fixture-state identity requires an exclusive borrow of a nonzero-sized
/// marker; concurrent state construction with the same marker is impossible.
/// ```compile_fail
/// fn cannot_alias<'a>(marker:&'a mut samueldb_config::FixtureMarker,req:samueldb_config::InspectionRequest<'_>,req2:samueldb_config::InspectionRequest<'_>) {
///     let first=samueldb_config::initialize_fixture(marker,7,req).unwrap();
///     let second=samueldb_config::initialize_fixture(marker,7,req2).unwrap();
///     let _=(first.report(),second.report());
/// }
/// ```
pub struct FixtureState<'m> {
    marker: &'m FixtureMarker,
    report: FixtureReport,
}
/// One consumed fixture plan; no public constructor or cloning.
/// ```compile_fail
/// fn cannot_apply_twice(state:&mut samueldb_config::FixtureState<'_>,plan:samueldb_config::FixturePlan<'_>){
///     let _=samueldb_config::apply_fixture(state,plan);
///     let _=samueldb_config::apply_fixture(state,plan);
/// }
/// ```
/// ```compile_fail
/// fn forge<'m>() -> samueldb_config::FixturePlan<'m> {
///     samueldb_config::FixturePlan { marker:todo!(), predecessor:todo!(), new_budgets:todo!() }
/// }
/// ```
pub struct FixturePlan<'m> {
    marker: &'m FixtureMarker,
    predecessor: FixtureReport,
    new_budgets: BudgetReport,
}
pub struct TransitionRequest<'b> {
    pub source: FixtureSource<'b>,
    pub allowance: u64,
    pub profile: crate::ProfileSelector,
    pub registry: crate::RegistrySelector,
    pub host: crate::HostCaps,
    pub session: &'b [crate::Entry],
    pub operation: &'b [crate::Entry],
}
impl<'m> FixtureState<'m> {
    pub fn report(&self) -> FixtureReport {
        self.report
    }
    fn new(marker: &'m mut FixtureMarker, generation: u64, budgets: BudgetReport) -> Self {
        Self {
            marker,
            report: FixtureReport {
                generation,
                budgets,
            },
        }
    }
}
pub fn initialize_fixture<'m>(
    marker: &'m mut FixtureMarker,
    generation: u64,
    request: InspectionRequest<'_>,
) -> Result<FixtureState<'m>, FixtureRefusal> {
    let pair = inspect_complete(&request).map_err(FixtureRefusal::Inspection)?;
    if request.projection != Projection::Both {
        return Err(FixtureRefusal::IncompleteProjection);
    }
    Ok(FixtureState::new(
        marker,
        generation,
        project(pair, Projection::Both),
    ))
}
pub fn plan_fixture<'m>(
    state: &FixtureState<'m>,
    request: TransitionRequest<'_>,
) -> Result<FixturePlan<'m>, FixtureRefusal> {
    let deployment = decode(request.source, request.allowance)?;
    let pair = inspect_complete(&InspectionRequest {
        profile: request.profile,
        registry: request.registry,
        deployment: deployment.entries(),
        session: request.session,
        operation: request.operation,
        host: request.host,
        projection: Projection::Both,
    })
    .map_err(FixtureRefusal::Inspection)?;
    Ok(FixturePlan {
        marker: state.marker,
        predecessor: state.report,
        new_budgets: project(pair, Projection::Both),
    })
}
pub fn apply_fixture(
    state: &mut FixtureState<'_>,
    plan: FixturePlan<'_>,
) -> Result<FixtureReport, FixtureRefusal> {
    if !core::ptr::eq(state.marker, plan.marker) {
        return Err(FixtureRefusal::ForeignState);
    }
    if state.report != plan.predecessor {
        return Err(FixtureRefusal::StaleState);
    }
    let generation = state
        .report
        .generation
        .checked_add(1)
        .ok_or(FixtureRefusal::GenerationOverflow)?;
    let next = FixtureReport {
        generation,
        budgets: plan.new_budgets,
    };
    state.report = next;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Entry, FixtureTerminal, HostCaps, Origin, ProfileSelector, RegistrySelector};
    const M: u64 = 1_048_576;
    fn initial() -> InspectionRequest<'static> {
        InspectionRequest {
            profile: ProfileSelector::EmbeddedDev,
            registry: RegistrySelector::Cfg0BudgetR1,
            deployment: &[],
            session: &[],
            operation: &[],
            host: HostCaps {
                data: Some(64 * M),
                operation: Some(16 * M),
            },
            projection: Projection::Both,
        }
    }
    fn transition(bytes: &[u8]) -> TransitionRequest<'_> {
        TransitionRequest {
            source: FixtureSource {
                bytes,
                terminal: FixtureTerminal::Complete,
            },
            allowance: bytes.len() as u64,
            profile: ProfileSelector::EmbeddedDev,
            registry: RegistrySelector::Cfg0BudgetR1,
            host: HostCaps {
                data: Some(24 * M),
                operation: Some(16 * M),
            },
            session: &[],
            operation: &[],
        }
    }
    #[test]
    fn fixture_instance_identity_stale_and_zero_pair() {
        let mut a = FixtureMarker::new();
        let mut b = FixtureMarker::new();
        let mut s1 = initialize_fixture(&mut a, 7, initial()).unwrap();
        let mut s2 = initialize_fixture(&mut b, 7, initial()).unwrap();
        let prior = s1.report();
        assert_eq!(prior, s2.report());
        let source = b"data-memory-bytes = 0\nactive-operation-memory-bytes = 0\n";
        let foreign = plan_fixture(&s1, transition(source)).unwrap();
        assert_eq!(
            apply_fixture(&mut s2, foreign),
            Err(FixtureRefusal::ForeignState)
        );
        assert_eq!(s2.report(), prior);
        let p1 = plan_fixture(&s1, transition(source)).unwrap();
        let p2 = plan_fixture(&s1, transition(source)).unwrap();
        assert_eq!(s1.report(), prior);
        let r = apply_fixture(&mut s1, p1).unwrap();
        assert_eq!(r.generation, 8);
        assert_eq!(r.budgets.data.unwrap().bytes, 0);
        assert_eq!(r.budgets.operation.unwrap().bytes, 0);
        assert_eq!(apply_fixture(&mut s1, p2), Err(FixtureRefusal::StaleState));
        assert_eq!(s1.report(), r);
        assert_eq!(prior.generation, 7);
    }
    #[test]
    fn complete_text_matches_typed_and_missing_cap_refuses() {
        let mut marker = FixtureMarker::new();
        let mut state = initialize_fixture(&mut marker, 3, initial()).unwrap();
        let old = state.report();
        let mut request = transition(b"data-memory-bytes = 33554432\n");
        request.host.data = None;
        assert_eq!(
            plan_fixture(&state, request).err(),
            Some(FixtureRefusal::Inspection(Refusal::MissingHostCap))
        );
        assert_eq!(state.report(), old);
        let session = [Entry::data(16 * M)];
        let bytes = b"data-memory-bytes = 33554432\n";
        let mut request = transition(bytes);
        request.session = &session;
        let expected = crate::inspect_budget_fixture(InspectionRequest {
            deployment: &[Entry::data(32 * M)],
            host: request.host,
            session: &session,
            ..initial()
        })
        .unwrap();
        let plan = plan_fixture(&state, request).unwrap();
        let result = apply_fixture(&mut state, plan).unwrap();
        assert_eq!(result.budgets, expected);
        assert_eq!(result.budgets.data.unwrap().origin, Origin::Session);
        assert!(result.budgets.data.unwrap().host_limited);
    }
    #[test]
    fn initialization_requires_complete_both_projection() {
        let mut marker = FixtureMarker::new();
        let request = InspectionRequest {
            projection: Projection::DataOnly,
            ..initial()
        };
        assert_eq!(
            initialize_fixture(&mut marker, 0, request).err(),
            Some(FixtureRefusal::IncompleteProjection)
        );
    }
    #[test]
    fn generation_overflow_and_bad_input_never_mutate() {
        let mut marker = FixtureMarker::new();
        let mut state = initialize_fixture(&mut marker, u64::MAX, initial()).unwrap();
        let old = state.report();
        assert_eq!(
            plan_fixture(&state, transition(b"data-memory-bytes = 00\n")).err(),
            Some(FixtureRefusal::InvalidSyntax)
        );
        let p = plan_fixture(&state, transition(b"")).unwrap();
        assert_eq!(
            apply_fixture(&mut state, p),
            Err(FixtureRefusal::GenerationOverflow)
        );
        assert_eq!(state.report(), old);
    }
}
