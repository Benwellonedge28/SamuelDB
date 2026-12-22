---
document_id: "SDB-DOC-C39FFBD68B51D1EA4A7D"
title: "SamuelDB · Complete dependency and authority register"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/461-r130-complete-dependency-and-authority-register"
contract_level: 3
design_path: "docs/implementation/461-r130-complete-dependency-and-authority-register.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "7d50c7a4f57b508c755e5105d2807d9b52c3a322dddc4bd9408595c8ed75e707"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "89c1c5aa66b574d5ef6c3753ca3607231adeec037b3a29d231b109e819bbac71"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Complete dependency and authority register

**Revision 130 · design only.** The last 102 companions now have documented allowed interface, decision owner, prohibited dependency/authority shortcut and missing-proof behavior. All **669 active planned Rust files** have exactly one such section, in addition to their existing [release conditions](457-r126-complete-release-index-and-dependency-boundaries.md#all-active-file-release-relevance), [source classifications](452-r121-complete-per-file-source-and-profile-register.md#all-active-file-source-classifications), [scenario and sign-off criteria](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links), [build handoffs](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs) and [failure decisions](447-r116-complete-failure-decision-register.md#all-active-file-failure-decisions). The retired in-process C path stays trace only.

## What to check when implementing

1. **Review the actual resolved graph when code exists.** Compare direct production, test, generated and build edges for the selected target and features to the owning crate's planned allowlist and the [layer rules](../architecture/LAYER_BOUNDARIES.md). A scoped data handoff does not approve a manifest dependency. For an unapproved or reverse edge stop that build target; don't hide it behind a helper, feature or generated source.
2. **Keep one owner for each decision.** Qualify the recipient against its real inputs. An archive reader does not promote a store, a catalog/parser does not commit, replication transport does not declare application, and a test harness does not replace an engine owner. Use the existing approved port where available; refuse a missing or incompatible owner rather than create a silent parallel authority.
3. **Release only the supported profile and claim.** First build is native Safe Rust, local volatile G1-V, with no SQL/network/durability implied. Independent D1C, recovery, language, cluster and optional interfaces still need their own evidence. The [master exception dispositions](453-r122-master-dispositions-and-qualified-release-gates.md) classify decisions; they are not deployment authorizations.
4. **Keep future acceptance attached to evidence.** Test the minimum default profile plus exact optional builds, confirm no unapproved dependency or authority bypass, and capture independent negative and positive controls at actual owner boundaries. A manifest sketch, program text, or passing fixture in another profile is not qualifying evidence.

This closes the documentary dependency pass. No manifest or Rust source has been changed, and actual graph checks and runtime remain **NotRun**. P099 master depth and P100 final design acceptance remain open.

## Final 102 additions

### Cluster and coordination
- [`crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-cluster/src/health.rs`](../../crates/samueldb-cluster/src/health.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-cluster/src/lib.rs`](../../crates/samueldb-cluster/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-distributed/src/consensus.rs`](../../crates/samueldb-distributed/src/consensus.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-distributed/src/lib.rs`](../../crates/samueldb-distributed/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-distributed/src/rebalance.rs`](../../crates/samueldb-distributed/src/rebalance.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-distributed/src/routing.rs`](../../crates/samueldb-distributed/src/routing.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-distributed/src/shard.rs`](../../crates/samueldb-distributed/src/shard.contract.md#dependency-and-authority-boundary-r130)

### Replication proof and custody
- [`crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-replication/src/lib.rs`](../../crates/samueldb-replication/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-replication/src/replica.rs`](../../crates/samueldb-replication/src/replica.contract.md#dependency-and-authority-boundary-r130)

### Streaming and offline sync
- [`crates/samueldb-stream/src/lib.rs`](../../crates/samueldb-stream/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-stream/src/stream.rs`](../../crates/samueldb-stream/src/stream.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-sync/src/change.rs`](../../crates/samueldb-sync/src/change.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-sync/src/checkpoint.rs`](../../crates/samueldb-sync/src/checkpoint.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-sync/src/lib.rs`](../../crates/samueldb-sync/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-sync/src/offline.rs`](../../crates/samueldb-sync/src/offline.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#dependency-and-authority-boundary-r130)

### Value and model owner boundaries
- [`crates/samueldb-model/src/media/selector.rs`](../../crates/samueldb-model/src/media/selector.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/model.rs`](../../crates/samueldb-model/src/model.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/model_id.rs`](../../crates/samueldb-model/src/model_id.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/relational/column.rs`](../../crates/samueldb-model/src/relational/column.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/relational/mod.rs`](../../crates/samueldb-model/src/relational/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/relational/table.rs`](../../crates/samueldb-model/src/relational/table.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/relational/view.rs`](../../crates/samueldb-model/src/relational/view.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/scientific/mod.rs`](../../crates/samueldb-model/src/scientific/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/spatial/coordinate.rs`](../../crates/samueldb-model/src/spatial/coordinate.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/spatial/mod.rs`](../../crates/samueldb-model/src/spatial/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/spatial/topology.rs`](../../crates/samueldb-model/src/spatial/topology.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/temporal_relationship.rs`](../../crates/samueldb-model/src/temporal_relationship.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/tensor/mod.rs`](../../crates/samueldb-model/src/tensor/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/timeseries/mod.rs`](../../crates/samueldb-model/src/timeseries/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/timeseries/sample.rs`](../../crates/samueldb-model/src/timeseries/sample.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/vector/mod.rs`](../../crates/samueldb-model/src/vector/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md#dependency-and-authority-boundary-r130)

### Query and schema
- [`crates/samueldb-query/src/language/sql/lexer.rs`](../../crates/samueldb-query/src/language/sql/lexer.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/language/sql/mod.rs`](../../crates/samueldb-query/src/language/sql/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/language/sql/parser.rs`](../../crates/samueldb-query/src/language/sql/parser.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/language/timeseries/mod.rs`](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/language/vector/mod.rs`](../../crates/samueldb-query/src/language/vector/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/optimizer/mod.rs`](../../crates/samueldb-query/src/optimizer/mod.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/optimizer/rules.rs`](../../crates/samueldb-query/src/optimizer/rules.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/parameter.rs`](../../crates/samueldb-query/src/parameter.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/reproducibility.rs`](../../crates/samueldb-query/src/reproducibility.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-query/src/retrieval.rs`](../../crates/samueldb-query/src/retrieval.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-schema/src/lib.rs`](../../crates/samueldb-schema/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#dependency-and-authority-boundary-r130)

### Security, operational and external interfaces
- [`apps/samueldb-admin/src/main.rs`](../../apps/samueldb-admin/src/main.contract.md#dependency-and-authority-boundary-r130)
- [`apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#dependency-and-authority-boundary-r130)
- [`apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#dependency-and-authority-boundary-r130)
- [`apps/samueldb-archive-verify/src/reader.rs`](../../apps/samueldb-archive-verify/src/reader.contract.md#dependency-and-authority-boundary-r130)
- [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/classification.rs`](../../crates/samueldb-security/src/classification.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/encryption.rs`](../../crates/samueldb-security/src/encryption.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/key_registry.rs`](../../crates/samueldb-security/src/key_registry.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/lib.rs`](../../crates/samueldb-security/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/permission.rs`](../../crates/samueldb-security/src/permission.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/policy.rs`](../../crates/samueldb-security/src/policy.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/policy_expression.rs`](../../crates/samueldb-security/src/policy_expression.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/privacy.rs`](../../crates/samueldb-security/src/privacy.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/retention.rs`](../../crates/samueldb-security/src/retention.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-security/src/share_grant.rs`](../../crates/samueldb-security/src/share_grant.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-server/src/connection.rs`](../../crates/samueldb-server/src/connection.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-server/src/lib.rs`](../../crates/samueldb-server/src/lib.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-server/src/server.rs`](../../crates/samueldb-server/src/server.contract.md#dependency-and-authority-boundary-r130)
- [`crates/samueldb-server/src/session.rs`](../../crates/samueldb-server/src/session.contract.md#dependency-and-authority-boundary-r130)
- [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#dependency-and-authority-boundary-r130)

### Test-only authority seams
- [`tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/sdl_conformance.rs`](../../tests/integration/sdl_conformance.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/sdl_editor_and_migration_profiles.rs`](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/security_isolation.rs`](../../tests/integration/security_isolation.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/storage_reorganization_and_repair.rs`](../../tests/integration/storage_reorganization_and_repair.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/subscription_restart.rs`](../../tests/integration/subscription_restart.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/typed_document_patch.rs`](../../tests/integration/typed_document_patch.contract.md#dependency-and-authority-boundary-r130)
- [`tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md#dependency-and-authority-boundary-r130)
- [`tests/security/authorization.rs`](../../tests/security/authorization.contract.md#dependency-and-authority-boundary-r130)
- [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#dependency-and-authority-boundary-r130)
- [`tests/security/malformed_inputs.rs`](../../tests/security/malformed_inputs.contract.md#dependency-and-authority-boundary-r130)
- [`tests/security/tenant_isolation.rs`](../../tests/security/tenant_isolation.contract.md#dependency-and-authority-boundary-r130)

## All active file dependency boundaries

| Planned Rust source | Owning dependency and authority |
|---|---|
| `apps/samueldb-admin/src/main.rs` | [Boundary](../../apps/samueldb-admin/src/main.contract.md#dependency-and-authority-boundary-r130) |
| `apps/samueldb-admin/src/workflow_runner.rs` | [Boundary](../../apps/samueldb-admin/src/workflow_runner.contract.md#dependency-and-authority-boundary-r130) |
| `apps/samueldb-archive-verify/src/main.rs` | [Boundary](../../apps/samueldb-archive-verify/src/main.contract.md#dependency-and-authority-boundary-r130) |
| `apps/samueldb-archive-verify/src/reader.rs` | [Boundary](../../apps/samueldb-archive-verify/src/reader.contract.md#dependency-and-authority-boundary-r130) |
| `apps/samueldb-server/src/main.rs` | [Boundary](../../apps/samueldb-server/src/main.contract.md#dependency-and-authority-boundary-r130) |
| `crates/languages/samueldb-language-api/src/diagnostics.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/frontend.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/frontend.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-language-api/src/lib.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/lib.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/request.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/request.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-language-api/src/surface/expression.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-language-api/src/surface/graph.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/surface/lookup.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/surface/media.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/surface/media_search.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-language-api/src/surface/mod.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/surface/policy.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-language-api/src/surface/spatial.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/surface/subscription.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-language-api/src/surface/temporal.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-language-api/src/surface/tensor_slice.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/surface/time_series.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/surface/vector_search.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-language-api/src/surface/write.rs` | [Boundary](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/ast/mod.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/ast/statement.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/ast/write.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/formatter.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/formatter.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-sdl/src/lexer/mod.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/lexer/scanner.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-sdl/src/lib.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/lib.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/lowering.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/lowering.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-sdl/src/lowering/write.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-sdl/src/parser/document_read.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/parser/expression.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/parser/graph.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/parser/key_lookup.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/parser/media_read.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/parser/media_search.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#dependency-and-authority-boundary-r127) |
| `crates/languages/samueldb-sdl/src/parser/mod.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#dependency-and-authority-boundary-r126) |
| `crates/languages/samueldb-sdl/src/parser/policy.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#dependency-and-authority-boundary-r128) |
| `crates/languages/samueldb-sdl/src/parser/spatial.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#dependency-and-authority-boundary-r128) |
| `crates/languages/samueldb-sdl/src/parser/statement.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#dependency-and-authority-boundary-r128) |
| `crates/languages/samueldb-sdl/src/parser/subscription.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#dependency-and-authority-boundary-r128) |
| `crates/languages/samueldb-sdl/src/parser/temporal.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#dependency-and-authority-boundary-r128) |
| `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#dependency-and-authority-boundary-r128) |
| `crates/languages/samueldb-sdl/src/parser/time_series.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#dependency-and-authority-boundary-r128) |
| `crates/languages/samueldb-sdl/src/parser/vector_search.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#dependency-and-authority-boundary-r128) |
| `crates/languages/samueldb-sdl/src/parser/write.rs` | [Boundary](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-adaptive/src/anomaly.rs` | [Boundary](../../crates/samueldb-adaptive/src/anomaly.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-adaptive/src/cache_advisor.rs` | [Boundary](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-adaptive/src/compression_advisor.rs` | [Boundary](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-adaptive/src/controllers.rs` | [Boundary](../../crates/samueldb-adaptive/src/controllers.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-adaptive/src/index_advisor.rs` | [Boundary](../../crates/samueldb-adaptive/src/index_advisor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-adaptive/src/intelligence.rs` | [Boundary](../../crates/samueldb-adaptive/src/intelligence.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-adaptive/src/lib.rs` | [Boundary](../../crates/samueldb-adaptive/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-adaptive/src/observation.rs` | [Boundary](../../crates/samueldb-adaptive/src/observation.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-adaptive/src/partition_advisor.rs` | [Boundary](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-adaptive/src/policy.rs` | [Boundary](../../crates/samueldb-adaptive/src/policy.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-adaptive/src/prediction.rs` | [Boundary](../../crates/samueldb-adaptive/src/prediction.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-adaptive/src/recommendation.rs` | [Boundary](../../crates/samueldb-adaptive/src/recommendation.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-adaptive/src/rollback.rs` | [Boundary](../../crates/samueldb-adaptive/src/rollback.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-adaptive/src/storage_advisor.rs` | [Boundary](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-adaptive/src/workload.rs` | [Boundary](../../crates/samueldb-adaptive/src/workload.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-archive-format/src/ap1/manifest.rs` | [Boundary](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-archive-format/src/ap1/member.rs` | [Boundary](../../crates/samueldb-archive-format/src/ap1/member.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-archive-format/src/ap1/mod.rs` | [Boundary](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-archive-format/src/ap1/verify/coverage.rs` | [Boundary](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-archive-format/src/ap1/verify/mod.rs` | [Boundary](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-archive-format/src/error.rs` | [Boundary](../../crates/samueldb-archive-format/src/error.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-archive-format/src/lib.rs` | [Boundary](../../crates/samueldb-archive-format/src/lib.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-backup/src/archive.rs` | [Boundary](../../crates/samueldb-backup/src/archive.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-backup/src/backup.rs` | [Boundary](../../crates/samueldb-backup/src/backup.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-backup/src/distributed_cut.rs` | [Boundary](../../crates/samueldb-backup/src/distributed_cut.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-backup/src/incremental.rs` | [Boundary](../../crates/samueldb-backup/src/incremental.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-backup/src/lib.rs` | [Boundary](../../crates/samueldb-backup/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-backup/src/point_in_time.rs` | [Boundary](../../crates/samueldb-backup/src/point_in_time.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-backup/src/protected_cut.rs` | [Boundary](../../crates/samueldb-backup/src/protected_cut.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-backup/src/restore.rs` | [Boundary](../../crates/samueldb-backup/src/restore.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-backup/src/snapshot.rs` | [Boundary](../../crates/samueldb-backup/src/snapshot.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-backup/src/verification.rs` | [Boundary](../../crates/samueldb-backup/src/verification.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-catalog/src/catalog.rs` | [Boundary](../../crates/samueldb-catalog/src/catalog.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-catalog/src/dependency.rs` | [Boundary](../../crates/samueldb-catalog/src/dependency.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-catalog/src/lib.rs` | [Boundary](../../crates/samueldb-catalog/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-catalog/src/metadata.rs` | [Boundary](../../crates/samueldb-catalog/src/metadata.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-catalog/src/namespace.rs` | [Boundary](../../crates/samueldb-catalog/src/namespace.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-catalog/src/object.rs` | [Boundary](../../crates/samueldb-catalog/src/object.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-catalog/src/object_id.rs` | [Boundary](../../crates/samueldb-catalog/src/object_id.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-catalog/src/transaction.rs` | [Boundary](../../crates/samueldb-catalog/src/transaction.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-catalog/src/validation.rs` | [Boundary](../../crates/samueldb-catalog/src/validation.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-catalog/src/version.rs` | [Boundary](../../crates/samueldb-catalog/src/version.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-cdc/src/change_feed.rs` | [Boundary](../../crates/samueldb-cdc/src/change_feed.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-cdc/src/change_record.rs` | [Boundary](../../crates/samueldb-cdc/src/change_record.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-cdc/src/checkpoint_format.rs` | [Boundary](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-cdc/src/cursor.rs` | [Boundary](../../crates/samueldb-cdc/src/cursor.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-cdc/src/durable_checkpoint.rs` | [Boundary](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-cdc/src/lib.rs` | [Boundary](../../crates/samueldb-cdc/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-cdc/src/retention.rs` | [Boundary](../../crates/samueldb-cdc/src/retention.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-checkpoint/src/checkpoint.rs` | [Boundary](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-checkpoint/src/coordinator.rs` | [Boundary](../../crates/samueldb-checkpoint/src/coordinator.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-checkpoint/src/lib.rs` | [Boundary](../../crates/samueldb-checkpoint/src/lib.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-checkpoint/src/metadata.rs` | [Boundary](../../crates/samueldb-checkpoint/src/metadata.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-checkpoint/src/validation.rs` | [Boundary](../../crates/samueldb-checkpoint/src/validation.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-cli/src/commands/backup.rs` | [Boundary](../../crates/samueldb-cli/src/commands/backup.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-cli/src/commands/cluster.rs` | [Boundary](../../crates/samueldb-cli/src/commands/cluster.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-cli/src/commands/database.rs` | [Boundary](../../crates/samueldb-cli/src/commands/database.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | [Boundary](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-cli/src/commands/mod.rs` | [Boundary](../../crates/samueldb-cli/src/commands/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-cli/src/commands/query.rs` | [Boundary](../../crates/samueldb-cli/src/commands/query.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-cli/src/commands/restore.rs` | [Boundary](../../crates/samueldb-cli/src/commands/restore.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-cli/src/commands/schema.rs` | [Boundary](../../crates/samueldb-cli/src/commands/schema.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-cli/src/commands/status.rs` | [Boundary](../../crates/samueldb-cli/src/commands/status.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-cli/src/commands/user.rs` | [Boundary](../../crates/samueldb-cli/src/commands/user.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-cli/src/lib.rs` | [Boundary](../../crates/samueldb-cli/src/lib.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-cli/src/main.rs` | [Boundary](../../crates/samueldb-cli/src/main.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-cli/src/output.rs` | [Boundary](../../crates/samueldb-cli/src/output.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-client/src/client.rs` | [Boundary](../../crates/samueldb-client/src/client.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-client/src/connection.rs` | [Boundary](../../crates/samueldb-client/src/connection.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-client/src/error.rs` | [Boundary](../../crates/samueldb-client/src/error.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-client/src/foreign_source.rs` | [Boundary](../../crates/samueldb-client/src/foreign_source.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-client/src/lib.rs` | [Boundary](../../crates/samueldb-client/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-client/src/pool.rs` | [Boundary](../../crates/samueldb-client/src/pool.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-client/src/transaction.rs` | [Boundary](../../crates/samueldb-client/src/transaction.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-cluster/src/discovery.rs` | [Boundary](../../crates/samueldb-cluster/src/discovery.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-cluster/src/health.rs` | [Boundary](../../crates/samueldb-cluster/src/health.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-cluster/src/lib.rs` | [Boundary](../../crates/samueldb-cluster/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-cluster/src/membership.rs` | [Boundary](../../crates/samueldb-cluster/src/membership.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-cluster/src/node.rs` | [Boundary](../../crates/samueldb-cluster/src/node.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-cluster/src/placement.rs` | [Boundary](../../crates/samueldb-cluster/src/placement.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-cluster/src/rebalancing.rs` | [Boundary](../../crates/samueldb-cluster/src/rebalancing.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-cluster/src/topology.rs` | [Boundary](../../crates/samueldb-cluster/src/topology.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-composition/src/builder.rs` | [Boundary](../../crates/samueldb-composition/src/builder.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-composition/src/lib.rs` | [Boundary](../../crates/samueldb-composition/src/lib.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-composition/src/ports/mod.rs` | [Boundary](../../crates/samueldb-composition/src/ports/mod.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-composition/src/ports/provider_set.rs` | [Boundary](../../crates/samueldb-composition/src/ports/provider_set.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-composition/src/profile/mod.rs` | [Boundary](../../crates/samueldb-composition/src/profile/mod.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-composition/src/profile/negotiation.rs` | [Boundary](../../crates/samueldb-composition/src/profile/negotiation.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-composition/src/readiness.rs` | [Boundary](../../crates/samueldb-composition/src/readiness.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-config/src/config.rs` | [Boundary](../../crates/samueldb-config/src/config.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-config/src/defaults.rs` | [Boundary](../../crates/samueldb-config/src/defaults.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-config/src/lib.rs` | [Boundary](../../crates/samueldb-config/src/lib.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-config/src/loader.rs` | [Boundary](../../crates/samueldb-config/src/loader.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-config/src/reload.rs` | [Boundary](../../crates/samueldb-config/src/reload.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-config/src/validation.rs` | [Boundary](../../crates/samueldb-config/src/validation.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-core/src/capability.rs` | [Boundary](../../crates/samueldb-core/src/capability.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-core/src/context.rs` | [Boundary](../../crates/samueldb-core/src/context.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-core/src/database.rs` | [Boundary](../../crates/samueldb-core/src/database.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-core/src/database_builder.rs` | [Boundary](../../crates/samueldb-core/src/database_builder.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-core/src/database_descriptor.rs` | [Boundary](../../crates/samueldb-core/src/database_descriptor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-core/src/database_id.rs` | [Boundary](../../crates/samueldb-core/src/database_id.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-core/src/identity.rs` | [Boundary](../../crates/samueldb-core/src/identity.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-core/src/lib.rs` | [Boundary](../../crates/samueldb-core/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-core/src/lifecycle.rs` | [Boundary](../../crates/samueldb-core/src/lifecycle.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-core/src/prelude.rs` | [Boundary](../../crates/samueldb-core/src/prelude.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-core/src/version.rs` | [Boundary](../../crates/samueldb-core/src/version.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-distributed/src/consensus.rs` | [Boundary](../../crates/samueldb-distributed/src/consensus.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-distributed/src/coordinator.rs` | [Boundary](../../crates/samueldb-distributed/src/coordinator.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-distributed/src/lib.rs` | [Boundary](../../crates/samueldb-distributed/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-distributed/src/partition.rs` | [Boundary](../../crates/samueldb-distributed/src/partition.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-distributed/src/query.rs` | [Boundary](../../crates/samueldb-distributed/src/query.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-distributed/src/rebalance.rs` | [Boundary](../../crates/samueldb-distributed/src/rebalance.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-distributed/src/recovery.rs` | [Boundary](../../crates/samueldb-distributed/src/recovery.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-distributed/src/routing.rs` | [Boundary](../../crates/samueldb-distributed/src/routing.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-distributed/src/shard.rs` | [Boundary](../../crates/samueldb-distributed/src/shard.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-distributed/src/transaction.rs` | [Boundary](../../crates/samueldb-distributed/src/transaction.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-encoding/src/canonical.rs` | [Boundary](../../crates/samueldb-encoding/src/canonical.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-encoding/src/checksum.rs` | [Boundary](../../crates/samueldb-encoding/src/checksum.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-encoding/src/compatibility.rs` | [Boundary](../../crates/samueldb-encoding/src/compatibility.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-encoding/src/composite_encoding.rs` | [Boundary](../../crates/samueldb-encoding/src/composite_encoding.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-encoding/src/decoder.rs` | [Boundary](../../crates/samueldb-encoding/src/decoder.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-encoding/src/encoder.rs` | [Boundary](../../crates/samueldb-encoding/src/encoder.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-encoding/src/format_version.rs` | [Boundary](../../crates/samueldb-encoding/src/format_version.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-encoding/src/interchange.rs` | [Boundary](../../crates/samueldb-encoding/src/interchange.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-encoding/src/lib.rs` | [Boundary](../../crates/samueldb-encoding/src/lib.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-encoding/src/numeric_encoding.rs` | [Boundary](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-encoding/src/type_encoding.rs` | [Boundary](../../crates/samueldb-encoding/src/type_encoding.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-encoding/src/validation.rs` | [Boundary](../../crates/samueldb-encoding/src/validation.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-error/src/diagnostic.rs` | [Boundary](../../crates/samueldb-error/src/diagnostic.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-error/src/error.rs` | [Boundary](../../crates/samueldb-error/src/error.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-error/src/error_category.rs` | [Boundary](../../crates/samueldb-error/src/error_category.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-error/src/error_code.rs` | [Boundary](../../crates/samueldb-error/src/error_code.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-error/src/error_context.rs` | [Boundary](../../crates/samueldb-error/src/error_context.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-error/src/lib.rs` | [Boundary](../../crates/samueldb-error/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-error/src/result.rs` | [Boundary](../../crates/samueldb-error/src/result.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-extension-api/src/capability.rs` | [Boundary](../../crates/samueldb-extension-api/src/capability.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-extension-api/src/compatibility.rs` | [Boundary](../../crates/samueldb-extension-api/src/compatibility.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-extension-api/src/extension.rs` | [Boundary](../../crates/samueldb-extension-api/src/extension.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-extension-api/src/lib.rs` | [Boundary](../../crates/samueldb-extension-api/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-extension-api/src/lifecycle.rs` | [Boundary](../../crates/samueldb-extension-api/src/lifecycle.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-extension-api/src/manifest.rs` | [Boundary](../../crates/samueldb-extension-api/src/manifest.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-extension-api/src/permission.rs` | [Boundary](../../crates/samueldb-extension-api/src/permission.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-extension-api/src/portable_function.rs` | [Boundary](../../crates/samueldb-extension-api/src/portable_function.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-extension-api/src/pure_eval.rs` | [Boundary](../../crates/samueldb-extension-api/src/pure_eval.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-extension-api/src/pure_validation.rs` | [Boundary](../../crates/samueldb-extension-api/src/pure_validation.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-extension-api/src/version.rs` | [Boundary](../../crates/samueldb-extension-api/src/version.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-governance/src/classification.rs` | [Boundary](../../crates/samueldb-governance/src/classification.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-governance/src/evidence_scope.rs` | [Boundary](../../crates/samueldb-governance/src/evidence_scope.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-governance/src/lib.rs` | [Boundary](../../crates/samueldb-governance/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-governance/src/lineage.rs` | [Boundary](../../crates/samueldb-governance/src/lineage.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-governance/src/private_releases.rs` | [Boundary](../../crates/samueldb-governance/src/private_releases.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-governance/src/provenance.rs` | [Boundary](../../crates/samueldb-governance/src/provenance.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-governance/src/quality.rs` | [Boundary](../../crates/samueldb-governance/src/quality.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-governance/src/residency.rs` | [Boundary](../../crates/samueldb-governance/src/residency.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-governance/src/retention.rs` | [Boundary](../../crates/samueldb-governance/src/retention.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-index-api/src/index.rs` | [Boundary](../../crates/samueldb-index-api/src/index.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-index-api/src/index_descriptor.rs` | [Boundary](../../crates/samueldb-index-api/src/index_descriptor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-index-api/src/index_error.rs` | [Boundary](../../crates/samueldb-index-api/src/index_error.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-index-api/src/index_key.rs` | [Boundary](../../crates/samueldb-index-api/src/index_key.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-index-api/src/index_provider.rs` | [Boundary](../../crates/samueldb-index-api/src/index_provider.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-index-api/src/index_scan.rs` | [Boundary](../../crates/samueldb-index-api/src/index_scan.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-index-api/src/lib.rs` | [Boundary](../../crates/samueldb-index-api/src/lib.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-index-btree/src/lib.rs` | [Boundary](../../crates/samueldb-index-btree/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-index-hash/src/lib.rs` | [Boundary](../../crates/samueldb-index-hash/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-index-inverted/src/lib.rs` | [Boundary](../../crates/samueldb-index-inverted/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-index-spatial/src/lib.rs` | [Boundary](../../crates/samueldb-index-spatial/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-index-vector/src/lib.rs` | [Boundary](../../crates/samueldb-index-vector/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-ingestion/src/bulk.rs` | [Boundary](../../crates/samueldb-ingestion/src/bulk.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-ingestion/src/import.rs` | [Boundary](../../crates/samueldb-ingestion/src/import.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-ingestion/src/lib.rs` | [Boundary](../../crates/samueldb-ingestion/src/lib.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-ingestion/src/media_extract_job.rs` | [Boundary](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-ingestion/src/media_stage.rs` | [Boundary](../../crates/samueldb-ingestion/src/media_stage.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-ingestion/src/pipeline.rs` | [Boundary](../../crates/samueldb-ingestion/src/pipeline.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-ingestion/src/source.rs` | [Boundary](../../crates/samueldb-ingestion/src/source.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-ingestion/src/validation.rs` | [Boundary](../../crates/samueldb-ingestion/src/validation.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-migration/src/branch_merge.rs` | [Boundary](../../crates/samueldb-migration/src/branch_merge.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-migration/src/compatibility.rs` | [Boundary](../../crates/samueldb-migration/src/compatibility.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-migration/src/executor.rs` | [Boundary](../../crates/samueldb-migration/src/executor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-migration/src/lib.rs` | [Boundary](../../crates/samueldb-migration/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-migration/src/mapping_plan.rs` | [Boundary](../../crates/samueldb-migration/src/mapping_plan.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-migration/src/migration.rs` | [Boundary](../../crates/samueldb-migration/src/migration.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-migration/src/planner.rs` | [Boundary](../../crates/samueldb-migration/src/planner.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-migration/src/portable_archive.rs` | [Boundary](../../crates/samueldb-migration/src/portable_archive.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-migration/src/rollback.rs` | [Boundary](../../crates/samueldb-migration/src/rollback.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-migration/src/validator.rs` | [Boundary](../../crates/samueldb-migration/src/validator.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/adapter.rs` | [Boundary](../../crates/samueldb-model/src/adapter.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-model/src/digital_twin.rs` | [Boundary](../../crates/samueldb-model/src/digital_twin.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/document/document.rs` | [Boundary](../../crates/samueldb-model/src/document/document.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/document/mod.rs` | [Boundary](../../crates/samueldb-model/src/document/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/document/path.rs` | [Boundary](../../crates/samueldb-model/src/document/path.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-model/src/document/update.rs` | [Boundary](../../crates/samueldb-model/src/document/update.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/domain_event.rs` | [Boundary](../../crates/samueldb-model/src/domain_event.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-model/src/embedding_space.rs` | [Boundary](../../crates/samueldb-model/src/embedding_space.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/event/event.rs` | [Boundary](../../crates/samueldb-model/src/event/event.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-model/src/event/event_metadata.rs` | [Boundary](../../crates/samueldb-model/src/event/event_metadata.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/event/mod.rs` | [Boundary](../../crates/samueldb-model/src/event/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/graph/edge.rs` | [Boundary](../../crates/samueldb-model/src/graph/edge.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-model/src/graph/mod.rs` | [Boundary](../../crates/samueldb-model/src/graph/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/graph/node.rs` | [Boundary](../../crates/samueldb-model/src/graph/node.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/graph/path.rs` | [Boundary](../../crates/samueldb-model/src/graph/path.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/graph/traversal.rs` | [Boundary](../../crates/samueldb-model/src/graph/traversal.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/interoperability.rs` | [Boundary](../../crates/samueldb-model/src/interoperability.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/key_value/entry.rs` | [Boundary](../../crates/samueldb-model/src/key_value/entry.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/key_value/mod.rs` | [Boundary](../../crates/samueldb-model/src/key_value/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/key_value/namespace.rs` | [Boundary](../../crates/samueldb-model/src/key_value/namespace.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-model/src/lib.rs` | [Boundary](../../crates/samueldb-model/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/media/asset.rs` | [Boundary](../../crates/samueldb-model/src/media/asset.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/media/derivation.rs` | [Boundary](../../crates/samueldb-model/src/media/derivation.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-model/src/media/extraction_result.rs` | [Boundary](../../crates/samueldb-model/src/media/extraction_result.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-model/src/media/mod.rs` | [Boundary](../../crates/samueldb-model/src/media/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/media/review.rs` | [Boundary](../../crates/samueldb-model/src/media/review.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-model/src/media/revision.rs` | [Boundary](../../crates/samueldb-model/src/media/revision.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-model/src/media/selector.rs` | [Boundary](../../crates/samueldb-model/src/media/selector.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/model.rs` | [Boundary](../../crates/samueldb-model/src/model.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/model_descriptor.rs` | [Boundary](../../crates/samueldb-model/src/model_descriptor.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/model_id.rs` | [Boundary](../../crates/samueldb-model/src/model_id.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/relational/column.rs` | [Boundary](../../crates/samueldb-model/src/relational/column.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/relational/constraint.rs` | [Boundary](../../crates/samueldb-model/src/relational/constraint.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/relational/mod.rs` | [Boundary](../../crates/samueldb-model/src/relational/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/relational/row.rs` | [Boundary](../../crates/samueldb-model/src/relational/row.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-model/src/relational/table.rs` | [Boundary](../../crates/samueldb-model/src/relational/table.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/relational/view.rs` | [Boundary](../../crates/samueldb-model/src/relational/view.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/scientific/dataset.rs` | [Boundary](../../crates/samueldb-model/src/scientific/dataset.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-model/src/scientific/measurement.rs` | [Boundary](../../crates/samueldb-model/src/scientific/measurement.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/scientific/mod.rs` | [Boundary](../../crates/samueldb-model/src/scientific/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/scientific/provenance.rs` | [Boundary](../../crates/samueldb-model/src/scientific/provenance.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-model/src/spatial/coordinate.rs` | [Boundary](../../crates/samueldb-model/src/spatial/coordinate.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/spatial/geometry.rs` | [Boundary](../../crates/samueldb-model/src/spatial/geometry.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-model/src/spatial/mod.rs` | [Boundary](../../crates/samueldb-model/src/spatial/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/spatial/topology.rs` | [Boundary](../../crates/samueldb-model/src/spatial/topology.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/spatial_topology.rs` | [Boundary](../../crates/samueldb-model/src/spatial_topology.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-model/src/temporal_relationship.rs` | [Boundary](../../crates/samueldb-model/src/temporal_relationship.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/tensor/dimension.rs` | [Boundary](../../crates/samueldb-model/src/tensor/dimension.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-model/src/tensor/mod.rs` | [Boundary](../../crates/samueldb-model/src/tensor/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/tensor/shape.rs` | [Boundary](../../crates/samueldb-model/src/tensor/shape.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/tensor/sparsity.rs` | [Boundary](../../crates/samueldb-model/src/tensor/sparsity.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/tensor/tensor.rs` | [Boundary](../../crates/samueldb-model/src/tensor/tensor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-model/src/timeseries/mod.rs` | [Boundary](../../crates/samueldb-model/src/timeseries/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/timeseries/sample.rs` | [Boundary](../../crates/samueldb-model/src/timeseries/sample.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/timeseries/timestamp.rs` | [Boundary](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/timeseries/window.rs` | [Boundary](../../crates/samueldb-model/src/timeseries/window.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-model/src/vector/embedding.rs` | [Boundary](../../crates/samueldb-model/src/vector/embedding.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/vector/metric.rs` | [Boundary](../../crates/samueldb-model/src/vector/metric.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-model/src/vector/mod.rs` | [Boundary](../../crates/samueldb-model/src/vector/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-model/src/vector/vector.rs` | [Boundary](../../crates/samueldb-model/src/vector/vector.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-mvcc/src/branch_base.rs` | [Boundary](../../crates/samueldb-mvcc/src/branch_base.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-mvcc/src/conflict.rs` | [Boundary](../../crates/samueldb-mvcc/src/conflict.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-mvcc/src/garbage_collection.rs` | [Boundary](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-mvcc/src/lib.rs` | [Boundary](../../crates/samueldb-mvcc/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-mvcc/src/retention.rs` | [Boundary](../../crates/samueldb-mvcc/src/retention.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-mvcc/src/snapshot.rs` | [Boundary](../../crates/samueldb-mvcc/src/snapshot.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-mvcc/src/vacuum.rs` | [Boundary](../../crates/samueldb-mvcc/src/vacuum.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-mvcc/src/version.rs` | [Boundary](../../crates/samueldb-mvcc/src/version.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-mvcc/src/visibility.rs` | [Boundary](../../crates/samueldb-mvcc/src/visibility.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-numeric/src/arithmetic.rs` | [Boundary](../../crates/samueldb-numeric/src/arithmetic.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-numeric/src/bigdecimal.rs` | [Boundary](../../crates/samueldb-numeric/src/bigdecimal.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-numeric/src/bigfloat.rs` | [Boundary](../../crates/samueldb-numeric/src/bigfloat.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-numeric/src/bigint.rs` | [Boundary](../../crates/samueldb-numeric/src/bigint.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-numeric/src/bigrational.rs` | [Boundary](../../crates/samueldb-numeric/src/bigrational.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-numeric/src/comparison.rs` | [Boundary](../../crates/samueldb-numeric/src/comparison.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-numeric/src/complex.rs` | [Boundary](../../crates/samueldb-numeric/src/complex.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-numeric/src/conversion.rs` | [Boundary](../../crates/samueldb-numeric/src/conversion.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-numeric/src/digit_count.rs` | [Boundary](../../crates/samueldb-numeric/src/digit_count.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-numeric/src/expression.rs` | [Boundary](../../crates/samueldb-numeric/src/expression.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-numeric/src/formatting.rs` | [Boundary](../../crates/samueldb-numeric/src/formatting.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-numeric/src/interval.rs` | [Boundary](../../crates/samueldb-numeric/src/interval.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-numeric/src/lib.rs` | [Boundary](../../crates/samueldb-numeric/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-numeric/src/limb.rs` | [Boundary](../../crates/samueldb-numeric/src/limb.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-numeric/src/measurement_context.rs` | [Boundary](../../crates/samueldb-numeric/src/measurement_context.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-numeric/src/parsing.rs` | [Boundary](../../crates/samueldb-numeric/src/parsing.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-numeric/src/precision.rs` | [Boundary](../../crates/samueldb-numeric/src/precision.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-numeric/src/rounding.rs` | [Boundary](../../crates/samueldb-numeric/src/rounding.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-numeric/src/sign.rs` | [Boundary](../../crates/samueldb-numeric/src/sign.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-numeric/src/symbolic.rs` | [Boundary](../../crates/samueldb-numeric/src/symbolic.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-numeric/src/units.rs` | [Boundary](../../crates/samueldb-numeric/src/units.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-observability/src/diagnostics.rs` | [Boundary](../../crates/samueldb-observability/src/diagnostics.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-observability/src/health.rs` | [Boundary](../../crates/samueldb-observability/src/health.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-observability/src/lib.rs` | [Boundary](../../crates/samueldb-observability/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-observability/src/logging.rs` | [Boundary](../../crates/samueldb-observability/src/logging.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-observability/src/metrics.rs` | [Boundary](../../crates/samueldb-observability/src/metrics.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-observability/src/redaction.rs` | [Boundary](../../crates/samueldb-observability/src/redaction.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-observability/src/tracing.rs` | [Boundary](../../crates/samueldb-observability/src/tracing.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-platform/src/accelerator.rs` | [Boundary](../../crates/samueldb-platform/src/accelerator.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-platform/src/capabilities.rs` | [Boundary](../../crates/samueldb-platform/src/capabilities.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-platform/src/filesystem.rs` | [Boundary](../../crates/samueldb-platform/src/filesystem.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-platform/src/lib.rs` | [Boundary](../../crates/samueldb-platform/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-platform/src/memory.rs` | [Boundary](../../crates/samueldb-platform/src/memory.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-platform/src/memory_provider.rs` | [Boundary](../../crates/samueldb-platform/src/memory_provider.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-platform/src/network.rs` | [Boundary](../../crates/samueldb-platform/src/network.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-platform/src/platform.rs` | [Boundary](../../crates/samueldb-platform/src/platform.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-platform/src/processor.rs` | [Boundary](../../crates/samueldb-platform/src/processor.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-platform/src/provider.rs` | [Boundary](../../crates/samueldb-platform/src/provider.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-protocol/src/codec.rs` | [Boundary](../../crates/samueldb-protocol/src/codec.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-protocol/src/error.rs` | [Boundary](../../crates/samueldb-protocol/src/error.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-protocol/src/framing.rs` | [Boundary](../../crates/samueldb-protocol/src/framing.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-protocol/src/handshake.rs` | [Boundary](../../crates/samueldb-protocol/src/handshake.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-protocol/src/lib.rs` | [Boundary](../../crates/samueldb-protocol/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-protocol/src/message.rs` | [Boundary](../../crates/samueldb-protocol/src/message.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-protocol/src/negotiation.rs` | [Boundary](../../crates/samueldb-protocol/src/negotiation.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-protocol/src/version.rs` | [Boundary](../../crates/samueldb-protocol/src/version.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/cancellation.rs` | [Boundary](../../crates/samueldb-query/src/cancellation.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/aggregation.rs` | [Boundary](../../crates/samueldb-query/src/execution/aggregation.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-query/src/execution/distributed.rs` | [Boundary](../../crates/samueldb-query/src/execution/distributed.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-query/src/execution/document_path.rs` | [Boundary](../../crates/samueldb-query/src/execution/document_path.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/exact_nearest.rs` | [Boundary](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/executor.rs` | [Boundary](../../crates/samueldb-query/src/execution/executor.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-query/src/execution/filter.rs` | [Boundary](../../crates/samueldb-query/src/execution/filter.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-query/src/execution/graph_match.rs` | [Boundary](../../crates/samueldb-query/src/execution/graph_match.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-query/src/execution/historical.rs` | [Boundary](../../crates/samueldb-query/src/execution/historical.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-query/src/execution/incremental_view.rs` | [Boundary](../../crates/samueldb-query/src/execution/incremental_view.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/join.rs` | [Boundary](../../crates/samueldb-query/src/execution/join.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-query/src/execution/media_read.rs` | [Boundary](../../crates/samueldb-query/src/execution/media_read.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-query/src/execution/media_search.rs` | [Boundary](../../crates/samueldb-query/src/execution/media_search.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/mod.rs` | [Boundary](../../crates/samueldb-query/src/execution/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/operator.rs` | [Boundary](../../crates/samueldb-query/src/execution/operator.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/pipeline.rs` | [Boundary](../../crates/samueldb-query/src/execution/pipeline.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-query/src/execution/policy_barrier.rs` | [Boundary](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-query/src/execution/recursive.rs` | [Boundary](../../crates/samueldb-query/src/execution/recursive.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/sort.rs` | [Boundary](../../crates/samueldb-query/src/execution/sort.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-query/src/execution/spatial_filter.rs` | [Boundary](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/spatial_join.rs` | [Boundary](../../crates/samueldb-query/src/execution/spatial_join.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/spill.rs` | [Boundary](../../crates/samueldb-query/src/execution/spill.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-query/src/execution/subscription_filter.rs` | [Boundary](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/execution/tensor_slice.rs` | [Boundary](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-query/src/execution/time_buckets.rs` | [Boundary](../../crates/samueldb-query/src/execution/time_buckets.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/explain.rs` | [Boundary](../../crates/samueldb-query/src/explain.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/expression.rs` | [Boundary](../../crates/samueldb-query/src/expression.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-query/src/federation.rs` | [Boundary](../../crates/samueldb-query/src/federation.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/language/document/mod.rs` | [Boundary](../../crates/samueldb-query/src/language/document/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/language/graph/mod.rs` | [Boundary](../../crates/samueldb-query/src/language/graph/mod.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/language/mod.rs` | [Boundary](../../crates/samueldb-query/src/language/mod.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-query/src/language/sql/ast.rs` | [Boundary](../../crates/samueldb-query/src/language/sql/ast.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-query/src/language/sql/lexer.rs` | [Boundary](../../crates/samueldb-query/src/language/sql/lexer.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/language/sql/mod.rs` | [Boundary](../../crates/samueldb-query/src/language/sql/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/language/sql/parser.rs` | [Boundary](../../crates/samueldb-query/src/language/sql/parser.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/language/sql/validation.rs` | [Boundary](../../crates/samueldb-query/src/language/sql/validation.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/language/timeseries/mod.rs` | [Boundary](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/language/vector/mod.rs` | [Boundary](../../crates/samueldb-query/src/language/vector/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/lib.rs` | [Boundary](../../crates/samueldb-query/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/logical_plan.rs` | [Boundary](../../crates/samueldb-query/src/logical_plan.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-query/src/optimizer/cost.rs` | [Boundary](../../crates/samueldb-query/src/optimizer/cost.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-query/src/optimizer/mod.rs` | [Boundary](../../crates/samueldb-query/src/optimizer/mod.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/optimizer/plan_selection.rs` | [Boundary](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-query/src/optimizer/rules.rs` | [Boundary](../../crates/samueldb-query/src/optimizer/rules.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/optimizer/statistics.rs` | [Boundary](../../crates/samueldb-query/src/optimizer/statistics.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/parameter.rs` | [Boundary](../../crates/samueldb-query/src/parameter.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/physical_plan.rs` | [Boundary](../../crates/samueldb-query/src/physical_plan.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-query/src/profile.rs` | [Boundary](../../crates/samueldb-query/src/profile.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-query/src/reproducibility.rs` | [Boundary](../../crates/samueldb-query/src/reproducibility.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/retrieval.rs` | [Boundary](../../crates/samueldb-query/src/retrieval.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-query/src/statement.rs` | [Boundary](../../crates/samueldb-query/src/statement.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-query/src/validation.rs` | [Boundary](../../crates/samueldb-query/src/validation.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-recovery/src/analysis.rs` | [Boundary](../../crates/samueldb-recovery/src/analysis.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-recovery/src/lib.rs` | [Boundary](../../crates/samueldb-recovery/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-recovery/src/protected_authority.rs` | [Boundary](../../crates/samueldb-recovery/src/protected_authority.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-recovery/src/recovery_state.rs` | [Boundary](../../crates/samueldb-recovery/src/recovery_state.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-recovery/src/redo.rs` | [Boundary](../../crates/samueldb-recovery/src/redo.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-recovery/src/replay.rs` | [Boundary](../../crates/samueldb-recovery/src/replay.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-recovery/src/scrub.rs` | [Boundary](../../crates/samueldb-recovery/src/scrub.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-recovery/src/undo.rs` | [Boundary](../../crates/samueldb-recovery/src/undo.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-recovery/src/validation.rs` | [Boundary](../../crates/samueldb-recovery/src/validation.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-registry/src/compatibility.rs` | [Boundary](../../crates/samueldb-registry/src/compatibility.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-registry/src/descriptor.rs` | [Boundary](../../crates/samueldb-registry/src/descriptor.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-registry/src/discovery.rs` | [Boundary](../../crates/samueldb-registry/src/discovery.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-registry/src/lib.rs` | [Boundary](../../crates/samueldb-registry/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-registry/src/negotiation.rs` | [Boundary](../../crates/samueldb-registry/src/negotiation.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-registry/src/provider.rs` | [Boundary](../../crates/samueldb-registry/src/provider.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-registry/src/registration.rs` | [Boundary](../../crates/samueldb-registry/src/registration.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-registry/src/registry.rs` | [Boundary](../../crates/samueldb-registry/src/registry.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-replication/src/acknowledgement.rs` | [Boundary](../../crates/samueldb-replication/src/acknowledgement.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-replication/src/apply.rs` | [Boundary](../../crates/samueldb-replication/src/apply.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-replication/src/lag.rs` | [Boundary](../../crates/samueldb-replication/src/lag.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-replication/src/lib.rs` | [Boundary](../../crates/samueldb-replication/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-replication/src/repair.rs` | [Boundary](../../crates/samueldb-replication/src/repair.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-replication/src/replica.rs` | [Boundary](../../crates/samueldb-replication/src/replica.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-replication/src/stream.rs` | [Boundary](../../crates/samueldb-replication/src/stream.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-replication/src/verification.rs` | [Boundary](../../crates/samueldb-replication/src/verification.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-resource/src/accounting.rs` | [Boundary](../../crates/samueldb-resource/src/accounting.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-resource/src/admission.rs` | [Boundary](../../crates/samueldb-resource/src/admission.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-resource/src/backpressure.rs` | [Boundary](../../crates/samueldb-resource/src/backpressure.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-resource/src/budget.rs` | [Boundary](../../crates/samueldb-resource/src/budget.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-resource/src/estimate.rs` | [Boundary](../../crates/samueldb-resource/src/estimate.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-resource/src/lib.rs` | [Boundary](../../crates/samueldb-resource/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-resource/src/priority.rs` | [Boundary](../../crates/samueldb-resource/src/priority.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-resource/src/reservation.rs` | [Boundary](../../crates/samueldb-resource/src/reservation.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-resource/src/usage.rs` | [Boundary](../../crates/samueldb-resource/src/usage.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-schema/src/compatibility.rs` | [Boundary](../../crates/samueldb-schema/src/compatibility.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-schema/src/constraint.rs` | [Boundary](../../crates/samueldb-schema/src/constraint.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-schema/src/evolution.rs` | [Boundary](../../crates/samueldb-schema/src/evolution.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-schema/src/field.rs` | [Boundary](../../crates/samueldb-schema/src/field.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-schema/src/lib.rs` | [Boundary](../../crates/samueldb-schema/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-schema/src/migration.rs` | [Boundary](../../crates/samueldb-schema/src/migration.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-schema/src/schema.rs` | [Boundary](../../crates/samueldb-schema/src/schema.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-schema/src/schema_id.rs` | [Boundary](../../crates/samueldb-schema/src/schema_id.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-schema/src/schema_version.rs` | [Boundary](../../crates/samueldb-schema/src/schema_version.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-schema/src/validation.rs` | [Boundary](../../crates/samueldb-schema/src/validation.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/audit.rs` | [Boundary](../../crates/samueldb-security/src/audit.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-security/src/authorization.rs` | [Boundary](../../crates/samueldb-security/src/authorization.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-security/src/classification.rs` | [Boundary](../../crates/samueldb-security/src/classification.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/encryption.rs` | [Boundary](../../crates/samueldb-security/src/encryption.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/key_management.rs` | [Boundary](../../crates/samueldb-security/src/key_management.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-security/src/key_registry.rs` | [Boundary](../../crates/samueldb-security/src/key_registry.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/lib.rs` | [Boundary](../../crates/samueldb-security/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/masking.rs` | [Boundary](../../crates/samueldb-security/src/masking.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/permission.rs` | [Boundary](../../crates/samueldb-security/src/permission.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/policy.rs` | [Boundary](../../crates/samueldb-security/src/policy.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/policy_admin.rs` | [Boundary](../../crates/samueldb-security/src/policy_admin.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/policy_expression.rs` | [Boundary](../../crates/samueldb-security/src/policy_expression.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/policy_fence.rs` | [Boundary](../../crates/samueldb-security/src/policy_fence.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-security/src/principal.rs` | [Boundary](../../crates/samueldb-security/src/principal.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-security/src/privacy.rs` | [Boundary](../../crates/samueldb-security/src/privacy.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/retention.rs` | [Boundary](../../crates/samueldb-security/src/retention.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-security/src/share_grant.rs` | [Boundary](../../crates/samueldb-security/src/share_grant.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-server/src/admission.rs` | [Boundary](../../crates/samueldb-server/src/admission.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-server/src/connection.rs` | [Boundary](../../crates/samueldb-server/src/connection.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-server/src/lib.rs` | [Boundary](../../crates/samueldb-server/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-server/src/listener.rs` | [Boundary](../../crates/samueldb-server/src/listener.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-server/src/request.rs` | [Boundary](../../crates/samueldb-server/src/request.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-server/src/server.rs` | [Boundary](../../crates/samueldb-server/src/server.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-server/src/session.rs` | [Boundary](../../crates/samueldb-server/src/session.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-server/src/session_manager.rs` | [Boundary](../../crates/samueldb-server/src/session_manager.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-server/src/shutdown.rs` | [Boundary](../../crates/samueldb-server/src/shutdown.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-api/src/batch.rs` | [Boundary](../../crates/samueldb-storage-api/src/batch.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-api/src/capability.rs` | [Boundary](../../crates/samueldb-storage-api/src/capability.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-api/src/config.rs` | [Boundary](../../crates/samueldb-storage-api/src/config.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-api/src/engine.rs` | [Boundary](../../crates/samueldb-storage-api/src/engine.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-api/src/error.rs` | [Boundary](../../crates/samueldb-storage-api/src/error.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-api/src/instance.rs` | [Boundary](../../crates/samueldb-storage-api/src/instance.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-api/src/iterator.rs` | [Boundary](../../crates/samueldb-storage-api/src/iterator.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-api/src/lib.rs` | [Boundary](../../crates/samueldb-storage-api/src/lib.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-api/src/media_profile.rs` | [Boundary](../../crates/samueldb-storage-api/src/media_profile.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-api/src/transaction.rs` | [Boundary](../../crates/samueldb-storage-api/src/transaction.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-storage-btree/src/cursor.rs` | [Boundary](../../crates/samueldb-storage-btree/src/cursor.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-btree/src/engine.rs` | [Boundary](../../crates/samueldb-storage-btree/src/engine.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-btree/src/lib.rs` | [Boundary](../../crates/samueldb-storage-btree/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-btree/src/node.rs` | [Boundary](../../crates/samueldb-storage-btree/src/node.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-btree/src/page.rs` | [Boundary](../../crates/samueldb-storage-btree/src/page.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-btree/src/tree.rs` | [Boundary](../../crates/samueldb-storage-btree/src/tree.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-storage-columnar/src/chunk.rs` | [Boundary](../../crates/samueldb-storage-columnar/src/chunk.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-columnar/src/column.rs` | [Boundary](../../crates/samueldb-storage-columnar/src/column.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-columnar/src/encoding.rs` | [Boundary](../../crates/samueldb-storage-columnar/src/encoding.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-columnar/src/engine.rs` | [Boundary](../../crates/samueldb-storage-columnar/src/engine.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-storage-columnar/src/lib.rs` | [Boundary](../../crates/samueldb-storage-columnar/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-columnar/src/segment.rs` | [Boundary](../../crates/samueldb-storage-columnar/src/segment.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-lsm/src/bloom.rs` | [Boundary](../../crates/samueldb-storage-lsm/src/bloom.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-lsm/src/compaction.rs` | [Boundary](../../crates/samueldb-storage-lsm/src/compaction.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-storage-lsm/src/engine.rs` | [Boundary](../../crates/samueldb-storage-lsm/src/engine.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-lsm/src/lib.rs` | [Boundary](../../crates/samueldb-storage-lsm/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-lsm/src/manifest.rs` | [Boundary](../../crates/samueldb-storage-lsm/src/manifest.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-lsm/src/memtable.rs` | [Boundary](../../crates/samueldb-storage-lsm/src/memtable.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-lsm/src/run.rs` | [Boundary](../../crates/samueldb-storage-lsm/src/run.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-memory/src/engine.rs` | [Boundary](../../crates/samueldb-storage-memory/src/engine.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-memory/src/lib.rs` | [Boundary](../../crates/samueldb-storage-memory/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-memory/src/snapshot.rs` | [Boundary](../../crates/samueldb-storage-memory/src/snapshot.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-memory/src/store.rs` | [Boundary](../../crates/samueldb-storage-memory/src/store.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-storage-native/src/allocator.rs` | [Boundary](../../crates/samueldb-storage-native/src/allocator.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-native/src/checksum.rs` | [Boundary](../../crates/samueldb-storage-native/src/checksum.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-native/src/file.rs` | [Boundary](../../crates/samueldb-storage-native/src/file.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-native/src/free_space.rs` | [Boundary](../../crates/samueldb-storage-native/src/free_space.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-native/src/io.rs` | [Boundary](../../crates/samueldb-storage-native/src/io.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-native/src/lib.rs` | [Boundary](../../crates/samueldb-storage-native/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-native/src/manifest.rs` | [Boundary](../../crates/samueldb-storage-native/src/manifest.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-storage-native/src/page.rs` | [Boundary](../../crates/samueldb-storage-native/src/page.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-native/src/page_id.rs` | [Boundary](../../crates/samueldb-storage-native/src/page_id.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-storage-native/src/protected_frame.rs` | [Boundary](../../crates/samueldb-storage-native/src/protected_frame.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-storage-native/src/recovery.rs` | [Boundary](../../crates/samueldb-storage-native/src/recovery.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-storage-native/src/segment.rs` | [Boundary](../../crates/samueldb-storage-native/src/segment.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-stream/src/checkpoint.rs` | [Boundary](../../crates/samueldb-stream/src/checkpoint.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-stream/src/delivery.rs` | [Boundary](../../crates/samueldb-stream/src/delivery.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-stream/src/lib.rs` | [Boundary](../../crates/samueldb-stream/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-stream/src/publisher.rs` | [Boundary](../../crates/samueldb-stream/src/publisher.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-stream/src/restart_resume.rs` | [Boundary](../../crates/samueldb-stream/src/restart_resume.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-stream/src/stream.rs` | [Boundary](../../crates/samueldb-stream/src/stream.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-stream/src/subscriber.rs` | [Boundary](../../crates/samueldb-stream/src/subscriber.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-sync/src/change.rs` | [Boundary](../../crates/samueldb-sync/src/change.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-sync/src/checkpoint.rs` | [Boundary](../../crates/samueldb-sync/src/checkpoint.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-sync/src/conflict.rs` | [Boundary](../../crates/samueldb-sync/src/conflict.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-sync/src/lib.rs` | [Boundary](../../crates/samueldb-sync/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-sync/src/offline.rs` | [Boundary](../../crates/samueldb-sync/src/offline.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-sync/src/reconciliation.rs` | [Boundary](../../crates/samueldb-sync/src/reconciliation.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-sync/src/schema_sync.rs` | [Boundary](../../crates/samueldb-sync/src/schema_sync.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-sync/src/synchronizer.rs` | [Boundary](../../crates/samueldb-sync/src/synchronizer.contract.md#dependency-and-authority-boundary-r130) |
| `crates/samueldb-testkit/src/contract_lint.rs` | [Boundary](../../crates/samueldb-testkit/src/contract_lint.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-testkit/src/database.rs` | [Boundary](../../crates/samueldb-testkit/src/database.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-testkit/src/fault_injection.rs` | [Boundary](../../crates/samueldb-testkit/src/fault_injection.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-testkit/src/fixtures.rs` | [Boundary](../../crates/samueldb-testkit/src/fixtures.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-testkit/src/lib.rs` | [Boundary](../../crates/samueldb-testkit/src/lib.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-testkit/src/property.rs` | [Boundary](../../crates/samueldb-testkit/src/property.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-testkit/src/recovery.rs` | [Boundary](../../crates/samueldb-testkit/src/recovery.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-testkit/src/safe_rust_gate.rs` | [Boundary](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-testkit/src/storage.rs` | [Boundary](../../crates/samueldb-testkit/src/storage.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-testkit/src/transactions.rs` | [Boundary](../../crates/samueldb-testkit/src/transactions.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-transaction/src/closed_scope.rs` | [Boundary](../../crates/samueldb-transaction/src/closed_scope.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/commit.rs` | [Boundary](../../crates/samueldb-transaction/src/commit.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-transaction/src/deadlock.rs` | [Boundary](../../crates/samueldb-transaction/src/deadlock.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/durability.rs` | [Boundary](../../crates/samueldb-transaction/src/durability.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-transaction/src/isolation.rs` | [Boundary](../../crates/samueldb-transaction/src/isolation.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/job_receipts.rs` | [Boundary](../../crates/samueldb-transaction/src/job_receipts.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/lib.rs` | [Boundary](../../crates/samueldb-transaction/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/manager.rs` | [Boundary](../../crates/samueldb-transaction/src/manager.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/retry.rs` | [Boundary](../../crates/samueldb-transaction/src/retry.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-transaction/src/rollback.rs` | [Boundary](../../crates/samueldb-transaction/src/rollback.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/savepoint.rs` | [Boundary](../../crates/samueldb-transaction/src/savepoint.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/state.rs` | [Boundary](../../crates/samueldb-transaction/src/state.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/transaction.rs` | [Boundary](../../crates/samueldb-transaction/src/transaction.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-transaction/src/transaction_id.rs` | [Boundary](../../crates/samueldb-transaction/src/transaction_id.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-types/src/array.rs` | [Boundary](../../crates/samueldb-types/src/array.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-types/src/composite.rs` | [Boundary](../../crates/samueldb-types/src/composite.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-types/src/extension.rs` | [Boundary](../../crates/samueldb-types/src/extension.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-types/src/lib.rs` | [Boundary](../../crates/samueldb-types/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-types/src/map.rs` | [Boundary](../../crates/samueldb-types/src/map.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-types/src/optional.rs` | [Boundary](../../crates/samueldb-types/src/optional.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-types/src/record.rs` | [Boundary](../../crates/samueldb-types/src/record.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-types/src/reference.rs` | [Boundary](../../crates/samueldb-types/src/reference.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-types/src/scalar.rs` | [Boundary](../../crates/samueldb-types/src/scalar.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-types/src/temporal_context.rs` | [Boundary](../../crates/samueldb-types/src/temporal_context.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-types/src/type_descriptor.rs` | [Boundary](../../crates/samueldb-types/src/type_descriptor.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-types/src/type_id.rs` | [Boundary](../../crates/samueldb-types/src/type_id.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-types/src/type_version.rs` | [Boundary](../../crates/samueldb-types/src/type_version.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-types/src/validation.rs` | [Boundary](../../crates/samueldb-types/src/validation.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-types/src/value.rs` | [Boundary](../../crates/samueldb-types/src/value.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-wal/src/archive.rs` | [Boundary](../../crates/samueldb-wal/src/archive.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-wal/src/flush.rs` | [Boundary](../../crates/samueldb-wal/src/flush.contract.md#dependency-and-authority-boundary-r126) |
| `crates/samueldb-wal/src/lib.rs` | [Boundary](../../crates/samueldb-wal/src/lib.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-wal/src/log.rs` | [Boundary](../../crates/samueldb-wal/src/log.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-wal/src/reader.rs` | [Boundary](../../crates/samueldb-wal/src/reader.contract.md#dependency-and-authority-boundary-r128) |
| `crates/samueldb-wal/src/record.rs` | [Boundary](../../crates/samueldb-wal/src/record.contract.md#dependency-and-authority-boundary-r127) |
| `crates/samueldb-wal/src/sequence.rs` | [Boundary](../../crates/samueldb-wal/src/sequence.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-wal/src/validation.rs` | [Boundary](../../crates/samueldb-wal/src/validation.contract.md#dependency-and-authority-boundary-r129) |
| `crates/samueldb-wal/src/writer.rs` | [Boundary](../../crates/samueldb-wal/src/writer.contract.md#dependency-and-authority-boundary-r128) |
| `examples/arbitrary_precision/src/main.rs` | [Boundary](../../examples/arbitrary_precision/src/main.contract.md#dependency-and-authority-boundary-r128) |
| `examples/backup_restore/src/main.rs` | [Boundary](../../examples/backup_restore/src/main.contract.md#dependency-and-authority-boundary-r127) |
| `examples/distributed/src/main.rs` | [Boundary](../../examples/distributed/src/main.contract.md#dependency-and-authority-boundary-r128) |
| `examples/document/src/main.rs` | [Boundary](../../examples/document/src/main.contract.md#dependency-and-authority-boundary-r127) |
| `examples/embedded/src/main.rs` | [Boundary](../../examples/embedded/src/main.contract.md#dependency-and-authority-boundary-r128) |
| `examples/graph/src/main.rs` | [Boundary](../../examples/graph/src/main.contract.md#dependency-and-authority-boundary-r127) |
| `examples/relational/src/main.rs` | [Boundary](../../examples/relational/src/main.contract.md#dependency-and-authority-boundary-r126) |
| `examples/transactions/src/main.rs` | [Boundary](../../examples/transactions/src/main.contract.md#dependency-and-authority-boundary-r127) |
| `examples/vector/src/main.rs` | [Boundary](../../examples/vector/src/main.contract.md#dependency-and-authority-boundary-r128) |
| `fuzz/fuzz_targets/encoding_decode.rs` | [Boundary](../../fuzz/fuzz_targets/encoding_decode.contract.md#dependency-and-authority-boundary-r127) |
| `fuzz/fuzz_targets/numeric_parse.rs` | [Boundary](../../fuzz/fuzz_targets/numeric_parse.contract.md#dependency-and-authority-boundary-r128) |
| `fuzz/fuzz_targets/protocol_decode.rs` | [Boundary](../../fuzz/fuzz_targets/protocol_decode.contract.md#dependency-and-authority-boundary-r126) |
| `fuzz/fuzz_targets/query_parse.rs` | [Boundary](../../fuzz/fuzz_targets/query_parse.contract.md#dependency-and-authority-boundary-r127) |
| `fuzz/fuzz_targets/schema_parse.rs` | [Boundary](../../fuzz/fuzz_targets/schema_parse.contract.md#dependency-and-authority-boundary-r127) |
| `fuzz/fuzz_targets/wal_replay.rs` | [Boundary](../../fuzz/fuzz_targets/wal_replay.contract.md#dependency-and-authority-boundary-r127) |
| `sdks/rust/src/lib.rs` | [Boundary](../../sdks/rust/src/lib.contract.md#dependency-and-authority-boundary-r130) |
| `tests/compatibility/driver_protocol.rs` | [Boundary](../../tests/compatibility/driver_protocol.contract.md#dependency-and-authority-boundary-r126) |
| `tests/compatibility/extension_versions.rs` | [Boundary](../../tests/compatibility/extension_versions.contract.md#dependency-and-authority-boundary-r127) |
| `tests/compatibility/opaque_outcome_adapters.rs` | [Boundary](../../tests/compatibility/opaque_outcome_adapters.contract.md#dependency-and-authority-boundary-r127) |
| `tests/compatibility/protected_bootstrap_metadata.rs` | [Boundary](../../tests/compatibility/protected_bootstrap_metadata.contract.md#dependency-and-authority-boundary-r127) |
| `tests/compatibility/schema_versions.rs` | [Boundary](../../tests/compatibility/schema_versions.contract.md#dependency-and-authority-boundary-r127) |
| `tests/compatibility/storage_formats.rs` | [Boundary](../../tests/compatibility/storage_formats.contract.md#dependency-and-authority-boundary-r128) |
| `tests/compatibility/w1_scoped_sessions.rs` | [Boundary](../../tests/compatibility/w1_scoped_sessions.contract.md#dependency-and-authority-boundary-r128) |
| `tests/fault/distributed_prepared_recovery.rs` | [Boundary](../../tests/fault/distributed_prepared_recovery.contract.md#dependency-and-authority-boundary-r128) |
| `tests/fault/live_authorization.rs` | [Boundary](../../tests/fault/live_authorization.contract.md#dependency-and-authority-boundary-r128) |
| `tests/fault/network_partition.rs` | [Boundary](../../tests/fault/network_partition.contract.md#dependency-and-authority-boundary-r128) |
| `tests/fault/offline_grant_expiry.rs` | [Boundary](../../tests/fault/offline_grant_expiry.contract.md#dependency-and-authority-boundary-r128) |
| `tests/fault/offline_reconnect_disposition.rs` | [Boundary](../../tests/fault/offline_reconnect_disposition.contract.md#dependency-and-authority-boundary-r127) |
| `tests/fault/online_index_cutover.rs` | [Boundary](../../tests/fault/online_index_cutover.contract.md#dependency-and-authority-boundary-r126) |
| `tests/fault/process_crash.rs` | [Boundary](../../tests/fault/process_crash.contract.md#dependency-and-authority-boundary-r128) |
| `tests/fault/protected_storage.rs` | [Boundary](../../tests/fault/protected_storage.contract.md#dependency-and-authority-boundary-r127) |
| `tests/fault/replica_failure.rs` | [Boundary](../../tests/fault/replica_failure.contract.md#dependency-and-authority-boundary-r127) |
| `tests/fault/serializable_predicate_fences.rs` | [Boundary](../../tests/fault/serializable_predicate_fences.contract.md#dependency-and-authority-boundary-r128) |
| `tests/fault/storage_failure.rs` | [Boundary](../../tests/fault/storage_failure.contract.md#dependency-and-authority-boundary-r127) |
| `tests/integration/adaptive_shadow_and_rollback.rs` | [Boundary](../../tests/integration/adaptive_shadow_and_rollback.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/advanced_feature_contracts.rs` | [Boundary](../../tests/integration/advanced_feature_contracts.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/archive_format_parity.rs` | [Boundary](../../tests/integration/archive_format_parity.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/backup_restore.rs` | [Boundary](../../tests/integration/backup_restore.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/composition_profiles.rs` | [Boundary](../../tests/integration/composition_profiles.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/crash_recovery.rs` | [Boundary](../../tests/integration/crash_recovery.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/database_lifecycle.rs` | [Boundary](../../tests/integration/database_lifecycle.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/distributed_consistency.rs` | [Boundary](../../tests/integration/distributed_consistency.contract.md#dependency-and-authority-boundary-r126) |
| `tests/integration/distributed_faults.rs` | [Boundary](../../tests/integration/distributed_faults.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/document_graph_authority.rs` | [Boundary](../../tests/integration/document_graph_authority.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/exact_intervals_and_units.rs` | [Boundary](../../tests/integration/exact_intervals_and_units.contract.md#dependency-and-authority-boundary-r128) |
| `tests/integration/exact_units_and_comparison.rs` | [Boundary](../../tests/integration/exact_units_and_comparison.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/external_read_language_profiles.rs` | [Boundary](../../tests/integration/external_read_language_profiles.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/federation.rs` | [Boundary](../../tests/integration/federation.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/forecast_explain_rebuild.rs` | [Boundary](../../tests/integration/forecast_explain_rebuild.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/frontier_and_membership.rs` | [Boundary](../../tests/integration/frontier_and_membership.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/governance_authority.rs` | [Boundary](../../tests/integration/governance_authority.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/hardware_recovery.rs` | [Boundary](../../tests/integration/hardware_recovery.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/idempotency_and_delivery_receipts.rs` | [Boundary](../../tests/integration/idempotency_and_delivery_receipts.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/isolation.rs` | [Boundary](../../tests/integration/isolation.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/kv_cas_and_pinned_range.rs` | [Boundary](../../tests/integration/kv_cas_and_pinned_range.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/media_extraction.rs` | [Boundary](../../tests/integration/media_extraction.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/media_search.rs` | [Boundary](../../tests/integration/media_search.contract.md#dependency-and-authority-boundary-r126) |
| `tests/integration/model_interoperability.rs` | [Boundary](../../tests/integration/model_interoperability.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/multimodal_assets.rs` | [Boundary](../../tests/integration/multimodal_assets.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/multimodal_qualification.rs` | [Boundary](../../tests/integration/multimodal_qualification.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/numeric_extended_profiles.rs` | [Boundary](../../tests/integration/numeric_extended_profiles.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/numeric_roundtrip.rs` | [Boundary](../../tests/integration/numeric_roundtrip.contract.md#dependency-and-authority-boundary-r126) |
| `tests/integration/offline_scope_and_merge.rs` | [Boundary](../../tests/integration/offline_scope_and_merge.contract.md#dependency-and-authority-boundary-r126) |
| `tests/integration/operational_interfaces.rs` | [Boundary](../../tests/integration/operational_interfaces.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/outbox_interchange_and_federation.rs` | [Boundary](../../tests/integration/outbox_interchange_and_federation.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/physical_adaptation.rs` | [Boundary](../../tests/integration/physical_adaptation.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/policy_extension_profiles.rs` | [Boundary](../../tests/integration/policy_extension_profiles.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/portability.rs` | [Boundary](../../tests/integration/portability.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/portable_functions.rs` | [Boundary](../../tests/integration/portable_functions.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/protected_media_and_replica_evidence.rs` | [Boundary](../../tests/integration/protected_media_and_replica_evidence.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/repartitioning_maintenance_and_signals.rs` | [Boundary](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/resource_isolation.rs` | [Boundary](../../tests/integration/resource_isolation.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/rounded_symbolic_and_ad.rs` | [Boundary](../../tests/integration/rounded_symbolic_and_ad.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/scientific_descriptors.rs` | [Boundary](../../tests/integration/scientific_descriptors.contract.md#dependency-and-authority-boundary-r129) |
| `tests/integration/sdk_compatibility.rs` | [Boundary](../../tests/integration/sdk_compatibility.contract.md#dependency-and-authority-boundary-r126) |
| `tests/integration/sdl_bounded_procedure.rs` | [Boundary](../../tests/integration/sdl_bounded_procedure.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/sdl_conformance.rs` | [Boundary](../../tests/integration/sdl_conformance.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/sdl_editor_and_migration_profiles.rs` | [Boundary](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/security_isolation.rs` | [Boundary](../../tests/integration/security_isolation.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/sparse_views_and_ocr_exports.rs` | [Boundary](../../tests/integration/sparse_views_and_ocr_exports.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/storage_reorganization_and_repair.rs` | [Boundary](../../tests/integration/storage_reorganization_and_repair.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/subscription_restart.rs` | [Boundary](../../tests/integration/subscription_restart.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/temporal_and_spatial_profiles.rs` | [Boundary](../../tests/integration/temporal_and_spatial_profiles.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/transaction_atomicity.rs` | [Boundary](../../tests/integration/transaction_atomicity.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/transaction_boundaries.rs` | [Boundary](../../tests/integration/transaction_boundaries.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/typed_document_patch.rs` | [Boundary](../../tests/integration/typed_document_patch.contract.md#dependency-and-authority-boundary-r130) |
| `tests/integration/typed_language_effects.rs` | [Boundary](../../tests/integration/typed_language_effects.contract.md#dependency-and-authority-boundary-r130) |
| `tests/security/authorization.rs` | [Boundary](../../tests/security/authorization.contract.md#dependency-and-authority-boundary-r130) |
| `tests/security/defensive_assurance.rs` | [Boundary](../../tests/security/defensive_assurance.contract.md#dependency-and-authority-boundary-r130) |
| `tests/security/malformed_inputs.rs` | [Boundary](../../tests/security/malformed_inputs.contract.md#dependency-and-authority-boundary-r130) |
| `tests/security/tenant_isolation.rs` | [Boundary](../../tests/security/tenant_isolation.contract.md#dependency-and-authority-boundary-r130) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L1: SamuelDB · Complete dependency and authority register | Review section |
| Does not own | L1: SamuelDB · Complete dependency and authority register | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L1: SamuelDB · Complete dependency and authority register | Review section |
| Data model | L71: Query and schema | Review section |
| Interfaces | L88: Security, operational and external interfaces | Review section |
| Behaviour | L88: Security, operational and external interfaces | Review section |
| Integration | L7: literal candidate | Review context |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L88: Security, operational and external interfaces | Review section |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L114: Test-only authority seams | Review section |
| Acceptance criteria | L8: literal candidate | Review context |
| Traceability | L1: SamuelDB · Complete dependency and authority register | Review section |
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
