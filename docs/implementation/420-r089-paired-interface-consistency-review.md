---
document_id: "SDB-DOC-EBB8F6123B0C3487DEA4"
title: "SamuelDB · Paired interface consistency review"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/420-r089-paired-interface-consistency-review"
contract_level: 3
design_path: "docs/implementation/420-r089-paired-interface-consistency-review.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "f22af5ffd5357ec70fb7daa35123c70e9c77ef26dcdb876ca24ec172c004b4e1"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4888a4276585cc4ca2935bbcaa15765f005739ef7b972b3f3bf7ffaaea55902b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Paired interface consistency review

**Revision 089 · design only.** After the 669-file [implementation handoff](419-r088-complete-file-implementation-handoff.md), this pass reconciles 72 cross-module boundaries across 144 existing companion contracts. Each rule adds reciprocal obligations, including what the producer can prove, what the consumer must still check, and the expected refusal behavior. Fixture descriptions are implementer acceptance criteria, not executed SamuelDB runtime tests.

## Decisions that prevent conflicting implementations

- A replication member owns its group election and durable log; the distributed coordination adapter consumes committed proof and does not run a second election or log.
- Cluster CLI and discovery are not topology writers. They render a scoped authority outcome or produce an inert observation/proposal respectively.
- Checkpoint metadata names exact source roots, cut and receipt dependencies; backup verification judges artifacts; an LSM run seal is private physical evidence, not transaction or manifest publication.
- Cost estimation cannot deploy or roll back. Adaptive rollback does not own savepoints. An index error classifier cannot emit rows, and a private execution pipeline does not publish a checkpoint.
- Record fields use the pinned codec/descriptor order for G1-V/D1C. Display scale is separate from numeric equality and exact arithmetic.
- No new profile, interface capability or storage bytes are introduced. Existing target qualification, [Safe Rust](52-safe-rust-and-contract-governance.md), [authority design](83-cross-crate-authority-boundaries.md) and master audit states control; P099/P100 remain open.

## Review and acceptance

Record both halves under the same seam identifier, exact target/profile, authority generation and fixture schedule; compare producer observations and consumer decisions rather than inferred possession of proof. Include retained pins or budget on failure, actual reached boundary, scoped no-effects, and whether a claimed success is a typed result, committed disposition or verified durable completion. Optional paths must be proven separately, never inferred from the initial G1-V/D1C implementation pass.

## Seam register

### N01

- [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#paired-interface-r089--n01)
- [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#paired-interface-r089--n01)

### N02

- [`crates/samueldb-numeric/src/rounding.rs`](../../crates/samueldb-numeric/src/rounding.contract.md#paired-interface-r089--n02)
- [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#paired-interface-r089--n02)

### N03

- [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#paired-interface-r089--n03)
- [`crates/samueldb-encoding/src/composite_encoding.rs`](../../crates/samueldb-encoding/src/composite_encoding.contract.md#paired-interface-r089--n03)

### N04

- [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#paired-interface-r089--n04)
- [`crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md#paired-interface-r089--n04)

### N05

- [`crates/samueldb-types/src/extension.rs`](../../crates/samueldb-types/src/extension.contract.md#paired-interface-r089--n05)
- [`crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#paired-interface-r089--n05)

### N06

- [`crates/samueldb-encoding/src/checksum.rs`](../../crates/samueldb-encoding/src/checksum.contract.md#paired-interface-r089--n06)
- [`crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#paired-interface-r089--n06)

### N07

- [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#paired-interface-r089--n07)
- [`crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#paired-interface-r089--n07)

### N08

- [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#paired-interface-r089--n08)
- [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#paired-interface-r089--n08)

### N09

- [`crates/samueldb-model/src/media/revision.rs`](../../crates/samueldb-model/src/media/revision.contract.md#paired-interface-r089--n09)
- [`crates/samueldb-model/src/media/selector.rs`](../../crates/samueldb-model/src/media/selector.contract.md#paired-interface-r089--n09)

### N10

- [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#paired-interface-r089--n10)
- [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#paired-interface-r089--n10)

### N11

- [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#paired-interface-r089--n11)
- [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#paired-interface-r089--n11)

### N12

- [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#paired-interface-r089--n12)
- [`crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md#paired-interface-r089--n12)

### O01

- [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#paired-interface-r089--o01)
- [`crates/samueldb-server/src/connection.rs`](../../crates/samueldb-server/src/connection.contract.md#paired-interface-r089--o01)

### O02

- [`crates/samueldb-security/src/principal.rs`](../../crates/samueldb-security/src/principal.contract.md#paired-interface-r089--o02)
- [`crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#paired-interface-r089--o02)

### O03

- [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#paired-interface-r089--o03)
- [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#paired-interface-r089--o03)

### O04

- [`crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#paired-interface-r089--o04)
- [`crates/samueldb-cli/src/output.rs`](../../crates/samueldb-cli/src/output.contract.md#paired-interface-r089--o04)

### O05

- [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#paired-interface-r089--o05)
- [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#paired-interface-r089--o05)

### O06

- [`crates/samueldb-registry/src/provider.rs`](../../crates/samueldb-registry/src/provider.contract.md#paired-interface-r089--o06)
- [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#paired-interface-r089--o06)

### O07

- [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#paired-interface-r089--o07)
- [`crates/samueldb-observability/src/redaction.rs`](../../crates/samueldb-observability/src/redaction.contract.md#paired-interface-r089--o07)

### O08

- [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#paired-interface-r089--o08)
- [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#paired-interface-r089--o08)

### O09

- [`crates/samueldb-server/src/server.rs`](../../crates/samueldb-server/src/server.contract.md#paired-interface-r089--o09)
- [`crates/samueldb-server/src/shutdown.rs`](../../crates/samueldb-server/src/shutdown.contract.md#paired-interface-r089--o09)

### O10

- [`crates/samueldb-observability/src/metrics.rs`](../../crates/samueldb-observability/src/metrics.contract.md#paired-interface-r089--o10)
- [`crates/samueldb-cli/src/commands/diagnostics.rs`](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#paired-interface-r089--o10)

### O11

- [`crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#paired-interface-r089--o11)
- [`crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#paired-interface-r089--o11)

### O12

- [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#paired-interface-r089--o12)
- [`crates/samueldb-cli/src/commands/cluster.rs`](../../crates/samueldb-cli/src/commands/cluster.contract.md#paired-interface-r089--o12)

### Q01

- [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#paired-interface-r089--q01)
- [`crates/languages/samueldb-sdl/src/lowering.rs`](../../crates/languages/samueldb-sdl/src/lowering.contract.md#paired-interface-r089--q01)

### Q02

- [`crates/languages/samueldb-language-api/src/request.rs`](../../crates/languages/samueldb-language-api/src/request.contract.md#paired-interface-r089--q02)
- [`crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#paired-interface-r089--q02)

### Q03

- [`crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md#paired-interface-r089--q03)
- [`crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#paired-interface-r089--q03)

### Q04

- [`crates/samueldb-catalog/src/object.rs`](../../crates/samueldb-catalog/src/object.contract.md#paired-interface-r089--q04)
- [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#paired-interface-r089--q04)

### Q05

- [`crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#paired-interface-r089--q05)
- [`crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#paired-interface-r089--q05)

### Q06

- [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#paired-interface-r089--q06)
- [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#paired-interface-r089--q06)

### Q07

- [`crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#paired-interface-r089--q07)
- [`crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md#paired-interface-r089--q07)

### Q08

- [`crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#paired-interface-r089--q08)
- [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#paired-interface-r089--q08)

### Q09

- [`crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md#paired-interface-r089--q09)
- [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#paired-interface-r089--q09)

### Q10

- [`crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md#paired-interface-r089--q10)
- [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#paired-interface-r089--q10)

### Q11

- [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#paired-interface-r089--q11)
- [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#paired-interface-r089--q11)

### Q12

- [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#paired-interface-r089--q12)
- [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#paired-interface-r089--q12)

### S01

- [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#paired-interface-r089--s01)
- [`crates/samueldb-recovery/src/analysis.rs`](../../crates/samueldb-recovery/src/analysis.contract.md#paired-interface-r089--s01)

### S02

- [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#paired-interface-r089--s02)
- [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#paired-interface-r089--s02)

### S03

- [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#paired-interface-r089--s03)
- [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#paired-interface-r089--s03)

### S04

- [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#paired-interface-r089--s04)
- [`crates/samueldb-checkpoint/src/validation.rs`](../../crates/samueldb-checkpoint/src/validation.contract.md#paired-interface-r089--s04)

### S05

- [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#paired-interface-r089--s05)
- [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#paired-interface-r089--s05)

### S06

- [`crates/samueldb-backup/src/snapshot.rs`](../../crates/samueldb-backup/src/snapshot.contract.md#paired-interface-r089--s06)
- [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#paired-interface-r089--s06)

### S07

- [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#paired-interface-r089--s07)
- [`crates/samueldb-backup/src/point_in_time.rs`](../../crates/samueldb-backup/src/point_in_time.contract.md#paired-interface-r089--s07)

### S08

- [`crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md#paired-interface-r089--s08)
- [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#paired-interface-r089--s08)

### S09

- [`crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#paired-interface-r089--s09)
- [`crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#paired-interface-r089--s09)

### S10

- [`crates/samueldb-archive-format/src/ap1/manifest.rs`](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#paired-interface-r089--s10)
- [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#paired-interface-r089--s10)

### S11

- [`crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md#paired-interface-r089--s11)
- [`crates/samueldb-storage-lsm/src/manifest.rs`](../../crates/samueldb-storage-lsm/src/manifest.contract.md#paired-interface-r089--s11)

### T01

- [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#paired-interface-r089--t01)
- [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#paired-interface-r089--t01)

### T02

- [`crates/samueldb-resource/src/reservation.rs`](../../crates/samueldb-resource/src/reservation.contract.md#paired-interface-r089--t02)
- [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#paired-interface-r089--t02)

### T03

- [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md#paired-interface-r089--t03)
- [`crates/samueldb-mvcc/src/snapshot.rs`](../../crates/samueldb-mvcc/src/snapshot.contract.md#paired-interface-r089--t03)

### T04

- [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md#paired-interface-r089--t04)
- [`crates/samueldb-mvcc/src/conflict.rs`](../../crates/samueldb-mvcc/src/conflict.contract.md#paired-interface-r089--t04)

### T05

- [`crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#paired-interface-r089--t05)
- [`crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md#paired-interface-r089--t05)

### T06

- [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md#paired-interface-r089--t06)
- [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#paired-interface-r089--t06)

### T07

- [`crates/samueldb-replication/src/replica.rs`](../../crates/samueldb-replication/src/replica.contract.md#paired-interface-r089--t07)
- [`crates/samueldb-distributed/src/consensus.rs`](../../crates/samueldb-distributed/src/consensus.contract.md#paired-interface-r089--t07)

### T08

- [`crates/samueldb-distributed/src/routing.rs`](../../crates/samueldb-distributed/src/routing.contract.md#paired-interface-r089--t08)
- [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#paired-interface-r089--t08)

### T09

- [`crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#paired-interface-r089--t09)
- [`crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#paired-interface-r089--t09)

### T10

- [`crates/samueldb-cluster/src/membership.rs`](../../crates/samueldb-cluster/src/membership.contract.md#paired-interface-r089--t10)
- [`crates/samueldb-distributed/src/rebalance.rs`](../../crates/samueldb-distributed/src/rebalance.contract.md#paired-interface-r089--t10)

### T11

- [`crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#paired-interface-r089--t11)
- [`crates/samueldb-cdc/src/change_feed.rs`](../../crates/samueldb-cdc/src/change_feed.contract.md#paired-interface-r089--t11)

### T12

- [`crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#paired-interface-r089--t12)
- [`crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#paired-interface-r089--t12)

### T13

- [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#paired-interface-r089--t13)
- [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md#paired-interface-r089--t13)

### V01

- [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#paired-interface-r089--v01)
- [`examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#paired-interface-r089--v01)

### V02

- [`crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#paired-interface-r089--v02)
- [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#paired-interface-r089--v02)

### V03

- [`crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#paired-interface-r089--v03)
- [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#paired-interface-r089--v03)

### V04

- [`tests/fault/serializable_predicate_fences.rs`](../../tests/fault/serializable_predicate_fences.contract.md#paired-interface-r089--v04)
- [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#paired-interface-r089--v04)

### V05

- [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#paired-interface-r089--v05)
- [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#paired-interface-r089--v05)

### V06

- [`fuzz/fuzz_targets/protocol_decode.rs`](../../fuzz/fuzz_targets/protocol_decode.contract.md#paired-interface-r089--v06)
- [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#paired-interface-r089--v06)

### V07

- [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#paired-interface-r089--v07)
- [`tests/integration/media_search.rs`](../../tests/integration/media_search.contract.md#paired-interface-r089--v07)

### V08

- [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#paired-interface-r089--v08)
- [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#paired-interface-r089--v08)

### V09

- [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#paired-interface-r089--v09)
- [`tests/security/tenant_isolation.rs`](../../tests/security/tenant_isolation.contract.md#paired-interface-r089--v09)

### V10

- [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#paired-interface-r089--v10)
- [`tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md#paired-interface-r089--v10)

### V11

- [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#paired-interface-r089--v11)
- [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#paired-interface-r089--v11)

### V12

- [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#paired-interface-r089--v12)
- [`tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md#paired-interface-r089--v12)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L9: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L1: SamuelDB · Paired interface consistency review | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L1: SamuelDB · Paired interface consistency review | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L16: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L16: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Errors | L10: literal candidate | Review context |
| Recovery | L10: literal candidate | Review context |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L12: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L14: Review and acceptance | Review section |
| Acceptance criteria | L14: Review and acceptance | Review section |
| Traceability | L18: Seam register | Review section |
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
| Acceptance evidence | L15–18, Review and acceptance; L17: Record both halves under the same seam identifier, exact target/profile, authority generation and fixture schedule; compare producer observations and consumer decisions rather than inferred possession of proof. Include retained pins or budget on failure, actual reached boundary, scoped no-effects, and whether a claimed success is a typed result, committed disposition or verified durable completion. Optional paths must be proven separately, never inferred from the initial G1-V/D1C implementation  […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
