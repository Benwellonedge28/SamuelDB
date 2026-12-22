---
document_id: "SDB-DOC-9B2822704B84125FD5E8"
title: "SamuelDB · Complete file-level implementation handoff"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/419-r088-complete-file-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/419-r088-complete-file-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-9B2822704B84125FD5E8-7DA0EAA9CC"]
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "ca4942549c8983f3fd6a6e48e991b2c85deac1c7678a82a29b79998bac44bd57"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b64aea0c1ed5712f8919b084a7473f54d86f37993226904611cc009b493b4706"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-9B2822704B84125FD5E8-7DA0EAA9CC"]}}
---

# SamuelDB · Complete file-level implementation handoff

**Revision 088 · design only.** The readiness handoff revisions now cover all **669 planned Rust source companions**, in four nonoverlapping batches. The retired native C SDK path remains a trace-only mapping. This closes the handoff inventory pass, not runtime qualification, the broader design-depth audit, or the final readiness review.

## Where to start

| Handoff | Companions | Implementation focus |
|---|---:|---|
| [R085 · First implementation sequence](416-r085-first-implementation-handoff.md) | 162 | Safe Rust closure, exact values, volatile G1-V, separately qualified synthetic D1C and archive boundaries. |
| [R086 · Optional profiles](417-r086-optional-profile-implementation-handoff.md) | 162 | SDL, parallel/index/query paths, scientific and media values, replication/offline, policy and extensions. |
| [R087 · Portability and operations](418-r087-portability-operations-implementation-handoff.md) | 197 | Provider capability verification, migratable scope and import identity, operational receipts and effects. |
| R088 · Inventory closure | 148 | Remaining contracts for topology, recovery, generic façades, handoff owners and defensive acceptance boundaries. |

Begin with the R085 ordered prerequisites. Dependencies between exact profiles remain conditional; no path becomes mandatory to the embedded slice merely by appearing in this inventory. Use the [authority and ownership architecture](../ARCHITECTURE.md), [Safe Rust policy](52-safe-rust-and-contract-governance.md), [source register](RUST-CONTRACT-INDEX.md) and [master clause-depth ledger](depth-audit/README.md) as separate sources of evidence.

## Implementation completion is a different gate

1. Check each planned source and sibling companion against its exact target and qualified profile. An abstract operation name in a companion is not a declaration of implemented Rust signatures or an exported ABI.
2. Show deterministic positive and refusal fixtures under the named profile. Record exact inputs, ordered phase or fault schedules, typed verdict, authoritative effect/receipt evidence, cleanup and any retained pins. A local delivery result does not prove an authoritative decision.
3. Qualify dependency closure, host/media behavior and the applied authorization rules independently. Reading bytes, parsing syntax or compiling a feature cannot grant runtime authority that lacks its required owner proof.
4. Keep status truthful: **specified**, **implemented but not qualified**, **qualified for named target/profile**, or **refused/unsupported**. These documentation edits support the first status. Runtime parity and P099/P100 remain open. Revisions 085–088 do not change master review buckets, format bytes, Rust source paths or deployable features.

For durable CDC specifically, the present [C1 record](129-c1-checkpoint-format-and-publication.md) remains a fixed record with exact single subscription and base/Commit cursor semantics. Multi-range evidence is separate, and a checkpoint is not an ordinary data/WAL decision.

## Remaining handoff batch by file

### topology

Topology, replication, subscription and offline settlement.

- [`crates/samueldb-cdc/src/change_record.rs`](../../crates/samueldb-cdc/src/change_record.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cdc/src/checkpoint_format.rs`](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cdc/src/lib.rs`](../../crates/samueldb-cdc/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cluster/src/lib.rs`](../../crates/samueldb-cluster/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md#implementation-handoff-r088)
- [`crates/samueldb-distributed/src/lib.rs`](../../crates/samueldb-distributed/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-replication/src/lib.rs`](../../crates/samueldb-replication/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-replication/src/replica.rs`](../../crates/samueldb-replication/src/replica.contract.md#implementation-handoff-r088)
- [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#implementation-handoff-r088)
- [`crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#implementation-handoff-r088)
- [`crates/samueldb-stream/src/lib.rs`](../../crates/samueldb-stream/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-stream/src/stream.rs`](../../crates/samueldb-stream/src/stream.contract.md#implementation-handoff-r088)
- [`crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#implementation-handoff-r088)
- [`crates/samueldb-sync/src/change.rs`](../../crates/samueldb-sync/src/change.contract.md#implementation-handoff-r088)
- [`crates/samueldb-sync/src/checkpoint.rs`](../../crates/samueldb-sync/src/checkpoint.contract.md#implementation-handoff-r088)
- [`crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md#implementation-handoff-r088)
- [`crates/samueldb-sync/src/lib.rs`](../../crates/samueldb-sync/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#implementation-handoff-r088)

### model

Model values, typed interchange and arithmetic.

- [`crates/samueldb-encoding/src/checksum.rs`](../../crates/samueldb-encoding/src/checksum.contract.md#implementation-handoff-r088)
- [`crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#implementation-handoff-r088)
- [`crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#implementation-handoff-r088)
- [`crates/samueldb-encoding/src/lib.rs`](../../crates/samueldb-encoding/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/lib.rs`](../../crates/samueldb-model/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/model.rs`](../../crates/samueldb-model/src/model.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/model_id.rs`](../../crates/samueldb-model/src/model_id.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/scientific/mod.rs`](../../crates/samueldb-model/src/scientific/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/spatial/mod.rs`](../../crates/samueldb-model/src/spatial/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/tensor/mod.rs`](../../crates/samueldb-model/src/tensor/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/timeseries/mod.rs`](../../crates/samueldb-model/src/timeseries/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#implementation-handoff-r088)
- [`crates/samueldb-model/src/vector/mod.rs`](../../crates/samueldb-model/src/vector/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-numeric/src/interval.rs`](../../crates/samueldb-numeric/src/interval.contract.md#implementation-handoff-r088)
- [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#implementation-handoff-r088)
- [`crates/samueldb-types/src/extension.rs`](../../crates/samueldb-types/src/extension.contract.md#implementation-handoff-r088)
- [`crates/samueldb-types/src/lib.rs`](../../crates/samueldb-types/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#implementation-handoff-r088)
- [`crates/samueldb-types/src/type_id.rs`](../../crates/samueldb-types/src/type_id.contract.md#implementation-handoff-r088)

### storage

Physical storage, WAL and recovery evidence.

- [`crates/samueldb-archive-format/src/ap1/mod.rs`](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-archive-format/src/error.rs`](../../crates/samueldb-archive-format/src/error.contract.md#implementation-handoff-r088)
- [`crates/samueldb-archive-format/src/lib.rs`](../../crates/samueldb-archive-format/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-backup/src/backup.rs`](../../crates/samueldb-backup/src/backup.contract.md#implementation-handoff-r088)
- [`crates/samueldb-backup/src/distributed_cut.rs`](../../crates/samueldb-backup/src/distributed_cut.contract.md#implementation-handoff-r088)
- [`crates/samueldb-backup/src/lib.rs`](../../crates/samueldb-backup/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-backup/src/protected_cut.rs`](../../crates/samueldb-backup/src/protected_cut.contract.md#implementation-handoff-r088)
- [`crates/samueldb-checkpoint/src/checkpoint.rs`](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#implementation-handoff-r088)
- [`crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-recovery/src/lib.rs`](../../crates/samueldb-recovery/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#implementation-handoff-r088)
- [`crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#implementation-handoff-r088)
- [`crates/samueldb-recovery/src/scrub.rs`](../../crates/samueldb-recovery/src/scrub.contract.md#implementation-handoff-r088)
- [`crates/samueldb-recovery/src/validation.rs`](../../crates/samueldb-recovery/src/validation.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-api/src/lib.rs`](../../crates/samueldb-storage-api/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-lsm/src/lib.rs`](../../crates/samueldb-storage-lsm/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-lsm/src/manifest.rs`](../../crates/samueldb-storage-lsm/src/manifest.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-memory/src/lib.rs`](../../crates/samueldb-storage-memory/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#implementation-handoff-r088)
- [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#implementation-handoff-r088)
- [`crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#implementation-handoff-r088)

### query

Language, query, adaptive control and semantic binding.

- [`crates/languages/samueldb-language-api/src/surface/expression.rs`](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#implementation-handoff-r088)
- [`crates/languages/samueldb-language-api/src/surface/graph.rs`](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#implementation-handoff-r088)
- [`crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#implementation-handoff-r088)
- [`crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#implementation-handoff-r088)
- [`crates/languages/samueldb-language-api/src/surface/mod.rs`](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#implementation-handoff-r088)
- [`crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#implementation-handoff-r088)
- [`crates/languages/samueldb-language-api/src/surface/tensor_slice.rs`](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#implementation-handoff-r088)
- [`crates/languages/samueldb-language-api/src/surface/time_series.rs`](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#implementation-handoff-r088)
- [`crates/languages/samueldb-language-api/src/surface/write.rs`](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#implementation-handoff-r088)
- [`crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md#implementation-handoff-r088)
- [`crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md#implementation-handoff-r088)
- [`crates/samueldb-adaptive/src/lib.rs`](../../crates/samueldb-adaptive/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md#implementation-handoff-r088)
- [`crates/samueldb-adaptive/src/partition_advisor.rs`](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#implementation-handoff-r088)
- [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#implementation-handoff-r088)
- [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#implementation-handoff-r088)
- [`crates/samueldb-catalog/src/lib.rs`](../../crates/samueldb-catalog/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-index-api/src/lib.rs`](../../crates/samueldb-index-api/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/execution/mod.rs`](../../crates/samueldb-query/src/execution/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/language/document/mod.rs`](../../crates/samueldb-query/src/language/document/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/language/graph/mod.rs`](../../crates/samueldb-query/src/language/graph/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/language/mod.rs`](../../crates/samueldb-query/src/language/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/language/sql/mod.rs`](../../crates/samueldb-query/src/language/sql/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/language/timeseries/mod.rs`](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/language/vector/mod.rs`](../../crates/samueldb-query/src/language/vector/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/optimizer/mod.rs`](../../crates/samueldb-query/src/optimizer/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md#implementation-handoff-r088)
- [`crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#implementation-handoff-r088)
- [`crates/samueldb-schema/src/constraint.rs`](../../crates/samueldb-schema/src/constraint.contract.md#implementation-handoff-r088)
- [`crates/samueldb-schema/src/evolution.rs`](../../crates/samueldb-schema/src/evolution.contract.md#implementation-handoff-r088)
- [`crates/samueldb-schema/src/lib.rs`](../../crates/samueldb-schema/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md#implementation-handoff-r088)

### ops

Operations, public failures, security and extension boundaries.

- [`crates/samueldb-cli/src/commands/diagnostics.rs`](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md#implementation-handoff-r088)
- [`crates/samueldb-cli/src/lib.rs`](../../crates/samueldb-cli/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#implementation-handoff-r088)
- [`crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-error/src/diagnostic.rs`](../../crates/samueldb-error/src/diagnostic.contract.md#implementation-handoff-r088)
- [`crates/samueldb-error/src/error.rs`](../../crates/samueldb-error/src/error.contract.md#implementation-handoff-r088)
- [`crates/samueldb-error/src/error_category.rs`](../../crates/samueldb-error/src/error_category.contract.md#implementation-handoff-r088)
- [`crates/samueldb-error/src/error_context.rs`](../../crates/samueldb-error/src/error_context.contract.md#implementation-handoff-r088)
- [`crates/samueldb-error/src/lib.rs`](../../crates/samueldb-error/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-extension-api/src/lib.rs`](../../crates/samueldb-extension-api/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#implementation-handoff-r088)
- [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#implementation-handoff-r088)
- [`crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#implementation-handoff-r088)
- [`crates/samueldb-governance/src/lib.rs`](../../crates/samueldb-governance/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-governance/src/quality.rs`](../../crates/samueldb-governance/src/quality.contract.md#implementation-handoff-r088)
- [`crates/samueldb-observability/src/diagnostics.rs`](../../crates/samueldb-observability/src/diagnostics.contract.md#implementation-handoff-r088)
- [`crates/samueldb-observability/src/lib.rs`](../../crates/samueldb-observability/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-protocol/src/lib.rs`](../../crates/samueldb-protocol/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md#implementation-handoff-r088)
- [`crates/samueldb-registry/src/lib.rs`](../../crates/samueldb-registry/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-registry/src/registry.rs`](../../crates/samueldb-registry/src/registry.contract.md#implementation-handoff-r088)
- [`crates/samueldb-security/src/lib.rs`](../../crates/samueldb-security/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-security/src/policy.rs`](../../crates/samueldb-security/src/policy.contract.md#implementation-handoff-r088)
- [`crates/samueldb-security/src/policy_expression.rs`](../../crates/samueldb-security/src/policy_expression.contract.md#implementation-handoff-r088)
- [`crates/samueldb-security/src/principal.rs`](../../crates/samueldb-security/src/principal.contract.md#implementation-handoff-r088)
- [`crates/samueldb-security/src/retention.rs`](../../crates/samueldb-security/src/retention.contract.md#implementation-handoff-r088)
- [`crates/samueldb-server/src/lib.rs`](../../crates/samueldb-server/src/lib.contract.md#implementation-handoff-r088)

### fixtures

Authority, retention, concurrency and defensive verification.

- [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#implementation-handoff-r088)
- [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#implementation-handoff-r088)
- [`crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#implementation-handoff-r088)
- [`crates/samueldb-resource/src/lib.rs`](../../crates/samueldb-resource/src/lib.contract.md#implementation-handoff-r088)
- [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#implementation-handoff-r088)
- [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#implementation-handoff-r088)
- [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#implementation-handoff-r088)
- [`tests/security/authorization.rs`](../../tests/security/authorization.contract.md#implementation-handoff-r088)
- [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#implementation-handoff-r088)
- [`tests/security/malformed_inputs.rs`](../../tests/security/malformed_inputs.contract.md#implementation-handoff-r088)
- [`tests/security/tenant_isolation.rs`](../../tests/security/tenant_isolation.contract.md#implementation-handoff-r088)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L14: literal candidate | Review context |
| Does not own | L20: literal candidate | Review context |
| Requirements | L20: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L14: literal candidate | Review context |
| Data model | L19: literal candidate | Review context |
| Interfaces | L1: SamuelDB · Complete file-level implementation handoff | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · Complete file-level implementation handoff | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L19: literal candidate | Review context |
| Resource safety | L19: literal candidate | Review context |
| Security | L14: literal candidate | Review context |
| Errors | L19: literal candidate | Review context |
| Recovery | L82: literal candidate | Review context |
| Serialization | L21: literal candidate | Review context |
| Compatibility | L18: literal candidate | Review context |
| Observability | L14: literal candidate | Review context |
| Testing | L186: fixtures | Review section |
| Acceptance criteria | L20: literal candidate | Review context |
| Traceability | L14: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-9B2822704B84125FD5E8-7DA0EAA9CC | 186 | evidence_group |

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
| Acceptance evidence | L187–206, fixtures; L189: Authority, retention, concurrency and defensive verification.; existing IDs TEST-9B2822704B84125FD5E8-7DA0EAA9CC | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

### Platform-wide design readiness tracking
Maintain the separate verified register as an exact per-path record of scoped reviewed contract obligations and remaining profiles. G1-V and D1C-ID1 have distinct design handoffs; the archive-id1 candidate adds B1-ID1/H1-ID1 read-only branches on that base without certifying later profiles. In a 1,634-document archive, planned source companions, crate/system contracts, test plans, architectural decisions, references and retired trace records have different applicability. Count unique source paths separately from per-profile admissions and actual D4 verdicts; shared module presence never qualifies every optional branch. No arbitrary mandatory topic count and no D5/D6 claim based on document structure. Continue by exact dependency and feature gates: archive read-only, then separately scoped safe recovery/relocation and protected identity/key/storage/governance, query/index and SQL/SDL interfaces, other model families and numerical extensions, portability/AP1/migrations, streaming/offline sync, distributed placement/consensus/replication, SDK/server/operations and adaptive/advanced release gates under existing owner trace. Reorder only for an actual dependency or user choice, never silently broaden an earlier profile. The source-specific register must preserve each original path and its parent and exact unresolved requirement; independently verify archive hashes and requirement/test mappings after every substantive batch.

Controlling design references: [416-r085-first-implementation-handoff.md](416-r085-first-implementation-handoff.md) · [MSDS.md](../MSDS.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md).

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
