---
document_id: "SDB-DOC-350E1B9F85BA46942035"
title: "SamuelDB · Complete implementation acceptance inventory"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/428-r097-complete-acceptance-inventory"
contract_level: 3
design_path: "docs/implementation/428-r097-complete-acceptance-inventory.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-350E1B9F85BA46942035-R166-01"]
test_ids: ["TEST-350E1B9F85BA46942035-0D83F6E12B","TEST-350E1B9F85BA46942035-R166-01"]
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "8fa4823f222bfc3c24779186f44a433b4552389434d46b70691181b255e86f8c"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "15facef67856ae9eecddb40cb4cb5779ff326d85778828c9187b6ff1f8fa356d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-350E1B9F85BA46942035-0D83F6E12B"]}}
paired_requirement_tests: [{"requirement":"REQ-350E1B9F85BA46942035-R166-01","test":"TEST-350E1B9F85BA46942035-R166-01","status":"NotRun"}]
---

# SamuelDB · Complete implementation acceptance inventory

**Revision 097 · design only.** The final batch adds one named acceptance case to each of the 201 planned source companions not covered by R094–096. This completes acceptance-card coverage of all **669 planned Rust files**, not test execution, verified implementation, or release readiness. The trace-only retired C SDK is not a planned build or test target.

## Acceptance packet

| Batch | Distinct planned files | Main evidence guide |
|---|---:|---|
| R094 | 151 | [Initial acceptance cases and verdicts](425-r094-implementation-acceptance-cards.md) |
| R095 | 159 | [Effect and evidence separation](426-r095-implementation-acceptance-evidence-round-two.md) |
| R096 | 158 | [Matched controls and refusal boundaries](427-r096-negative-controls-and-acceptance.md) |
| R097 | 201 | This register closes remaining file-level cases, with all new cards **NotRun**. |

Every file has one case in these four nonoverlapping batches. A case can complement earlier fixtures and may require multiple qualified observations; its presence is not coverage of all master clauses or a claim that the case can enter every deployment profile.

## First execution sequence

1. Follow the [first implementation handoff](416-r085-first-implementation-handoff.md), the [complete file handoff](419-r088-complete-file-implementation-handoff.md), and [paired authority interfaces](424-r093-complete-cross-module-handoff.md). Qualify the exact Safe Rust build and run inert dependency/admission checks before capability activation.
2. Implement and check canonical exact values, bounded ownership, deterministic snapshot capture, one-writer embedded staging and visible volatile outcome within G1-V. Explicit qualification and records for a synthetic durable D1C scope follow separately; storage cleanliness or file readability alone must not imply durable current authority.
3. Select optional workstreams only when their own prerequisites and test evidence allow activation. Validate wire roles, recovery proof, typed output and cleanup independently. Mature deployment behavior cannot be inferred from the native façade, test profile, or compile flag.
4. Report Pass/Fail/Incomplete/Unsupported/NotRun per exact card and profile based on the [required evidence](425-r094-implementation-acceptance-cards.md#evidence-record-and-verdicts). Keep original owner disposition separate from delivery success and do not turn uncertain cleanup into confirmed reclaim. No card has been run against an implemented SamuelDB engine in this pass.

The [master depth ledger](depth-audit/README.md), [design completion matrix](163-design-completion-matrix.md) and [Safe Rust policy](52-safe-rust-and-contract-governance.md) remain controlling. R097 completes the documentary acceptance inventory; P099/P100 and target/runtime qualification remain open.

## Final batch card register

### root

Authority, local lifecycle and cross-system decisions.

- [R097-ROOT-01 · `crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#implementation-acceptance-r097-root-01)
- [R097-ROOT-02 · `crates/samueldb-composition/src/ports/mod.rs`](../../crates/samueldb-composition/src/ports/mod.contract.md#implementation-acceptance-r097-root-02)
- [R097-ROOT-03 · `crates/samueldb-composition/src/profile/mod.rs`](../../crates/samueldb-composition/src/profile/mod.contract.md#implementation-acceptance-r097-root-03)
- [R097-ROOT-04 · `crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#implementation-acceptance-r097-root-04)
- [R097-ROOT-05 · `crates/samueldb-platform/src/lib.rs`](../../crates/samueldb-platform/src/lib.contract.md#implementation-acceptance-r097-root-05)
- [R097-ROOT-06 · `crates/samueldb-platform/src/platform.rs`](../../crates/samueldb-platform/src/platform.contract.md#implementation-acceptance-r097-root-06)
- [R097-ROOT-07 · `crates/samueldb-platform/src/processor.rs`](../../crates/samueldb-platform/src/processor.contract.md#implementation-acceptance-r097-root-07)
- [R097-ROOT-08 · `crates/samueldb-resource/src/lib.rs`](../../crates/samueldb-resource/src/lib.contract.md#implementation-acceptance-r097-root-08)
- [R097-ROOT-09 · `crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md#implementation-acceptance-r097-root-09)
- [R097-ROOT-10 · `crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#implementation-acceptance-r097-root-10)
- [R097-ROOT-11 · `crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md#implementation-acceptance-r097-root-11)
- [R097-ROOT-12 · `crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#implementation-acceptance-r097-root-12)
- [R097-ROOT-13 · `crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#implementation-acceptance-r097-root-13)
- [R097-ROOT-14 · `crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md#implementation-acceptance-r097-root-14)
- [R097-ROOT-15 · `crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#implementation-acceptance-r097-root-15)
- [R097-ROOT-16 · `crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md#implementation-acceptance-r097-root-16)
- [R097-ROOT-17 · `crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#implementation-acceptance-r097-root-17)
- [R097-ROOT-18 · `crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#implementation-acceptance-r097-root-18)
- [R097-ROOT-19 · `crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#implementation-acceptance-r097-root-19)
- [R097-ROOT-20 · `crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#implementation-acceptance-r097-root-20)
- [R097-ROOT-21 · `crates/samueldb-ingestion/src/lib.rs`](../../crates/samueldb-ingestion/src/lib.contract.md#implementation-acceptance-r097-root-21)
- [R097-ROOT-22 · `crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md#implementation-acceptance-r097-root-22)
- [R097-ROOT-23 · `crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md#implementation-acceptance-r097-root-23)
- [R097-ROOT-24 · `crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md#implementation-acceptance-r097-root-24)

### model

Exact value, canonical encoding and data model checks.

- [R097-MODEL-01 · `crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#implementation-acceptance-r097-model-01)
- [R097-MODEL-02 · `crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md#implementation-acceptance-r097-model-02)
- [R097-MODEL-03 · `crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#implementation-acceptance-r097-model-03)
- [R097-MODEL-04 · `crates/samueldb-model/src/domain_event.rs`](../../crates/samueldb-model/src/domain_event.contract.md#implementation-acceptance-r097-model-04)
- [R097-MODEL-05 · `crates/samueldb-model/src/event/mod.rs`](../../crates/samueldb-model/src/event/mod.contract.md#implementation-acceptance-r097-model-05)
- [R097-MODEL-06 · `crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md#implementation-acceptance-r097-model-06)
- [R097-MODEL-07 · `crates/samueldb-model/src/lib.rs`](../../crates/samueldb-model/src/lib.contract.md#implementation-acceptance-r097-model-07)
- [R097-MODEL-08 · `crates/samueldb-model/src/media/mod.rs`](../../crates/samueldb-model/src/media/mod.contract.md#implementation-acceptance-r097-model-08)
- [R097-MODEL-09 · `crates/samueldb-model/src/model.rs`](../../crates/samueldb-model/src/model.contract.md#implementation-acceptance-r097-model-09)
- [R097-MODEL-10 · `crates/samueldb-model/src/relational/mod.rs`](../../crates/samueldb-model/src/relational/mod.contract.md#implementation-acceptance-r097-model-10)
- [R097-MODEL-11 · `crates/samueldb-model/src/relational/table.rs`](../../crates/samueldb-model/src/relational/table.contract.md#implementation-acceptance-r097-model-11)
- [R097-MODEL-12 · `crates/samueldb-model/src/scientific/mod.rs`](../../crates/samueldb-model/src/scientific/mod.contract.md#implementation-acceptance-r097-model-12)
- [R097-MODEL-13 · `crates/samueldb-model/src/spatial/mod.rs`](../../crates/samueldb-model/src/spatial/mod.contract.md#implementation-acceptance-r097-model-13)
- [R097-MODEL-14 · `crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#implementation-acceptance-r097-model-14)
- [R097-MODEL-15 · `crates/samueldb-model/src/tensor/mod.rs`](../../crates/samueldb-model/src/tensor/mod.contract.md#implementation-acceptance-r097-model-15)
- [R097-MODEL-16 · `crates/samueldb-model/src/timeseries/mod.rs`](../../crates/samueldb-model/src/timeseries/mod.contract.md#implementation-acceptance-r097-model-16)
- [R097-MODEL-17 · `crates/samueldb-model/src/vector/mod.rs`](../../crates/samueldb-model/src/vector/mod.contract.md#implementation-acceptance-r097-model-17)
- [R097-MODEL-18 · `crates/samueldb-types/src/composite.rs`](../../crates/samueldb-types/src/composite.contract.md#implementation-acceptance-r097-model-18)
- [R097-MODEL-19 · `crates/samueldb-types/src/lib.rs`](../../crates/samueldb-types/src/lib.contract.md#implementation-acceptance-r097-model-19)
- [R097-MODEL-20 · `crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#implementation-acceptance-r097-model-20)
- [R097-MODEL-21 · `crates/samueldb-types/src/type_id.rs`](../../crates/samueldb-types/src/type_id.contract.md#implementation-acceptance-r097-model-21)
- [R097-MODEL-22 · `crates/samueldb-types/src/validation.rs`](../../crates/samueldb-types/src/validation.contract.md#implementation-acceptance-r097-model-22)
- [R097-MODEL-23 · `crates/samueldb-types/src/value.rs`](../../crates/samueldb-types/src/value.contract.md#implementation-acceptance-r097-model-23)
- [R097-MODEL-24 · `crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#implementation-acceptance-r097-model-24)
- [R097-MODEL-25 · `crates/samueldb-encoding/src/lib.rs`](../../crates/samueldb-encoding/src/lib.contract.md#implementation-acceptance-r097-model-25)

### storage

Storage, recovery and backup evidence.

- [R097-STORAGE-01 · `crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md#implementation-acceptance-r097-storage-01)
- [R097-STORAGE-02 · `crates/samueldb-cluster/src/health.rs`](../../crates/samueldb-cluster/src/health.contract.md#implementation-acceptance-r097-storage-02)
- [R097-STORAGE-03 · `crates/samueldb-cluster/src/lib.rs`](../../crates/samueldb-cluster/src/lib.contract.md#implementation-acceptance-r097-storage-03)
- [R097-STORAGE-04 · `crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md#implementation-acceptance-r097-storage-04)
- [R097-STORAGE-05 · `crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#implementation-acceptance-r097-storage-05)
- [R097-STORAGE-06 · `crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md#implementation-acceptance-r097-storage-06)
- [R097-STORAGE-07 · `crates/samueldb-distributed/src/consensus.rs`](../../crates/samueldb-distributed/src/consensus.contract.md#implementation-acceptance-r097-storage-07)
- [R097-STORAGE-08 · `crates/samueldb-distributed/src/lib.rs`](../../crates/samueldb-distributed/src/lib.contract.md#implementation-acceptance-r097-storage-08)
- [R097-STORAGE-09 · `crates/samueldb-distributed/src/rebalance.rs`](../../crates/samueldb-distributed/src/rebalance.contract.md#implementation-acceptance-r097-storage-09)
- [R097-STORAGE-10 · `crates/samueldb-distributed/src/shard.rs`](../../crates/samueldb-distributed/src/shard.contract.md#implementation-acceptance-r097-storage-10)
- [R097-STORAGE-11 · `crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#implementation-acceptance-r097-storage-11)
- [R097-STORAGE-12 · `crates/samueldb-replication/src/lib.rs`](../../crates/samueldb-replication/src/lib.contract.md#implementation-acceptance-r097-storage-12)
- [R097-STORAGE-13 · `crates/samueldb-replication/src/stream.rs`](../../crates/samueldb-replication/src/stream.contract.md#implementation-acceptance-r097-storage-13)
- [R097-STORAGE-14 · `crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md#implementation-acceptance-r097-storage-14)
- [R097-STORAGE-15 · `crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md#implementation-acceptance-r097-storage-15)
- [R097-STORAGE-16 · `crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#implementation-acceptance-r097-storage-16)
- [R097-STORAGE-17 · `crates/samueldb-storage-lsm/src/lib.rs`](../../crates/samueldb-storage-lsm/src/lib.contract.md#implementation-acceptance-r097-storage-17)
- [R097-STORAGE-18 · `crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#implementation-acceptance-r097-storage-18)
- [R097-STORAGE-19 · `crates/samueldb-storage-memory/src/lib.rs`](../../crates/samueldb-storage-memory/src/lib.contract.md#implementation-acceptance-r097-storage-19)
- [R097-STORAGE-20 · `crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#implementation-acceptance-r097-storage-20)
- [R097-STORAGE-21 · `crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#implementation-acceptance-r097-storage-21)
- [R097-STORAGE-22 · `crates/samueldb-cdc/src/change_record.rs`](../../crates/samueldb-cdc/src/change_record.contract.md#implementation-acceptance-r097-storage-22)
- [R097-STORAGE-23 · `crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md#implementation-acceptance-r097-storage-23)
- [R097-STORAGE-24 · `crates/samueldb-cdc/src/lib.rs`](../../crates/samueldb-cdc/src/lib.contract.md#implementation-acceptance-r097-storage-24)
- [R097-STORAGE-25 · `crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#implementation-acceptance-r097-storage-25)
- [R097-STORAGE-26 · `crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#implementation-acceptance-r097-storage-26)
- [R097-STORAGE-27 · `crates/samueldb-stream/src/lib.rs`](../../crates/samueldb-stream/src/lib.contract.md#implementation-acceptance-r097-storage-27)
- [R097-STORAGE-28 · `crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md#implementation-acceptance-r097-storage-28)
- [R097-STORAGE-29 · `crates/samueldb-stream/src/stream.rs`](../../crates/samueldb-stream/src/stream.contract.md#implementation-acceptance-r097-storage-29)
- [R097-STORAGE-30 · `crates/samueldb-sync/src/change.rs`](../../crates/samueldb-sync/src/change.contract.md#implementation-acceptance-r097-storage-30)
- [R097-STORAGE-31 · `crates/samueldb-sync/src/lib.rs`](../../crates/samueldb-sync/src/lib.contract.md#implementation-acceptance-r097-storage-31)
- [R097-STORAGE-32 · `crates/samueldb-sync/src/offline.rs`](../../crates/samueldb-sync/src/offline.contract.md#implementation-acceptance-r097-storage-32)

### query

Binding, query execution and index eligibility.

- [R097-QUERY-01 · `crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md#implementation-acceptance-r097-query-01)
- [R097-QUERY-02 · `crates/samueldb-adaptive/src/lib.rs`](../../crates/samueldb-adaptive/src/lib.contract.md#implementation-acceptance-r097-query-02)
- [R097-QUERY-03 · `crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#implementation-acceptance-r097-query-03)
- [R097-QUERY-04 · `crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#implementation-acceptance-r097-query-04)
- [R097-QUERY-05 · `crates/samueldb-catalog/src/lib.rs`](../../crates/samueldb-catalog/src/lib.contract.md#implementation-acceptance-r097-query-05)
- [R097-QUERY-06 · `crates/samueldb-index-api/src/lib.rs`](../../crates/samueldb-index-api/src/lib.contract.md#implementation-acceptance-r097-query-06)
- [R097-QUERY-07 · `crates/samueldb-index-api/src/index.rs`](../../crates/samueldb-index-api/src/index.contract.md#implementation-acceptance-r097-query-07)
- [R097-QUERY-08 · `crates/samueldb-schema/src/lib.rs`](../../crates/samueldb-schema/src/lib.contract.md#implementation-acceptance-r097-query-08)
- [R097-QUERY-09 · `crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#implementation-acceptance-r097-query-09)
- [R097-QUERY-10 · `crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#implementation-acceptance-r097-query-10)
- [R097-QUERY-11 · `crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#implementation-acceptance-r097-query-11)
- [R097-QUERY-12 · `crates/samueldb-query/src/execution/mod.rs`](../../crates/samueldb-query/src/execution/mod.contract.md#implementation-acceptance-r097-query-12)
- [R097-QUERY-13 · `crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#implementation-acceptance-r097-query-13)
- [R097-QUERY-14 · `crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#implementation-acceptance-r097-query-14)
- [R097-QUERY-15 · `crates/samueldb-query/src/language/document/mod.rs`](../../crates/samueldb-query/src/language/document/mod.contract.md#implementation-acceptance-r097-query-15)
- [R097-QUERY-16 · `crates/samueldb-query/src/language/graph/mod.rs`](../../crates/samueldb-query/src/language/graph/mod.contract.md#implementation-acceptance-r097-query-16)
- [R097-QUERY-17 · `crates/samueldb-query/src/language/mod.rs`](../../crates/samueldb-query/src/language/mod.contract.md#implementation-acceptance-r097-query-17)
- [R097-QUERY-18 · `crates/samueldb-query/src/language/sql/ast.rs`](../../crates/samueldb-query/src/language/sql/ast.contract.md#implementation-acceptance-r097-query-18)
- [R097-QUERY-19 · `crates/samueldb-query/src/language/sql/mod.rs`](../../crates/samueldb-query/src/language/sql/mod.contract.md#implementation-acceptance-r097-query-19)
- [R097-QUERY-20 · `crates/samueldb-query/src/language/sql/parser.rs`](../../crates/samueldb-query/src/language/sql/parser.contract.md#implementation-acceptance-r097-query-20)
- [R097-QUERY-21 · `crates/samueldb-query/src/language/timeseries/mod.rs`](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#implementation-acceptance-r097-query-21)
- [R097-QUERY-22 · `crates/samueldb-query/src/language/vector/mod.rs`](../../crates/samueldb-query/src/language/vector/mod.contract.md#implementation-acceptance-r097-query-22)
- [R097-QUERY-23 · `crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#implementation-acceptance-r097-query-23)
- [R097-QUERY-24 · `crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md#implementation-acceptance-r097-query-24)
- [R097-QUERY-25 · `crates/samueldb-query/src/optimizer/mod.rs`](../../crates/samueldb-query/src/optimizer/mod.contract.md#implementation-acceptance-r097-query-25)
- [R097-QUERY-26 · `crates/samueldb-query/src/optimizer/rules.rs`](../../crates/samueldb-query/src/optimizer/rules.contract.md#implementation-acceptance-r097-query-26)
- [R097-QUERY-27 · `crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md#implementation-acceptance-r097-query-27)
- [R097-QUERY-28 · `crates/samueldb-query/src/profile.rs`](../../crates/samueldb-query/src/profile.contract.md#implementation-acceptance-r097-query-28)
- [R097-QUERY-29 · `crates/samueldb-query/src/reproducibility.rs`](../../crates/samueldb-query/src/reproducibility.contract.md#implementation-acceptance-r097-query-29)
- [R097-QUERY-30 · `crates/samueldb-query/src/retrieval.rs`](../../crates/samueldb-query/src/retrieval.contract.md#implementation-acceptance-r097-query-30)
- [R097-QUERY-31 · `crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md#implementation-acceptance-r097-query-31)

### language

Native language and typed frontend acceptance.

- [R097-LANGUAGE-01 · `crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#implementation-acceptance-r097-language-01)
- [R097-LANGUAGE-02 · `crates/languages/samueldb-language-api/src/lib.rs`](../../crates/languages/samueldb-language-api/src/lib.contract.md#implementation-acceptance-r097-language-02)
- [R097-LANGUAGE-03 · `crates/languages/samueldb-language-api/src/surface/expression.rs`](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#implementation-acceptance-r097-language-03)
- [R097-LANGUAGE-04 · `crates/languages/samueldb-language-api/src/surface/graph.rs`](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#implementation-acceptance-r097-language-04)
- [R097-LANGUAGE-05 · `crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#implementation-acceptance-r097-language-05)
- [R097-LANGUAGE-06 · `crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#implementation-acceptance-r097-language-06)
- [R097-LANGUAGE-07 · `crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#implementation-acceptance-r097-language-07)
- [R097-LANGUAGE-08 · `crates/languages/samueldb-language-api/src/surface/mod.rs`](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#implementation-acceptance-r097-language-08)
- [R097-LANGUAGE-09 · `crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#implementation-acceptance-r097-language-09)
- [R097-LANGUAGE-10 · `crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#implementation-acceptance-r097-language-10)
- [R097-LANGUAGE-11 · `crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#implementation-acceptance-r097-language-11)
- [R097-LANGUAGE-12 · `crates/languages/samueldb-language-api/src/surface/tensor_slice.rs`](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#implementation-acceptance-r097-language-12)
- [R097-LANGUAGE-13 · `crates/languages/samueldb-language-api/src/surface/time_series.rs`](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#implementation-acceptance-r097-language-13)
- [R097-LANGUAGE-14 · `crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#implementation-acceptance-r097-language-14)
- [R097-LANGUAGE-15 · `crates/languages/samueldb-sdl/src/ast/mod.rs`](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#implementation-acceptance-r097-language-15)
- [R097-LANGUAGE-16 · `crates/languages/samueldb-sdl/src/ast/statement.rs`](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#implementation-acceptance-r097-language-16)
- [R097-LANGUAGE-17 · `crates/languages/samueldb-sdl/src/ast/write.rs`](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#implementation-acceptance-r097-language-17)
- [R097-LANGUAGE-18 · `crates/languages/samueldb-sdl/src/lexer/mod.rs`](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#implementation-acceptance-r097-language-18)
- [R097-LANGUAGE-19 · `crates/languages/samueldb-sdl/src/lib.rs`](../../crates/languages/samueldb-sdl/src/lib.contract.md#implementation-acceptance-r097-language-19)
- [R097-LANGUAGE-20 · `crates/languages/samueldb-sdl/src/lowering/write.rs`](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#implementation-acceptance-r097-language-20)
- [R097-LANGUAGE-21 · `crates/languages/samueldb-sdl/src/parser/document_read.rs`](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#implementation-acceptance-r097-language-21)
- [R097-LANGUAGE-22 · `crates/languages/samueldb-sdl/src/parser/expression.rs`](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#implementation-acceptance-r097-language-22)
- [R097-LANGUAGE-23 · `crates/languages/samueldb-sdl/src/parser/key_lookup.rs`](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#implementation-acceptance-r097-language-23)
- [R097-LANGUAGE-24 · `crates/languages/samueldb-sdl/src/parser/media_read.rs`](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#implementation-acceptance-r097-language-24)
- [R097-LANGUAGE-25 · `crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#implementation-acceptance-r097-language-25)
- [R097-LANGUAGE-26 · `crates/languages/samueldb-sdl/src/parser/mod.rs`](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#implementation-acceptance-r097-language-26)
- [R097-LANGUAGE-27 · `crates/languages/samueldb-sdl/src/parser/policy.rs`](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#implementation-acceptance-r097-language-27)
- [R097-LANGUAGE-28 · `crates/languages/samueldb-sdl/src/parser/spatial.rs`](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#implementation-acceptance-r097-language-28)
- [R097-LANGUAGE-29 · `crates/languages/samueldb-sdl/src/parser/subscription.rs`](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#implementation-acceptance-r097-language-29)
- [R097-LANGUAGE-30 · `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs`](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#implementation-acceptance-r097-language-30)
- [R097-LANGUAGE-31 · `crates/languages/samueldb-sdl/src/parser/time_series.rs`](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#implementation-acceptance-r097-language-31)
- [R097-LANGUAGE-32 · `crates/languages/samueldb-sdl/src/parser/vector_search.rs`](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#implementation-acceptance-r097-language-32)
- [R097-LANGUAGE-33 · `crates/languages/samueldb-sdl/src/parser/write.rs`](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#implementation-acceptance-r097-language-33)

### ops

Operational interface and authorization controls.

- [R097-OPS-01 · `crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#implementation-acceptance-r097-ops-01)
- [R097-OPS-02 · `crates/samueldb-cli/src/lib.rs`](../../crates/samueldb-cli/src/lib.contract.md#implementation-acceptance-r097-ops-02)
- [R097-OPS-03 · `crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#implementation-acceptance-r097-ops-03)
- [R097-OPS-04 · `crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#implementation-acceptance-r097-ops-04)
- [R097-OPS-05 · `crates/samueldb-error/src/diagnostic.rs`](../../crates/samueldb-error/src/diagnostic.contract.md#implementation-acceptance-r097-ops-05)
- [R097-OPS-06 · `crates/samueldb-error/src/error.rs`](../../crates/samueldb-error/src/error.contract.md#implementation-acceptance-r097-ops-06)
- [R097-OPS-07 · `crates/samueldb-error/src/error_category.rs`](../../crates/samueldb-error/src/error_category.contract.md#implementation-acceptance-r097-ops-07)
- [R097-OPS-08 · `crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#implementation-acceptance-r097-ops-08)
- [R097-OPS-09 · `crates/samueldb-error/src/error_context.rs`](../../crates/samueldb-error/src/error_context.contract.md#implementation-acceptance-r097-ops-09)
- [R097-OPS-10 · `crates/samueldb-error/src/lib.rs`](../../crates/samueldb-error/src/lib.contract.md#implementation-acceptance-r097-ops-10)
- [R097-OPS-11 · `crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#implementation-acceptance-r097-ops-11)
- [R097-OPS-12 · `crates/samueldb-extension-api/src/lib.rs`](../../crates/samueldb-extension-api/src/lib.contract.md#implementation-acceptance-r097-ops-12)
- [R097-OPS-13 · `crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#implementation-acceptance-r097-ops-13)
- [R097-OPS-14 · `crates/samueldb-governance/src/lib.rs`](../../crates/samueldb-governance/src/lib.contract.md#implementation-acceptance-r097-ops-14)
- [R097-OPS-15 · `crates/samueldb-observability/src/diagnostics.rs`](../../crates/samueldb-observability/src/diagnostics.contract.md#implementation-acceptance-r097-ops-15)
- [R097-OPS-16 · `crates/samueldb-observability/src/lib.rs`](../../crates/samueldb-observability/src/lib.contract.md#implementation-acceptance-r097-ops-16)
- [R097-OPS-17 · `crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#implementation-acceptance-r097-ops-17)
- [R097-OPS-18 · `crates/samueldb-protocol/src/lib.rs`](../../crates/samueldb-protocol/src/lib.contract.md#implementation-acceptance-r097-ops-18)
- [R097-OPS-19 · `crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#implementation-acceptance-r097-ops-19)
- [R097-OPS-20 · `crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md#implementation-acceptance-r097-ops-20)
- [R097-OPS-21 · `crates/samueldb-registry/src/lib.rs`](../../crates/samueldb-registry/src/lib.contract.md#implementation-acceptance-r097-ops-21)
- [R097-OPS-22 · `crates/samueldb-registry/src/negotiation.rs`](../../crates/samueldb-registry/src/negotiation.contract.md#implementation-acceptance-r097-ops-22)
- [R097-OPS-23 · `crates/samueldb-security/src/authorization.rs`](../../crates/samueldb-security/src/authorization.contract.md#implementation-acceptance-r097-ops-23)
- [R097-OPS-24 · `crates/samueldb-security/src/classification.rs`](../../crates/samueldb-security/src/classification.contract.md#implementation-acceptance-r097-ops-24)
- [R097-OPS-25 · `crates/samueldb-security/src/key_registry.rs`](../../crates/samueldb-security/src/key_registry.contract.md#implementation-acceptance-r097-ops-25)
- [R097-OPS-26 · `crates/samueldb-security/src/lib.rs`](../../crates/samueldb-security/src/lib.contract.md#implementation-acceptance-r097-ops-26)
- [R097-OPS-27 · `crates/samueldb-security/src/permission.rs`](../../crates/samueldb-security/src/permission.contract.md#implementation-acceptance-r097-ops-27)
- [R097-OPS-28 · `crates/samueldb-security/src/policy.rs`](../../crates/samueldb-security/src/policy.contract.md#implementation-acceptance-r097-ops-28)
- [R097-OPS-29 · `crates/samueldb-security/src/policy_expression.rs`](../../crates/samueldb-security/src/policy_expression.contract.md#implementation-acceptance-r097-ops-29)
- [R097-OPS-30 · `crates/samueldb-security/src/principal.rs`](../../crates/samueldb-security/src/principal.contract.md#implementation-acceptance-r097-ops-30)
- [R097-OPS-31 · `crates/samueldb-security/src/privacy.rs`](../../crates/samueldb-security/src/privacy.contract.md#implementation-acceptance-r097-ops-31)
- [R097-OPS-32 · `crates/samueldb-server/src/connection.rs`](../../crates/samueldb-server/src/connection.contract.md#implementation-acceptance-r097-ops-32)
- [R097-OPS-33 · `crates/samueldb-server/src/lib.rs`](../../crates/samueldb-server/src/lib.contract.md#implementation-acceptance-r097-ops-33)
- [R097-OPS-34 · `crates/samueldb-server/src/server.rs`](../../crates/samueldb-server/src/server.contract.md#implementation-acceptance-r097-ops-34)
- [R097-OPS-35 · `crates/samueldb-server/src/session.rs`](../../crates/samueldb-server/src/session.contract.md#implementation-acceptance-r097-ops-35)
- [R097-OPS-36 · `sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#implementation-acceptance-r097-ops-36)

### tests

Independent deterministic fixture controls.

- [R097-TESTS-01 · `examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#implementation-acceptance-r097-tests-01)
- [R097-TESTS-02 · `examples/backup_restore/src/main.rs`](../../examples/backup_restore/src/main.contract.md#implementation-acceptance-r097-tests-02)
- [R097-TESTS-03 · `examples/document/src/main.rs`](../../examples/document/src/main.contract.md#implementation-acceptance-r097-tests-03)
- [R097-TESTS-04 · `examples/graph/src/main.rs`](../../examples/graph/src/main.contract.md#implementation-acceptance-r097-tests-04)
- [R097-TESTS-05 · `examples/transactions/src/main.rs`](../../examples/transactions/src/main.contract.md#implementation-acceptance-r097-tests-05)
- [R097-TESTS-06 · `fuzz/fuzz_targets/protocol_decode.rs`](../../fuzz/fuzz_targets/protocol_decode.contract.md#implementation-acceptance-r097-tests-06)
- [R097-TESTS-07 · `fuzz/fuzz_targets/schema_parse.rs`](../../fuzz/fuzz_targets/schema_parse.contract.md#implementation-acceptance-r097-tests-07)
- [R097-TESTS-08 · `tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#implementation-acceptance-r097-tests-08)
- [R097-TESTS-09 · `tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#implementation-acceptance-r097-tests-09)
- [R097-TESTS-10 · `tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#implementation-acceptance-r097-tests-10)
- [R097-TESTS-11 · `tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#implementation-acceptance-r097-tests-11)
- [R097-TESTS-12 · `tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md#implementation-acceptance-r097-tests-12)
- [R097-TESTS-13 · `tests/integration/portability.rs`](../../tests/integration/portability.contract.md#implementation-acceptance-r097-tests-13)
- [R097-TESTS-14 · `tests/integration/repartitioning_maintenance_and_signals.rs`](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#implementation-acceptance-r097-tests-14)
- [R097-TESTS-15 · `tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#implementation-acceptance-r097-tests-15)
- [R097-TESTS-16 · `tests/integration/security_isolation.rs`](../../tests/integration/security_isolation.contract.md#implementation-acceptance-r097-tests-16)
- [R097-TESTS-17 · `tests/integration/storage_reorganization_and_repair.rs`](../../tests/integration/storage_reorganization_and_repair.contract.md#implementation-acceptance-r097-tests-17)
- [R097-TESTS-18 · `tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#implementation-acceptance-r097-tests-18)
- [R097-TESTS-19 · `tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md#implementation-acceptance-r097-tests-19)
- [R097-TESTS-20 · `tests/security/authorization.rs`](../../tests/security/authorization.contract.md#implementation-acceptance-r097-tests-20)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Ownership | L18: literal candidate | Review context |
| Does not own | L19: literal candidate | Review context |
| Requirements | L19: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L18: literal candidate | Review context |
| Data model | L20: literal candidate | Review context |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | L20: literal candidate | Review context |
| Integration | L18: literal candidate | Review context |
| Concurrency | L19: literal candidate | Review context |
| Scalability | L19: literal candidate | Review context |
| Determinism | L19: literal candidate | Review context |
| Resource safety | L20: literal candidate | Review context |
| Security | L18: literal candidate | Review context |
| Errors | L21: literal candidate | Review context |
| Recovery | L20: literal candidate | Review context |
| Serialization | L20: literal candidate | Review context |
| Compatibility | L14: literal candidate | Review context |
| Observability | L20: literal candidate | Review context |
| Testing | L1: SamuelDB · Complete implementation acceptance inventory | Review section |
| Acceptance criteria | L1: SamuelDB · Complete implementation acceptance inventory | Review section |
| Traceability | L25: Final batch card register | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-350E1B9F85BA46942035-0D83F6E12B | 5 | evidence_group |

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
| Acceptance evidence | L6–16, Acceptance packet; L8: &#124; Batch &#124; Distinct planned files &#124; Main evidence guide &#124;; existing IDs TEST-350E1B9F85BA46942035-0D83F6E12B | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Rev166 design scope reconciliation only. Acceptance inventory MUST distinguish a source-path card from proof that the currently selected profile executed or passed its own cases; historical planned counts do not qualify newer candidate gates. Existing byte assignments and activation are unchanged.

Controlling design references: [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md).

**REQ-350E1B9F85BA46942035-R166-01.** Acceptance inventory MUST distinguish a source-path card from proof that the currently selected profile executed or passed its own cases; historical planned counts do not qualify newer candidate gates.

**TEST-350E1B9F85BA46942035-R166-01 (NotRun; verifies REQ-350E1B9F85BA46942035-R166-01).** Show full file-level design cards but no executed G1-V query or mode-3 archive tests. Report card coverage and both candidate verification states separately as NotRun.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
