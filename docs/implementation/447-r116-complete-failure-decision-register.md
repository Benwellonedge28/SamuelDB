---
document_id: "SDB-DOC-D57B02BC02B42E15F403"
title: "SamuelDB · Complete failure-decision register"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/447-r116-complete-failure-decision-register"
contract_level: 3
design_path: "docs/implementation/447-r116-complete-failure-decision-register.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "8e2c7cb1ccbf351aee1b263ab5832b54f522853dd12ed38e8454bf50a5c91afc"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3e92a98a8a93ba4155d26eeb9cfa67c8d6a278f3a95604430d6769e0e0598179"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Complete failure-decision register

**Revision 116 · design only.** All 126 remaining active companions now have specific refusal, cleanup, resume or retry decisions. Every one of the **669 active planned Rust files** has exactly one such section, one ordered scenario role, one sign-off evidence section and one build handoff. The retired in-process C entry is trace only. All runtime checks are **NotRun**.

## Decide from evidence

Apply the module-specific case, not a global catch-all retry policy. Preserve four distinct classes of facts: known rejection before effect; verified terminal outcome; timed-out, interrupted or otherwise unresolved outcome; and qualified absence/unavailability where an owning reader can actually prove it. A timeout, diagnostic failure, transport acknowledgment, readable archive or disappearance of private buffers is not evidence for any stronger outcome.

| Owner boundary | Build implication |
|---|---|
| Named profile and scope | Refuse unqualified scope before effect. Do not silently switch engine, numeric precision, consistency, parser or authorization. |
| Private stage or partial external handoff | Release only belongs-to-attempt resources; do not infer the original effect from cleanup or retransmit blindly when an external or durable effect is unproved. |
| Live publication, application or resume | Recheck original scoped proof at commit/activation/acknowledgment. An old authenticated lease can become stale, and a valid-looking checkpoint can refer to a different stream. |
| Recovery, retention or custody | Preserve exact protected facts and original holders until valid independent release or original decision. Missing proof cannot imply an empty database, end of history, or permission to install a replacement. |
| Evidence collection | Separate a reached expected refusal, an observed contradictory outcome, a missed hook/evidence gap and a genuinely unsupported profile. Scope any clean rerun to an exact evidenced configuration and keep the original verdict. |

Start implementation with the explicit [G1-V local volatile gate](88-g1v-acceptance-and-release-order.md), under the [Safe Rust closure rules](52-safe-rust-and-contract-governance.md). Keep later named profiles independently qualified. See the [ordered scenario and sign-off inventory](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links) and [build-handoff inventory](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs). This completes failure-decision **documentation coverage**, not P099 master clause depth, P100 final design acceptance, build qualification, or any runtime result.

## Final 126 additions

### Scoped engine and cluster authority
- [`crates/samueldb-cluster/src/lib.rs`](../../crates/samueldb-cluster/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md#failure-decisions-r116)
- [`crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#failure-decisions-r116)
- [`crates/samueldb-distributed/src/lib.rs`](../../crates/samueldb-distributed/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#failure-decisions-r116)
- [`crates/samueldb-resource/src/lib.rs`](../../crates/samueldb-resource/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#failure-decisions-r116)

### Multi-model values and provenance
- [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/event/mod.rs`](../../crates/samueldb-model/src/event/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/lib.rs`](../../crates/samueldb-model/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/media/mod.rs`](../../crates/samueldb-model/src/media/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/model_id.rs`](../../crates/samueldb-model/src/model_id.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/relational/column.rs`](../../crates/samueldb-model/src/relational/column.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/relational/mod.rs`](../../crates/samueldb-model/src/relational/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/relational/table.rs`](../../crates/samueldb-model/src/relational/table.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/scientific/mod.rs`](../../crates/samueldb-model/src/scientific/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/spatial/coordinate.rs`](../../crates/samueldb-model/src/spatial/coordinate.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/spatial/mod.rs`](../../crates/samueldb-model/src/spatial/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/spatial/topology.rs`](../../crates/samueldb-model/src/spatial/topology.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/temporal_relationship.rs`](../../crates/samueldb-model/src/temporal_relationship.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/tensor/mod.rs`](../../crates/samueldb-model/src/tensor/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/timeseries/mod.rs`](../../crates/samueldb-model/src/timeseries/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/timeseries/sample.rs`](../../crates/samueldb-model/src/timeseries/sample.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/vector/mod.rs`](../../crates/samueldb-model/src/vector/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md#failure-decisions-r116)

### Query, indexes and adaptation
- [`crates/samueldb-adaptive/src/lib.rs`](../../crates/samueldb-adaptive/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-index-api/src/index.rs`](../../crates/samueldb-index-api/src/index.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/document/mod.rs`](../../crates/samueldb-query/src/language/document/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/graph/mod.rs`](../../crates/samueldb-query/src/language/graph/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/mod.rs`](../../crates/samueldb-query/src/language/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/sql/ast.rs`](../../crates/samueldb-query/src/language/sql/ast.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/sql/lexer.rs`](../../crates/samueldb-query/src/language/sql/lexer.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/sql/mod.rs`](../../crates/samueldb-query/src/language/sql/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/sql/parser.rs`](../../crates/samueldb-query/src/language/sql/parser.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/timeseries/mod.rs`](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/language/vector/mod.rs`](../../crates/samueldb-query/src/language/vector/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/optimizer/mod.rs`](../../crates/samueldb-query/src/optimizer/mod.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/retrieval.rs`](../../crates/samueldb-query/src/retrieval.contract.md#failure-decisions-r116)
- [`crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md#failure-decisions-r116)

### Security, operation and delivery
- [`crates/samueldb-governance/src/lib.rs`](../../crates/samueldb-governance/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-governance/src/provenance.rs`](../../crates/samueldb-governance/src/provenance.contract.md#failure-decisions-r116)
- [`crates/samueldb-governance/src/quality.rs`](../../crates/samueldb-governance/src/quality.contract.md#failure-decisions-r116)
- [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#failure-decisions-r116)
- [`crates/samueldb-observability/src/lib.rs`](../../crates/samueldb-observability/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-observability/src/logging.rs`](../../crates/samueldb-observability/src/logging.contract.md#failure-decisions-r116)
- [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#failure-decisions-r116)
- [`crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#failure-decisions-r116)
- [`crates/samueldb-protocol/src/lib.rs`](../../crates/samueldb-protocol/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#failure-decisions-r116)
- [`crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md#failure-decisions-r116)
- [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#failure-decisions-r116)
- [`crates/samueldb-registry/src/lib.rs`](../../crates/samueldb-registry/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-registry/src/negotiation.rs`](../../crates/samueldb-registry/src/negotiation.contract.md#failure-decisions-r116)
- [`crates/samueldb-registry/src/registry.rs`](../../crates/samueldb-registry/src/registry.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/audit.rs`](../../crates/samueldb-security/src/audit.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/authorization.rs`](../../crates/samueldb-security/src/authorization.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/classification.rs`](../../crates/samueldb-security/src/classification.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/key_registry.rs`](../../crates/samueldb-security/src/key_registry.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/lib.rs`](../../crates/samueldb-security/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/permission.rs`](../../crates/samueldb-security/src/permission.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/policy_expression.rs`](../../crates/samueldb-security/src/policy_expression.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/principal.rs`](../../crates/samueldb-security/src/principal.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/privacy.rs`](../../crates/samueldb-security/src/privacy.contract.md#failure-decisions-r116)
- [`crates/samueldb-security/src/retention.rs`](../../crates/samueldb-security/src/retention.contract.md#failure-decisions-r116)
- [`crates/samueldb-server/src/connection.rs`](../../crates/samueldb-server/src/connection.contract.md#failure-decisions-r116)
- [`crates/samueldb-server/src/lib.rs`](../../crates/samueldb-server/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-server/src/server.rs`](../../crates/samueldb-server/src/server.contract.md#failure-decisions-r116)
- [`crates/samueldb-server/src/session.rs`](../../crates/samueldb-server/src/session.contract.md#failure-decisions-r116)

### Migration and artifact custody
- [`crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md#failure-decisions-r116)
- [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#failure-decisions-r116)
- [`crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#failure-decisions-r116)
- [`crates/samueldb-migration/src/migration.rs`](../../crates/samueldb-migration/src/migration.contract.md#failure-decisions-r116)
- [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#failure-decisions-r116)
- [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#failure-decisions-r116)
- [`crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md#failure-decisions-r116)
- [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#failure-decisions-r116)

### Ingestion and offline synchronization
- [`crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md#failure-decisions-r116)
- [`crates/samueldb-ingestion/src/lib.rs`](../../crates/samueldb-ingestion/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#failure-decisions-r116)
- [`crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md#failure-decisions-r116)
- [`crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md#failure-decisions-r116)
- [`crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md#failure-decisions-r116)
- [`crates/samueldb-sync/src/change.rs`](../../crates/samueldb-sync/src/change.contract.md#failure-decisions-r116)
- [`crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md#failure-decisions-r116)
- [`crates/samueldb-sync/src/lib.rs`](../../crates/samueldb-sync/src/lib.contract.md#failure-decisions-r116)
- [`crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#failure-decisions-r116)

### Verification and failure evidence
- [`tests/integration/protected_media_and_replica_evidence.rs`](../../tests/integration/protected_media_and_replica_evidence.contract.md#failure-decisions-r116)
- [`tests/integration/repartitioning_maintenance_and_signals.rs`](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#failure-decisions-r116)
- [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#failure-decisions-r116)
- [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md#failure-decisions-r116)
- [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#failure-decisions-r116)
- [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#failure-decisions-r116)
- [`tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md#failure-decisions-r116)
- [`tests/integration/sdl_conformance.rs`](../../tests/integration/sdl_conformance.contract.md#failure-decisions-r116)
- [`tests/integration/sdl_editor_and_migration_profiles.rs`](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#failure-decisions-r116)
- [`tests/integration/security_isolation.rs`](../../tests/integration/security_isolation.contract.md#failure-decisions-r116)
- [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#failure-decisions-r116)
- [`tests/integration/storage_reorganization_and_repair.rs`](../../tests/integration/storage_reorganization_and_repair.contract.md#failure-decisions-r116)
- [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#failure-decisions-r116)
- [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#failure-decisions-r116)
- [`tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md#failure-decisions-r116)
- [`tests/integration/typed_document_patch.rs`](../../tests/integration/typed_document_patch.contract.md#failure-decisions-r116)
- [`tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md#failure-decisions-r116)
- [`tests/security/authorization.rs`](../../tests/security/authorization.contract.md#failure-decisions-r116)
- [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#failure-decisions-r116)
- [`tests/security/malformed_inputs.rs`](../../tests/security/malformed_inputs.contract.md#failure-decisions-r116)
- [`tests/security/tenant_isolation.rs`](../../tests/security/tenant_isolation.contract.md#failure-decisions-r116)

## All active file failure decisions

| Planned Rust source | Evidence-based failure decision |
|---|---|
| `apps/samueldb-admin/src/main.rs` | [Failure decision](../../apps/samueldb-admin/src/main.contract.md#failure-decisions-r113) |
| `apps/samueldb-admin/src/workflow_runner.rs` | [Failure decision](../../apps/samueldb-admin/src/workflow_runner.contract.md#failure-decisions-r113) |
| `apps/samueldb-archive-verify/src/main.rs` | [Failure decision](../../apps/samueldb-archive-verify/src/main.contract.md#failure-decisions-r114) |
| `apps/samueldb-archive-verify/src/reader.rs` | [Failure decision](../../apps/samueldb-archive-verify/src/reader.contract.md#failure-decisions-r113) |
| `apps/samueldb-server/src/main.rs` | [Failure decision](../../apps/samueldb-server/src/main.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-language-api/src/diagnostics.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-language-api/src/frontend.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/frontend.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-language-api/src/lib.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/lib.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/request.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/request.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/surface/expression.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/surface/graph.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/surface/lookup.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-language-api/src/surface/media.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-language-api/src/surface/media_search.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/surface/mod.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/surface/policy.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-language-api/src/surface/spatial.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/surface/subscription.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-language-api/src/surface/temporal.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-language-api/src/surface/tensor_slice.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/surface/time_series.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-language-api/src/surface/vector_search.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-language-api/src/surface/write.rs` | [Failure decision](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/ast/mod.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/ast/statement.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/ast/write.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/formatter.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/formatter.contract.md#failure-decisions-r112) |
| `crates/languages/samueldb-sdl/src/lexer/mod.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/lexer/scanner.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/lib.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/lib.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/lowering.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/lowering.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/lowering/write.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/parser/document_read.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/parser/expression.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#failure-decisions-r113) |
| `crates/languages/samueldb-sdl/src/parser/graph.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/key_lookup.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/media_read.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/media_search.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/mod.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/policy.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/spatial.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/statement.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/subscription.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/temporal.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/time_series.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/vector_search.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#failure-decisions-r114) |
| `crates/languages/samueldb-sdl/src/parser/write.rs` | [Failure decision](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#failure-decisions-r112) |
| `crates/samueldb-adaptive/src/anomaly.rs` | [Failure decision](../../crates/samueldb-adaptive/src/anomaly.contract.md#failure-decisions-r115) |
| `crates/samueldb-adaptive/src/cache_advisor.rs` | [Failure decision](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#failure-decisions-r115) |
| `crates/samueldb-adaptive/src/compression_advisor.rs` | [Failure decision](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#failure-decisions-r114) |
| `crates/samueldb-adaptive/src/controllers.rs` | [Failure decision](../../crates/samueldb-adaptive/src/controllers.contract.md#failure-decisions-r112) |
| `crates/samueldb-adaptive/src/index_advisor.rs` | [Failure decision](../../crates/samueldb-adaptive/src/index_advisor.contract.md#failure-decisions-r115) |
| `crates/samueldb-adaptive/src/intelligence.rs` | [Failure decision](../../crates/samueldb-adaptive/src/intelligence.contract.md#failure-decisions-r115) |
| `crates/samueldb-adaptive/src/lib.rs` | [Failure decision](../../crates/samueldb-adaptive/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-adaptive/src/observation.rs` | [Failure decision](../../crates/samueldb-adaptive/src/observation.contract.md#failure-decisions-r114) |
| `crates/samueldb-adaptive/src/partition_advisor.rs` | [Failure decision](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#failure-decisions-r114) |
| `crates/samueldb-adaptive/src/policy.rs` | [Failure decision](../../crates/samueldb-adaptive/src/policy.contract.md#failure-decisions-r115) |
| `crates/samueldb-adaptive/src/prediction.rs` | [Failure decision](../../crates/samueldb-adaptive/src/prediction.contract.md#failure-decisions-r114) |
| `crates/samueldb-adaptive/src/recommendation.rs` | [Failure decision](../../crates/samueldb-adaptive/src/recommendation.contract.md#failure-decisions-r113) |
| `crates/samueldb-adaptive/src/rollback.rs` | [Failure decision](../../crates/samueldb-adaptive/src/rollback.contract.md#failure-decisions-r112) |
| `crates/samueldb-adaptive/src/storage_advisor.rs` | [Failure decision](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#failure-decisions-r113) |
| `crates/samueldb-adaptive/src/workload.rs` | [Failure decision](../../crates/samueldb-adaptive/src/workload.contract.md#failure-decisions-r115) |
| `crates/samueldb-archive-format/src/ap1/manifest.rs` | [Failure decision](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#failure-decisions-r113) |
| `crates/samueldb-archive-format/src/ap1/member.rs` | [Failure decision](../../crates/samueldb-archive-format/src/ap1/member.contract.md#failure-decisions-r113) |
| `crates/samueldb-archive-format/src/ap1/mod.rs` | [Failure decision](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#failure-decisions-r114) |
| `crates/samueldb-archive-format/src/ap1/verify/coverage.rs` | [Failure decision](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#failure-decisions-r112) |
| `crates/samueldb-archive-format/src/ap1/verify/mod.rs` | [Failure decision](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#failure-decisions-r114) |
| `crates/samueldb-archive-format/src/error.rs` | [Failure decision](../../crates/samueldb-archive-format/src/error.contract.md#failure-decisions-r114) |
| `crates/samueldb-archive-format/src/lib.rs` | [Failure decision](../../crates/samueldb-archive-format/src/lib.contract.md#failure-decisions-r114) |
| `crates/samueldb-backup/src/archive.rs` | [Failure decision](../../crates/samueldb-backup/src/archive.contract.md#failure-decisions-r112) |
| `crates/samueldb-backup/src/backup.rs` | [Failure decision](../../crates/samueldb-backup/src/backup.contract.md#failure-decisions-r114) |
| `crates/samueldb-backup/src/distributed_cut.rs` | [Failure decision](../../crates/samueldb-backup/src/distributed_cut.contract.md#failure-decisions-r114) |
| `crates/samueldb-backup/src/incremental.rs` | [Failure decision](../../crates/samueldb-backup/src/incremental.contract.md#failure-decisions-r113) |
| `crates/samueldb-backup/src/lib.rs` | [Failure decision](../../crates/samueldb-backup/src/lib.contract.md#failure-decisions-r114) |
| `crates/samueldb-backup/src/point_in_time.rs` | [Failure decision](../../crates/samueldb-backup/src/point_in_time.contract.md#failure-decisions-r113) |
| `crates/samueldb-backup/src/protected_cut.rs` | [Failure decision](../../crates/samueldb-backup/src/protected_cut.contract.md#failure-decisions-r113) |
| `crates/samueldb-backup/src/restore.rs` | [Failure decision](../../crates/samueldb-backup/src/restore.contract.md#failure-decisions-r112) |
| `crates/samueldb-backup/src/snapshot.rs` | [Failure decision](../../crates/samueldb-backup/src/snapshot.contract.md#failure-decisions-r113) |
| `crates/samueldb-backup/src/verification.rs` | [Failure decision](../../crates/samueldb-backup/src/verification.contract.md#failure-decisions-r114) |
| `crates/samueldb-catalog/src/catalog.rs` | [Failure decision](../../crates/samueldb-catalog/src/catalog.contract.md#failure-decisions-r114) |
| `crates/samueldb-catalog/src/dependency.rs` | [Failure decision](../../crates/samueldb-catalog/src/dependency.contract.md#failure-decisions-r114) |
| `crates/samueldb-catalog/src/lib.rs` | [Failure decision](../../crates/samueldb-catalog/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-catalog/src/metadata.rs` | [Failure decision](../../crates/samueldb-catalog/src/metadata.contract.md#failure-decisions-r115) |
| `crates/samueldb-catalog/src/namespace.rs` | [Failure decision](../../crates/samueldb-catalog/src/namespace.contract.md#failure-decisions-r115) |
| `crates/samueldb-catalog/src/object.rs` | [Failure decision](../../crates/samueldb-catalog/src/object.contract.md#failure-decisions-r114) |
| `crates/samueldb-catalog/src/object_id.rs` | [Failure decision](../../crates/samueldb-catalog/src/object_id.contract.md#failure-decisions-r114) |
| `crates/samueldb-catalog/src/transaction.rs` | [Failure decision](../../crates/samueldb-catalog/src/transaction.contract.md#failure-decisions-r112) |
| `crates/samueldb-catalog/src/validation.rs` | [Failure decision](../../crates/samueldb-catalog/src/validation.contract.md#failure-decisions-r113) |
| `crates/samueldb-catalog/src/version.rs` | [Failure decision](../../crates/samueldb-catalog/src/version.contract.md#failure-decisions-r113) |
| `crates/samueldb-cdc/src/change_feed.rs` | [Failure decision](../../crates/samueldb-cdc/src/change_feed.contract.md#failure-decisions-r115) |
| `crates/samueldb-cdc/src/change_record.rs` | [Failure decision](../../crates/samueldb-cdc/src/change_record.contract.md#failure-decisions-r115) |
| `crates/samueldb-cdc/src/checkpoint_format.rs` | [Failure decision](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#failure-decisions-r115) |
| `crates/samueldb-cdc/src/cursor.rs` | [Failure decision](../../crates/samueldb-cdc/src/cursor.contract.md#failure-decisions-r113) |
| `crates/samueldb-cdc/src/durable_checkpoint.rs` | [Failure decision](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#failure-decisions-r115) |
| `crates/samueldb-cdc/src/lib.rs` | [Failure decision](../../crates/samueldb-cdc/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-cdc/src/retention.rs` | [Failure decision](../../crates/samueldb-cdc/src/retention.contract.md#failure-decisions-r113) |
| `crates/samueldb-checkpoint/src/checkpoint.rs` | [Failure decision](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#failure-decisions-r114) |
| `crates/samueldb-checkpoint/src/coordinator.rs` | [Failure decision](../../crates/samueldb-checkpoint/src/coordinator.contract.md#failure-decisions-r112) |
| `crates/samueldb-checkpoint/src/lib.rs` | [Failure decision](../../crates/samueldb-checkpoint/src/lib.contract.md#failure-decisions-r114) |
| `crates/samueldb-checkpoint/src/metadata.rs` | [Failure decision](../../crates/samueldb-checkpoint/src/metadata.contract.md#failure-decisions-r113) |
| `crates/samueldb-checkpoint/src/validation.rs` | [Failure decision](../../crates/samueldb-checkpoint/src/validation.contract.md#failure-decisions-r113) |
| `crates/samueldb-cli/src/commands/backup.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/backup.contract.md#failure-decisions-r113) |
| `crates/samueldb-cli/src/commands/cluster.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/cluster.contract.md#failure-decisions-r113) |
| `crates/samueldb-cli/src/commands/database.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/database.contract.md#failure-decisions-r114) |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#failure-decisions-r115) |
| `crates/samueldb-cli/src/commands/mod.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/mod.contract.md#failure-decisions-r115) |
| `crates/samueldb-cli/src/commands/query.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/query.contract.md#failure-decisions-r113) |
| `crates/samueldb-cli/src/commands/restore.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/restore.contract.md#failure-decisions-r112) |
| `crates/samueldb-cli/src/commands/schema.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/schema.contract.md#failure-decisions-r114) |
| `crates/samueldb-cli/src/commands/status.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/status.contract.md#failure-decisions-r114) |
| `crates/samueldb-cli/src/commands/user.rs` | [Failure decision](../../crates/samueldb-cli/src/commands/user.contract.md#failure-decisions-r114) |
| `crates/samueldb-cli/src/lib.rs` | [Failure decision](../../crates/samueldb-cli/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-cli/src/main.rs` | [Failure decision](../../crates/samueldb-cli/src/main.contract.md#failure-decisions-r115) |
| `crates/samueldb-cli/src/output.rs` | [Failure decision](../../crates/samueldb-cli/src/output.contract.md#failure-decisions-r113) |
| `crates/samueldb-client/src/client.rs` | [Failure decision](../../crates/samueldb-client/src/client.contract.md#failure-decisions-r114) |
| `crates/samueldb-client/src/connection.rs` | [Failure decision](../../crates/samueldb-client/src/connection.contract.md#failure-decisions-r114) |
| `crates/samueldb-client/src/error.rs` | [Failure decision](../../crates/samueldb-client/src/error.contract.md#failure-decisions-r115) |
| `crates/samueldb-client/src/foreign_source.rs` | [Failure decision](../../crates/samueldb-client/src/foreign_source.contract.md#failure-decisions-r114) |
| `crates/samueldb-client/src/lib.rs` | [Failure decision](../../crates/samueldb-client/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-client/src/pool.rs` | [Failure decision](../../crates/samueldb-client/src/pool.contract.md#failure-decisions-r113) |
| `crates/samueldb-client/src/transaction.rs` | [Failure decision](../../crates/samueldb-client/src/transaction.contract.md#failure-decisions-r112) |
| `crates/samueldb-cluster/src/discovery.rs` | [Failure decision](../../crates/samueldb-cluster/src/discovery.contract.md#failure-decisions-r115) |
| `crates/samueldb-cluster/src/health.rs` | [Failure decision](../../crates/samueldb-cluster/src/health.contract.md#failure-decisions-r115) |
| `crates/samueldb-cluster/src/lib.rs` | [Failure decision](../../crates/samueldb-cluster/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-cluster/src/membership.rs` | [Failure decision](../../crates/samueldb-cluster/src/membership.contract.md#failure-decisions-r115) |
| `crates/samueldb-cluster/src/node.rs` | [Failure decision](../../crates/samueldb-cluster/src/node.contract.md#failure-decisions-r115) |
| `crates/samueldb-cluster/src/placement.rs` | [Failure decision](../../crates/samueldb-cluster/src/placement.contract.md#failure-decisions-r115) |
| `crates/samueldb-cluster/src/rebalancing.rs` | [Failure decision](../../crates/samueldb-cluster/src/rebalancing.contract.md#failure-decisions-r116) |
| `crates/samueldb-cluster/src/topology.rs` | [Failure decision](../../crates/samueldb-cluster/src/topology.contract.md#failure-decisions-r116) |
| `crates/samueldb-composition/src/builder.rs` | [Failure decision](../../crates/samueldb-composition/src/builder.contract.md#failure-decisions-r113) |
| `crates/samueldb-composition/src/lib.rs` | [Failure decision](../../crates/samueldb-composition/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-composition/src/ports/mod.rs` | [Failure decision](../../crates/samueldb-composition/src/ports/mod.contract.md#failure-decisions-r115) |
| `crates/samueldb-composition/src/ports/provider_set.rs` | [Failure decision](../../crates/samueldb-composition/src/ports/provider_set.contract.md#failure-decisions-r115) |
| `crates/samueldb-composition/src/profile/mod.rs` | [Failure decision](../../crates/samueldb-composition/src/profile/mod.contract.md#failure-decisions-r115) |
| `crates/samueldb-composition/src/profile/negotiation.rs` | [Failure decision](../../crates/samueldb-composition/src/profile/negotiation.contract.md#failure-decisions-r113) |
| `crates/samueldb-composition/src/readiness.rs` | [Failure decision](../../crates/samueldb-composition/src/readiness.contract.md#failure-decisions-r113) |
| `crates/samueldb-config/src/config.rs` | [Failure decision](../../crates/samueldb-config/src/config.contract.md#failure-decisions-r115) |
| `crates/samueldb-config/src/defaults.rs` | [Failure decision](../../crates/samueldb-config/src/defaults.contract.md#failure-decisions-r115) |
| `crates/samueldb-config/src/lib.rs` | [Failure decision](../../crates/samueldb-config/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-config/src/loader.rs` | [Failure decision](../../crates/samueldb-config/src/loader.contract.md#failure-decisions-r113) |
| `crates/samueldb-config/src/reload.rs` | [Failure decision](../../crates/samueldb-config/src/reload.contract.md#failure-decisions-r112) |
| `crates/samueldb-config/src/validation.rs` | [Failure decision](../../crates/samueldb-config/src/validation.contract.md#failure-decisions-r114) |
| `crates/samueldb-core/src/capability.rs` | [Failure decision](../../crates/samueldb-core/src/capability.contract.md#failure-decisions-r115) |
| `crates/samueldb-core/src/context.rs` | [Failure decision](../../crates/samueldb-core/src/context.contract.md#failure-decisions-r115) |
| `crates/samueldb-core/src/database.rs` | [Failure decision](../../crates/samueldb-core/src/database.contract.md#failure-decisions-r112) |
| `crates/samueldb-core/src/database_builder.rs` | [Failure decision](../../crates/samueldb-core/src/database_builder.contract.md#failure-decisions-r115) |
| `crates/samueldb-core/src/database_descriptor.rs` | [Failure decision](../../crates/samueldb-core/src/database_descriptor.contract.md#failure-decisions-r115) |
| `crates/samueldb-core/src/database_id.rs` | [Failure decision](../../crates/samueldb-core/src/database_id.contract.md#failure-decisions-r115) |
| `crates/samueldb-core/src/identity.rs` | [Failure decision](../../crates/samueldb-core/src/identity.contract.md#failure-decisions-r115) |
| `crates/samueldb-core/src/lib.rs` | [Failure decision](../../crates/samueldb-core/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-core/src/lifecycle.rs` | [Failure decision](../../crates/samueldb-core/src/lifecycle.contract.md#failure-decisions-r112) |
| `crates/samueldb-core/src/prelude.rs` | [Failure decision](../../crates/samueldb-core/src/prelude.contract.md#failure-decisions-r115) |
| `crates/samueldb-core/src/version.rs` | [Failure decision](../../crates/samueldb-core/src/version.contract.md#failure-decisions-r115) |
| `crates/samueldb-distributed/src/consensus.rs` | [Failure decision](../../crates/samueldb-distributed/src/consensus.contract.md#failure-decisions-r115) |
| `crates/samueldb-distributed/src/coordinator.rs` | [Failure decision](../../crates/samueldb-distributed/src/coordinator.contract.md#failure-decisions-r112) |
| `crates/samueldb-distributed/src/lib.rs` | [Failure decision](../../crates/samueldb-distributed/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-distributed/src/partition.rs` | [Failure decision](../../crates/samueldb-distributed/src/partition.contract.md#failure-decisions-r113) |
| `crates/samueldb-distributed/src/query.rs` | [Failure decision](../../crates/samueldb-distributed/src/query.contract.md#failure-decisions-r115) |
| `crates/samueldb-distributed/src/rebalance.rs` | [Failure decision](../../crates/samueldb-distributed/src/rebalance.contract.md#failure-decisions-r115) |
| `crates/samueldb-distributed/src/recovery.rs` | [Failure decision](../../crates/samueldb-distributed/src/recovery.contract.md#failure-decisions-r114) |
| `crates/samueldb-distributed/src/routing.rs` | [Failure decision](../../crates/samueldb-distributed/src/routing.contract.md#failure-decisions-r113) |
| `crates/samueldb-distributed/src/shard.rs` | [Failure decision](../../crates/samueldb-distributed/src/shard.contract.md#failure-decisions-r115) |
| `crates/samueldb-distributed/src/transaction.rs` | [Failure decision](../../crates/samueldb-distributed/src/transaction.contract.md#failure-decisions-r114) |
| `crates/samueldb-encoding/src/canonical.rs` | [Failure decision](../../crates/samueldb-encoding/src/canonical.contract.md#failure-decisions-r113) |
| `crates/samueldb-encoding/src/checksum.rs` | [Failure decision](../../crates/samueldb-encoding/src/checksum.contract.md#failure-decisions-r113) |
| `crates/samueldb-encoding/src/compatibility.rs` | [Failure decision](../../crates/samueldb-encoding/src/compatibility.contract.md#failure-decisions-r113) |
| `crates/samueldb-encoding/src/composite_encoding.rs` | [Failure decision](../../crates/samueldb-encoding/src/composite_encoding.contract.md#failure-decisions-r114) |
| `crates/samueldb-encoding/src/decoder.rs` | [Failure decision](../../crates/samueldb-encoding/src/decoder.contract.md#failure-decisions-r112) |
| `crates/samueldb-encoding/src/encoder.rs` | [Failure decision](../../crates/samueldb-encoding/src/encoder.contract.md#failure-decisions-r113) |
| `crates/samueldb-encoding/src/format_version.rs` | [Failure decision](../../crates/samueldb-encoding/src/format_version.contract.md#failure-decisions-r112) |
| `crates/samueldb-encoding/src/interchange.rs` | [Failure decision](../../crates/samueldb-encoding/src/interchange.contract.md#failure-decisions-r114) |
| `crates/samueldb-encoding/src/lib.rs` | [Failure decision](../../crates/samueldb-encoding/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-encoding/src/numeric_encoding.rs` | [Failure decision](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#failure-decisions-r114) |
| `crates/samueldb-encoding/src/type_encoding.rs` | [Failure decision](../../crates/samueldb-encoding/src/type_encoding.contract.md#failure-decisions-r114) |
| `crates/samueldb-encoding/src/validation.rs` | [Failure decision](../../crates/samueldb-encoding/src/validation.contract.md#failure-decisions-r114) |
| `crates/samueldb-error/src/diagnostic.rs` | [Failure decision](../../crates/samueldb-error/src/diagnostic.contract.md#failure-decisions-r115) |
| `crates/samueldb-error/src/error.rs` | [Failure decision](../../crates/samueldb-error/src/error.contract.md#failure-decisions-r114) |
| `crates/samueldb-error/src/error_category.rs` | [Failure decision](../../crates/samueldb-error/src/error_category.contract.md#failure-decisions-r115) |
| `crates/samueldb-error/src/error_code.rs` | [Failure decision](../../crates/samueldb-error/src/error_code.contract.md#failure-decisions-r115) |
| `crates/samueldb-error/src/error_context.rs` | [Failure decision](../../crates/samueldb-error/src/error_context.contract.md#failure-decisions-r115) |
| `crates/samueldb-error/src/lib.rs` | [Failure decision](../../crates/samueldb-error/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-error/src/result.rs` | [Failure decision](../../crates/samueldb-error/src/result.contract.md#failure-decisions-r115) |
| `crates/samueldb-extension-api/src/capability.rs` | [Failure decision](../../crates/samueldb-extension-api/src/capability.contract.md#failure-decisions-r114) |
| `crates/samueldb-extension-api/src/compatibility.rs` | [Failure decision](../../crates/samueldb-extension-api/src/compatibility.contract.md#failure-decisions-r115) |
| `crates/samueldb-extension-api/src/extension.rs` | [Failure decision](../../crates/samueldb-extension-api/src/extension.contract.md#failure-decisions-r115) |
| `crates/samueldb-extension-api/src/lib.rs` | [Failure decision](../../crates/samueldb-extension-api/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-extension-api/src/lifecycle.rs` | [Failure decision](../../crates/samueldb-extension-api/src/lifecycle.contract.md#failure-decisions-r113) |
| `crates/samueldb-extension-api/src/manifest.rs` | [Failure decision](../../crates/samueldb-extension-api/src/manifest.contract.md#failure-decisions-r114) |
| `crates/samueldb-extension-api/src/permission.rs` | [Failure decision](../../crates/samueldb-extension-api/src/permission.contract.md#failure-decisions-r113) |
| `crates/samueldb-extension-api/src/portable_function.rs` | [Failure decision](../../crates/samueldb-extension-api/src/portable_function.contract.md#failure-decisions-r115) |
| `crates/samueldb-extension-api/src/pure_eval.rs` | [Failure decision](../../crates/samueldb-extension-api/src/pure_eval.contract.md#failure-decisions-r112) |
| `crates/samueldb-extension-api/src/pure_validation.rs` | [Failure decision](../../crates/samueldb-extension-api/src/pure_validation.contract.md#failure-decisions-r114) |
| `crates/samueldb-extension-api/src/version.rs` | [Failure decision](../../crates/samueldb-extension-api/src/version.contract.md#failure-decisions-r115) |
| `crates/samueldb-governance/src/classification.rs` | [Failure decision](../../crates/samueldb-governance/src/classification.contract.md#failure-decisions-r114) |
| `crates/samueldb-governance/src/evidence_scope.rs` | [Failure decision](../../crates/samueldb-governance/src/evidence_scope.contract.md#failure-decisions-r115) |
| `crates/samueldb-governance/src/lib.rs` | [Failure decision](../../crates/samueldb-governance/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-governance/src/lineage.rs` | [Failure decision](../../crates/samueldb-governance/src/lineage.contract.md#failure-decisions-r113) |
| `crates/samueldb-governance/src/private_releases.rs` | [Failure decision](../../crates/samueldb-governance/src/private_releases.contract.md#failure-decisions-r112) |
| `crates/samueldb-governance/src/provenance.rs` | [Failure decision](../../crates/samueldb-governance/src/provenance.contract.md#failure-decisions-r116) |
| `crates/samueldb-governance/src/quality.rs` | [Failure decision](../../crates/samueldb-governance/src/quality.contract.md#failure-decisions-r116) |
| `crates/samueldb-governance/src/residency.rs` | [Failure decision](../../crates/samueldb-governance/src/residency.contract.md#failure-decisions-r114) |
| `crates/samueldb-governance/src/retention.rs` | [Failure decision](../../crates/samueldb-governance/src/retention.contract.md#failure-decisions-r115) |
| `crates/samueldb-index-api/src/index.rs` | [Failure decision](../../crates/samueldb-index-api/src/index.contract.md#failure-decisions-r116) |
| `crates/samueldb-index-api/src/index_descriptor.rs` | [Failure decision](../../crates/samueldb-index-api/src/index_descriptor.contract.md#failure-decisions-r114) |
| `crates/samueldb-index-api/src/index_error.rs` | [Failure decision](../../crates/samueldb-index-api/src/index_error.contract.md#failure-decisions-r113) |
| `crates/samueldb-index-api/src/index_key.rs` | [Failure decision](../../crates/samueldb-index-api/src/index_key.contract.md#failure-decisions-r115) |
| `crates/samueldb-index-api/src/index_provider.rs` | [Failure decision](../../crates/samueldb-index-api/src/index_provider.contract.md#failure-decisions-r115) |
| `crates/samueldb-index-api/src/index_scan.rs` | [Failure decision](../../crates/samueldb-index-api/src/index_scan.contract.md#failure-decisions-r112) |
| `crates/samueldb-index-api/src/lib.rs` | [Failure decision](../../crates/samueldb-index-api/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-index-btree/src/lib.rs` | [Failure decision](../../crates/samueldb-index-btree/src/lib.contract.md#failure-decisions-r113) |
| `crates/samueldb-index-hash/src/lib.rs` | [Failure decision](../../crates/samueldb-index-hash/src/lib.contract.md#failure-decisions-r114) |
| `crates/samueldb-index-inverted/src/lib.rs` | [Failure decision](../../crates/samueldb-index-inverted/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-index-spatial/src/lib.rs` | [Failure decision](../../crates/samueldb-index-spatial/src/lib.contract.md#failure-decisions-r114) |
| `crates/samueldb-index-vector/src/lib.rs` | [Failure decision](../../crates/samueldb-index-vector/src/lib.contract.md#failure-decisions-r113) |
| `crates/samueldb-ingestion/src/bulk.rs` | [Failure decision](../../crates/samueldb-ingestion/src/bulk.contract.md#failure-decisions-r116) |
| `crates/samueldb-ingestion/src/import.rs` | [Failure decision](../../crates/samueldb-ingestion/src/import.contract.md#failure-decisions-r114) |
| `crates/samueldb-ingestion/src/lib.rs` | [Failure decision](../../crates/samueldb-ingestion/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-ingestion/src/media_extract_job.rs` | [Failure decision](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#failure-decisions-r113) |
| `crates/samueldb-ingestion/src/media_stage.rs` | [Failure decision](../../crates/samueldb-ingestion/src/media_stage.contract.md#failure-decisions-r116) |
| `crates/samueldb-ingestion/src/pipeline.rs` | [Failure decision](../../crates/samueldb-ingestion/src/pipeline.contract.md#failure-decisions-r116) |
| `crates/samueldb-ingestion/src/source.rs` | [Failure decision](../../crates/samueldb-ingestion/src/source.contract.md#failure-decisions-r116) |
| `crates/samueldb-ingestion/src/validation.rs` | [Failure decision](../../crates/samueldb-ingestion/src/validation.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/branch_merge.rs` | [Failure decision](../../crates/samueldb-migration/src/branch_merge.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/compatibility.rs` | [Failure decision](../../crates/samueldb-migration/src/compatibility.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/executor.rs` | [Failure decision](../../crates/samueldb-migration/src/executor.contract.md#failure-decisions-r113) |
| `crates/samueldb-migration/src/lib.rs` | [Failure decision](../../crates/samueldb-migration/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/mapping_plan.rs` | [Failure decision](../../crates/samueldb-migration/src/mapping_plan.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/migration.rs` | [Failure decision](../../crates/samueldb-migration/src/migration.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/planner.rs` | [Failure decision](../../crates/samueldb-migration/src/planner.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/portable_archive.rs` | [Failure decision](../../crates/samueldb-migration/src/portable_archive.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/rollback.rs` | [Failure decision](../../crates/samueldb-migration/src/rollback.contract.md#failure-decisions-r116) |
| `crates/samueldb-migration/src/validator.rs` | [Failure decision](../../crates/samueldb-migration/src/validator.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/adapter.rs` | [Failure decision](../../crates/samueldb-model/src/adapter.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/digital_twin.rs` | [Failure decision](../../crates/samueldb-model/src/digital_twin.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/document/document.rs` | [Failure decision](../../crates/samueldb-model/src/document/document.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/document/mod.rs` | [Failure decision](../../crates/samueldb-model/src/document/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/document/path.rs` | [Failure decision](../../crates/samueldb-model/src/document/path.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/document/update.rs` | [Failure decision](../../crates/samueldb-model/src/document/update.contract.md#failure-decisions-r112) |
| `crates/samueldb-model/src/domain_event.rs` | [Failure decision](../../crates/samueldb-model/src/domain_event.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/embedding_space.rs` | [Failure decision](../../crates/samueldb-model/src/embedding_space.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/event/event.rs` | [Failure decision](../../crates/samueldb-model/src/event/event.contract.md#failure-decisions-r114) |
| `crates/samueldb-model/src/event/event_metadata.rs` | [Failure decision](../../crates/samueldb-model/src/event/event_metadata.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/event/mod.rs` | [Failure decision](../../crates/samueldb-model/src/event/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/graph/edge.rs` | [Failure decision](../../crates/samueldb-model/src/graph/edge.contract.md#failure-decisions-r114) |
| `crates/samueldb-model/src/graph/mod.rs` | [Failure decision](../../crates/samueldb-model/src/graph/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/graph/node.rs` | [Failure decision](../../crates/samueldb-model/src/graph/node.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/graph/path.rs` | [Failure decision](../../crates/samueldb-model/src/graph/path.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/graph/traversal.rs` | [Failure decision](../../crates/samueldb-model/src/graph/traversal.contract.md#failure-decisions-r113) |
| `crates/samueldb-model/src/interoperability.rs` | [Failure decision](../../crates/samueldb-model/src/interoperability.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/key_value/entry.rs` | [Failure decision](../../crates/samueldb-model/src/key_value/entry.contract.md#failure-decisions-r113) |
| `crates/samueldb-model/src/key_value/mod.rs` | [Failure decision](../../crates/samueldb-model/src/key_value/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/key_value/namespace.rs` | [Failure decision](../../crates/samueldb-model/src/key_value/namespace.contract.md#failure-decisions-r114) |
| `crates/samueldb-model/src/lib.rs` | [Failure decision](../../crates/samueldb-model/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/media/asset.rs` | [Failure decision](../../crates/samueldb-model/src/media/asset.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/media/derivation.rs` | [Failure decision](../../crates/samueldb-model/src/media/derivation.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/media/extraction_result.rs` | [Failure decision](../../crates/samueldb-model/src/media/extraction_result.contract.md#failure-decisions-r113) |
| `crates/samueldb-model/src/media/mod.rs` | [Failure decision](../../crates/samueldb-model/src/media/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/media/review.rs` | [Failure decision](../../crates/samueldb-model/src/media/review.contract.md#failure-decisions-r112) |
| `crates/samueldb-model/src/media/revision.rs` | [Failure decision](../../crates/samueldb-model/src/media/revision.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/media/selector.rs` | [Failure decision](../../crates/samueldb-model/src/media/selector.contract.md#failure-decisions-r114) |
| `crates/samueldb-model/src/model.rs` | [Failure decision](../../crates/samueldb-model/src/model.contract.md#failure-decisions-r115) |
| `crates/samueldb-model/src/model_descriptor.rs` | [Failure decision](../../crates/samueldb-model/src/model_descriptor.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/model_id.rs` | [Failure decision](../../crates/samueldb-model/src/model_id.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/relational/column.rs` | [Failure decision](../../crates/samueldb-model/src/relational/column.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/relational/constraint.rs` | [Failure decision](../../crates/samueldb-model/src/relational/constraint.contract.md#failure-decisions-r114) |
| `crates/samueldb-model/src/relational/mod.rs` | [Failure decision](../../crates/samueldb-model/src/relational/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/relational/row.rs` | [Failure decision](../../crates/samueldb-model/src/relational/row.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/relational/table.rs` | [Failure decision](../../crates/samueldb-model/src/relational/table.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/relational/view.rs` | [Failure decision](../../crates/samueldb-model/src/relational/view.contract.md#failure-decisions-r113) |
| `crates/samueldb-model/src/scientific/dataset.rs` | [Failure decision](../../crates/samueldb-model/src/scientific/dataset.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/scientific/measurement.rs` | [Failure decision](../../crates/samueldb-model/src/scientific/measurement.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/scientific/mod.rs` | [Failure decision](../../crates/samueldb-model/src/scientific/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/scientific/provenance.rs` | [Failure decision](../../crates/samueldb-model/src/scientific/provenance.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/spatial/coordinate.rs` | [Failure decision](../../crates/samueldb-model/src/spatial/coordinate.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/spatial/geometry.rs` | [Failure decision](../../crates/samueldb-model/src/spatial/geometry.contract.md#failure-decisions-r114) |
| `crates/samueldb-model/src/spatial/mod.rs` | [Failure decision](../../crates/samueldb-model/src/spatial/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/spatial/topology.rs` | [Failure decision](../../crates/samueldb-model/src/spatial/topology.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/spatial_topology.rs` | [Failure decision](../../crates/samueldb-model/src/spatial_topology.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/temporal_relationship.rs` | [Failure decision](../../crates/samueldb-model/src/temporal_relationship.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/tensor/dimension.rs` | [Failure decision](../../crates/samueldb-model/src/tensor/dimension.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/tensor/mod.rs` | [Failure decision](../../crates/samueldb-model/src/tensor/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/tensor/shape.rs` | [Failure decision](../../crates/samueldb-model/src/tensor/shape.contract.md#failure-decisions-r114) |
| `crates/samueldb-model/src/tensor/sparsity.rs` | [Failure decision](../../crates/samueldb-model/src/tensor/sparsity.contract.md#failure-decisions-r112) |
| `crates/samueldb-model/src/tensor/tensor.rs` | [Failure decision](../../crates/samueldb-model/src/tensor/tensor.contract.md#failure-decisions-r113) |
| `crates/samueldb-model/src/timeseries/mod.rs` | [Failure decision](../../crates/samueldb-model/src/timeseries/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/timeseries/sample.rs` | [Failure decision](../../crates/samueldb-model/src/timeseries/sample.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/timeseries/timestamp.rs` | [Failure decision](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/timeseries/window.rs` | [Failure decision](../../crates/samueldb-model/src/timeseries/window.contract.md#failure-decisions-r112) |
| `crates/samueldb-model/src/vector/embedding.rs` | [Failure decision](../../crates/samueldb-model/src/vector/embedding.contract.md#failure-decisions-r113) |
| `crates/samueldb-model/src/vector/metric.rs` | [Failure decision](../../crates/samueldb-model/src/vector/metric.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/vector/mod.rs` | [Failure decision](../../crates/samueldb-model/src/vector/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-model/src/vector/vector.rs` | [Failure decision](../../crates/samueldb-model/src/vector/vector.contract.md#failure-decisions-r116) |
| `crates/samueldb-mvcc/src/branch_base.rs` | [Failure decision](../../crates/samueldb-mvcc/src/branch_base.contract.md#failure-decisions-r114) |
| `crates/samueldb-mvcc/src/conflict.rs` | [Failure decision](../../crates/samueldb-mvcc/src/conflict.contract.md#failure-decisions-r114) |
| `crates/samueldb-mvcc/src/garbage_collection.rs` | [Failure decision](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#failure-decisions-r113) |
| `crates/samueldb-mvcc/src/lib.rs` | [Failure decision](../../crates/samueldb-mvcc/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-mvcc/src/retention.rs` | [Failure decision](../../crates/samueldb-mvcc/src/retention.contract.md#failure-decisions-r114) |
| `crates/samueldb-mvcc/src/snapshot.rs` | [Failure decision](../../crates/samueldb-mvcc/src/snapshot.contract.md#failure-decisions-r112) |
| `crates/samueldb-mvcc/src/vacuum.rs` | [Failure decision](../../crates/samueldb-mvcc/src/vacuum.contract.md#failure-decisions-r114) |
| `crates/samueldb-mvcc/src/version.rs` | [Failure decision](../../crates/samueldb-mvcc/src/version.contract.md#failure-decisions-r114) |
| `crates/samueldb-mvcc/src/visibility.rs` | [Failure decision](../../crates/samueldb-mvcc/src/visibility.contract.md#failure-decisions-r113) |
| `crates/samueldb-numeric/src/arithmetic.rs` | [Failure decision](../../crates/samueldb-numeric/src/arithmetic.contract.md#failure-decisions-r112) |
| `crates/samueldb-numeric/src/bigdecimal.rs` | [Failure decision](../../crates/samueldb-numeric/src/bigdecimal.contract.md#failure-decisions-r115) |
| `crates/samueldb-numeric/src/bigfloat.rs` | [Failure decision](../../crates/samueldb-numeric/src/bigfloat.contract.md#failure-decisions-r113) |
| `crates/samueldb-numeric/src/bigint.rs` | [Failure decision](../../crates/samueldb-numeric/src/bigint.contract.md#failure-decisions-r113) |
| `crates/samueldb-numeric/src/bigrational.rs` | [Failure decision](../../crates/samueldb-numeric/src/bigrational.contract.md#failure-decisions-r115) |
| `crates/samueldb-numeric/src/comparison.rs` | [Failure decision](../../crates/samueldb-numeric/src/comparison.contract.md#failure-decisions-r113) |
| `crates/samueldb-numeric/src/complex.rs` | [Failure decision](../../crates/samueldb-numeric/src/complex.contract.md#failure-decisions-r115) |
| `crates/samueldb-numeric/src/conversion.rs` | [Failure decision](../../crates/samueldb-numeric/src/conversion.contract.md#failure-decisions-r112) |
| `crates/samueldb-numeric/src/digit_count.rs` | [Failure decision](../../crates/samueldb-numeric/src/digit_count.contract.md#failure-decisions-r114) |
| `crates/samueldb-numeric/src/expression.rs` | [Failure decision](../../crates/samueldb-numeric/src/expression.contract.md#failure-decisions-r114) |
| `crates/samueldb-numeric/src/formatting.rs` | [Failure decision](../../crates/samueldb-numeric/src/formatting.contract.md#failure-decisions-r115) |
| `crates/samueldb-numeric/src/interval.rs` | [Failure decision](../../crates/samueldb-numeric/src/interval.contract.md#failure-decisions-r113) |
| `crates/samueldb-numeric/src/lib.rs` | [Failure decision](../../crates/samueldb-numeric/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-numeric/src/limb.rs` | [Failure decision](../../crates/samueldb-numeric/src/limb.contract.md#failure-decisions-r114) |
| `crates/samueldb-numeric/src/measurement_context.rs` | [Failure decision](../../crates/samueldb-numeric/src/measurement_context.contract.md#failure-decisions-r115) |
| `crates/samueldb-numeric/src/parsing.rs` | [Failure decision](../../crates/samueldb-numeric/src/parsing.contract.md#failure-decisions-r113) |
| `crates/samueldb-numeric/src/precision.rs` | [Failure decision](../../crates/samueldb-numeric/src/precision.contract.md#failure-decisions-r114) |
| `crates/samueldb-numeric/src/rounding.rs` | [Failure decision](../../crates/samueldb-numeric/src/rounding.contract.md#failure-decisions-r113) |
| `crates/samueldb-numeric/src/sign.rs` | [Failure decision](../../crates/samueldb-numeric/src/sign.contract.md#failure-decisions-r114) |
| `crates/samueldb-numeric/src/symbolic.rs` | [Failure decision](../../crates/samueldb-numeric/src/symbolic.contract.md#failure-decisions-r114) |
| `crates/samueldb-numeric/src/units.rs` | [Failure decision](../../crates/samueldb-numeric/src/units.contract.md#failure-decisions-r114) |
| `crates/samueldb-observability/src/diagnostics.rs` | [Failure decision](../../crates/samueldb-observability/src/diagnostics.contract.md#failure-decisions-r113) |
| `crates/samueldb-observability/src/health.rs` | [Failure decision](../../crates/samueldb-observability/src/health.contract.md#failure-decisions-r116) |
| `crates/samueldb-observability/src/lib.rs` | [Failure decision](../../crates/samueldb-observability/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-observability/src/logging.rs` | [Failure decision](../../crates/samueldb-observability/src/logging.contract.md#failure-decisions-r116) |
| `crates/samueldb-observability/src/metrics.rs` | [Failure decision](../../crates/samueldb-observability/src/metrics.contract.md#failure-decisions-r114) |
| `crates/samueldb-observability/src/redaction.rs` | [Failure decision](../../crates/samueldb-observability/src/redaction.contract.md#failure-decisions-r113) |
| `crates/samueldb-observability/src/tracing.rs` | [Failure decision](../../crates/samueldb-observability/src/tracing.contract.md#failure-decisions-r116) |
| `crates/samueldb-platform/src/accelerator.rs` | [Failure decision](../../crates/samueldb-platform/src/accelerator.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/capabilities.rs` | [Failure decision](../../crates/samueldb-platform/src/capabilities.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/filesystem.rs` | [Failure decision](../../crates/samueldb-platform/src/filesystem.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/lib.rs` | [Failure decision](../../crates/samueldb-platform/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/memory.rs` | [Failure decision](../../crates/samueldb-platform/src/memory.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/memory_provider.rs` | [Failure decision](../../crates/samueldb-platform/src/memory_provider.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/network.rs` | [Failure decision](../../crates/samueldb-platform/src/network.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/platform.rs` | [Failure decision](../../crates/samueldb-platform/src/platform.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/processor.rs` | [Failure decision](../../crates/samueldb-platform/src/processor.contract.md#failure-decisions-r115) |
| `crates/samueldb-platform/src/provider.rs` | [Failure decision](../../crates/samueldb-platform/src/provider.contract.md#failure-decisions-r115) |
| `crates/samueldb-protocol/src/codec.rs` | [Failure decision](../../crates/samueldb-protocol/src/codec.contract.md#failure-decisions-r114) |
| `crates/samueldb-protocol/src/error.rs` | [Failure decision](../../crates/samueldb-protocol/src/error.contract.md#failure-decisions-r116) |
| `crates/samueldb-protocol/src/framing.rs` | [Failure decision](../../crates/samueldb-protocol/src/framing.contract.md#failure-decisions-r112) |
| `crates/samueldb-protocol/src/handshake.rs` | [Failure decision](../../crates/samueldb-protocol/src/handshake.contract.md#failure-decisions-r113) |
| `crates/samueldb-protocol/src/lib.rs` | [Failure decision](../../crates/samueldb-protocol/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-protocol/src/message.rs` | [Failure decision](../../crates/samueldb-protocol/src/message.contract.md#failure-decisions-r113) |
| `crates/samueldb-protocol/src/negotiation.rs` | [Failure decision](../../crates/samueldb-protocol/src/negotiation.contract.md#failure-decisions-r114) |
| `crates/samueldb-protocol/src/version.rs` | [Failure decision](../../crates/samueldb-protocol/src/version.contract.md#failure-decisions-r115) |
| `crates/samueldb-query/src/cancellation.rs` | [Failure decision](../../crates/samueldb-query/src/cancellation.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/execution/aggregation.rs` | [Failure decision](../../crates/samueldb-query/src/execution/aggregation.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/execution/distributed.rs` | [Failure decision](../../crates/samueldb-query/src/execution/distributed.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/execution/document_path.rs` | [Failure decision](../../crates/samueldb-query/src/execution/document_path.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/execution/exact_nearest.rs` | [Failure decision](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#failure-decisions-r115) |
| `crates/samueldb-query/src/execution/executor.rs` | [Failure decision](../../crates/samueldb-query/src/execution/executor.contract.md#failure-decisions-r115) |
| `crates/samueldb-query/src/execution/filter.rs` | [Failure decision](../../crates/samueldb-query/src/execution/filter.contract.md#failure-decisions-r112) |
| `crates/samueldb-query/src/execution/graph_match.rs` | [Failure decision](../../crates/samueldb-query/src/execution/graph_match.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/execution/historical.rs` | [Failure decision](../../crates/samueldb-query/src/execution/historical.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/execution/incremental_view.rs` | [Failure decision](../../crates/samueldb-query/src/execution/incremental_view.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/execution/join.rs` | [Failure decision](../../crates/samueldb-query/src/execution/join.contract.md#failure-decisions-r112) |
| `crates/samueldb-query/src/execution/media_read.rs` | [Failure decision](../../crates/samueldb-query/src/execution/media_read.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/execution/media_search.rs` | [Failure decision](../../crates/samueldb-query/src/execution/media_search.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/execution/mod.rs` | [Failure decision](../../crates/samueldb-query/src/execution/mod.contract.md#failure-decisions-r115) |
| `crates/samueldb-query/src/execution/operator.rs` | [Failure decision](../../crates/samueldb-query/src/execution/operator.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/execution/pipeline.rs` | [Failure decision](../../crates/samueldb-query/src/execution/pipeline.contract.md#failure-decisions-r115) |
| `crates/samueldb-query/src/execution/policy_barrier.rs` | [Failure decision](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#failure-decisions-r112) |
| `crates/samueldb-query/src/execution/recursive.rs` | [Failure decision](../../crates/samueldb-query/src/execution/recursive.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/execution/sort.rs` | [Failure decision](../../crates/samueldb-query/src/execution/sort.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/execution/spatial_filter.rs` | [Failure decision](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/execution/spatial_join.rs` | [Failure decision](../../crates/samueldb-query/src/execution/spatial_join.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/execution/spill.rs` | [Failure decision](../../crates/samueldb-query/src/execution/spill.contract.md#failure-decisions-r112) |
| `crates/samueldb-query/src/execution/subscription_filter.rs` | [Failure decision](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/execution/tensor_slice.rs` | [Failure decision](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/execution/time_buckets.rs` | [Failure decision](../../crates/samueldb-query/src/execution/time_buckets.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/explain.rs` | [Failure decision](../../crates/samueldb-query/src/explain.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/expression.rs` | [Failure decision](../../crates/samueldb-query/src/expression.contract.md#failure-decisions-r115) |
| `crates/samueldb-query/src/federation.rs` | [Failure decision](../../crates/samueldb-query/src/federation.contract.md#failure-decisions-r112) |
| `crates/samueldb-query/src/language/document/mod.rs` | [Failure decision](../../crates/samueldb-query/src/language/document/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/graph/mod.rs` | [Failure decision](../../crates/samueldb-query/src/language/graph/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/mod.rs` | [Failure decision](../../crates/samueldb-query/src/language/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/sql/ast.rs` | [Failure decision](../../crates/samueldb-query/src/language/sql/ast.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/sql/lexer.rs` | [Failure decision](../../crates/samueldb-query/src/language/sql/lexer.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/sql/mod.rs` | [Failure decision](../../crates/samueldb-query/src/language/sql/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/sql/parser.rs` | [Failure decision](../../crates/samueldb-query/src/language/sql/parser.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/sql/validation.rs` | [Failure decision](../../crates/samueldb-query/src/language/sql/validation.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/timeseries/mod.rs` | [Failure decision](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/language/vector/mod.rs` | [Failure decision](../../crates/samueldb-query/src/language/vector/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/lib.rs` | [Failure decision](../../crates/samueldb-query/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/logical_plan.rs` | [Failure decision](../../crates/samueldb-query/src/logical_plan.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/optimizer/cost.rs` | [Failure decision](../../crates/samueldb-query/src/optimizer/cost.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/optimizer/mod.rs` | [Failure decision](../../crates/samueldb-query/src/optimizer/mod.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/optimizer/plan_selection.rs` | [Failure decision](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/optimizer/rules.rs` | [Failure decision](../../crates/samueldb-query/src/optimizer/rules.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/optimizer/statistics.rs` | [Failure decision](../../crates/samueldb-query/src/optimizer/statistics.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/parameter.rs` | [Failure decision](../../crates/samueldb-query/src/parameter.contract.md#failure-decisions-r113) |
| `crates/samueldb-query/src/physical_plan.rs` | [Failure decision](../../crates/samueldb-query/src/physical_plan.contract.md#failure-decisions-r114) |
| `crates/samueldb-query/src/profile.rs` | [Failure decision](../../crates/samueldb-query/src/profile.contract.md#failure-decisions-r115) |
| `crates/samueldb-query/src/reproducibility.rs` | [Failure decision](../../crates/samueldb-query/src/reproducibility.contract.md#failure-decisions-r115) |
| `crates/samueldb-query/src/retrieval.rs` | [Failure decision](../../crates/samueldb-query/src/retrieval.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/statement.rs` | [Failure decision](../../crates/samueldb-query/src/statement.contract.md#failure-decisions-r116) |
| `crates/samueldb-query/src/validation.rs` | [Failure decision](../../crates/samueldb-query/src/validation.contract.md#failure-decisions-r115) |
| `crates/samueldb-recovery/src/analysis.rs` | [Failure decision](../../crates/samueldb-recovery/src/analysis.contract.md#failure-decisions-r113) |
| `crates/samueldb-recovery/src/lib.rs` | [Failure decision](../../crates/samueldb-recovery/src/lib.contract.md#failure-decisions-r114) |
| `crates/samueldb-recovery/src/protected_authority.rs` | [Failure decision](../../crates/samueldb-recovery/src/protected_authority.contract.md#failure-decisions-r113) |
| `crates/samueldb-recovery/src/recovery_state.rs` | [Failure decision](../../crates/samueldb-recovery/src/recovery_state.contract.md#failure-decisions-r113) |
| `crates/samueldb-recovery/src/redo.rs` | [Failure decision](../../crates/samueldb-recovery/src/redo.contract.md#failure-decisions-r114) |
| `crates/samueldb-recovery/src/replay.rs` | [Failure decision](../../crates/samueldb-recovery/src/replay.contract.md#failure-decisions-r112) |
| `crates/samueldb-recovery/src/scrub.rs` | [Failure decision](../../crates/samueldb-recovery/src/scrub.contract.md#failure-decisions-r114) |
| `crates/samueldb-recovery/src/undo.rs` | [Failure decision](../../crates/samueldb-recovery/src/undo.contract.md#failure-decisions-r112) |
| `crates/samueldb-recovery/src/validation.rs` | [Failure decision](../../crates/samueldb-recovery/src/validation.contract.md#failure-decisions-r114) |
| `crates/samueldb-registry/src/compatibility.rs` | [Failure decision](../../crates/samueldb-registry/src/compatibility.contract.md#failure-decisions-r116) |
| `crates/samueldb-registry/src/descriptor.rs` | [Failure decision](../../crates/samueldb-registry/src/descriptor.contract.md#failure-decisions-r116) |
| `crates/samueldb-registry/src/discovery.rs` | [Failure decision](../../crates/samueldb-registry/src/discovery.contract.md#failure-decisions-r116) |
| `crates/samueldb-registry/src/lib.rs` | [Failure decision](../../crates/samueldb-registry/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-registry/src/negotiation.rs` | [Failure decision](../../crates/samueldb-registry/src/negotiation.contract.md#failure-decisions-r116) |
| `crates/samueldb-registry/src/provider.rs` | [Failure decision](../../crates/samueldb-registry/src/provider.contract.md#failure-decisions-r112) |
| `crates/samueldb-registry/src/registration.rs` | [Failure decision](../../crates/samueldb-registry/src/registration.contract.md#failure-decisions-r113) |
| `crates/samueldb-registry/src/registry.rs` | [Failure decision](../../crates/samueldb-registry/src/registry.contract.md#failure-decisions-r116) |
| `crates/samueldb-replication/src/acknowledgement.rs` | [Failure decision](../../crates/samueldb-replication/src/acknowledgement.contract.md#failure-decisions-r115) |
| `crates/samueldb-replication/src/apply.rs` | [Failure decision](../../crates/samueldb-replication/src/apply.contract.md#failure-decisions-r114) |
| `crates/samueldb-replication/src/lag.rs` | [Failure decision](../../crates/samueldb-replication/src/lag.contract.md#failure-decisions-r115) |
| `crates/samueldb-replication/src/lib.rs` | [Failure decision](../../crates/samueldb-replication/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-replication/src/repair.rs` | [Failure decision](../../crates/samueldb-replication/src/repair.contract.md#failure-decisions-r113) |
| `crates/samueldb-replication/src/replica.rs` | [Failure decision](../../crates/samueldb-replication/src/replica.contract.md#failure-decisions-r115) |
| `crates/samueldb-replication/src/stream.rs` | [Failure decision](../../crates/samueldb-replication/src/stream.contract.md#failure-decisions-r115) |
| `crates/samueldb-replication/src/verification.rs` | [Failure decision](../../crates/samueldb-replication/src/verification.contract.md#failure-decisions-r116) |
| `crates/samueldb-resource/src/accounting.rs` | [Failure decision](../../crates/samueldb-resource/src/accounting.contract.md#failure-decisions-r113) |
| `crates/samueldb-resource/src/admission.rs` | [Failure decision](../../crates/samueldb-resource/src/admission.contract.md#failure-decisions-r112) |
| `crates/samueldb-resource/src/backpressure.rs` | [Failure decision](../../crates/samueldb-resource/src/backpressure.contract.md#failure-decisions-r113) |
| `crates/samueldb-resource/src/budget.rs` | [Failure decision](../../crates/samueldb-resource/src/budget.contract.md#failure-decisions-r114) |
| `crates/samueldb-resource/src/estimate.rs` | [Failure decision](../../crates/samueldb-resource/src/estimate.contract.md#failure-decisions-r114) |
| `crates/samueldb-resource/src/lib.rs` | [Failure decision](../../crates/samueldb-resource/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-resource/src/priority.rs` | [Failure decision](../../crates/samueldb-resource/src/priority.contract.md#failure-decisions-r114) |
| `crates/samueldb-resource/src/reservation.rs` | [Failure decision](../../crates/samueldb-resource/src/reservation.contract.md#failure-decisions-r113) |
| `crates/samueldb-resource/src/usage.rs` | [Failure decision](../../crates/samueldb-resource/src/usage.contract.md#failure-decisions-r114) |
| `crates/samueldb-schema/src/compatibility.rs` | [Failure decision](../../crates/samueldb-schema/src/compatibility.contract.md#failure-decisions-r113) |
| `crates/samueldb-schema/src/constraint.rs` | [Failure decision](../../crates/samueldb-schema/src/constraint.contract.md#failure-decisions-r113) |
| `crates/samueldb-schema/src/evolution.rs` | [Failure decision](../../crates/samueldb-schema/src/evolution.contract.md#failure-decisions-r115) |
| `crates/samueldb-schema/src/field.rs` | [Failure decision](../../crates/samueldb-schema/src/field.contract.md#failure-decisions-r114) |
| `crates/samueldb-schema/src/lib.rs` | [Failure decision](../../crates/samueldb-schema/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-schema/src/migration.rs` | [Failure decision](../../crates/samueldb-schema/src/migration.contract.md#failure-decisions-r114) |
| `crates/samueldb-schema/src/schema.rs` | [Failure decision](../../crates/samueldb-schema/src/schema.contract.md#failure-decisions-r115) |
| `crates/samueldb-schema/src/schema_id.rs` | [Failure decision](../../crates/samueldb-schema/src/schema_id.contract.md#failure-decisions-r115) |
| `crates/samueldb-schema/src/schema_version.rs` | [Failure decision](../../crates/samueldb-schema/src/schema_version.contract.md#failure-decisions-r114) |
| `crates/samueldb-schema/src/validation.rs` | [Failure decision](../../crates/samueldb-schema/src/validation.contract.md#failure-decisions-r112) |
| `crates/samueldb-security/src/audit.rs` | [Failure decision](../../crates/samueldb-security/src/audit.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/authorization.rs` | [Failure decision](../../crates/samueldb-security/src/authorization.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/classification.rs` | [Failure decision](../../crates/samueldb-security/src/classification.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/encryption.rs` | [Failure decision](../../crates/samueldb-security/src/encryption.contract.md#failure-decisions-r112) |
| `crates/samueldb-security/src/key_management.rs` | [Failure decision](../../crates/samueldb-security/src/key_management.contract.md#failure-decisions-r113) |
| `crates/samueldb-security/src/key_registry.rs` | [Failure decision](../../crates/samueldb-security/src/key_registry.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/lib.rs` | [Failure decision](../../crates/samueldb-security/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/masking.rs` | [Failure decision](../../crates/samueldb-security/src/masking.contract.md#failure-decisions-r114) |
| `crates/samueldb-security/src/permission.rs` | [Failure decision](../../crates/samueldb-security/src/permission.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/policy.rs` | [Failure decision](../../crates/samueldb-security/src/policy.contract.md#failure-decisions-r115) |
| `crates/samueldb-security/src/policy_admin.rs` | [Failure decision](../../crates/samueldb-security/src/policy_admin.contract.md#failure-decisions-r114) |
| `crates/samueldb-security/src/policy_expression.rs` | [Failure decision](../../crates/samueldb-security/src/policy_expression.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/policy_fence.rs` | [Failure decision](../../crates/samueldb-security/src/policy_fence.contract.md#failure-decisions-r112) |
| `crates/samueldb-security/src/principal.rs` | [Failure decision](../../crates/samueldb-security/src/principal.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/privacy.rs` | [Failure decision](../../crates/samueldb-security/src/privacy.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/retention.rs` | [Failure decision](../../crates/samueldb-security/src/retention.contract.md#failure-decisions-r116) |
| `crates/samueldb-security/src/share_grant.rs` | [Failure decision](../../crates/samueldb-security/src/share_grant.contract.md#failure-decisions-r113) |
| `crates/samueldb-server/src/admission.rs` | [Failure decision](../../crates/samueldb-server/src/admission.contract.md#failure-decisions-r114) |
| `crates/samueldb-server/src/connection.rs` | [Failure decision](../../crates/samueldb-server/src/connection.contract.md#failure-decisions-r116) |
| `crates/samueldb-server/src/lib.rs` | [Failure decision](../../crates/samueldb-server/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-server/src/listener.rs` | [Failure decision](../../crates/samueldb-server/src/listener.contract.md#failure-decisions-r114) |
| `crates/samueldb-server/src/request.rs` | [Failure decision](../../crates/samueldb-server/src/request.contract.md#failure-decisions-r112) |
| `crates/samueldb-server/src/server.rs` | [Failure decision](../../crates/samueldb-server/src/server.contract.md#failure-decisions-r116) |
| `crates/samueldb-server/src/session.rs` | [Failure decision](../../crates/samueldb-server/src/session.contract.md#failure-decisions-r116) |
| `crates/samueldb-server/src/session_manager.rs` | [Failure decision](../../crates/samueldb-server/src/session_manager.contract.md#failure-decisions-r113) |
| `crates/samueldb-server/src/shutdown.rs` | [Failure decision](../../crates/samueldb-server/src/shutdown.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-api/src/batch.rs` | [Failure decision](../../crates/samueldb-storage-api/src/batch.contract.md#failure-decisions-r113) |
| `crates/samueldb-storage-api/src/capability.rs` | [Failure decision](../../crates/samueldb-storage-api/src/capability.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-api/src/config.rs` | [Failure decision](../../crates/samueldb-storage-api/src/config.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-api/src/engine.rs` | [Failure decision](../../crates/samueldb-storage-api/src/engine.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-api/src/error.rs` | [Failure decision](../../crates/samueldb-storage-api/src/error.contract.md#failure-decisions-r113) |
| `crates/samueldb-storage-api/src/instance.rs` | [Failure decision](../../crates/samueldb-storage-api/src/instance.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-api/src/iterator.rs` | [Failure decision](../../crates/samueldb-storage-api/src/iterator.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-api/src/lib.rs` | [Failure decision](../../crates/samueldb-storage-api/src/lib.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-api/src/media_profile.rs` | [Failure decision](../../crates/samueldb-storage-api/src/media_profile.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-api/src/transaction.rs` | [Failure decision](../../crates/samueldb-storage-api/src/transaction.contract.md#failure-decisions-r112) |
| `crates/samueldb-storage-btree/src/cursor.rs` | [Failure decision](../../crates/samueldb-storage-btree/src/cursor.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-btree/src/engine.rs` | [Failure decision](../../crates/samueldb-storage-btree/src/engine.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-btree/src/lib.rs` | [Failure decision](../../crates/samueldb-storage-btree/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-btree/src/node.rs` | [Failure decision](../../crates/samueldb-storage-btree/src/node.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-btree/src/page.rs` | [Failure decision](../../crates/samueldb-storage-btree/src/page.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-btree/src/tree.rs` | [Failure decision](../../crates/samueldb-storage-btree/src/tree.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-columnar/src/chunk.rs` | [Failure decision](../../crates/samueldb-storage-columnar/src/chunk.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-columnar/src/column.rs` | [Failure decision](../../crates/samueldb-storage-columnar/src/column.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-columnar/src/encoding.rs` | [Failure decision](../../crates/samueldb-storage-columnar/src/encoding.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-columnar/src/engine.rs` | [Failure decision](../../crates/samueldb-storage-columnar/src/engine.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-columnar/src/lib.rs` | [Failure decision](../../crates/samueldb-storage-columnar/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-columnar/src/segment.rs` | [Failure decision](../../crates/samueldb-storage-columnar/src/segment.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-lsm/src/bloom.rs` | [Failure decision](../../crates/samueldb-storage-lsm/src/bloom.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-lsm/src/compaction.rs` | [Failure decision](../../crates/samueldb-storage-lsm/src/compaction.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-lsm/src/engine.rs` | [Failure decision](../../crates/samueldb-storage-lsm/src/engine.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-lsm/src/lib.rs` | [Failure decision](../../crates/samueldb-storage-lsm/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-lsm/src/manifest.rs` | [Failure decision](../../crates/samueldb-storage-lsm/src/manifest.contract.md#failure-decisions-r113) |
| `crates/samueldb-storage-lsm/src/memtable.rs` | [Failure decision](../../crates/samueldb-storage-lsm/src/memtable.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-lsm/src/run.rs` | [Failure decision](../../crates/samueldb-storage-lsm/src/run.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-memory/src/engine.rs` | [Failure decision](../../crates/samueldb-storage-memory/src/engine.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-memory/src/lib.rs` | [Failure decision](../../crates/samueldb-storage-memory/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-memory/src/snapshot.rs` | [Failure decision](../../crates/samueldb-storage-memory/src/snapshot.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-memory/src/store.rs` | [Failure decision](../../crates/samueldb-storage-memory/src/store.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-native/src/allocator.rs` | [Failure decision](../../crates/samueldb-storage-native/src/allocator.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-native/src/checksum.rs` | [Failure decision](../../crates/samueldb-storage-native/src/checksum.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-native/src/file.rs` | [Failure decision](../../crates/samueldb-storage-native/src/file.contract.md#failure-decisions-r113) |
| `crates/samueldb-storage-native/src/free_space.rs` | [Failure decision](../../crates/samueldb-storage-native/src/free_space.contract.md#failure-decisions-r112) |
| `crates/samueldb-storage-native/src/io.rs` | [Failure decision](../../crates/samueldb-storage-native/src/io.contract.md#failure-decisions-r112) |
| `crates/samueldb-storage-native/src/lib.rs` | [Failure decision](../../crates/samueldb-storage-native/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-native/src/manifest.rs` | [Failure decision](../../crates/samueldb-storage-native/src/manifest.contract.md#failure-decisions-r112) |
| `crates/samueldb-storage-native/src/page.rs` | [Failure decision](../../crates/samueldb-storage-native/src/page.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-native/src/page_id.rs` | [Failure decision](../../crates/samueldb-storage-native/src/page_id.contract.md#failure-decisions-r115) |
| `crates/samueldb-storage-native/src/protected_frame.rs` | [Failure decision](../../crates/samueldb-storage-native/src/protected_frame.contract.md#failure-decisions-r113) |
| `crates/samueldb-storage-native/src/recovery.rs` | [Failure decision](../../crates/samueldb-storage-native/src/recovery.contract.md#failure-decisions-r114) |
| `crates/samueldb-storage-native/src/segment.rs` | [Failure decision](../../crates/samueldb-storage-native/src/segment.contract.md#failure-decisions-r115) |
| `crates/samueldb-stream/src/checkpoint.rs` | [Failure decision](../../crates/samueldb-stream/src/checkpoint.contract.md#failure-decisions-r112) |
| `crates/samueldb-stream/src/delivery.rs` | [Failure decision](../../crates/samueldb-stream/src/delivery.contract.md#failure-decisions-r114) |
| `crates/samueldb-stream/src/lib.rs` | [Failure decision](../../crates/samueldb-stream/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-stream/src/publisher.rs` | [Failure decision](../../crates/samueldb-stream/src/publisher.contract.md#failure-decisions-r115) |
| `crates/samueldb-stream/src/restart_resume.rs` | [Failure decision](../../crates/samueldb-stream/src/restart_resume.contract.md#failure-decisions-r114) |
| `crates/samueldb-stream/src/stream.rs` | [Failure decision](../../crates/samueldb-stream/src/stream.contract.md#failure-decisions-r115) |
| `crates/samueldb-stream/src/subscriber.rs` | [Failure decision](../../crates/samueldb-stream/src/subscriber.contract.md#failure-decisions-r115) |
| `crates/samueldb-sync/src/change.rs` | [Failure decision](../../crates/samueldb-sync/src/change.contract.md#failure-decisions-r116) |
| `crates/samueldb-sync/src/checkpoint.rs` | [Failure decision](../../crates/samueldb-sync/src/checkpoint.contract.md#failure-decisions-r113) |
| `crates/samueldb-sync/src/conflict.rs` | [Failure decision](../../crates/samueldb-sync/src/conflict.contract.md#failure-decisions-r116) |
| `crates/samueldb-sync/src/lib.rs` | [Failure decision](../../crates/samueldb-sync/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-sync/src/offline.rs` | [Failure decision](../../crates/samueldb-sync/src/offline.contract.md#failure-decisions-r115) |
| `crates/samueldb-sync/src/reconciliation.rs` | [Failure decision](../../crates/samueldb-sync/src/reconciliation.contract.md#failure-decisions-r112) |
| `crates/samueldb-sync/src/schema_sync.rs` | [Failure decision](../../crates/samueldb-sync/src/schema_sync.contract.md#failure-decisions-r116) |
| `crates/samueldb-sync/src/synchronizer.rs` | [Failure decision](../../crates/samueldb-sync/src/synchronizer.contract.md#failure-decisions-r114) |
| `crates/samueldb-testkit/src/contract_lint.rs` | [Failure decision](../../crates/samueldb-testkit/src/contract_lint.contract.md#failure-decisions-r113) |
| `crates/samueldb-testkit/src/database.rs` | [Failure decision](../../crates/samueldb-testkit/src/database.contract.md#failure-decisions-r113) |
| `crates/samueldb-testkit/src/fault_injection.rs` | [Failure decision](../../crates/samueldb-testkit/src/fault_injection.contract.md#failure-decisions-r112) |
| `crates/samueldb-testkit/src/fixtures.rs` | [Failure decision](../../crates/samueldb-testkit/src/fixtures.contract.md#failure-decisions-r113) |
| `crates/samueldb-testkit/src/lib.rs` | [Failure decision](../../crates/samueldb-testkit/src/lib.contract.md#failure-decisions-r114) |
| `crates/samueldb-testkit/src/property.rs` | [Failure decision](../../crates/samueldb-testkit/src/property.contract.md#failure-decisions-r114) |
| `crates/samueldb-testkit/src/recovery.rs` | [Failure decision](../../crates/samueldb-testkit/src/recovery.contract.md#failure-decisions-r114) |
| `crates/samueldb-testkit/src/safe_rust_gate.rs` | [Failure decision](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#failure-decisions-r112) |
| `crates/samueldb-testkit/src/storage.rs` | [Failure decision](../../crates/samueldb-testkit/src/storage.contract.md#failure-decisions-r113) |
| `crates/samueldb-testkit/src/transactions.rs` | [Failure decision](../../crates/samueldb-testkit/src/transactions.contract.md#failure-decisions-r113) |
| `crates/samueldb-transaction/src/closed_scope.rs` | [Failure decision](../../crates/samueldb-transaction/src/closed_scope.contract.md#failure-decisions-r114) |
| `crates/samueldb-transaction/src/commit.rs` | [Failure decision](../../crates/samueldb-transaction/src/commit.contract.md#failure-decisions-r112) |
| `crates/samueldb-transaction/src/deadlock.rs` | [Failure decision](../../crates/samueldb-transaction/src/deadlock.contract.md#failure-decisions-r113) |
| `crates/samueldb-transaction/src/durability.rs` | [Failure decision](../../crates/samueldb-transaction/src/durability.contract.md#failure-decisions-r113) |
| `crates/samueldb-transaction/src/isolation.rs` | [Failure decision](../../crates/samueldb-transaction/src/isolation.contract.md#failure-decisions-r114) |
| `crates/samueldb-transaction/src/job_receipts.rs` | [Failure decision](../../crates/samueldb-transaction/src/job_receipts.contract.md#failure-decisions-r114) |
| `crates/samueldb-transaction/src/lib.rs` | [Failure decision](../../crates/samueldb-transaction/src/lib.contract.md#failure-decisions-r116) |
| `crates/samueldb-transaction/src/manager.rs` | [Failure decision](../../crates/samueldb-transaction/src/manager.contract.md#failure-decisions-r112) |
| `crates/samueldb-transaction/src/retry.rs` | [Failure decision](../../crates/samueldb-transaction/src/retry.contract.md#failure-decisions-r112) |
| `crates/samueldb-transaction/src/rollback.rs` | [Failure decision](../../crates/samueldb-transaction/src/rollback.contract.md#failure-decisions-r114) |
| `crates/samueldb-transaction/src/savepoint.rs` | [Failure decision](../../crates/samueldb-transaction/src/savepoint.contract.md#failure-decisions-r113) |
| `crates/samueldb-transaction/src/state.rs` | [Failure decision](../../crates/samueldb-transaction/src/state.contract.md#failure-decisions-r113) |
| `crates/samueldb-transaction/src/transaction.rs` | [Failure decision](../../crates/samueldb-transaction/src/transaction.contract.md#failure-decisions-r114) |
| `crates/samueldb-transaction/src/transaction_id.rs` | [Failure decision](../../crates/samueldb-transaction/src/transaction_id.contract.md#failure-decisions-r114) |
| `crates/samueldb-types/src/array.rs` | [Failure decision](../../crates/samueldb-types/src/array.contract.md#failure-decisions-r115) |
| `crates/samueldb-types/src/composite.rs` | [Failure decision](../../crates/samueldb-types/src/composite.contract.md#failure-decisions-r115) |
| `crates/samueldb-types/src/extension.rs` | [Failure decision](../../crates/samueldb-types/src/extension.contract.md#failure-decisions-r112) |
| `crates/samueldb-types/src/lib.rs` | [Failure decision](../../crates/samueldb-types/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-types/src/map.rs` | [Failure decision](../../crates/samueldb-types/src/map.contract.md#failure-decisions-r114) |
| `crates/samueldb-types/src/optional.rs` | [Failure decision](../../crates/samueldb-types/src/optional.contract.md#failure-decisions-r112) |
| `crates/samueldb-types/src/record.rs` | [Failure decision](../../crates/samueldb-types/src/record.contract.md#failure-decisions-r114) |
| `crates/samueldb-types/src/reference.rs` | [Failure decision](../../crates/samueldb-types/src/reference.contract.md#failure-decisions-r114) |
| `crates/samueldb-types/src/scalar.rs` | [Failure decision](../../crates/samueldb-types/src/scalar.contract.md#failure-decisions-r113) |
| `crates/samueldb-types/src/temporal_context.rs` | [Failure decision](../../crates/samueldb-types/src/temporal_context.contract.md#failure-decisions-r114) |
| `crates/samueldb-types/src/type_descriptor.rs` | [Failure decision](../../crates/samueldb-types/src/type_descriptor.contract.md#failure-decisions-r115) |
| `crates/samueldb-types/src/type_id.rs` | [Failure decision](../../crates/samueldb-types/src/type_id.contract.md#failure-decisions-r114) |
| `crates/samueldb-types/src/type_version.rs` | [Failure decision](../../crates/samueldb-types/src/type_version.contract.md#failure-decisions-r113) |
| `crates/samueldb-types/src/validation.rs` | [Failure decision](../../crates/samueldb-types/src/validation.contract.md#failure-decisions-r113) |
| `crates/samueldb-types/src/value.rs` | [Failure decision](../../crates/samueldb-types/src/value.contract.md#failure-decisions-r113) |
| `crates/samueldb-wal/src/archive.rs` | [Failure decision](../../crates/samueldb-wal/src/archive.contract.md#failure-decisions-r114) |
| `crates/samueldb-wal/src/flush.rs` | [Failure decision](../../crates/samueldb-wal/src/flush.contract.md#failure-decisions-r112) |
| `crates/samueldb-wal/src/lib.rs` | [Failure decision](../../crates/samueldb-wal/src/lib.contract.md#failure-decisions-r115) |
| `crates/samueldb-wal/src/log.rs` | [Failure decision](../../crates/samueldb-wal/src/log.contract.md#failure-decisions-r115) |
| `crates/samueldb-wal/src/reader.rs` | [Failure decision](../../crates/samueldb-wal/src/reader.contract.md#failure-decisions-r113) |
| `crates/samueldb-wal/src/record.rs` | [Failure decision](../../crates/samueldb-wal/src/record.contract.md#failure-decisions-r113) |
| `crates/samueldb-wal/src/sequence.rs` | [Failure decision](../../crates/samueldb-wal/src/sequence.contract.md#failure-decisions-r113) |
| `crates/samueldb-wal/src/validation.rs` | [Failure decision](../../crates/samueldb-wal/src/validation.contract.md#failure-decisions-r113) |
| `crates/samueldb-wal/src/writer.rs` | [Failure decision](../../crates/samueldb-wal/src/writer.contract.md#failure-decisions-r112) |
| `examples/arbitrary_precision/src/main.rs` | [Failure decision](../../examples/arbitrary_precision/src/main.contract.md#failure-decisions-r114) |
| `examples/backup_restore/src/main.rs` | [Failure decision](../../examples/backup_restore/src/main.contract.md#failure-decisions-r114) |
| `examples/distributed/src/main.rs` | [Failure decision](../../examples/distributed/src/main.contract.md#failure-decisions-r114) |
| `examples/document/src/main.rs` | [Failure decision](../../examples/document/src/main.contract.md#failure-decisions-r113) |
| `examples/embedded/src/main.rs` | [Failure decision](../../examples/embedded/src/main.contract.md#failure-decisions-r113) |
| `examples/graph/src/main.rs` | [Failure decision](../../examples/graph/src/main.contract.md#failure-decisions-r114) |
| `examples/relational/src/main.rs` | [Failure decision](../../examples/relational/src/main.contract.md#failure-decisions-r114) |
| `examples/transactions/src/main.rs` | [Failure decision](../../examples/transactions/src/main.contract.md#failure-decisions-r114) |
| `examples/vector/src/main.rs` | [Failure decision](../../examples/vector/src/main.contract.md#failure-decisions-r113) |
| `fuzz/fuzz_targets/encoding_decode.rs` | [Failure decision](../../fuzz/fuzz_targets/encoding_decode.contract.md#failure-decisions-r113) |
| `fuzz/fuzz_targets/numeric_parse.rs` | [Failure decision](../../fuzz/fuzz_targets/numeric_parse.contract.md#failure-decisions-r113) |
| `fuzz/fuzz_targets/protocol_decode.rs` | [Failure decision](../../fuzz/fuzz_targets/protocol_decode.contract.md#failure-decisions-r113) |
| `fuzz/fuzz_targets/query_parse.rs` | [Failure decision](../../fuzz/fuzz_targets/query_parse.contract.md#failure-decisions-r112) |
| `fuzz/fuzz_targets/schema_parse.rs` | [Failure decision](../../fuzz/fuzz_targets/schema_parse.contract.md#failure-decisions-r113) |
| `fuzz/fuzz_targets/wal_replay.rs` | [Failure decision](../../fuzz/fuzz_targets/wal_replay.contract.md#failure-decisions-r112) |
| `sdks/rust/src/lib.rs` | [Failure decision](../../sdks/rust/src/lib.contract.md#failure-decisions-r114) |
| `tests/compatibility/driver_protocol.rs` | [Failure decision](../../tests/compatibility/driver_protocol.contract.md#failure-decisions-r113) |
| `tests/compatibility/extension_versions.rs` | [Failure decision](../../tests/compatibility/extension_versions.contract.md#failure-decisions-r113) |
| `tests/compatibility/opaque_outcome_adapters.rs` | [Failure decision](../../tests/compatibility/opaque_outcome_adapters.contract.md#failure-decisions-r114) |
| `tests/compatibility/protected_bootstrap_metadata.rs` | [Failure decision](../../tests/compatibility/protected_bootstrap_metadata.contract.md#failure-decisions-r113) |
| `tests/compatibility/schema_versions.rs` | [Failure decision](../../tests/compatibility/schema_versions.contract.md#failure-decisions-r113) |
| `tests/compatibility/storage_formats.rs` | [Failure decision](../../tests/compatibility/storage_formats.contract.md#failure-decisions-r114) |
| `tests/compatibility/w1_scoped_sessions.rs` | [Failure decision](../../tests/compatibility/w1_scoped_sessions.contract.md#failure-decisions-r114) |
| `tests/fault/distributed_prepared_recovery.rs` | [Failure decision](../../tests/fault/distributed_prepared_recovery.contract.md#failure-decisions-r114) |
| `tests/fault/live_authorization.rs` | [Failure decision](../../tests/fault/live_authorization.contract.md#failure-decisions-r113) |
| `tests/fault/network_partition.rs` | [Failure decision](../../tests/fault/network_partition.contract.md#failure-decisions-r114) |
| `tests/fault/offline_grant_expiry.rs` | [Failure decision](../../tests/fault/offline_grant_expiry.contract.md#failure-decisions-r113) |
| `tests/fault/offline_reconnect_disposition.rs` | [Failure decision](../../tests/fault/offline_reconnect_disposition.contract.md#failure-decisions-r112) |
| `tests/fault/online_index_cutover.rs` | [Failure decision](../../tests/fault/online_index_cutover.contract.md#failure-decisions-r114) |
| `tests/fault/process_crash.rs` | [Failure decision](../../tests/fault/process_crash.contract.md#failure-decisions-r112) |
| `tests/fault/protected_storage.rs` | [Failure decision](../../tests/fault/protected_storage.contract.md#failure-decisions-r114) |
| `tests/fault/replica_failure.rs` | [Failure decision](../../tests/fault/replica_failure.contract.md#failure-decisions-r113) |
| `tests/fault/serializable_predicate_fences.rs` | [Failure decision](../../tests/fault/serializable_predicate_fences.contract.md#failure-decisions-r113) |
| `tests/fault/storage_failure.rs` | [Failure decision](../../tests/fault/storage_failure.contract.md#failure-decisions-r114) |
| `tests/integration/adaptive_shadow_and_rollback.rs` | [Failure decision](../../tests/integration/adaptive_shadow_and_rollback.contract.md#failure-decisions-r114) |
| `tests/integration/advanced_feature_contracts.rs` | [Failure decision](../../tests/integration/advanced_feature_contracts.contract.md#failure-decisions-r114) |
| `tests/integration/archive_format_parity.rs` | [Failure decision](../../tests/integration/archive_format_parity.contract.md#failure-decisions-r114) |
| `tests/integration/backup_restore.rs` | [Failure decision](../../tests/integration/backup_restore.contract.md#failure-decisions-r112) |
| `tests/integration/composition_profiles.rs` | [Failure decision](../../tests/integration/composition_profiles.contract.md#failure-decisions-r114) |
| `tests/integration/crash_recovery.rs` | [Failure decision](../../tests/integration/crash_recovery.contract.md#failure-decisions-r114) |
| `tests/integration/database_lifecycle.rs` | [Failure decision](../../tests/integration/database_lifecycle.contract.md#failure-decisions-r114) |
| `tests/integration/distributed_consistency.rs` | [Failure decision](../../tests/integration/distributed_consistency.contract.md#failure-decisions-r114) |
| `tests/integration/distributed_faults.rs` | [Failure decision](../../tests/integration/distributed_faults.contract.md#failure-decisions-r115) |
| `tests/integration/document_graph_authority.rs` | [Failure decision](../../tests/integration/document_graph_authority.contract.md#failure-decisions-r115) |
| `tests/integration/exact_intervals_and_units.rs` | [Failure decision](../../tests/integration/exact_intervals_and_units.contract.md#failure-decisions-r115) |
| `tests/integration/exact_units_and_comparison.rs` | [Failure decision](../../tests/integration/exact_units_and_comparison.contract.md#failure-decisions-r115) |
| `tests/integration/external_read_language_profiles.rs` | [Failure decision](../../tests/integration/external_read_language_profiles.contract.md#failure-decisions-r115) |
| `tests/integration/federation.rs` | [Failure decision](../../tests/integration/federation.contract.md#failure-decisions-r115) |
| `tests/integration/forecast_explain_rebuild.rs` | [Failure decision](../../tests/integration/forecast_explain_rebuild.contract.md#failure-decisions-r115) |
| `tests/integration/frontier_and_membership.rs` | [Failure decision](../../tests/integration/frontier_and_membership.contract.md#failure-decisions-r115) |
| `tests/integration/governance_authority.rs` | [Failure decision](../../tests/integration/governance_authority.contract.md#failure-decisions-r115) |
| `tests/integration/hardware_recovery.rs` | [Failure decision](../../tests/integration/hardware_recovery.contract.md#failure-decisions-r115) |
| `tests/integration/idempotency_and_delivery_receipts.rs` | [Failure decision](../../tests/integration/idempotency_and_delivery_receipts.contract.md#failure-decisions-r115) |
| `tests/integration/isolation.rs` | [Failure decision](../../tests/integration/isolation.contract.md#failure-decisions-r115) |
| `tests/integration/kv_cas_and_pinned_range.rs` | [Failure decision](../../tests/integration/kv_cas_and_pinned_range.contract.md#failure-decisions-r115) |
| `tests/integration/media_extraction.rs` | [Failure decision](../../tests/integration/media_extraction.contract.md#failure-decisions-r115) |
| `tests/integration/media_search.rs` | [Failure decision](../../tests/integration/media_search.contract.md#failure-decisions-r115) |
| `tests/integration/model_interoperability.rs` | [Failure decision](../../tests/integration/model_interoperability.contract.md#failure-decisions-r115) |
| `tests/integration/multimodal_assets.rs` | [Failure decision](../../tests/integration/multimodal_assets.contract.md#failure-decisions-r115) |
| `tests/integration/multimodal_qualification.rs` | [Failure decision](../../tests/integration/multimodal_qualification.contract.md#failure-decisions-r115) |
| `tests/integration/numeric_extended_profiles.rs` | [Failure decision](../../tests/integration/numeric_extended_profiles.contract.md#failure-decisions-r115) |
| `tests/integration/numeric_roundtrip.rs` | [Failure decision](../../tests/integration/numeric_roundtrip.contract.md#failure-decisions-r112) |
| `tests/integration/offline_scope_and_merge.rs` | [Failure decision](../../tests/integration/offline_scope_and_merge.contract.md#failure-decisions-r115) |
| `tests/integration/operational_interfaces.rs` | [Failure decision](../../tests/integration/operational_interfaces.contract.md#failure-decisions-r115) |
| `tests/integration/outbox_interchange_and_federation.rs` | [Failure decision](../../tests/integration/outbox_interchange_and_federation.contract.md#failure-decisions-r115) |
| `tests/integration/physical_adaptation.rs` | [Failure decision](../../tests/integration/physical_adaptation.contract.md#failure-decisions-r112) |
| `tests/integration/policy_extension_profiles.rs` | [Failure decision](../../tests/integration/policy_extension_profiles.contract.md#failure-decisions-r115) |
| `tests/integration/portability.rs` | [Failure decision](../../tests/integration/portability.contract.md#failure-decisions-r115) |
| `tests/integration/portable_functions.rs` | [Failure decision](../../tests/integration/portable_functions.contract.md#failure-decisions-r115) |
| `tests/integration/protected_media_and_replica_evidence.rs` | [Failure decision](../../tests/integration/protected_media_and_replica_evidence.contract.md#failure-decisions-r116) |
| `tests/integration/repartitioning_maintenance_and_signals.rs` | [Failure decision](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#failure-decisions-r116) |
| `tests/integration/resource_isolation.rs` | [Failure decision](../../tests/integration/resource_isolation.contract.md#failure-decisions-r116) |
| `tests/integration/rounded_symbolic_and_ad.rs` | [Failure decision](../../tests/integration/rounded_symbolic_and_ad.contract.md#failure-decisions-r116) |
| `tests/integration/scientific_descriptors.rs` | [Failure decision](../../tests/integration/scientific_descriptors.contract.md#failure-decisions-r116) |
| `tests/integration/sdk_compatibility.rs` | [Failure decision](../../tests/integration/sdk_compatibility.contract.md#failure-decisions-r116) |
| `tests/integration/sdl_bounded_procedure.rs` | [Failure decision](../../tests/integration/sdl_bounded_procedure.contract.md#failure-decisions-r116) |
| `tests/integration/sdl_conformance.rs` | [Failure decision](../../tests/integration/sdl_conformance.contract.md#failure-decisions-r116) |
| `tests/integration/sdl_editor_and_migration_profiles.rs` | [Failure decision](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#failure-decisions-r116) |
| `tests/integration/security_isolation.rs` | [Failure decision](../../tests/integration/security_isolation.contract.md#failure-decisions-r116) |
| `tests/integration/sparse_views_and_ocr_exports.rs` | [Failure decision](../../tests/integration/sparse_views_and_ocr_exports.contract.md#failure-decisions-r116) |
| `tests/integration/storage_reorganization_and_repair.rs` | [Failure decision](../../tests/integration/storage_reorganization_and_repair.contract.md#failure-decisions-r116) |
| `tests/integration/subscription_restart.rs` | [Failure decision](../../tests/integration/subscription_restart.contract.md#failure-decisions-r112) |
| `tests/integration/temporal_and_spatial_profiles.rs` | [Failure decision](../../tests/integration/temporal_and_spatial_profiles.contract.md#failure-decisions-r116) |
| `tests/integration/transaction_atomicity.rs` | [Failure decision](../../tests/integration/transaction_atomicity.contract.md#failure-decisions-r116) |
| `tests/integration/transaction_boundaries.rs` | [Failure decision](../../tests/integration/transaction_boundaries.contract.md#failure-decisions-r116) |
| `tests/integration/typed_document_patch.rs` | [Failure decision](../../tests/integration/typed_document_patch.contract.md#failure-decisions-r116) |
| `tests/integration/typed_language_effects.rs` | [Failure decision](../../tests/integration/typed_language_effects.contract.md#failure-decisions-r116) |
| `tests/security/authorization.rs` | [Failure decision](../../tests/security/authorization.contract.md#failure-decisions-r116) |
| `tests/security/defensive_assurance.rs` | [Failure decision](../../tests/security/defensive_assurance.contract.md#failure-decisions-r116) |
| `tests/security/malformed_inputs.rs` | [Failure decision](../../tests/security/malformed_inputs.contract.md#failure-decisions-r116) |
| `tests/security/tenant_isolation.rs` | [Failure decision](../../tests/security/tenant_isolation.contract.md#failure-decisions-r116) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L21: Scoped engine and cluster authority | Review section |
| Ownership | L21: Scoped engine and cluster authority | Review section |
| Does not own | L21: Scoped engine and cluster authority | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L84: Security, operation and delivery | Review section |
| Integration | L17: literal candidate | Review context |
| Concurrency | L126: Ingestion and offline synchronization | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L84: Security, operation and delivery | Review section |
| Errors | L1: SamuelDB · Complete failure-decision register | Review section |
| Recovery | L161: All active file failure decisions | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L5: Decide from evidence | Review section |
| Testing | L5: Decide from evidence | Review section |
| Acceptance criteria | L5: Decide from evidence | Review section |
| Traceability | L1: SamuelDB · Complete failure-decision register | Review section |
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
| Failure/recovery | L162–836, All active file failure decisions; L164: &#124; Planned Rust source &#124; Evidence-based failure decision &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
