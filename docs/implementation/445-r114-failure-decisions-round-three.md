---
document_id: "SDB-DOC-3C918A4213124A138FC0"
title: "SamuelDB · Failure decisions, third wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/445-r114-failure-decisions-round-three"
contract_level: 3
design_path: "docs/implementation/445-r114-failure-decisions-round-three.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "9bf10818bf22e075346fca772b35ee564a334bef964ab6d0c3c0c4e2ecfc5f3e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9c22b1b579d45ec4e6674cb35b865e7c2646aadf17ca85a7fc4bbd5be7dc387a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Failure decisions, third wave

**Revision 114 · design only.** Adds failure, cleanup and retry decisions to 155 different companions. Together with [Revision 112](443-r112-complete-build-handoffs-and-failure-decisions.md) and [Revision 113](444-r113-failure-decisions-round-two.md), 367 active files have dedicated failure-decision notes. All 669 active files retain scenario roles, build handoffs and sign-off criteria. No type IDs, status enums, profile boundaries or runtime semantics are added by this addendum. All runtime checks remain **NotRun**.

## Decide from evidence

| Decision point | Required behavior |
|---|---|
| A new attempt was refused at admission | Preserve independent existing work. Return only this attempt’s diagnostic and any lawful provisional release. No downstream borrow, fallback capability or same-label reuse. |
| A staged operation lost its authority | Stop before publication, keep existing authoritative root or history, and hand cleanup only to the approved stage owner. Confirm which current grants were held before releasing them. |
| Reader or maintenance encounters a changed floor | Recheck all eligible owner protections under the current comparable cut. Inaccessible, held or unknown history stays protected; another scope’s positive parity result is not authority. |
| Durable or external handoff was interrupted | Keep committed, known not started, and unresolved facts distinct. Resolve original identity before an effectful retry. Do not turn a client timeout or transport event into an authoritative outcome. |
| Test evidence covers only the error response | Incomplete if required effect/owner checks were not observed. Fail if a protected effect, leak, or forbidden retry was actually observed. |

These are review distinctions over existing owner contracts, not a new retry wrapper. For each restart or retry identify the actual authority, exact operation/scope and prior known-or-unknown state. Old delivery or health evidence may be used for diagnosis but cannot supply fresh transactional, topology or disclosure proof. See the [complete handoff index](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs) and [all-file sign-off index](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links). P099 and P100 remain open.

## Transactions, scopes, and resumable work
- [`crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#failure-decisions-r114)
- [`crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#failure-decisions-r114)
- [`crates/samueldb-ingestion/src/import.rs`](../../crates/samueldb-ingestion/src/import.contract.md#failure-decisions-r114)
- [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#failure-decisions-r114)
- [`crates/samueldb-mvcc/src/conflict.rs`](../../crates/samueldb-mvcc/src/conflict.contract.md#failure-decisions-r114)
- [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#failure-decisions-r114)
- [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#failure-decisions-r114)
- [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#failure-decisions-r114)
- [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#failure-decisions-r114)
- [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#failure-decisions-r114)
- [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#failure-decisions-r114)
- [`crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md#failure-decisions-r114)
- [`crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md#failure-decisions-r114)
- [`crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#failure-decisions-r114)
- [`crates/samueldb-stream/src/restart_resume.rs`](../../crates/samueldb-stream/src/restart_resume.contract.md#failure-decisions-r114)
- [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#failure-decisions-r114)
- [`crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md#failure-decisions-r114)
- [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#failure-decisions-r114)
- [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#failure-decisions-r114)
- [`crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#failure-decisions-r114)
- [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md#failure-decisions-r114)
- [`crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#failure-decisions-r114)

## Values, encoding, and model semantics
- [`crates/samueldb-encoding/src/composite_encoding.rs`](../../crates/samueldb-encoding/src/composite_encoding.contract.md#failure-decisions-r114)
- [`crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#failure-decisions-r114)
- [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#failure-decisions-r114)
- [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#failure-decisions-r114)
- [`crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#failure-decisions-r114)
- [`crates/samueldb-model/src/event/event.rs`](../../crates/samueldb-model/src/event/event.contract.md#failure-decisions-r114)
- [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#failure-decisions-r114)
- [`crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md#failure-decisions-r114)
- [`crates/samueldb-model/src/media/selector.rs`](../../crates/samueldb-model/src/media/selector.contract.md#failure-decisions-r114)
- [`crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md#failure-decisions-r114)
- [`crates/samueldb-model/src/spatial/geometry.rs`](../../crates/samueldb-model/src/spatial/geometry.contract.md#failure-decisions-r114)
- [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#failure-decisions-r114)
- [`crates/samueldb-numeric/src/digit_count.rs`](../../crates/samueldb-numeric/src/digit_count.contract.md#failure-decisions-r114)
- [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#failure-decisions-r114)
- [`crates/samueldb-numeric/src/limb.rs`](../../crates/samueldb-numeric/src/limb.contract.md#failure-decisions-r114)
- [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#failure-decisions-r114)
- [`crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#failure-decisions-r114)
- [`crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#failure-decisions-r114)
- [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#failure-decisions-r114)
- [`crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#failure-decisions-r114)
- [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#failure-decisions-r114)
- [`crates/samueldb-types/src/reference.rs`](../../crates/samueldb-types/src/reference.contract.md#failure-decisions-r114)
- [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#failure-decisions-r114)
- [`crates/samueldb-types/src/type_id.rs`](../../crates/samueldb-types/src/type_id.contract.md#failure-decisions-r114)

## Storage, WAL, backup and recovery
- [`crates/samueldb-archive-format/src/ap1/mod.rs`](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#failure-decisions-r114)
- [`crates/samueldb-archive-format/src/ap1/verify/mod.rs`](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#failure-decisions-r114)
- [`crates/samueldb-archive-format/src/error.rs`](../../crates/samueldb-archive-format/src/error.contract.md#failure-decisions-r114)
- [`crates/samueldb-archive-format/src/lib.rs`](../../crates/samueldb-archive-format/src/lib.contract.md#failure-decisions-r114)
- [`crates/samueldb-backup/src/backup.rs`](../../crates/samueldb-backup/src/backup.contract.md#failure-decisions-r114)
- [`crates/samueldb-backup/src/distributed_cut.rs`](../../crates/samueldb-backup/src/distributed_cut.contract.md#failure-decisions-r114)
- [`crates/samueldb-backup/src/lib.rs`](../../crates/samueldb-backup/src/lib.contract.md#failure-decisions-r114)
- [`crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md#failure-decisions-r114)
- [`crates/samueldb-checkpoint/src/checkpoint.rs`](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#failure-decisions-r114)
- [`crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#failure-decisions-r114)
- [`crates/samueldb-recovery/src/lib.rs`](../../crates/samueldb-recovery/src/lib.contract.md#failure-decisions-r114)
- [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#failure-decisions-r114)
- [`crates/samueldb-recovery/src/scrub.rs`](../../crates/samueldb-recovery/src/scrub.contract.md#failure-decisions-r114)
- [`crates/samueldb-recovery/src/validation.rs`](../../crates/samueldb-recovery/src/validation.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-api/src/lib.rs`](../../crates/samueldb-storage-api/src/lib.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-native/src/allocator.rs`](../../crates/samueldb-storage-native/src/allocator.contract.md#failure-decisions-r114)
- [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#failure-decisions-r114)
- [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#failure-decisions-r114)

## Binding and query execution
- [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#failure-decisions-r114)
- [`crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md#failure-decisions-r114)
- [`crates/samueldb-adaptive/src/partition_advisor.rs`](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#failure-decisions-r114)
- [`crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md#failure-decisions-r114)
- [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#failure-decisions-r114)
- [`crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#failure-decisions-r114)
- [`crates/samueldb-catalog/src/object.rs`](../../crates/samueldb-catalog/src/object.contract.md#failure-decisions-r114)
- [`crates/samueldb-catalog/src/object_id.rs`](../../crates/samueldb-catalog/src/object_id.contract.md#failure-decisions-r114)
- [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#failure-decisions-r114)
- [`crates/samueldb-index-hash/src/lib.rs`](../../crates/samueldb-index-hash/src/lib.contract.md#failure-decisions-r114)
- [`crates/samueldb-index-spatial/src/lib.rs`](../../crates/samueldb-index-spatial/src/lib.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/execution/aggregation.rs`](../../crates/samueldb-query/src/execution/aggregation.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/execution/document_path.rs`](../../crates/samueldb-query/src/execution/document_path.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/execution/spatial_join.rs`](../../crates/samueldb-query/src/execution/spatial_join.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/execution/time_buckets.rs`](../../crates/samueldb-query/src/execution/time_buckets.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/optimizer/rules.rs`](../../crates/samueldb-query/src/optimizer/rules.contract.md#failure-decisions-r114)
- [`crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md#failure-decisions-r114)
- [`crates/samueldb-schema/src/field.rs`](../../crates/samueldb-schema/src/field.contract.md#failure-decisions-r114)
- [`crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md#failure-decisions-r114)
- [`crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#failure-decisions-r114)

## Language semantics and tools
- [`crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/key_lookup.rs`](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/media_read.rs`](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/mod.rs`](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/policy.rs`](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/spatial.rs`](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/subscription.rs`](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/tensor_slice.rs`](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/time_series.rs`](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#failure-decisions-r114)
- [`crates/languages/samueldb-sdl/src/parser/vector_search.rs`](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#failure-decisions-r114)

## Operational and security boundaries
- [`apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#failure-decisions-r114)
- [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#failure-decisions-r114)
- [`crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#failure-decisions-r114)
- [`crates/samueldb-cli/src/commands/schema.rs`](../../crates/samueldb-cli/src/commands/schema.contract.md#failure-decisions-r114)
- [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#failure-decisions-r114)
- [`crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#failure-decisions-r114)
- [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#failure-decisions-r114)
- [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#failure-decisions-r114)
- [`crates/samueldb-client/src/foreign_source.rs`](../../crates/samueldb-client/src/foreign_source.contract.md#failure-decisions-r114)
- [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#failure-decisions-r114)
- [`crates/samueldb-error/src/error.rs`](../../crates/samueldb-error/src/error.contract.md#failure-decisions-r114)
- [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#failure-decisions-r114)
- [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#failure-decisions-r114)
- [`crates/samueldb-extension-api/src/pure_validation.rs`](../../crates/samueldb-extension-api/src/pure_validation.contract.md#failure-decisions-r114)
- [`crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#failure-decisions-r114)
- [`crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#failure-decisions-r114)
- [`crates/samueldb-observability/src/metrics.rs`](../../crates/samueldb-observability/src/metrics.contract.md#failure-decisions-r114)
- [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#failure-decisions-r114)
- [`crates/samueldb-protocol/src/negotiation.rs`](../../crates/samueldb-protocol/src/negotiation.contract.md#failure-decisions-r114)
- [`crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#failure-decisions-r114)
- [`crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#failure-decisions-r114)
- [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#failure-decisions-r114)
- [`crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#failure-decisions-r114)
- [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#failure-decisions-r114)

## Evidence and harness outcomes
- [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#failure-decisions-r114)
- [`crates/samueldb-testkit/src/property.rs`](../../crates/samueldb-testkit/src/property.contract.md#failure-decisions-r114)
- [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#failure-decisions-r114)
- [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#failure-decisions-r114)
- [`examples/backup_restore/src/main.rs`](../../examples/backup_restore/src/main.contract.md#failure-decisions-r114)
- [`examples/distributed/src/main.rs`](../../examples/distributed/src/main.contract.md#failure-decisions-r114)
- [`examples/graph/src/main.rs`](../../examples/graph/src/main.contract.md#failure-decisions-r114)
- [`examples/relational/src/main.rs`](../../examples/relational/src/main.contract.md#failure-decisions-r114)
- [`examples/transactions/src/main.rs`](../../examples/transactions/src/main.contract.md#failure-decisions-r114)
- [`tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#failure-decisions-r114)
- [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#failure-decisions-r114)
- [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#failure-decisions-r114)
- [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#failure-decisions-r114)
- [`tests/fault/network_partition.rs`](../../tests/fault/network_partition.contract.md#failure-decisions-r114)
- [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#failure-decisions-r114)
- [`tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#failure-decisions-r114)
- [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#failure-decisions-r114)
- [`tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#failure-decisions-r114)
- [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#failure-decisions-r114)
- [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#failure-decisions-r114)
- [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#failure-decisions-r114)
- [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#failure-decisions-r114)
- [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#failure-decisions-r114)
- [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#failure-decisions-r114)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: Transactions, scopes, and resumable work | Review section |
| Ownership | L15: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L134: Operational and security boundaries | Review section |
| Integration | L15: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L134: Operational and security boundaries | Review section |
| Errors | L1: SamuelDB · Failure decisions, third wave | Review section |
| Recovery | L1: SamuelDB · Failure decisions, third wave | Review section |
| Serialization | L41: Values, encoding, and model semantics | Review section |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
