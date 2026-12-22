---
document_id: "SDB-DOC-CF641988F4D95ED6358E"
title: "SamuelDB · Negative controls and acceptance evidence, round three"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/427-r096-negative-controls-and-acceptance"
contract_level: 3
design_path: "docs/implementation/427-r096-negative-controls-and-acceptance.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "8d661e5a4fe731a47592fd531d75ff6ef5c035081ec8e9f7fdd37c09770d9923"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1c71029a689618caf065a2490dd68893f59caf72de21601f7b11fcd4fecfec8f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Negative controls and acceptance evidence, round three

**Revision 096 · design only.** Adds 158 deterministic acceptance cards to existing companions disjoint from R094–095. The three batches cover 468 distinct planned files. All new cards are **NotRun**; neither this inventory metric nor an independently checked mathematical oracle proves database functionality or production readiness.

## Use a matched positive and negative control

Each fixture should hold scope, requested exact profile, input, target build and named cut constant except for the deliberate change. Bind the negative to the first boundary that must detect it, then assert both the typed response and the absence of unpermitted effects. Use [the verdict vocabulary](425-r094-implementation-acceptance-cards.md#evidence-record-and-verdicts) and [previous evidence guidance](426-r095-implementation-acceptance-evidence-round-two.md).

| Boundary | Change one fact | Evidence to record independently |
|---|---|---|
| Admission and scope | Stale named deployment, revoked fact or different tenant with same display key. | Exact owner scope/revision, resource allocations before and after, dispatch count; authorization refusal must not fabricate known absence. |
| Atomic effects and recovery | Missing required tail, only some applied receipts, wrong generation or uncertain barrier at the named phase. | Terminal owner evidence, visible effects, selected readiness, retained resources and original resolver identity as separate fields. |
| Canonical values and model identity | Same displayed value in different type/descriptor, missing required row field, relabelled scientific carrier or wrong geometry context. | Exact type/role and canonical byte comparisons; inert portability is not interpretation or permission to execute. |
| Catalog and query, policy and provider closure | Outdated schema/plan, incomplete exact coverage or a cheaper provider lacking required semantic proof. | Complete authorized output oracle, pre-execution admission, and correct role-specific refusal or expressly qualified same-cut path. |
| Streaming, replica and offline state | Old lease, incomplete ordered receipt group, higher finalized local position without authoritative receipt. | Existing logical data, delivered envelope, terminal application, acknowledgment and durable resume evidence are independent. |
| Resource cleanup and cancellation | Transfer budget is interrupted or a later cancel arrives after original publication. | Distinguish actual ownership, waiting or in-doubt dependencies, retained charges and cleanup order; do not report successful refund or rollback merely from cancellation. |

The [complete file handoff](419-r088-complete-file-implementation-handoff.md), [cross-module review](424-r093-complete-cross-module-handoff.md) and [Safe Rust qualification](52-safe-rust-and-contract-governance.md) remain controlling. No runtime tests or source edits were performed; P099/P100 and the master review are unchanged.

## Card register

### root

Authority, local lifecycle and cross-system decisions.

- [R096-ROOT-01 · `crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#implementation-acceptance-r096-root-01)
- [R096-ROOT-02 · `crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#implementation-acceptance-r096-root-02)
- [R096-ROOT-03 · `crates/samueldb-core/src/prelude.rs`](../../crates/samueldb-core/src/prelude.contract.md#implementation-acceptance-r096-root-03)
- [R096-ROOT-04 · `crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#implementation-acceptance-r096-root-04)
- [R096-ROOT-05 · `crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#implementation-acceptance-r096-root-05)
- [R096-ROOT-06 · `crates/samueldb-platform/src/memory.rs`](../../crates/samueldb-platform/src/memory.contract.md#implementation-acceptance-r096-root-06)
- [R096-ROOT-07 · `crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#implementation-acceptance-r096-root-07)
- [R096-ROOT-08 · `crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#implementation-acceptance-r096-root-08)
- [R096-ROOT-09 · `crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#implementation-acceptance-r096-root-09)
- [R096-ROOT-10 · `crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#implementation-acceptance-r096-root-10)
- [R096-ROOT-11 · `crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#implementation-acceptance-r096-root-11)
- [R096-ROOT-12 · `crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#implementation-acceptance-r096-root-12)
- [R096-ROOT-13 · `crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#implementation-acceptance-r096-root-13)
- [R096-ROOT-14 · `crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#implementation-acceptance-r096-root-14)
- [R096-ROOT-15 · `crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#implementation-acceptance-r096-root-15)
- [R096-ROOT-16 · `crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#implementation-acceptance-r096-root-16)
- [R096-ROOT-17 · `crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#implementation-acceptance-r096-root-17)
- [R096-ROOT-18 · `crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#implementation-acceptance-r096-root-18)
- [R096-ROOT-19 · `crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#implementation-acceptance-r096-root-19)
- [R096-ROOT-20 · `crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#implementation-acceptance-r096-root-20)
- [R096-ROOT-21 · `crates/samueldb-replication/src/replica.rs`](../../crates/samueldb-replication/src/replica.contract.md#implementation-acceptance-r096-root-21)
- [R096-ROOT-22 · `crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#implementation-acceptance-r096-root-22)
- [R096-ROOT-23 · `crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#implementation-acceptance-r096-root-23)
- [R096-ROOT-24 · `crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md#implementation-acceptance-r096-root-24)
- [R096-ROOT-25 · `crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#implementation-acceptance-r096-root-25)
- [R096-ROOT-26 · `crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md#implementation-acceptance-r096-root-26)
- [R096-ROOT-27 · `crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#implementation-acceptance-r096-root-27)

### model

Exact value, canonical encoding and data model checks.

- [R096-MODEL-01 · `crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md#implementation-acceptance-r096-model-01)
- [R096-MODEL-02 · `crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#implementation-acceptance-r096-model-02)
- [R096-MODEL-03 · `crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md#implementation-acceptance-r096-model-03)
- [R096-MODEL-04 · `crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md#implementation-acceptance-r096-model-04)
- [R096-MODEL-05 · `crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md#implementation-acceptance-r096-model-05)
- [R096-MODEL-06 · `crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#implementation-acceptance-r096-model-06)
- [R096-MODEL-07 · `crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md#implementation-acceptance-r096-model-07)
- [R096-MODEL-08 · `crates/samueldb-model/src/relational/column.rs`](../../crates/samueldb-model/src/relational/column.contract.md#implementation-acceptance-r096-model-08)
- [R096-MODEL-09 · `crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md#implementation-acceptance-r096-model-09)
- [R096-MODEL-10 · `crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#implementation-acceptance-r096-model-10)
- [R096-MODEL-11 · `crates/samueldb-model/src/relational/view.rs`](../../crates/samueldb-model/src/relational/view.contract.md#implementation-acceptance-r096-model-11)
- [R096-MODEL-12 · `crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#implementation-acceptance-r096-model-12)
- [R096-MODEL-13 · `crates/samueldb-model/src/model_id.rs`](../../crates/samueldb-model/src/model_id.contract.md#implementation-acceptance-r096-model-13)
- [R096-MODEL-14 · `crates/samueldb-model/src/event/event.rs`](../../crates/samueldb-model/src/event/event.contract.md#implementation-acceptance-r096-model-14)
- [R096-MODEL-15 · `crates/samueldb-model/src/event/event_metadata.rs`](../../crates/samueldb-model/src/event/event_metadata.contract.md#implementation-acceptance-r096-model-15)
- [R096-MODEL-16 · `crates/samueldb-model/src/digital_twin.rs`](../../crates/samueldb-model/src/digital_twin.contract.md#implementation-acceptance-r096-model-16)
- [R096-MODEL-17 · `crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#implementation-acceptance-r096-model-17)
- [R096-MODEL-18 · `crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md#implementation-acceptance-r096-model-18)
- [R096-MODEL-19 · `crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#implementation-acceptance-r096-model-19)
- [R096-MODEL-20 · `crates/samueldb-model/src/timeseries/sample.rs`](../../crates/samueldb-model/src/timeseries/sample.contract.md#implementation-acceptance-r096-model-20)
- [R096-MODEL-21 · `crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md#implementation-acceptance-r096-model-21)
- [R096-MODEL-22 · `crates/samueldb-model/src/spatial/coordinate.rs`](../../crates/samueldb-model/src/spatial/coordinate.contract.md#implementation-acceptance-r096-model-22)
- [R096-MODEL-23 · `crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#implementation-acceptance-r096-model-23)
- [R096-MODEL-24 · `crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#implementation-acceptance-r096-model-24)
- [R096-MODEL-25 · `crates/samueldb-types/src/type_version.rs`](../../crates/samueldb-types/src/type_version.contract.md#implementation-acceptance-r096-model-25)
- [R096-MODEL-26 · `crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#implementation-acceptance-r096-model-26)
- [R096-MODEL-27 · `crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#implementation-acceptance-r096-model-27)
- [R096-MODEL-28 · `crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#implementation-acceptance-r096-model-28)

### storage

Storage, recovery and backup evidence.

- [R096-STORAGE-01 · `crates/samueldb-archive-format/src/ap1/mod.rs`](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#implementation-acceptance-r096-storage-01)
- [R096-STORAGE-02 · `crates/samueldb-archive-format/src/error.rs`](../../crates/samueldb-archive-format/src/error.contract.md#implementation-acceptance-r096-storage-02)
- [R096-STORAGE-03 · `crates/samueldb-archive-format/src/lib.rs`](../../crates/samueldb-archive-format/src/lib.contract.md#implementation-acceptance-r096-storage-03)
- [R096-STORAGE-04 · `crates/samueldb-backup/src/backup.rs`](../../crates/samueldb-backup/src/backup.contract.md#implementation-acceptance-r096-storage-04)
- [R096-STORAGE-05 · `crates/samueldb-backup/src/lib.rs`](../../crates/samueldb-backup/src/lib.contract.md#implementation-acceptance-r096-storage-05)
- [R096-STORAGE-06 · `crates/samueldb-checkpoint/src/checkpoint.rs`](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#implementation-acceptance-r096-storage-06)
- [R096-STORAGE-07 · `crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#implementation-acceptance-r096-storage-07)
- [R096-STORAGE-08 · `crates/samueldb-recovery/src/lib.rs`](../../crates/samueldb-recovery/src/lib.contract.md#implementation-acceptance-r096-storage-08)
- [R096-STORAGE-09 · `crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#implementation-acceptance-r096-storage-09)
- [R096-STORAGE-10 · `crates/samueldb-recovery/src/validation.rs`](../../crates/samueldb-recovery/src/validation.contract.md#implementation-acceptance-r096-storage-10)
- [R096-STORAGE-11 · `crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#implementation-acceptance-r096-storage-11)
- [R096-STORAGE-12 · `crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#implementation-acceptance-r096-storage-12)
- [R096-STORAGE-13 · `crates/samueldb-storage-api/src/lib.rs`](../../crates/samueldb-storage-api/src/lib.contract.md#implementation-acceptance-r096-storage-13)
- [R096-STORAGE-14 · `crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#implementation-acceptance-r096-storage-14)
- [R096-STORAGE-15 · `crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#implementation-acceptance-r096-storage-15)
- [R096-STORAGE-16 · `crates/samueldb-storage-btree/src/node.rs`](../../crates/samueldb-storage-btree/src/node.contract.md#implementation-acceptance-r096-storage-16)
- [R096-STORAGE-17 · `crates/samueldb-storage-btree/src/page.rs`](../../crates/samueldb-storage-btree/src/page.contract.md#implementation-acceptance-r096-storage-17)
- [R096-STORAGE-18 · `crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#implementation-acceptance-r096-storage-18)
- [R096-STORAGE-19 · `crates/samueldb-storage-columnar/src/engine.rs`](../../crates/samueldb-storage-columnar/src/engine.contract.md#implementation-acceptance-r096-storage-19)
- [R096-STORAGE-20 · `crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md#implementation-acceptance-r096-storage-20)
- [R096-STORAGE-21 · `crates/samueldb-storage-lsm/src/manifest.rs`](../../crates/samueldb-storage-lsm/src/manifest.contract.md#implementation-acceptance-r096-storage-21)
- [R096-STORAGE-22 · `crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md#implementation-acceptance-r096-storage-22)
- [R096-STORAGE-23 · `crates/samueldb-storage-memory/src/store.rs`](../../crates/samueldb-storage-memory/src/store.contract.md#implementation-acceptance-r096-storage-23)
- [R096-STORAGE-24 · `crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#implementation-acceptance-r096-storage-24)
- [R096-STORAGE-25 · `crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#implementation-acceptance-r096-storage-25)
- [R096-STORAGE-26 · `crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#implementation-acceptance-r096-storage-26)

### query

Binding, query execution and index eligibility.

- [R096-QUERY-01 · `crates/samueldb-catalog/src/object.rs`](../../crates/samueldb-catalog/src/object.contract.md#implementation-acceptance-r096-query-01)
- [R096-QUERY-02 · `crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#implementation-acceptance-r096-query-02)
- [R096-QUERY-03 · `crates/samueldb-schema/src/schema.rs`](../../crates/samueldb-schema/src/schema.contract.md#implementation-acceptance-r096-query-03)
- [R096-QUERY-04 · `crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#implementation-acceptance-r096-query-04)
- [R096-QUERY-05 · `crates/samueldb-schema/src/evolution.rs`](../../crates/samueldb-schema/src/evolution.contract.md#implementation-acceptance-r096-query-05)
- [R096-QUERY-06 · `crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#implementation-acceptance-r096-query-06)
- [R096-QUERY-07 · `crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#implementation-acceptance-r096-query-07)
- [R096-QUERY-08 · `crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#implementation-acceptance-r096-query-08)
- [R096-QUERY-09 · `crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md#implementation-acceptance-r096-query-09)
- [R096-QUERY-10 · `crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#implementation-acceptance-r096-query-10)
- [R096-QUERY-11 · `crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#implementation-acceptance-r096-query-11)
- [R096-QUERY-12 · `crates/samueldb-query/src/parameter.rs`](../../crates/samueldb-query/src/parameter.contract.md#implementation-acceptance-r096-query-12)
- [R096-QUERY-13 · `crates/samueldb-query/src/execution/aggregation.rs`](../../crates/samueldb-query/src/execution/aggregation.contract.md#implementation-acceptance-r096-query-13)
- [R096-QUERY-14 · `crates/samueldb-query/src/execution/tensor_slice.rs`](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#implementation-acceptance-r096-query-14)
- [R096-QUERY-15 · `crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#implementation-acceptance-r096-query-15)
- [R096-QUERY-16 · `crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#implementation-acceptance-r096-query-16)
- [R096-QUERY-17 · `crates/samueldb-query/src/execution/subscription_filter.rs`](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#implementation-acceptance-r096-query-17)
- [R096-QUERY-18 · `crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#implementation-acceptance-r096-query-18)
- [R096-QUERY-19 · `crates/languages/samueldb-sdl/src/lexer/scanner.rs`](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#implementation-acceptance-r096-query-19)
- [R096-QUERY-20 · `crates/languages/samueldb-sdl/src/lowering.rs`](../../crates/languages/samueldb-sdl/src/lowering.contract.md#implementation-acceptance-r096-query-20)
- [R096-QUERY-21 · `crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#implementation-acceptance-r096-query-21)
- [R096-QUERY-22 · `crates/languages/samueldb-language-api/src/request.rs`](../../crates/languages/samueldb-language-api/src/request.contract.md#implementation-acceptance-r096-query-22)
- [R096-QUERY-23 · `crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md#implementation-acceptance-r096-query-23)
- [R096-QUERY-24 · `crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md#implementation-acceptance-r096-query-24)
- [R096-QUERY-25 · `crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#implementation-acceptance-r096-query-25)
- [R096-QUERY-26 · `crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#implementation-acceptance-r096-query-26)

### ops

Operational interface and authorization controls.

- [R096-OPS-01 · `apps/samueldb-admin/src/main.rs`](../../apps/samueldb-admin/src/main.contract.md#implementation-acceptance-r096-ops-01)
- [R096-OPS-02 · `apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#implementation-acceptance-r096-ops-02)
- [R096-OPS-03 · `crates/samueldb-cli/src/commands/cluster.rs`](../../crates/samueldb-cli/src/commands/cluster.contract.md#implementation-acceptance-r096-ops-03)
- [R096-OPS-04 · `crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#implementation-acceptance-r096-ops-04)
- [R096-OPS-05 · `crates/samueldb-cli/src/commands/diagnostics.rs`](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#implementation-acceptance-r096-ops-05)
- [R096-OPS-06 · `crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md#implementation-acceptance-r096-ops-06)
- [R096-OPS-07 · `crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#implementation-acceptance-r096-ops-07)
- [R096-OPS-08 · `crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md#implementation-acceptance-r096-ops-08)
- [R096-OPS-09 · `crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#implementation-acceptance-r096-ops-09)
- [R096-OPS-10 · `crates/samueldb-extension-api/src/extension.rs`](../../crates/samueldb-extension-api/src/extension.contract.md#implementation-acceptance-r096-ops-10)
- [R096-OPS-11 · `crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#implementation-acceptance-r096-ops-11)
- [R096-OPS-12 · `crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#implementation-acceptance-r096-ops-12)
- [R096-OPS-13 · `crates/samueldb-governance/src/provenance.rs`](../../crates/samueldb-governance/src/provenance.contract.md#implementation-acceptance-r096-ops-13)
- [R096-OPS-14 · `crates/samueldb-governance/src/quality.rs`](../../crates/samueldb-governance/src/quality.contract.md#implementation-acceptance-r096-ops-14)
- [R096-OPS-15 · `crates/samueldb-observability/src/logging.rs`](../../crates/samueldb-observability/src/logging.contract.md#implementation-acceptance-r096-ops-15)
- [R096-OPS-16 · `crates/samueldb-protocol/src/message.rs`](../../crates/samueldb-protocol/src/message.contract.md#implementation-acceptance-r096-ops-16)
- [R096-OPS-17 · `crates/samueldb-protocol/src/version.rs`](../../crates/samueldb-protocol/src/version.contract.md#implementation-acceptance-r096-ops-17)
- [R096-OPS-18 · `crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#implementation-acceptance-r096-ops-18)
- [R096-OPS-19 · `crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#implementation-acceptance-r096-ops-19)
- [R096-OPS-20 · `crates/samueldb-security/src/encryption.rs`](../../crates/samueldb-security/src/encryption.contract.md#implementation-acceptance-r096-ops-20)
- [R096-OPS-21 · `crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#implementation-acceptance-r096-ops-21)
- [R096-OPS-22 · `crates/samueldb-security/src/retention.rs`](../../crates/samueldb-security/src/retention.contract.md#implementation-acceptance-r096-ops-22)
- [R096-OPS-23 · `crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#implementation-acceptance-r096-ops-23)
- [R096-OPS-24 · `crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#implementation-acceptance-r096-ops-24)

### tests

Independent deterministic fixture controls.

- [R096-TESTS-01 · `crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#implementation-acceptance-r096-tests-01)
- [R096-TESTS-02 · `crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#implementation-acceptance-r096-tests-02)
- [R096-TESTS-03 · `crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#implementation-acceptance-r096-tests-03)
- [R096-TESTS-04 · `tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#implementation-acceptance-r096-tests-04)
- [R096-TESTS-05 · `tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#implementation-acceptance-r096-tests-05)
- [R096-TESTS-06 · `tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#implementation-acceptance-r096-tests-06)
- [R096-TESTS-07 · `tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#implementation-acceptance-r096-tests-07)
- [R096-TESTS-08 · `tests/integration/distributed_faults.rs`](../../tests/integration/distributed_faults.contract.md#implementation-acceptance-r096-tests-08)
- [R096-TESTS-09 · `tests/integration/document_graph_authority.rs`](../../tests/integration/document_graph_authority.contract.md#implementation-acceptance-r096-tests-09)
- [R096-TESTS-10 · `tests/integration/exact_units_and_comparison.rs`](../../tests/integration/exact_units_and_comparison.contract.md#implementation-acceptance-r096-tests-10)
- [R096-TESTS-11 · `tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md#implementation-acceptance-r096-tests-11)
- [R096-TESTS-12 · `tests/integration/federation.rs`](../../tests/integration/federation.contract.md#implementation-acceptance-r096-tests-12)
- [R096-TESTS-13 · `tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#implementation-acceptance-r096-tests-13)
- [R096-TESTS-14 · `tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#implementation-acceptance-r096-tests-14)
- [R096-TESTS-15 · `tests/integration/multimodal_qualification.rs`](../../tests/integration/multimodal_qualification.contract.md#implementation-acceptance-r096-tests-15)
- [R096-TESTS-16 · `tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#implementation-acceptance-r096-tests-16)
- [R096-TESTS-17 · `tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#implementation-acceptance-r096-tests-17)
- [R096-TESTS-18 · `tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#implementation-acceptance-r096-tests-18)
- [R096-TESTS-19 · `tests/integration/protected_media_and_replica_evidence.rs`](../../tests/integration/protected_media_and_replica_evidence.contract.md#implementation-acceptance-r096-tests-19)
- [R096-TESTS-20 · `tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#implementation-acceptance-r096-tests-20)
- [R096-TESTS-21 · `tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md#implementation-acceptance-r096-tests-21)
- [R096-TESTS-22 · `tests/integration/sdl_editor_and_migration_profiles.rs`](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#implementation-acceptance-r096-tests-22)
- [R096-TESTS-23 · `tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md#implementation-acceptance-r096-tests-23)
- [R096-TESTS-24 · `tests/security/tenant_isolation.rs`](../../tests/security/tenant_isolation.contract.md#implementation-acceptance-r096-tests-24)
- [R096-TESTS-25 · `fuzz/fuzz_targets/numeric_parse.rs`](../../fuzz/fuzz_targets/numeric_parse.contract.md#implementation-acceptance-r096-tests-25)
- [R096-TESTS-26 · `examples/relational/src/main.rs`](../../examples/relational/src/main.contract.md#implementation-acceptance-r096-tests-26)
- [R096-TESTS-27 · `examples/vector/src/main.rs`](../../examples/vector/src/main.contract.md#implementation-acceptance-r096-tests-27)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L24: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L7: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L18: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L56: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L89: literal candidate | Review context |
| Serialization | L56: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L1: SamuelDB · Negative controls and acceptance evidence, round three | Review section |
| Testing | L1: SamuelDB · Negative controls and acceptance evidence, round three | Review section |
| Acceptance criteria | L1: SamuelDB · Negative controls and acceptance evidence, round three | Review section |
| Traceability | L20: Card register | Review section |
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
