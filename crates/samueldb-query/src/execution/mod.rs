//! Closed private Q0 reference execution roles.
#[cfg(any(feature = "agg0-global", feature = "agg0-grouped"))]
pub(crate) mod aggregation;
pub(crate) mod executor;
pub(crate) mod filter;
pub(crate) mod operator;
pub(crate) mod pipeline;
pub(crate) mod policy_barrier;

#[cfg(feature = "q0-order1")]
pub(crate) mod sort;

#[cfg(feature = "sqlj1-local")]
pub(crate) mod join;
