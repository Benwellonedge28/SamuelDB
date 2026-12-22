---
document_id: "SDB-DOC-CC5E8F82359A05055A02"
title: "SamuelDB · Module dependency and authority boundaries, second wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/460-r129-module-dependency-and-authority-round-four"
contract_level: 3
design_path: "docs/implementation/460-r129-module-dependency-and-authority-round-four.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "023b35269f87ee2cc0797016f3e69784a198ce3b952329eafb03b1d9d57d3074"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1df43bbdede7fc1eac8978ccc9faefaa2afde0f1ec975d93bbb728755216968c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Module dependency and authority boundaries, second wave

**Revision 129 · design only.** Documents 169 additional per-file allowed-interface and forbidden-edge decisions, for 567 distinct files with such notes across [Revision 126](457-r126-complete-release-index-and-dependency-boundaries.md) [Revision 127](458-r127-module-dependency-and-authority-round-two.md), [Revision 128](459-r128-module-dependency-and-authority-round-three.md) and this batch. All 669 active paths keep the complete release and implementation evidence index. The checks describe planned crate boundaries, not observed Cargo source graphs; no manifests, dependencies, implementation or runtime qualification were changed.

## Review the edge, not the label

| Boundary | Legitimate authority handoff | Reject |
|---|---|---|
| Scoped local transaction | Inject and check current owning engine and resource evidence before owner effect/receipt. | Letting quota, model helpers, physical copy or protocol transport decide commit or arbitrarily reuse operation identity. |
| Historical proof and retention | Pass exact coherent version/cut and known owner-bound holds. | Calling another subsystem to guess missing history or releasing a foreign pin across branch/backup/CDC ownership. |
| Bounded work | Caller owns plan and effect; resource manages validated dimensions and accounted consumption. | Importing planner or runtime/provider to bypass budget or hide unrelated work; counting speculative estimates as grants. |
| Checkpoints and observed progress | Qualified owner provides exact logical cut and retained authority separately from byte format and transport delivery. | A fresh dependency from a lower-level reader to a higher-level owner, or converting a decoded carrier into authorization. |

See [layer boundaries](../architecture/LAYER_BOUNDARIES.md), [Safe Rust rules](52-safe-rust-and-contract-governance.md) and [all release gates](457-r126-complete-release-index-and-dependency-boundaries.md#all-active-file-release-relevance). P099 and P100 remain open, and runtime checks are **NotRun**.

## Remaining boundary notes

| Area | Active files remaining |
|---|---:|
| `samueldb-model` | 24 |
| `tests` | 16 |
| `samueldb-query` | 13 |
| `samueldb-security` | 12 |
| `samueldb-server` | 6 |
| `samueldb-sync` | 6 |
| `apps` | 5 |
| `samueldb-distributed` | 5 |
| `samueldb-cluster` | 4 |
| `samueldb-replication` | 4 |
| `samueldb-stream` | 4 |
| `samueldb-schema` | 2 |
| `sdks` | 1 |

**Total remaining: 102.**

## Core, platform and system owner seams
- [`crates/samueldb-cdc/src/change_record.rs`](../../crates/samueldb-cdc/src/change_record.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-cdc/src/checkpoint_format.rs`](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-cdc/src/lib.rs`](../../crates/samueldb-cdc/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-mvcc/src/conflict.rs`](../../crates/samueldb-mvcc/src/conflict.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-resource/src/lib.rs`](../../crates/samueldb-resource/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-resource/src/reservation.rs`](../../crates/samueldb-resource/src/reservation.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/state.rs`](../../crates/samueldb-transaction/src/state.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#dependency-and-authority-boundary-r129)

## Canonical value and model ownership
- [`crates/samueldb-model/src/digital_twin.rs`](../../crates/samueldb-model/src/digital_twin.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/event/event_metadata.rs`](../../crates/samueldb-model/src/event/event_metadata.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/event/mod.rs`](../../crates/samueldb-model/src/event/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/key_value/entry.rs`](../../crates/samueldb-model/src/key_value/entry.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/lib.rs`](../../crates/samueldb-model/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/media/mod.rs`](../../crates/samueldb-model/src/media/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-numeric/src/digit_count.rs`](../../crates/samueldb-numeric/src/digit_count.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-numeric/src/interval.rs`](../../crates/samueldb-numeric/src/interval.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-numeric/src/limb.rs`](../../crates/samueldb-numeric/src/limb.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-numeric/src/parsing.rs`](../../crates/samueldb-numeric/src/parsing.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-types/src/composite.rs`](../../crates/samueldb-types/src/composite.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-types/src/lib.rs`](../../crates/samueldb-types/src/lib.contract.md#dependency-and-authority-boundary-r129)

## Physical providers and recovered truth
- [`crates/samueldb-archive-format/src/error.rs`](../../crates/samueldb-archive-format/src/error.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-backup/src/backup.rs`](../../crates/samueldb-backup/src/backup.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-backup/src/lib.rs`](../../crates/samueldb-backup/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-recovery/src/lib.rs`](../../crates/samueldb-recovery/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-recovery/src/scrub.rs`](../../crates/samueldb-recovery/src/scrub.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-recovery/src/validation.rs`](../../crates/samueldb-recovery/src/validation.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-api/src/error.rs`](../../crates/samueldb-storage-api/src/error.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-lsm/src/lib.rs`](../../crates/samueldb-storage-lsm/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-memory/src/lib.rs`](../../crates/samueldb-storage-memory/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-native/src/page.rs`](../../crates/samueldb-storage-native/src/page.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#dependency-and-authority-boundary-r129)

## Planners, metadata and indexes
- [`crates/samueldb-adaptive/src/lib.rs`](../../crates/samueldb-adaptive/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-adaptive/src/partition_advisor.rs`](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-catalog/src/lib.rs`](../../crates/samueldb-catalog/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-index-btree/src/lib.rs`](../../crates/samueldb-index-btree/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-index-hash/src/lib.rs`](../../crates/samueldb-index-hash/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-index-inverted/src/lib.rs`](../../crates/samueldb-index-inverted/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-index-spatial/src/lib.rs`](../../crates/samueldb-index-spatial/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-index-vector/src/lib.rs`](../../crates/samueldb-index-vector/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/document_path.rs`](../../crates/samueldb-query/src/execution/document_path.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/exact_nearest.rs`](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/mod.rs`](../../crates/samueldb-query/src/execution/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/spatial_join.rs`](../../crates/samueldb-query/src/execution/spatial_join.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/subscription_filter.rs`](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/execution/time_buckets.rs`](../../crates/samueldb-query/src/execution/time_buckets.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/explain.rs`](../../crates/samueldb-query/src/explain.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/language/document/mod.rs`](../../crates/samueldb-query/src/language/document/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/language/graph/mod.rs`](../../crates/samueldb-query/src/language/graph/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-query/src/language/sql/ast.rs`](../../crates/samueldb-query/src/language/sql/ast.contract.md#dependency-and-authority-boundary-r129)

## Language, ingestion and migration seams
- [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-migration/src/migration.rs`](../../crates/samueldb-migration/src/migration.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-platform/src/lib.rs`](../../crates/samueldb-platform/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-platform/src/memory.rs`](../../crates/samueldb-platform/src/memory.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-platform/src/memory_provider.rs`](../../crates/samueldb-platform/src/memory_provider.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-platform/src/platform.rs`](../../crates/samueldb-platform/src/platform.contract.md#dependency-and-authority-boundary-r129)

## Policy, deployment, and interfaces
- [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-cli/src/output.rs`](../../crates/samueldb-cli/src/output.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-error/src/error_category.rs`](../../crates/samueldb-error/src/error_category.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-error/src/lib.rs`](../../crates/samueldb-error/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-extension-api/src/lib.rs`](../../crates/samueldb-extension-api/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-extension-api/src/pure_validation.rs`](../../crates/samueldb-extension-api/src/pure_validation.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-governance/src/lib.rs`](../../crates/samueldb-governance/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-governance/src/provenance.rs`](../../crates/samueldb-governance/src/provenance.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-governance/src/quality.rs`](../../crates/samueldb-governance/src/quality.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-observability/src/lib.rs`](../../crates/samueldb-observability/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-observability/src/logging.rs`](../../crates/samueldb-observability/src/logging.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-protocol/src/lib.rs`](../../crates/samueldb-protocol/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-protocol/src/version.rs`](../../crates/samueldb-protocol/src/version.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-registry/src/lib.rs`](../../crates/samueldb-registry/src/lib.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-registry/src/negotiation.rs`](../../crates/samueldb-registry/src/negotiation.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-registry/src/registry.rs`](../../crates/samueldb-registry/src/registry.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-security/src/audit.rs`](../../crates/samueldb-security/src/audit.contract.md#dependency-and-authority-boundary-r129)
- [`crates/samueldb-security/src/authorization.rs`](../../crates/samueldb-security/src/authorization.contract.md#dependency-and-authority-boundary-r129)

## Test-only dependency boundaries
- [`tests/integration/exact_units_and_comparison.rs`](../../tests/integration/exact_units_and_comparison.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/federation.rs`](../../tests/integration/federation.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/idempotency_and_delivery_receipts.rs`](../../tests/integration/idempotency_and_delivery_receipts.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/kv_cas_and_pinned_range.rs`](../../tests/integration/kv_cas_and_pinned_range.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/multimodal_qualification.rs`](../../tests/integration/multimodal_qualification.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/protected_media_and_replica_evidence.rs`](../../tests/integration/protected_media_and_replica_evidence.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/repartitioning_maintenance_and_signals.rs`](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md#dependency-and-authority-boundary-r129)
- [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#dependency-and-authority-boundary-r129)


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
| Interfaces | L163: Policy, deployment, and interfaces | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L163: Policy, deployment, and interfaces | Review section |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L191: Test-only dependency boundaries | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L121: Planners, metadata and indexes | Review section |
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
