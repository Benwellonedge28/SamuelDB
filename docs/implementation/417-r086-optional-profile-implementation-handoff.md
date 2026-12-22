---
document_id: "SDB-DOC-F9C27DDB77DCE884872C"
title: "SamuelDB · Optional-profile implementation handoff"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/417-r086-optional-profile-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/417-r086-optional-profile-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "093475c9eeff5c5c554f0b1c03e1666814849784c7196c7f9fccd6c448be0775"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "20b72361b93b69100f2f9a9ccefd919ed675106abb649b964a6fd91f70c4fd90"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Optional-profile implementation handoff

**Revision 086 · design only.** This handoff extends the [initial implementation sequence](416-r085-first-implementation-handoff.md) with separately scoped build and acceptance gates. A qualified embedded, local durable or transport slice does not enable any profile here. Interface names in the linked companions describe responsibilities and are not executable APIs, format changes or evidence that implementation is present.

## Dependency and acceptance gates

| Workstream | Start after | Required independent evidence before admission |
|---|---|---|
| SDL and typed frontend | Exact immutable registered type/codec behavior plus admitted diagnostic and bind scope. | Freeze grammar and keyword edition, parse exact EOF, preserve role-specific typed syntax, then bind to the one query/catalog authority. Prove rejection of an unsupported edition before dispatch. Runtime and stored definitions need independent authorization; formatter outputs are inert. [SDL evolution](109-sdl-evolution-and-conformance.md). |
| Exact operators and online indexes | Scoped snapshots, typed comparator/equality, bounded native worker ownership and candidate/release separation. | Replay arrivals out of order, omit one required work part, exercise cancel before release, and check operators against independent exact oracles. Test ON before WHERE for outer joins. Index builds prove complete catch-up and expected activation generation; missing coverage cannot be labeled exact. [Native lifecycle](404-r063-native-worker-lifecycle-and-reduction.md), [equijoin](406-r065-native-parallel-equijoin.md), [index cutover](413-r070-online-index-deltas-and-reader-handoff.md). |
| Multimodal and scientific | Immutable original/derivation identities, exact descriptor and revision coverage, current policy for specific use. | Validate original streaming identity, selector coordinate systems, stale derivative rejection and rank-only governed output without exposing scores. A qualified scientific carrier preserves exact values, axes and lineage; data import alone never enables device execution or arbitrary inference. [Authoritative media](153-multimodal-model-and-authority.md), [exact cross-modal search](164-sdl-mediaq1-exact-cross-modal-search.md). |
| Replication and cross-shard transactions | Qualified durable local evidence, fixed admitted single-group decision and recovery before scaling authority beyond one group. | Preserve current membership and scope fencing across partition/restart, independently recover original decisions and match every participant's applied proof before a complete cross-shard read. No decision inferred from local connectivity. [Single-group handoff](380-r056-single-group-replication-handoff.md), [cross-shard handoff](388-r057-cross-shard-implementation-handoff.md). |
| CDC, streams and offline | Authoritative exact history, scope-bound retention, qualified delivery and checkpoint evidence for the requested profile. | Verify a lost response, repeated delivery, stale lease and missing extent separately from source WAL and logical settlement. No automatic fresh start or last-write-wins. Receipt lookup requires its own current permission. [Offline/CDC handoff](395-r058-offline-cdc-implementation-handoff.md). |
| Policy, extensions and protected verification | Qualified Safe Rust provider closure; registered roles, current authority, independent authentication for protected evidence. | Test a stale scope, wrong owner context, revoked after private stage, and unresolved cleanup. Original decisions survive delivery refusal; disclosure is checked again. A verified envelope or opaque archive is not protected writable promotion, and manifest parsing cannot run an extension. [Live AUTH1](174-auth1-live-revocation-and-publication.md), [P1R1 scope](171-p1r1-conformance-and-paths.md). |
| Adaptation and federated planning | Independently verified reference plans and explicitly admitted source/optimization profiles. | Candidate equality must include order, multiplicity, failures, completeness and authorization. Cost alone cannot approve cutover. Remote pushdown must preserve candidate coverage; no exact designation based solely on successful remote dispatch. [Adaptive handoff](401-r059-adaptive-implementation-handoff.md). |

## Evidence to retain

Attach each fixture result to exact build, named candidate profile, policy and provider generation, deterministic schedule and observed output/disposition. Keep reachability, authenticated inputs, decision, applied proof, publication, resource ownership and cleanup as separate observations. Use negative counterparts and report rates only within their tested cohorts. Missing proof, unsupported execution or a fault hook that did not fire must never count as a passing test.

Architectural/qualification criteria remain governed by the [master audit](depth-audit/README.md) and [Safe Rust policy](52-safe-rust-and-contract-governance.md). No clause-depth status or Rust path changes in this revision. Build workstreams may proceed independently once their actual dependencies are qualified, but release is gated per exact combination.

## Work allocation by file

### language

Native SDL frontend edition and typed handoff.

- [`crates/languages/samueldb-language-api/src/diagnostics.rs`](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-language-api/src/lib.rs`](../../crates/languages/samueldb-language-api/src/lib.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/ast/mod.rs`](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/ast/statement.rs`](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/ast/write.rs`](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/formatter.rs`](../../crates/languages/samueldb-sdl/src/formatter.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/lexer/mod.rs`](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/lexer/scanner.rs`](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/lib.rs`](../../crates/languages/samueldb-sdl/src/lib.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/lowering/write.rs`](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/document_read.rs`](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/expression.rs`](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/key_lookup.rs`](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/media_read.rs`](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/mod.rs`](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/policy.rs`](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/spatial.rs`](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/subscription.rs`](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/tensor_slice.rs`](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/time_series.rs`](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#implementation-handoff-r086)
- [`crates/languages/samueldb-sdl/src/parser/vector_search.rs`](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#implementation-handoff-r086)

### query

Exact execution, indexes and advisory adaptation.

- [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#implementation-handoff-r086)
- [`crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md#implementation-handoff-r086)
- [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#implementation-handoff-r086)
- [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#implementation-handoff-r086)
- [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#implementation-handoff-r086)
- [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#implementation-handoff-r086)
- [`crates/samueldb-index-btree/src/lib.rs`](../../crates/samueldb-index-btree/src/lib.contract.md#implementation-handoff-r086)
- [`crates/samueldb-index-hash/src/lib.rs`](../../crates/samueldb-index-hash/src/lib.contract.md#implementation-handoff-r086)
- [`crates/samueldb-index-vector/src/lib.rs`](../../crates/samueldb-index-vector/src/lib.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/aggregation.rs`](../../crates/samueldb-query/src/execution/aggregation.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/exact_nearest.rs`](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/sort.rs`](../../crates/samueldb-query/src/execution/sort.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md#implementation-handoff-r086)
- [`crates/samueldb-query/src/retrieval.rs`](../../crates/samueldb-query/src/retrieval.contract.md#implementation-handoff-r086)

### science

Multimodal lineage and exact scientific data.

- [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/media/extraction_result.rs`](../../crates/samueldb-model/src/media/extraction_result.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/media/mod.rs`](../../crates/samueldb-model/src/media/mod.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/media/revision.rs`](../../crates/samueldb-model/src/media/revision.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/media/selector.rs`](../../crates/samueldb-model/src/media/selector.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/spatial/coordinate.rs`](../../crates/samueldb-model/src/spatial/coordinate.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/spatial/geometry.rs`](../../crates/samueldb-model/src/spatial/geometry.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/spatial/topology.rs`](../../crates/samueldb-model/src/spatial/topology.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/timeseries/sample.rs`](../../crates/samueldb-model/src/timeseries/sample.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#implementation-handoff-r086)
- [`crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md#implementation-handoff-r086)
- [`crates/samueldb-numeric/src/complex.rs`](../../crates/samueldb-numeric/src/complex.contract.md#implementation-handoff-r086)
- [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#implementation-handoff-r086)
- [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#implementation-handoff-r086)
- [`crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#implementation-handoff-r086)

### distributed

Distributed authority, replay and offline synchronization.

- [`crates/samueldb-cdc/src/change_feed.rs`](../../crates/samueldb-cdc/src/change_feed.contract.md#implementation-handoff-r086)
- [`crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md#implementation-handoff-r086)
- [`crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#implementation-handoff-r086)
- [`crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md#implementation-handoff-r086)
- [`crates/samueldb-cluster/src/health.rs`](../../crates/samueldb-cluster/src/health.contract.md#implementation-handoff-r086)
- [`crates/samueldb-cluster/src/membership.rs`](../../crates/samueldb-cluster/src/membership.contract.md#implementation-handoff-r086)
- [`crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#implementation-handoff-r086)
- [`crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/consensus.rs`](../../crates/samueldb-distributed/src/consensus.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/query.rs`](../../crates/samueldb-distributed/src/query.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/rebalance.rs`](../../crates/samueldb-distributed/src/rebalance.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/routing.rs`](../../crates/samueldb-distributed/src/routing.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/shard.rs`](../../crates/samueldb-distributed/src/shard.contract.md#implementation-handoff-r086)
- [`crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#implementation-handoff-r086)
- [`crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#implementation-handoff-r086)
- [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#implementation-handoff-r086)
- [`crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#implementation-handoff-r086)
- [`crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#implementation-handoff-r086)
- [`crates/samueldb-replication/src/stream.rs`](../../crates/samueldb-replication/src/stream.contract.md#implementation-handoff-r086)
- [`crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#implementation-handoff-r086)
- [`crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md#implementation-handoff-r086)
- [`crates/samueldb-stream/src/restart_resume.rs`](../../crates/samueldb-stream/src/restart_resume.contract.md#implementation-handoff-r086)
- [`crates/samueldb-sync/src/offline.rs`](../../crates/samueldb-sync/src/offline.contract.md#implementation-handoff-r086)
- [`crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#implementation-handoff-r086)
- [`crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#implementation-handoff-r086)

### governance

Protected verification, authorization and extension lifecycle.

- [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#implementation-handoff-r086)
- [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#implementation-handoff-r086)
- [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#implementation-handoff-r086)
- [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#implementation-handoff-r086)
- [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#implementation-handoff-r086)
- [`crates/samueldb-governance/src/private_releases.rs`](../../crates/samueldb-governance/src/private_releases.contract.md#implementation-handoff-r086)
- [`crates/samueldb-governance/src/provenance.rs`](../../crates/samueldb-governance/src/provenance.contract.md#implementation-handoff-r086)
- [`crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#implementation-handoff-r086)
- [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#implementation-handoff-r086)
- [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#implementation-handoff-r086)
- [`crates/samueldb-registry/src/negotiation.rs`](../../crates/samueldb-registry/src/negotiation.contract.md#implementation-handoff-r086)
- [`crates/samueldb-registry/src/provider.rs`](../../crates/samueldb-registry/src/provider.contract.md#implementation-handoff-r086)
- [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/audit.rs`](../../crates/samueldb-security/src/audit.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/authorization.rs`](../../crates/samueldb-security/src/authorization.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/classification.rs`](../../crates/samueldb-security/src/classification.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/encryption.rs`](../../crates/samueldb-security/src/encryption.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/key_management.rs`](../../crates/samueldb-security/src/key_management.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/key_registry.rs`](../../crates/samueldb-security/src/key_registry.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/permission.rs`](../../crates/samueldb-security/src/permission.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/privacy.rs`](../../crates/samueldb-security/src/privacy.contract.md#implementation-handoff-r086)
- [`crates/samueldb-security/src/share_grant.rs`](../../crates/samueldb-security/src/share_grant.contract.md#implementation-handoff-r086)

### tests

Independent optional-profile boundary fixtures.

- [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#implementation-handoff-r086)
- [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#implementation-handoff-r086)
- [`tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#implementation-handoff-r086)
- [`tests/fault/network_partition.rs`](../../tests/fault/network_partition.contract.md#implementation-handoff-r086)
- [`tests/fault/offline_grant_expiry.rs`](../../tests/fault/offline_grant_expiry.contract.md#implementation-handoff-r086)
- [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#implementation-handoff-r086)
- [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#implementation-handoff-r086)
- [`tests/fault/replica_failure.rs`](../../tests/fault/replica_failure.contract.md#implementation-handoff-r086)
- [`tests/integration/document_graph_authority.rs`](../../tests/integration/document_graph_authority.contract.md#implementation-handoff-r086)
- [`tests/integration/exact_intervals_and_units.rs`](../../tests/integration/exact_intervals_and_units.contract.md#implementation-handoff-r086)
- [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#implementation-handoff-r086)
- [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#implementation-handoff-r086)
- [`tests/integration/media_search.rs`](../../tests/integration/media_search.contract.md#implementation-handoff-r086)
- [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#implementation-handoff-r086)
- [`tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#implementation-handoff-r086)
- [`tests/integration/multimodal_qualification.rs`](../../tests/integration/multimodal_qualification.contract.md#implementation-handoff-r086)
- [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#implementation-handoff-r086)
- [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#implementation-handoff-r086)
- [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#implementation-handoff-r086)
- [`tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md#implementation-handoff-r086)
- [`tests/integration/protected_media_and_replica_evidence.rs`](../../tests/integration/protected_media_and_replica_evidence.contract.md#implementation-handoff-r086)
- [`tests/integration/repartitioning_maintenance_and_signals.rs`](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#implementation-handoff-r086)
- [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md#implementation-handoff-r086)
- [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#implementation-handoff-r086)
- [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#implementation-handoff-r086)
- [`tests/integration/subscription_restart.rs`](../../tests/integration/subscription_restart.contract.md#implementation-handoff-r086)
- [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#implementation-handoff-r086)
- [`tests/integration/typed_document_patch.rs`](../../tests/integration/typed_document_patch.contract.md#implementation-handoff-r086)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L123: literal candidate | Review context |
| Does not own | L19: literal candidate | Review context |
| Requirements | L19: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L5: Dependency and acceptance gates | Review section |
| Data model | L27: literal candidate | Review context |
| Interfaces | L1: SamuelDB · Optional-profile implementation handoff | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · Optional-profile implementation handoff | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L19: literal candidate | Review context |
| Resource safety | L19: literal candidate | Review context |
| Security | L19: literal candidate | Review context |
| Errors | L19: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L19: literal candidate | Review context |
| Observability | L17: Evidence to retain | Review section |
| Testing | L5: Dependency and acceptance gates | Review section |
| Acceptance criteria | L5: Dependency and acceptance gates | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–17, Dependency and acceptance gates; L8: &#124; Workstream &#124; Start after &#124; Required independent evidence before admission &#124; | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L6–17, Dependency and acceptance gates; L8: &#124; Workstream &#124; Start after &#124; Required independent evidence before admission &#124; | Review applicability and completeness |

Open evidence-location review: interface, requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
