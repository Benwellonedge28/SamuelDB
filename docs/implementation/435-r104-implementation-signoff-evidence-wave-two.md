---
document_id: "SDB-DOC-EAFDA5A3F66F06B321AA"
title: "SamuelDB · Implementation sign-off evidence, second wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/435-r104-implementation-signoff-evidence-wave-two"
contract_level: 3
design_path: "docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-EAFDA5A3F66F06B321AA-AD6CE8DDCF"]
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "d74c4851eb0c9a29e28facd0040fab5768047a6c2cd6d92d302074e76ecc974f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "89a696374c98d20d77cd5caffee354d22ba455ad2dca922845dae229c414209f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Implementation sign-off evidence, second wave

**Revision 104 · design only.** Adds scoped implementation sign-off criteria to 140 active per-file contracts. Together with the 120 [first-wave addenda](434-r103-implementation-signoff-evidence.md) and the 18 [G1-V first-build addenda](433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate), 278 distinct files now have an explicit evidence addendum. The 223 existing end-to-end schedules remain unchanged and cover 669 planned active files. All remain **NotRun**.

## Keep the oracle independent

Collect three separate views of every case: what was requested and admitted, what the implementation returned, and what an independent observer can prove about owner state changes. For example, a rebalance worker can report copy completion; only the matching committed topology and confirmed prepare-closure witnesses show that ownership actually moved. Before the authorized cutover, both queued and completed private copies must leave the old map intact.

Use at least one control where returned bytes or status are deceptively similar: equal logical values but different schema/provenance, matching labels in two independent stores, successful isolated verification without write authority, or a lost reply after a durable commit. Record expected and actual observations independently. If a fixture cannot isolate the owner boundary or collect comparable evidence, report **Incomplete**, not Pass. Review diagnostics under the same scope and avoid persisting private records as proof.

Run only the exact qualified target. G1-V remains local and volatile with one writer and overlapping pinned readers; no later profile inherits qualification. A target candidate may submit evidence only after its Safe Rust closure and base gates are established. Plan refusal, resource return, ownership release and durable/visible effects are separate observations. Do not treat documentation, code compilation, an example's output, or passing tests on another target as release approval. P099 master depth and P100 final design acceptance remain open.

## Transaction and distributed ownership
- [`crates/samueldb-cluster/src/membership.rs`](../../crates/samueldb-cluster/src/membership.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-migration/src/migration.rs`](../../crates/samueldb-migration/src/migration.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#implementation-sign-off-evidence-r104)

## Value, encoding and model evidence
- [`crates/samueldb-encoding/src/checksum.rs`](../../crates/samueldb-encoding/src/checksum.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/bigfloat.rs`](../../crates/samueldb-numeric/src/bigfloat.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/interval.rs`](../../crates/samueldb-numeric/src/interval.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/limb.rs`](../../crates/samueldb-numeric/src/limb.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#implementation-sign-off-evidence-r104)

## Storage and recovery custody
- [`crates/samueldb-archive-format/src/ap1/manifest.rs`](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-backup/src/incremental.rs`](../../crates/samueldb-backup/src/incremental.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-backup/src/protected_cut.rs`](../../crates/samueldb-backup/src/protected_cut.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-storage-native/src/file.rs`](../../crates/samueldb-storage-native/src/file.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#implementation-sign-off-evidence-r104)

## Plan, index and operator evidence
- [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-catalog/src/version.rs`](../../crates/samueldb-catalog/src/version.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/execution/spatial_join.rs`](../../crates/samueldb-query/src/execution/spatial_join.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/execution/subscription_filter.rs`](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/execution/tensor_slice.rs`](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/optimizer/rules.rs`](../../crates/samueldb-query/src/optimizer/rules.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md#implementation-sign-off-evidence-r104)

## Language and compatibility evidence
- [`crates/languages/samueldb-language-api/src/diagnostics.rs`](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/lib.rs`](../../crates/languages/samueldb-language-api/src/lib.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/request.rs`](../../crates/languages/samueldb-language-api/src/request.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/expression.rs`](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/graph.rs`](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/mod.rs`](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/tensor_slice.rs`](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/time_series.rs`](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-language-api/src/surface/write.rs`](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-sdl/src/formatter.rs`](../../crates/languages/samueldb-sdl/src/formatter.contract.md#implementation-sign-off-evidence-r104)
- [`crates/languages/samueldb-sdl/src/lexer/scanner.rs`](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#implementation-sign-off-evidence-r104)

## Operations and policy evidence
- [`apps/samueldb-admin/src/main.rs`](../../apps/samueldb-admin/src/main.contract.md#implementation-sign-off-evidence-r104)
- [`apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#implementation-sign-off-evidence-r104)
- [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-cli/src/commands/schema.rs`](../../crates/samueldb-cli/src/commands/schema.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-client/src/pool.rs`](../../crates/samueldb-client/src/pool.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-governance/src/private_releases.rs`](../../crates/samueldb-governance/src/private_releases.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-protocol/src/negotiation.rs`](../../crates/samueldb-protocol/src/negotiation.contract.md#implementation-sign-off-evidence-r104)
- [`crates/samueldb-security/src/share_grant.rs`](../../crates/samueldb-security/src/share_grant.contract.md#implementation-sign-off-evidence-r104)

## Independent verification and examples
- [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#implementation-sign-off-evidence-r104)
- [`examples/relational/src/main.rs`](../../examples/relational/src/main.contract.md#implementation-sign-off-evidence-r104)
- [`examples/vector/src/main.rs`](../../examples/vector/src/main.contract.md#implementation-sign-off-evidence-r104)
- [`tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#implementation-sign-off-evidence-r104)
- [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#implementation-sign-off-evidence-r104)
- [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#implementation-sign-off-evidence-r104)
- [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#implementation-sign-off-evidence-r104)
- [`tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#implementation-sign-off-evidence-r104)
- [`tests/fault/network_partition.rs`](../../tests/fault/network_partition.contract.md#implementation-sign-off-evidence-r104)
- [`tests/fault/offline_grant_expiry.rs`](../../tests/fault/offline_grant_expiry.contract.md#implementation-sign-off-evidence-r104)
- [`tests/fault/replica_failure.rs`](../../tests/fault/replica_failure.contract.md#implementation-sign-off-evidence-r104)
- [`tests/fault/serializable_predicate_fences.rs`](../../tests/fault/serializable_predicate_fences.contract.md#implementation-sign-off-evidence-r104)
- [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#implementation-sign-off-evidence-r104)
- [`tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md#implementation-sign-off-evidence-r104)
- [`tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#implementation-sign-off-evidence-r104)
- [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#implementation-sign-off-evidence-r104)
- [`tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md#implementation-sign-off-evidence-r104)
- [`tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md#implementation-sign-off-evidence-r104)
- [`tests/integration/typed_document_patch.rs`](../../tests/integration/typed_document_patch.contract.md#implementation-sign-off-evidence-r104)
- [`tests/security/tenant_isolation.rs`](../../tests/security/tenant_isolation.contract.md#implementation-sign-off-evidence-r104)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L13: Transaction and distributed ownership | Review section |
| Does not own | L9: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L123: Operations and policy evidence | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L123: Operations and policy evidence | Review section |
| Errors | L11: literal candidate | Review context |
| Recovery | L57: Storage and recovery custody | Review section |
| Serialization | L35: Value, encoding and model evidence | Review section |
| Compatibility | L101: Language and compatibility evidence | Review section |
| Observability | L1: SamuelDB · Implementation sign-off evidence, second wave | Review section |
| Testing | L1: SamuelDB · Implementation sign-off evidence, second wave | Review section |
| Acceptance criteria | L1: SamuelDB · Implementation sign-off evidence, second wave | Review section |
| Traceability | L79: Plan, index and operator evidence | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-EAFDA5A3F66F06B321AA-AD6CE8DDCF | 1 | evidence_group |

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
