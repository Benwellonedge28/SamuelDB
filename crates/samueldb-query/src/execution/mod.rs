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

#[cfg(feature = "query-dist1-fragment-merge-fixture")]
pub mod distributed;
#[cfg(feature = "query-t1-base-fixture")]
pub mod historical;
#[cfg(feature = "query-spill0-volatile-run-fixture")]
pub mod spill;

#[cfg(feature = "query-media1-byte-fixture")]
pub mod media_read;
#[cfg(feature = "query-reach1-fixture")]
pub mod recursive;
#[cfg(feature = "query-stream1-transition-fixture")]
pub mod subscription_filter;
#[cfg(feature = "query-tensor1-fixture")]
pub mod tensor_slice;

#[cfg(feature = "query-sp1-filter-fixture")]
pub mod spatial_filter;

#[cfg(feature = "query-sp1-join-fixture")]
pub mod spatial_join;

#[cfg(feature = "query-v1-nearest-fixture")]
pub mod exact_nearest;

#[cfg(feature = "query-ts1-buckets-fixture")]
pub mod time_buckets;

#[cfg(feature = "query-g1-edge-fixture")]
pub mod graph_match;

#[cfg(feature = "query-doc1-path-fixture")]
pub mod document_path;

#[cfg(feature = "query-view1-delta-fixture")]
pub mod incremental_view;

#[cfg(feature = "query-mediaq1-fusion-fixture")]
pub mod media_search;
