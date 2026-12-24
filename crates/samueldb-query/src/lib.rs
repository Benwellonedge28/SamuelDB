//! G1-V-Q0 exact reference query; default-off and no provider or Core dependency.
//! The selected historical comparison fixture never exports an ordinary
//! result or an arbitrary caller-constructible answer.
//! ```compile_fail
//! use samueldb_query::PendingComparisonAnswer;
//! ```
#![forbid(unsafe_code)]
#[cfg(feature = "q0-reference")]
mod cancellation;
#[cfg(feature = "q0-reference")]
mod execution;
#[cfg(feature = "q0-reference")]
mod expression;
#[cfg(any(feature = "sql0-q0", feature = "sqlj1-local"))]
pub mod language;
#[cfg(all(
    not(any(feature = "sql0-q0", feature = "sqlj1-local")),
    any(
        feature = "query-v1-nearest-fixture",
        feature = "query-ts1-buckets-fixture",
        feature = "query-g1-edge-fixture",
        feature = "query-doc1-path-fixture"
    )
))]
pub mod language {
    #[cfg(feature = "query-doc1-path-fixture")]
    #[path = "document/mod.rs"]
    pub mod document;
    #[cfg(feature = "query-g1-edge-fixture")]
    #[path = "graph/mod.rs"]
    pub mod graph;
    #[cfg(feature = "query-ts1-buckets-fixture")]
    #[path = "timeseries/mod.rs"]
    pub mod timeseries;
    #[cfg(feature = "query-v1-nearest-fixture")]
    #[path = "vector/mod.rs"]
    pub mod vector;
}
#[cfg(feature = "q0-reference")]
mod logical_plan;
#[cfg(feature = "q0-reference")]
mod parameter;
#[cfg(feature = "q0-reference")]
mod physical_plan;
#[cfg(feature = "q0-reference")]
mod profile;
#[cfg(feature = "q0-reference")]
mod statement;
#[cfg(feature = "q0-reference")]
mod validation;

#[cfg(feature = "q0-reference")]
pub use execution::executor::Q0ReferenceExecutor;
#[cfg(feature = "q0-reference")]
pub use expression::{CompareOp as Q0CompareOp, Operand as Q0Operand, Predicate as Q0Predicate};
#[cfg(feature = "q0-reference")]
pub use parameter::{Argument as Q0Argument, Domain as Q0Domain};
#[cfg(feature = "q0-reference")]
pub use profile::Q0Intent;
#[cfg(feature = "q0-reference")]
pub use statement::Statement as Q0Statement;

#[cfg(feature = "agg0-global")]
pub use execution::aggregation::{
    release_aggregate, AggregateOutputRow, AggregateSlot, CompleteAggregate,
};
#[cfg(feature = "agg0-global")]
pub use execution::executor::Agg0ReferenceExecutor;
#[cfg(feature = "sdl0-q0")]
pub use parameter::NamedArgument as Q0NamedArgument;
#[cfg(feature = "agg0-global")]
pub use profile::Agg0Intent;
#[cfg(any(feature = "agg0-global", feature = "agg0-grouped"))]
pub use statement::Agg0Reducer;
#[cfg(feature = "agg0-global")]
pub use statement::Agg0Statement;

#[cfg(feature = "agg0-grouped")]
pub use execution::aggregation::{
    release_grouped_aggregate, CompleteGroupedAggregate, Group0Prepared, Group0Slot,
    GroupedAggregateResult, GroupedOutputRow,
};
#[cfg(feature = "agg0-grouped")]
pub use execution::executor::Group0ReferenceExecutor;
#[cfg(feature = "agg0-grouped")]
pub use profile::Group0Intent;
#[cfg(feature = "agg0-grouped")]
pub use statement::Group0Statement;

#[cfg(feature = "q0-order1")]
pub use execution::executor::Order1ReferenceExecutor;
#[cfg(feature = "q0-order1")]
pub use profile::Order1Intent;
#[cfg(feature = "q0-order1")]
pub use statement::Order1Statement;

#[cfg(feature = "sqlj1-local")]
pub use execution::executor::SqlJ1ReferenceExecutor;
#[cfg(feature = "sqlj1-local")]
pub use execution::join::{
    release_join, CompleteJoin, JoinColumn, JoinOutput, JoinOutputRow, JoinResolved,
};
#[cfg(feature = "sqlj1-local")]
pub use statement::SqlJ1Statement;

#[cfg(feature = "sdl-k1-local")]
pub use execution::executor::K1ReferenceExecutor;
#[cfg(feature = "sdl-k1-local")]
pub use parameter::NamedArgument as K1NamedArgument;
#[cfg(feature = "sdl-k1-local")]
pub use profile::K1Intent;
#[cfg(feature = "sdl-k1-local")]
pub use statement::K1Statement;

#[cfg(feature = "query-opt1-fixture")]
pub mod explain;
#[cfg(feature = "query-opt1-fixture")]
pub mod optimizer;
#[cfg(feature = "query-repro1-semantic-fixture")]
pub mod reproducibility;
#[cfg(feature = "q0-reference")]
pub(crate) const FIXTURE_SELECTIONS: usize = cfg!(feature = "query-opt1-fixture") as usize
    + cfg!(feature = "query-repro1-semantic-fixture") as usize
    + cfg!(feature = "query-dist1-fragment-merge-fixture") as usize
    + cfg!(feature = "query-fed1-observation-fixture") as usize
    + cfg!(feature = "query-t1-base-fixture") as usize
    + cfg!(feature = "query-spill0-volatile-run-fixture") as usize
    + cfg!(feature = "query-reach1-fixture") as usize
    + cfg!(feature = "query-tensor1-fixture") as usize
    + cfg!(feature = "query-media1-byte-fixture") as usize
    + cfg!(feature = "query-sp1-filter-fixture") as usize
    + cfg!(feature = "query-sp1-join-fixture") as usize
    + cfg!(feature = "query-v1-nearest-fixture") as usize
    + cfg!(feature = "query-ts1-buckets-fixture") as usize
    + cfg!(feature = "query-g1-edge-fixture") as usize
    + cfg!(feature = "query-doc1-path-fixture") as usize
    + cfg!(feature = "query-view1-delta-fixture") as usize
    + cfg!(feature = "query-mediaq1-fusion-fixture") as usize
    + cfg!(feature = "query-stream1-transition-fixture") as usize;
#[cfg(feature = "q0-reference")]
const _: () = assert!(
    matches!(FIXTURE_SELECTIONS, 0 | 1)
        && !(FIXTURE_SELECTIONS != 0
            && cfg!(any(
                feature = "sql0-q0",
                feature = "sqlj1-local",
                feature = "sdl0-q0",
                feature = "sdl-k1-local",
                feature = "agg0-global",
                feature = "agg0-grouped",
                feature = "q0-order1"
            ))),
    "Query fixtures select exactly one inert profile"
);
#[cfg(feature = "q0-reference")]
pub(crate) fn no_live_fixture() -> samueldb_error::Result<()> {
    if FIXTURE_SELECTIONS != 0 {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Unsupported,
            samueldb_error::OperationPhase::Scope,
        ));
    }
    Ok(())
}

#[cfg(feature = "query-dist1-fragment-merge-fixture")]
pub use execution::distributed as distributed_fixture;
#[cfg(feature = "query-fed1-observation-fixture")]
pub mod federation;
#[cfg(feature = "query-t1-base-fixture")]
pub use execution::historical as historical_fixture;
#[cfg(feature = "query-spill0-volatile-run-fixture")]
pub use execution::spill as spill_fixture;
#[cfg(any(
    feature = "query-dist1-fragment-merge-fixture",
    feature = "query-fed1-observation-fixture",
    feature = "query-t1-base-fixture",
    feature = "query-spill0-volatile-run-fixture",
    feature = "query-stream1-transition-fixture",
    feature = "query-sp1-filter-fixture"
))]
#[doc(hidden)]
pub mod fixture {
    use core::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_numeric::BigInt;
    use samueldb_resource::{ChargedBuffer, RequestGrant};
    use samueldb_types::{DeclaredType, Value};
    #[cfg(any(
        feature = "query-dist1-fragment-merge-fixture",
        feature = "query-fed1-observation-fixture",
        feature = "query-t1-base-fixture"
    ))]
    use {core::cmp::Ordering, samueldb_numeric::integer_cmp};
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Field {
        pub id: [u8; 16],
        pub ty: DeclaredType,
        pub nullable: bool,
        pub readable: bool,
    }
    pub struct Row<'v, 'a> {
        pub key: &'v BigInt<'a>,
        pub values: &'v [Value<'a>],
    }
    #[derive(Clone, Copy)]
    pub struct Predicate<'v, 'a> {
        pub field: usize,
        pub value: &'v Value<'a>,
    }
    pub struct OwnedRow<'a> {
        pub label: [u8; 16],
        pub cut: u64,
        pub values: ChargedBuffer<'a, Vec<Value<'a>>>,
    }
    pub struct ResultRows<'a>(pub(crate) ChargedBuffer<'a, Vec<OwnedRow<'a>>>);
    impl ResultRows<'_> {
        pub fn rows(&self) -> &[OwnedRow<'_>] {
            self.0.as_slice()
        }
        pub fn release_checked(mut self) -> Result<()> {
            let mut result = Ok(());
            while let Some(mut r) = self.0.swap_remove_owned(0) {
                while let Some(v) = r.values.swap_remove_owned(0) {
                    result = result.and(v.release_checked());
                }
                result = result.and(r.values.release_checked());
            }
            result.and(self.0.release_checked())
        }
    }
    pub(crate) fn invalid() -> G1vError {
        G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
    }
    pub(crate) fn denied() -> G1vError {
        G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
    }
    pub(crate) fn step(g: &mut RequestGrant<'_>, stop: &AtomicBool) -> Result<()> {
        if stop.load(AtomicOrdering::Acquire) {
            return Err(denied());
        }
        g.consume_work(1)
    }
    pub(crate) fn n(x: usize) -> Result<u64> {
        u64::try_from(x).map_err(|_| invalid())
    }
    pub(crate) fn fields<'a>(
        decl: &[Field],
        projection: &[usize],
        predicate: Option<Predicate<'_, 'a>>,
        g: &mut RequestGrant<'a>,
        s: &AtomicBool,
    ) -> Result<()> {
        if projection.is_empty() {
            return Err(invalid());
        }
        for (i, f) in decl.iter().enumerate() {
            step(g, s)?;
            for p in &decl[..i] {
                step(g, s)?;
                if p.id == f.id {
                    return Err(invalid());
                }
            }
        }
        for (i, &p) in projection.iter().enumerate() {
            step(g, s)?;
            if !decl.get(p).is_some_and(|f| f.readable) || projection[..i].contains(&p) {
                return Err(denied());
            }
        }
        if let Some(p) = predicate {
            let f = decl.get(p.field).ok_or_else(invalid)?;
            if !f.readable
                || p.value.declared_type().is_some_and(|t| t != f.ty)
                || !p.value.same_ledger(g)
            {
                return Err(denied());
            }
        }
        Ok(())
    }
    pub(crate) fn validate_row<'a>(
        row: &Row<'_, 'a>,
        decl: &[Field],
        g: &mut RequestGrant<'a>,
        s: &AtomicBool,
    ) -> Result<()> {
        step(g, s)?;
        if !row.key.same_ledger(g) || row.values.len() != decl.len() {
            return Err(denied());
        }
        for (v, f) in row.values.iter().zip(decl) {
            step(g, s)?;
            if !v.same_ledger(g)
                || v.declared_type().is_some_and(|t| t != f.ty)
                || matches!(v, Value::Null) && !f.nullable
            {
                return Err(invalid());
            }
        }
        Ok(())
    }
    #[cfg(any(
        feature = "query-dist1-fragment-merge-fixture",
        feature = "query-fed1-observation-fixture",
        feature = "query-t1-base-fixture"
    ))]
    pub(crate) fn keys<'a>(
        rows: &[Row<'_, 'a>],
        expected: &[&BigInt<'a>],
        decl: &[Field],
        g: &mut RequestGrant<'a>,
        s: &AtomicBool,
    ) -> Result<()> {
        step(g, s)?;
        if rows.len() != expected.len() {
            return Err(invalid());
        }
        for (i, (row, key)) in rows.iter().zip(expected).enumerate() {
            validate_row(row, decl, g, s)?;
            if !key.same_ledger(g) || integer_cmp(row.key, key, g)? != Ordering::Equal {
                return Err(invalid());
            }
            if i > 0 && integer_cmp(rows[i - 1].key, row.key, g)? != Ordering::Less {
                return Err(invalid());
            }
        }
        Ok(())
    }
    #[cfg(any(
        feature = "query-fed1-observation-fixture",
        feature = "query-t1-base-fixture",
        feature = "query-stream1-transition-fixture",
        feature = "query-sp1-filter-fixture"
    ))]
    pub(crate) fn pass<'a>(
        row: &Row<'_, 'a>,
        decl: &[Field],
        p: Option<Predicate<'_, 'a>>,
        g: &mut RequestGrant<'a>,
        s: &AtomicBool,
    ) -> Result<bool> {
        step(g, s)?;
        let Some(p) = p else {
            return Ok(true);
        };
        Ok(crate::expression::compare(
            decl[p.field].ty,
            crate::expression::CompareOp::Eq,
            &row.values[p.field],
            p.value,
            g,
        )? == crate::expression::Truth::True)
    }
    #[cfg(any(
        feature = "query-dist1-fragment-merge-fixture",
        feature = "query-fed1-observation-fixture",
        feature = "query-t1-base-fixture",
        feature = "query-stream1-transition-fixture",
        feature = "query-sp1-filter-fixture"
    ))]
    pub(crate) fn append<'a>(
        out: &mut ResultRows<'a>,
        row: &Row<'_, 'a>,
        projection: &[usize],
        label: [u8; 16],
        cut: u64,
        g: &mut RequestGrant<'a>,
        s: &AtomicBool,
    ) -> Result<()> {
        let mut values = g.try_retained_vector(n(projection.len())?)?;
        for &i in projection {
            step(g, s)?;
            values
                .try_push_owned(row.values[i].copy_charged(g)?)
                .map_err(|_| invalid())?;
        }
        if let Err(r) = out.0.try_push_owned(OwnedRow { label, cut, values }) {
            r.values.release_checked()?;
            return Err(invalid());
        }
        Ok(())
    }
}

#[cfg(feature = "query-media1-byte-fixture")]
pub use execution::media_read as media_fixture;
#[cfg(feature = "query-reach1-fixture")]
pub use execution::recursive as reachability_fixture;
#[cfg(feature = "query-stream1-transition-fixture")]
pub use execution::subscription_filter as stream_transition_fixture;
#[cfg(feature = "query-tensor1-fixture")]
pub use execution::tensor_slice as tensor_fixture;

#[cfg(feature = "query-sp1-filter-fixture")]
pub use execution::spatial_filter as spatial_filter_fixture;

#[cfg(feature = "query-sp1-join-fixture")]
pub use execution::spatial_join as spatial_join_fixture;

#[cfg(feature = "query-v1-nearest-fixture")]
pub use execution::exact_nearest as exact_nearest_fixture;

#[cfg(feature = "query-ts1-buckets-fixture")]
pub use execution::time_buckets as time_buckets_fixture;

#[cfg(feature = "query-g1-edge-fixture")]
pub use execution::graph_match as graph_match_fixture;

#[cfg(feature = "query-doc1-path-fixture")]
pub use execution::document_path as document_path_fixture;

#[cfg(feature = "query-view1-delta-fixture")]
pub use execution::incremental_view as incremental_view_fixture;

#[cfg(feature = "query-mediaq1-fusion-fixture")]
pub use execution::media_search as media_search_fixture;

#[cfg(feature = "query-v1-nearest-fixture")]
pub mod retrieval;

#[cfg(all(feature = "history-point-projection-fixture", feature = "q0-reference"))]
compile_error!("Choose isolated mode3 point projection, not G1-V");
#[cfg(all(test, feature = "history-point-projection-fixture"))]
#[path = "execution/historical.rs"]
mod historical_point_projection;

/// Selected local live point candidate is not publicly importable.
/// ```compile_fail
/// use samueldb_query::PendingLiveProjection;
/// ```
#[cfg(feature = "history-point-live-output-fixture")]
const _: () = ();
