---
document_id: "SDB-DOC-FF570A52D11A698A54D2"
title: "SamuelDB · Module prerequisites and build handoffs, round two"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two"
contract_level: 3
design_path: "docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "29664456b4f910b5a9f90c7f2369d8c6d7b6a2c185848f8faf3486e3d40e3230"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7254e8da7173d842b2ea8cc0dad75618934b64a4615773f5e8954d34e4469089"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Module prerequisites and build handoffs, round two

**Revision 109 · design only.** Adds inbound ownership, ordering and downstream handoffs to 155 companion contracts without overlap with [Revision 108](439-r108-module-prerequisites-and-build-handoffs.md); 295 files now have these additional instructions. This is distinct from the [complete scenario and sign-off register](438-r107-complete-signoff-evidence-register.md), whose 669 entries remain valid. No APIs, feature switches, format bytes or workspace dependencies are changed.

## Build in dependency order

Use the [first implementation handoff](416-r085-first-implementation-handoff.md) for controlling stages and the [Safe Rust policy](52-safe-rust-and-contract-governance.md) for target admission. The arrows below show evidence/ownership flow, not new static crate dependencies. The operational direction is supplied by existing injected interfaces, so a consumer never imports a concrete adapter to construct its own authority.

| Slice | Order of handoff | Stop before |
|---|---|---|
| Canonical input | Bind types and exact source scope → reserve bounded work → normalize/encode privately → hand complete typed evidence to the consuming owner. | Losing canonical identity, precision, range or unit semantics; parser or codec success is not permission. |
| Isolation and publication | Original scoped lease → private writes and dependencies → current-fence/isolation check → qualified effect owner → return typed decision. | Rolling back an already durable/unknown effect, accepting conflicted observations or downgrading isolation. |
| Data movement | Original pinned source or committed map → exact coverage and comparable frontier → private staging → current residency, scope and authority checks → separately authorized adoption. | Promoting a copy, hash or model-mapping plan into cutover permission. |
| Distributed and offline | Exact enrollment and historical intent → authoritative scoped decision → participant apply or full original-group receipt → bounded checkpoint. | Missing original home, unresolved decision, partial receipts or extrapolated delivery proof. |
| Developer and ops surfaces | Qualified edition and owner adapter → explicit typed lowering or scoped execution request → authorized redacted result. | Implicit optional feature or network activation from a local profile; no shadow authority. |

When a module is missing an upstream authority, keep it private or unsupported until that authority exists. Do not implement an empty convenience adapter that returns an apparently qualified result, and do not promote staging or verification into publication authority. All runtime checks remain **NotRun**. Review of the pinned master clauses (P099) and final design acceptance (P100) remain open.

## Composition, ownership and native concurrency
- [`crates/samueldb-cluster/src/membership.rs`](../../crates/samueldb-cluster/src/membership.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-distributed/src/query.rs`](../../crates/samueldb-distributed/src/query.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-distributed/src/routing.rs`](../../crates/samueldb-distributed/src/routing.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-migration/src/executor.rs`](../../crates/samueldb-migration/src/executor.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-replication/src/stream.rs`](../../crates/samueldb-replication/src/stream.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md#build-prerequisites-and-handoff-r109)

## Canonical values and model adapters
- [`crates/samueldb-encoding/src/canonical.rs`](../../crates/samueldb-encoding/src/canonical.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-encoding/src/composite_encoding.rs`](../../crates/samueldb-encoding/src/composite_encoding.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-model/src/media/revision.rs`](../../crates/samueldb-model/src/media/revision.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-model/src/media/selector.rs`](../../crates/samueldb-model/src/media/selector.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-model/src/relational/view.rs`](../../crates/samueldb-model/src/relational/view.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-model/src/spatial/geometry.rs`](../../crates/samueldb-model/src/spatial/geometry.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-numeric/src/comparison.rs`](../../crates/samueldb-numeric/src/comparison.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-numeric/src/parsing.rs`](../../crates/samueldb-numeric/src/parsing.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-numeric/src/rounding.rs`](../../crates/samueldb-numeric/src/rounding.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-types/src/composite.rs`](../../crates/samueldb-types/src/composite.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-types/src/extension.rs`](../../crates/samueldb-types/src/extension.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-types/src/validation.rs`](../../crates/samueldb-types/src/validation.contract.md#build-prerequisites-and-handoff-r109)

## Storage, WAL and recovery
- [`crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-archive-format/src/ap1/verify/mod.rs`](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-backup/src/incremental.rs`](../../crates/samueldb-backup/src/incremental.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-btree/src/node.rs`](../../crates/samueldb-storage-btree/src/node.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-btree/src/page.rs`](../../crates/samueldb-storage-btree/src/page.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-memory/src/snapshot.rs`](../../crates/samueldb-storage-memory/src/snapshot.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-native/src/allocator.rs`](../../crates/samueldb-storage-native/src/allocator.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-native/src/page.rs`](../../crates/samueldb-storage-native/src/page.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#build-prerequisites-and-handoff-r109)

## Query binding and execution
- [`crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-adaptive/src/partition_advisor.rs`](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-catalog/src/object.rs`](../../crates/samueldb-catalog/src/object.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-catalog/src/object_id.rs`](../../crates/samueldb-catalog/src/object_id.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-index-api/src/index.rs`](../../crates/samueldb-index-api/src/index.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-query/src/execution/aggregation.rs`](../../crates/samueldb-query/src/execution/aggregation.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-query/src/execution/historical.rs`](../../crates/samueldb-query/src/execution/historical.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-query/src/optimizer/rules.rs`](../../crates/samueldb-query/src/optimizer/rules.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-query/src/reproducibility.rs`](../../crates/samueldb-query/src/reproducibility.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-schema/src/constraint.rs`](../../crates/samueldb-schema/src/constraint.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-schema/src/field.rs`](../../crates/samueldb-schema/src/field.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#build-prerequisites-and-handoff-r109)

## Parsing, lowering and language tooling
- [`crates/languages/samueldb-sdl/src/ast/mod.rs`](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/ast/statement.rs`](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/ast/write.rs`](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/lexer/mod.rs`](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/lib.rs`](../../crates/languages/samueldb-sdl/src/lib.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/lowering.rs`](../../crates/languages/samueldb-sdl/src/lowering.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/lowering/write.rs`](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/document_read.rs`](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/expression.rs`](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/key_lookup.rs`](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/media_read.rs`](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/mod.rs`](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/policy.rs`](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/spatial.rs`](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/subscription.rs`](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/tensor_slice.rs`](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/time_series.rs`](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/vector_search.rs`](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/languages/samueldb-sdl/src/parser/write.rs`](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#build-prerequisites-and-handoff-r109)

## Security and delivery surfaces
- [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-cli/src/commands/schema.rs`](../../crates/samueldb-cli/src/commands/schema.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-client/src/pool.rs`](../../crates/samueldb-client/src/pool.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-config/src/loader.rs`](../../crates/samueldb-config/src/loader.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-extension-api/src/permission.rs`](../../crates/samueldb-extension-api/src/permission.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-protocol/src/negotiation.rs`](../../crates/samueldb-protocol/src/negotiation.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-registry/src/provider.rs`](../../crates/samueldb-registry/src/provider.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-security/src/key_management.rs`](../../crates/samueldb-security/src/key_management.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-security/src/principal.rs`](../../crates/samueldb-security/src/principal.contract.md#build-prerequisites-and-handoff-r109)
- [`crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#build-prerequisites-and-handoff-r109)

## Build and verification fixtures
- [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#build-prerequisites-and-handoff-r109)
- [`examples/backup_restore/src/main.rs`](../../examples/backup_restore/src/main.contract.md#build-prerequisites-and-handoff-r109)
- [`examples/vector/src/main.rs`](../../examples/vector/src/main.contract.md#build-prerequisites-and-handoff-r109)
- [`fuzz/fuzz_targets/schema_parse.rs`](../../fuzz/fuzz_targets/schema_parse.contract.md#build-prerequisites-and-handoff-r109)
- [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/compatibility/protected_bootstrap_metadata.rs`](../../tests/compatibility/protected_bootstrap_metadata.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/fault/network_partition.rs`](../../tests/fault/network_partition.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/fault/offline_grant_expiry.rs`](../../tests/fault/offline_grant_expiry.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/document_graph_authority.rs`](../../tests/integration/document_graph_authority.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/exact_units_and_comparison.rs`](../../tests/integration/exact_units_and_comparison.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/idempotency_and_delivery_receipts.rs`](../../tests/integration/idempotency_and_delivery_receipts.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/media_search.rs`](../../tests/integration/media_search.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#build-prerequisites-and-handoff-r109)
- [`tests/integration/subscription_restart.rs`](../../tests/integration/subscription_restart.contract.md#build-prerequisites-and-handoff-r109)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L19: Composition, ownership and native concurrency | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L1: SamuelDB · Module prerequisites and build handoffs, round two | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: SamuelDB · Module prerequisites and build handoffs, round two | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · Module prerequisites and build handoffs, round two | Review section |
| Concurrency | L19: Composition, ownership and native concurrency | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L140: Security and delivery surfaces | Review section |
| Errors | L17: literal candidate | Review context |
| Recovery | L67: Storage, WAL and recovery | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L164: Build and verification fixtures | Review section |
| Acceptance criteria | L17: literal candidate | Review context |
| Traceability | L7: literal candidate | Review context |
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
