---
document_id: "SDB-DOC-3A3D3704C74C0A63BFE9"
title: "SamuelDB · Module dependency and authority boundaries, second wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/459-r128-module-dependency-and-authority-round-three"
contract_level: 3
design_path: "docs/implementation/459-r128-module-dependency-and-authority-round-three.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "b39266a4476edc15455fc0b69ab024e40d12ba83311450165d06e34942e975c9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c862f857456482422bdc8e8308adfaf872542a734af66d10e5eccada768941b9"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Module dependency and authority boundaries, second wave

**Revision 128 · design only.** Documents 160 additional per-file allowed-interface and forbidden-edge decisions, for 398 distinct files with such notes across [Revision 126](457-r126-complete-release-index-and-dependency-boundaries.md) [Revision 127](458-r127-module-dependency-and-authority-round-two.md) and this batch. All 669 active paths keep the complete release and implementation evidence index. The checks describe planned crate boundaries, not observed Cargo source graphs; no manifests, dependencies, implementation or runtime qualification were changed.

## Review the edge, not the label

| Work under review | Approved handoff shape | What blocks the path |
|---|---|---|
| Opening and composition | Pinned configured tuple and qualified host-supplied interfaces; core lifecycle and provider keep their boundaries. | Reverse import for convenience, adopting an unqualified provider or selecting another profile implicitly. |
| Durable publication and retry | Original scoped terminal proof and durable barrier from the approved WAL/provider owner; effect decision stays with transaction. | Callback/transport success, private staging or recovered bytes presented as authoritative decision. |
| Replaying or moving data | Exact scoped coverage, provenance, ownership and current grant as separate evidence. | Prefix gaps, foreign proof, comparing incompatible cuts or claiming authority from a copy. |
| Verification harness | Test-only fixtures call the real planned owner seam with independent observations. | Fixture stubs recreate terminal decisions or expose injection to production. |

See [layer boundaries](../architecture/LAYER_BOUNDARIES.md), [Safe Rust rules](52-safe-rust-and-contract-governance.md) and [all release gates](457-r126-complete-release-index-and-dependency-boundaries.md#all-active-file-release-relevance). P099 and P100 remain open, and runtime checks are **NotRun**.

## Remaining boundary notes

| Area | Active files remaining |
|---|---:|
| `samueldb-model` | 42 |
| `tests` | 42 |
| `samueldb-query` | 30 |
| `samueldb-security` | 14 |
| `samueldb-transaction` | 11 |
| `samueldb-migration` | 6 |
| `samueldb-numeric` | 6 |
| `samueldb-resource` | 6 |
| `samueldb-server` | 6 |
| `samueldb-sync` | 6 |
| `apps` | 5 |
| `samueldb-distributed` | 5 |
| `samueldb-mvcc` | 5 |
| `samueldb-platform` | 5 |
| `samueldb-registry` | 5 |
| `samueldb-storage-native` | 5 |
| `samueldb-cdc` | 4 |
| `samueldb-cluster` | 4 |
| `samueldb-extension-api` | 4 |
| `samueldb-governance` | 4 |
| `samueldb-recovery` | 4 |
| `samueldb-replication` | 4 |
| `samueldb-stream` | 4 |
| `samueldb-wal` | 4 |
| `samueldb-observability` | 3 |
| `samueldb-protocol` | 3 |
| `samueldb-storage-api` | 3 |
| `samueldb-storage-lsm` | 3 |
| `samueldb-adaptive` | 2 |
| `samueldb-backup` | 2 |
| `samueldb-cli` | 2 |
| `samueldb-error` | 2 |
| `samueldb-schema` | 2 |
| `samueldb-storage-btree` | 2 |
| `samueldb-storage-columnar` | 2 |
| `samueldb-types` | 2 |
| `samueldb-archive-format` | 1 |
| `samueldb-catalog` | 1 |
| `samueldb-client` | 1 |
| `samueldb-core` | 1 |
| `samueldb-index-api` | 1 |
| `samueldb-index-btree` | 1 |
| `samueldb-index-hash` | 1 |
| `samueldb-index-inverted` | 1 |
| `samueldb-index-spatial` | 1 |
| `samueldb-index-vector` | 1 |
| `samueldb-storage-memory` | 1 |
| `sdks` | 1 |

**Total remaining: 271.**

## Core, platform and system owner seams
- [`crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-composition/src/profile/mod.rs`](../../crates/samueldb-composition/src/profile/mod.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-core/src/prelude.rs`](../../crates/samueldb-core/src/prelude.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-distributed/src/query.rs`](../../crates/samueldb-distributed/src/query.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-mvcc/src/snapshot.rs`](../../crates/samueldb-mvcc/src/snapshot.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-platform/src/filesystem.rs`](../../crates/samueldb-platform/src/filesystem.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-stream/src/restart_resume.rs`](../../crates/samueldb-stream/src/restart_resume.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md#dependency-and-authority-boundary-r128)

## Canonical value and model ownership
- [`crates/samueldb-encoding/src/canonical.rs`](../../crates/samueldb-encoding/src/canonical.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-encoding/src/checksum.rs`](../../crates/samueldb-encoding/src/checksum.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-encoding/src/composite_encoding.rs`](../../crates/samueldb-encoding/src/composite_encoding.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-model/src/media/revision.rs`](../../crates/samueldb-model/src/media/revision.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-model/src/spatial/geometry.rs`](../../crates/samueldb-model/src/spatial/geometry.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-numeric/src/bigfloat.rs`](../../crates/samueldb-numeric/src/bigfloat.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-numeric/src/complex.rs`](../../crates/samueldb-numeric/src/complex.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-types/src/reference.rs`](../../crates/samueldb-types/src/reference.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#dependency-and-authority-boundary-r128)

## Physical providers and recovered truth
- [`crates/samueldb-archive-format/src/ap1/mod.rs`](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-archive-format/src/lib.rs`](../../crates/samueldb-archive-format/src/lib.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-backup/src/point_in_time.rs`](../../crates/samueldb-backup/src/point_in_time.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-backup/src/snapshot.rs`](../../crates/samueldb-backup/src/snapshot.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-checkpoint/src/checkpoint.rs`](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-recovery/src/analysis.rs`](../../crates/samueldb-recovery/src/analysis.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-api/src/lib.rs`](../../crates/samueldb-storage-api/src/lib.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-btree/src/page.rs`](../../crates/samueldb-storage-btree/src/page.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-native/src/allocator.rs`](../../crates/samueldb-storage-native/src/allocator.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#dependency-and-authority-boundary-r128)

## Planners, metadata and indexes
- [`crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-catalog/src/object.rs`](../../crates/samueldb-catalog/src/object.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-catalog/src/object_id.rs`](../../crates/samueldb-catalog/src/object_id.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-catalog/src/validation.rs`](../../crates/samueldb-catalog/src/validation.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-catalog/src/version.rs`](../../crates/samueldb-catalog/src/version.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-index-api/src/index.rs`](../../crates/samueldb-index-api/src/index.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-index-api/src/lib.rs`](../../crates/samueldb-index-api/src/lib.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/execution/executor.rs`](../../crates/samueldb-query/src/execution/executor.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/execution/sort.rs`](../../crates/samueldb-query/src/execution/sort.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/expression.rs`](../../crates/samueldb-query/src/expression.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/profile.rs`](../../crates/samueldb-query/src/profile.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-schema/src/evolution.rs`](../../crates/samueldb-schema/src/evolution.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-schema/src/schema.rs`](../../crates/samueldb-schema/src/schema.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-schema/src/schema_id.rs`](../../crates/samueldb-schema/src/schema_id.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#dependency-and-authority-boundary-r128)

## Language, ingestion and migration seams
- [`crates/languages/samueldb-sdl/src/parser/policy.rs`](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#dependency-and-authority-boundary-r128)
- [`crates/languages/samueldb-sdl/src/parser/spatial.rs`](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#dependency-and-authority-boundary-r128)
- [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#dependency-and-authority-boundary-r128)
- [`crates/languages/samueldb-sdl/src/parser/subscription.rs`](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#dependency-and-authority-boundary-r128)
- [`crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#dependency-and-authority-boundary-r128)
- [`crates/languages/samueldb-sdl/src/parser/tensor_slice.rs`](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#dependency-and-authority-boundary-r128)
- [`crates/languages/samueldb-sdl/src/parser/time_series.rs`](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#dependency-and-authority-boundary-r128)
- [`crates/languages/samueldb-sdl/src/parser/vector_search.rs`](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#dependency-and-authority-boundary-r128)
- [`crates/languages/samueldb-sdl/src/parser/write.rs`](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-ingestion/src/import.rs`](../../crates/samueldb-ingestion/src/import.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-ingestion/src/lib.rs`](../../crates/samueldb-ingestion/src/lib.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#dependency-and-authority-boundary-r128)

## Policy, deployment, and interfaces
- [`crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-cli/src/commands/diagnostics.rs`](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-cli/src/lib.rs`](../../crates/samueldb-cli/src/lib.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-client/src/error.rs`](../../crates/samueldb-client/src/error.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-config/src/config.rs`](../../crates/samueldb-config/src/config.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-error/src/diagnostic.rs`](../../crates/samueldb-error/src/diagnostic.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-error/src/error_context.rs`](../../crates/samueldb-error/src/error_context.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-extension-api/src/extension.rs`](../../crates/samueldb-extension-api/src/extension.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-extension-api/src/permission.rs`](../../crates/samueldb-extension-api/src/permission.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-observability/src/diagnostics.rs`](../../crates/samueldb-observability/src/diagnostics.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-protocol/src/message.rs`](../../crates/samueldb-protocol/src/message.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#dependency-and-authority-boundary-r128)
- [`crates/samueldb-server/src/shutdown.rs`](../../crates/samueldb-server/src/shutdown.contract.md#dependency-and-authority-boundary-r128)

## Test-only dependency boundaries
- [`crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#dependency-and-authority-boundary-r128)
- [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#dependency-and-authority-boundary-r128)
- [`examples/distributed/src/main.rs`](../../examples/distributed/src/main.contract.md#dependency-and-authority-boundary-r128)
- [`examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#dependency-and-authority-boundary-r128)
- [`examples/vector/src/main.rs`](../../examples/vector/src/main.contract.md#dependency-and-authority-boundary-r128)
- [`fuzz/fuzz_targets/numeric_parse.rs`](../../fuzz/fuzz_targets/numeric_parse.contract.md#dependency-and-authority-boundary-r128)
- [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#dependency-and-authority-boundary-r128)
- [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#dependency-and-authority-boundary-r128)
- [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#dependency-and-authority-boundary-r128)
- [`tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#dependency-and-authority-boundary-r128)
- [`tests/fault/network_partition.rs`](../../tests/fault/network_partition.contract.md#dependency-and-authority-boundary-r128)
- [`tests/fault/offline_grant_expiry.rs`](../../tests/fault/offline_grant_expiry.contract.md#dependency-and-authority-boundary-r128)
- [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#dependency-and-authority-boundary-r128)
- [`tests/fault/serializable_predicate_fences.rs`](../../tests/fault/serializable_predicate_fences.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/distributed_faults.rs`](../../tests/integration/distributed_faults.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/document_graph_authority.rs`](../../tests/integration/document_graph_authority.contract.md#dependency-and-authority-boundary-r128)
- [`tests/integration/exact_intervals_and_units.rs`](../../tests/integration/exact_intervals_and_units.contract.md#dependency-and-authority-boundary-r128)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L1: SamuelDB · Module dependency and authority boundaries, second wave | Review section |
| Does not own | L1: SamuelDB · Module dependency and authority boundaries, second wave | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L1: SamuelDB · Module dependency and authority boundaries, second wave | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L193: Policy, deployment, and interfaces | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L193: Policy, deployment, and interfaces | Review section |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L219: Test-only dependency boundaries | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L146: Planners, metadata and indexes | Review section |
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
