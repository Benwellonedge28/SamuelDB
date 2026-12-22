---
document_id: "SDB-DOC-F2F304EEA42E1F3313AC"
title: "SamuelDB · Module prerequisites and build handoffs, round four"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four"
contract_level: 3
design_path: "docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "869c322d44e4a9d9079db9f1034c51b5941fd17789a42c136834f6b963de401d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "43926b21db54629f0b7df7ab3b93a3473bcf14a7919b0d3a45ae6fea3a0a6ec2"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Module prerequisites and build handoffs, round four

**Revision 111 · design only.** Adds inbound ownership, ordering and downstream handoffs to 170 companion contracts without overlap with [Revision 108](439-r108-module-prerequisites-and-build-handoffs.md) [Revision 109](440-r109-module-prerequisites-and-build-handoffs-round-two.md), or [Revision 110](441-r110-module-prerequisites-and-build-handoffs-round-three.md); 629 files now have these additional instructions. This is distinct from the [complete scenario and sign-off register](438-r107-complete-signoff-evidence-register.md), whose 669 entries remain valid. No APIs, feature switches, format bytes or workspace dependencies are changed.

## Build in dependency order

Use the [first implementation handoff](416-r085-first-implementation-handoff.md) for controlling stages and the [Safe Rust policy](52-safe-rust-and-contract-governance.md) for target admission. The arrows below show evidence/ownership flow, not new static crate dependencies. The operational direction is supplied by existing injected interfaces, so a consumer never imports a concrete adapter to construct its own authority.

| Slice | Order of handoff | Stop before |
|---|---|---|
| Cluster identity | Authenticated incarnation → existing committed membership → exact topology/placement admission → role-scoped handoff. | Giving advertised health, copied bytes or a staged map election/read/write authority. |
| Portable import | Verify source identity, coverage and exact schema → prepare approved typed map → validate private stage → independently authorized target publication. | Treating an archive descriptor, matched row counts or retained holds as cutover proof. |
| Retry and repartition | Bind original home and operation ID → preserve outcome/held prepare evidence → admit new effects only where exact authoritative checks allow. | Duplicate decisions, presumed abort or choosing a different owner because the original is temporarily unavailable. |
| Physical protection | Compare exact retained references and backing proof → keep uncertain repairs private → only authorized owner can retire or adopt. | Making irreversible reclamation or store installation from a stale or incomplete observation. |
| Plan and results | Own semantic decisions in binder/planner → enforce scope/current effect check → publish typed result or declared refusal through owner. | Implicit semantic coercion, caching across scope or returning partial output as if complete. |

When a module is missing an upstream authority, keep it private or unsupported until that authority exists. Do not implement an empty convenience adapter that returns an apparently qualified result, and do not promote staging or verification into publication authority. All runtime checks remain **NotRun**. Review of the pinned master clauses (P099) and final design acceptance (P100) remain open.

## Remaining handoff addenda by owner

Counts describe documentation only. Every active file already has scenario and sign-off evidence criteria.

| Area | Remaining |
|---|---:|
| `samueldb-model` | 14 |
| `samueldb-security` | 10 |
| `tests` | 6 |
| `samueldb-server` | 4 |
| `samueldb-query` | 3 |
| `samueldb-registry` | 2 |
| `samueldb-schema` | 1 |

**Total remaining: 40.**

## Composition, ownership and native concurrency
- [`crates/samueldb-migration/src/migration.rs`](../../crates/samueldb-migration/src/migration.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-replication/src/lib.rs`](../../crates/samueldb-replication/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-replication/src/replica.rs`](../../crates/samueldb-replication/src/replica.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-resource/src/lib.rs`](../../crates/samueldb-resource/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-stream/src/lib.rs`](../../crates/samueldb-stream/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-stream/src/stream.rs`](../../crates/samueldb-stream/src/stream.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-sync/src/change.rs`](../../crates/samueldb-sync/src/change.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-sync/src/lib.rs`](../../crates/samueldb-sync/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#build-prerequisites-and-handoff-r111)

## Canonical values and model adapters
- [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/digital_twin.rs`](../../crates/samueldb-model/src/digital_twin.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/domain_event.rs`](../../crates/samueldb-model/src/domain_event.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/event/mod.rs`](../../crates/samueldb-model/src/event/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/lib.rs`](../../crates/samueldb-model/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/media/mod.rs`](../../crates/samueldb-model/src/media/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/model.rs`](../../crates/samueldb-model/src/model.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/model_id.rs`](../../crates/samueldb-model/src/model_id.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/relational/column.rs`](../../crates/samueldb-model/src/relational/column.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-model/src/relational/mod.rs`](../../crates/samueldb-model/src/relational/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-numeric/src/complex.rs`](../../crates/samueldb-numeric/src/complex.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-numeric/src/digit_count.rs`](../../crates/samueldb-numeric/src/digit_count.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-types/src/lib.rs`](../../crates/samueldb-types/src/lib.contract.md#build-prerequisites-and-handoff-r111)

## Storage, WAL and recovery
- [`crates/samueldb-backup/src/backup.rs`](../../crates/samueldb-backup/src/backup.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-backup/src/lib.rs`](../../crates/samueldb-backup/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-recovery/src/validation.rs`](../../crates/samueldb-recovery/src/validation.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-api/src/error.rs`](../../crates/samueldb-storage-api/src/error.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-columnar/src/engine.rs`](../../crates/samueldb-storage-columnar/src/engine.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-lsm/src/lib.rs`](../../crates/samueldb-storage-lsm/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-memory/src/lib.rs`](../../crates/samueldb-storage-memory/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#build-prerequisites-and-handoff-r111)

## Query binding and execution
- [`crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-adaptive/src/lib.rs`](../../crates/samueldb-adaptive/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-catalog/src/lib.rs`](../../crates/samueldb-catalog/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/document_path.rs`](../../crates/samueldb-query/src/execution/document_path.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/mod.rs`](../../crates/samueldb-query/src/execution/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/sort.rs`](../../crates/samueldb-query/src/execution/sort.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/execution/spatial_join.rs`](../../crates/samueldb-query/src/execution/spatial_join.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/expression.rs`](../../crates/samueldb-query/src/expression.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/document/mod.rs`](../../crates/samueldb-query/src/language/document/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/graph/mod.rs`](../../crates/samueldb-query/src/language/graph/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/mod.rs`](../../crates/samueldb-query/src/language/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/sql/ast.rs`](../../crates/samueldb-query/src/language/sql/ast.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/sql/lexer.rs`](../../crates/samueldb-query/src/language/sql/lexer.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/sql/mod.rs`](../../crates/samueldb-query/src/language/sql/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/sql/parser.rs`](../../crates/samueldb-query/src/language/sql/parser.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/timeseries/mod.rs`](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-query/src/language/vector/mod.rs`](../../crates/samueldb-query/src/language/vector/mod.contract.md#build-prerequisites-and-handoff-r111)

## Cluster membership, authority and migration
- [`crates/samueldb-cdc/src/change_record.rs`](../../crates/samueldb-cdc/src/change_record.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cdc/src/checkpoint_format.rs`](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cdc/src/lib.rs`](../../crates/samueldb-cdc/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cluster/src/health.rs`](../../crates/samueldb-cluster/src/health.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cluster/src/lib.rs`](../../crates/samueldb-cluster/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-distributed/src/consensus.rs`](../../crates/samueldb-distributed/src/consensus.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-distributed/src/lib.rs`](../../crates/samueldb-distributed/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-distributed/src/rebalance.rs`](../../crates/samueldb-distributed/src/rebalance.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-distributed/src/shard.rs`](../../crates/samueldb-distributed/src/shard.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-ingestion/src/lib.rs`](../../crates/samueldb-ingestion/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#build-prerequisites-and-handoff-r111)

## Security and delivery surfaces
- [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-cli/src/lib.rs`](../../crates/samueldb-cli/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-client/src/error.rs`](../../crates/samueldb-client/src/error.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-error/src/diagnostic.rs`](../../crates/samueldb-error/src/diagnostic.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-error/src/error.rs`](../../crates/samueldb-error/src/error.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-error/src/error_category.rs`](../../crates/samueldb-error/src/error_category.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-error/src/error_context.rs`](../../crates/samueldb-error/src/error_context.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-error/src/lib.rs`](../../crates/samueldb-error/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-extension-api/src/lib.rs`](../../crates/samueldb-extension-api/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-governance/src/lib.rs`](../../crates/samueldb-governance/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-governance/src/provenance.rs`](../../crates/samueldb-governance/src/provenance.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-observability/src/diagnostics.rs`](../../crates/samueldb-observability/src/diagnostics.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-observability/src/lib.rs`](../../crates/samueldb-observability/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-observability/src/logging.rs`](../../crates/samueldb-observability/src/logging.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-observability/src/metrics.rs`](../../crates/samueldb-observability/src/metrics.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-protocol/src/lib.rs`](../../crates/samueldb-protocol/src/lib.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md#build-prerequisites-and-handoff-r111)
- [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#build-prerequisites-and-handoff-r111)

## Build and verification fixtures
- [`tests/integration/distributed_faults.rs`](../../tests/integration/distributed_faults.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/federation.rs`](../../tests/integration/federation.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/kv_cas_and_pinned_range.rs`](../../tests/integration/kv_cas_and_pinned_range.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/multimodal_qualification.rs`](../../tests/integration/multimodal_qualification.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/protected_media_and_replica_evidence.rs`](../../tests/integration/protected_media_and_replica_evidence.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/repartitioning_maintenance_and_signals.rs`](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/sdl_conformance.rs`](../../tests/integration/sdl_conformance.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/sdl_editor_and_migration_profiles.rs`](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/security_isolation.rs`](../../tests/integration/security_isolation.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/storage_reorganization_and_repair.rs`](../../tests/integration/storage_reorganization_and_repair.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#build-prerequisites-and-handoff-r111)
- [`tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md#build-prerequisites-and-handoff-r111)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L35: Composition, ownership and native concurrency | Review section |
| Does not own | L137: Cluster membership, authority and migration | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L1: SamuelDB · Module prerequisites and build handoffs, round four | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: SamuelDB · Module prerequisites and build handoffs, round four | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · Module prerequisites and build handoffs, round four | Review section |
| Concurrency | L35: Composition, ownership and native concurrency | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L159: Security and delivery surfaces | Review section |
| Errors | L17: literal candidate | Review context |
| Recovery | L87: Storage, WAL and recovery | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L189: Build and verification fixtures | Review section |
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
