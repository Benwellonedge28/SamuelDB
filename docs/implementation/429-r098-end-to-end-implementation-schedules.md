---
document_id: "SDB-DOC-2972DD9C440124BE86EC"
title: "SamuelDB · End-to-end implementation schedules"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/429-r098-end-to-end-implementation-schedules"
contract_level: 3
design_path: "docs/implementation/429-r098-end-to-end-implementation-schedules.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "2f464485445d51e9ad8c53e8174e96bb05dcd15ab449ae94a806789126928637"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "937922cccbd6e15f358a1141be42e29d3c116578cc170fb26446fc07d36b8f61"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · End-to-end implementation schedules

**Revision 098 · design only.** Adds 48 deterministic end-to-end schedules spanning 144 existing companion contracts. Every scenario links three ordered responsibilities, a failure/refusal or controlled interruption, authoritative observations and cleanup. This supplements the [669-file acceptance inventory](428-r097-complete-acceptance-inventory.md) and [paired handoff matrix](424-r093-complete-cross-module-handoff.md); it does not claim that any database test has run. All schedules are **NotRun**.

## Execution protocol

1. Freeze the exact profile, resolved scope/incarnation, fixture input and an independent expected action/receipt/visibility record. Required host/provider/build qualification is checked before running the eligible case.
2. Instrument the named phases per operation/ownership generation. Emit phase boundaries only after the required exact evidence, then place the controlled fault or refusal at its named phase. Detect and invalidate fixtures where a required boundary was not reached.
3. Repeat independently with its control, changing only the intended timing, role, extent or eligibility fact. Observe operation decision, returned result, publication, resource/retention ownership and original retry/receipt proof as separate values. Private staging, copied bytes, a valid diagnostic or a transport acknowledgment alone cannot certify a committed effect.
4. After interruption, re-open or re-resolve under original identity and approved authority as appropriate to the profile. Check exact expected result and unchanged unrelated state; validate drained ownership without releasing resources that remain required by actual readers or authority.
5. Use the existing [verdict and evidence rules](425-r094-implementation-acceptance-cards.md#evidence-record-and-verdicts). A mismatched scope, proof, or changed phase is Fail or Incomplete under its declared case. Unsupported profiles stay unsupported; do not silently switch to a simpler mode.

## Representative decisions to make observable

| Scenario | Required distinction |
|---|---|
| T01 | Obsolete composition success vs current activated readiness |
| T02 | Before/after volatile root switch; exact retention charge transfer |
| T03 | Durable owner decision vs unresolved append/barrier vs caller delivery |
| T04 | Original coordinator/roster vs responsive replacement or partial apply |
| T05 | Exact original offline group and receipt vs truncated device progress |
| T06 | Staged event, authorized delivery and verified durable checkpoint |
| T07 | Frozen source continuity and imported receipt vs staging completion |
| T08 | A retired branch vs independently retained root or uncertain reclaim |

Profiles, artifact formats and capability admission remain unchanged. The [first build sequence](416-r085-first-implementation-handoff.md), [Safe Rust policy](52-safe-rust-and-contract-governance.md), and master [depth ledger](depth-audit/README.md) still control implementation, qualification and final design closure.

## Schedule register

## Authority, transactions and cross-owner release

### T01

1. [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#end-to-end-schedule-r098-t01-1)
2. [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#end-to-end-schedule-r098-t01-2)
3. [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#end-to-end-schedule-r098-t01-3)

### T02

1. [`crates/samueldb-resource/src/reservation.rs`](../../crates/samueldb-resource/src/reservation.contract.md#end-to-end-schedule-r098-t02-1)
2. [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md#end-to-end-schedule-r098-t02-2)
3. [`crates/samueldb-mvcc/src/snapshot.rs`](../../crates/samueldb-mvcc/src/snapshot.contract.md#end-to-end-schedule-r098-t02-3)

### T03

1. [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md#end-to-end-schedule-r098-t03-1)
2. [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#end-to-end-schedule-r098-t03-2)
3. [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md#end-to-end-schedule-r098-t03-3)

### T04

1. [`crates/samueldb-distributed/src/routing.rs`](../../crates/samueldb-distributed/src/routing.contract.md#end-to-end-schedule-r098-t04-1)
2. [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#end-to-end-schedule-r098-t04-2)
3. [`crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#end-to-end-schedule-r098-t04-3)

### T05

1. [`crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#end-to-end-schedule-r098-t05-1)
2. [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#end-to-end-schedule-r098-t05-2)
3. [`crates/samueldb-sync/src/checkpoint.rs`](../../crates/samueldb-sync/src/checkpoint.contract.md#end-to-end-schedule-r098-t05-3)

### T06

1. [`crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md#end-to-end-schedule-r098-t06-1)
2. [`crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#end-to-end-schedule-r098-t06-2)
3. [`crates/samueldb-stream/src/restart_resume.rs`](../../crates/samueldb-stream/src/restart_resume.contract.md#end-to-end-schedule-r098-t06-3)

### T07

1. [`crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md#end-to-end-schedule-r098-t07-1)
2. [`crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md#end-to-end-schedule-r098-t07-2)
3. [`crates/samueldb-ingestion/src/import.rs`](../../crates/samueldb-ingestion/src/import.contract.md#end-to-end-schedule-r098-t07-3)

### T08

1. [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#end-to-end-schedule-r098-t08-1)
2. [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#end-to-end-schedule-r098-t08-2)
3. [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#end-to-end-schedule-r098-t08-3)

## Canonical values and model-level provenance

### N01

1. [`crates/samueldb-numeric/src/bigint.rs`](../../crates/samueldb-numeric/src/bigint.contract.md#end-to-end-schedule-r098-n01-1)
2. [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#end-to-end-schedule-r098-n01-2)
3. [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#end-to-end-schedule-r098-n01-3)

### N02

1. [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#end-to-end-schedule-r098-n02-1)
2. [`crates/samueldb-encoding/src/composite_encoding.rs`](../../crates/samueldb-encoding/src/composite_encoding.contract.md#end-to-end-schedule-r098-n02-2)
3. [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#end-to-end-schedule-r098-n02-3)

### N03

1. [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#end-to-end-schedule-r098-n03-1)
2. [`crates/samueldb-numeric/src/rounding.rs`](../../crates/samueldb-numeric/src/rounding.contract.md#end-to-end-schedule-r098-n03-2)
3. [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#end-to-end-schedule-r098-n03-3)

### N04

1. [`crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#end-to-end-schedule-r098-n04-1)
2. [`crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md#end-to-end-schedule-r098-n04-2)
3. [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#end-to-end-schedule-r098-n04-3)

### N05

1. [`crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md#end-to-end-schedule-r098-n05-1)
2. [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#end-to-end-schedule-r098-n05-2)
3. [`crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md#end-to-end-schedule-r098-n05-3)

### N06

1. [`crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md#end-to-end-schedule-r098-n06-1)
2. [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#end-to-end-schedule-r098-n06-2)
3. [`crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#end-to-end-schedule-r098-n06-3)

### N07

1. [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#end-to-end-schedule-r098-n07-1)
2. [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#end-to-end-schedule-r098-n07-2)
3. [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#end-to-end-schedule-r098-n07-3)

### N08

1. [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#end-to-end-schedule-r098-n08-1)
2. [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#end-to-end-schedule-r098-n08-2)
3. [`crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#end-to-end-schedule-r098-n08-3)

## Physical proof, restart and artifact custody

### S01

1. [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#end-to-end-schedule-r098-s01-1)
2. [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#end-to-end-schedule-r098-s01-2)
3. [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#end-to-end-schedule-r098-s01-3)

### S02

1. [`crates/samueldb-checkpoint/src/validation.rs`](../../crates/samueldb-checkpoint/src/validation.contract.md#end-to-end-schedule-r098-s02-1)
2. [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#end-to-end-schedule-r098-s02-2)
3. [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#end-to-end-schedule-r098-s02-3)

### S03

1. [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#end-to-end-schedule-r098-s03-1)
2. [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#end-to-end-schedule-r098-s03-2)
3. [`crates/samueldb-recovery/src/analysis.rs`](../../crates/samueldb-recovery/src/analysis.contract.md#end-to-end-schedule-r098-s03-3)

### S04

1. [`crates/samueldb-backup/src/snapshot.rs`](../../crates/samueldb-backup/src/snapshot.contract.md#end-to-end-schedule-r098-s04-1)
2. [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#end-to-end-schedule-r098-s04-2)
3. [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#end-to-end-schedule-r098-s04-3)

### S05

1. [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#end-to-end-schedule-r098-s05-1)
2. [`crates/samueldb-backup/src/incremental.rs`](../../crates/samueldb-backup/src/incremental.contract.md#end-to-end-schedule-r098-s05-2)
3. [`crates/samueldb-backup/src/point_in_time.rs`](../../crates/samueldb-backup/src/point_in_time.contract.md#end-to-end-schedule-r098-s05-3)

### S06

1. [`crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#end-to-end-schedule-r098-s06-1)
2. [`crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#end-to-end-schedule-r098-s06-2)
3. [`crates/samueldb-backup/src/protected_cut.rs`](../../crates/samueldb-backup/src/protected_cut.contract.md#end-to-end-schedule-r098-s06-3)

### S07

1. [`crates/samueldb-archive-format/src/ap1/manifest.rs`](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#end-to-end-schedule-r098-s07-1)
2. [`crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#end-to-end-schedule-r098-s07-2)
3. [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#end-to-end-schedule-r098-s07-3)

### S08

1. [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#end-to-end-schedule-r098-s08-1)
2. [`crates/samueldb-storage-api/src/error.rs`](../../crates/samueldb-storage-api/src/error.contract.md#end-to-end-schedule-r098-s08-2)
3. [`crates/samueldb-recovery/src/undo.rs`](../../crates/samueldb-recovery/src/undo.contract.md#end-to-end-schedule-r098-s08-3)

## Bound queries, deterministic execution and derived work

### Q01

1. [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#end-to-end-schedule-r098-q01-1)
2. [`crates/languages/samueldb-sdl/src/lowering.rs`](../../crates/languages/samueldb-sdl/src/lowering.contract.md#end-to-end-schedule-r098-q01-2)
3. [`crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#end-to-end-schedule-r098-q01-3)

### Q02

1. [`crates/samueldb-catalog/src/validation.rs`](../../crates/samueldb-catalog/src/validation.contract.md#end-to-end-schedule-r098-q02-1)
2. [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#end-to-end-schedule-r098-q02-2)
3. [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#end-to-end-schedule-r098-q02-3)

### Q03

1. [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#end-to-end-schedule-r098-q03-1)
2. [`crates/samueldb-query/src/execution/sort.rs`](../../crates/samueldb-query/src/execution/sort.contract.md#end-to-end-schedule-r098-q03-2)
3. [`crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#end-to-end-schedule-r098-q03-3)

### Q04

1. [`crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#end-to-end-schedule-r098-q04-1)
2. [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#end-to-end-schedule-r098-q04-2)
3. [`crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#end-to-end-schedule-r098-q04-3)

### Q05

1. [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#end-to-end-schedule-r098-q05-1)
2. [`crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#end-to-end-schedule-r098-q05-2)
3. [`crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md#end-to-end-schedule-r098-q05-3)

### Q06

1. [`crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#end-to-end-schedule-r098-q06-1)
2. [`crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#end-to-end-schedule-r098-q06-2)
3. [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#end-to-end-schedule-r098-q06-3)

### Q07

1. [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#end-to-end-schedule-r098-q07-1)
2. [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#end-to-end-schedule-r098-q07-2)
3. [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#end-to-end-schedule-r098-q07-3)

### Q08

1. [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#end-to-end-schedule-r098-q08-1)
2. [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#end-to-end-schedule-r098-q08-2)
3. [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#end-to-end-schedule-r098-q08-3)

## Operational authority and outward delivery

### O01

1. [`crates/samueldb-config/src/config.rs`](../../crates/samueldb-config/src/config.contract.md#end-to-end-schedule-r098-o01-1)
2. [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#end-to-end-schedule-r098-o01-2)
3. [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#end-to-end-schedule-r098-o01-3)

### O02

1. [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#end-to-end-schedule-r098-o02-1)
2. [`crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#end-to-end-schedule-r098-o02-2)
3. [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#end-to-end-schedule-r098-o02-3)

### O03

1. [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#end-to-end-schedule-r098-o03-1)
2. [`crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#end-to-end-schedule-r098-o03-2)
3. [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#end-to-end-schedule-r098-o03-3)

### O04

1. [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#end-to-end-schedule-r098-o04-1)
2. [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#end-to-end-schedule-r098-o04-2)
3. [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#end-to-end-schedule-r098-o04-3)

### O05

1. [`crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#end-to-end-schedule-r098-o05-1)
2. [`crates/samueldb-cli/src/output.rs`](../../crates/samueldb-cli/src/output.contract.md#end-to-end-schedule-r098-o05-2)
3. [`crates/samueldb-error/src/error.rs`](../../crates/samueldb-error/src/error.contract.md#end-to-end-schedule-r098-o05-3)

### O06

1. [`crates/samueldb-security/src/privacy.rs`](../../crates/samueldb-security/src/privacy.contract.md#end-to-end-schedule-r098-o06-1)
2. [`crates/samueldb-security/src/share_grant.rs`](../../crates/samueldb-security/src/share_grant.contract.md#end-to-end-schedule-r098-o06-2)
3. [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#end-to-end-schedule-r098-o06-3)

### O07

1. [`crates/samueldb-extension-api/src/pure_validation.rs`](../../crates/samueldb-extension-api/src/pure_validation.contract.md#end-to-end-schedule-r098-o07-1)
2. [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md#end-to-end-schedule-r098-o07-2)
3. [`crates/samueldb-extension-api/src/permission.rs`](../../crates/samueldb-extension-api/src/permission.contract.md#end-to-end-schedule-r098-o07-3)

### O08

1. [`crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#end-to-end-schedule-r098-o08-1)
2. [`crates/samueldb-client/src/foreign_source.rs`](../../crates/samueldb-client/src/foreign_source.contract.md#end-to-end-schedule-r098-o08-2)
3. [`crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md#end-to-end-schedule-r098-o08-3)

## Independent test controls and observation

### V01

1. [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#end-to-end-schedule-r098-v01-1)
2. [`crates/samueldb-testkit/src/fault_injection.rs`](../../crates/samueldb-testkit/src/fault_injection.contract.md#end-to-end-schedule-r098-v01-2)
3. [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#end-to-end-schedule-r098-v01-3)

### V02

1. [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#end-to-end-schedule-r098-v02-1)
2. [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#end-to-end-schedule-r098-v02-2)
3. [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#end-to-end-schedule-r098-v02-3)

### V03

1. [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#end-to-end-schedule-r098-v03-1)
2. [`tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#end-to-end-schedule-r098-v03-2)
3. [`tests/security/authorization.rs`](../../tests/security/authorization.contract.md#end-to-end-schedule-r098-v03-3)

### V04

1. [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#end-to-end-schedule-r098-v04-1)
2. [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#end-to-end-schedule-r098-v04-2)
3. [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#end-to-end-schedule-r098-v04-3)

### V05

1. [`fuzz/fuzz_targets/query_parse.rs`](../../fuzz/fuzz_targets/query_parse.contract.md#end-to-end-schedule-r098-v05-1)
2. [`tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md#end-to-end-schedule-r098-v05-2)
3. [`tests/integration/sdl_conformance.rs`](../../tests/integration/sdl_conformance.contract.md#end-to-end-schedule-r098-v05-3)

### V06

1. [`tests/fault/offline_grant_expiry.rs`](../../tests/fault/offline_grant_expiry.contract.md#end-to-end-schedule-r098-v06-1)
2. [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#end-to-end-schedule-r098-v06-2)
3. [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#end-to-end-schedule-r098-v06-3)

### V07

1. [`tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#end-to-end-schedule-r098-v07-1)
2. [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#end-to-end-schedule-r098-v07-2)
3. [`tests/integration/media_search.rs`](../../tests/integration/media_search.contract.md#end-to-end-schedule-r098-v07-3)

### V08

1. [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#end-to-end-schedule-r098-v08-1)
2. [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#end-to-end-schedule-r098-v08-2)
3. [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#end-to-end-schedule-r098-v08-3)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L30: Authority, transactions and cross-owner release | Review section |
| Does not own | L30: Authority, transactions and cross-owner release | Review section |
| Requirements | L7: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L230: Operational authority and outward delivery | Review section |
| Integration | L26: literal candidate | Review context |
| Concurrency | L42: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L8: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | L86: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L280: Independent test controls and observation | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L28: Schedule register | Review section |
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
