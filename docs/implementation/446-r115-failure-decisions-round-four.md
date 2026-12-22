---
document_id: "SDB-DOC-5BF8AF09D9F4AD6D83B7"
title: "SamuelDB · Failure decisions, fourth wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/446-r115-failure-decisions-round-four"
contract_level: 3
design_path: "docs/implementation/446-r115-failure-decisions-round-four.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "5e8d4721dfa628b74ee1ed7a73a7c61bb2144b6ef4998470b731b529eb964364"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5010da6b82ddc1015fd3103c52b48c12c44dd68a99db390a999c0d7122bbcd91"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Failure decisions, fourth wave

**Revision 115 · design only.** Adds failure, cleanup and retry decisions to 176 different companions. Together with [Revision 112](443-r112-complete-build-handoffs-and-failure-decisions.md) [Revision 113](444-r113-failure-decisions-round-two.md), and [Revision 114](445-r114-failure-decisions-round-three.md), 543 active files have dedicated failure-decision notes. All 669 active files retain scenario roles, build handoffs and sign-off criteria. No type IDs, status enums, profile boundaries or runtime semantics are added by this addendum. All runtime checks remain **NotRun**.

## Decide from evidence

| Observed boundary | Safe next action |
|---|---|
| Qualified proof and exact matching predecessor | Continue to the owning commit/publication gate; this proof alone only covers the stated dimension. |
| Scope or policy stale before effect | Refuse and release private resources for this attempt; reacquire current evidence before a fresh admission. |
| A partly sent request or reply lost | Preserve original scope and identity. Distinguish received, applied and independently acknowledged, then re-enter the proper resolution boundary. |
| A copied or staged effect with missing required custody | Leave it private and preserve current authoritative root. Stage review or an old/foreign successful proof cannot promote it. |
| Original protected progress proved | Continue only from the exact authorized checkpoint or receipt; replay or resolution must not create another effect. |

These are review distinctions over existing owner contracts, not a new retry wrapper. For each restart or retry identify the actual authority, exact operation/scope and prior known-or-unknown state. Old delivery or health evidence may be used for diagnosis but cannot supply fresh transactional, topology or disclosure proof. See the [complete handoff index](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs) and [all-file sign-off index](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links). P099 and P100 remain open.

## Remaining dedicated failure decisions

| Area | Files |
|---|---:|
| `samueldb-model` | 29 |
| `tests` | 21 |
| `samueldb-query` | 18 |
| `samueldb-security` | 10 |
| `samueldb-migration` | 9 |
| `samueldb-ingestion` | 6 |
| `samueldb-registry` | 6 |
| `samueldb-observability` | 4 |
| `samueldb-server` | 4 |
| `samueldb-sync` | 4 |
| `samueldb-cluster` | 3 |
| `samueldb-governance` | 3 |
| `samueldb-protocol` | 2 |
| `samueldb-adaptive` | 1 |
| `samueldb-distributed` | 1 |
| `samueldb-index-api` | 1 |
| `samueldb-mvcc` | 1 |
| `samueldb-replication` | 1 |
| `samueldb-resource` | 1 |
| `samueldb-transaction` | 1 |

**Total remaining: 126.**

## Transactions, scopes, and resumable work
- [`crates/samueldb-cdc/src/change_feed.rs`](../../crates/samueldb-cdc/src/change_feed.contract.md#failure-decisions-r115)
- [`crates/samueldb-cdc/src/change_record.rs`](../../crates/samueldb-cdc/src/change_record.contract.md#failure-decisions-r115)
- [`crates/samueldb-cdc/src/checkpoint_format.rs`](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#failure-decisions-r115)
- [`crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#failure-decisions-r115)
- [`crates/samueldb-cdc/src/lib.rs`](../../crates/samueldb-cdc/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md#failure-decisions-r115)
- [`crates/samueldb-cluster/src/health.rs`](../../crates/samueldb-cluster/src/health.contract.md#failure-decisions-r115)
- [`crates/samueldb-cluster/src/membership.rs`](../../crates/samueldb-cluster/src/membership.contract.md#failure-decisions-r115)
- [`crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md#failure-decisions-r115)
- [`crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#failure-decisions-r115)
- [`crates/samueldb-distributed/src/consensus.rs`](../../crates/samueldb-distributed/src/consensus.contract.md#failure-decisions-r115)
- [`crates/samueldb-distributed/src/query.rs`](../../crates/samueldb-distributed/src/query.contract.md#failure-decisions-r115)
- [`crates/samueldb-distributed/src/rebalance.rs`](../../crates/samueldb-distributed/src/rebalance.contract.md#failure-decisions-r115)
- [`crates/samueldb-distributed/src/shard.rs`](../../crates/samueldb-distributed/src/shard.contract.md#failure-decisions-r115)
- [`crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#failure-decisions-r115)
- [`crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#failure-decisions-r115)
- [`crates/samueldb-replication/src/lib.rs`](../../crates/samueldb-replication/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-replication/src/replica.rs`](../../crates/samueldb-replication/src/replica.contract.md#failure-decisions-r115)
- [`crates/samueldb-replication/src/stream.rs`](../../crates/samueldb-replication/src/stream.contract.md#failure-decisions-r115)
- [`crates/samueldb-stream/src/lib.rs`](../../crates/samueldb-stream/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md#failure-decisions-r115)
- [`crates/samueldb-stream/src/stream.rs`](../../crates/samueldb-stream/src/stream.contract.md#failure-decisions-r115)
- [`crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#failure-decisions-r115)
- [`crates/samueldb-sync/src/offline.rs`](../../crates/samueldb-sync/src/offline.contract.md#failure-decisions-r115)

## Values, encoding, and model semantics
- [`crates/samueldb-encoding/src/lib.rs`](../../crates/samueldb-encoding/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/digital_twin.rs`](../../crates/samueldb-model/src/digital_twin.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/domain_event.rs`](../../crates/samueldb-model/src/domain_event.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/event/event_metadata.rs`](../../crates/samueldb-model/src/event/event_metadata.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/media/revision.rs`](../../crates/samueldb-model/src/media/revision.contract.md#failure-decisions-r115)
- [`crates/samueldb-model/src/model.rs`](../../crates/samueldb-model/src/model.contract.md#failure-decisions-r115)
- [`crates/samueldb-numeric/src/bigdecimal.rs`](../../crates/samueldb-numeric/src/bigdecimal.contract.md#failure-decisions-r115)
- [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#failure-decisions-r115)
- [`crates/samueldb-numeric/src/complex.rs`](../../crates/samueldb-numeric/src/complex.contract.md#failure-decisions-r115)
- [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#failure-decisions-r115)
- [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#failure-decisions-r115)
- [`crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#failure-decisions-r115)
- [`crates/samueldb-types/src/composite.rs`](../../crates/samueldb-types/src/composite.contract.md#failure-decisions-r115)
- [`crates/samueldb-types/src/lib.rs`](../../crates/samueldb-types/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#failure-decisions-r115)

## Storage, WAL, backup and recovery
- [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-btree/src/node.rs`](../../crates/samueldb-storage-btree/src/node.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-btree/src/page.rs`](../../crates/samueldb-storage-btree/src/page.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-columnar/src/engine.rs`](../../crates/samueldb-storage-columnar/src/engine.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-lsm/src/lib.rs`](../../crates/samueldb-storage-lsm/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-memory/src/lib.rs`](../../crates/samueldb-storage-memory/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-memory/src/snapshot.rs`](../../crates/samueldb-storage-memory/src/snapshot.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-memory/src/store.rs`](../../crates/samueldb-storage-memory/src/store.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-native/src/page.rs`](../../crates/samueldb-storage-native/src/page.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#failure-decisions-r115)
- [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#failure-decisions-r115)
- [`crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#failure-decisions-r115)

## Binding and query execution
- [`crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md#failure-decisions-r115)
- [`crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#failure-decisions-r115)
- [`crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md#failure-decisions-r115)
- [`crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md#failure-decisions-r115)
- [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#failure-decisions-r115)
- [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#failure-decisions-r115)
- [`crates/samueldb-catalog/src/lib.rs`](../../crates/samueldb-catalog/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#failure-decisions-r115)
- [`crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#failure-decisions-r115)
- [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#failure-decisions-r115)
- [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#failure-decisions-r115)
- [`crates/samueldb-index-api/src/lib.rs`](../../crates/samueldb-index-api/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-index-inverted/src/lib.rs`](../../crates/samueldb-index-inverted/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-query/src/execution/exact_nearest.rs`](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#failure-decisions-r115)
- [`crates/samueldb-query/src/execution/executor.rs`](../../crates/samueldb-query/src/execution/executor.contract.md#failure-decisions-r115)
- [`crates/samueldb-query/src/execution/mod.rs`](../../crates/samueldb-query/src/execution/mod.contract.md#failure-decisions-r115)
- [`crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#failure-decisions-r115)
- [`crates/samueldb-query/src/expression.rs`](../../crates/samueldb-query/src/expression.contract.md#failure-decisions-r115)
- [`crates/samueldb-query/src/profile.rs`](../../crates/samueldb-query/src/profile.contract.md#failure-decisions-r115)
- [`crates/samueldb-query/src/reproducibility.rs`](../../crates/samueldb-query/src/reproducibility.contract.md#failure-decisions-r115)
- [`crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#failure-decisions-r115)
- [`crates/samueldb-schema/src/evolution.rs`](../../crates/samueldb-schema/src/evolution.contract.md#failure-decisions-r115)
- [`crates/samueldb-schema/src/lib.rs`](../../crates/samueldb-schema/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-schema/src/schema.rs`](../../crates/samueldb-schema/src/schema.contract.md#failure-decisions-r115)
- [`crates/samueldb-schema/src/schema_id.rs`](../../crates/samueldb-schema/src/schema_id.contract.md#failure-decisions-r115)

## Platform, composition and core admission
- [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-composition/src/ports/mod.rs`](../../crates/samueldb-composition/src/ports/mod.contract.md#failure-decisions-r115)
- [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#failure-decisions-r115)
- [`crates/samueldb-composition/src/profile/mod.rs`](../../crates/samueldb-composition/src/profile/mod.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/prelude.rs`](../../crates/samueldb-core/src/prelude.contract.md#failure-decisions-r115)
- [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/filesystem.rs`](../../crates/samueldb-platform/src/filesystem.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/lib.rs`](../../crates/samueldb-platform/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/memory.rs`](../../crates/samueldb-platform/src/memory.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/memory_provider.rs`](../../crates/samueldb-platform/src/memory_provider.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/platform.rs`](../../crates/samueldb-platform/src/platform.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/processor.rs`](../../crates/samueldb-platform/src/processor.contract.md#failure-decisions-r115)
- [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#failure-decisions-r115)

## Operational and security boundaries
- [`crates/samueldb-cli/src/commands/diagnostics.rs`](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#failure-decisions-r115)
- [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#failure-decisions-r115)
- [`crates/samueldb-cli/src/lib.rs`](../../crates/samueldb-cli/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#failure-decisions-r115)
- [`crates/samueldb-client/src/error.rs`](../../crates/samueldb-client/src/error.contract.md#failure-decisions-r115)
- [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-config/src/config.rs`](../../crates/samueldb-config/src/config.contract.md#failure-decisions-r115)
- [`crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#failure-decisions-r115)
- [`crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-error/src/diagnostic.rs`](../../crates/samueldb-error/src/diagnostic.contract.md#failure-decisions-r115)
- [`crates/samueldb-error/src/error_category.rs`](../../crates/samueldb-error/src/error_category.contract.md#failure-decisions-r115)
- [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#failure-decisions-r115)
- [`crates/samueldb-error/src/error_context.rs`](../../crates/samueldb-error/src/error_context.contract.md#failure-decisions-r115)
- [`crates/samueldb-error/src/lib.rs`](../../crates/samueldb-error/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#failure-decisions-r115)
- [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#failure-decisions-r115)
- [`crates/samueldb-extension-api/src/extension.rs`](../../crates/samueldb-extension-api/src/extension.contract.md#failure-decisions-r115)
- [`crates/samueldb-extension-api/src/lib.rs`](../../crates/samueldb-extension-api/src/lib.contract.md#failure-decisions-r115)
- [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#failure-decisions-r115)
- [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#failure-decisions-r115)
- [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#failure-decisions-r115)
- [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#failure-decisions-r115)
- [`crates/samueldb-protocol/src/version.rs`](../../crates/samueldb-protocol/src/version.contract.md#failure-decisions-r115)
- [`crates/samueldb-security/src/policy.rs`](../../crates/samueldb-security/src/policy.contract.md#failure-decisions-r115)
- [`crates/samueldb-server/src/shutdown.rs`](../../crates/samueldb-server/src/shutdown.contract.md#failure-decisions-r115)

## Evidence and harness outcomes
- [`tests/integration/distributed_faults.rs`](../../tests/integration/distributed_faults.contract.md#failure-decisions-r115)
- [`tests/integration/document_graph_authority.rs`](../../tests/integration/document_graph_authority.contract.md#failure-decisions-r115)
- [`tests/integration/exact_intervals_and_units.rs`](../../tests/integration/exact_intervals_and_units.contract.md#failure-decisions-r115)
- [`tests/integration/exact_units_and_comparison.rs`](../../tests/integration/exact_units_and_comparison.contract.md#failure-decisions-r115)
- [`tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md#failure-decisions-r115)
- [`tests/integration/federation.rs`](../../tests/integration/federation.contract.md#failure-decisions-r115)
- [`tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md#failure-decisions-r115)
- [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#failure-decisions-r115)
- [`tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#failure-decisions-r115)
- [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#failure-decisions-r115)
- [`tests/integration/idempotency_and_delivery_receipts.rs`](../../tests/integration/idempotency_and_delivery_receipts.contract.md#failure-decisions-r115)
- [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#failure-decisions-r115)
- [`tests/integration/kv_cas_and_pinned_range.rs`](../../tests/integration/kv_cas_and_pinned_range.contract.md#failure-decisions-r115)
- [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#failure-decisions-r115)
- [`tests/integration/media_search.rs`](../../tests/integration/media_search.contract.md#failure-decisions-r115)
- [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#failure-decisions-r115)
- [`tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#failure-decisions-r115)
- [`tests/integration/multimodal_qualification.rs`](../../tests/integration/multimodal_qualification.contract.md#failure-decisions-r115)
- [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#failure-decisions-r115)
- [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#failure-decisions-r115)
- [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#failure-decisions-r115)
- [`tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md#failure-decisions-r115)
- [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#failure-decisions-r115)
- [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#failure-decisions-r115)
- [`tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md#failure-decisions-r115)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L44: Transactions, scopes, and resumable work | Review section |
| Ownership | L15: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L180: Operational and security boundaries | Review section |
| Integration | L15: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L180: Operational and security boundaries | Review section |
| Errors | L1: SamuelDB · Failure decisions, fourth wave | Review section |
| Recovery | L1: SamuelDB · Failure decisions, fourth wave | Review section |
| Serialization | L70: Values, encoding, and model semantics | Review section |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L5: Decide from evidence | Review section |
| Testing | L5: Decide from evidence | Review section |
| Acceptance criteria | L5: Decide from evidence | Review section |
| Traceability | L15: literal candidate | Review context |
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
| Failure/recovery | L18–44, Remaining dedicated failure decisions; L22: &#124; `samueldb-model` &#124; 29 &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
