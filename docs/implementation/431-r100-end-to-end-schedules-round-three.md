---
document_id: "SDB-DOC-C03870FC7E31392A7CB2"
title: "SamuelDB · End-to-end schedules, round three"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/431-r100-end-to-end-schedules-round-three"
contract_level: 3
design_path: "docs/implementation/431-r100-end-to-end-schedules-round-three.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "7d0558d90b0d9f1bd6b48fc957d6be2ab4dec55085e0e5cd054e15e2411e0205"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4e91cf2724a1331e5173a95bf06111021448e3df23e1f0b10c3b06eaa92d029a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · End-to-end schedules, round three

**Revision 100 · design only.** Adds 48 new three-role scenarios across 144 existing companion contracts. Three nonoverlapping schedule batches now cover 144 scenarios across 432 distinct files. These deterministic controls are documented and **NotRun**; they do not qualify Rust, storage media, operators, cryptography or deployment.

## Useful chains to execute after foundational prerequisites

| Schedule | Start → boundary → independently checked result |
|---|---|
| T01 | Reserve separately metered resources, interrupt at downstream credit, retain measured work while releasing held capacity. |
| T02 | Publish a tombstone under a pinned reader; block reclamation until all applicable floors permit it. |
| T03 | Roll back a savepoint without forgetting a still-used predicate; reject a resulting phantom conflict. |
| T04 | Keep a snapshot-tail ACK behind actual delivery; expiry releases only the session's pin. |
| T05 | Change residency policy after proposal construction; stale placement cannot copy or move ownership. |
| T06 | Stage a replica repair, invalidate the adoption fence, and keep lag evidence tied to the applied frontier. |
| T07 | Refuse equal-row-count migration if a declared decimal scale is lost. |
| T08 | Deliver an extraction result for the prior asset revision and prevent stale lineage publication. |

## Phase controls

Use a single immutable fixture identity and explicit owner checkpoint for each of the three steps. Pair a positive control with one missing, stale or interrupted boundary. Record original intent, current scope, verified physical/effect evidence, public outcome and actual retained or released resources separately. When a fixture loses a reply, verify any original decision independently rather than treating the client error as a no-effect proof.

Use the [first end-to-end schedules and execution protocol](429-r098-end-to-end-implementation-schedules.md), the [round-two schedules](430-r099-end-to-end-schedules-round-two.md), the [complete acceptance inventory](428-r097-complete-acceptance-inventory.md), and [the first build sequence](416-r085-first-implementation-handoff.md). Build proof remains per named Safe Rust target/profile, not by inference from documentation or healthy optional facilities. The pinned source, master ledger, format and profile definitions remain unchanged. Runtime qualification and P099/P100 are not closed here.

## Scenario register

## Authority, transactions and cross-owner release

### T01

1. [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#end-to-end-schedule-r100-t01-1)
2. [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#end-to-end-schedule-r100-t01-2)
3. [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#end-to-end-schedule-r100-t01-3)

### T02

1. [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#end-to-end-schedule-r100-t02-1)
2. [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#end-to-end-schedule-r100-t02-2)
3. [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#end-to-end-schedule-r100-t02-3)

### T03

1. [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md#end-to-end-schedule-r100-t03-1)
2. [`crates/samueldb-mvcc/src/conflict.rs`](../../crates/samueldb-mvcc/src/conflict.contract.md#end-to-end-schedule-r100-t03-2)
3. [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#end-to-end-schedule-r100-t03-3)

### T04

1. [`crates/samueldb-cdc/src/change_feed.rs`](../../crates/samueldb-cdc/src/change_feed.contract.md#end-to-end-schedule-r100-t04-1)
2. [`crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md#end-to-end-schedule-r100-t04-2)
3. [`crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#end-to-end-schedule-r100-t04-3)

### T05

1. [`crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md#end-to-end-schedule-r100-t05-1)
2. [`crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#end-to-end-schedule-r100-t05-2)
3. [`crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#end-to-end-schedule-r100-t05-3)

### T06

1. [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#end-to-end-schedule-r100-t06-1)
2. [`crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#end-to-end-schedule-r100-t06-2)
3. [`crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#end-to-end-schedule-r100-t06-3)

### T07

1. [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#end-to-end-schedule-r100-t07-1)
2. [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#end-to-end-schedule-r100-t07-2)
3. [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#end-to-end-schedule-r100-t07-3)

### T08

1. [`crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md#end-to-end-schedule-r100-t08-1)
2. [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#end-to-end-schedule-r100-t08-2)
3. [`crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#end-to-end-schedule-r100-t08-3)

## Canonical values and model-level provenance

### N01

1. [`crates/samueldb-types/src/value.rs`](../../crates/samueldb-types/src/value.contract.md#end-to-end-schedule-r100-n01-1)
2. [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#end-to-end-schedule-r100-n01-2)
3. [`crates/samueldb-numeric/src/parsing.rs`](../../crates/samueldb-numeric/src/parsing.contract.md#end-to-end-schedule-r100-n01-3)

### N02

1. [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#end-to-end-schedule-r100-n02-1)
2. [`crates/samueldb-numeric/src/bigfloat.rs`](../../crates/samueldb-numeric/src/bigfloat.contract.md#end-to-end-schedule-r100-n02-2)
3. [`crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#end-to-end-schedule-r100-n02-3)

### N03

1. [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#end-to-end-schedule-r100-n03-1)
2. [`crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#end-to-end-schedule-r100-n03-2)
3. [`crates/samueldb-numeric/src/complex.rs`](../../crates/samueldb-numeric/src/complex.contract.md#end-to-end-schedule-r100-n03-3)

### N04

1. [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#end-to-end-schedule-r100-n04-1)
2. [`crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md#end-to-end-schedule-r100-n04-2)
3. [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#end-to-end-schedule-r100-n04-3)

### N05

1. [`crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md#end-to-end-schedule-r100-n05-1)
2. [`crates/samueldb-model/src/key_value/entry.rs`](../../crates/samueldb-model/src/key_value/entry.contract.md#end-to-end-schedule-r100-n05-2)
3. [`crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md#end-to-end-schedule-r100-n05-3)

### N06

1. [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#end-to-end-schedule-r100-n06-1)
2. [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#end-to-end-schedule-r100-n06-2)
3. [`crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#end-to-end-schedule-r100-n06-3)

### N07

1. [`crates/samueldb-model/src/tensor/mod.rs`](../../crates/samueldb-model/src/tensor/mod.contract.md#end-to-end-schedule-r100-n07-1)
2. [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#end-to-end-schedule-r100-n07-2)
3. [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#end-to-end-schedule-r100-n07-3)

### N08

1. [`crates/samueldb-types/src/type_version.rs`](../../crates/samueldb-types/src/type_version.contract.md#end-to-end-schedule-r100-n08-1)
2. [`crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#end-to-end-schedule-r100-n08-2)
3. [`crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#end-to-end-schedule-r100-n08-3)

## Physical proof, restart and artifact custody

### S01

1. [`crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#end-to-end-schedule-r100-s01-1)
2. [`crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#end-to-end-schedule-r100-s01-2)
3. [`crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#end-to-end-schedule-r100-s01-3)

### S02

1. [`crates/samueldb-storage-native/src/allocator.rs`](../../crates/samueldb-storage-native/src/allocator.contract.md#end-to-end-schedule-r100-s02-1)
2. [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#end-to-end-schedule-r100-s02-2)
3. [`crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#end-to-end-schedule-r100-s02-3)

### S03

1. [`crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#end-to-end-schedule-r100-s03-1)
2. [`crates/samueldb-storage-native/src/file.rs`](../../crates/samueldb-storage-native/src/file.contract.md#end-to-end-schedule-r100-s03-2)
3. [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#end-to-end-schedule-r100-s03-3)

### S04

1. [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#end-to-end-schedule-r100-s04-1)
2. [`crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#end-to-end-schedule-r100-s04-2)
3. [`crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md#end-to-end-schedule-r100-s04-3)

### S05

1. [`crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md#end-to-end-schedule-r100-s05-1)
2. [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#end-to-end-schedule-r100-s05-2)
3. [`crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md#end-to-end-schedule-r100-s05-3)

### S06

1. [`crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md#end-to-end-schedule-r100-s06-1)
2. [`crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md#end-to-end-schedule-r100-s06-2)
3. [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#end-to-end-schedule-r100-s06-3)

### S07

1. [`crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#end-to-end-schedule-r100-s07-1)
2. [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#end-to-end-schedule-r100-s07-2)
3. [`crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#end-to-end-schedule-r100-s07-3)

### S08

1. [`crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#end-to-end-schedule-r100-s08-1)
2. [`crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#end-to-end-schedule-r100-s08-2)
3. [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#end-to-end-schedule-r100-s08-3)

## Bound queries, deterministic execution and derived work

### Q01

1. [`crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#end-to-end-schedule-r100-q01-1)
2. [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#end-to-end-schedule-r100-q01-2)
3. [`crates/samueldb-query/src/execution/historical.rs`](../../crates/samueldb-query/src/execution/historical.contract.md#end-to-end-schedule-r100-q01-3)

### Q02

1. [`crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#end-to-end-schedule-r100-q02-1)
2. [`crates/samueldb-query/src/language/graph/mod.rs`](../../crates/samueldb-query/src/language/graph/mod.contract.md#end-to-end-schedule-r100-q02-2)
3. [`crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#end-to-end-schedule-r100-q02-3)

### Q03

1. [`crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#end-to-end-schedule-r100-q03-1)
2. [`crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#end-to-end-schedule-r100-q03-2)
3. [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#end-to-end-schedule-r100-q03-3)

### Q04

1. [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#end-to-end-schedule-r100-q04-1)
2. [`crates/samueldb-index-btree/src/lib.rs`](../../crates/samueldb-index-btree/src/lib.contract.md#end-to-end-schedule-r100-q04-2)
3. [`crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#end-to-end-schedule-r100-q04-3)

### Q05

1. [`crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#end-to-end-schedule-r100-q05-1)
2. [`crates/samueldb-query/src/optimizer/mod.rs`](../../crates/samueldb-query/src/optimizer/mod.contract.md#end-to-end-schedule-r100-q05-2)
3. [`crates/samueldb-query/src/reproducibility.rs`](../../crates/samueldb-query/src/reproducibility.contract.md#end-to-end-schedule-r100-q05-3)

### Q06

1. [`crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#end-to-end-schedule-r100-q06-1)
2. [`crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#end-to-end-schedule-r100-q06-2)
3. [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#end-to-end-schedule-r100-q06-3)

### Q07

1. [`crates/languages/samueldb-sdl/src/parser/document_read.rs`](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#end-to-end-schedule-r100-q07-1)
2. [`crates/samueldb-query/src/language/document/mod.rs`](../../crates/samueldb-query/src/language/document/mod.contract.md#end-to-end-schedule-r100-q07-2)
3. [`crates/samueldb-query/src/execution/document_path.rs`](../../crates/samueldb-query/src/execution/document_path.contract.md#end-to-end-schedule-r100-q07-3)

### Q08

1. [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#end-to-end-schedule-r100-q08-1)
2. [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#end-to-end-schedule-r100-q08-2)
3. [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#end-to-end-schedule-r100-q08-3)

## Operational authority and outward delivery

### O01

1. [`crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#end-to-end-schedule-r100-o01-1)
2. [`crates/samueldb-config/src/loader.rs`](../../crates/samueldb-config/src/loader.contract.md#end-to-end-schedule-r100-o01-2)
3. [`crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md#end-to-end-schedule-r100-o01-3)

### O02

1. [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#end-to-end-schedule-r100-o02-1)
2. [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#end-to-end-schedule-r100-o02-2)
3. [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#end-to-end-schedule-r100-o02-3)

### O03

1. [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#end-to-end-schedule-r100-o03-1)
2. [`crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#end-to-end-schedule-r100-o03-2)
3. [`crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#end-to-end-schedule-r100-o03-3)

### O04

1. [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#end-to-end-schedule-r100-o04-1)
2. [`crates/samueldb-registry/src/negotiation.rs`](../../crates/samueldb-registry/src/negotiation.contract.md#end-to-end-schedule-r100-o04-2)
3. [`crates/samueldb-registry/src/registry.rs`](../../crates/samueldb-registry/src/registry.contract.md#end-to-end-schedule-r100-o04-3)

### O05

1. [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#end-to-end-schedule-r100-o05-1)
2. [`crates/samueldb-observability/src/redaction.rs`](../../crates/samueldb-observability/src/redaction.contract.md#end-to-end-schedule-r100-o05-2)
3. [`crates/samueldb-observability/src/diagnostics.rs`](../../crates/samueldb-observability/src/diagnostics.contract.md#end-to-end-schedule-r100-o05-3)

### O06

1. [`crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#end-to-end-schedule-r100-o06-1)
2. [`crates/samueldb-security/src/classification.rs`](../../crates/samueldb-security/src/classification.contract.md#end-to-end-schedule-r100-o06-2)
3. [`crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#end-to-end-schedule-r100-o06-3)

### O07

1. [`crates/samueldb-security/src/key_registry.rs`](../../crates/samueldb-security/src/key_registry.contract.md#end-to-end-schedule-r100-o07-1)
2. [`crates/samueldb-security/src/key_management.rs`](../../crates/samueldb-security/src/key_management.contract.md#end-to-end-schedule-r100-o07-2)
3. [`crates/samueldb-security/src/encryption.rs`](../../crates/samueldb-security/src/encryption.contract.md#end-to-end-schedule-r100-o07-3)

### O08

1. [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#end-to-end-schedule-r100-o08-1)
2. [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#end-to-end-schedule-r100-o08-2)
3. [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#end-to-end-schedule-r100-o08-3)

## Independent test controls and observation

### V01

1. [`examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#end-to-end-schedule-r100-v01-1)
2. [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#end-to-end-schedule-r100-v01-2)
3. [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#end-to-end-schedule-r100-v01-3)

### V02

1. [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#end-to-end-schedule-r100-v02-1)
2. [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#end-to-end-schedule-r100-v02-2)
3. [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#end-to-end-schedule-r100-v02-3)

### V03

1. [`fuzz/fuzz_targets/protocol_decode.rs`](../../fuzz/fuzz_targets/protocol_decode.contract.md#end-to-end-schedule-r100-v03-1)
2. [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#end-to-end-schedule-r100-v03-2)
3. [`tests/security/malformed_inputs.rs`](../../tests/security/malformed_inputs.contract.md#end-to-end-schedule-r100-v03-3)

### V04

1. [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#end-to-end-schedule-r100-v04-1)
2. [`tests/integration/typed_document_patch.rs`](../../tests/integration/typed_document_patch.contract.md#end-to-end-schedule-r100-v04-2)
3. [`examples/document/src/main.rs`](../../examples/document/src/main.contract.md#end-to-end-schedule-r100-v04-3)

### V05

1. [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#end-to-end-schedule-r100-v05-1)
2. [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#end-to-end-schedule-r100-v05-2)
3. [`tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md#end-to-end-schedule-r100-v05-3)

### V06

1. [`tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md#end-to-end-schedule-r100-v06-1)
2. [`tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#end-to-end-schedule-r100-v06-2)
3. [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#end-to-end-schedule-r100-v06-3)

### V07

1. [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#end-to-end-schedule-r100-v07-1)
2. [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md#end-to-end-schedule-r100-v07-2)
3. [`crates/samueldb-testkit/src/property.rs`](../../crates/samueldb-testkit/src/property.contract.md#end-to-end-schedule-r100-v07-3)

### V08

1. [`tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md#end-to-end-schedule-r100-v08-1)
2. [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#end-to-end-schedule-r100-v08-2)
3. [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#end-to-end-schedule-r100-v08-3)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L20: literal candidate | Review context |
| Ownership | L26: Authority, transactions and cross-owner release | Review section |
| Does not own | L26: Authority, transactions and cross-owner release | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L5: Useful chains to execute after foundational prerequisites | Review section |
| Data model | L20: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L226: Operational authority and outward delivery | Review section |
| Integration | L22: literal candidate | Review context |
| Concurrency | L44: literal candidate | Review context |
| Scalability | L30: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L30: literal candidate | Review context |
| Security | L20: literal candidate | Review context |
| Errors | L20: literal candidate | Review context |
| Recovery | L173: literal candidate | Review context |
| Serialization | L22: literal candidate | Review context |
| Compatibility | L22: literal candidate | Review context |
| Observability | L20: literal candidate | Review context |
| Testing | L276: Independent test controls and observation | Review section |
| Acceptance criteria | L22: literal candidate | Review context |
| Traceability | L24: Scenario register | Review section |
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
