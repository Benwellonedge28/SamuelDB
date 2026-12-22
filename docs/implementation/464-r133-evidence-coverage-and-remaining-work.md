---
document_id: "SDB-DOC-A14F4DC241B0F9A8460D"
title: "SamuelDB · Implementation evidence coverage and remaining work"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/464-r133-evidence-coverage-and-remaining-work"
contract_level: 3
design_path: "docs/implementation/464-r133-evidence-coverage-and-remaining-work.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "172fe0f502412dec6e5ad123a322918c4d23168bf8b1c580312aab99b9747c24"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3adb20fd4202af2f070d3ed46efb8367c66afeafb786accd97f1fe34e05c4e16"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Implementation evidence coverage and remaining work

**Revision 133 · design only.** Added 147 new file-level worksheets. Across Revisions 131–133, 443 of 669 active planned Rust paths have worksheets in this evidence-packet pass; 226 remain. A remaining entry still has its existing contract, acceptance and sign-off sections. Only this additional worksheet is missing. The retired native C path is excluded.

## Review and acceptance

- Start from the exact [first-build order](462-r131-first-build-evidence-packets.md#review-and-acceptance). Check later claims against their own [qualification evidence](463-r132-optional-profile-evidence-packets.md#review-and-acceptance). A document link, matching name or test from a different profile does not qualify the selected target.
- For the distributed packet, save the immutable enrolled participants, exact scope and request digest, term/configuration proof and participant receipts. Record separately the authoritative decision, application and coherent read cut. Reject receipts from a previous incarnation or wrong scope before combining them. In the resource packet, keep requested, reserved, charged and released quantities separate; correlate them through the same reservation and recorded transition order.
- Review one file worksheet against its owning contract, exact opt-in profile and independent expected observation. Evidence should include positive and negative controls, with capture at the actual boundary. Include implementation commit, target closure and proof source. Keep descriptive assertions and executed target evidence separate. Runtime remains **NotRun**, and P099 full master depth and P100 final design acceptance remain open.
- Use the gap list to assign follow-on worksheet work. Read the target contract before writing a fixture, then preserve the claimed profile's exclusions and link the authoritative result; do not add a feature, format or dependency to complete a worksheet. Once implemented, separately collect actual target evidence before marking the release qualified.

## Per-file worksheets added

### Subscriptions, offline settlement and replication (18)

- [`crates/samueldb-cluster/src/health.rs`](../../crates/samueldb-cluster/src/health.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-cluster/src/membership.rs`](../../crates/samueldb-cluster/src/membership.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/consensus.rs`](../../crates/samueldb-distributed/src/consensus.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/query.rs`](../../crates/samueldb-distributed/src/query.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/rebalance.rs`](../../crates/samueldb-distributed/src/rebalance.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/routing.rs`](../../crates/samueldb-distributed/src/routing.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/shard.rs`](../../crates/samueldb-distributed/src/shard.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-resource/src/reservation.rs`](../../crates/samueldb-resource/src/reservation.contract.md#implementation-evidence-packet-r133)

### Exact numerical and specialized data models (23)

- [`crates/samueldb-encoding/src/checksum.rs`](../../crates/samueldb-encoding/src/checksum.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-encoding/src/lib.rs`](../../crates/samueldb-encoding/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-model/src/event/event.rs`](../../crates/samueldb-model/src/event/event.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-model/src/event/event_metadata.rs`](../../crates/samueldb-model/src/event/event_metadata.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-model/src/media/extraction_result.rs`](../../crates/samueldb-model/src/media/extraction_result.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-model/src/relational/view.rs`](../../crates/samueldb-model/src/relational/view.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-numeric/src/rounding.rs`](../../crates/samueldb-numeric/src/rounding.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-types/src/extension.rs`](../../crates/samueldb-types/src/extension.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-types/src/reference.rs`](../../crates/samueldb-types/src/reference.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#implementation-evidence-packet-r133)

### Scoped queries, optimization and index eligibility (24)

- [`crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-catalog/src/lib.rs`](../../crates/samueldb-catalog/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-index-api/src/index.rs`](../../crates/samueldb-index-api/src/index.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-index-api/src/lib.rs`](../../crates/samueldb-index-api/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-index-vector/src/lib.rs`](../../crates/samueldb-index-vector/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/execution/aggregation.rs`](../../crates/samueldb-query/src/execution/aggregation.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/execution/document_path.rs`](../../crates/samueldb-query/src/execution/document_path.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/execution/mod.rs`](../../crates/samueldb-query/src/execution/mod.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/explain.rs`](../../crates/samueldb-query/src/explain.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/expression.rs`](../../crates/samueldb-query/src/expression.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/optimizer/rules.rs`](../../crates/samueldb-query/src/optimizer/rules.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-schema/src/evolution.rs`](../../crates/samueldb-schema/src/evolution.contract.md#implementation-evidence-packet-r133)

### Policy, protected read and client protocols (24)

- [`apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-cli/src/commands/schema.rs`](../../crates/samueldb-cli/src/commands/schema.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-client/src/pool.rs`](../../crates/samueldb-client/src/pool.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-config/src/loader.rs`](../../crates/samueldb-config/src/loader.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-error/src/error_category.rs`](../../crates/samueldb-error/src/error_category.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-error/src/error_context.rs`](../../crates/samueldb-error/src/error_context.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-extension-api/src/pure_validation.rs`](../../crates/samueldb-extension-api/src/pure_validation.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-governance/src/private_releases.rs`](../../crates/samueldb-governance/src/private_releases.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-observability/src/metrics.rs`](../../crates/samueldb-observability/src/metrics.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-security/src/audit.rs`](../../crates/samueldb-security/src/audit.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-server/src/shutdown.rs`](../../crates/samueldb-server/src/shutdown.contract.md#implementation-evidence-packet-r133)

### Independent verification harnesses (25)

- [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#implementation-evidence-packet-r133)
- [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#implementation-evidence-packet-r133)
- [`examples/document/src/main.rs`](../../examples/document/src/main.contract.md#implementation-evidence-packet-r133)
- [`examples/graph/src/main.rs`](../../examples/graph/src/main.contract.md#implementation-evidence-packet-r133)
- [`examples/transactions/src/main.rs`](../../examples/transactions/src/main.contract.md#implementation-evidence-packet-r133)
- [`fuzz/fuzz_targets/numeric_parse.rs`](../../fuzz/fuzz_targets/numeric_parse.contract.md#implementation-evidence-packet-r133)
- [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#implementation-evidence-packet-r133)
- [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#implementation-evidence-packet-r133)
- [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#implementation-evidence-packet-r133)
- [`tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#implementation-evidence-packet-r133)
- [`tests/fault/offline_grant_expiry.rs`](../../tests/fault/offline_grant_expiry.contract.md#implementation-evidence-packet-r133)
- [`tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#implementation-evidence-packet-r133)
- [`tests/fault/serializable_predicate_fences.rs`](../../tests/fault/serializable_predicate_fences.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/exact_intervals_and_units.rs`](../../tests/integration/exact_intervals_and_units.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/federation.rs`](../../tests/integration/federation.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/idempotency_and_delivery_receipts.rs`](../../tests/integration/idempotency_and_delivery_receipts.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/kv_cas_and_pinned_range.rs`](../../tests/integration/kv_cas_and_pinned_range.contract.md#implementation-evidence-packet-r133)
- [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#implementation-evidence-packet-r133)
- [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#implementation-evidence-packet-r133)

### Archive, backup, recovery and protected custody (24)

- [`crates/samueldb-backup/src/distributed_cut.rs`](../../crates/samueldb-backup/src/distributed_cut.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-recovery/src/lib.rs`](../../crates/samueldb-recovery/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-recovery/src/undo.rs`](../../crates/samueldb-recovery/src/undo.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-recovery/src/validation.rs`](../../crates/samueldb-recovery/src/validation.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/error.rs`](../../crates/samueldb-storage-api/src/error.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/lib.rs`](../../crates/samueldb-storage-api/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-memory/src/lib.rs`](../../crates/samueldb-storage-memory/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-memory/src/snapshot.rs`](../../crates/samueldb-storage-memory/src/snapshot.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-memory/src/store.rs`](../../crates/samueldb-storage-memory/src/store.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-native/src/allocator.rs`](../../crates/samueldb-storage-native/src/allocator.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-native/src/page.rs`](../../crates/samueldb-storage-native/src/page.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#implementation-evidence-packet-r133)

### Versioned language and compatibility (9)

- [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#implementation-evidence-packet-r133)
- [`crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#implementation-evidence-packet-r133)
- [`crates/languages/samueldb-sdl/src/parser/time_series.rs`](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#implementation-evidence-packet-r133)
- [`crates/languages/samueldb-sdl/src/parser/vector_search.rs`](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/language/document/mod.rs`](../../crates/samueldb-query/src/language/document/mod.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/language/graph/mod.rs`](../../crates/samueldb-query/src/language/graph/mod.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/language/mod.rs`](../../crates/samueldb-query/src/language/mod.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/language/timeseries/mod.rs`](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#implementation-evidence-packet-r133)
- [`crates/samueldb-query/src/language/vector/mod.rs`](../../crates/samueldb-query/src/language/vector/mod.contract.md#implementation-evidence-packet-r133)

## Remaining worksheets by owner

| Owner path | Worksheet gap |
|---|---:|
| `apps` | 2 |
| `crates/samueldb-adaptive` | 15 |
| `crates/samueldb-archive-format` | 1 |
| `crates/samueldb-cdc` | 2 |
| `crates/samueldb-cli` | 6 |
| `crates/samueldb-client` | 1 |
| `crates/samueldb-cluster` | 4 |
| `crates/samueldb-composition` | 7 |
| `crates/samueldb-config` | 1 |
| `crates/samueldb-core` | 4 |
| `crates/samueldb-distributed` | 1 |
| `crates/samueldb-error` | 4 |
| `crates/samueldb-extension-api` | 7 |
| `crates/samueldb-governance` | 4 |
| `crates/samueldb-ingestion` | 8 |
| `crates/samueldb-migration` | 10 |
| `crates/samueldb-model` | 36 |
| `crates/samueldb-mvcc` | 4 |
| `crates/samueldb-observability` | 4 |
| `crates/samueldb-platform` | 10 |
| `crates/samueldb-query` | 6 |
| `crates/samueldb-registry` | 5 |
| `crates/samueldb-replication` | 3 |
| `crates/samueldb-resource` | 4 |
| `crates/samueldb-schema` | 2 |
| `crates/samueldb-security` | 4 |
| `crates/samueldb-server` | 4 |
| `crates/samueldb-storage-btree` | 5 |
| `crates/samueldb-storage-columnar` | 6 |
| `crates/samueldb-storage-lsm` | 7 |
| `crates/samueldb-stream` | 3 |
| `crates/samueldb-sync` | 4 |
| `crates/samueldb-transaction` | 7 |
| `crates/samueldb-types` | 4 |
| `examples` | 3 |
| `tests` | 28 |

## Exact paths with a worksheet gap


### apps (2)

- [`apps/samueldb-admin/src/main.rs`](../../apps/samueldb-admin/src/main.contract.md)
- [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md)

### crates/samueldb-adaptive (15)

- [`crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md)
- [`crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md)
- [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md)
- [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md)
- [`crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md)
- [`crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md)
- [`crates/samueldb-adaptive/src/lib.rs`](../../crates/samueldb-adaptive/src/lib.contract.md)
- [`crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md)
- [`crates/samueldb-adaptive/src/partition_advisor.rs`](../../crates/samueldb-adaptive/src/partition_advisor.contract.md)
- [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md)
- [`crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md)
- [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md)
- [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md)
- [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md)
- [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md)

### crates/samueldb-archive-format (1)

- [`crates/samueldb-archive-format/src/lib.rs`](../../crates/samueldb-archive-format/src/lib.contract.md)

### crates/samueldb-cdc (2)

- [`crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md)
- [`crates/samueldb-cdc/src/lib.rs`](../../crates/samueldb-cdc/src/lib.contract.md)

### crates/samueldb-cli (6)

- [`crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md)
- [`crates/samueldb-cli/src/commands/cluster.rs`](../../crates/samueldb-cli/src/commands/cluster.contract.md)
- [`crates/samueldb-cli/src/commands/diagnostics.rs`](../../crates/samueldb-cli/src/commands/diagnostics.contract.md)
- [`crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md)
- [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md)
- [`crates/samueldb-cli/src/lib.rs`](../../crates/samueldb-cli/src/lib.contract.md)

### crates/samueldb-client (1)

- [`crates/samueldb-client/src/foreign_source.rs`](../../crates/samueldb-client/src/foreign_source.contract.md)

### crates/samueldb-cluster (4)

- [`crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md)
- [`crates/samueldb-cluster/src/lib.rs`](../../crates/samueldb-cluster/src/lib.contract.md)
- [`crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md)
- [`crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md)

### crates/samueldb-composition (7)

- [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md)
- [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md)
- [`crates/samueldb-composition/src/ports/mod.rs`](../../crates/samueldb-composition/src/ports/mod.contract.md)
- [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md)
- [`crates/samueldb-composition/src/profile/mod.rs`](../../crates/samueldb-composition/src/profile/mod.contract.md)
- [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md)
- [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md)

### crates/samueldb-config (1)

- [`crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md)

### crates/samueldb-core (4)

- [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md)
- [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md)
- [`crates/samueldb-core/src/prelude.rs`](../../crates/samueldb-core/src/prelude.contract.md)
- [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md)

### crates/samueldb-distributed (1)

- [`crates/samueldb-distributed/src/lib.rs`](../../crates/samueldb-distributed/src/lib.contract.md)

### crates/samueldb-error (4)

- [`crates/samueldb-error/src/diagnostic.rs`](../../crates/samueldb-error/src/diagnostic.contract.md)
- [`crates/samueldb-error/src/error.rs`](../../crates/samueldb-error/src/error.contract.md)
- [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md)
- [`crates/samueldb-error/src/lib.rs`](../../crates/samueldb-error/src/lib.contract.md)

### crates/samueldb-extension-api (7)

- [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md)
- [`crates/samueldb-extension-api/src/extension.rs`](../../crates/samueldb-extension-api/src/extension.contract.md)
- [`crates/samueldb-extension-api/src/lib.rs`](../../crates/samueldb-extension-api/src/lib.contract.md)
- [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md)
- [`crates/samueldb-extension-api/src/permission.rs`](../../crates/samueldb-extension-api/src/permission.contract.md)
- [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md)
- [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md)

### crates/samueldb-governance (4)

- [`crates/samueldb-governance/src/lib.rs`](../../crates/samueldb-governance/src/lib.contract.md)
- [`crates/samueldb-governance/src/provenance.rs`](../../crates/samueldb-governance/src/provenance.contract.md)
- [`crates/samueldb-governance/src/quality.rs`](../../crates/samueldb-governance/src/quality.contract.md)
- [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md)

### crates/samueldb-ingestion (8)

- [`crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md)
- [`crates/samueldb-ingestion/src/import.rs`](../../crates/samueldb-ingestion/src/import.contract.md)
- [`crates/samueldb-ingestion/src/lib.rs`](../../crates/samueldb-ingestion/src/lib.contract.md)
- [`crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md)
- [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md)
- [`crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md)
- [`crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md)
- [`crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md)

### crates/samueldb-migration (10)

- [`crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md)
- [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md)
- [`crates/samueldb-migration/src/executor.rs`](../../crates/samueldb-migration/src/executor.contract.md)
- [`crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md)
- [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md)
- [`crates/samueldb-migration/src/migration.rs`](../../crates/samueldb-migration/src/migration.contract.md)
- [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md)
- [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md)
- [`crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md)
- [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md)

### crates/samueldb-model (36)

- [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md)
- [`crates/samueldb-model/src/digital_twin.rs`](../../crates/samueldb-model/src/digital_twin.contract.md)
- [`crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md)
- [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md)
- [`crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md)
- [`crates/samueldb-model/src/domain_event.rs`](../../crates/samueldb-model/src/domain_event.contract.md)
- [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md)
- [`crates/samueldb-model/src/event/mod.rs`](../../crates/samueldb-model/src/event/mod.contract.md)
- [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md)
- [`crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md)
- [`crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md)
- [`crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md)
- [`crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md)
- [`crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md)
- [`crates/samueldb-model/src/lib.rs`](../../crates/samueldb-model/src/lib.contract.md)
- [`crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md)
- [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md)
- [`crates/samueldb-model/src/media/mod.rs`](../../crates/samueldb-model/src/media/mod.contract.md)
- [`crates/samueldb-model/src/media/revision.rs`](../../crates/samueldb-model/src/media/revision.contract.md)
- [`crates/samueldb-model/src/media/selector.rs`](../../crates/samueldb-model/src/media/selector.contract.md)
- [`crates/samueldb-model/src/model.rs`](../../crates/samueldb-model/src/model.contract.md)
- [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md)
- [`crates/samueldb-model/src/model_id.rs`](../../crates/samueldb-model/src/model_id.contract.md)
- [`crates/samueldb-model/src/relational/column.rs`](../../crates/samueldb-model/src/relational/column.contract.md)
- [`crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md)
- [`crates/samueldb-model/src/relational/mod.rs`](../../crates/samueldb-model/src/relational/mod.contract.md)
- [`crates/samueldb-model/src/relational/table.rs`](../../crates/samueldb-model/src/relational/table.contract.md)
- [`crates/samueldb-model/src/scientific/mod.rs`](../../crates/samueldb-model/src/scientific/mod.contract.md)
- [`crates/samueldb-model/src/spatial/coordinate.rs`](../../crates/samueldb-model/src/spatial/coordinate.contract.md)
- [`crates/samueldb-model/src/spatial/mod.rs`](../../crates/samueldb-model/src/spatial/mod.contract.md)
- [`crates/samueldb-model/src/temporal_relationship.rs`](../../crates/samueldb-model/src/temporal_relationship.contract.md)
- [`crates/samueldb-model/src/tensor/mod.rs`](../../crates/samueldb-model/src/tensor/mod.contract.md)
- [`crates/samueldb-model/src/timeseries/mod.rs`](../../crates/samueldb-model/src/timeseries/mod.contract.md)
- [`crates/samueldb-model/src/timeseries/sample.rs`](../../crates/samueldb-model/src/timeseries/sample.contract.md)
- [`crates/samueldb-model/src/vector/mod.rs`](../../crates/samueldb-model/src/vector/mod.contract.md)
- [`crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md)

### crates/samueldb-mvcc (4)

- [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md)
- [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md)
- [`crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md)
- [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md)

### crates/samueldb-observability (4)

- [`crates/samueldb-observability/src/diagnostics.rs`](../../crates/samueldb-observability/src/diagnostics.contract.md)
- [`crates/samueldb-observability/src/lib.rs`](../../crates/samueldb-observability/src/lib.contract.md)
- [`crates/samueldb-observability/src/logging.rs`](../../crates/samueldb-observability/src/logging.contract.md)
- [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md)

### crates/samueldb-platform (10)

- [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md)
- [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md)
- [`crates/samueldb-platform/src/filesystem.rs`](../../crates/samueldb-platform/src/filesystem.contract.md)
- [`crates/samueldb-platform/src/lib.rs`](../../crates/samueldb-platform/src/lib.contract.md)
- [`crates/samueldb-platform/src/memory.rs`](../../crates/samueldb-platform/src/memory.contract.md)
- [`crates/samueldb-platform/src/memory_provider.rs`](../../crates/samueldb-platform/src/memory_provider.contract.md)
- [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md)
- [`crates/samueldb-platform/src/platform.rs`](../../crates/samueldb-platform/src/platform.contract.md)
- [`crates/samueldb-platform/src/processor.rs`](../../crates/samueldb-platform/src/processor.contract.md)
- [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md)

### crates/samueldb-query (6)

- [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md)
- [`crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md)
- [`crates/samueldb-query/src/optimizer/mod.rs`](../../crates/samueldb-query/src/optimizer/mod.contract.md)
- [`crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md)
- [`crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md)
- [`crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md)

### crates/samueldb-registry (5)

- [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md)
- [`crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md)
- [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md)
- [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md)
- [`crates/samueldb-registry/src/registry.rs`](../../crates/samueldb-registry/src/registry.contract.md)

### crates/samueldb-replication (3)

- [`crates/samueldb-replication/src/lib.rs`](../../crates/samueldb-replication/src/lib.contract.md)
- [`crates/samueldb-replication/src/replica.rs`](../../crates/samueldb-replication/src/replica.contract.md)
- [`crates/samueldb-replication/src/stream.rs`](../../crates/samueldb-replication/src/stream.contract.md)

### crates/samueldb-resource (4)

- [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md)
- [`crates/samueldb-resource/src/lib.rs`](../../crates/samueldb-resource/src/lib.contract.md)
- [`crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md)
- [`crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md)

### crates/samueldb-schema (2)

- [`crates/samueldb-schema/src/lib.rs`](../../crates/samueldb-schema/src/lib.contract.md)
- [`crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md)

### crates/samueldb-security (4)

- [`crates/samueldb-security/src/classification.rs`](../../crates/samueldb-security/src/classification.contract.md)
- [`crates/samueldb-security/src/permission.rs`](../../crates/samueldb-security/src/permission.contract.md)
- [`crates/samueldb-security/src/privacy.rs`](../../crates/samueldb-security/src/privacy.contract.md)
- [`crates/samueldb-security/src/retention.rs`](../../crates/samueldb-security/src/retention.contract.md)

### crates/samueldb-server (4)

- [`crates/samueldb-server/src/connection.rs`](../../crates/samueldb-server/src/connection.contract.md)
- [`crates/samueldb-server/src/lib.rs`](../../crates/samueldb-server/src/lib.contract.md)
- [`crates/samueldb-server/src/server.rs`](../../crates/samueldb-server/src/server.contract.md)
- [`crates/samueldb-server/src/session.rs`](../../crates/samueldb-server/src/session.contract.md)

### crates/samueldb-storage-btree (5)

- [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md)
- [`crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md)
- [`crates/samueldb-storage-btree/src/node.rs`](../../crates/samueldb-storage-btree/src/node.contract.md)
- [`crates/samueldb-storage-btree/src/page.rs`](../../crates/samueldb-storage-btree/src/page.contract.md)
- [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md)

### crates/samueldb-storage-columnar (6)

- [`crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md)
- [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md)
- [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md)
- [`crates/samueldb-storage-columnar/src/engine.rs`](../../crates/samueldb-storage-columnar/src/engine.contract.md)
- [`crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md)
- [`crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md)

### crates/samueldb-storage-lsm (7)

- [`crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md)
- [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md)
- [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md)
- [`crates/samueldb-storage-lsm/src/lib.rs`](../../crates/samueldb-storage-lsm/src/lib.contract.md)
- [`crates/samueldb-storage-lsm/src/manifest.rs`](../../crates/samueldb-storage-lsm/src/manifest.contract.md)
- [`crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md)
- [`crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md)

### crates/samueldb-stream (3)

- [`crates/samueldb-stream/src/lib.rs`](../../crates/samueldb-stream/src/lib.contract.md)
- [`crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md)
- [`crates/samueldb-stream/src/stream.rs`](../../crates/samueldb-stream/src/stream.contract.md)

### crates/samueldb-sync (4)

- [`crates/samueldb-sync/src/change.rs`](../../crates/samueldb-sync/src/change.contract.md)
- [`crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md)
- [`crates/samueldb-sync/src/lib.rs`](../../crates/samueldb-sync/src/lib.contract.md)
- [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md)

### crates/samueldb-transaction (7)

- [`crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md)
- [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md)
- [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md)
- [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md)
- [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md)
- [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md)
- [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md)

### crates/samueldb-types (4)

- [`crates/samueldb-types/src/composite.rs`](../../crates/samueldb-types/src/composite.contract.md)
- [`crates/samueldb-types/src/lib.rs`](../../crates/samueldb-types/src/lib.contract.md)
- [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md)
- [`crates/samueldb-types/src/type_version.rs`](../../crates/samueldb-types/src/type_version.contract.md)

### examples (3)

- [`examples/backup_restore/src/main.rs`](../../examples/backup_restore/src/main.contract.md)
- [`examples/distributed/src/main.rs`](../../examples/distributed/src/main.contract.md)
- [`examples/vector/src/main.rs`](../../examples/vector/src/main.contract.md)

### tests (28)

- [`tests/integration/document_graph_authority.rs`](../../tests/integration/document_graph_authority.contract.md)
- [`tests/integration/exact_units_and_comparison.rs`](../../tests/integration/exact_units_and_comparison.contract.md)
- [`tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md)
- [`tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md)
- [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md)
- [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md)
- [`tests/integration/multimodal_qualification.rs`](../../tests/integration/multimodal_qualification.contract.md)
- [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md)
- [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md)
- [`tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md)
- [`tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md)
- [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md)
- [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md)
- [`tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md)
- [`tests/integration/protected_media_and_replica_evidence.rs`](../../tests/integration/protected_media_and_replica_evidence.contract.md)
- [`tests/integration/repartitioning_maintenance_and_signals.rs`](../../tests/integration/repartitioning_maintenance_and_signals.contract.md)
- [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md)
- [`tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md)
- [`tests/integration/sdl_editor_and_migration_profiles.rs`](../../tests/integration/sdl_editor_and_migration_profiles.contract.md)
- [`tests/integration/security_isolation.rs`](../../tests/integration/security_isolation.contract.md)
- [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md)
- [`tests/integration/storage_reorganization_and_repair.rs`](../../tests/integration/storage_reorganization_and_repair.contract.md)
- [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md)
- [`tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md)
- [`tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md)
- [`tests/security/authorization.rs`](../../tests/security/authorization.contract.md)
- [`tests/security/malformed_inputs.rs`](../../tests/security/malformed_inputs.contract.md)
- [`tests/security/tenant_isolation.rs`](../../tests/security/tenant_isolation.contract.md)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L61: Scoped queries, optimization and index eligibility (24) | Review section |
| Ownership | L7: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L10: literal candidate | Review context |
| Data model | L35: Exact numerical and specialized data models (23) | Review section |
| Interfaces | L310: crates/samueldb-extension-api (7) | Review section |
| Behaviour | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L440: crates/samueldb-resource (4) | Review section |
| Security | L88: Policy, protected read and client protocols (24) | Review section |
| Errors | L303: crates/samueldb-error (4) | Review section |
| Recovery | L143: Archive, backup, recovery and protected custody (24) | Review section |
| Serialization | L249: crates/samueldb-archive-format (1) | Review section |
| Compatibility | L170: Versioned language and compatibility (9) | Review section |
| Observability | L1: SamuelDB · Implementation evidence coverage and remaining work | Review section |
| Testing | L1: SamuelDB · Implementation evidence coverage and remaining work | Review section |
| Acceptance criteria | L1: SamuelDB · Implementation evidence coverage and remaining work | Review section |
| Traceability | L1: SamuelDB · Implementation evidence coverage and remaining work | Review section |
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
| Acceptance evidence | L6–12, Review and acceptance; L8: - Start from the exact [first-build order](462-r131-first-build-evidence-packets.md#review-and-acceptance). Check later claims against their own [qualification evidence](463-r132-optional-profile-evidence-packets.md#review-and-acceptance). A document link, matching name or test from a different profile does not qualify the selected target. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
