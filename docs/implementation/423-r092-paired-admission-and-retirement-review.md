---
document_id: "SDB-DOC-B243F33D25A1CDF8A5B2"
title: "SamuelDB · Paired admission and retirement review"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/423-r092-paired-admission-and-retirement-review"
contract_level: 3
design_path: "docs/implementation/423-r092-paired-admission-and-retirement-review.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-B243F33D25A1CDF8A5B2-EF2CBE70A6"]
referenced_requirement_ids: []
prior_document_sha256: "8d2d6431cf560bfffed14c5820962d476ead0f2a4316b93d8c646854b72effe2"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5cee5757ab0e97e7325f883cc367dc6554fa16fe3ba79a4ccaa9232fc86db443"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-B243F33D25A1CDF8A5B2-EF2CBE70A6"]}}
---

# SamuelDB · Paired admission and retirement review

**Revision 092 · design only.** This pass adds 70 reciprocal role or paired acceptance rules across 140 existing companions, disjoint from Revisions 089–091. The integration review now covers 292 paired boundaries and 584 of 669 planned source companions. Broader readiness and runtime proof remain open.

## Consequences for implementation

- Bind authorization or reserved capacity to the exact identity and generation that receives it. Do not return available credit until the owning work drains; retiring one consumer cannot unpin another.
- Replica transport and applied proof, stream delivery and progress, immutable archive bytes and writable adoption, and private stage versus committed receipt are separate evidence types and should stay separate in their interfaces.
- Refuse unsupported cross-profile representation rather than relabel it. D1C and SDL-K1 do not allow standalone Null KV values. A separately qualified nullable KV profile may represent Null without conflating it with absent or tombstoned.
- A qualified shape, digest or projection under retired metadata does not upgrade to a successor scope. Preserve original resolution identity when a response is interrupted; neither timeout nor local cleanup proves an abort.
- No format, source inventory or master-clause status changes. Use the [complete file-level handoff](419-r088-complete-file-implementation-handoff.md), [authority boundary rules](83-cross-crate-authority-boundaries.md), and [Safe Rust policy](52-safe-rust-and-contract-governance.md).

## Acceptance evidence

Record expected and observed typed outcomes at both ends of each seam. Require at least one admitted positive control and one stale/refused/ambiguous control that changes only the intended proof or cut. Capture actual scope and generation, any held dependencies and cleanup, and the appropriate observability limit. Do not claim pass where a fault barrier was not exercised. The fixture descriptions are not executed runtime evidence.

## Seam register

### N01

- [`crates/samueldb-model/src/model_id.rs`](../../crates/samueldb-model/src/model_id.contract.md#paired-interface-r092--n01)
- [`crates/samueldb-model/src/model.rs`](../../crates/samueldb-model/src/model.contract.md#paired-interface-r092--n01)

### N02

- [`crates/samueldb-model/src/spatial/topology.rs`](../../crates/samueldb-model/src/spatial/topology.contract.md#paired-interface-r092--n02)
- [`crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#paired-interface-r092--n02)

### N03

- [`crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md#paired-interface-r092--n03)
- [`crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#paired-interface-r092--n03)

### N04

- [`crates/samueldb-model/src/media/mod.rs`](../../crates/samueldb-model/src/media/mod.contract.md#paired-interface-r092--n04)
- [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#paired-interface-r092--n04)

### N05

- [`crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#paired-interface-r092--n05)
- [`crates/samueldb-model/src/tensor/mod.rs`](../../crates/samueldb-model/src/tensor/mod.contract.md#paired-interface-r092--n05)

### N06

- [`crates/samueldb-types/src/composite.rs`](../../crates/samueldb-types/src/composite.contract.md#paired-interface-r092--n06)
- [`crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#paired-interface-r092--n06)

### N07

- [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#paired-interface-r092--n07)
- [`crates/samueldb-numeric/src/bigfloat.rs`](../../crates/samueldb-numeric/src/bigfloat.contract.md#paired-interface-r092--n07)

### N08

- [`crates/samueldb-numeric/src/interval.rs`](../../crates/samueldb-numeric/src/interval.contract.md#paired-interface-r092--n08)
- [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#paired-interface-r092--n08)

### N09

- [`crates/samueldb-types/src/type_version.rs`](../../crates/samueldb-types/src/type_version.contract.md#paired-interface-r092--n09)
- [`crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#paired-interface-r092--n09)

### N10

- [`crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#paired-interface-r092--n10)
- [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#paired-interface-r092--n10)

### N11

- [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#paired-interface-r092--n11)
- [`crates/samueldb-model/src/key_value/entry.rs`](../../crates/samueldb-model/src/key_value/entry.contract.md#paired-interface-r092--n11)

### N12

- [`crates/samueldb-types/src/reference.rs`](../../crates/samueldb-types/src/reference.contract.md#paired-interface-r092--n12)
- [`crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md#paired-interface-r092--n12)

### P01

- [`crates/samueldb-storage-api/src/error.rs`](../../crates/samueldb-storage-api/src/error.contract.md#paired-interface-r092--p01)
- [`crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#paired-interface-r092--p01)

### P02

- [`crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#paired-interface-r092--p02)
- [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#paired-interface-r092--p02)

### P03

- [`crates/samueldb-storage-api/src/lib.rs`](../../crates/samueldb-storage-api/src/lib.contract.md#paired-interface-r092--p03)
- [`crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md#paired-interface-r092--p03)

### P04

- [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#paired-interface-r092--p04)
- [`crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md#paired-interface-r092--p04)

### P05

- [`crates/samueldb-storage-native/src/allocator.rs`](../../crates/samueldb-storage-native/src/allocator.contract.md#paired-interface-r092--p05)
- [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#paired-interface-r092--p05)

### P06

- [`crates/samueldb-recovery/src/scrub.rs`](../../crates/samueldb-recovery/src/scrub.contract.md#paired-interface-r092--p06)
- [`crates/samueldb-storage-lsm/src/lib.rs`](../../crates/samueldb-storage-lsm/src/lib.contract.md#paired-interface-r092--p06)

### P07

- [`crates/samueldb-backup/src/distributed_cut.rs`](../../crates/samueldb-backup/src/distributed_cut.contract.md#paired-interface-r092--p07)
- [`crates/samueldb-archive-format/src/lib.rs`](../../crates/samueldb-archive-format/src/lib.contract.md#paired-interface-r092--p07)

### Q01

- [`crates/languages/samueldb-sdl/src/lexer/scanner.rs`](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#paired-interface-r092--q01)
- [`crates/languages/samueldb-sdl/src/lexer/mod.rs`](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#paired-interface-r092--q01)

### Q02

- [`crates/languages/samueldb-sdl/src/ast/statement.rs`](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#paired-interface-r092--q02)
- [`crates/languages/samueldb-sdl/src/formatter.rs`](../../crates/languages/samueldb-sdl/src/formatter.contract.md#paired-interface-r092--q02)

### Q03

- [`crates/languages/samueldb-sdl/src/parser/media_read.rs`](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#paired-interface-r092--q03)
- [`crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#paired-interface-r092--q03)

### Q04

- [`crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#paired-interface-r092--q04)
- [`crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#paired-interface-r092--q04)

### Q05

- [`crates/languages/samueldb-sdl/src/parser/spatial.rs`](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#paired-interface-r092--q05)
- [`crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#paired-interface-r092--q05)

### Q06

- [`crates/languages/samueldb-sdl/src/parser/vector_search.rs`](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#paired-interface-r092--q06)
- [`crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#paired-interface-r092--q06)

### Q07

- [`crates/samueldb-catalog/src/object_id.rs`](../../crates/samueldb-catalog/src/object_id.contract.md#paired-interface-r092--q07)
- [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#paired-interface-r092--q07)

### Q08

- [`crates/samueldb-schema/src/evolution.rs`](../../crates/samueldb-schema/src/evolution.contract.md#paired-interface-r092--q08)
- [`crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md#paired-interface-r092--q08)

### Q09

- [`crates/samueldb-index-api/src/index.rs`](../../crates/samueldb-index-api/src/index.contract.md#paired-interface-r092--q09)
- [`crates/samueldb-index-btree/src/lib.rs`](../../crates/samueldb-index-btree/src/lib.contract.md#paired-interface-r092--q09)

### Q10

- [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#paired-interface-r092--q10)
- [`crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#paired-interface-r092--q10)

### Q11

- [`crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md#paired-interface-r092--q11)
- [`crates/samueldb-query/src/explain.rs`](../../crates/samueldb-query/src/explain.contract.md#paired-interface-r092--q11)

### Q12

- [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#paired-interface-r092--q12)
- [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#paired-interface-r092--q12)

### R01

- [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#paired-interface-r092--r01)
- [`crates/samueldb-composition/src/profile/mod.rs`](../../crates/samueldb-composition/src/profile/mod.contract.md#paired-interface-r092--r01)

### R02

- [`crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#paired-interface-r092--r02)
- [`crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md#paired-interface-r092--r02)

### R03

- [`crates/samueldb-platform/src/memory.rs`](../../crates/samueldb-platform/src/memory.contract.md#paired-interface-r092--r03)
- [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#paired-interface-r092--r03)

### R04

- [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#paired-interface-r092--r04)
- [`crates/samueldb-platform/src/lib.rs`](../../crates/samueldb-platform/src/lib.contract.md#paired-interface-r092--r04)

### R05

- [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#paired-interface-r092--r05)
- [`crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#paired-interface-r092--r05)

### R06

- [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#paired-interface-r092--r06)
- [`crates/samueldb-error/src/error_category.rs`](../../crates/samueldb-error/src/error_category.contract.md#paired-interface-r092--r06)

### R07

- [`crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md#paired-interface-r092--r07)
- [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#paired-interface-r092--r07)

### R08

- [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#paired-interface-r092--r08)
- [`crates/samueldb-replication/src/stream.rs`](../../crates/samueldb-replication/src/stream.contract.md#paired-interface-r092--r08)

### R09

- [`crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md#paired-interface-r092--r09)
- [`crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md#paired-interface-r092--r09)

### R10

- [`crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md#paired-interface-r092--r10)
- [`crates/samueldb-distributed/src/query.rs`](../../crates/samueldb-distributed/src/query.contract.md#paired-interface-r092--r10)

### R11

- [`crates/samueldb-cdc/src/change_record.rs`](../../crates/samueldb-cdc/src/change_record.contract.md#paired-interface-r092--r11)
- [`crates/samueldb-stream/src/stream.rs`](../../crates/samueldb-stream/src/stream.contract.md#paired-interface-r092--r11)

### R12

- [`crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md#paired-interface-r092--r12)
- [`crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md#paired-interface-r092--r12)

### R13

- [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#paired-interface-r092--r13)
- [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#paired-interface-r092--r13)

### R14

- [`crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md#paired-interface-r092--r14)
- [`crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md#paired-interface-r092--r14)

### R15

- [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#paired-interface-r092--r15)
- [`crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md#paired-interface-r092--r15)

### U01

- [`crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md#paired-interface-r092--u01)
- [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#paired-interface-r092--u01)

### U02

- [`crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#paired-interface-r092--u02)
- [`crates/samueldb-cli/src/lib.rs`](../../crates/samueldb-cli/src/lib.contract.md#paired-interface-r092--u02)

### U03

- [`crates/samueldb-cli/src/commands/schema.rs`](../../crates/samueldb-cli/src/commands/schema.contract.md#paired-interface-r092--u03)
- [`apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#paired-interface-r092--u03)

### U04

- [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#paired-interface-r092--u04)
- [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#paired-interface-r092--u04)

### U05

- [`crates/samueldb-protocol/src/lib.rs`](../../crates/samueldb-protocol/src/lib.contract.md#paired-interface-r092--u05)
- [`crates/samueldb-server/src/session_manager.rs`](../../crates/samueldb-server/src/session_manager.contract.md#paired-interface-r092--u05)

### U06

- [`crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md#paired-interface-r092--u06)
- [`crates/samueldb-server/src/lib.rs`](../../crates/samueldb-server/src/lib.contract.md#paired-interface-r092--u06)

### U07

- [`crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#paired-interface-r092--u07)
- [`crates/samueldb-client/src/foreign_source.rs`](../../crates/samueldb-client/src/foreign_source.contract.md#paired-interface-r092--u07)

### U08

- [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#paired-interface-r092--u08)
- [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#paired-interface-r092--u08)

### U09

- [`crates/samueldb-extension-api/src/permission.rs`](../../crates/samueldb-extension-api/src/permission.contract.md#paired-interface-r092--u09)
- [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#paired-interface-r092--u09)

### U10

- [`crates/samueldb-registry/src/lib.rs`](../../crates/samueldb-registry/src/lib.contract.md#paired-interface-r092--u10)
- [`crates/samueldb-extension-api/src/lib.rs`](../../crates/samueldb-extension-api/src/lib.contract.md#paired-interface-r092--u10)

### U11

- [`crates/samueldb-security/src/permission.rs`](../../crates/samueldb-security/src/permission.contract.md#paired-interface-r092--u11)
- [`crates/samueldb-security/src/authorization.rs`](../../crates/samueldb-security/src/authorization.contract.md#paired-interface-r092--u11)

### U12

- [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#paired-interface-r092--u12)
- [`crates/samueldb-observability/src/lib.rs`](../../crates/samueldb-observability/src/lib.contract.md#paired-interface-r092--u12)

### V01

- [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#paired-interface-r092--v01)
- [`tests/integration/storage_reorganization_and_repair.rs`](../../tests/integration/storage_reorganization_and_repair.contract.md#paired-interface-r092--v01)

### V02

- [`tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#paired-interface-r092--v02)
- [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#paired-interface-r092--v02)

### V03

- [`tests/fault/replica_failure.rs`](../../tests/fault/replica_failure.contract.md#paired-interface-r092--v03)
- [`tests/integration/repartitioning_maintenance_and_signals.rs`](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#paired-interface-r092--v03)

### V04

- [`tests/integration/distributed_faults.rs`](../../tests/integration/distributed_faults.contract.md#paired-interface-r092--v04)
- [`examples/distributed/src/main.rs`](../../examples/distributed/src/main.contract.md#paired-interface-r092--v04)

### V05

- [`tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md#paired-interface-r092--v05)
- [`tests/integration/federation.rs`](../../tests/integration/federation.contract.md#paired-interface-r092--v05)

### V06

- [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#paired-interface-r092--v06)
- [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#paired-interface-r092--v06)

### V07

- [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#paired-interface-r092--v07)
- [`tests/security/authorization.rs`](../../tests/security/authorization.contract.md#paired-interface-r092--v07)

### V08

- [`tests/integration/sdl_editor_and_migration_profiles.rs`](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#paired-interface-r092--v08)
- [`fuzz/fuzz_targets/query_parse.rs`](../../fuzz/fuzz_targets/query_parse.contract.md#paired-interface-r092--v08)

### V09

- [`tests/integration/typed_document_patch.rs`](../../tests/integration/typed_document_patch.contract.md#paired-interface-r092--v09)
- [`examples/document/src/main.rs`](../../examples/document/src/main.contract.md#paired-interface-r092--v09)

### V10

- [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#paired-interface-r092--v10)
- [`examples/vector/src/main.rs`](../../examples/vector/src/main.contract.md#paired-interface-r092--v10)

### V11

- [`tests/integration/subscription_restart.rs`](../../tests/integration/subscription_restart.contract.md#paired-interface-r092--v11)
- [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#paired-interface-r092--v11)

### V12

- [`tests/integration/security_isolation.rs`](../../tests/integration/security_isolation.contract.md#paired-interface-r092--v12)
- [`tests/security/malformed_inputs.rs`](../../tests/security/malformed_inputs.contract.md#paired-interface-r092--v12)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Ownership | L11: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L15: literal candidate | Review context |
| Data model | L15: literal candidate | Review context |
| Interfaces | L10: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | L17: Seam register | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-B243F33D25A1CDF8A5B2-EF2CBE70A6 | 13 | evidence_group |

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
| Acceptance evidence | L14–17, Acceptance evidence; L16: Record expected and observed typed outcomes at both ends of each seam. Require at least one admitted positive control and one stale/refused/ambiguous control that changes only the intended proof or cut. Capture actual scope and generation, any held dependencies and cleanup, and the appropriate observability limit. Do not claim pass where a fault barrier was not exercised. The fixture descriptions are not executed runtime evidence.; existing IDs TEST-B243F33D25A1CDF8A5B2-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
