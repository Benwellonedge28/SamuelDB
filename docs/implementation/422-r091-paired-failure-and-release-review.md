---
document_id: "SDB-DOC-6474087FC29DEA229B06"
title: "SamuelDB · Paired failure and release review"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/422-r091-paired-failure-and-release-review"
contract_level: 3
design_path: "docs/implementation/422-r091-paired-failure-and-release-review.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-6474087FC29DEA229B06-F30C2682E7"]
referenced_requirement_ids: []
prior_document_sha256: "f05fcc1fb46b4a6b3eafb8eacee2fa68c5da7fd05c542f667c2c26dc58f24050"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b4ef53868d0c454b48cf2c75c9a0ead62c722847bfa41991385d5e3d57797c4c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-6474087FC29DEA229B06-F30C2682E7"]}}
---

# SamuelDB · Paired failure and release review

**Revision 091 · design only.** Adds 75 reciprocal handoff or independent acceptance rules across 150 existing companions that were not paired in Revisions 089 or 090. The three consistency passes now cover 444 distinct files and 222 paired boundaries. A contract or fixture being documented, linked and internally checked is not a successful run of SamuelDB.

## Decisions that avoid conflicting implementations

- For complete G1-V/D1C row writes, an omitted field is not filled by a default. A separate qualified schema/default profile may resolve omission under its exact rules, without converting typed NULL into omission.
- Media evidence describes the exact concrete backend, required operation and evidence edition. The generic capability owner makes bundle intersection and admission decisions; the ability to rename does not prove crash-durable publication.
- AP1 logical portable transfer and mapping are distinct from physical recovery and writable adoption. Structural archive verification alone grants neither apply nor a physically restored target.
- Sort and operator stages act on exact bound comparison, role and coverage. They do not infer approximate semantics. Catalog epochs are not capability versions, and an adaptive forecast is not a measured observation or activation.
- Registered stream and offline checkpoint identities stay separate even when logical positions look alike. Role or incarnation drift fences old authority and never rents a new cursor or writer by matching a numeric counter.
- No runtime profile, source path, format byte, master review status or PR changes. Use the [file implementation handoff](419-r088-complete-file-implementation-handoff.md), [authority boundaries](83-cross-crate-authority-boundaries.md), and [Safe Rust policy](52-safe-rust-and-contract-governance.md) together.

## Acceptance evidence

Exercise each input/output pair under a single declared profile and deterministic schedule, capturing scope and immutable evidence generation. Report separately the observable refusal, authoritative terminal effect, output release, and cleanup ownership. Use an independent logical oracle; no current value, byte digest, provider health or label alone can close a missing authority or coverage proof.

## Seam register

### G01

- [`crates/samueldb-numeric/src/limb.rs`](../../crates/samueldb-numeric/src/limb.contract.md#paired-interface-r091--g01)
- [`crates/samueldb-numeric/src/bigint.rs`](../../crates/samueldb-numeric/src/bigint.contract.md#paired-interface-r091--g01)

### G02

- [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#paired-interface-r091--g02)
- [`crates/samueldb-numeric/src/comparison.rs`](../../crates/samueldb-numeric/src/comparison.contract.md#paired-interface-r091--g02)

### G03

- [`crates/samueldb-encoding/src/encoder.rs`](../../crates/samueldb-encoding/src/encoder.contract.md#paired-interface-r091--g03)
- [`crates/samueldb-encoding/src/decoder.rs`](../../crates/samueldb-encoding/src/decoder.contract.md#paired-interface-r091--g03)

### G04

- [`crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#paired-interface-r091--g04)
- [`crates/samueldb-types/src/validation.rs`](../../crates/samueldb-types/src/validation.contract.md#paired-interface-r091--g04)

### G05

- [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#paired-interface-r091--g05)
- [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#paired-interface-r091--g05)

### G06

- [`crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md#paired-interface-r091--g06)
- [`crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#paired-interface-r091--g06)

### G07

- [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#paired-interface-r091--g07)
- [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#paired-interface-r091--g07)

### G08

- [`crates/samueldb-model/src/spatial/coordinate.rs`](../../crates/samueldb-model/src/spatial/coordinate.contract.md#paired-interface-r091--g08)
- [`crates/samueldb-model/src/spatial/geometry.rs`](../../crates/samueldb-model/src/spatial/geometry.contract.md#paired-interface-r091--g08)

### G09

- [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#paired-interface-r091--g09)
- [`crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md#paired-interface-r091--g09)

### G10

- [`crates/samueldb-model/src/domain_event.rs`](../../crates/samueldb-model/src/domain_event.contract.md#paired-interface-r091--g10)
- [`crates/samueldb-model/src/digital_twin.rs`](../../crates/samueldb-model/src/digital_twin.contract.md#paired-interface-r091--g10)

### G11

- [`crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#paired-interface-r091--g11)
- [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#paired-interface-r091--g11)

### G12

- [`crates/samueldb-model/src/relational/view.rs`](../../crates/samueldb-model/src/relational/view.contract.md#paired-interface-r091--g12)
- [`crates/samueldb-model/src/relational/mod.rs`](../../crates/samueldb-model/src/relational/mod.contract.md#paired-interface-r091--g12)

### H01

- [`crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#paired-interface-r091--h01)
- [`crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#paired-interface-r091--h01)

### H02

- [`crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#paired-interface-r091--h02)
- [`crates/samueldb-storage-native/src/file.rs`](../../crates/samueldb-storage-native/src/file.contract.md#paired-interface-r091--h02)

### H03

- [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#paired-interface-r091--h03)
- [`crates/samueldb-storage-native/src/page.rs`](../../crates/samueldb-storage-native/src/page.contract.md#paired-interface-r091--h03)

### H04

- [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#paired-interface-r091--h04)
- [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#paired-interface-r091--h04)

### H05

- [`crates/samueldb-storage-btree/src/page.rs`](../../crates/samueldb-storage-btree/src/page.contract.md#paired-interface-r091--h05)
- [`crates/samueldb-storage-btree/src/node.rs`](../../crates/samueldb-storage-btree/src/node.contract.md#paired-interface-r091--h05)

### H06

- [`crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md#paired-interface-r091--h06)
- [`crates/samueldb-storage-columnar/src/engine.rs`](../../crates/samueldb-storage-columnar/src/engine.contract.md#paired-interface-r091--h06)

### H07

- [`crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#paired-interface-r091--h07)
- [`crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#paired-interface-r091--h07)

### H08

- [`crates/samueldb-archive-format/src/ap1/mod.rs`](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#paired-interface-r091--h08)
- [`crates/samueldb-archive-format/src/error.rs`](../../crates/samueldb-archive-format/src/error.contract.md#paired-interface-r091--h08)

### H09

- [`crates/samueldb-backup/src/lib.rs`](../../crates/samueldb-backup/src/lib.contract.md#paired-interface-r091--h09)
- [`crates/samueldb-backup/src/protected_cut.rs`](../../crates/samueldb-backup/src/protected_cut.contract.md#paired-interface-r091--h09)

### H10

- [`crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#paired-interface-r091--h10)
- [`crates/samueldb-recovery/src/lib.rs`](../../crates/samueldb-recovery/src/lib.contract.md#paired-interface-r091--h10)

### H11

- [`crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#paired-interface-r091--h11)
- [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#paired-interface-r091--h11)

### H12

- [`crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md#paired-interface-r091--h12)
- [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#paired-interface-r091--h12)

### J01

- [`crates/samueldb-query/src/language/sql/lexer.rs`](../../crates/samueldb-query/src/language/sql/lexer.contract.md#paired-interface-r091--j01)
- [`crates/samueldb-query/src/language/sql/parser.rs`](../../crates/samueldb-query/src/language/sql/parser.contract.md#paired-interface-r091--j01)

### J02

- [`crates/languages/samueldb-sdl/src/parser/policy.rs`](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#paired-interface-r091--j02)
- [`crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#paired-interface-r091--j02)

### J03

- [`crates/languages/samueldb-sdl/src/ast/write.rs`](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#paired-interface-r091--j03)
- [`crates/languages/samueldb-sdl/src/lowering/write.rs`](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#paired-interface-r091--j03)

### J04

- [`crates/languages/samueldb-sdl/src/parser/key_lookup.rs`](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#paired-interface-r091--j04)
- [`crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#paired-interface-r091--j04)

### J05

- [`crates/languages/samueldb-sdl/src/parser/subscription.rs`](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#paired-interface-r091--j05)
- [`crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#paired-interface-r091--j05)

### J06

- [`crates/samueldb-catalog/src/version.rs`](../../crates/samueldb-catalog/src/version.contract.md#paired-interface-r091--j06)
- [`crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#paired-interface-r091--j06)

### J07

- [`crates/samueldb-index-vector/src/lib.rs`](../../crates/samueldb-index-vector/src/lib.contract.md#paired-interface-r091--j07)
- [`crates/samueldb-query/src/execution/exact_nearest.rs`](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#paired-interface-r091--j07)

### J08

- [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#paired-interface-r091--j08)
- [`crates/samueldb-query/src/execution/sort.rs`](../../crates/samueldb-query/src/execution/sort.contract.md#paired-interface-r091--j08)

### J09

- [`crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#paired-interface-r091--j09)
- [`crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#paired-interface-r091--j09)

### J10

- [`crates/samueldb-index-spatial/src/lib.rs`](../../crates/samueldb-index-spatial/src/lib.contract.md#paired-interface-r091--j10)
- [`crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#paired-interface-r091--j10)

### J11

- [`crates/samueldb-query/src/profile.rs`](../../crates/samueldb-query/src/profile.contract.md#paired-interface-r091--j11)
- [`crates/samueldb-query/src/execution/executor.rs`](../../crates/samueldb-query/src/execution/executor.contract.md#paired-interface-r091--j11)

### J12

- [`crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md#paired-interface-r091--j12)
- [`crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#paired-interface-r091--j12)

### K01

- [`crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md#paired-interface-r091--k01)
- [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#paired-interface-r091--k01)

### K02

- [`crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#paired-interface-r091--k02)
- [`crates/samueldb-client/src/error.rs`](../../crates/samueldb-client/src/error.contract.md#paired-interface-r091--k02)

### K03

- [`crates/samueldb-protocol/src/version.rs`](../../crates/samueldb-protocol/src/version.contract.md#paired-interface-r091--k03)
- [`crates/samueldb-protocol/src/negotiation.rs`](../../crates/samueldb-protocol/src/negotiation.contract.md#paired-interface-r091--k03)

### K04

- [`crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#paired-interface-r091--k04)
- [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#paired-interface-r091--k04)

### K05

- [`crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#paired-interface-r091--k05)
- [`crates/samueldb-security/src/classification.rs`](../../crates/samueldb-security/src/classification.contract.md#paired-interface-r091--k05)

### K06

- [`crates/samueldb-security/src/privacy.rs`](../../crates/samueldb-security/src/privacy.contract.md#paired-interface-r091--k06)
- [`crates/samueldb-security/src/share_grant.rs`](../../crates/samueldb-security/src/share_grant.contract.md#paired-interface-r091--k06)

### K07

- [`crates/samueldb-security/src/key_registry.rs`](../../crates/samueldb-security/src/key_registry.contract.md#paired-interface-r091--k07)
- [`crates/samueldb-security/src/key_management.rs`](../../crates/samueldb-security/src/key_management.contract.md#paired-interface-r091--k07)

### K08

- [`crates/samueldb-security/src/retention.rs`](../../crates/samueldb-security/src/retention.contract.md#paired-interface-r091--k08)
- [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#paired-interface-r091--k08)

### K09

- [`crates/samueldb-governance/src/provenance.rs`](../../crates/samueldb-governance/src/provenance.contract.md#paired-interface-r091--k09)
- [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#paired-interface-r091--k09)

### K10

- [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#paired-interface-r091--k10)
- [`crates/samueldb-extension-api/src/extension.rs`](../../crates/samueldb-extension-api/src/extension.contract.md#paired-interface-r091--k10)

### K11

- [`crates/samueldb-observability/src/logging.rs`](../../crates/samueldb-observability/src/logging.contract.md#paired-interface-r091--k11)
- [`crates/samueldb-security/src/audit.rs`](../../crates/samueldb-security/src/audit.contract.md#paired-interface-r091--k11)

### K12

- [`crates/samueldb-registry/src/registry.rs`](../../crates/samueldb-registry/src/registry.contract.md#paired-interface-r091--k12)
- [`crates/samueldb-registry/src/negotiation.rs`](../../crates/samueldb-registry/src/negotiation.contract.md#paired-interface-r091--k12)

### L01

- [`tests/compatibility/protected_bootstrap_metadata.rs`](../../tests/compatibility/protected_bootstrap_metadata.contract.md#paired-interface-r091--l01)
- [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#paired-interface-r091--l01)

### L02

- [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#paired-interface-r091--l02)
- [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#paired-interface-r091--l02)

### L03

- [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#paired-interface-r091--l03)
- [`tests/fault/network_partition.rs`](../../tests/fault/network_partition.contract.md#paired-interface-r091--l03)

### L04

- [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#paired-interface-r091--l04)
- [`tests/integration/kv_cas_and_pinned_range.rs`](../../tests/integration/kv_cas_and_pinned_range.contract.md#paired-interface-r091--l04)

### L05

- [`fuzz/fuzz_targets/numeric_parse.rs`](../../fuzz/fuzz_targets/numeric_parse.contract.md#paired-interface-r091--l05)
- [`tests/integration/exact_units_and_comparison.rs`](../../tests/integration/exact_units_and_comparison.contract.md#paired-interface-r091--l05)

### L06

- [`crates/samueldb-testkit/src/property.rs`](../../crates/samueldb-testkit/src/property.contract.md#paired-interface-r091--l06)
- [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#paired-interface-r091--l06)

### L07

- [`tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md#paired-interface-r091--l07)
- [`tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md#paired-interface-r091--l07)

### L08

- [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#paired-interface-r091--l08)
- [`examples/backup_restore/src/main.rs`](../../examples/backup_restore/src/main.contract.md#paired-interface-r091--l08)

### L09

- [`tests/integration/multimodal_qualification.rs`](../../tests/integration/multimodal_qualification.contract.md#paired-interface-r091--l09)
- [`tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#paired-interface-r091--l09)

### L10

- [`tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md#paired-interface-r091--l10)
- [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#paired-interface-r091--l10)

### L11

- [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#paired-interface-r091--l11)
- [`tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md#paired-interface-r091--l11)

### L12

- [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#paired-interface-r091--l12)
- [`crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#paired-interface-r091--l12)

### M01

- [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#paired-interface-r091--m01)
- [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#paired-interface-r091--m01)

### M02

- [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#paired-interface-r091--m02)
- [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#paired-interface-r091--m02)

### M03

- [`crates/samueldb-platform/src/filesystem.rs`](../../crates/samueldb-platform/src/filesystem.contract.md#paired-interface-r091--m03)
- [`crates/samueldb-platform/src/platform.rs`](../../crates/samueldb-platform/src/platform.contract.md#paired-interface-r091--m03)

### M04

- [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#paired-interface-r091--m04)
- [`crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md#paired-interface-r091--m04)

### M05

- [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#paired-interface-r091--m05)
- [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md#paired-interface-r091--m05)

### M06

- [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#paired-interface-r091--m06)
- [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#paired-interface-r091--m06)

### M07

- [`crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#paired-interface-r091--m07)
- [`crates/samueldb-distributed/src/shard.rs`](../../crates/samueldb-distributed/src/shard.contract.md#paired-interface-r091--m07)

### M08

- [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#paired-interface-r091--m08)
- [`crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#paired-interface-r091--m08)

### M09

- [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#paired-interface-r091--m09)
- [`crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#paired-interface-r091--m09)

### M10

- [`crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#paired-interface-r091--m10)
- [`crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#paired-interface-r091--m10)

### M11

- [`crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#paired-interface-r091--m11)
- [`crates/samueldb-sync/src/checkpoint.rs`](../../crates/samueldb-sync/src/checkpoint.contract.md#paired-interface-r091--m11)

### M12

- [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#paired-interface-r091--m12)
- [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#paired-interface-r091--m12)

### M13

- [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#paired-interface-r091--m13)
- [`crates/samueldb-ingestion/src/lib.rs`](../../crates/samueldb-ingestion/src/lib.contract.md#paired-interface-r091--m13)

### M14

- [`crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md#paired-interface-r091--m14)
- [`crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md#paired-interface-r091--m14)

### M15

- [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#paired-interface-r091--m15)
- [`crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#paired-interface-r091--m15)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L8: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L16: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | L12: literal candidate | Review context |
| Concurrency | L11: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L16: literal candidate | Review context |
| Resource safety | L16: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Errors | L1: SamuelDB · Paired failure and release review | Review section |
| Recovery | L9: literal candidate | Review context |
| Serialization | L12: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L14: Acceptance evidence | Review section |
| Testing | L14: Acceptance evidence | Review section |
| Acceptance criteria | L14: Acceptance evidence | Review section |
| Traceability | L18: Seam register | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6474087FC29DEA229B06-F30C2682E7 | 14 | evidence_group |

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
| Acceptance evidence | L15–18, Acceptance evidence; L17: Exercise each input/output pair under a single declared profile and deterministic schedule, capturing scope and immutable evidence generation. Report separately the observable refusal, authoritative terminal effect, output release, and cleanup ownership. Use an independent logical oracle; no current value, byte digest, provider health or label alone can close a missing authority or coverage proof.; existing IDs TEST-6474087FC29DEA229B06-F30C2682E7 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
