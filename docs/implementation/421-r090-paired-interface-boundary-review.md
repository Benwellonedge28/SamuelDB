---
document_id: "SDB-DOC-7DCCC1BD324ADB0FEB64"
title: "SamuelDB · Paired interface boundary review"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/421-r090-paired-interface-boundary-review"
contract_level: 3
design_path: "docs/implementation/421-r090-paired-interface-boundary-review.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F02","F03","F04","F05","F06","F07","F08","F09","F10","F11","F12","F13","F14","F15"]
prior_document_sha256: "d42fd218ca36b979fbf39be3bd0e670f523a261ca26d7015c5ad8d578a90ee64"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f3519a2ac51d2a0c4c676285a553d1a1bd01b55e7954b2d6f68a49533a034981"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Paired interface boundary review

**Revision 090 · design only.** Adds 75 producer/consumer or paired acceptance rules across 150 existing companions. No file in this batch was paired in [Revision 089](420-r089-paired-interface-consistency-review.md). Together both passes address 147 shared boundaries across 294 distinct source companions.

## Decisions with direct implementation consequences

- Host CPU evidence qualifies an exact computation path; it is not extension activation. Logical event provenance is not deduplication, user authority, or delivery proof.
- Sparse tensor fill requires complete exact coverage and the declared fill domain. A missing descriptor or coverage witness must not silently yield a zero value.
- A B-tree cursor continues through its qualified pinned root, comparator and position, not CDC filters, resnapshot semantics or the latest tree.
- H1 uses a cumulative immutable prefix under its named gate; a future generic incremental mode cannot borrow that qualification. Recovery validators prove selected root, dependency closure and replay evidence rather than generic conversion.
- Catalog metadata supplies scoped evidence, schema version is a typed witness, and predicate or recursive execution cannot introduce loosely qualified approximation.
- Session generation, exact scope and authority lineage survive crossing module boundaries. Receipt lookup, restore activation and import completion each require their own owner proof. No new capability, format or source path is installed.

## Readiness evidence

Use the [complete file handoff](419-r088-complete-file-implementation-handoff.md) for work order. Record both sides under the same seam ID, same named profile, evidence generation and independent expected event order. Mutate one dimension (scope, descriptor, generation, coverage, ownership or effect evidence) at a time in a negative control to isolate the missing guarantee. Record rollback/refusal separately from unresolved outcome and release resources only on the proper owner transition.

No SamuelDB engine was run for these design fixtures. Master depth and runtime qualification remain open, and the [Safe Rust policy](52-safe-rust-and-contract-governance.md) continues to apply to all future targets.

## Seam register

### A01

- [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#paired-interface-r090--a01)
- [`crates/samueldb-numeric/src/parsing.rs`](../../crates/samueldb-numeric/src/parsing.contract.md#paired-interface-r090--a01)

### A02

- [`crates/samueldb-numeric/src/bigdecimal.rs`](../../crates/samueldb-numeric/src/bigdecimal.contract.md#paired-interface-r090--a02)
- [`crates/samueldb-encoding/src/canonical.rs`](../../crates/samueldb-encoding/src/canonical.contract.md#paired-interface-r090--a02)

### A03

- [`crates/samueldb-types/src/type_id.rs`](../../crates/samueldb-types/src/type_id.contract.md#paired-interface-r090--a03)
- [`crates/samueldb-types/src/value.rs`](../../crates/samueldb-types/src/value.contract.md#paired-interface-r090--a03)

### A04

- [`crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md#paired-interface-r090--a04)
- [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#paired-interface-r090--a04)

### A05

- [`crates/samueldb-model/src/media/extraction_result.rs`](../../crates/samueldb-model/src/media/extraction_result.contract.md#paired-interface-r090--a05)
- [`crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#paired-interface-r090--a05)

### A06

- [`crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md#paired-interface-r090--a06)
- [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#paired-interface-r090--a06)

### A07

- [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#paired-interface-r090--a07)
- [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#paired-interface-r090--a07)

### A08

- [`crates/samueldb-model/src/timeseries/sample.rs`](../../crates/samueldb-model/src/timeseries/sample.contract.md#paired-interface-r090--a08)
- [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#paired-interface-r090--a08)

### A09

- [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#paired-interface-r090--a09)
- [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#paired-interface-r090--a09)

### A10

- [`crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md#paired-interface-r090--a10)
- [`crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md#paired-interface-r090--a10)

### A11

- [`crates/samueldb-model/src/relational/table.rs`](../../crates/samueldb-model/src/relational/table.contract.md#paired-interface-r090--a11)
- [`crates/samueldb-model/src/relational/column.rs`](../../crates/samueldb-model/src/relational/column.contract.md#paired-interface-r090--a11)

### A12

- [`crates/samueldb-model/src/event/event_metadata.rs`](../../crates/samueldb-model/src/event/event_metadata.contract.md#paired-interface-r090--a12)
- [`crates/samueldb-model/src/event/event.rs`](../../crates/samueldb-model/src/event/event.contract.md#paired-interface-r090--a12)

### B01

- [`crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#paired-interface-r090--b01)
- [`crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#paired-interface-r090--b01)

### B02

- [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#paired-interface-r090--b02)
- [`crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#paired-interface-r090--b02)

### B03

- [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#paired-interface-r090--b03)
- [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#paired-interface-r090--b03)

### B04

- [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#paired-interface-r090--b04)
- [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#paired-interface-r090--b04)

### B05

- [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#paired-interface-r090--b05)
- [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#paired-interface-r090--b05)

### B06

- [`crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md#paired-interface-r090--b06)
- [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#paired-interface-r090--b06)

### B07

- [`crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md#paired-interface-r090--b07)
- [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#paired-interface-r090--b07)

### B08

- [`crates/samueldb-storage-memory/src/store.rs`](../../crates/samueldb-storage-memory/src/store.contract.md#paired-interface-r090--b08)
- [`crates/samueldb-storage-memory/src/snapshot.rs`](../../crates/samueldb-storage-memory/src/snapshot.contract.md#paired-interface-r090--b08)

### B09

- [`crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#paired-interface-r090--b09)
- [`crates/samueldb-archive-format/src/ap1/verify/mod.rs`](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#paired-interface-r090--b09)

### B10

- [`crates/samueldb-backup/src/incremental.rs`](../../crates/samueldb-backup/src/incremental.contract.md#paired-interface-r090--b10)
- [`crates/samueldb-backup/src/backup.rs`](../../crates/samueldb-backup/src/backup.contract.md#paired-interface-r090--b10)

### B11

- [`crates/samueldb-checkpoint/src/checkpoint.rs`](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#paired-interface-r090--b11)
- [`crates/samueldb-recovery/src/validation.rs`](../../crates/samueldb-recovery/src/validation.contract.md#paired-interface-r090--b11)

### B12

- [`crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#paired-interface-r090--b12)
- [`crates/samueldb-recovery/src/undo.rs`](../../crates/samueldb-recovery/src/undo.contract.md#paired-interface-r090--b12)

### C01

- [`crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#paired-interface-r090--c01)
- [`crates/languages/samueldb-language-api/src/surface/graph.rs`](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#paired-interface-r090--c01)

### C02

- [`crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#paired-interface-r090--c02)
- [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#paired-interface-r090--c02)

### C03

- [`crates/languages/samueldb-sdl/src/parser/tensor_slice.rs`](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#paired-interface-r090--c03)
- [`crates/languages/samueldb-language-api/src/surface/tensor_slice.rs`](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#paired-interface-r090--c03)

### C04

- [`crates/languages/samueldb-sdl/src/parser/time_series.rs`](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#paired-interface-r090--c04)
- [`crates/languages/samueldb-language-api/src/surface/time_series.rs`](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#paired-interface-r090--c04)

### C05

- [`crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#paired-interface-r090--c05)
- [`crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#paired-interface-r090--c05)

### C06

- [`crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#paired-interface-r090--c06)
- [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#paired-interface-r090--c06)

### C07

- [`crates/samueldb-schema/src/field.rs`](../../crates/samueldb-schema/src/field.contract.md#paired-interface-r090--c07)
- [`crates/samueldb-query/src/parameter.rs`](../../crates/samueldb-query/src/parameter.contract.md#paired-interface-r090--c07)

### C08

- [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#paired-interface-r090--c08)
- [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#paired-interface-r090--c08)

### C09

- [`crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#paired-interface-r090--c09)
- [`crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#paired-interface-r090--c09)

### C10

- [`crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#paired-interface-r090--c10)
- [`crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#paired-interface-r090--c10)

### C11

- [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#paired-interface-r090--c11)
- [`crates/samueldb-query/src/retrieval.rs`](../../crates/samueldb-query/src/retrieval.contract.md#paired-interface-r090--c11)

### C12

- [`crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md#paired-interface-r090--c12)
- [`crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md#paired-interface-r090--c12)

### D01

- [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#paired-interface-r090--d01)
- [`crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#paired-interface-r090--d01)

### D02

- [`crates/samueldb-config/src/loader.rs`](../../crates/samueldb-config/src/loader.contract.md#paired-interface-r090--d02)
- [`crates/samueldb-config/src/config.rs`](../../crates/samueldb-config/src/config.contract.md#paired-interface-r090--d02)

### D03

- [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#paired-interface-r090--d03)
- [`apps/samueldb-admin/src/main.rs`](../../apps/samueldb-admin/src/main.contract.md#paired-interface-r090--d03)

### D04

- [`apps/samueldb-archive-verify/src/reader.rs`](../../apps/samueldb-archive-verify/src/reader.contract.md#paired-interface-r090--d04)
- [`apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#paired-interface-r090--d04)

### D05

- [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#paired-interface-r090--d05)
- [`crates/samueldb-client/src/pool.rs`](../../crates/samueldb-client/src/pool.contract.md#paired-interface-r090--d05)

### D06

- [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#paired-interface-r090--d06)
- [`crates/samueldb-protocol/src/message.rs`](../../crates/samueldb-protocol/src/message.contract.md#paired-interface-r090--d06)

### D07

- [`crates/samueldb-server/src/session.rs`](../../crates/samueldb-server/src/session.contract.md#paired-interface-r090--d07)
- [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#paired-interface-r090--d07)

### D08

- [`crates/samueldb-security/src/policy_expression.rs`](../../crates/samueldb-security/src/policy_expression.contract.md#paired-interface-r090--d08)
- [`crates/samueldb-security/src/policy.rs`](../../crates/samueldb-security/src/policy.contract.md#paired-interface-r090--d08)

### D09

- [`crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#paired-interface-r090--d09)
- [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#paired-interface-r090--d09)

### D10

- [`crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md#paired-interface-r090--d10)
- [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#paired-interface-r090--d10)

### D11

- [`crates/samueldb-extension-api/src/pure_validation.rs`](../../crates/samueldb-extension-api/src/pure_validation.contract.md#paired-interface-r090--d11)
- [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md#paired-interface-r090--d11)

### D12

- [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#paired-interface-r090--d12)
- [`crates/samueldb-observability/src/diagnostics.rs`](../../crates/samueldb-observability/src/diagnostics.contract.md#paired-interface-r090--d12)

### E01

- [`crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#paired-interface-r090--e01)
- [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#paired-interface-r090--e01)

### E02

- [`fuzz/fuzz_targets/schema_parse.rs`](../../fuzz/fuzz_targets/schema_parse.contract.md#paired-interface-r090--e02)
- [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#paired-interface-r090--e02)

### E03

- [`crates/samueldb-testkit/src/fault_injection.rs`](../../crates/samueldb-testkit/src/fault_injection.contract.md#paired-interface-r090--e03)
- [`tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#paired-interface-r090--e03)

### E04

- [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#paired-interface-r090--e04)
- [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#paired-interface-r090--e04)

### E05

- [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#paired-interface-r090--e05)
- [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#paired-interface-r090--e05)

### E06

- [`tests/fault/offline_grant_expiry.rs`](../../tests/fault/offline_grant_expiry.contract.md#paired-interface-r090--e06)
- [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#paired-interface-r090--e06)

### E07

- [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#paired-interface-r090--e07)
- [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#paired-interface-r090--e07)

### E08

- [`tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#paired-interface-r090--e08)
- [`tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md#paired-interface-r090--e08)

### E09

- [`tests/integration/idempotency_and_delivery_receipts.rs`](../../tests/integration/idempotency_and_delivery_receipts.contract.md#paired-interface-r090--e09)
- [`tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#paired-interface-r090--e09)

### E10

- [`tests/integration/document_graph_authority.rs`](../../tests/integration/document_graph_authority.contract.md#paired-interface-r090--e10)
- [`examples/graph/src/main.rs`](../../examples/graph/src/main.contract.md#paired-interface-r090--e10)

### E11

- [`tests/integration/exact_intervals_and_units.rs`](../../tests/integration/exact_intervals_and_units.contract.md#paired-interface-r090--e11)
- [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#paired-interface-r090--e11)

### E12

- [`tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#paired-interface-r090--e12)
- [`tests/integration/protected_media_and_replica_evidence.rs`](../../tests/integration/protected_media_and_replica_evidence.contract.md#paired-interface-r090--e12)

### F01

- [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#paired-interface-r090--f01)
- [`crates/samueldb-platform/src/processor.rs`](../../crates/samueldb-platform/src/processor.contract.md#paired-interface-r090--f01)

### F02

- [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#paired-interface-r090--f02)
- [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#paired-interface-r090--f02)

### F03

- [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#paired-interface-r090--f03)
- [`crates/samueldb-platform/src/memory_provider.rs`](../../crates/samueldb-platform/src/memory_provider.contract.md#paired-interface-r090--f03)

### F04

- [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#paired-interface-r090--f04)
- [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#paired-interface-r090--f04)

### F05

- [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#paired-interface-r090--f05)
- [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md#paired-interface-r090--f05)

### F06

- [`crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#paired-interface-r090--f06)
- [`crates/samueldb-transaction/src/state.rs`](../../crates/samueldb-transaction/src/state.contract.md#paired-interface-r090--f06)

### F07

- [`crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md#paired-interface-r090--f07)
- [`crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md#paired-interface-r090--f07)

### F08

- [`crates/samueldb-cdc/src/checkpoint_format.rs`](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#paired-interface-r090--f08)
- [`crates/samueldb-stream/src/restart_resume.rs`](../../crates/samueldb-stream/src/restart_resume.contract.md#paired-interface-r090--f08)

### F09

- [`crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#paired-interface-r090--f09)
- [`crates/samueldb-sync/src/offline.rs`](../../crates/samueldb-sync/src/offline.contract.md#paired-interface-r090--f09)

### F10

- [`crates/samueldb-sync/src/change.rs`](../../crates/samueldb-sync/src/change.contract.md#paired-interface-r090--f10)
- [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#paired-interface-r090--f10)

### F11

- [`crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#paired-interface-r090--f11)
- [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#paired-interface-r090--f11)

### F12

- [`crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#paired-interface-r090--f12)
- [`crates/samueldb-cluster/src/health.rs`](../../crates/samueldb-cluster/src/health.contract.md#paired-interface-r090--f12)

### F13

- [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#paired-interface-r090--f13)
- [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#paired-interface-r090--f13)

### F14

- [`crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md#paired-interface-r090--f14)
- [`crates/samueldb-ingestion/src/import.rs`](../../crates/samueldb-ingestion/src/import.contract.md#paired-interface-r090--f14)

### F15

- [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#paired-interface-r090--f15)
- [`crates/samueldb-migration/src/executor.rs`](../../crates/samueldb-migration/src/executor.contract.md#paired-interface-r090--f15)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L1: SamuelDB · Paired interface boundary review | Review section |
| Requirements | L8: literal candidate | Review context |
| Invariants | L8: literal candidate | Review context |
| Dependencies | L10: literal candidate | Review context |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: SamuelDB · Paired interface boundary review | Review section |
| Behaviour | L18: literal candidate | Review context |
| Integration | L1: SamuelDB · Paired interface boundary review | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L12: literal candidate | Review context |
| Errors | L16: literal candidate | Review context |
| Recovery | L10: literal candidate | Review context |
| Serialization | L12: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L14: Readiness evidence | Review section |
| Testing | L14: Readiness evidence | Review section |
| Acceptance criteria | L14: Readiness evidence | Review section |
| Traceability | L20: Seam register | Review section |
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
