//! G1-V-Q0 exact reference query; default-off and no provider or Core dependency.
#![forbid(unsafe_code)]
#[cfg(feature = "q0-reference")]
mod cancellation;
#[cfg(feature = "q0-reference")]
mod execution;
#[cfg(feature = "q0-reference")]
mod expression;
#[cfg(any(feature = "sql0-q0", feature = "sqlj1-local"))]
pub mod language;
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
