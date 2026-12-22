---
document_id: "SDB-DOC-C245633CE2094ACB45C2"
title: "SamuelDB · Portability and operations implementation handoff"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 173
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/418-r087-portability-operations-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/418-r087-portability-operations-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C245633CE2094ACB45C2-R173-01"]
test_ids: ["TEST-C245633CE2094ACB45C2-R173-01"]
referenced_requirement_ids: []
prior_document_sha256: "c9c3f631ffc9ee93d521ae31c4dc196e2a26481031d71f794fe10d93a89fc1e3"
source_revision: "Rev145"
coverage_status: "R173 AP1 structural verification and closed-scope evidence; exact wire/build registry held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d76b089d689893c6629afb3244c9f21bd670b2856e30d410df5938bcfc34a9d3"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-C245633CE2094ACB45C2-R173-01","test":"TEST-C245633CE2094ACB45C2-R173-01","status":"NotRun"}]
---

# SamuelDB · Portability and operations implementation handoff

**Revision 087 · design only.** This revision adds implementer-facing detail to 197 existing companions untouched by Revisions 085–086. The combined handoff now covers 521 of 669 planned Rust source paths. A companion still needs code, target qualification and runtime evidence before a capability can be called implemented or production-ready. The retired C SDK trace is excluded from those counts.

Use alongside the [first build handoff](416-r085-first-implementation-handoff.md) and [optional profile handoff](417-r086-optional-profile-implementation-handoff.md), not instead of their named gates.

## Independent gates before enabling a feature

| Workflow | Build boundary | Required acceptance evidence |
|---|---|---|
| Host and provider qualification | Bind target architecture/build lock, exact role, host/backend identity, effective media/barrier/fencing scope, and current policy before acquiring privileged handles. | Rerun the same canonical exact fixtures on each named eligible tuple. A replacement that retains a mount label but lacks a required barrier must refuse write readiness. No empty or volatile fallback for a durable request. [Platform qualification](330-r049-platform-qualification-contract.md). |
| Storage provider and archive | Keep private staged layout, verified access plan, active root, and scoped restore/retire decisions separate. | Compare exact logical rows, tombstones, pins, receipts and selected root after injected failure. Equal row counts or hashes alone do not validate a changed identity or missing dependency. B1/H1/AP1 remain distinct. [Storage qualification](14-storage-provider-qualification.md), [backup and restore](370-r055-backup-restore-depth.md). |
| Migration or import | Freeze source, mapping, expected schema/root generation, mode and authorization. Validate privately and apply only through transaction authority. | Test reordered display fields, missing range, exact original retry, conflicting request digest, and stale apply after independent successor. Atomic mode publishes all or none; checkpointed mode exposes independently verified range decisions, not an all-or-nothing claim. [Migration DSL](260-p060-sdl-schema-migration-dsl.md), [import receipts](264-p088-import-replay-and-receipts.md). |
| Multi-model query and indexes | Pin model identity, comparator, null/missing semantics and exact observation cut before source or provider work. | Compare reference and candidate results for multiplicity, order, exact values, policy and required coverage. A denied or missing witness cannot become a valid empty result; a provider candidate cannot replace an authoritative decision. [Model features](08-model-feature-contracts.md), [query runtime](07-query-runtime-and-indexes.md). |
| Operational and SDK surfaces | Resolve the one authorized target and expected generation before selecting command/interface grants. Treat preview, application, reporting and lookup independently. | Measure zero mutation in preview, lost reply after commit resolved against original intent, and independent failure of local report delivery. A displayed success or catalog/CLI parse cannot replace authoritative effect evidence. [Scoped operational interfaces](197-scope-preserving-cli-rest.md). |

## Implementer evidence for each file

Record exact requested and effective profile, target/build/dependency identity, role and immutable evidence inputs. Observe a successful path and a paired refusal or interrupted boundary under a deterministic fixture, including output identity, allocation/grant lifetime, whether an effect could have happened, how it resolves, and how a subsequent owner is fenced. Keep design readiness distinct from acceptance execution; pending or not exercised is not a runtime pass. No source mappings, persistent formats or clause-depth statuses change here.

## Work allocation by file

### root

Portable assembly, host boundaries, migration and ingestion.

- [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#implementation-handoff-r087)
- [`crates/samueldb-composition/src/ports/mod.rs`](../../crates/samueldb-composition/src/ports/mod.contract.md#implementation-handoff-r087)
- [`crates/samueldb-composition/src/profile/mod.rs`](../../crates/samueldb-composition/src/profile/mod.contract.md#implementation-handoff-r087)
- [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#implementation-handoff-r087)
- [`crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#implementation-handoff-r087)
- [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#implementation-handoff-r087)
- [`crates/samueldb-core/src/prelude.rs`](../../crates/samueldb-core/src/prelude.contract.md#implementation-handoff-r087)
- [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#implementation-handoff-r087)
- [`crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md#implementation-handoff-r087)
- [`crates/samueldb-ingestion/src/import.rs`](../../crates/samueldb-ingestion/src/import.contract.md#implementation-handoff-r087)
- [`crates/samueldb-ingestion/src/lib.rs`](../../crates/samueldb-ingestion/src/lib.contract.md#implementation-handoff-r087)
- [`crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#implementation-handoff-r087)
- [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#implementation-handoff-r087)
- [`crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md#implementation-handoff-r087)
- [`crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md#implementation-handoff-r087)
- [`crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/executor.rs`](../../crates/samueldb-migration/src/executor.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/migration.rs`](../../crates/samueldb-migration/src/migration.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md#implementation-handoff-r087)
- [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/filesystem.rs`](../../crates/samueldb-platform/src/filesystem.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/lib.rs`](../../crates/samueldb-platform/src/lib.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/memory.rs`](../../crates/samueldb-platform/src/memory.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/memory_provider.rs`](../../crates/samueldb-platform/src/memory_provider.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/platform.rs`](../../crates/samueldb-platform/src/platform.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/processor.rs`](../../crates/samueldb-platform/src/processor.contract.md#implementation-handoff-r087)
- [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#implementation-handoff-r087)
- [`crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md#implementation-handoff-r087)

### model

Multi-model semantic and typed data boundaries.

- [`crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/digital_twin.rs`](../../crates/samueldb-model/src/digital_twin.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/domain_event.rs`](../../crates/samueldb-model/src/domain_event.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/event/event.rs`](../../crates/samueldb-model/src/event/event.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/event/event_metadata.rs`](../../crates/samueldb-model/src/event/event_metadata.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/event/mod.rs`](../../crates/samueldb-model/src/event/mod.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/relational/column.rs`](../../crates/samueldb-model/src/relational/column.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/relational/mod.rs`](../../crates/samueldb-model/src/relational/mod.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/relational/table.rs`](../../crates/samueldb-model/src/relational/table.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/relational/view.rs`](../../crates/samueldb-model/src/relational/view.contract.md#implementation-handoff-r087)
- [`crates/samueldb-model/src/temporal_relationship.rs`](../../crates/samueldb-model/src/temporal_relationship.contract.md#implementation-handoff-r087)
- [`crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#implementation-handoff-r087)
- [`crates/samueldb-types/src/composite.rs`](../../crates/samueldb-types/src/composite.contract.md#implementation-handoff-r087)
- [`crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#implementation-handoff-r087)
- [`crates/samueldb-types/src/reference.rs`](../../crates/samueldb-types/src/reference.contract.md#implementation-handoff-r087)
- [`crates/samueldb-types/src/type_version.rs`](../../crates/samueldb-types/src/type_version.contract.md#implementation-handoff-r087)

### storage

Physical providers, archival verification and authority.

- [`crates/samueldb-archive-format/src/ap1/manifest.rs`](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#implementation-handoff-r087)
- [`crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#implementation-handoff-r087)
- [`crates/samueldb-archive-format/src/ap1/verify/mod.rs`](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#implementation-handoff-r087)
- [`crates/samueldb-backup/src/incremental.rs`](../../crates/samueldb-backup/src/incremental.contract.md#implementation-handoff-r087)
- [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#implementation-handoff-r087)
- [`crates/samueldb-recovery/src/undo.rs`](../../crates/samueldb-recovery/src/undo.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-api/src/error.rs`](../../crates/samueldb-storage-api/src/error.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-btree/src/node.rs`](../../crates/samueldb-storage-btree/src/node.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-btree/src/page.rs`](../../crates/samueldb-storage-btree/src/page.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-columnar/src/engine.rs`](../../crates/samueldb-storage-columnar/src/engine.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-memory/src/snapshot.rs`](../../crates/samueldb-storage-memory/src/snapshot.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-memory/src/store.rs`](../../crates/samueldb-storage-memory/src/store.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-native/src/allocator.rs`](../../crates/samueldb-storage-native/src/allocator.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-native/src/file.rs`](../../crates/samueldb-storage-native/src/file.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#implementation-handoff-r087)
- [`crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#implementation-handoff-r087)

### query

Query, catalog and provider-specific planning.

- [`crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#implementation-handoff-r087)
- [`crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#implementation-handoff-r087)
- [`crates/languages/samueldb-sdl/src/parser/write.rs`](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#implementation-handoff-r087)
- [`crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#implementation-handoff-r087)
- [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#implementation-handoff-r087)
- [`crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md#implementation-handoff-r087)
- [`crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#implementation-handoff-r087)
- [`crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#implementation-handoff-r087)
- [`crates/samueldb-index-api/src/index.rs`](../../crates/samueldb-index-api/src/index.contract.md#implementation-handoff-r087)
- [`crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#implementation-handoff-r087)
- [`crates/samueldb-index-inverted/src/lib.rs`](../../crates/samueldb-index-inverted/src/lib.contract.md#implementation-handoff-r087)
- [`crates/samueldb-index-spatial/src/lib.rs`](../../crates/samueldb-index-spatial/src/lib.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/document_path.rs`](../../crates/samueldb-query/src/execution/document_path.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/historical.rs`](../../crates/samueldb-query/src/execution/historical.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/spatial_join.rs`](../../crates/samueldb-query/src/execution/spatial_join.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/subscription_filter.rs`](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/tensor_slice.rs`](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/execution/time_buckets.rs`](../../crates/samueldb-query/src/execution/time_buckets.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/explain.rs`](../../crates/samueldb-query/src/explain.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/optimizer/rules.rs`](../../crates/samueldb-query/src/optimizer/rules.contract.md#implementation-handoff-r087)
- [`crates/samueldb-query/src/reproducibility.rs`](../../crates/samueldb-query/src/reproducibility.contract.md#implementation-handoff-r087)
- [`crates/samueldb-schema/src/schema_id.rs`](../../crates/samueldb-schema/src/schema_id.contract.md#implementation-handoff-r087)
- [`crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#implementation-handoff-r087)

### ops

Operations, interfaces and evidence projection.

- [`apps/samueldb-admin/src/main.rs`](../../apps/samueldb-admin/src/main.contract.md#implementation-handoff-r087)
- [`apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#implementation-handoff-r087)
- [`apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#implementation-handoff-r087)
- [`apps/samueldb-archive-verify/src/reader.rs`](../../apps/samueldb-archive-verify/src/reader.contract.md#implementation-handoff-r087)
- [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#implementation-handoff-r087)
- [`crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md#implementation-handoff-r087)
- [`crates/samueldb-cli/src/commands/cluster.rs`](../../crates/samueldb-cli/src/commands/cluster.contract.md#implementation-handoff-r087)
- [`crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#implementation-handoff-r087)
- [`crates/samueldb-cli/src/commands/schema.rs`](../../crates/samueldb-cli/src/commands/schema.contract.md#implementation-handoff-r087)
- [`crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#implementation-handoff-r087)
- [`crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#implementation-handoff-r087)
- [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#implementation-handoff-r087)
- [`crates/samueldb-client/src/foreign_source.rs`](../../crates/samueldb-client/src/foreign_source.contract.md#implementation-handoff-r087)
- [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#implementation-handoff-r087)
- [`crates/samueldb-config/src/config.rs`](../../crates/samueldb-config/src/config.contract.md#implementation-handoff-r087)
- [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#implementation-handoff-r087)
- [`crates/samueldb-extension-api/src/extension.rs`](../../crates/samueldb-extension-api/src/extension.contract.md#implementation-handoff-r087)
- [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#implementation-handoff-r087)
- [`crates/samueldb-observability/src/logging.rs`](../../crates/samueldb-observability/src/logging.contract.md#implementation-handoff-r087)
- [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#implementation-handoff-r087)
- [`crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#implementation-handoff-r087)
- [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#implementation-handoff-r087)
- [`crates/samueldb-protocol/src/negotiation.rs`](../../crates/samueldb-protocol/src/negotiation.contract.md#implementation-handoff-r087)
- [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#implementation-handoff-r087)
- [`crates/samueldb-server/src/connection.rs`](../../crates/samueldb-server/src/connection.contract.md#implementation-handoff-r087)
- [`crates/samueldb-server/src/server.rs`](../../crates/samueldb-server/src/server.contract.md#implementation-handoff-r087)
- [`crates/samueldb-server/src/session.rs`](../../crates/samueldb-server/src/session.contract.md#implementation-handoff-r087)
- [`crates/samueldb-server/src/shutdown.rs`](../../crates/samueldb-server/src/shutdown.contract.md#implementation-handoff-r087)

### tests

Examples, independent controls and qualification evidence.

- [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#implementation-handoff-r087)
- [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#implementation-handoff-r087)
- [`examples/backup_restore/src/main.rs`](../../examples/backup_restore/src/main.contract.md#implementation-handoff-r087)
- [`examples/distributed/src/main.rs`](../../examples/distributed/src/main.contract.md#implementation-handoff-r087)
- [`examples/document/src/main.rs`](../../examples/document/src/main.contract.md#implementation-handoff-r087)
- [`examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#implementation-handoff-r087)
- [`examples/graph/src/main.rs`](../../examples/graph/src/main.contract.md#implementation-handoff-r087)
- [`examples/relational/src/main.rs`](../../examples/relational/src/main.contract.md#implementation-handoff-r087)
- [`examples/transactions/src/main.rs`](../../examples/transactions/src/main.contract.md#implementation-handoff-r087)
- [`examples/vector/src/main.rs`](../../examples/vector/src/main.contract.md#implementation-handoff-r087)
- [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#implementation-handoff-r087)
- [`fuzz/fuzz_targets/numeric_parse.rs`](../../fuzz/fuzz_targets/numeric_parse.contract.md#implementation-handoff-r087)
- [`fuzz/fuzz_targets/protocol_decode.rs`](../../fuzz/fuzz_targets/protocol_decode.contract.md#implementation-handoff-r087)
- [`fuzz/fuzz_targets/query_parse.rs`](../../fuzz/fuzz_targets/query_parse.contract.md#implementation-handoff-r087)
- [`fuzz/fuzz_targets/schema_parse.rs`](../../fuzz/fuzz_targets/schema_parse.contract.md#implementation-handoff-r087)
- [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#implementation-handoff-r087)
- [`tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#implementation-handoff-r087)
- [`tests/compatibility/protected_bootstrap_metadata.rs`](../../tests/compatibility/protected_bootstrap_metadata.contract.md#implementation-handoff-r087)
- [`tests/fault/serializable_predicate_fences.rs`](../../tests/fault/serializable_predicate_fences.contract.md#implementation-handoff-r087)
- [`tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#implementation-handoff-r087)
- [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#implementation-handoff-r087)
- [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#implementation-handoff-r087)
- [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#implementation-handoff-r087)
- [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#implementation-handoff-r087)
- [`tests/integration/distributed_faults.rs`](../../tests/integration/distributed_faults.contract.md#implementation-handoff-r087)
- [`tests/integration/exact_units_and_comparison.rs`](../../tests/integration/exact_units_and_comparison.contract.md#implementation-handoff-r087)
- [`tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md#implementation-handoff-r087)
- [`tests/integration/federation.rs`](../../tests/integration/federation.contract.md#implementation-handoff-r087)
- [`tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md#implementation-handoff-r087)
- [`tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#implementation-handoff-r087)
- [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#implementation-handoff-r087)
- [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#implementation-handoff-r087)
- [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#implementation-handoff-r087)
- [`tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md#implementation-handoff-r087)
- [`tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md#implementation-handoff-r087)
- [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#implementation-handoff-r087)
- [`tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md#implementation-handoff-r087)
- [`tests/integration/sdl_conformance.rs`](../../tests/integration/sdl_conformance.contract.md#implementation-handoff-r087)
- [`tests/integration/sdl_editor_and_migration_profiles.rs`](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#implementation-handoff-r087)
- [`tests/integration/security_isolation.rs`](../../tests/integration/security_isolation.contract.md#implementation-handoff-r087)
- [`tests/integration/storage_reorganization_and_repair.rs`](../../tests/integration/storage_reorganization_and_repair.contract.md#implementation-handoff-r087)
- [`tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md#implementation-handoff-r087)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L19: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L19: literal candidate | Review context |
| Data model | L19: literal candidate | Review context |
| Interfaces | L1: SamuelDB · Portability and operations implementation handoff | Review section |
| Behaviour | L1: SamuelDB · Portability and operations implementation handoff | Review section |
| Integration | L1: SamuelDB · Portability and operations implementation handoff | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L19: literal candidate | Review context |
| Resource safety | L19: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L19: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L17: Implementer evidence for each file | Review section |
| Testing | L17: Implementer evidence for each file | Review section |
| Acceptance criteria | L17: Implementer evidence for each file | Review section |
| Traceability | L7: Independent gates before enabling a feature | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, SamuelDB · Portability and operations implementation handoff; L6: Use alongside the [first build handoff](416-r085-first-implementation-handoff.md) and [optional profile handoff](417-r086-optional-profile-implementation-handoff.md), not instead of their named gates. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 173 — Portable archive structural verification

AP1 structural verification is separately staged: choose only from the owner-approved exact registry and admitted immutable object set, preflight all declared required features before members, then compare authoritative manifest roles and exact consumed stored bytes. No signature verification/adoption, protected custody, freshness evidence, logical reconstruction or data disclosure merely from this stage. The owner-level synthetic fixture in doc25 verifies extent/membership logic without inventing a wire encoding. Until required manifest registry and source/host target contract are fixed, keep standalone AP1 decoder/verifier outside implementation-ready handoff; no placeholder crate/test target, public protocol conclusion or upgrade of previous native archive scope.

Controlling design references: [25-independent-archive-reader.md](25-independent-archive-reader.md) · [52-safe-rust-and-contract-governance.md](52-safe-rust-and-contract-governance.md) · [lib.contract.md](../../crates/samueldb-archive-format/src/lib.contract.md) · [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md).

**REQ-C245633CE2094ACB45C2-R173-01.** Portable implementation handoff MUST treat positive typed structural examples as documentation evidence only, and track exact registered profile/host graph and independent applicable wire proof separately.

**TEST-C245633CE2094ACB45C2-R173-01 (NotRun; verifies REQ-C245633CE2094ACB45C2-R173-01).** NotRun: candidate supplies only typed fixture evidence and an unapproved manifest codec. Block standalone build/verification claim without changing native archive-id1 coverage.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
