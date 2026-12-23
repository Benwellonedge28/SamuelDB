//! Synthetic configuration inspection and local fixture transition only.
#![forbid(unsafe_code)]
#![no_std]
#[cfg(test)]
extern crate std;
#[cfg(feature = "cfg0-budget-inspect")]
mod config;
#[cfg(feature = "cfg0-budget-inspect")]
mod defaults;
#[cfg(feature = "cfg1-fixture-transition")]
mod loader;
#[cfg(feature = "cfg1-fixture-transition")]
mod reload;
#[cfg(feature = "cfg0-budget-inspect")]
mod validation;
#[cfg(all(
    feature = "cfg1-fixture-transition",
    not(feature = "cfg0-budget-inspect")
))]
compile_error!("CFG1 requires selected CFG0");
#[cfg(feature = "cfg1-fixture-transition")]
pub use loader::{FixtureSource, FixtureTerminal};
#[cfg(feature = "cfg1-fixture-transition")]
pub use reload::{
    apply_fixture, initialize_fixture, plan_fixture, FixtureMarker, FixturePlan, FixtureRefusal,
    FixtureReport, FixtureState, TransitionRequest,
};
#[cfg(feature = "cfg0-budget-inspect")]
mod inspection {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum ProfileSelector {
        EmbeddedDev,
        Unsupported,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum RegistrySelector {
        Cfg0BudgetR1,
        Unsupported,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum FieldSelector {
        DataMemoryBytes,
        ActiveOperationMemoryBytes,
        Unsupported,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Entry {
        pub field: FieldSelector,
        pub bytes: u64,
    }
    impl Entry {
        pub const fn data(bytes: u64) -> Self {
            Self {
                field: FieldSelector::DataMemoryBytes,
                bytes,
            }
        }
        pub const fn operation(bytes: u64) -> Self {
            Self {
                field: FieldSelector::ActiveOperationMemoryBytes,
                bytes,
            }
        }
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct HostCaps {
        pub data: Option<u64>,
        pub operation: Option<u64>,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Projection {
        Neither,
        DataOnly,
        OperationOnly,
        Both,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Origin {
        Seed,
        Deployment,
        Session,
        Operation,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct BudgetFact {
        pub bytes: u64,
        pub origin: Origin,
        pub host_cap: u64,
        pub host_limited: bool,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct BudgetReport {
        pub data: Option<BudgetFact>,
        pub operation: Option<BudgetFact>,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Refusal {
        UnsupportedSelector,
        LayerShape,
        UnsupportedField,
        DuplicateField,
        MissingHostCap,
        WideningRejected,
        RelationRejected,
    }
    pub struct InspectionRequest<'b> {
        pub profile: ProfileSelector,
        pub registry: RegistrySelector,
        pub deployment: &'b [Entry],
        pub session: &'b [Entry],
        pub operation: &'b [Entry],
        pub host: HostCaps,
        pub projection: Projection,
    }
    pub(crate) fn inspect_complete(
        request: &InspectionRequest<'_>,
    ) -> Result<super::config::Pair, Refusal> {
        let seed = super::defaults::seed(request.profile, request.registry)?;
        let deployment = super::validation::shape(request.deployment)?;
        let session = super::validation::shape(request.session)?;
        let operation = super::validation::shape(request.operation)?;
        let caps = super::validation::caps(request.host)?;
        super::config::compose(seed, deployment, caps, session, operation)
    }
    pub(crate) fn project(pair: super::config::Pair, projection: Projection) -> BudgetReport {
        BudgetReport {
            data: matches!(projection, Projection::Both | Projection::DataOnly)
                .then_some(pair.data),
            operation: matches!(projection, Projection::Both | Projection::OperationOnly)
                .then_some(pair.operation),
        }
    }
    pub fn inspect_budget_fixture(request: InspectionRequest<'_>) -> Result<BudgetReport, Refusal> {
        let pair = inspect_complete(&request)?;
        Ok(project(pair, request.projection))
    }
}
#[cfg(feature = "cfg0-budget-inspect")]
pub use inspection::*;

#[cfg(all(test, feature = "cfg0-budget-inspect"))]
mod cfg0_tests {
    use super::*;
    const M: u64 = 1_048_576;
    fn input<'b>(
        deployment: &'b [Entry],
        session: &'b [Entry],
        operation: &'b [Entry],
        host: HostCaps,
        projection: Projection,
    ) -> InspectionRequest<'b> {
        InspectionRequest {
            profile: ProfileSelector::EmbeddedDev,
            registry: RegistrySelector::Cfg0BudgetR1,
            deployment,
            session,
            operation,
            host,
            projection,
        }
    }
    fn host(data: u64, operation: u64) -> HostCaps {
        HostCaps {
            data: Some(data),
            operation: Some(operation),
        }
    }
    #[test]
    fn scoped_default_and_projection() {
        let h = host(u64::MAX, u64::MAX);
        let expected_data = BudgetFact {
            bytes: 64 * M,
            origin: Origin::Seed,
            host_cap: u64::MAX,
            host_limited: false,
        };
        let expected_op = BudgetFact {
            bytes: 16 * M,
            origin: Origin::Seed,
            host_cap: u64::MAX,
            host_limited: false,
        };
        for (p, d, o) in [
            (Projection::Both, Some(expected_data), Some(expected_op)),
            (Projection::Neither, None, None),
            (Projection::DataOnly, Some(expected_data), None),
            (Projection::OperationOnly, None, Some(expected_op)),
        ] {
            assert_eq!(
                inspect_budget_fixture(input(&[], &[], &[], h, p)),
                Ok(BudgetReport {
                    data: d,
                    operation: o
                })
            );
        }
        assert_eq!(
            inspect_budget_fixture(input(&[], &[], &[Entry::data(0)], h, Projection::Neither)),
            Err(Refusal::RelationRejected)
        );
    }
    #[test]
    fn host_limit_and_explicit_zero_provenance() {
        let dep = [Entry::data(32 * M), Entry::operation(8 * M)];
        let ses = [Entry::data(16 * M), Entry::operation(8 * M)];
        let caps = host(24 * M, 8 * M);
        let r = inspect_budget_fixture(input(
            &dep,
            &ses,
            &[Entry::operation(0), Entry::data(0)],
            caps,
            Projection::Both,
        ))
        .unwrap();
        assert_eq!(
            r.data,
            Some(BudgetFact {
                bytes: 0,
                origin: Origin::Operation,
                host_cap: 24 * M,
                host_limited: true
            })
        );
        assert_eq!(
            r.operation,
            Some(BudgetFact {
                bytes: 0,
                origin: Origin::Operation,
                host_cap: 8 * M,
                host_limited: false
            })
        );
        let r = inspect_budget_fixture(input(&dep, &ses, &[], caps, Projection::Both)).unwrap();
        assert_eq!(r.data.unwrap().bytes, 16 * M);
        assert_eq!(r.operation.unwrap().origin, Origin::Session);
        assert_eq!(
            inspect_budget_fixture(input(
                &dep,
                &[Entry::data(25 * M)],
                &[],
                caps,
                Projection::Neither
            )),
            Err(Refusal::WideningRejected)
        );
        assert_eq!(
            inspect_budget_fixture(input(&dep, &[], &[], host(4 * M, 8 * M), Projection::Both)),
            Err(Refusal::RelationRejected)
        );
    }
    #[test]
    fn precedence_shape_before_host_and_values() {
        let bad = Entry {
            field: FieldSelector::Unsupported,
            bytes: u64::MAX,
        };
        let missing = HostCaps {
            data: None,
            operation: Some(0),
        };
        let invalid = [bad, bad, bad];
        let mut q = input(&invalid, &[], &[], missing, Projection::Neither);
        q.profile = ProfileSelector::Unsupported;
        assert_eq!(inspect_budget_fixture(q), Err(Refusal::UnsupportedSelector));
        assert_eq!(
            inspect_budget_fixture(input(&[bad, bad, bad], &[], &[], missing, Projection::Both)),
            Err(Refusal::LayerShape)
        );
        assert_eq!(
            inspect_budget_fixture(input(&[bad, bad], &[], &[], missing, Projection::Both)),
            Err(Refusal::UnsupportedField)
        );
        assert_eq!(
            inspect_budget_fixture(input(
                &[Entry::data(1), Entry::data(1)],
                &[bad],
                &[],
                missing,
                Projection::Both
            )),
            Err(Refusal::DuplicateField)
        );
        assert_eq!(
            inspect_budget_fixture(input(
                &[Entry::data(u64::MAX)],
                &[],
                &[bad],
                missing,
                Projection::Both
            )),
            Err(Refusal::UnsupportedField)
        );
        assert_eq!(
            inspect_budget_fixture(input(
                &[Entry::data(u64::MAX)],
                &[],
                &[],
                missing,
                Projection::Both
            )),
            Err(Refusal::MissingHostCap)
        );
        assert_eq!(
            inspect_budget_fixture(input(
                &[Entry::data(u64::MAX)],
                &[],
                &[],
                host(u64::MAX, u64::MAX),
                Projection::Both
            )),
            Err(Refusal::WideningRejected)
        );
    }
    #[test]
    fn each_phase_checks_relation_before_later_salvage() {
        let h = host(64 * M, 16 * M);
        assert_eq!(
            inspect_budget_fixture(input(
                &[Entry::data(1)],
                &[],
                &[Entry::operation(0)],
                h,
                Projection::Both
            )),
            Err(Refusal::RelationRejected)
        );
        assert_eq!(
            inspect_budget_fixture(input(
                &[],
                &[Entry::data(0)],
                &[Entry::operation(0)],
                h,
                Projection::Both
            )),
            Err(Refusal::RelationRejected)
        );
        assert_eq!(
            inspect_budget_fixture(input(
                &[],
                &[],
                &[Entry::operation(32 * M), Entry::data(u64::MAX)],
                h,
                Projection::Both
            )),
            Err(Refusal::WideningRejected)
        );
    }
    #[test]
    fn reversed_order_and_concurrent_independent_inputs() {
        let a = [Entry::data(32 * M), Entry::operation(8 * M)];
        let b = [Entry::operation(8 * M), Entry::data(32 * M)];
        let h = host(24 * M, 8 * M);
        assert_eq!(
            inspect_budget_fixture(input(&a, &[], &[], h, Projection::Both)),
            inspect_budget_fixture(input(&b, &[], &[], h, Projection::Both))
        );
        std::thread::scope(|s| {
            let x = s.spawn(|| {
                inspect_budget_fixture(input(&a, &[], &[], h, Projection::Both)).unwrap()
            });
            let y = s.spawn(|| {
                inspect_budget_fixture(input(&[], &[], &[], host(60 * M, 16 * M), Projection::Both))
                    .unwrap()
            });
            assert_eq!(x.join().unwrap().data.unwrap().bytes, 24 * M);
            assert_eq!(y.join().unwrap().data.unwrap().bytes, 60 * M);
        });
    }
}
