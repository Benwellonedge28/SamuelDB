---
document_id: "SDB-DOC-7DF3EDDAAEA353CBC72B"
title: "SamuelDB · Implementation acceptance evidence, round two"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/426-r095-implementation-acceptance-evidence-round-two"
contract_level: 3
design_path: "docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "0ca469290bd8eacc797f3f2510f68188aea40b60c94d5ac8c62d5c2048a0c53e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b0b01157a554fa1dbb2589161af2dba08345cbee660abdc87d536b9e9776bd93"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Implementation acceptance evidence, round two

**Revision 095 · design only.** Adds 159 deterministic acceptance cards to existing companions, disjoint from the [151 cards in R094](425-r094-implementation-acceptance-cards.md). Combined coverage is 310 distinct files. **All new cards are NotRun.** Check semantics against controlling profiles and the [existing implementation handoff](419-r088-complete-file-implementation-handoff.md); this revision changes no formats, source paths, capabilities or master audit dispositions.

## Evidence to compare at the boundary

| Boundary | Positive proof to retain | Refusal or incomplete control |
|---|---|---|
| Platform and role admission | Exact target/build fingerprint, approved provider/configuration edition, scoped role and current owner generation. | Capability advertisement or readable mount without qualifying evidence is not writable readiness; no provider effects after pre-admission refusal. |
| Exact values and typed descriptors | Independent exact arithmetic and canonical byte oracle, correct scoped type, complete granted result and correct resource owner. | A valid prefix, same display name, altered coordinate role or insufficient grant cannot yield accepted approximation or partial value. |
| Storage activation, WAL and receipts | Selected root/member identities, applicable durable terminal evidence, actual applied proof and original operation identity observed separately. | Readable bytes, a duplicate transport ACK or equal visible row count do not fill missing authoritative evidence. Preserve original resolution scope under ambiguity. |
| Binding and execution completion | Exact ordered plan roles, policy/version/cut evidence, required producer or partition closure and final publication authorization. | Missing required fragment or stale derived index cannot be concealed by LIMIT, deduplication, retreat to a newer cut, or a weaker profile. |
| Backup, schema movement and reconnect | Required original scope, continuation authenticity, retained dependencies, verified ordered coverage, exact owner and approval. | Borrowed eligibility or compatible-looking representation alone cannot advance cutoff, erase provisional state, open a writer, or infer source erasure. |
| Cleanup and late responses | Named effect decision versus client delivery, precise current resource owner, release confirmation and remaining protective dependencies. | Cancel before/after irreversible effect must differ. Unknown release cannot refund pinned capacity; timeout proves neither commit nor abort. |

## Required observation record

Use the [first acceptance round's verdict vocabulary](425-r094-implementation-acceptance-cards.md#evidence-record-and-verdicts): **Pass**, **Fail**, **Incomplete**, **Unsupported**, and **NotRun**. Attach the independent oracle and exact expected/observed results, identity and generation, resource changes under owning role, and actual reached fault or comparison point. Do not count a mathematically verified design example as a database test or a passing lifecycle report as qualification for all deployments.

Where a positive run and its negative twin differ only by one scope, authorization, retention, claim or generation, keep the remaining inputs unchanged. Log both with scoped sanitized evidence and distinguish source independence from the consumed result. The [Safe Rust policy](52-safe-rust-and-contract-governance.md) and [design completion matrix](163-design-completion-matrix.md) still control final readiness; P099/P100 and runtime qualification remain open.

## Card register

### root

Authority, local lifecycle and cross-system decisions.

- [R095-ROOT-01 · `crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#implementation-acceptance-r095-root-01)
- [R095-ROOT-02 · `crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#implementation-acceptance-r095-root-02)
- [R095-ROOT-03 · `crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#implementation-acceptance-r095-root-03)
- [R095-ROOT-04 · `crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#implementation-acceptance-r095-root-04)
- [R095-ROOT-05 · `crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#implementation-acceptance-r095-root-05)
- [R095-ROOT-06 · `crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#implementation-acceptance-r095-root-06)
- [R095-ROOT-07 · `crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#implementation-acceptance-r095-root-07)
- [R095-ROOT-08 · `crates/samueldb-platform/src/memory_provider.rs`](../../crates/samueldb-platform/src/memory_provider.contract.md#implementation-acceptance-r095-root-08)
- [R095-ROOT-09 · `crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#implementation-acceptance-r095-root-09)
- [R095-ROOT-10 · `crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#implementation-acceptance-r095-root-10)
- [R095-ROOT-11 · `crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md#implementation-acceptance-r095-root-11)
- [R095-ROOT-12 · `crates/samueldb-transaction/src/state.rs`](../../crates/samueldb-transaction/src/state.contract.md#implementation-acceptance-r095-root-12)
- [R095-ROOT-13 · `crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md#implementation-acceptance-r095-root-13)
- [R095-ROOT-14 · `crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#implementation-acceptance-r095-root-14)
- [R095-ROOT-15 · `crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#implementation-acceptance-r095-root-15)
- [R095-ROOT-16 · `crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#implementation-acceptance-r095-root-16)
- [R095-ROOT-17 · `crates/samueldb-distributed/src/routing.rs`](../../crates/samueldb-distributed/src/routing.contract.md#implementation-acceptance-r095-root-17)
- [R095-ROOT-18 · `crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#implementation-acceptance-r095-root-18)
- [R095-ROOT-19 · `crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#implementation-acceptance-r095-root-19)
- [R095-ROOT-20 · `crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#implementation-acceptance-r095-root-20)
- [R095-ROOT-21 · `crates/samueldb-cdc/src/checkpoint_format.rs`](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#implementation-acceptance-r095-root-21)
- [R095-ROOT-22 · `crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#implementation-acceptance-r095-root-22)
- [R095-ROOT-23 · `crates/samueldb-sync/src/checkpoint.rs`](../../crates/samueldb-sync/src/checkpoint.contract.md#implementation-acceptance-r095-root-23)
- [R095-ROOT-24 · `crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#implementation-acceptance-r095-root-24)
- [R095-ROOT-25 · `crates/samueldb-migration/src/executor.rs`](../../crates/samueldb-migration/src/executor.contract.md#implementation-acceptance-r095-root-25)
- [R095-ROOT-26 · `crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md#implementation-acceptance-r095-root-26)
- [R095-ROOT-27 · `crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#implementation-acceptance-r095-root-27)

### model

Exact value, canonical encoding and data model checks.

- [R095-MODEL-01 · `crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#implementation-acceptance-r095-model-01)
- [R095-MODEL-02 · `crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#implementation-acceptance-r095-model-02)
- [R095-MODEL-03 · `crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#implementation-acceptance-r095-model-03)
- [R095-MODEL-04 · `crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#implementation-acceptance-r095-model-04)
- [R095-MODEL-05 · `crates/samueldb-numeric/src/digit_count.rs`](../../crates/samueldb-numeric/src/digit_count.contract.md#implementation-acceptance-r095-model-05)
- [R095-MODEL-06 · `crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#implementation-acceptance-r095-model-06)
- [R095-MODEL-07 · `crates/samueldb-encoding/src/canonical.rs`](../../crates/samueldb-encoding/src/canonical.contract.md#implementation-acceptance-r095-model-07)
- [R095-MODEL-08 · `crates/samueldb-encoding/src/checksum.rs`](../../crates/samueldb-encoding/src/checksum.contract.md#implementation-acceptance-r095-model-08)
- [R095-MODEL-09 · `crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#implementation-acceptance-r095-model-09)
- [R095-MODEL-10 · `crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#implementation-acceptance-r095-model-10)
- [R095-MODEL-11 · `crates/samueldb-types/src/extension.rs`](../../crates/samueldb-types/src/extension.contract.md#implementation-acceptance-r095-model-11)
- [R095-MODEL-12 · `crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#implementation-acceptance-r095-model-12)
- [R095-MODEL-13 · `crates/samueldb-types/src/reference.rs`](../../crates/samueldb-types/src/reference.contract.md#implementation-acceptance-r095-model-13)
- [R095-MODEL-14 · `crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#implementation-acceptance-r095-model-14)
- [R095-MODEL-15 · `crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#implementation-acceptance-r095-model-15)
- [R095-MODEL-16 · `crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#implementation-acceptance-r095-model-16)
- [R095-MODEL-17 · `crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#implementation-acceptance-r095-model-17)
- [R095-MODEL-18 · `crates/samueldb-model/src/spatial/geometry.rs`](../../crates/samueldb-model/src/spatial/geometry.contract.md#implementation-acceptance-r095-model-18)
- [R095-MODEL-19 · `crates/samueldb-model/src/spatial/topology.rs`](../../crates/samueldb-model/src/spatial/topology.contract.md#implementation-acceptance-r095-model-19)
- [R095-MODEL-20 · `crates/samueldb-model/src/temporal_relationship.rs`](../../crates/samueldb-model/src/temporal_relationship.contract.md#implementation-acceptance-r095-model-20)
- [R095-MODEL-21 · `crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#implementation-acceptance-r095-model-21)
- [R095-MODEL-22 · `crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#implementation-acceptance-r095-model-22)
- [R095-MODEL-23 · `crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#implementation-acceptance-r095-model-23)
- [R095-MODEL-24 · `crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#implementation-acceptance-r095-model-24)
- [R095-MODEL-25 · `crates/samueldb-model/src/media/extraction_result.rs`](../../crates/samueldb-model/src/media/extraction_result.contract.md#implementation-acceptance-r095-model-25)
- [R095-MODEL-26 · `crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#implementation-acceptance-r095-model-26)
- [R095-MODEL-27 · `crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#implementation-acceptance-r095-model-27)
- [R095-MODEL-28 · `crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#implementation-acceptance-r095-model-28)
- [R095-MODEL-29 · `crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#implementation-acceptance-r095-model-29)

### storage

Storage, recovery and backup evidence.

- [R095-STORAGE-01 · `crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#implementation-acceptance-r095-storage-01)
- [R095-STORAGE-02 · `crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#implementation-acceptance-r095-storage-02)
- [R095-STORAGE-03 · `crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#implementation-acceptance-r095-storage-03)
- [R095-STORAGE-04 · `crates/samueldb-storage-api/src/error.rs`](../../crates/samueldb-storage-api/src/error.contract.md#implementation-acceptance-r095-storage-04)
- [R095-STORAGE-05 · `crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#implementation-acceptance-r095-storage-05)
- [R095-STORAGE-06 · `crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#implementation-acceptance-r095-storage-06)
- [R095-STORAGE-07 · `crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#implementation-acceptance-r095-storage-07)
- [R095-STORAGE-08 · `crates/samueldb-storage-memory/src/snapshot.rs`](../../crates/samueldb-storage-memory/src/snapshot.contract.md#implementation-acceptance-r095-storage-08)
- [R095-STORAGE-09 · `crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#implementation-acceptance-r095-storage-09)
- [R095-STORAGE-10 · `crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#implementation-acceptance-r095-storage-10)
- [R095-STORAGE-11 · `crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md#implementation-acceptance-r095-storage-11)
- [R095-STORAGE-12 · `crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#implementation-acceptance-r095-storage-12)
- [R095-STORAGE-13 · `crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md#implementation-acceptance-r095-storage-13)
- [R095-STORAGE-14 · `crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#implementation-acceptance-r095-storage-14)
- [R095-STORAGE-15 · `crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md#implementation-acceptance-r095-storage-15)
- [R095-STORAGE-16 · `crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#implementation-acceptance-r095-storage-16)
- [R095-STORAGE-17 · `crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#implementation-acceptance-r095-storage-17)
- [R095-STORAGE-18 · `crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#implementation-acceptance-r095-storage-18)
- [R095-STORAGE-19 · `crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#implementation-acceptance-r095-storage-19)
- [R095-STORAGE-20 · `crates/samueldb-archive-format/src/ap1/verify/mod.rs`](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#implementation-acceptance-r095-storage-20)
- [R095-STORAGE-21 · `crates/samueldb-backup/src/distributed_cut.rs`](../../crates/samueldb-backup/src/distributed_cut.contract.md#implementation-acceptance-r095-storage-21)
- [R095-STORAGE-22 · `crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md#implementation-acceptance-r095-storage-22)
- [R095-STORAGE-23 · `crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#implementation-acceptance-r095-storage-23)
- [R095-STORAGE-24 · `crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#implementation-acceptance-r095-storage-24)
- [R095-STORAGE-25 · `crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#implementation-acceptance-r095-storage-25)
- [R095-STORAGE-26 · `crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#implementation-acceptance-r095-storage-26)

### query

Binding, query execution and index eligibility.

- [R095-QUERY-01 · `crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#implementation-acceptance-r095-query-01)
- [R095-QUERY-02 · `crates/samueldb-catalog/src/version.rs`](../../crates/samueldb-catalog/src/version.contract.md#implementation-acceptance-r095-query-02)
- [R095-QUERY-03 · `crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#implementation-acceptance-r095-query-03)
- [R095-QUERY-04 · `crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#implementation-acceptance-r095-query-04)
- [R095-QUERY-05 · `crates/samueldb-schema/src/schema_id.rs`](../../crates/samueldb-schema/src/schema_id.contract.md#implementation-acceptance-r095-query-05)
- [R095-QUERY-06 · `crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#implementation-acceptance-r095-query-06)
- [R095-QUERY-07 · `crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#implementation-acceptance-r095-query-07)
- [R095-QUERY-08 · `crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md#implementation-acceptance-r095-query-08)
- [R095-QUERY-09 · `crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#implementation-acceptance-r095-query-09)
- [R095-QUERY-10 · `crates/samueldb-index-vector/src/lib.rs`](../../crates/samueldb-index-vector/src/lib.contract.md#implementation-acceptance-r095-query-10)
- [R095-QUERY-11 · `crates/samueldb-index-spatial/src/lib.rs`](../../crates/samueldb-index-spatial/src/lib.contract.md#implementation-acceptance-r095-query-11)
- [R095-QUERY-12 · `crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#implementation-acceptance-r095-query-12)
- [R095-QUERY-13 · `crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#implementation-acceptance-r095-query-13)
- [R095-QUERY-14 · `crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#implementation-acceptance-r095-query-14)
- [R095-QUERY-15 · `crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#implementation-acceptance-r095-query-15)
- [R095-QUERY-16 · `crates/samueldb-query/src/execution/document_path.rs`](../../crates/samueldb-query/src/execution/document_path.contract.md#implementation-acceptance-r095-query-16)
- [R095-QUERY-17 · `crates/samueldb-query/src/execution/spatial_join.rs`](../../crates/samueldb-query/src/execution/spatial_join.contract.md#implementation-acceptance-r095-query-17)
- [R095-QUERY-18 · `crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#implementation-acceptance-r095-query-18)
- [R095-QUERY-19 · `crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#implementation-acceptance-r095-query-19)
- [R095-QUERY-20 · `crates/samueldb-query/src/explain.rs`](../../crates/samueldb-query/src/explain.contract.md#implementation-acceptance-r095-query-20)
- [R095-QUERY-21 · `crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#implementation-acceptance-r095-query-21)
- [R095-QUERY-22 · `crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#implementation-acceptance-r095-query-22)
- [R095-QUERY-23 · `crates/languages/samueldb-language-api/src/diagnostics.rs`](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#implementation-acceptance-r095-query-23)
- [R095-QUERY-24 · `crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md#implementation-acceptance-r095-query-24)
- [R095-QUERY-25 · `crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#implementation-acceptance-r095-query-25)
- [R095-QUERY-26 · `crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md#implementation-acceptance-r095-query-26)

### ops

Operational interface and authorization controls.

- [R095-OPS-01 · `apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#implementation-acceptance-r095-ops-01)
- [R095-OPS-02 · `apps/samueldb-archive-verify/src/reader.rs`](../../apps/samueldb-archive-verify/src/reader.contract.md#implementation-acceptance-r095-ops-02)
- [R095-OPS-03 · `apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#implementation-acceptance-r095-ops-03)
- [R095-OPS-04 · `crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md#implementation-acceptance-r095-ops-04)
- [R095-OPS-05 · `crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#implementation-acceptance-r095-ops-05)
- [R095-OPS-06 · `crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#implementation-acceptance-r095-ops-06)
- [R095-OPS-07 · `crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#implementation-acceptance-r095-ops-07)
- [R095-OPS-08 · `crates/samueldb-client/src/error.rs`](../../crates/samueldb-client/src/error.contract.md#implementation-acceptance-r095-ops-08)
- [R095-OPS-09 · `crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#implementation-acceptance-r095-ops-09)
- [R095-OPS-10 · `crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#implementation-acceptance-r095-ops-10)
- [R095-OPS-11 · `crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#implementation-acceptance-r095-ops-11)
- [R095-OPS-12 · `crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#implementation-acceptance-r095-ops-12)
- [R095-OPS-13 · `crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#implementation-acceptance-r095-ops-13)
- [R095-OPS-14 · `crates/samueldb-extension-api/src/permission.rs`](../../crates/samueldb-extension-api/src/permission.contract.md#implementation-acceptance-r095-ops-14)
- [R095-OPS-15 · `crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#implementation-acceptance-r095-ops-15)
- [R095-OPS-16 · `crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#implementation-acceptance-r095-ops-16)
- [R095-OPS-17 · `crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#implementation-acceptance-r095-ops-17)
- [R095-OPS-18 · `crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#implementation-acceptance-r095-ops-18)
- [R095-OPS-19 · `crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#implementation-acceptance-r095-ops-19)
- [R095-OPS-20 · `crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#implementation-acceptance-r095-ops-20)
- [R095-OPS-21 · `crates/samueldb-registry/src/provider.rs`](../../crates/samueldb-registry/src/provider.contract.md#implementation-acceptance-r095-ops-21)
- [R095-OPS-22 · `crates/samueldb-security/src/audit.rs`](../../crates/samueldb-security/src/audit.contract.md#implementation-acceptance-r095-ops-22)
- [R095-OPS-23 · `crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#implementation-acceptance-r095-ops-23)
- [R095-OPS-24 · `crates/samueldb-security/src/key_management.rs`](../../crates/samueldb-security/src/key_management.contract.md#implementation-acceptance-r095-ops-24)

### tests

Independent deterministic fixture controls.

- [R095-TESTS-01 · `crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#implementation-acceptance-r095-tests-01)
- [R095-TESTS-02 · `crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#implementation-acceptance-r095-tests-02)
- [R095-TESTS-03 · `crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#implementation-acceptance-r095-tests-03)
- [R095-TESTS-04 · `crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#implementation-acceptance-r095-tests-04)
- [R095-TESTS-05 · `tests/compatibility/protected_bootstrap_metadata.rs`](../../tests/compatibility/protected_bootstrap_metadata.contract.md#implementation-acceptance-r095-tests-05)
- [R095-TESTS-06 · `tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#implementation-acceptance-r095-tests-06)
- [R095-TESTS-07 · `tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#implementation-acceptance-r095-tests-07)
- [R095-TESTS-08 · `tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#implementation-acceptance-r095-tests-08)
- [R095-TESTS-09 · `tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#implementation-acceptance-r095-tests-09)
- [R095-TESTS-10 · `tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#implementation-acceptance-r095-tests-10)
- [R095-TESTS-11 · `tests/fault/replica_failure.rs`](../../tests/fault/replica_failure.contract.md#implementation-acceptance-r095-tests-11)
- [R095-TESTS-12 · `tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#implementation-acceptance-r095-tests-12)
- [R095-TESTS-13 · `tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#implementation-acceptance-r095-tests-13)
- [R095-TESTS-14 · `tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#implementation-acceptance-r095-tests-14)
- [R095-TESTS-15 · `tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#implementation-acceptance-r095-tests-15)
- [R095-TESTS-16 · `tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#implementation-acceptance-r095-tests-16)
- [R095-TESTS-17 · `tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#implementation-acceptance-r095-tests-17)
- [R095-TESTS-18 · `tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#implementation-acceptance-r095-tests-18)
- [R095-TESTS-19 · `tests/integration/exact_intervals_and_units.rs`](../../tests/integration/exact_intervals_and_units.contract.md#implementation-acceptance-r095-tests-19)
- [R095-TESTS-20 · `tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md#implementation-acceptance-r095-tests-20)
- [R095-TESTS-21 · `tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md#implementation-acceptance-r095-tests-21)
- [R095-TESTS-22 · `tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md#implementation-acceptance-r095-tests-22)
- [R095-TESTS-23 · `tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#implementation-acceptance-r095-tests-23)
- [R095-TESTS-24 · `tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#implementation-acceptance-r095-tests-24)
- [R095-TESTS-25 · `fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#implementation-acceptance-r095-tests-25)
- [R095-TESTS-26 · `examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#implementation-acceptance-r095-tests-26)
- [R095-TESTS-27 · `examples/distributed/src/main.rs`](../../examples/distributed/src/main.contract.md#implementation-acceptance-r095-tests-27)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L20: literal candidate | Review context |
| Ownership | L26: literal candidate | Review context |
| Does not own | L5: Evidence to compare at the boundary | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L18: literal candidate | Review context |
| Interfaces | L154: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L58: literal candidate | Review context |
| Resource safety | L18: literal candidate | Review context |
| Security | L20: literal candidate | Review context |
| Errors | L18: literal candidate | Review context |
| Recovery | L92: literal candidate | Review context |
| Serialization | L58: literal candidate | Review context |
| Compatibility | L18: literal candidate | Review context |
| Observability | L1: SamuelDB · Implementation acceptance evidence, round two | Review section |
| Testing | L1: SamuelDB · Implementation acceptance evidence, round two | Review section |
| Acceptance criteria | L1: SamuelDB · Implementation acceptance evidence, round two | Review section |
| Traceability | L22: Card register | Review section |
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
