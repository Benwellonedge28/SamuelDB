---
document_id: "SDB-DOC-DF4413224E5CA9905402"
title: "SamuelDB · Module prerequisites and build handoffs, round three"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three"
contract_level: 3
design_path: "docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "c73df1f03304ced3ea0b045aea493fae695cbcd04a4d3110327e67b095918952"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "51b42a78443224333e85b5cf401ca95d3e91e86fcf14f045abe7ac43bb9682ac"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Module prerequisites and build handoffs, round three

**Revision 110 · design only.** Adds inbound ownership, ordering and downstream handoffs to 164 companion contracts without overlap with [Revision 108](439-r108-module-prerequisites-and-build-handoffs.md) or [Revision 109](440-r109-module-prerequisites-and-build-handoffs-round-two.md); 459 files now have these additional instructions. This is distinct from the [complete scenario and sign-off register](438-r107-complete-signoff-evidence-register.md), whose 669 entries remain valid. No APIs, feature switches, format bytes or workspace dependencies are changed.

## Build in dependency order

Use the [first implementation handoff](416-r085-first-implementation-handoff.md) for controlling stages and the [Safe Rust policy](52-safe-rust-and-contract-governance.md) for target admission. The arrows below show evidence/ownership flow, not new static crate dependencies. The operational direction is supplied by existing injected interfaces, so a consumer never imports a concrete adapter to construct its own authority.

| Slice | Order of handoff | Stop before |
|---|---|---|
| Host admission | Qualify target identity and actual provider capabilities → meet explicit profile requirements → scope ports → pass only matched immutable decision to composition. | Adopting unsupported providers or domain-dependent defaults; a health signal never creates durable proof. |
| Storage and recovery | Establish exact media scope → check persisted lineage and comparable physical/logical progress separately → stage privately → offer verified candidate to the original authority. | Treating raw bytes, an abort terminal, archive verification or an unproven replacement as authority to install a writable root. |
| Snapshot/retention | Hold coherent root under a qualified current scope → account for all owners of pins → recheck prior to reclaim. | Freeing data because one reader closed while another authority still retains it. |
| Asynchronous delivery | Bind scope, authorized retained cut and bounded credit → offer actual frame → prove eligible application ACK before monotone progress. | Inferring acknowledgment from a send callback, reusing stale session scope, or merging transport and durable decision proof. |
| Runtime evidence | Exact allowed harness path → exercise the actual owner boundary → capture qualified independent effect, resources and public outcome. | Turning unexercised hooks or failed observability into Pass. |

When a module is missing an upstream authority, keep it private or unsupported until that authority exists. Do not implement an empty convenience adapter that returns an apparently qualified result, and do not promote staging or verification into publication authority. All runtime checks remain **NotRun**. Review of the pinned master clauses (P099) and final design acceptance (P100) remain open.

## Remaining handoff addenda by owner

Counts describe documentation only. Every active file already has scenario and sign-off evidence criteria.

| Area | Remaining |
|---|---:|
| `samueldb-model` | 36 |
| `tests` | 34 |
| `samueldb-query` | 25 |
| `samueldb-security` | 10 |
| `samueldb-migration` | 8 |
| `samueldb-cluster` | 7 |
| `samueldb-error` | 7 |
| `samueldb-observability` | 6 |
| `samueldb-adaptive` | 5 |
| `samueldb-distributed` | 5 |
| `samueldb-registry` | 5 |
| `samueldb-governance` | 4 |
| `samueldb-numeric` | 4 |
| `samueldb-resource` | 4 |
| `samueldb-server` | 4 |
| `samueldb-cdc` | 3 |
| `samueldb-replication` | 3 |
| `samueldb-storage-api` | 3 |
| `samueldb-storage-btree` | 3 |
| `samueldb-storage-columnar` | 3 |
| `samueldb-sync` | 3 |
| `samueldb-transaction` | 3 |
| `samueldb-backup` | 2 |
| `samueldb-cli` | 2 |
| `samueldb-client` | 2 |
| `samueldb-extension-api` | 2 |
| `samueldb-protocol` | 2 |
| `samueldb-storage-lsm` | 2 |
| `samueldb-storage-native` | 2 |
| `samueldb-stream` | 2 |
| `samueldb-types` | 2 |
| `samueldb-catalog` | 1 |
| `samueldb-ingestion` | 1 |
| `samueldb-mvcc` | 1 |
| `samueldb-recovery` | 1 |
| `samueldb-schema` | 1 |
| `samueldb-storage-memory` | 1 |
| `samueldb-wal` | 1 |

**Total remaining: 210.**

## Composition, ownership and native concurrency
- [`crates/samueldb-cdc/src/change_feed.rs`](../../crates/samueldb-cdc/src/change_feed.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-ingestion/src/import.rs`](../../crates/samueldb-ingestion/src/import.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-mvcc/src/conflict.rs`](../../crates/samueldb-mvcc/src/conflict.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-stream/src/restart_resume.rs`](../../crates/samueldb-stream/src/restart_resume.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-sync/src/checkpoint.rs`](../../crates/samueldb-sync/src/checkpoint.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-sync/src/offline.rs`](../../crates/samueldb-sync/src/offline.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md#build-prerequisites-and-handoff-r110)

## Canonical values and model adapters
- [`crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-encoding/src/lib.rs`](../../crates/samueldb-encoding/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/event/event.rs`](../../crates/samueldb-model/src/event/event.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/event/event_metadata.rs`](../../crates/samueldb-model/src/event/event_metadata.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/media/extraction_result.rs`](../../crates/samueldb-model/src/media/extraction_result.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/temporal_relationship.rs`](../../crates/samueldb-model/src/temporal_relationship.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-numeric/src/bigfloat.rs`](../../crates/samueldb-numeric/src/bigfloat.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-numeric/src/interval.rs`](../../crates/samueldb-numeric/src/interval.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-types/src/reference.rs`](../../crates/samueldb-types/src/reference.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-types/src/type_version.rs`](../../crates/samueldb-types/src/type_version.contract.md#build-prerequisites-and-handoff-r110)

## Storage, WAL and recovery
- [`crates/samueldb-archive-format/src/ap1/mod.rs`](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-archive-format/src/error.rs`](../../crates/samueldb-archive-format/src/error.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-archive-format/src/lib.rs`](../../crates/samueldb-archive-format/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-backup/src/distributed_cut.rs`](../../crates/samueldb-backup/src/distributed_cut.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-backup/src/point_in_time.rs`](../../crates/samueldb-backup/src/point_in_time.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-backup/src/protected_cut.rs`](../../crates/samueldb-backup/src/protected_cut.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-checkpoint/src/checkpoint.rs`](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-recovery/src/lib.rs`](../../crates/samueldb-recovery/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-recovery/src/scrub.rs`](../../crates/samueldb-recovery/src/scrub.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-recovery/src/undo.rs`](../../crates/samueldb-recovery/src/undo.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-storage-lsm/src/manifest.rs`](../../crates/samueldb-storage-lsm/src/manifest.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#build-prerequisites-and-handoff-r110)

## Query binding and execution
- [`crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-catalog/src/validation.rs`](../../crates/samueldb-catalog/src/validation.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-catalog/src/version.rs`](../../crates/samueldb-catalog/src/version.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-index-api/src/lib.rs`](../../crates/samueldb-index-api/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-index-btree/src/lib.rs`](../../crates/samueldb-index-btree/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-index-hash/src/lib.rs`](../../crates/samueldb-index-hash/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-index-inverted/src/lib.rs`](../../crates/samueldb-index-inverted/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-index-spatial/src/lib.rs`](../../crates/samueldb-index-spatial/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-index-vector/src/lib.rs`](../../crates/samueldb-index-vector/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-query/src/execution/exact_nearest.rs`](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-query/src/execution/subscription_filter.rs`](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-query/src/execution/tensor_slice.rs`](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-query/src/execution/time_buckets.rs`](../../crates/samueldb-query/src/execution/time_buckets.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-query/src/explain.rs`](../../crates/samueldb-query/src/explain.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-schema/src/evolution.rs`](../../crates/samueldb-schema/src/evolution.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-schema/src/schema.rs`](../../crates/samueldb-schema/src/schema.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-schema/src/schema_id.rs`](../../crates/samueldb-schema/src/schema_id.contract.md#build-prerequisites-and-handoff-r110)

## Host, ports and core façades
- [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-composition/src/ports/mod.rs`](../../crates/samueldb-composition/src/ports/mod.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-composition/src/profile/mod.rs`](../../crates/samueldb-composition/src/profile/mod.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-core/src/prelude.rs`](../../crates/samueldb-core/src/prelude.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-platform/src/filesystem.rs`](../../crates/samueldb-platform/src/filesystem.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-platform/src/lib.rs`](../../crates/samueldb-platform/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-platform/src/memory.rs`](../../crates/samueldb-platform/src/memory.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-platform/src/memory_provider.rs`](../../crates/samueldb-platform/src/memory_provider.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-platform/src/platform.rs`](../../crates/samueldb-platform/src/platform.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-platform/src/processor.rs`](../../crates/samueldb-platform/src/processor.contract.md#build-prerequisites-and-handoff-r110)

## Security and delivery surfaces
- [`apps/samueldb-admin/src/main.rs`](../../apps/samueldb-admin/src/main.contract.md#build-prerequisites-and-handoff-r110)
- [`apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#build-prerequisites-and-handoff-r110)
- [`apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-cli/src/commands/cluster.rs`](../../crates/samueldb-cli/src/commands/cluster.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-cli/src/commands/diagnostics.rs`](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-client/src/foreign_source.rs`](../../crates/samueldb-client/src/foreign_source.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-extension-api/src/extension.rs`](../../crates/samueldb-extension-api/src/extension.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-governance/src/private_releases.rs`](../../crates/samueldb-governance/src/private_releases.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-governance/src/quality.rs`](../../crates/samueldb-governance/src/quality.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-protocol/src/message.rs`](../../crates/samueldb-protocol/src/message.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-protocol/src/version.rs`](../../crates/samueldb-protocol/src/version.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-registry/src/registry.rs`](../../crates/samueldb-registry/src/registry.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-security/src/share_grant.rs`](../../crates/samueldb-security/src/share_grant.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-server/src/session_manager.rs`](../../crates/samueldb-server/src/session_manager.contract.md#build-prerequisites-and-handoff-r110)

## Build and verification fixtures
- [`crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#build-prerequisites-and-handoff-r110)
- [`crates/samueldb-testkit/src/property.rs`](../../crates/samueldb-testkit/src/property.contract.md#build-prerequisites-and-handoff-r110)
- [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#build-prerequisites-and-handoff-r110)
- [`examples/distributed/src/main.rs`](../../examples/distributed/src/main.contract.md#build-prerequisites-and-handoff-r110)
- [`examples/document/src/main.rs`](../../examples/document/src/main.contract.md#build-prerequisites-and-handoff-r110)
- [`examples/graph/src/main.rs`](../../examples/graph/src/main.contract.md#build-prerequisites-and-handoff-r110)
- [`examples/relational/src/main.rs`](../../examples/relational/src/main.contract.md#build-prerequisites-and-handoff-r110)
- [`examples/transactions/src/main.rs`](../../examples/transactions/src/main.contract.md#build-prerequisites-and-handoff-r110)
- [`fuzz/fuzz_targets/numeric_parse.rs`](../../fuzz/fuzz_targets/numeric_parse.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/fault/replica_failure.rs`](../../tests/fault/replica_failure.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/fault/serializable_predicate_fences.rs`](../../tests/fault/serializable_predicate_fences.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#build-prerequisites-and-handoff-r110)
- [`tests/integration/exact_intervals_and_units.rs`](../../tests/integration/exact_intervals_and_units.contract.md#build-prerequisites-and-handoff-r110)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L66: Composition, ownership and native concurrency | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L1: SamuelDB · Module prerequisites and build handoffs, round three | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: SamuelDB · Module prerequisites and build handoffs, round three | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · Module prerequisites and build handoffs, round three | Review section |
| Concurrency | L66: Composition, ownership and native concurrency | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L194: Security and delivery surfaces | Review section |
| Errors | L17: literal candidate | Review context |
| Recovery | L118: Storage, WAL and recovery | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L218: Build and verification fixtures | Review section |
| Acceptance criteria | L17: literal candidate | Review context |
| Traceability | L7: literal candidate | Review context |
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
