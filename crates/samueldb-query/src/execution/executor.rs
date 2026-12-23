//! Reviewed static evaluator. No user-supplied executable, provider handle,
//! result receiver or release authority is accepted by this owner.
use crate::{
    execution::{pipeline, policy_barrier},
    logical_plan::LogicalPlan,
    physical_plan::ReferencePlan,
    statement::Statement,
};
use samueldb_error::Result;
use samueldb_model::ObjectRef;
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_transaction::{Q0Evaluator, Q0Row, Q0Scanner};
use samueldb_types::RecordLayout;

/// Immutable fixed implementation selected once by the trusted host/Registry
/// through Transaction's static binding. Construction is inert; it does not
/// admit an operation, acquire a source, or mint final release authority.
#[derive(Default)]
pub struct Q0ReferenceExecutor {
    _closed: (),
}
impl Q0ReferenceExecutor {
    pub const fn new() -> Self {
        Self { _closed: () }
    }
}

impl<'h, 'a: 'h> Q0Evaluator<'h, 'a> for Q0ReferenceExecutor {
    type Request<'q>
        = Statement<'q, 'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;

    fn object<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v ObjectRef<'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.object
    }

    fn projection<'v, 'q>(
        &self,
        req: &'v Self::Request<'q>,
        resolved: &'v Self::Resolved,
    ) -> &'v [[u8; 16]]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        #[cfg(feature = "sql0-q0")]
        if let Some(names) = &resolved.sql {
            return names.projection.as_slice();
        }
        #[cfg(feature = "sdl0-q0")]
        if let Some(names) = &resolved.sdl {
            return names.projection.as_slice();
        }
        let _ = resolved;
        req.projection
    }

    fn predicate_fields<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: Option<&Self::Resolved>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        #[cfg(feature = "sql0-q0")]
        if let Some(names) = resolved.and_then(|r| r.sql.as_ref()) {
            let count = crate::parameter::count(names.predicate.as_slice().len())?;
            let mut pred = g.try_retained_vector(count)?;
            let filled = (|| {
                for field in names.predicate.as_slice() {
                    g.consume_work(1)?;
                    pred.try_push(*field)?;
                }
                Ok(())
            })();
            if let Err(e) = filled {
                return pred.release_checked().and(Err(e));
            }
            return Ok(pred);
        }
        #[cfg(feature = "sdl0-q0")]
        if let Some(names) = resolved.and_then(|r| r.sdl.as_ref()) {
            let count = crate::parameter::count(names.predicate.as_slice().len())?;
            let mut pred = g.try_retained_vector(count)?;
            let filled = (|| {
                for field in names.predicate.as_slice() {
                    g.consume_work(1)?;
                    pred.try_push(*field)?;
                }
                Ok(())
            })();
            if let Err(e) = filled {
                return pred.release_checked().and(Err(e));
            }
            return Ok(pred);
        }
        let _ = resolved;
        Ok(req.field_uses(g)?.into_predicate_fields())
    }

    fn preflight_request<'q>(&self, req: &Self::Request<'q>, g: &mut RequestGrant<'a>) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        crate::no_live_fixture()?;
        #[cfg(feature = "sql0-q0")]
        if let Some(parsed) = req.sql {
            parsed
                .eligible_q0()
                .map_err(samueldb_error::G1vError::from)?;
            if !parsed.same_ledger(g) {
                return Err(samueldb_error::G1vError::refusal(
                    samueldb_error::ErrorCode::Denied,
                    samueldb_error::OperationPhase::Scope,
                ));
            }
            g.check_input_bytes(crate::parameter::count(parsed.source().len())?)?;
        }
        #[cfg(feature = "sdl0-q0")]
        if let Some(neutral) = req.sdl {
            crate::validation::sdl::preflight(neutral, g)?;
        }
        let _ = (req, g);
        Ok(())
    }
    fn expected_relation<'q>(&self, req: &Self::Request<'q>) -> Option<[u8; 16]>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        #[cfg(feature = "sql0-q0")]
        if req.sql_relation.is_some() {
            return req.sql_relation;
        }
        #[cfg(feature = "sdl0-q0")]
        if req.sdl_relation.is_some() {
            return req.sdl_relation;
        }
        let _ = req;
        None
    }

    type Resolved = Q0Resolved<'a>;
    fn resolve<'q>(
        &self,
        req: &Self::Request<'q>,
        descriptor: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Resolved>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        crate::no_live_fixture()?;
        #[cfg(feature = "sql0-q0")]
        if let Some(parsed) = req.sql {
            use crate::language::sql::validation::ResolvedNames;
            let expected = req.sql_relation.ok_or_else(crate::expression::invalid)?;
            return Ok(Q0Resolved {
                sql: Some(ResolvedNames::bind(parsed, expected, descriptor, g)?),
                #[cfg(feature = "sdl0-q0")]
                sdl: None,
                _owner: core::marker::PhantomData,
            });
        }
        #[cfg(feature = "sdl0-q0")]
        if let Some(parsed) = req.sdl {
            let expected = req.sdl_relation.ok_or_else(crate::expression::invalid)?;
            return Ok(Q0Resolved {
                #[cfg(feature = "sql0-q0")]
                sql: None,
                sdl: Some(crate::validation::sdl::Resolved::bind(
                    parsed, expected, descriptor, g,
                )?),
                _owner: core::marker::PhantomData,
            });
        }
        let _ = (req, descriptor, g);
        Ok(Q0Resolved {
            #[cfg(feature = "sql0-q0")]
            sql: None,
            #[cfg(feature = "sdl0-q0")]
            sdl: None,
            _owner: core::marker::PhantomData,
        })
    }
    fn release_resolved(&self, resolved: Self::Resolved) -> Result<()> {
        #[cfg(feature = "sql0-q0")]
        if let Some(sql) = resolved.sql {
            return sql.release_checked();
        }
        #[cfg(feature = "sdl0-q0")]
        if let Some(sdl) = resolved.sdl {
            return sdl.release_checked();
        }
        let _ = resolved;
        Ok(())
    }

    fn validate<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        layout: &RecordLayout<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        crate::no_live_fixture()?;
        #[cfg(feature = "sql0-q0")]
        if let Some(names) = &resolved.sql {
            return crate::language::sql::validation::with_typed(
                req,
                names,
                layout,
                g,
                |typed, g| self.validate_native(typed, layout, g),
                |_| Ok(()),
            );
        }
        #[cfg(feature = "sdl0-q0")]
        if let Some(names) = &resolved.sdl {
            return crate::validation::sdl::with_typed(
                req,
                names,
                layout,
                g,
                |typed, g| self.validate_native(typed, layout, g),
                |_| Ok(()),
            );
        }
        let _ = resolved;
        self.validate_native(req, layout, g)
    }
    fn execute<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        layout: &RecordLayout<'_, 'a, '_>,
        scan: &mut dyn Q0Scanner<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        crate::no_live_fixture()?;
        #[cfg(feature = "sql0-q0")]
        if let Some(names) = &resolved.sql {
            return crate::language::sql::validation::with_typed(
                req,
                names,
                layout,
                g,
                |typed, g| self.execute_native(typed, layout, scan, g),
                samueldb_transaction::release_q0_rows,
            );
        }
        #[cfg(feature = "sdl0-q0")]
        if let Some(names) = &resolved.sdl {
            return crate::validation::sdl::with_typed(
                req,
                names,
                layout,
                g,
                |typed, g| self.execute_native(typed, layout, scan, g),
                samueldb_transaction::release_q0_rows,
            );
        }
        let _ = resolved;
        self.execute_native(req, layout, scan, g)
    }
}

/// Private-field inert derived state of the one registered evaluator.
/// Not a result, descriptor or authority transferable to other requests.
pub struct Q0Resolved<'a> {
    #[cfg(feature = "sql0-q0")]
    sql: Option<crate::language::sql::validation::ResolvedNames<'a>>,
    #[cfg(feature = "sdl0-q0")]
    sdl: Option<crate::validation::sdl::Resolved<'a>>,
    _owner: core::marker::PhantomData<&'a ()>,
}

impl Q0ReferenceExecutor {
    fn validate_native<'a>(
        &self,
        req: &Statement<'_, '_, 'a>,
        layout: &RecordLayout<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let manifest = req.field_uses(g)?;
        let checked = (|| {
            let bindings = policy_barrier::bind(&manifest, layout, g)?;
            let verified = (|| {
                let plan = ReferencePlan::select(LogicalPlan::one_relation(&bindings, g)?);
                policy_barrier::check_plan(plan.logical(), layout, g)
            })();
            let cleanup = bindings.release_checked();
            cleanup.and(verified)
        })();
        let cleanup = manifest.release_checked();
        cleanup.and(checked)
    }

    fn execute_native<'a>(
        &self,
        req: &Statement<'_, '_, 'a>,
        layout: &RecordLayout<'_, 'a, '_>,
        scan: &mut dyn Q0Scanner<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>> {
        // Same immutable inert request that was fully checked before physical
        // source admission. Re-derive borrowed local plan to avoid storing a
        // self-referential or mutable per-operation executable in the static
        // evaluator. This is not a second lookup nor a second physical scan.
        let manifest = req.field_uses(g)?;
        let prepared = (|| {
            let bindings = policy_barrier::bind(&manifest, layout, g)?;
            let candidate = (|| {
                let plan = ReferencePlan::select(LogicalPlan::one_relation(&bindings, g)?);
                policy_barrier::check_plan(plan.logical(), layout, g)?;
                pipeline::collect(&plan, scan, g)
            })();
            match (candidate, bindings.release_checked()) {
                (Ok(candidate), Ok(())) => Ok(candidate),
                (Ok(candidate), Err(e)) => crate::cancellation::discard(candidate, e),
                (Err(e), Ok(())) => Err(e),
                (_, Err(cleanup)) => Err(cleanup),
            }
        })();
        match (prepared, manifest.release_checked()) {
            (Ok(candidate), Ok(())) => Ok(candidate),
            (Ok(candidate), Err(e)) => crate::cancellation::discard(candidate, e),
            (Err(e), Ok(())) => Err(e),
            (_, Err(cleanup)) => Err(cleanup),
        }
    }
}

/// Independently reviewed, immutable local aggregate specialization.
#[cfg(feature = "agg0-global")]
#[derive(Default)]
pub struct Agg0ReferenceExecutor {
    _closed: (),
}
#[cfg(feature = "agg0-global")]
impl Agg0ReferenceExecutor {
    pub const fn new() -> Self {
        Self { _closed: () }
    }
}

#[cfg(feature = "agg0-global")]
impl<'h, 'a: 'h> samueldb_transaction::Q0AggregateEvaluator<'h, 'a> for Agg0ReferenceExecutor {
    type Request<'q>
        = crate::Agg0Statement<'q, 'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    type AggregateBacking = crate::CompleteAggregate<'a>;
    fn object<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v ObjectRef<'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.object
    }
    fn operand_fields<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.operands(g)
    }
    fn validate<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::aggregation::validate(req, layout, operands, g)
    }
    fn execute<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        scan: &mut dyn samueldb_transaction::Q0AggregateScanner<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Self::AggregateBacking>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::aggregation::execute(req, layout, operands, scan, lineage, g)
    }
    fn validate_aggregate<'q>(
        &self,
        req: &Self::Request<'q>,
        candidate: &ChargedBuffer<'a, Self::AggregateBacking>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::aggregation::validate_output(req, candidate, lineage, g)
    }
    fn dispose_aggregate(
        &self,
        candidate: ChargedBuffer<'a, Self::AggregateBacking>,
    ) -> Result<()> {
        super::aggregation::release_aggregate(candidate)
    }
}

/// Independently reviewed GROUP0 reference executor. The typed prepared state
/// holds only checked private group backing; original scanner and release
/// remain Transaction/Core-owned, never callback-selected.
#[cfg(feature = "agg0-grouped")]
#[derive(Default)]
pub struct Group0ReferenceExecutor {
    _closed: (),
}
#[cfg(feature = "agg0-grouped")]
impl Group0ReferenceExecutor {
    pub const fn new() -> Self {
        Self { _closed: () }
    }
}
#[cfg(feature = "agg0-grouped")]
impl<'h, 'a: 'h> samueldb_transaction::Q0GroupedEvaluator<'h, 'a> for Group0ReferenceExecutor {
    type Request<'q>
        = crate::Group0Statement<'q, 'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    type Prepared = crate::Group0Prepared<'a>;
    type GroupedBacking = crate::CompleteGroupedAggregate<'a>;
    fn object<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v ObjectRef<'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.object
    }
    fn group_key<'q>(&self, req: &Self::Request<'q>) -> [u8; 16]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.key
    }
    fn operand_fields<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.operands(g)
    }
    fn prepare<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Prepared>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::aggregation::prepare_grouped(req, layout, operands, lineage, g)
    }
    fn execute<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        operands: &[[u8; 16]],
        prepared: Self::Prepared,
        scan: &mut dyn samueldb_transaction::Q0GroupedScanner<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Self::GroupedBacking>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::aggregation::execute_grouped(req, layout, operands, prepared, scan, lineage, g)
    }
    fn dispose_prepared(&self, prepared: Self::Prepared) -> Result<()> {
        prepared.release_checked()
    }
    fn validate_grouped<'q>(
        &self,
        req: &Self::Request<'q>,
        candidate: &ChargedBuffer<'a, Self::GroupedBacking>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::aggregation::validate_grouped_output(req, candidate, lineage, g)
    }
    fn dispose_grouped(&self, candidate: ChargedBuffer<'a, Self::GroupedBacking>) -> Result<()> {
        super::aggregation::release_grouped_aggregate(candidate)
    }
}

/// Statically bound ordered reference evaluator, never a caller-selected
/// comparator or fallback. Transaction owns actual source/drain; Core alone
/// orders the current attempt's transfer/cancellation.
#[cfg(feature = "q0-order1")]
#[derive(Default)]
pub struct Order1ReferenceExecutor {
    _closed: (),
}
#[cfg(feature = "q0-order1")]
impl Order1ReferenceExecutor {
    pub const fn new() -> Self {
        Self { _closed: () }
    }
}
#[cfg(feature = "q0-order1")]
impl<'h, 'a: 'h> samueldb_transaction::Q0OrderEvaluator<'h, 'a> for Order1ReferenceExecutor {
    type Request<'q>
        = crate::Order1Statement<'q, 'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    type Stage = super::sort::OrderStage<'a>;
    fn object<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v ObjectRef<'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.typed.object
    }
    fn ranking<'q>(&self, req: &Self::Request<'q>) -> [u8; 16]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.ranking
    }
    fn projection<'v, 'q>(&self, req: &'v Self::Request<'q>) -> &'v [[u8; 16]]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.typed.projection
    }
    fn predicate_fields<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        Ok(req.typed.field_uses(g)?.into_predicate_fields())
    }
    fn validate<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::sort::ranking_domain(layout, req.ranking, g)?;
        Q0ReferenceExecutor::new().validate_native(&req.typed, layout, g)
    }
    fn prepare_stage<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Stage>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::sort::OrderStage::prepare(req, layout, lineage, g)
    }
    fn stage<'q>(
        &self,
        req: &Self::Request<'q>,
        layout: &RecordLayout<'_, 'a, '_>,
        stage: Self::Stage,
        scan: &mut dyn samueldb_transaction::Q0OrderScanner<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Stage>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        let mut original = Some(stage);
        let outcome = (|| {
            let manifest = req.typed.field_uses(g)?;
            let prepared = (|| {
                let bindings = policy_barrier::bind(&manifest, layout, g)?;
                let checked = (|| {
                    let plan = ReferencePlan::select(LogicalPlan::one_relation(&bindings, g)?);
                    policy_barrier::check_plan(plan.logical(), layout, g)?;
                    let stage = original.take().ok_or_else(crate::expression::invalid)?;
                    super::sort::collect(&plan, stage, scan, lineage, g)
                })();
                let cleanup = bindings.release_checked();
                settle_order_stage(checked, cleanup)
            })();
            let cleanup = manifest.release_checked();
            settle_order_stage(prepared, cleanup)
        })();
        if let Some(stage) = original {
            let cleanup = stage.release_checked();
            settle_order_stage(outcome, cleanup)
        } else {
            outcome
        }
    }
    fn dispose_stage(&self, stage: Self::Stage) -> Result<()> {
        stage.release_checked()
    }
    fn materialize<'q>(
        &self,
        _req: &Self::Request<'q>,
        stage: Self::Stage,
        checkpoint: &dyn samueldb_transaction::Q0OrderCheckpoint,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<Q0Row<'a>>>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::sort::materialize(stage, checkpoint, lineage, g)
    }
}
#[cfg(feature = "q0-order1")]
fn settle_order_stage<'a>(
    result: Result<super::sort::OrderStage<'a>>,
    cleanup: Result<()>,
) -> Result<super::sort::OrderStage<'a>> {
    match (result, cleanup) {
        (Ok(stage), Ok(())) => Ok(stage),
        (Err(e), Ok(())) => Err(e),
        (Ok(stage), Err(e)) => stage.release_checked().and(Err(e)),
        (_, Err(e)) => Err(e),
    }
}

#[cfg(feature = "sqlj1-local")]
#[derive(Default)]
pub struct SqlJ1ReferenceExecutor {
    _closed: (),
}
#[cfg(feature = "sqlj1-local")]
impl SqlJ1ReferenceExecutor {
    pub const fn new() -> Self {
        Self { _closed: () }
    }
}
#[cfg(feature = "sqlj1-local")]
impl<'h, 'a: 'h> samueldb_transaction::Q0JoinEvaluator<'h, 'a> for SqlJ1ReferenceExecutor {
    type Request<'q>
        = crate::SqlJ1Statement<'q, 'h, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    type Resolved = crate::JoinResolved<'a>;
    type JoinBacking = crate::CompleteJoin<'a>;
    fn objects<'v, 'q>(
        &self,
        req: &'v Self::Request<'q>,
    ) -> (&'v ObjectRef<'h, 'a>, &'v ObjectRef<'h, 'a>)
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        (req.left, req.right)
    }
    fn expected_relations<'q>(&self, req: &Self::Request<'q>) -> ([u8; 16], [u8; 16])
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        (req.left_expected, req.right_expected)
    }
    fn left_join<'q>(&self, req: &Self::Request<'q>) -> bool
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.parsed.kind() == crate::language::sql::JoinKind::Left
    }
    fn preflight_request<'q>(&self, req: &Self::Request<'q>, g: &mut RequestGrant<'a>) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::join::preflight(req, g)
    }
    fn resolve<'q>(
        &self,
        req: &Self::Request<'q>,
        left: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
        right: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self::Resolved>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::join::resolve(req, left, right, g)
    }
    fn fields<'v>(
        &self,
        resolved: &'v Self::Resolved,
        role: samueldb_security::JoinRole,
    ) -> samueldb_security::Q0JoinFieldRequest<'v> {
        resolved.fields(role)
    }
    fn validate<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        left: &RecordLayout<'_, 'a, '_>,
        right: &RecordLayout<'_, 'a, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::join::validate(req, resolved, left, right, g)
    }
    fn execute<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        scan: &mut dyn samueldb_transaction::Q0JoinScanner<'a>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Self::JoinBacking>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::join::execute(req, resolved, scan, lineage, g)
    }
    fn validate_join<'q>(
        &self,
        req: &Self::Request<'q>,
        resolved: &Self::Resolved,
        candidate: &ChargedBuffer<'a, Self::JoinBacking>,
        lineage: samueldb_resource::AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        super::join::validate_output(req, resolved, candidate, lineage, g)
    }
    fn release_resolved(&self, resolved: Self::Resolved) -> Result<()> {
        resolved.release_checked()
    }
    fn dispose_join(&self, candidate: ChargedBuffer<'a, Self::JoinBacking>) -> Result<()> {
        super::join::release_join(candidate)
    }
}

/// Separate statically selected K1 point request binder. No scanner, private
/// Get implementation, intermediate public read or result release in Query.
#[cfg(feature = "sdl-k1-local")]
pub struct K1ReferenceExecutor {
    _closed: (),
}
#[cfg(feature = "sdl-k1-local")]
impl K1ReferenceExecutor {
    pub const fn new() -> Self {
        Self { _closed: () }
    }
}
#[cfg(feature = "sdl-k1-local")]
impl Default for K1ReferenceExecutor {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(feature = "sdl-k1-local")]
impl<'h, 'a: 'h> samueldb_transaction::K1Evaluator<'h, 'a> for K1ReferenceExecutor {
    type Request<'q>
        = crate::K1Statement<'q, 'a>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q;
    fn expected_kv_id<'q>(&self, req: &Self::Request<'q>) -> [u8; 16]
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        req.expected_id
    }
    fn preflight<'q>(
        &self,
        req: &Self::Request<'q>,
        g: &mut samueldb_resource::RequestGrant<'a>,
    ) -> samueldb_error::Result<()>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        crate::validation::k1::preflight(req, g)
    }
    fn bind_key<'q>(
        &self,
        req: &Self::Request<'q>,
        descriptor: &samueldb_model::ModelDescriptor<'_, 'h, 'a>,
        handle: &samueldb_model::ObjectHandle<'h, 'a>,
        g: &mut samueldb_resource::RequestGrant<'a>,
    ) -> samueldb_error::Result<samueldb_types::Value<'a>>
    where
        Self: 'q,
        'h: 'q,
        'a: 'q,
    {
        crate::validation::k1::bind_key(req, descriptor, handle, g)
    }
}
