---
document_id: "SDB-DOC-481A5F2A41F7AF560B94"
title: "SamuelDB · Module dependency and authority boundaries, second wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/458-r127-module-dependency-and-authority-round-two"
contract_level: 3
design_path: "docs/implementation/458-r127-module-dependency-and-authority-round-two.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "661d75f5c4c51a3e008b6c6d9482bbc801bafb506d044df635c200616dc25412"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "348985e9713d6b4f416f9230797f3e8ebed140bac0869425483a7014a56d3e43"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Module dependency and authority boundaries, second wave

**Revision 127 · design only.** Documents 154 additional per-file allowed-interface and forbidden-edge decisions, for 238 distinct files with such notes across [Revision 126](457-r126-complete-release-index-and-dependency-boundaries.md) and this batch. All 669 active paths keep the complete release and implementation evidence index. The checks describe planned crate boundaries, not observed Cargo source graphs; no manifests, dependencies, implementation or runtime qualification were changed.

## Review the edge, not the label

| Review cut | Confirm | Block when |
|---|---|---|
| Package graph | Exact dependency allowlist for the consumer crate and same target/features including build, generated and test-only roles. | A transport, parser, scheduler or concrete provider becomes an undeclared direct dependency or forms a reverse/cyclic edge. |
| Port seam | Existing scope and typed facts enter through the correct owner, with exact profile/generation semantics. | A missing edge is worked around by recreating owner semantics locally or using an unqualified process/service. |
| Decision authority | Original owner provides published outcome separately from copied, staged, advisory or verification evidence. | A codec, planner, replica or test fixture decides business commit or activation from byte success. |
| Refusal behavior | Stop before public effect when prerequisite scope or data is missing; preserve unresolved effect and legitimate custody. | A denied import or missing proof is masked with stale/pseudo-safe fallback or synthetic positive result. |

For example, pairing CDC and Stream does not permit a reverse stream-to-CDC manifest import: the caller bridges approved facts to the actual checkpoint owner under the existing composition. A query optimizer can make a proposal without granting policy, writing metadata or proving execution. A release checker must observe the real owner, not a test implementation of that owner's guarantee.

See [layer boundaries](../architecture/LAYER_BOUNDARIES.md), [Safe Rust rules](52-safe-rust-and-contract-governance.md) and [all release gates](457-r126-complete-release-index-and-dependency-boundaries.md#all-active-file-release-relevance). P099 and P100 remain open, and runtime checks are **NotRun**.

## Core, platform and system owner seams
- [`crates/samueldb-cdc/src/change_feed.rs`](../../crates/samueldb-cdc/src/change_feed.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-cluster/src/membership.rs`](../../crates/samueldb-cluster/src/membership.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-migration/src/executor.rs`](../../crates/samueldb-migration/src/executor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-platform/src/processor.rs`](../../crates/samueldb-platform/src/processor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-replication/src/stream.rs`](../../crates/samueldb-replication/src/stream.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#dependency-and-authority-boundary-r127)

## Canonical value and model ownership
- [`crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-encoding/src/decoder.rs`](../../crates/samueldb-encoding/src/decoder.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-encoding/src/encoder.rs`](../../crates/samueldb-encoding/src/encoder.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-model/src/event/event.rs`](../../crates/samueldb-model/src/event/event.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-model/src/media/extraction_result.rs`](../../crates/samueldb-model/src/media/extraction_result.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-numeric/src/bigdecimal.rs`](../../crates/samueldb-numeric/src/bigdecimal.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-numeric/src/bigint.rs`](../../crates/samueldb-numeric/src/bigint.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-numeric/src/comparison.rs`](../../crates/samueldb-numeric/src/comparison.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-numeric/src/rounding.rs`](../../crates/samueldb-numeric/src/rounding.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-types/src/extension.rs`](../../crates/samueldb-types/src/extension.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-types/src/type_id.rs`](../../crates/samueldb-types/src/type_id.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-types/src/validation.rs`](../../crates/samueldb-types/src/validation.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-types/src/value.rs`](../../crates/samueldb-types/src/value.contract.md#dependency-and-authority-boundary-r127)

## Physical providers and recovered truth
- [`crates/samueldb-archive-format/src/ap1/manifest.rs`](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-backup/src/distributed_cut.rs`](../../crates/samueldb-backup/src/distributed_cut.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-backup/src/protected_cut.rs`](../../crates/samueldb-backup/src/protected_cut.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-checkpoint/src/validation.rs`](../../crates/samueldb-checkpoint/src/validation.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-recovery/src/undo.rs`](../../crates/samueldb-recovery/src/undo.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-btree/src/node.rs`](../../crates/samueldb-storage-btree/src/node.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-lsm/src/manifest.rs`](../../crates/samueldb-storage-lsm/src/manifest.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-memory/src/snapshot.rs`](../../crates/samueldb-storage-memory/src/snapshot.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-native/src/file.rs`](../../crates/samueldb-storage-native/src/file.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#dependency-and-authority-boundary-r127)

## Planners, metadata and indexes
- [`crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-query/src/execution/aggregation.rs`](../../crates/samueldb-query/src/execution/aggregation.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-query/src/execution/historical.rs`](../../crates/samueldb-query/src/execution/historical.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-query/src/execution/tensor_slice.rs`](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-schema/src/constraint.rs`](../../crates/samueldb-schema/src/constraint.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-schema/src/field.rs`](../../crates/samueldb-schema/src/field.contract.md#dependency-and-authority-boundary-r127)

## Language and semantic boundaries
- [`crates/languages/samueldb-language-api/src/diagnostics.rs`](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/lib.rs`](../../crates/languages/samueldb-language-api/src/lib.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/graph.rs`](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/mod.rs`](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/tensor_slice.rs`](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/time_series.rs`](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-language-api/src/surface/write.rs`](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/ast/mod.rs`](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/ast/statement.rs`](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/ast/write.rs`](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/lexer/mod.rs`](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/lib.rs`](../../crates/languages/samueldb-sdl/src/lib.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/parser/document_read.rs`](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/parser/expression.rs`](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/parser/key_lookup.rs`](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/parser/media_read.rs`](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#dependency-and-authority-boundary-r127)
- [`crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#dependency-and-authority-boundary-r127)

## Policy, deployment, and interfaces
- [`crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-cli/src/commands/cluster.rs`](../../crates/samueldb-cli/src/commands/cluster.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-client/src/foreign_source.rs`](../../crates/samueldb-client/src/foreign_source.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-client/src/pool.rs`](../../crates/samueldb-client/src/pool.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-config/src/loader.rs`](../../crates/samueldb-config/src/loader.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-error/src/error.rs`](../../crates/samueldb-error/src/error.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-observability/src/metrics.rs`](../../crates/samueldb-observability/src/metrics.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-protocol/src/negotiation.rs`](../../crates/samueldb-protocol/src/negotiation.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-registry/src/provider.rs`](../../crates/samueldb-registry/src/provider.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-security/src/key_management.rs`](../../crates/samueldb-security/src/key_management.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-security/src/principal.rs`](../../crates/samueldb-security/src/principal.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#dependency-and-authority-boundary-r127)

## Test-only dependency boundaries
- [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-testkit/src/property.rs`](../../crates/samueldb-testkit/src/property.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#dependency-and-authority-boundary-r127)
- [`crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#dependency-and-authority-boundary-r127)
- [`examples/backup_restore/src/main.rs`](../../examples/backup_restore/src/main.contract.md#dependency-and-authority-boundary-r127)
- [`examples/document/src/main.rs`](../../examples/document/src/main.contract.md#dependency-and-authority-boundary-r127)
- [`examples/graph/src/main.rs`](../../examples/graph/src/main.contract.md#dependency-and-authority-boundary-r127)
- [`examples/transactions/src/main.rs`](../../examples/transactions/src/main.contract.md#dependency-and-authority-boundary-r127)
- [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#dependency-and-authority-boundary-r127)
- [`fuzz/fuzz_targets/query_parse.rs`](../../fuzz/fuzz_targets/query_parse.contract.md#dependency-and-authority-boundary-r127)
- [`fuzz/fuzz_targets/schema_parse.rs`](../../fuzz/fuzz_targets/schema_parse.contract.md#dependency-and-authority-boundary-r127)
- [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#dependency-and-authority-boundary-r127)
- [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#dependency-and-authority-boundary-r127)
- [`tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#dependency-and-authority-boundary-r127)
- [`tests/compatibility/protected_bootstrap_metadata.rs`](../../tests/compatibility/protected_bootstrap_metadata.contract.md#dependency-and-authority-boundary-r127)
- [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#dependency-and-authority-boundary-r127)
- [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#dependency-and-authority-boundary-r127)
- [`tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#dependency-and-authority-boundary-r127)
- [`tests/fault/replica_failure.rs`](../../tests/fault/replica_failure.contract.md#dependency-and-authority-boundary-r127)
- [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#dependency-and-authority-boundary-r127)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L1: SamuelDB · Module dependency and authority boundaries, second wave | Review section |
| Does not own | L1: SamuelDB · Module dependency and authority boundaries, second wave | Review section |
| Requirements | L14: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L1: SamuelDB · Module dependency and authority boundaries, second wave | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L138: Policy, deployment, and interfaces | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L14: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L138: Policy, deployment, and interfaces | Review section |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L162: Test-only dependency boundaries | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L90: Planners, metadata and indexes | Review section |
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
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
