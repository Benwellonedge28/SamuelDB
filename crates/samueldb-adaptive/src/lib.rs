//! ADVISORY-LOCAL1 synthetic read-only advisory; no public actuator, provider,
//! collector, registry, durable telemetry or runtime capability.
//! ```compile_fail
//! use samueldb_adaptive::observation::seal;
//! ```
#![forbid(unsafe_code)]
// The approved design requires all owner roles in the ordinary feature graph
// but deliberately admits no live consumer or public callable boundary.
#![cfg_attr(
    feature = "adaptive-local1",
    allow(
        dead_code,
        reason = "private synthetic advisory cell, no approved live consumer"
    )
)]
#[cfg(feature = "adaptive-local1")]
mod anomaly;
#[cfg(feature = "adaptive-local1")]
mod cache_advisor;
#[cfg(feature = "adaptive-local1")]
mod compression_advisor;
#[cfg(feature = "adaptive-local1")]
mod controllers;
#[cfg(feature = "adaptive-local1")]
mod index_advisor;
#[cfg(feature = "adaptive-local1")]
mod intelligence;
#[cfg(feature = "adaptive-local1")]
mod observation;
#[cfg(feature = "adaptive-local1")]
mod partition_advisor;
#[cfg(feature = "adaptive-local1")]
mod policy;
#[cfg(feature = "adaptive-local1")]
mod prediction;
#[cfg(feature = "adaptive-local1")]
mod recommendation;
#[cfg(feature = "adaptive-local1")]
mod rollback;
#[cfg(feature = "adaptive-local1")]
mod storage_advisor;
#[cfg(feature = "adaptive-local1")]
mod workload;
#[cfg(feature = "adaptive-local1")]
mod local {
    use core::{
        cmp::Ordering,
        mem::size_of,
        sync::atomic::{AtomicBool, Ordering as AtomicOrdering},
    };
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_resource::{AttemptLineage, RequestGrant};
    pub(crate) type Id = [u8; 16];
    /// Exact synthetic scope; no identifier by itself gives authority.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct Scope {
        pub source: Id,
        pub tenant: Id,
        pub purpose: Id,
        pub metric: Id,
        pub unit: Id,
        pub profile: Id,
        pub catalog: u64,
        pub policy: u64,
        pub topology: u64,
        pub meter: u64,
        pub window: u64,
        pub generation: u64,
    }
    impl Scope {
        pub(crate) fn valid(self) -> bool {
            [
                self.source,
                self.tenant,
                self.purpose,
                self.metric,
                self.unit,
                self.profile,
            ]
            .into_iter()
            .all(|v| v != [0; 16])
        }
        pub(crate) fn same_series(self, other: Self) -> bool {
            Self {
                window: other.window,
                ..self
            } == other
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Evidence<T> {
        Unknown,
        Qualified(T),
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Eligibility {
        Unknown,
        Retain,
        Eligible,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct Ratio {
        num: u64,
        den: u64,
    }
    impl Ratio {
        pub(crate) fn new(num: u64, den: u64) -> Result<Self> {
            if den == 0 {
                return Err(invalid());
            }
            Ok(Self { num, den })
        }
        pub(crate) fn probability(num: u64, den: u64) -> Result<Self> {
            if num > den {
                return Err(invalid());
            }
            Self::new(num, den)
        }
        pub(crate) fn cmp_exact(self, b: Self) -> Ordering {
            (u128::from(self.num) * u128::from(b.den))
                .cmp(&(u128::from(b.num) * u128::from(self.den)))
        }
        pub(crate) fn parts(self) -> (u64, u64) {
            (self.num, self.den)
        }
        pub(crate) fn positive_probability(self) -> bool {
            self.num > 0 && self.num <= self.den
        }
        pub(crate) fn rank(self, n: u64) -> Result<usize> {
            if n == 0 || !self.positive_probability() {
                return Err(invalid());
            }
            let product = u128::from(self.num) * u128::from(n);
            let d = u128::from(self.den);
            let rank = product / d + u128::from(product % d != 0);
            usize::try_from(rank - 1).map_err(|_| exhausted())
        }
    }
    pub(crate) fn invalid() -> G1vError {
        G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
    }
    pub(crate) fn denied() -> G1vError {
        G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
    }
    pub(crate) fn exhausted() -> G1vError {
        G1vError::budget_exceeded(OperationPhase::Admission)
    }
    pub(crate) fn unsupported() -> G1vError {
        G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Validation)
    }
    pub(crate) fn units(n: usize) -> Result<u64> {
        u64::try_from(n).map_err(|_| exhausted())
    }
    pub(crate) fn input_bytes<T>(n: usize) -> Result<u64> {
        units(n)?
            .checked_mul(units(size_of::<T>())?)
            .ok_or_else(exhausted)
    }
    pub(crate) fn extent<T>(n: usize, g: &RequestGrant<'_>) -> Result<()> {
        g.check_input_bytes(input_bytes::<T>(n)?)
    }
    /// Charge a conservative aggregate borrowed input envelope before payload
    /// inspection. Repeated aliases may count twice, never omit bytes.
    pub(crate) fn input_total(lengths: &[u64], g: &RequestGrant<'_>) -> Result<u64> {
        let total = lengths
            .iter()
            .try_fold(0u64, |a, b| a.checked_add(*b).ok_or_else(exhausted))?;
        g.check_input_bytes(total)?;
        Ok(total)
    }
    pub(crate) struct Context<'p, 'a> {
        scope: Scope,
        policy: &'p super::policy::Snapshot,
        lineage: AttemptLineage<'a>,
        stop: &'p AtomicBool,
    }
    impl<'p, 'a> Context<'p, 'a> {
        pub(crate) fn admit(
            scope: Scope,
            policy: &'p super::policy::Snapshot,
            lineage: AttemptLineage<'a>,
            stop: &'p AtomicBool,
            g: &mut RequestGrant<'a>,
        ) -> Result<Self> {
            let c = Self {
                scope,
                policy,
                lineage,
                stop,
            };
            c.check(scope, g)?;
            Ok(c)
        }
        pub(crate) fn scope(&self) -> Scope {
            self.scope
        }
        pub(crate) fn check(&self, scope: Scope, g: &mut RequestGrant<'a>) -> Result<()> {
            if self.stop.load(AtomicOrdering::Acquire) {
                return Err(G1vError::refusal(
                    ErrorCode::Cancelled,
                    OperationPhase::Validation,
                ));
            }
            if !scope.valid()
                || scope != self.scope
                || !self.lineage.matches_grant(g)
                || !self.policy.current(scope)
            {
                return Err(denied());
            }
            g.consume_work(1)
        }
        pub(crate) fn series(&self, scope: Scope, g: &mut RequestGrant<'a>) -> Result<()> {
            self.check(self.scope, g)?;
            if !self.scope.same_series(scope) {
                return Err(denied());
            }
            Ok(())
        }
        pub(crate) fn report(&self) -> bool {
            self.policy.report
        }
        pub(crate) fn advice(&self, g: &mut RequestGrant<'a>) -> Result<()> {
            self.check(self.scope, g)?;
            if !self.policy.advice {
                return Err(denied());
            }
            Ok(())
        }
        pub(crate) fn matches_buffer<T>(
            &self,
            b: &samueldb_resource::ChargedBuffer<'a, T>,
        ) -> bool {
            self.lineage.matches_buffer(b)
        }
    }
    /// Meter every comparison and movement in deterministic insertion order;
    /// no hidden allocation or unchecked comparator callback.
    pub(crate) fn sort_exact<'a, T: Ord>(
        v: &mut [T],
        c: &Context<'_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        for i in 1..v.len() {
            let mut j = i;
            while j > 0 {
                c.check(c.scope(), g)?;
                if v[j - 1] <= v[j] {
                    break;
                }
                g.consume_work(1)?;
                v.swap(j - 1, j);
                j -= 1;
            }
        }
        Ok(())
    }
}
#[cfg(feature = "adaptive-local1")]
pub(crate) use local::*;
#[cfg(all(test, feature = "adaptive-local1"))]
mod fixture {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    pub(crate) fn id(n: u8) -> Id {
        [n; 16]
    }
    pub(crate) fn scope(window: u64) -> Scope {
        Scope {
            source: id(1),
            tenant: id(2),
            purpose: id(3),
            metric: id(4),
            unit: id(5),
            profile: id(6),
            catalog: 1,
            policy: 1,
            topology: 1,
            meter: 1,
            window,
            generation: 1,
        }
    }
    pub(crate) fn budget(n: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
            .with(Dimension::WorkUnits, n)
            .with(Dimension::InputBytes, n)
    }
    pub(crate) fn run<T>(
        window: u64,
        f: impl for<'a> FnOnce(&Context<'_, 'a>, &mut samueldb_resource::RequestGrant<'a>) -> T,
    ) -> T {
        run_generation(window, 1, f)
    }
    pub(crate) fn run_generation<T>(
        window: u64,
        generation: u64,
        f: impl for<'a> FnOnce(&Context<'_, 'a>, &mut samueldb_resource::RequestGrant<'a>) -> T,
    ) -> T {
        let l = ResourceLedger::new(budget(2_000_000));
        let mut parent = l.admit(Estimate::known(budget(1_000_000))).unwrap();
        let (mut g, lineage) = parent.split_attempt(budget(500_000)).unwrap();
        let scope = Scope {
            generation,
            ..scope(window)
        };
        let p = policy::Snapshot::new(scope, true, true);
        let stop = core::sync::atomic::AtomicBool::new(false);
        let c = Context::admit(scope, &p, lineage, &stop, &mut g).unwrap();
        let result = f(&c, &mut g);
        g.release_checked().unwrap();
        parent.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
        result
    }
}
#[cfg(all(test, feature = "adaptive-local1"))]
#[path = "../../../tests/integration/adaptive_shadow_and_rollback.rs"]
mod adaptive_shadow_and_rollback;
#[cfg(all(test, feature = "adaptive-local1"))]
#[path = "../../../tests/integration/physical_adaptation.rs"]
mod physical_adaptation;
#[cfg(all(test, feature = "adaptive-local1"))]
#[path = "../../../tests/integration/repartitioning_maintenance_and_signals.rs"]
mod repartitioning_maintenance_and_signals;
#[cfg(all(test, feature = "adaptive-local1"))]
#[test]
fn al15_facade_composes_complete_synthetic_evidence() {
    fixture::run(1, |c, g| {
        let ids = [fixture::id(8)];
        let received = [observation::Sample {
            scope: c.scope(),
            id: ids[0],
            status: observation::Observed::Terminal {
                success: true,
                metric: Some(100),
            },
        }];
        let Evidence::Qualified(w) = observation::seal(c, &ids, &received, true, g).unwrap() else {
            panic!()
        };
        let s = workload::summarize(c, &w, g).unwrap();
        assert_eq!(s.metric_sum, 100);
        assert_eq!(s.success, 1);
        w.release_checked().unwrap();
        let decision = recommendation::form(
            c,
            fixture::id(9),
            recommendation::Kind::Storage,
            recommendation::Measurement {
                scope: c.scope(),
                basis: fixture::id(8),
                value: 100,
            },
            recommendation::Candidate::Estimated(recommendation::Measurement {
                scope: c.scope(),
                basis: fixture::id(8),
                value: 80,
            }),
            recommendation::Validation {
                scope: c.scope(),
                basis: fixture::id(8),
                complete: true,
            },
            g,
        )
        .unwrap();
        assert!(matches!(decision,Evidence::Qualified(v)if v.eligibility==Eligibility::Eligible));
    });
}
#[cfg(all(test, feature = "adaptive-local1"))]
#[test]
fn exact_scope_grant_revocation_cancel_refuse_before_payload() {
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, ResourceLedger};
    let l = ResourceLedger::new(fixture::budget(100_000));
    let mut parent = l.admit(Estimate::known(fixture::budget(40_000))).unwrap();
    let (mut g, lineage) = parent.split_attempt(fixture::budget(20_000)).unwrap();
    let foreign = l.admit(Estimate::known(fixture::budget(10_000))).unwrap();
    let mut foreign = foreign;
    let scope = fixture::scope(1);
    let p = policy::Snapshot::new(scope, true, true);
    let stop = AtomicBool::new(false);
    let c = Context::admit(scope, &p, lineage, &stop, &mut g).unwrap();
    let before = g.held().get(Dimension::WorkUnits);
    let wrong = Scope {
        tenant: fixture::id(99),
        ..scope
    };
    assert!(matches!(c.check(wrong,&mut g),Err(e)if e.code()==ErrorCode::Denied));
    assert_eq!(before, g.held().get(Dimension::WorkUnits));
    assert!(matches!(c.check(scope,&mut foreign),Err(e)if e.code()==ErrorCode::Denied));
    stop.store(true, Ordering::Release);
    assert!(
        matches!(observation::seal(&c,&[],&[],true,&mut g),Err(e)if e.code()==ErrorCode::Cancelled)
    );
    assert_eq!(before, g.held().get(Dimension::WorkUnits));
    stop.store(false, Ordering::Release);
    p.revoke();
    assert!(
        matches!(observation::seal(&c,&[],&[],true,&mut g),Err(e)if e.code()==ErrorCode::Denied)
    );
    assert_eq!(before, g.held().get(Dimension::WorkUnits));
    foreign.release_checked().unwrap();
    g.release_checked().unwrap();
    parent.release_checked().unwrap();
    assert_eq!(
        l.snapshot().unwrap().held(),
        samueldb_resource::Quantities::ZERO
    );
}
#[cfg(all(test, feature = "adaptive-local1"))]
#[test]
fn short_work_after_private_alloc_does_not_leak() {
    use core::sync::atomic::AtomicBool;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    let l = ResourceLedger::new(fixture::budget(100_000));
    let mut parent = l.admit(Estimate::known(fixture::budget(40_000))).unwrap();
    let (mut g, lineage) = parent.split_attempt(fixture::budget(20_000)).unwrap();
    let scope = fixture::scope(1);
    let p = policy::Snapshot::new(scope, true, true);
    let stop = AtomicBool::new(false);
    let c = Context::admit(scope, &p, lineage, &stop, &mut g).unwrap();
    let before = g.held();
    g.consume_work(before.get(Dimension::WorkUnits) - 3)
        .unwrap();
    let ids = [fixture::id(7), fixture::id(8), fixture::id(9)];
    assert!(observation::seal(&c, &ids, &[], true, &mut g).is_err());
    assert!(g.held().get(Dimension::RetainedBytes) < before.get(Dimension::RetainedBytes));
    g.release_checked().unwrap();
    parent.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
