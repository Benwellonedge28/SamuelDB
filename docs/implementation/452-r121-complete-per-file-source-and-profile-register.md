---
document_id: "SDB-DOC-625F2056AC227E7B8F11"
title: "SamuelDB · Complete per-file source and profile reconciliation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/452-r121-complete-per-file-source-and-profile-register"
contract_level: 3
design_path: "docs/implementation/452-r121-complete-per-file-source-and-profile-register.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "4d6d2138eb534359119cea3b1061017deb858011a413cb7e8f5fe30b8b2d29dc"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "68661dab169282d056b5f6d71c49dd51af7d37b7f79a65d061ad30f54cdd8b39"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Complete per-file source and profile reconciliation

**Revision 121 · design only.** The last 119 active planned companions receive a specific source-grounded decision: **18** tied to distinct pinned master clauses and **101** to controlling local design or profile documents. Across R117–R121 the 669 active files have a verified source classification: **568** pinned-clause mappings and **101** local authority notes. These local notes are not claims that the original master named those later interfaces. The retired in-process C source is trace-only and excluded.

## What this closes and what remains open

This closes the **per-file reconciliation pass**, not all 1,403 master clause reviews. None of the pinned statuses are promoted: 1,334 reviewed-partial, 16 pending, 5 requiring supersession review, and 48 deferred scope decisions. Later native SDL, multimodal, scoped stream and concrete fixture rules may be governed by more specific local designs, without changing the pinned baseline. Existing profile exclusions, implementation order, and authority boundaries still apply.

All active files keep a role in the [end-to-end schedules and sign-off inventory](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links), [build handoff index](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs), and [failure decision index](447-r116-complete-failure-decision-register.md#all-active-file-failure-decisions). Keep **NotRun** separate from build or release qualification. Next design work: resolve pending/contextual, supersession and deferred clauses, then grade actual depth of the clauses controlling first G1-V implementation before extending to other profile gates. P099 and P100 remain open.

## New pinned-master decisions

### M01-014

[Pinned lines 41–41](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L41-L41) · [`crates/samueldb-model/src/domain_event.rs`](../../crates/samueldb-model/src/domain_event.contract.md#master-clause-reconciliation-r121-m01-014) · **Reviewed-partial**.

### M05-003

[Pinned lines 90–90](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L90-L90) · [`crates/samueldb-numeric/src/digit_count.rs`](../../crates/samueldb-numeric/src/digit_count.contract.md#master-clause-reconciliation-r121-m05-003) · **Reviewed-partial**.

### M05-013

[Pinned lines 100–100](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L100-L100) · [`crates/samueldb-model/src/relational/table.rs`](../../crates/samueldb-model/src/relational/table.contract.md#master-clause-reconciliation-r121-m05-013) · **Reviewed-partial**.

### M05-020

[Pinned lines 107–107](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L107-L107) · [`crates/samueldb-model/src/model.rs`](../../crates/samueldb-model/src/model.contract.md#master-clause-reconciliation-r121-m05-020) · **Reviewed-partial**.

### M07-006

[Pinned lines 276–276](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L276-L276) · [`tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md#master-clause-reconciliation-r121-m07-006) · **Reviewed-partial**.

### M08-002

[Pinned lines 286–286](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L286-L286) · [`crates/samueldb-types/src/value.rs`](../../crates/samueldb-types/src/value.contract.md#master-clause-reconciliation-r121-m08-002) · **Reviewed-partial**.

### M08-052

[Pinned lines 350–350](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L350-L350) · [`crates/samueldb-query/src/execution/operator.rs`](../../crates/samueldb-query/src/execution/operator.contract.md#master-clause-reconciliation-r121-m08-052) · **Reviewed-partial**.

### M09-003

[Pinned lines 361–361](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L361-L361) · [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#master-clause-reconciliation-r121-m09-003) · **Reviewed-partial**.

### M09-015

[Pinned lines 376–376](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L376-L376) · [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#master-clause-reconciliation-r121-m09-015) · **Reviewed-partial**.

### M09-024

[Pinned lines 388–388](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L388-L388) · [`crates/samueldb-query/src/language/graph/mod.rs`](../../crates/samueldb-query/src/language/graph/mod.contract.md#master-clause-reconciliation-r121-m09-024) · **Reviewed-partial**.

### M09-037

[Pinned lines 407–407](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L407-L407) · [`crates/samueldb-model/src/event/event_metadata.rs`](../../crates/samueldb-model/src/event/event_metadata.contract.md#master-clause-reconciliation-r121-m09-037) · **Reviewed-partial**.

### M09-040

[Pinned lines 410–410](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L410-L410) · [`crates/samueldb-model/src/timeseries/mod.rs`](../../crates/samueldb-model/src/timeseries/mod.contract.md#master-clause-reconciliation-r121-m09-040) · **Reviewed-partial**.

### M10-062

[Pinned lines 555–555](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L555-L555) · [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#master-clause-reconciliation-r121-m10-062) · **Reviewed-partial**.

### M20-009

[Pinned lines 1063–1063](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1063-L1063) · [`crates/samueldb-security/src/policy.rs`](../../crates/samueldb-security/src/policy.contract.md#master-clause-reconciliation-r121-m20-009) · **Reviewed-partial**.

### M20-015

[Pinned lines 1069–1069](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1069-L1069) · [`crates/samueldb-config/src/loader.rs`](../../crates/samueldb-config/src/loader.contract.md#master-clause-reconciliation-r121-m20-015) · **Reviewed-partial**.

### M26-009

[Pinned lines 1189–1189](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1189-L1189) · [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#master-clause-reconciliation-r121-m26-009) · **Reviewed-partial**.

### M29-012

[Pinned lines 1250–1250](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1250-L1250) · [`apps/samueldb-server/src/main.rs`](../../apps/samueldb-server/src/main.contract.md#master-clause-reconciliation-r121-m29-012) · **Reviewed-partial**.

### M57-011

[Pinned lines 3144–3144](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3144-L3144) · [`tests/integration/adaptive_shadow_and_rollback.rs`](../../tests/integration/adaptive_shadow_and_rollback.contract.md#master-clause-reconciliation-r121-m57-011) · **Reviewed-partial**.

## Locally governed contracts

| Planned Rust file and decision | Controlling design |
|---|---|
| [`crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) |
| [`crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/177-sdl-pol1-evaluation-and-auth1.md) |
| [`crates/languages/samueldb-sdl/src/ast/write.rs`](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) |
| [`crates/languages/samueldb-sdl/src/lexer/scanner.rs`](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/106-sdl0-grammar-and-type-rules.md) |
| [`crates/languages/samueldb-sdl/src/lowering/write.rs`](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/113-sdl-w1-atomic-bind-and-apply.md) |
| [`crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) |
| [`crates/languages/samueldb-sdl/src/parser/write.rs`](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) |
| [`crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/06-catalog-schema-and-constraints.md) |
| [`crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/97-sql0-dialect-and-entry.md) |
| [`crates/samueldb-catalog/src/version.rs`](../../crates/samueldb-catalog/src/version.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/71-d1c-catalog-records.md) |
| [`crates/samueldb-cdc/src/change_feed.rs`](../../crates/samueldb-cdc/src/change_feed.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/13-sync-cdc-and-ingestion.md) |
| [`crates/samueldb-cdc/src/checkpoint_format.rs`](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/129-c1-checkpoint-format-and-publication.md) |
| [`crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) |
| [`crates/samueldb-cdc/src/lib.rs`](../../crates/samueldb-cdc/src/lib.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/13-sync-cdc-and-ingestion.md) |
| [`crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/130-stream2-retention-and-recovery.md) |
| [`crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) |
| [`crates/samueldb-client/src/error.rs`](../../crates/samueldb-client/src/error.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/197-scope-preserving-cli-rest.md) |
| [`crates/samueldb-client/src/foreign_source.rs`](../../crates/samueldb-client/src/foreign_source.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/client.md) |
| [`crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/01-profiles-and-defaults.md) |
| [`crates/samueldb-config/src/lib.rs`](../../crates/samueldb-config/src/lib.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/367-r054-config-and-readiness-contract.md) |
| [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/367-r054-config-and-readiness-contract.md) |
| [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) |
| [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/01-profiles-and-defaults.md) |
| [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) |
| [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/279-p041-federated-identity.md) |
| [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) |
| [`crates/samueldb-error/src/diagnostic.rs`](../../crates/samueldb-error/src/diagnostic.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/error.md) |
| [`crates/samueldb-error/src/error.rs`](../../crates/samueldb-error/src/error.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/error.md) |
| [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/error.md) |
| [`crates/samueldb-error/src/error_context.rs`](../../crates/samueldb-error/src/error_context.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/error.md) |
| [`crates/samueldb-error/src/lib.rs`](../../crates/samueldb-error/src/lib.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/error.md) |
| [`crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/error.md) |
| [`crates/samueldb-governance/src/private_releases.rs`](../../crates/samueldb-governance/src/private_releases.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/governance.md) |
| [`crates/samueldb-ingestion/src/media_extract_job.rs`](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/159-media-extract1-job-and-admission.md) |
| [`crates/samueldb-ingestion/src/validation.rs`](../../crates/samueldb-ingestion/src/validation.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/394-r058-ingestion-time-contract.md) |
| [`crates/samueldb-model/src/event/event.rs`](../../crates/samueldb-model/src/event/event.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/45-event-sourcing-and-digital-twins.md) |
| [`crates/samueldb-model/src/event/mod.rs`](../../crates/samueldb-model/src/event/mod.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/45-event-sourcing-and-digital-twins.md) |
| [`crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md) |
| [`crates/samueldb-model/src/media/asset.rs`](../../crates/samueldb-model/src/media/asset.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/153-multimodal-model-and-authority.md) |
| [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/410-r068-current-media-derivative-generations.md) |
| [`crates/samueldb-model/src/media/extraction_result.rs`](../../crates/samueldb-model/src/media/extraction_result.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) |
| [`crates/samueldb-model/src/media/mod.rs`](../../crates/samueldb-model/src/media/mod.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) |
| [`crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/161-extract1-review-corrections-and-retention.md) |
| [`crates/samueldb-model/src/media/revision.rs`](../../crates/samueldb-model/src/media/revision.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) |
| [`crates/samueldb-model/src/media/selector.rs`](../../crates/samueldb-model/src/media/selector.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) |
| [`crates/samueldb-model/src/model_id.rs`](../../crates/samueldb-model/src/model_id.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/02-core-api-identities.md) |
| [`crates/samueldb-model/src/relational/column.rs`](../../crates/samueldb-model/src/relational/column.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/06-catalog-schema-and-constraints.md) |
| [`crates/samueldb-model/src/relational/mod.rs`](../../crates/samueldb-model/src/relational/mod.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/32-incremental-exact-views.md) |
| [`crates/samueldb-model/src/spatial/coordinate.rs`](../../crates/samueldb-model/src/spatial/coordinate.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) |
| [`crates/samueldb-model/src/spatial/mod.rs`](../../crates/samueldb-model/src/spatial/mod.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) |
| [`crates/samueldb-model/src/spatial/topology.rs`](../../crates/samueldb-model/src/spatial/topology.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) |
| [`crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) |
| [`crates/samueldb-model/src/vector/mod.rs`](../../crates/samueldb-model/src/vector/mod.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/134-sdl-vector-candidate-index-and-qualification.md) |
| [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/28-branch-snapshots-what-if.md) |
| [`crates/samueldb-platform/src/filesystem.rs`](../../crates/samueldb-platform/src/filesystem.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) |
| [`crates/samueldb-protocol/src/error.rs`](../../crates/samueldb-protocol/src/error.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/197-scope-preserving-cli-rest.md) |
| [`crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/42-elastic-sharding-and-distributed-query.md) |
| [`crates/samueldb-query/src/execution/document_path.rs`](../../crates/samueldb-query/src/execution/document_path.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) |
| [`crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/98-sql0-binding-and-exact-predicates.md) |
| [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) |
| [`crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/174-auth1-live-revocation-and-publication.md) |
| [`crates/samueldb-query/src/execution/spatial_join.rs`](../../crates/samueldb-query/src/execution/spatial_join.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) |
| [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/23-read-only-federation.md) |
| [`crates/samueldb-query/src/language/document/mod.rs`](../../crates/samueldb-query/src/language/document/mod.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) |
| [`crates/samueldb-query/src/language/mod.rs`](../../crates/samueldb-query/src/language/mod.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/107-sdl-universal-ir-and-authority.md) |
| [`crates/samueldb-query/src/language/timeseries/mod.rs`](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/144-sdl-ts1-fixtures-and-paths.md) |
| [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/query.md) |
| [`crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/98-sql0-binding-and-exact-predicates.md) |
| [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/registry.md) |
| [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/registry.md) |
| [`crates/samueldb-registry/src/lib.rs`](../../crates/samueldb-registry/src/lib.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/registry.md) |
| [`crates/samueldb-registry/src/negotiation.rs`](../../crates/samueldb-registry/src/negotiation.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/189-parallel-profile-qualification-matrix.md) |
| [`crates/samueldb-registry/src/registry.rs`](../../crates/samueldb-registry/src/registry.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/registry.md) |
| [`crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) |
| [`crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/217-p033-document-schema-evolution.md) |
| [`crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/178-sdl-pol1-administration.md) |
| [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/174-auth1-live-revocation-and-publication.md) |
| [`crates/samueldb-server/src/connection.rs`](../../crates/samueldb-server/src/connection.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/185-w1-authenticated-session-binding.md) |
| [`crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/367-r054-config-and-readiness-contract.md) |
| [`crates/samueldb-server/src/shutdown.rs`](../../crates/samueldb-server/src/shutdown.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/crates/server.md) |
| [`crates/samueldb-storage-btree/src/node.rs`](../../crates/samueldb-storage-btree/src/node.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/14-storage-provider-qualification.md) |
| [`crates/samueldb-storage-lsm/src/lib.rs`](../../crates/samueldb-storage-lsm/src/lib.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/234-p014-compaction-retention-proof.md) |
| [`crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) |
| [`crates/samueldb-stream/src/publisher.rs`](../../crates/samueldb-stream/src/publisher.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/125-sdl-stream1-change-semantics.md) |
| [`crates/samueldb-stream/src/restart_resume.rs`](../../crates/samueldb-stream/src/restart_resume.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/128-sdl-stream2-restart-resume.md) |
| [`crates/samueldb-stream/src/stream.rs`](../../crates/samueldb-stream/src/stream.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/124-sdl-stream1-profile.md) |
| [`examples/document/src/main.rs`](../../examples/document/src/main.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/206-p032-exact-document-patch.md) |
| [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/201-offline-bounded-reconnect.md) |
| [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/25-independent-archive-reader.md) |
| [`tests/integration/document_graph_authority.rs`](../../tests/integration/document_graph_authority.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/218-p034-exact-multi-hop-paths.md) |
| [`tests/integration/federation.rs`](../../tests/integration/federation.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/23-read-only-federation.md) |
| [`tests/integration/forecast_explain_rebuild.rs`](../../tests/integration/forecast_explain_rebuild.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/398-r059-forecast-and-anomaly-contract.md) |
| [`tests/integration/governance_authority.rs`](../../tests/integration/governance_authority.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/309-governance-publication-fence-reconciliation.md) |
| [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/159-media-extract1-job-and-admission.md) |
| [`tests/integration/media_search.rs`](../../tests/integration/media_search.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) |
| [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/406-r065-native-parallel-equijoin.md) |
| [`tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/153-multimodal-model-and-authority.md) |
| [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/227-p083-qualified-grow-only-merge.md) |
| [`tests/integration/subscription_restart.rs`](../../tests/integration/subscription_restart.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/128-sdl-stream2-restart-resume.md) |
| [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/236-p036-bitemporal-mutations.md) |
| [`tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md#local-profile-reconciliation-r121) | [Local source](../../docs/implementation/107-sdl-universal-ir-and-authority.md) |

## All active file source classifications

| Planned Rust path | Decision section | Authority class |
|---|---|---|
| `apps/samueldb-admin/src/main.rs` | [Source decision](../../apps/samueldb-admin/src/main.contract.md#master-clause-reconciliation-r120-m25-001) | Pinned clause M25-001 |
| `apps/samueldb-admin/src/workflow_runner.rs` | [Source decision](../../apps/samueldb-admin/src/workflow_runner.contract.md#master-clause-reconciliation-r118-m53-020) | Pinned clause M53-020 |
| `apps/samueldb-archive-verify/src/main.rs` | [Source decision](../../apps/samueldb-archive-verify/src/main.contract.md#master-clause-reconciliation-r120-m28-011) | Pinned clause M28-011 |
| `apps/samueldb-archive-verify/src/reader.rs` | [Source decision](../../apps/samueldb-archive-verify/src/reader.contract.md#master-clause-reconciliation-r118-m26-011) | Pinned clause M26-011 |
| `apps/samueldb-server/src/main.rs` | [Source decision](../../apps/samueldb-server/src/main.contract.md#master-clause-reconciliation-r121-m29-012) | Pinned clause M29-012 |
| `crates/languages/samueldb-language-api/src/diagnostics.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#master-clause-reconciliation-r117-m15-039) | Pinned clause M15-039 |
| `crates/languages/samueldb-language-api/src/frontend.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/frontend.contract.md#master-clause-reconciliation-r118-m29-008) | Pinned clause M29-008 |
| `crates/languages/samueldb-language-api/src/lib.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/lib.contract.md#master-clause-reconciliation-r118-m15-001) | Pinned clause M15-001 |
| `crates/languages/samueldb-language-api/src/request.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/request.contract.md#master-clause-reconciliation-r118-m15-026) | Pinned clause M15-026 |
| `crates/languages/samueldb-language-api/src/surface/expression.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#master-clause-reconciliation-r117-m15-031) | Pinned clause M15-031 |
| `crates/languages/samueldb-language-api/src/surface/graph.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#master-clause-reconciliation-r117-m15-006) | Pinned clause M15-006 |
| `crates/languages/samueldb-language-api/src/surface/lookup.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#master-clause-reconciliation-r117-m15-007) | Pinned clause M15-007 |
| `crates/languages/samueldb-language-api/src/surface/media.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#master-clause-reconciliation-r119-m08-010) | Pinned clause M08-010 |
| `crates/languages/samueldb-language-api/src/surface/media_search.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/languages/samueldb-language-api/src/surface/mod.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#master-clause-reconciliation-r118-m15-030) | Pinned clause M15-030 |
| `crates/languages/samueldb-language-api/src/surface/policy.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/languages/samueldb-language-api/src/surface/spatial.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#master-clause-reconciliation-r117-m15-024) | Pinned clause M15-024 |
| `crates/languages/samueldb-language-api/src/surface/subscription.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#master-clause-reconciliation-r117-m15-011) | Pinned clause M15-011 |
| `crates/languages/samueldb-language-api/src/surface/temporal.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#master-clause-reconciliation-r117-m15-021) | Pinned clause M15-021 |
| `crates/languages/samueldb-language-api/src/surface/tensor_slice.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#master-clause-reconciliation-r117-m15-009) | Pinned clause M15-009 |
| `crates/languages/samueldb-language-api/src/surface/time_series.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#master-clause-reconciliation-r117-m15-034) | Pinned clause M15-034 |
| `crates/languages/samueldb-language-api/src/surface/vector_search.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#master-clause-reconciliation-r117-m15-023) | Pinned clause M15-023 |
| `crates/languages/samueldb-language-api/src/surface/write.rs` | [Source decision](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#master-clause-reconciliation-r119-m14-003) | Pinned clause M14-003 |
| `crates/languages/samueldb-sdl/src/ast/mod.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#master-clause-reconciliation-r119-m39-157) | Pinned clause M39-157 |
| `crates/languages/samueldb-sdl/src/ast/statement.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#master-clause-reconciliation-r117-m15-038) | Pinned clause M15-038 |
| `crates/languages/samueldb-sdl/src/ast/write.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/languages/samueldb-sdl/src/formatter.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/formatter.contract.md#master-clause-reconciliation-r119-m51-009) | Pinned clause M51-009 |
| `crates/languages/samueldb-sdl/src/lexer/mod.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#master-clause-reconciliation-r118-m51-004) | Pinned clause M51-004 |
| `crates/languages/samueldb-sdl/src/lexer/scanner.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/languages/samueldb-sdl/src/lib.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/lib.contract.md#master-clause-reconciliation-r117-m15-037) | Pinned clause M15-037 |
| `crates/languages/samueldb-sdl/src/lowering.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/lowering.contract.md#master-clause-reconciliation-r117-m15-036) | Pinned clause M15-036 |
| `crates/languages/samueldb-sdl/src/lowering/write.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/languages/samueldb-sdl/src/parser/document_read.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#master-clause-reconciliation-r117-m15-005) | Pinned clause M15-005 |
| `crates/languages/samueldb-sdl/src/parser/expression.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#master-clause-reconciliation-r117-m15-016) | Pinned clause M15-016 |
| `crates/languages/samueldb-sdl/src/parser/graph.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#master-clause-reconciliation-r118-m15-022) | Pinned clause M15-022 |
| `crates/languages/samueldb-sdl/src/parser/key_lookup.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#master-clause-reconciliation-r119-m39-128) | Pinned clause M39-128 |
| `crates/languages/samueldb-sdl/src/parser/media_read.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#master-clause-reconciliation-r119-m05-008) | Pinned clause M05-008 |
| `crates/languages/samueldb-sdl/src/parser/media_search.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/languages/samueldb-sdl/src/parser/mod.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#master-clause-reconciliation-r117-m15-013) | Pinned clause M15-013 |
| `crates/languages/samueldb-sdl/src/parser/policy.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#master-clause-reconciliation-r119-m20-005) | Pinned clause M20-005 |
| `crates/languages/samueldb-sdl/src/parser/spatial.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#master-clause-reconciliation-r119-m39-132) | Pinned clause M39-132 |
| `crates/languages/samueldb-sdl/src/parser/statement.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#master-clause-reconciliation-r118-m15-004) | Pinned clause M15-004 |
| `crates/languages/samueldb-sdl/src/parser/subscription.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#master-clause-reconciliation-r118-m15-025) | Pinned clause M15-025 |
| `crates/languages/samueldb-sdl/src/parser/temporal.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#master-clause-reconciliation-r118-m15-035) | Pinned clause M15-035 |
| `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#master-clause-reconciliation-r118-m15-015) | Pinned clause M15-015 |
| `crates/languages/samueldb-sdl/src/parser/time_series.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#master-clause-reconciliation-r117-m15-010) | Pinned clause M15-010 |
| `crates/languages/samueldb-sdl/src/parser/vector_search.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#master-clause-reconciliation-r117-m15-008) | Pinned clause M15-008 |
| `crates/languages/samueldb-sdl/src/parser/write.rs` | [Source decision](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-adaptive/src/anomaly.rs` | [Source decision](../../crates/samueldb-adaptive/src/anomaly.contract.md#master-clause-reconciliation-r117-m17-011) | Pinned clause M17-011 |
| `crates/samueldb-adaptive/src/cache_advisor.rs` | [Source decision](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#master-clause-reconciliation-r118-m17-017) | Pinned clause M17-017 |
| `crates/samueldb-adaptive/src/compression_advisor.rs` | [Source decision](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#master-clause-reconciliation-r118-m17-016) | Pinned clause M17-016 |
| `crates/samueldb-adaptive/src/controllers.rs` | [Source decision](../../crates/samueldb-adaptive/src/controllers.contract.md#master-clause-reconciliation-r117-m17-025) | Pinned clause M17-025 |
| `crates/samueldb-adaptive/src/index_advisor.rs` | [Source decision](../../crates/samueldb-adaptive/src/index_advisor.contract.md#master-clause-reconciliation-r118-m17-013) | Pinned clause M17-013 |
| `crates/samueldb-adaptive/src/intelligence.rs` | [Source decision](../../crates/samueldb-adaptive/src/intelligence.contract.md#master-clause-reconciliation-r119-m17-007) | Pinned clause M17-007 |
| `crates/samueldb-adaptive/src/lib.rs` | [Source decision](../../crates/samueldb-adaptive/src/lib.contract.md#master-clause-reconciliation-r119-m17-002) | Pinned clause M17-002 |
| `crates/samueldb-adaptive/src/observation.rs` | [Source decision](../../crates/samueldb-adaptive/src/observation.contract.md#master-clause-reconciliation-r118-m17-003) | Pinned clause M17-003 |
| `crates/samueldb-adaptive/src/partition_advisor.rs` | [Source decision](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#master-clause-reconciliation-r118-m17-015) | Pinned clause M17-015 |
| `crates/samueldb-adaptive/src/policy.rs` | [Source decision](../../crates/samueldb-adaptive/src/policy.contract.md#master-clause-reconciliation-r118-m17-024) | Pinned clause M17-024 |
| `crates/samueldb-adaptive/src/prediction.rs` | [Source decision](../../crates/samueldb-adaptive/src/prediction.contract.md#master-clause-reconciliation-r117-m17-020) | Pinned clause M17-020 |
| `crates/samueldb-adaptive/src/recommendation.rs` | [Source decision](../../crates/samueldb-adaptive/src/recommendation.contract.md#master-clause-reconciliation-r118-m17-022) | Pinned clause M17-022 |
| `crates/samueldb-adaptive/src/rollback.rs` | [Source decision](../../crates/samueldb-adaptive/src/rollback.contract.md#master-clause-reconciliation-r117-m17-030) | Pinned clause M17-030 |
| `crates/samueldb-adaptive/src/storage_advisor.rs` | [Source decision](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#master-clause-reconciliation-r118-m17-014) | Pinned clause M17-014 |
| `crates/samueldb-adaptive/src/workload.rs` | [Source decision](../../crates/samueldb-adaptive/src/workload.contract.md#master-clause-reconciliation-r117-m17-004) | Pinned clause M17-004 |
| `crates/samueldb-archive-format/src/ap1/manifest.rs` | [Source decision](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#master-clause-reconciliation-r120-m39-077) | Pinned clause M39-077 |
| `crates/samueldb-archive-format/src/ap1/member.rs` | [Source decision](../../crates/samueldb-archive-format/src/ap1/member.contract.md#master-clause-reconciliation-r120-m39-076) | Pinned clause M39-076 |
| `crates/samueldb-archive-format/src/ap1/mod.rs` | [Source decision](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#master-clause-reconciliation-r120-m39-078) | Pinned clause M39-078 |
| `crates/samueldb-archive-format/src/ap1/verify/coverage.rs` | [Source decision](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#master-clause-reconciliation-r120-m13-011) | Pinned clause M13-011 |
| `crates/samueldb-archive-format/src/ap1/verify/mod.rs` | [Source decision](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#master-clause-reconciliation-r120-m39-089) | Pinned clause M39-089 |
| `crates/samueldb-archive-format/src/error.rs` | [Source decision](../../crates/samueldb-archive-format/src/error.contract.md#master-clause-reconciliation-r120-m39-090) | Pinned clause M39-090 |
| `crates/samueldb-archive-format/src/lib.rs` | [Source decision](../../crates/samueldb-archive-format/src/lib.contract.md#master-clause-reconciliation-r120-m39-253) | Pinned clause M39-253 |
| `crates/samueldb-backup/src/archive.rs` | [Source decision](../../crates/samueldb-backup/src/archive.contract.md#master-clause-reconciliation-r117-m23-002) | Pinned clause M23-002 |
| `crates/samueldb-backup/src/backup.rs` | [Source decision](../../crates/samueldb-backup/src/backup.contract.md#master-clause-reconciliation-r118-m23-006) | Pinned clause M23-006 |
| `crates/samueldb-backup/src/distributed_cut.rs` | [Source decision](../../crates/samueldb-backup/src/distributed_cut.contract.md#master-clause-reconciliation-r118-m23-009) | Pinned clause M23-009 |
| `crates/samueldb-backup/src/incremental.rs` | [Source decision](../../crates/samueldb-backup/src/incremental.contract.md#master-clause-reconciliation-r118-m23-003) | Pinned clause M23-003 |
| `crates/samueldb-backup/src/lib.rs` | [Source decision](../../crates/samueldb-backup/src/lib.contract.md#master-clause-reconciliation-r117-m23-014) | Pinned clause M23-014 |
| `crates/samueldb-backup/src/point_in_time.rs` | [Source decision](../../crates/samueldb-backup/src/point_in_time.contract.md#master-clause-reconciliation-r118-m23-008) | Pinned clause M23-008 |
| `crates/samueldb-backup/src/protected_cut.rs` | [Source decision](../../crates/samueldb-backup/src/protected_cut.contract.md#master-clause-reconciliation-r118-m23-010) | Pinned clause M23-010 |
| `crates/samueldb-backup/src/restore.rs` | [Source decision](../../crates/samueldb-backup/src/restore.contract.md#master-clause-reconciliation-r118-m23-012) | Pinned clause M23-012 |
| `crates/samueldb-backup/src/snapshot.rs` | [Source decision](../../crates/samueldb-backup/src/snapshot.contract.md#master-clause-reconciliation-r117-m23-007) | Pinned clause M23-007 |
| `crates/samueldb-backup/src/verification.rs` | [Source decision](../../crates/samueldb-backup/src/verification.contract.md#master-clause-reconciliation-r117-m23-011) | Pinned clause M23-011 |
| `crates/samueldb-catalog/src/catalog.rs` | [Source decision](../../crates/samueldb-catalog/src/catalog.contract.md#master-clause-reconciliation-r120-m39-121) | Pinned clause M39-121 |
| `crates/samueldb-catalog/src/dependency.rs` | [Source decision](../../crates/samueldb-catalog/src/dependency.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-catalog/src/lib.rs` | [Source decision](../../crates/samueldb-catalog/src/lib.contract.md#master-clause-reconciliation-r120-m39-119) | Pinned clause M39-119 |
| `crates/samueldb-catalog/src/metadata.rs` | [Source decision](../../crates/samueldb-catalog/src/metadata.contract.md#master-clause-reconciliation-r118-m09-065) | Pinned clause M09-065 |
| `crates/samueldb-catalog/src/namespace.rs` | [Source decision](../../crates/samueldb-catalog/src/namespace.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-catalog/src/object.rs` | [Source decision](../../crates/samueldb-catalog/src/object.contract.md#master-clause-reconciliation-r119-m09-002) | Pinned clause M09-002 |
| `crates/samueldb-catalog/src/object_id.rs` | [Source decision](../../crates/samueldb-catalog/src/object_id.contract.md#master-clause-reconciliation-r120-m09-063) | Pinned clause M09-063 |
| `crates/samueldb-catalog/src/transaction.rs` | [Source decision](../../crates/samueldb-catalog/src/transaction.contract.md#master-clause-reconciliation-r119-m09-013) | Pinned clause M09-013 |
| `crates/samueldb-catalog/src/validation.rs` | [Source decision](../../crates/samueldb-catalog/src/validation.contract.md#master-clause-reconciliation-r120-m09-071) | Pinned clause M09-071 |
| `crates/samueldb-catalog/src/version.rs` | [Source decision](../../crates/samueldb-catalog/src/version.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-cdc/src/change_feed.rs` | [Source decision](../../crates/samueldb-cdc/src/change_feed.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-cdc/src/change_record.rs` | [Source decision](../../crates/samueldb-cdc/src/change_record.contract.md#master-clause-reconciliation-r118-m14-018) | Pinned clause M14-018 |
| `crates/samueldb-cdc/src/checkpoint_format.rs` | [Source decision](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-cdc/src/cursor.rs` | [Source decision](../../crates/samueldb-cdc/src/cursor.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-cdc/src/durable_checkpoint.rs` | [Source decision](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#master-clause-reconciliation-r120-m57-004) | Pinned clause M57-004 |
| `crates/samueldb-cdc/src/lib.rs` | [Source decision](../../crates/samueldb-cdc/src/lib.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-cdc/src/retention.rs` | [Source decision](../../crates/samueldb-cdc/src/retention.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-checkpoint/src/checkpoint.rs` | [Source decision](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#master-clause-reconciliation-r119-m39-108) | Pinned clause M39-108 |
| `crates/samueldb-checkpoint/src/coordinator.rs` | [Source decision](../../crates/samueldb-checkpoint/src/coordinator.contract.md#master-clause-reconciliation-r118-m13-009) | Pinned clause M13-009 |
| `crates/samueldb-checkpoint/src/lib.rs` | [Source decision](../../crates/samueldb-checkpoint/src/lib.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-checkpoint/src/metadata.rs` | [Source decision](../../crates/samueldb-checkpoint/src/metadata.contract.md#master-clause-reconciliation-r117-m14-039) | Pinned clause M14-039 |
| `crates/samueldb-checkpoint/src/validation.rs` | [Source decision](../../crates/samueldb-checkpoint/src/validation.contract.md#master-clause-reconciliation-r120-m32-007) | Pinned clause M32-007 |
| `crates/samueldb-cli/src/commands/backup.rs` | [Source decision](../../crates/samueldb-cli/src/commands/backup.contract.md#master-clause-reconciliation-r117-m25-009) | Pinned clause M25-009 |
| `crates/samueldb-cli/src/commands/cluster.rs` | [Source decision](../../crates/samueldb-cli/src/commands/cluster.contract.md#master-clause-reconciliation-r119-m25-012) | Pinned clause M25-012 |
| `crates/samueldb-cli/src/commands/database.rs` | [Source decision](../../crates/samueldb-cli/src/commands/database.contract.md#master-clause-reconciliation-r118-m26-002) | Pinned clause M26-002 |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | [Source decision](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#master-clause-reconciliation-r119-m25-016) | Pinned clause M25-016 |
| `crates/samueldb-cli/src/commands/mod.rs` | [Source decision](../../crates/samueldb-cli/src/commands/mod.contract.md#master-clause-reconciliation-r119-m27-012) | Pinned clause M27-012 |
| `crates/samueldb-cli/src/commands/query.rs` | [Source decision](../../crates/samueldb-cli/src/commands/query.contract.md#master-clause-reconciliation-r119-m27-011) | Pinned clause M27-011 |
| `crates/samueldb-cli/src/commands/restore.rs` | [Source decision](../../crates/samueldb-cli/src/commands/restore.contract.md#master-clause-reconciliation-r117-m25-010) | Pinned clause M25-010 |
| `crates/samueldb-cli/src/commands/schema.rs` | [Source decision](../../crates/samueldb-cli/src/commands/schema.contract.md#master-clause-reconciliation-r118-m25-007) | Pinned clause M25-007 |
| `crates/samueldb-cli/src/commands/status.rs` | [Source decision](../../crates/samueldb-cli/src/commands/status.contract.md#master-clause-reconciliation-r120-m53-022) | Pinned clause M53-022 |
| `crates/samueldb-cli/src/commands/user.rs` | [Source decision](../../crates/samueldb-cli/src/commands/user.contract.md#master-clause-reconciliation-r118-m25-005) | Pinned clause M25-005 |
| `crates/samueldb-cli/src/lib.rs` | [Source decision](../../crates/samueldb-cli/src/lib.contract.md#master-clause-reconciliation-r119-m28-007) | Pinned clause M28-007 |
| `crates/samueldb-cli/src/main.rs` | [Source decision](../../crates/samueldb-cli/src/main.contract.md#master-clause-reconciliation-r118-m28-002) | Pinned clause M28-002 |
| `crates/samueldb-cli/src/output.rs` | [Source decision](../../crates/samueldb-cli/src/output.contract.md#master-clause-reconciliation-r120-m51-005) | Pinned clause M51-005 |
| `crates/samueldb-client/src/client.rs` | [Source decision](../../crates/samueldb-client/src/client.contract.md#master-clause-reconciliation-r118-m15-012) | Pinned clause M15-012 |
| `crates/samueldb-client/src/connection.rs` | [Source decision](../../crates/samueldb-client/src/connection.contract.md#master-clause-reconciliation-r120-m27-004) | Pinned clause M27-004 |
| `crates/samueldb-client/src/error.rs` | [Source decision](../../crates/samueldb-client/src/error.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-client/src/foreign_source.rs` | [Source decision](../../crates/samueldb-client/src/foreign_source.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-client/src/lib.rs` | [Source decision](../../crates/samueldb-client/src/lib.contract.md#master-clause-reconciliation-r118-m27-009) | Pinned clause M27-009 |
| `crates/samueldb-client/src/pool.rs` | [Source decision](../../crates/samueldb-client/src/pool.contract.md#master-clause-reconciliation-r119-m27-010) | Pinned clause M27-010 |
| `crates/samueldb-client/src/transaction.rs` | [Source decision](../../crates/samueldb-client/src/transaction.contract.md#master-clause-reconciliation-r119-m53-008) | Pinned clause M53-008 |
| `crates/samueldb-cluster/src/discovery.rs` | [Source decision](../../crates/samueldb-cluster/src/discovery.contract.md#master-clause-reconciliation-r118-m19-004) | Pinned clause M19-004 |
| `crates/samueldb-cluster/src/health.rs` | [Source decision](../../crates/samueldb-cluster/src/health.contract.md#master-clause-reconciliation-r118-m19-009) | Pinned clause M19-009 |
| `crates/samueldb-cluster/src/lib.rs` | [Source decision](../../crates/samueldb-cluster/src/lib.contract.md#master-clause-reconciliation-r120-m18-006) | Pinned clause M18-006 |
| `crates/samueldb-cluster/src/membership.rs` | [Source decision](../../crates/samueldb-cluster/src/membership.contract.md#master-clause-reconciliation-r117-m19-003) | Pinned clause M19-003 |
| `crates/samueldb-cluster/src/node.rs` | [Source decision](../../crates/samueldb-cluster/src/node.contract.md#master-clause-reconciliation-r117-m19-002) | Pinned clause M19-002 |
| `crates/samueldb-cluster/src/placement.rs` | [Source decision](../../crates/samueldb-cluster/src/placement.contract.md#master-clause-reconciliation-r117-m19-040) | Pinned clause M19-040 |
| `crates/samueldb-cluster/src/rebalancing.rs` | [Source decision](../../crates/samueldb-cluster/src/rebalancing.contract.md#master-clause-reconciliation-r119-m19-037) | Pinned clause M19-037 |
| `crates/samueldb-cluster/src/topology.rs` | [Source decision](../../crates/samueldb-cluster/src/topology.contract.md#master-clause-reconciliation-r119-m19-025) | Pinned clause M19-025 |
| `crates/samueldb-composition/src/builder.rs` | [Source decision](../../crates/samueldb-composition/src/builder.contract.md#master-clause-reconciliation-r119-m18-001) | Pinned clause M18-001 |
| `crates/samueldb-composition/src/lib.rs` | [Source decision](../../crates/samueldb-composition/src/lib.contract.md#master-clause-reconciliation-r119-m18-002) | Pinned clause M18-002 |
| `crates/samueldb-composition/src/ports/mod.rs` | [Source decision](../../crates/samueldb-composition/src/ports/mod.contract.md#master-clause-reconciliation-r120-m38-016) | Pinned clause M38-016 |
| `crates/samueldb-composition/src/ports/provider_set.rs` | [Source decision](../../crates/samueldb-composition/src/ports/provider_set.contract.md#master-clause-reconciliation-r119-m18-009) | Pinned clause M18-009 |
| `crates/samueldb-composition/src/profile/mod.rs` | [Source decision](../../crates/samueldb-composition/src/profile/mod.contract.md#master-clause-reconciliation-r118-m14-054) | Pinned clause M14-054 |
| `crates/samueldb-composition/src/profile/negotiation.rs` | [Source decision](../../crates/samueldb-composition/src/profile/negotiation.contract.md#master-clause-reconciliation-r118-m14-046) | Pinned clause M14-046 |
| `crates/samueldb-composition/src/readiness.rs` | [Source decision](../../crates/samueldb-composition/src/readiness.contract.md#master-clause-reconciliation-r119-m19-052) | Pinned clause M19-052 |
| `crates/samueldb-config/src/config.rs` | [Source decision](../../crates/samueldb-config/src/config.contract.md#master-clause-reconciliation-r119-m25-003) | Pinned clause M25-003 |
| `crates/samueldb-config/src/defaults.rs` | [Source decision](../../crates/samueldb-config/src/defaults.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-config/src/lib.rs` | [Source decision](../../crates/samueldb-config/src/lib.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-config/src/loader.rs` | [Source decision](../../crates/samueldb-config/src/loader.contract.md#master-clause-reconciliation-r121-m20-015) | Pinned clause M20-015 |
| `crates/samueldb-config/src/reload.rs` | [Source decision](../../crates/samueldb-config/src/reload.contract.md#master-clause-reconciliation-r120-m25-015) | Pinned clause M25-015 |
| `crates/samueldb-config/src/validation.rs` | [Source decision](../../crates/samueldb-config/src/validation.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-core/src/capability.rs` | [Source decision](../../crates/samueldb-core/src/capability.contract.md#master-clause-reconciliation-r120-m57-008) | Pinned clause M57-008 |
| `crates/samueldb-core/src/context.rs` | [Source decision](../../crates/samueldb-core/src/context.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-core/src/database.rs` | [Source decision](../../crates/samueldb-core/src/database.contract.md#master-clause-reconciliation-r118-m14-049) | Pinned clause M14-049 |
| `crates/samueldb-core/src/database_builder.rs` | [Source decision](../../crates/samueldb-core/src/database_builder.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-core/src/database_descriptor.rs` | [Source decision](../../crates/samueldb-core/src/database_descriptor.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-core/src/database_id.rs` | [Source decision](../../crates/samueldb-core/src/database_id.contract.md#master-clause-reconciliation-r119-m36-003) | Pinned clause M36-003 |
| `crates/samueldb-core/src/identity.rs` | [Source decision](../../crates/samueldb-core/src/identity.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-core/src/lib.rs` | [Source decision](../../crates/samueldb-core/src/lib.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-core/src/lifecycle.rs` | [Source decision](../../crates/samueldb-core/src/lifecycle.contract.md#master-clause-reconciliation-r118-m14-017) | Pinned clause M14-017 |
| `crates/samueldb-core/src/prelude.rs` | [Source decision](../../crates/samueldb-core/src/prelude.contract.md#master-clause-reconciliation-r120-m37-002) | Pinned clause M37-002 |
| `crates/samueldb-core/src/version.rs` | [Source decision](../../crates/samueldb-core/src/version.contract.md#master-clause-reconciliation-r120-m39-037) | Pinned clause M39-037 |
| `crates/samueldb-distributed/src/consensus.rs` | [Source decision](../../crates/samueldb-distributed/src/consensus.contract.md#master-clause-reconciliation-r117-m19-008) | Pinned clause M19-008 |
| `crates/samueldb-distributed/src/coordinator.rs` | [Source decision](../../crates/samueldb-distributed/src/coordinator.contract.md#master-clause-reconciliation-r117-m19-012) | Pinned clause M19-012 |
| `crates/samueldb-distributed/src/lib.rs` | [Source decision](../../crates/samueldb-distributed/src/lib.contract.md#master-clause-reconciliation-r119-m18-005) | Pinned clause M18-005 |
| `crates/samueldb-distributed/src/partition.rs` | [Source decision](../../crates/samueldb-distributed/src/partition.contract.md#master-clause-reconciliation-r118-m19-005) | Pinned clause M19-005 |
| `crates/samueldb-distributed/src/query.rs` | [Source decision](../../crates/samueldb-distributed/src/query.contract.md#master-clause-reconciliation-r118-m19-011) | Pinned clause M19-011 |
| `crates/samueldb-distributed/src/rebalance.rs` | [Source decision](../../crates/samueldb-distributed/src/rebalance.contract.md#master-clause-reconciliation-r117-m19-013) | Pinned clause M19-013 |
| `crates/samueldb-distributed/src/recovery.rs` | [Source decision](../../crates/samueldb-distributed/src/recovery.contract.md#master-clause-reconciliation-r118-m19-014) | Pinned clause M19-014 |
| `crates/samueldb-distributed/src/routing.rs` | [Source decision](../../crates/samueldb-distributed/src/routing.contract.md#master-clause-reconciliation-r118-m19-018) | Pinned clause M19-018 |
| `crates/samueldb-distributed/src/shard.rs` | [Source decision](../../crates/samueldb-distributed/src/shard.contract.md#master-clause-reconciliation-r119-m19-006) | Pinned clause M19-006 |
| `crates/samueldb-distributed/src/transaction.rs` | [Source decision](../../crates/samueldb-distributed/src/transaction.contract.md#master-clause-reconciliation-r118-m19-053) | Pinned clause M19-053 |
| `crates/samueldb-encoding/src/canonical.rs` | [Source decision](../../crates/samueldb-encoding/src/canonical.contract.md#master-clause-reconciliation-r119-m11-022) | Pinned clause M11-022 |
| `crates/samueldb-encoding/src/checksum.rs` | [Source decision](../../crates/samueldb-encoding/src/checksum.contract.md#master-clause-reconciliation-r118-m11-011) | Pinned clause M11-011 |
| `crates/samueldb-encoding/src/compatibility.rs` | [Source decision](../../crates/samueldb-encoding/src/compatibility.contract.md#master-clause-reconciliation-r118-m11-014) | Pinned clause M11-014 |
| `crates/samueldb-encoding/src/composite_encoding.rs` | [Source decision](../../crates/samueldb-encoding/src/composite_encoding.contract.md#master-clause-reconciliation-r118-m11-007) | Pinned clause M11-007 |
| `crates/samueldb-encoding/src/decoder.rs` | [Source decision](../../crates/samueldb-encoding/src/decoder.contract.md#master-clause-reconciliation-r117-m11-009) | Pinned clause M11-009 |
| `crates/samueldb-encoding/src/encoder.rs` | [Source decision](../../crates/samueldb-encoding/src/encoder.contract.md#master-clause-reconciliation-r120-m11-016) | Pinned clause M11-016 |
| `crates/samueldb-encoding/src/format_version.rs` | [Source decision](../../crates/samueldb-encoding/src/format_version.contract.md#master-clause-reconciliation-r119-m11-010) | Pinned clause M11-010 |
| `crates/samueldb-encoding/src/interchange.rs` | [Source decision](../../crates/samueldb-encoding/src/interchange.contract.md#master-clause-reconciliation-r120-m11-013) | Pinned clause M11-013 |
| `crates/samueldb-encoding/src/lib.rs` | [Source decision](../../crates/samueldb-encoding/src/lib.contract.md#master-clause-reconciliation-r120-m09-068) | Pinned clause M09-068 |
| `crates/samueldb-encoding/src/numeric_encoding.rs` | [Source decision](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#master-clause-reconciliation-r117-m11-019) | Pinned clause M11-019 |
| `crates/samueldb-encoding/src/type_encoding.rs` | [Source decision](../../crates/samueldb-encoding/src/type_encoding.contract.md#master-clause-reconciliation-r119-m11-003) | Pinned clause M11-003 |
| `crates/samueldb-encoding/src/validation.rs` | [Source decision](../../crates/samueldb-encoding/src/validation.contract.md#master-clause-reconciliation-r120-m11-008) | Pinned clause M11-008 |
| `crates/samueldb-error/src/diagnostic.rs` | [Source decision](../../crates/samueldb-error/src/diagnostic.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-error/src/error.rs` | [Source decision](../../crates/samueldb-error/src/error.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-error/src/error_category.rs` | [Source decision](../../crates/samueldb-error/src/error_category.contract.md#master-clause-reconciliation-r120-m24-012) | Pinned clause M24-012 |
| `crates/samueldb-error/src/error_code.rs` | [Source decision](../../crates/samueldb-error/src/error_code.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-error/src/error_context.rs` | [Source decision](../../crates/samueldb-error/src/error_context.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-error/src/lib.rs` | [Source decision](../../crates/samueldb-error/src/lib.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-error/src/result.rs` | [Source decision](../../crates/samueldb-error/src/result.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-extension-api/src/capability.rs` | [Source decision](../../crates/samueldb-extension-api/src/capability.contract.md#master-clause-reconciliation-r118-m22-004) | Pinned clause M22-004 |
| `crates/samueldb-extension-api/src/compatibility.rs` | [Source decision](../../crates/samueldb-extension-api/src/compatibility.contract.md#master-clause-reconciliation-r117-m22-006) | Pinned clause M22-006 |
| `crates/samueldb-extension-api/src/extension.rs` | [Source decision](../../crates/samueldb-extension-api/src/extension.contract.md#master-clause-reconciliation-r118-m22-010) | Pinned clause M22-010 |
| `crates/samueldb-extension-api/src/lib.rs` | [Source decision](../../crates/samueldb-extension-api/src/lib.contract.md#master-clause-reconciliation-r120-m29-014) | Pinned clause M29-014 |
| `crates/samueldb-extension-api/src/lifecycle.rs` | [Source decision](../../crates/samueldb-extension-api/src/lifecycle.contract.md#master-clause-reconciliation-r119-m22-011) | Pinned clause M22-011 |
| `crates/samueldb-extension-api/src/manifest.rs` | [Source decision](../../crates/samueldb-extension-api/src/manifest.contract.md#master-clause-reconciliation-r117-m22-008) | Pinned clause M22-008 |
| `crates/samueldb-extension-api/src/permission.rs` | [Source decision](../../crates/samueldb-extension-api/src/permission.contract.md#master-clause-reconciliation-r119-m22-005) | Pinned clause M22-005 |
| `crates/samueldb-extension-api/src/portable_function.rs` | [Source decision](../../crates/samueldb-extension-api/src/portable_function.contract.md#master-clause-reconciliation-r120-m22-003) | Pinned clause M22-003 |
| `crates/samueldb-extension-api/src/pure_eval.rs` | [Source decision](../../crates/samueldb-extension-api/src/pure_eval.contract.md#master-clause-reconciliation-r120-m29-007) | Pinned clause M29-007 |
| `crates/samueldb-extension-api/src/pure_validation.rs` | [Source decision](../../crates/samueldb-extension-api/src/pure_validation.contract.md#master-clause-reconciliation-r118-m22-007) | Pinned clause M22-007 |
| `crates/samueldb-extension-api/src/version.rs` | [Source decision](../../crates/samueldb-extension-api/src/version.contract.md#master-clause-reconciliation-r117-m51-007) | Pinned clause M51-007 |
| `crates/samueldb-governance/src/classification.rs` | [Source decision](../../crates/samueldb-governance/src/classification.contract.md#master-clause-reconciliation-r117-m21-005) | Pinned clause M21-005 |
| `crates/samueldb-governance/src/evidence_scope.rs` | [Source decision](../../crates/samueldb-governance/src/evidence_scope.contract.md#master-clause-reconciliation-r119-m21-012) | Pinned clause M21-012 |
| `crates/samueldb-governance/src/lib.rs` | [Source decision](../../crates/samueldb-governance/src/lib.contract.md#master-clause-reconciliation-r120-m21-013) | Pinned clause M21-013 |
| `crates/samueldb-governance/src/lineage.rs` | [Source decision](../../crates/samueldb-governance/src/lineage.contract.md#master-clause-reconciliation-r117-m21-003) | Pinned clause M21-003 |
| `crates/samueldb-governance/src/private_releases.rs` | [Source decision](../../crates/samueldb-governance/src/private_releases.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-governance/src/provenance.rs` | [Source decision](../../crates/samueldb-governance/src/provenance.contract.md#master-clause-reconciliation-r117-m21-004) | Pinned clause M21-004 |
| `crates/samueldb-governance/src/quality.rs` | [Source decision](../../crates/samueldb-governance/src/quality.contract.md#master-clause-reconciliation-r117-m21-006) | Pinned clause M21-006 |
| `crates/samueldb-governance/src/residency.rs` | [Source decision](../../crates/samueldb-governance/src/residency.contract.md#master-clause-reconciliation-r117-m21-009) | Pinned clause M21-009 |
| `crates/samueldb-governance/src/retention.rs` | [Source decision](../../crates/samueldb-governance/src/retention.contract.md#master-clause-reconciliation-r118-m21-008) | Pinned clause M21-008 |
| `crates/samueldb-index-api/src/index.rs` | [Source decision](../../crates/samueldb-index-api/src/index.contract.md#master-clause-reconciliation-r119-m16-008) | Pinned clause M16-008 |
| `crates/samueldb-index-api/src/index_descriptor.rs` | [Source decision](../../crates/samueldb-index-api/src/index_descriptor.contract.md#master-clause-reconciliation-r117-m16-016) | Pinned clause M16-016 |
| `crates/samueldb-index-api/src/index_error.rs` | [Source decision](../../crates/samueldb-index-api/src/index_error.contract.md#master-clause-reconciliation-r117-m16-018) | Pinned clause M16-018 |
| `crates/samueldb-index-api/src/index_key.rs` | [Source decision](../../crates/samueldb-index-api/src/index_key.contract.md#master-clause-reconciliation-r119-m39-142) | Pinned clause M39-142 |
| `crates/samueldb-index-api/src/index_provider.rs` | [Source decision](../../crates/samueldb-index-api/src/index_provider.contract.md#master-clause-reconciliation-r118-m16-001) | Pinned clause M16-001 |
| `crates/samueldb-index-api/src/index_scan.rs` | [Source decision](../../crates/samueldb-index-api/src/index_scan.contract.md#master-clause-reconciliation-r120-m16-012) | Pinned clause M16-012 |
| `crates/samueldb-index-api/src/lib.rs` | [Source decision](../../crates/samueldb-index-api/src/lib.contract.md#master-clause-reconciliation-r119-m09-069) | Pinned clause M09-069 |
| `crates/samueldb-index-btree/src/lib.rs` | [Source decision](../../crates/samueldb-index-btree/src/lib.contract.md#master-clause-reconciliation-r118-m16-004) | Pinned clause M16-004 |
| `crates/samueldb-index-hash/src/lib.rs` | [Source decision](../../crates/samueldb-index-hash/src/lib.contract.md#master-clause-reconciliation-r118-m16-003) | Pinned clause M16-003 |
| `crates/samueldb-index-inverted/src/lib.rs` | [Source decision](../../crates/samueldb-index-inverted/src/lib.contract.md#master-clause-reconciliation-r118-m16-005) | Pinned clause M16-005 |
| `crates/samueldb-index-spatial/src/lib.rs` | [Source decision](../../crates/samueldb-index-spatial/src/lib.contract.md#master-clause-reconciliation-r118-m16-010) | Pinned clause M16-010 |
| `crates/samueldb-index-vector/src/lib.rs` | [Source decision](../../crates/samueldb-index-vector/src/lib.contract.md#master-clause-reconciliation-r118-m16-007) | Pinned clause M16-007 |
| `crates/samueldb-ingestion/src/bulk.rs` | [Source decision](../../crates/samueldb-ingestion/src/bulk.contract.md#master-clause-reconciliation-r120-m05-027) | Pinned clause M05-027 |
| `crates/samueldb-ingestion/src/import.rs` | [Source decision](../../crates/samueldb-ingestion/src/import.contract.md#master-clause-reconciliation-r120-m26-003) | Pinned clause M26-003 |
| `crates/samueldb-ingestion/src/lib.rs` | [Source decision](../../crates/samueldb-ingestion/src/lib.contract.md#master-clause-reconciliation-r120-m53-014) | Pinned clause M53-014 |
| `crates/samueldb-ingestion/src/media_extract_job.rs` | [Source decision](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-ingestion/src/media_stage.rs` | [Source decision](../../crates/samueldb-ingestion/src/media_stage.contract.md#master-clause-reconciliation-r120-m33-009) | Pinned clause M33-009 |
| `crates/samueldb-ingestion/src/pipeline.rs` | [Source decision](../../crates/samueldb-ingestion/src/pipeline.contract.md#master-clause-reconciliation-r120-m05-049) | Pinned clause M05-049 |
| `crates/samueldb-ingestion/src/source.rs` | [Source decision](../../crates/samueldb-ingestion/src/source.contract.md#master-clause-reconciliation-r120-m28-008) | Pinned clause M28-008 |
| `crates/samueldb-ingestion/src/validation.rs` | [Source decision](../../crates/samueldb-ingestion/src/validation.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-migration/src/branch_merge.rs` | [Source decision](../../crates/samueldb-migration/src/branch_merge.contract.md#master-clause-reconciliation-r119-m19-051) | Pinned clause M19-051 |
| `crates/samueldb-migration/src/compatibility.rs` | [Source decision](../../crates/samueldb-migration/src/compatibility.contract.md#master-clause-reconciliation-r120-m26-005) | Pinned clause M26-005 |
| `crates/samueldb-migration/src/executor.rs` | [Source decision](../../crates/samueldb-migration/src/executor.contract.md#master-clause-reconciliation-r120-m26-012) | Pinned clause M26-012 |
| `crates/samueldb-migration/src/lib.rs` | [Source decision](../../crates/samueldb-migration/src/lib.contract.md#master-clause-reconciliation-r120-m39-190) | Pinned clause M39-190 |
| `crates/samueldb-migration/src/mapping_plan.rs` | [Source decision](../../crates/samueldb-migration/src/mapping_plan.contract.md#master-clause-reconciliation-r120-m33-007) | Pinned clause M33-007 |
| `crates/samueldb-migration/src/migration.rs` | [Source decision](../../crates/samueldb-migration/src/migration.contract.md#master-clause-reconciliation-r120-m13-007) | Pinned clause M13-007 |
| `crates/samueldb-migration/src/planner.rs` | [Source decision](../../crates/samueldb-migration/src/planner.contract.md#master-clause-reconciliation-r120-m32-012) | Pinned clause M32-012 |
| `crates/samueldb-migration/src/portable_archive.rs` | [Source decision](../../crates/samueldb-migration/src/portable_archive.contract.md#master-clause-reconciliation-r120-m51-002) | Pinned clause M51-002 |
| `crates/samueldb-migration/src/rollback.rs` | [Source decision](../../crates/samueldb-migration/src/rollback.contract.md#master-clause-reconciliation-r120-m26-007) | Pinned clause M26-007 |
| `crates/samueldb-migration/src/validator.rs` | [Source decision](../../crates/samueldb-migration/src/validator.contract.md#master-clause-reconciliation-r120-m26-006) | Pinned clause M26-006 |
| `crates/samueldb-model/src/adapter.rs` | [Source decision](../../crates/samueldb-model/src/adapter.contract.md#master-clause-reconciliation-r120-m09-067) | Pinned clause M09-067 |
| `crates/samueldb-model/src/digital_twin.rs` | [Source decision](../../crates/samueldb-model/src/digital_twin.contract.md#master-clause-reconciliation-r119-m09-059) | Pinned clause M09-059 |
| `crates/samueldb-model/src/document/document.rs` | [Source decision](../../crates/samueldb-model/src/document/document.contract.md#master-clause-reconciliation-r120-m09-014) | Pinned clause M09-014 |
| `crates/samueldb-model/src/document/mod.rs` | [Source decision](../../crates/samueldb-model/src/document/mod.contract.md#master-clause-reconciliation-r121-m09-015) | Pinned clause M09-015 |
| `crates/samueldb-model/src/document/path.rs` | [Source decision](../../crates/samueldb-model/src/document/path.contract.md#master-clause-reconciliation-r119-m09-017) | Pinned clause M09-017 |
| `crates/samueldb-model/src/document/update.rs` | [Source decision](../../crates/samueldb-model/src/document/update.contract.md#master-clause-reconciliation-r117-m09-019) | Pinned clause M09-019 |
| `crates/samueldb-model/src/domain_event.rs` | [Source decision](../../crates/samueldb-model/src/domain_event.contract.md#master-clause-reconciliation-r121-m01-014) | Pinned clause M01-014 |
| `crates/samueldb-model/src/embedding_space.rs` | [Source decision](../../crates/samueldb-model/src/embedding_space.contract.md#master-clause-reconciliation-r120-m31-004) | Pinned clause M31-004 |
| `crates/samueldb-model/src/event/event.rs` | [Source decision](../../crates/samueldb-model/src/event/event.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/event/event_metadata.rs` | [Source decision](../../crates/samueldb-model/src/event/event_metadata.contract.md#master-clause-reconciliation-r121-m09-037) | Pinned clause M09-037 |
| `crates/samueldb-model/src/event/mod.rs` | [Source decision](../../crates/samueldb-model/src/event/mod.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/graph/edge.rs` | [Source decision](../../crates/samueldb-model/src/graph/edge.contract.md#master-clause-reconciliation-r118-m09-025) | Pinned clause M09-025 |
| `crates/samueldb-model/src/graph/mod.rs` | [Source decision](../../crates/samueldb-model/src/graph/mod.contract.md#master-clause-reconciliation-r119-m09-023) | Pinned clause M09-023 |
| `crates/samueldb-model/src/graph/node.rs` | [Source decision](../../crates/samueldb-model/src/graph/node.contract.md#master-clause-reconciliation-r120-m09-021) | Pinned clause M09-021 |
| `crates/samueldb-model/src/graph/path.rs` | [Source decision](../../crates/samueldb-model/src/graph/path.contract.md#master-clause-reconciliation-r119-m09-027) | Pinned clause M09-027 |
| `crates/samueldb-model/src/graph/traversal.rs` | [Source decision](../../crates/samueldb-model/src/graph/traversal.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/interoperability.rs` | [Source decision](../../crates/samueldb-model/src/interoperability.contract.md#master-clause-reconciliation-r117-m31-010) | Pinned clause M31-010 |
| `crates/samueldb-model/src/key_value/entry.rs` | [Source decision](../../crates/samueldb-model/src/key_value/entry.contract.md#master-clause-reconciliation-r118-m09-033) | Pinned clause M09-033 |
| `crates/samueldb-model/src/key_value/mod.rs` | [Source decision](../../crates/samueldb-model/src/key_value/mod.contract.md#master-clause-reconciliation-r118-m09-035) | Pinned clause M09-035 |
| `crates/samueldb-model/src/key_value/namespace.rs` | [Source decision](../../crates/samueldb-model/src/key_value/namespace.contract.md#master-clause-reconciliation-r119-m09-031) | Pinned clause M09-031 |
| `crates/samueldb-model/src/lib.rs` | [Source decision](../../crates/samueldb-model/src/lib.contract.md#master-clause-reconciliation-r118-m09-074) | Pinned clause M09-074 |
| `crates/samueldb-model/src/media/asset.rs` | [Source decision](../../crates/samueldb-model/src/media/asset.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/media/derivation.rs` | [Source decision](../../crates/samueldb-model/src/media/derivation.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/media/extraction_result.rs` | [Source decision](../../crates/samueldb-model/src/media/extraction_result.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/media/mod.rs` | [Source decision](../../crates/samueldb-model/src/media/mod.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/media/review.rs` | [Source decision](../../crates/samueldb-model/src/media/review.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/media/revision.rs` | [Source decision](../../crates/samueldb-model/src/media/revision.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/media/selector.rs` | [Source decision](../../crates/samueldb-model/src/media/selector.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/model.rs` | [Source decision](../../crates/samueldb-model/src/model.contract.md#master-clause-reconciliation-r121-m05-020) | Pinned clause M05-020 |
| `crates/samueldb-model/src/model_descriptor.rs` | [Source decision](../../crates/samueldb-model/src/model_descriptor.contract.md#master-clause-reconciliation-r120-m09-062) | Pinned clause M09-062 |
| `crates/samueldb-model/src/model_id.rs` | [Source decision](../../crates/samueldb-model/src/model_id.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/relational/column.rs` | [Source decision](../../crates/samueldb-model/src/relational/column.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/relational/constraint.rs` | [Source decision](../../crates/samueldb-model/src/relational/constraint.contract.md#master-clause-reconciliation-r120-m09-007) | Pinned clause M09-007 |
| `crates/samueldb-model/src/relational/mod.rs` | [Source decision](../../crates/samueldb-model/src/relational/mod.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/relational/row.rs` | [Source decision](../../crates/samueldb-model/src/relational/row.contract.md#master-clause-reconciliation-r121-m09-003) | Pinned clause M09-003 |
| `crates/samueldb-model/src/relational/table.rs` | [Source decision](../../crates/samueldb-model/src/relational/table.contract.md#master-clause-reconciliation-r121-m05-013) | Pinned clause M05-013 |
| `crates/samueldb-model/src/relational/view.rs` | [Source decision](../../crates/samueldb-model/src/relational/view.contract.md#master-clause-reconciliation-r118-m09-010) | Pinned clause M09-010 |
| `crates/samueldb-model/src/scientific/dataset.rs` | [Source decision](../../crates/samueldb-model/src/scientific/dataset.contract.md#master-clause-reconciliation-r119-m08-040) | Pinned clause M08-040 |
| `crates/samueldb-model/src/scientific/measurement.rs` | [Source decision](../../crates/samueldb-model/src/scientific/measurement.contract.md#master-clause-reconciliation-r118-m09-060) | Pinned clause M09-060 |
| `crates/samueldb-model/src/scientific/mod.rs` | [Source decision](../../crates/samueldb-model/src/scientific/mod.contract.md#master-clause-reconciliation-r118-m31-015) | Pinned clause M31-015 |
| `crates/samueldb-model/src/scientific/provenance.rs` | [Source decision](../../crates/samueldb-model/src/scientific/provenance.contract.md#master-clause-reconciliation-r119-m09-061) | Pinned clause M09-061 |
| `crates/samueldb-model/src/spatial/coordinate.rs` | [Source decision](../../crates/samueldb-model/src/spatial/coordinate.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/spatial/geometry.rs` | [Source decision](../../crates/samueldb-model/src/spatial/geometry.contract.md#master-clause-reconciliation-r120-m08-032) | Pinned clause M08-032 |
| `crates/samueldb-model/src/spatial/mod.rs` | [Source decision](../../crates/samueldb-model/src/spatial/mod.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/spatial/topology.rs` | [Source decision](../../crates/samueldb-model/src/spatial/topology.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/spatial_topology.rs` | [Source decision](../../crates/samueldb-model/src/spatial_topology.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/temporal_relationship.rs` | [Source decision](../../crates/samueldb-model/src/temporal_relationship.contract.md#master-clause-reconciliation-r117-m09-029) | Pinned clause M09-029 |
| `crates/samueldb-model/src/tensor/dimension.rs` | [Source decision](../../crates/samueldb-model/src/tensor/dimension.contract.md#master-clause-reconciliation-r117-m09-052) | Pinned clause M09-052 |
| `crates/samueldb-model/src/tensor/mod.rs` | [Source decision](../../crates/samueldb-model/src/tensor/mod.contract.md#master-clause-reconciliation-r120-m08-029) | Pinned clause M08-029 |
| `crates/samueldb-model/src/tensor/shape.rs` | [Source decision](../../crates/samueldb-model/src/tensor/shape.contract.md#master-clause-reconciliation-r120-m09-051) | Pinned clause M09-051 |
| `crates/samueldb-model/src/tensor/sparsity.rs` | [Source decision](../../crates/samueldb-model/src/tensor/sparsity.contract.md#master-clause-reconciliation-r119-m09-053) | Pinned clause M09-053 |
| `crates/samueldb-model/src/tensor/tensor.rs` | [Source decision](../../crates/samueldb-model/src/tensor/tensor.contract.md#master-clause-reconciliation-r118-m09-056) | Pinned clause M09-056 |
| `crates/samueldb-model/src/timeseries/mod.rs` | [Source decision](../../crates/samueldb-model/src/timeseries/mod.contract.md#master-clause-reconciliation-r121-m09-040) | Pinned clause M09-040 |
| `crates/samueldb-model/src/timeseries/sample.rs` | [Source decision](../../crates/samueldb-model/src/timeseries/sample.contract.md#master-clause-reconciliation-r119-m09-036) | Pinned clause M09-036 |
| `crates/samueldb-model/src/timeseries/timestamp.rs` | [Source decision](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#master-clause-reconciliation-r118-m09-038) | Pinned clause M09-038 |
| `crates/samueldb-model/src/timeseries/window.rs` | [Source decision](../../crates/samueldb-model/src/timeseries/window.contract.md#master-clause-reconciliation-r117-m09-041) | Pinned clause M09-041 |
| `crates/samueldb-model/src/vector/embedding.rs` | [Source decision](../../crates/samueldb-model/src/vector/embedding.contract.md#master-clause-reconciliation-r117-m09-050) | Pinned clause M09-050 |
| `crates/samueldb-model/src/vector/metric.rs` | [Source decision](../../crates/samueldb-model/src/vector/metric.contract.md#master-clause-reconciliation-r119-m09-046) | Pinned clause M09-046 |
| `crates/samueldb-model/src/vector/mod.rs` | [Source decision](../../crates/samueldb-model/src/vector/mod.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-model/src/vector/vector.rs` | [Source decision](../../crates/samueldb-model/src/vector/vector.contract.md#master-clause-reconciliation-r120-m08-028) | Pinned clause M08-028 |
| `crates/samueldb-mvcc/src/branch_base.rs` | [Source decision](../../crates/samueldb-mvcc/src/branch_base.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-mvcc/src/conflict.rs` | [Source decision](../../crates/samueldb-mvcc/src/conflict.contract.md#master-clause-reconciliation-r117-m14-026) | Pinned clause M14-026 |
| `crates/samueldb-mvcc/src/garbage_collection.rs` | [Source decision](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#master-clause-reconciliation-r118-m14-029) | Pinned clause M14-029 |
| `crates/samueldb-mvcc/src/lib.rs` | [Source decision](../../crates/samueldb-mvcc/src/lib.contract.md#master-clause-reconciliation-r118-m14-022) | Pinned clause M14-022 |
| `crates/samueldb-mvcc/src/retention.rs` | [Source decision](../../crates/samueldb-mvcc/src/retention.contract.md#master-clause-reconciliation-r117-m14-027) | Pinned clause M14-027 |
| `crates/samueldb-mvcc/src/snapshot.rs` | [Source decision](../../crates/samueldb-mvcc/src/snapshot.contract.md#master-clause-reconciliation-r117-m14-007) | Pinned clause M14-007 |
| `crates/samueldb-mvcc/src/vacuum.rs` | [Source decision](../../crates/samueldb-mvcc/src/vacuum.contract.md#master-clause-reconciliation-r117-m14-028) | Pinned clause M14-028 |
| `crates/samueldb-mvcc/src/version.rs` | [Source decision](../../crates/samueldb-mvcc/src/version.contract.md#master-clause-reconciliation-r117-m14-021) | Pinned clause M14-021 |
| `crates/samueldb-mvcc/src/visibility.rs` | [Source decision](../../crates/samueldb-mvcc/src/visibility.contract.md#master-clause-reconciliation-r117-m14-008) | Pinned clause M14-008 |
| `crates/samueldb-numeric/src/arithmetic.rs` | [Source decision](../../crates/samueldb-numeric/src/arithmetic.contract.md#master-clause-reconciliation-r118-m10-066) | Pinned clause M10-066 |
| `crates/samueldb-numeric/src/bigdecimal.rs` | [Source decision](../../crates/samueldb-numeric/src/bigdecimal.contract.md#master-clause-reconciliation-r117-m10-021) | Pinned clause M10-021 |
| `crates/samueldb-numeric/src/bigfloat.rs` | [Source decision](../../crates/samueldb-numeric/src/bigfloat.contract.md#master-clause-reconciliation-r119-m10-041) | Pinned clause M10-041 |
| `crates/samueldb-numeric/src/bigint.rs` | [Source decision](../../crates/samueldb-numeric/src/bigint.contract.md#master-clause-reconciliation-r118-m10-006) | Pinned clause M10-006 |
| `crates/samueldb-numeric/src/bigrational.rs` | [Source decision](../../crates/samueldb-numeric/src/bigrational.contract.md#master-clause-reconciliation-r117-m10-035) | Pinned clause M10-035 |
| `crates/samueldb-numeric/src/comparison.rs` | [Source decision](../../crates/samueldb-numeric/src/comparison.contract.md#master-clause-reconciliation-r119-m10-069) | Pinned clause M10-069 |
| `crates/samueldb-numeric/src/complex.rs` | [Source decision](../../crates/samueldb-numeric/src/complex.contract.md#master-clause-reconciliation-r119-m10-056) | Pinned clause M10-056 |
| `crates/samueldb-numeric/src/conversion.rs` | [Source decision](../../crates/samueldb-numeric/src/conversion.contract.md#master-clause-reconciliation-r119-m10-046) | Pinned clause M10-046 |
| `crates/samueldb-numeric/src/digit_count.rs` | [Source decision](../../crates/samueldb-numeric/src/digit_count.contract.md#master-clause-reconciliation-r121-m05-003) | Pinned clause M05-003 |
| `crates/samueldb-numeric/src/expression.rs` | [Source decision](../../crates/samueldb-numeric/src/expression.contract.md#master-clause-reconciliation-r118-m10-051) | Pinned clause M10-051 |
| `crates/samueldb-numeric/src/formatting.rs` | [Source decision](../../crates/samueldb-numeric/src/formatting.contract.md#master-clause-reconciliation-r117-m10-026) | Pinned clause M10-026 |
| `crates/samueldb-numeric/src/interval.rs` | [Source decision](../../crates/samueldb-numeric/src/interval.contract.md#master-clause-reconciliation-r118-m10-057) | Pinned clause M10-057 |
| `crates/samueldb-numeric/src/lib.rs` | [Source decision](../../crates/samueldb-numeric/src/lib.contract.md#master-clause-reconciliation-r120-m10-002) | Pinned clause M10-002 |
| `crates/samueldb-numeric/src/limb.rs` | [Source decision](../../crates/samueldb-numeric/src/limb.contract.md#master-clause-reconciliation-r117-m10-018) | Pinned clause M10-018 |
| `crates/samueldb-numeric/src/measurement_context.rs` | [Source decision](../../crates/samueldb-numeric/src/measurement_context.contract.md#master-clause-reconciliation-r120-m10-060) | Pinned clause M10-060 |
| `crates/samueldb-numeric/src/parsing.rs` | [Source decision](../../crates/samueldb-numeric/src/parsing.contract.md#master-clause-reconciliation-r119-m10-017) | Pinned clause M10-017 |
| `crates/samueldb-numeric/src/precision.rs` | [Source decision](../../crates/samueldb-numeric/src/precision.contract.md#master-clause-reconciliation-r117-m10-043) | Pinned clause M10-043 |
| `crates/samueldb-numeric/src/rounding.rs` | [Source decision](../../crates/samueldb-numeric/src/rounding.contract.md#master-clause-reconciliation-r118-m10-023) | Pinned clause M10-023 |
| `crates/samueldb-numeric/src/sign.rs` | [Source decision](../../crates/samueldb-numeric/src/sign.contract.md#master-clause-reconciliation-r120-m10-004) | Pinned clause M10-004 |
| `crates/samueldb-numeric/src/symbolic.rs` | [Source decision](../../crates/samueldb-numeric/src/symbolic.contract.md#master-clause-reconciliation-r117-m10-054) | Pinned clause M10-054 |
| `crates/samueldb-numeric/src/units.rs` | [Source decision](../../crates/samueldb-numeric/src/units.contract.md#master-clause-reconciliation-r120-m10-058) | Pinned clause M10-058 |
| `crates/samueldb-observability/src/diagnostics.rs` | [Source decision](../../crates/samueldb-observability/src/diagnostics.contract.md#master-clause-reconciliation-r118-m24-014) | Pinned clause M24-014 |
| `crates/samueldb-observability/src/health.rs` | [Source decision](../../crates/samueldb-observability/src/health.contract.md#master-clause-reconciliation-r117-m24-013) | Pinned clause M24-013 |
| `crates/samueldb-observability/src/lib.rs` | [Source decision](../../crates/samueldb-observability/src/lib.contract.md#master-clause-reconciliation-r119-m24-015) | Pinned clause M24-015 |
| `crates/samueldb-observability/src/logging.rs` | [Source decision](../../crates/samueldb-observability/src/logging.contract.md#master-clause-reconciliation-r118-m24-002) | Pinned clause M24-002 |
| `crates/samueldb-observability/src/metrics.rs` | [Source decision](../../crates/samueldb-observability/src/metrics.contract.md#master-clause-reconciliation-r117-m24-003) | Pinned clause M24-003 |
| `crates/samueldb-observability/src/redaction.rs` | [Source decision](../../crates/samueldb-observability/src/redaction.contract.md#master-clause-reconciliation-r117-m24-016) | Pinned clause M24-016 |
| `crates/samueldb-observability/src/tracing.rs` | [Source decision](../../crates/samueldb-observability/src/tracing.contract.md#master-clause-reconciliation-r117-m24-004) | Pinned clause M24-004 |
| `crates/samueldb-platform/src/accelerator.rs` | [Source decision](../../crates/samueldb-platform/src/accelerator.contract.md#master-clause-reconciliation-r119-m30-008) | Pinned clause M30-008 |
| `crates/samueldb-platform/src/capabilities.rs` | [Source decision](../../crates/samueldb-platform/src/capabilities.contract.md#master-clause-reconciliation-r119-m30-012) | Pinned clause M30-012 |
| `crates/samueldb-platform/src/filesystem.rs` | [Source decision](../../crates/samueldb-platform/src/filesystem.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-platform/src/lib.rs` | [Source decision](../../crates/samueldb-platform/src/lib.contract.md#master-clause-reconciliation-r119-m36-025) | Pinned clause M36-025 |
| `crates/samueldb-platform/src/memory.rs` | [Source decision](../../crates/samueldb-platform/src/memory.contract.md#master-clause-reconciliation-r119-m30-004) | Pinned clause M30-004 |
| `crates/samueldb-platform/src/memory_provider.rs` | [Source decision](../../crates/samueldb-platform/src/memory_provider.contract.md#master-clause-reconciliation-r120-m05-024) | Pinned clause M05-024 |
| `crates/samueldb-platform/src/network.rs` | [Source decision](../../crates/samueldb-platform/src/network.contract.md#master-clause-reconciliation-r119-m19-010) | Pinned clause M19-010 |
| `crates/samueldb-platform/src/platform.rs` | [Source decision](../../crates/samueldb-platform/src/platform.contract.md#master-clause-reconciliation-r120-m05-039) | Pinned clause M05-039 |
| `crates/samueldb-platform/src/processor.rs` | [Source decision](../../crates/samueldb-platform/src/processor.contract.md#master-clause-reconciliation-r119-m30-003) | Pinned clause M30-003 |
| `crates/samueldb-platform/src/provider.rs` | [Source decision](../../crates/samueldb-platform/src/provider.contract.md#master-clause-reconciliation-r120-m18-003) | Pinned clause M18-003 |
| `crates/samueldb-protocol/src/codec.rs` | [Source decision](../../crates/samueldb-protocol/src/codec.contract.md#master-clause-reconciliation-r119-m20-017) | Pinned clause M20-017 |
| `crates/samueldb-protocol/src/error.rs` | [Source decision](../../crates/samueldb-protocol/src/error.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-protocol/src/framing.rs` | [Source decision](../../crates/samueldb-protocol/src/framing.contract.md#master-clause-reconciliation-r120-m29-009) | Pinned clause M29-009 |
| `crates/samueldb-protocol/src/handshake.rs` | [Source decision](../../crates/samueldb-protocol/src/handshake.contract.md#master-clause-reconciliation-r119-m20-012) | Pinned clause M20-012 |
| `crates/samueldb-protocol/src/lib.rs` | [Source decision](../../crates/samueldb-protocol/src/lib.contract.md#master-clause-reconciliation-r119-m51-006) | Pinned clause M51-006 |
| `crates/samueldb-protocol/src/message.rs` | [Source decision](../../crates/samueldb-protocol/src/message.contract.md#master-clause-reconciliation-r120-m51-008) | Pinned clause M51-008 |
| `crates/samueldb-protocol/src/negotiation.rs` | [Source decision](../../crates/samueldb-protocol/src/negotiation.contract.md#master-clause-reconciliation-r117-m27-014) | Pinned clause M27-014 |
| `crates/samueldb-protocol/src/version.rs` | [Source decision](../../crates/samueldb-protocol/src/version.contract.md#master-clause-reconciliation-r117-m26-008) | Pinned clause M26-008 |
| `crates/samueldb-query/src/cancellation.rs` | [Source decision](../../crates/samueldb-query/src/cancellation.contract.md#master-clause-reconciliation-r117-m39-153) | Pinned clause M39-153 |
| `crates/samueldb-query/src/execution/aggregation.rs` | [Source decision](../../crates/samueldb-query/src/execution/aggregation.contract.md#master-clause-reconciliation-r117-m09-012) | Pinned clause M09-012 |
| `crates/samueldb-query/src/execution/distributed.rs` | [Source decision](../../crates/samueldb-query/src/execution/distributed.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/execution/document_path.rs` | [Source decision](../../crates/samueldb-query/src/execution/document_path.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/execution/exact_nearest.rs` | [Source decision](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#master-clause-reconciliation-r120-m09-048) | Pinned clause M09-048 |
| `crates/samueldb-query/src/execution/executor.rs` | [Source decision](../../crates/samueldb-query/src/execution/executor.contract.md#master-clause-reconciliation-r119-m39-152) | Pinned clause M39-152 |
| `crates/samueldb-query/src/execution/filter.rs` | [Source decision](../../crates/samueldb-query/src/execution/filter.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/execution/graph_match.rs` | [Source decision](../../crates/samueldb-query/src/execution/graph_match.contract.md#master-clause-reconciliation-r120-m09-022) | Pinned clause M09-022 |
| `crates/samueldb-query/src/execution/historical.rs` | [Source decision](../../crates/samueldb-query/src/execution/historical.contract.md#master-clause-reconciliation-r120-m09-043) | Pinned clause M09-043 |
| `crates/samueldb-query/src/execution/incremental_view.rs` | [Source decision](../../crates/samueldb-query/src/execution/incremental_view.contract.md#master-clause-reconciliation-r120-m09-009) | Pinned clause M09-009 |
| `crates/samueldb-query/src/execution/join.rs` | [Source decision](../../crates/samueldb-query/src/execution/join.contract.md#master-clause-reconciliation-r117-m09-011) | Pinned clause M09-011 |
| `crates/samueldb-query/src/execution/media_read.rs` | [Source decision](../../crates/samueldb-query/src/execution/media_read.contract.md#master-clause-reconciliation-r120-m09-058) | Pinned clause M09-058 |
| `crates/samueldb-query/src/execution/media_search.rs` | [Source decision](../../crates/samueldb-query/src/execution/media_search.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/execution/mod.rs` | [Source decision](../../crates/samueldb-query/src/execution/mod.contract.md#master-clause-reconciliation-r119-m39-160) | Pinned clause M39-160 |
| `crates/samueldb-query/src/execution/operator.rs` | [Source decision](../../crates/samueldb-query/src/execution/operator.contract.md#master-clause-reconciliation-r121-m08-052) | Pinned clause M08-052 |
| `crates/samueldb-query/src/execution/pipeline.rs` | [Source decision](../../crates/samueldb-query/src/execution/pipeline.contract.md#master-clause-reconciliation-r119-m39-159) | Pinned clause M39-159 |
| `crates/samueldb-query/src/execution/policy_barrier.rs` | [Source decision](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/execution/recursive.rs` | [Source decision](../../crates/samueldb-query/src/execution/recursive.contract.md#master-clause-reconciliation-r117-m09-026) | Pinned clause M09-026 |
| `crates/samueldb-query/src/execution/sort.rs` | [Source decision](../../crates/samueldb-query/src/execution/sort.contract.md#master-clause-reconciliation-r117-m09-070) | Pinned clause M09-070 |
| `crates/samueldb-query/src/execution/spatial_filter.rs` | [Source decision](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#master-clause-reconciliation-r120-m16-015) | Pinned clause M16-015 |
| `crates/samueldb-query/src/execution/spatial_join.rs` | [Source decision](../../crates/samueldb-query/src/execution/spatial_join.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/execution/spill.rs` | [Source decision](../../crates/samueldb-query/src/execution/spill.contract.md#master-clause-reconciliation-r119-m17-008) | Pinned clause M17-008 |
| `crates/samueldb-query/src/execution/subscription_filter.rs` | [Source decision](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#master-clause-reconciliation-r117-m39-229) | Pinned clause M39-229 |
| `crates/samueldb-query/src/execution/tensor_slice.rs` | [Source decision](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#master-clause-reconciliation-r118-m09-054) | Pinned clause M09-054 |
| `crates/samueldb-query/src/execution/time_buckets.rs` | [Source decision](../../crates/samueldb-query/src/execution/time_buckets.contract.md#master-clause-reconciliation-r118-m09-039) | Pinned clause M09-039 |
| `crates/samueldb-query/src/explain.rs` | [Source decision](../../crates/samueldb-query/src/explain.contract.md#master-clause-reconciliation-r117-m39-154) | Pinned clause M39-154 |
| `crates/samueldb-query/src/expression.rs` | [Source decision](../../crates/samueldb-query/src/expression.contract.md#master-clause-reconciliation-r119-m39-147) | Pinned clause M39-147 |
| `crates/samueldb-query/src/federation.rs` | [Source decision](../../crates/samueldb-query/src/federation.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/language/document/mod.rs` | [Source decision](../../crates/samueldb-query/src/language/document/mod.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/language/graph/mod.rs` | [Source decision](../../crates/samueldb-query/src/language/graph/mod.contract.md#master-clause-reconciliation-r121-m09-024) | Pinned clause M09-024 |
| `crates/samueldb-query/src/language/mod.rs` | [Source decision](../../crates/samueldb-query/src/language/mod.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/language/sql/ast.rs` | [Source decision](../../crates/samueldb-query/src/language/sql/ast.contract.md#master-clause-reconciliation-r118-m15-017) | Pinned clause M15-017 |
| `crates/samueldb-query/src/language/sql/lexer.rs` | [Source decision](../../crates/samueldb-query/src/language/sql/lexer.contract.md#master-clause-reconciliation-r120-m39-148) | Pinned clause M39-148 |
| `crates/samueldb-query/src/language/sql/mod.rs` | [Source decision](../../crates/samueldb-query/src/language/sql/mod.contract.md#master-clause-reconciliation-r118-m15-003) | Pinned clause M15-003 |
| `crates/samueldb-query/src/language/sql/parser.rs` | [Source decision](../../crates/samueldb-query/src/language/sql/parser.contract.md#master-clause-reconciliation-r118-m15-014) | Pinned clause M15-014 |
| `crates/samueldb-query/src/language/sql/validation.rs` | [Source decision](../../crates/samueldb-query/src/language/sql/validation.contract.md#master-clause-reconciliation-r118-m15-033) | Pinned clause M15-033 |
| `crates/samueldb-query/src/language/timeseries/mod.rs` | [Source decision](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/language/vector/mod.rs` | [Source decision](../../crates/samueldb-query/src/language/vector/mod.contract.md#master-clause-reconciliation-r120-m09-044) | Pinned clause M09-044 |
| `crates/samueldb-query/src/lib.rs` | [Source decision](../../crates/samueldb-query/src/lib.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-query/src/logical_plan.rs` | [Source decision](../../crates/samueldb-query/src/logical_plan.contract.md#master-clause-reconciliation-r118-m09-072) | Pinned clause M09-072 |
| `crates/samueldb-query/src/optimizer/cost.rs` | [Source decision](../../crates/samueldb-query/src/optimizer/cost.contract.md#master-clause-reconciliation-r117-m17-006) | Pinned clause M17-006 |
| `crates/samueldb-query/src/optimizer/mod.rs` | [Source decision](../../crates/samueldb-query/src/optimizer/mod.contract.md#master-clause-reconciliation-r119-m16-006) | Pinned clause M16-006 |
| `crates/samueldb-query/src/optimizer/plan_selection.rs` | [Source decision](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#master-clause-reconciliation-r119-m17-019) | Pinned clause M17-019 |
| `crates/samueldb-query/src/optimizer/rules.rs` | [Source decision](../../crates/samueldb-query/src/optimizer/rules.contract.md#master-clause-reconciliation-r117-m16-017) | Pinned clause M16-017 |
| `crates/samueldb-query/src/optimizer/statistics.rs` | [Source decision](../../crates/samueldb-query/src/optimizer/statistics.contract.md#master-clause-reconciliation-r119-m17-023) | Pinned clause M17-023 |
| `crates/samueldb-query/src/parameter.rs` | [Source decision](../../crates/samueldb-query/src/parameter.contract.md#master-clause-reconciliation-r117-m09-066) | Pinned clause M09-066 |
| `crates/samueldb-query/src/physical_plan.rs` | [Source decision](../../crates/samueldb-query/src/physical_plan.contract.md#master-clause-reconciliation-r119-m17-026) | Pinned clause M17-026 |
| `crates/samueldb-query/src/profile.rs` | [Source decision](../../crates/samueldb-query/src/profile.contract.md#master-clause-reconciliation-r120-m09-001) | Pinned clause M09-001 |
| `crates/samueldb-query/src/reproducibility.rs` | [Source decision](../../crates/samueldb-query/src/reproducibility.contract.md#master-clause-reconciliation-r117-m10-068) | Pinned clause M10-068 |
| `crates/samueldb-query/src/retrieval.rs` | [Source decision](../../crates/samueldb-query/src/retrieval.contract.md#master-clause-reconciliation-r119-m09-049) | Pinned clause M09-049 |
| `crates/samueldb-query/src/statement.rs` | [Source decision](../../crates/samueldb-query/src/statement.contract.md#master-clause-reconciliation-r119-m39-149) | Pinned clause M39-149 |
| `crates/samueldb-query/src/validation.rs` | [Source decision](../../crates/samueldb-query/src/validation.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-recovery/src/analysis.rs` | [Source decision](../../crates/samueldb-recovery/src/analysis.contract.md#master-clause-reconciliation-r118-m14-044) | Pinned clause M14-044 |
| `crates/samueldb-recovery/src/lib.rs` | [Source decision](../../crates/samueldb-recovery/src/lib.contract.md#master-clause-reconciliation-r120-m39-107) | Pinned clause M39-107 |
| `crates/samueldb-recovery/src/protected_authority.rs` | [Source decision](../../crates/samueldb-recovery/src/protected_authority.contract.md#master-clause-reconciliation-r120-m12-032) | Pinned clause M12-032 |
| `crates/samueldb-recovery/src/recovery_state.rs` | [Source decision](../../crates/samueldb-recovery/src/recovery_state.contract.md#master-clause-reconciliation-r119-m23-013) | Pinned clause M23-013 |
| `crates/samueldb-recovery/src/redo.rs` | [Source decision](../../crates/samueldb-recovery/src/redo.contract.md#master-clause-reconciliation-r119-m39-116) | Pinned clause M39-116 |
| `crates/samueldb-recovery/src/replay.rs` | [Source decision](../../crates/samueldb-recovery/src/replay.contract.md#master-clause-reconciliation-r118-m14-041) | Pinned clause M14-041 |
| `crates/samueldb-recovery/src/scrub.rs` | [Source decision](../../crates/samueldb-recovery/src/scrub.contract.md#master-clause-reconciliation-r119-m12-010) | Pinned clause M12-010 |
| `crates/samueldb-recovery/src/undo.rs` | [Source decision](../../crates/samueldb-recovery/src/undo.contract.md#master-clause-reconciliation-r117-m13-015) | Pinned clause M13-015 |
| `crates/samueldb-recovery/src/validation.rs` | [Source decision](../../crates/samueldb-recovery/src/validation.contract.md#master-clause-reconciliation-r119-m13-010) | Pinned clause M13-010 |
| `crates/samueldb-registry/src/compatibility.rs` | [Source decision](../../crates/samueldb-registry/src/compatibility.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-registry/src/descriptor.rs` | [Source decision](../../crates/samueldb-registry/src/descriptor.contract.md#master-clause-reconciliation-r120-m22-002) | Pinned clause M22-002 |
| `crates/samueldb-registry/src/discovery.rs` | [Source decision](../../crates/samueldb-registry/src/discovery.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-registry/src/lib.rs` | [Source decision](../../crates/samueldb-registry/src/lib.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-registry/src/negotiation.rs` | [Source decision](../../crates/samueldb-registry/src/negotiation.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-registry/src/provider.rs` | [Source decision](../../crates/samueldb-registry/src/provider.contract.md#master-clause-reconciliation-r120-m29-003) | Pinned clause M29-003 |
| `crates/samueldb-registry/src/registration.rs` | [Source decision](../../crates/samueldb-registry/src/registration.contract.md#master-clause-reconciliation-r118-m22-009) | Pinned clause M22-009 |
| `crates/samueldb-registry/src/registry.rs` | [Source decision](../../crates/samueldb-registry/src/registry.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-replication/src/acknowledgement.rs` | [Source decision](../../crates/samueldb-replication/src/acknowledgement.contract.md#master-clause-reconciliation-r119-m36-022) | Pinned clause M36-022 |
| `crates/samueldb-replication/src/apply.rs` | [Source decision](../../crates/samueldb-replication/src/apply.contract.md#master-clause-reconciliation-r118-m19-007) | Pinned clause M19-007 |
| `crates/samueldb-replication/src/lag.rs` | [Source decision](../../crates/samueldb-replication/src/lag.contract.md#master-clause-reconciliation-r117-m19-031) | Pinned clause M19-031 |
| `crates/samueldb-replication/src/lib.rs` | [Source decision](../../crates/samueldb-replication/src/lib.contract.md#master-clause-reconciliation-r119-m18-004) | Pinned clause M18-004 |
| `crates/samueldb-replication/src/repair.rs` | [Source decision](../../crates/samueldb-replication/src/repair.contract.md#master-clause-reconciliation-r118-m19-033) | Pinned clause M19-033 |
| `crates/samueldb-replication/src/replica.rs` | [Source decision](../../crates/samueldb-replication/src/replica.contract.md#master-clause-reconciliation-r118-m19-034) | Pinned clause M19-034 |
| `crates/samueldb-replication/src/stream.rs` | [Source decision](../../crates/samueldb-replication/src/stream.contract.md#master-clause-reconciliation-r120-m39-202) | Pinned clause M39-202 |
| `crates/samueldb-replication/src/verification.rs` | [Source decision](../../crates/samueldb-replication/src/verification.contract.md#master-clause-reconciliation-r117-m19-032) | Pinned clause M19-032 |
| `crates/samueldb-resource/src/accounting.rs` | [Source decision](../../crates/samueldb-resource/src/accounting.contract.md#master-clause-reconciliation-r119-m38-007) | Pinned clause M38-007 |
| `crates/samueldb-resource/src/admission.rs` | [Source decision](../../crates/samueldb-resource/src/admission.contract.md#master-clause-reconciliation-r119-m36-005) | Pinned clause M36-005 |
| `crates/samueldb-resource/src/backpressure.rs` | [Source decision](../../crates/samueldb-resource/src/backpressure.contract.md#master-clause-reconciliation-r120-m05-028) | Pinned clause M05-028 |
| `crates/samueldb-resource/src/budget.rs` | [Source decision](../../crates/samueldb-resource/src/budget.contract.md#master-clause-reconciliation-r120-m39-039) | Pinned clause M39-039 |
| `crates/samueldb-resource/src/estimate.rs` | [Source decision](../../crates/samueldb-resource/src/estimate.contract.md#master-clause-reconciliation-r118-m05-026) | Pinned clause M05-026 |
| `crates/samueldb-resource/src/lib.rs` | [Source decision](../../crates/samueldb-resource/src/lib.contract.md#master-clause-reconciliation-r120-m39-092) | Pinned clause M39-092 |
| `crates/samueldb-resource/src/priority.rs` | [Source decision](../../crates/samueldb-resource/src/priority.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-resource/src/reservation.rs` | [Source decision](../../crates/samueldb-resource/src/reservation.contract.md#master-clause-reconciliation-r120-m56-010) | Pinned clause M56-010 |
| `crates/samueldb-resource/src/usage.rs` | [Source decision](../../crates/samueldb-resource/src/usage.contract.md#master-clause-reconciliation-r117-m14-032) | Pinned clause M14-032 |
| `crates/samueldb-schema/src/compatibility.rs` | [Source decision](../../crates/samueldb-schema/src/compatibility.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-schema/src/constraint.rs` | [Source decision](../../crates/samueldb-schema/src/constraint.contract.md#master-clause-reconciliation-r119-m09-006) | Pinned clause M09-006 |
| `crates/samueldb-schema/src/evolution.rs` | [Source decision](../../crates/samueldb-schema/src/evolution.contract.md#master-clause-reconciliation-r119-m09-008) | Pinned clause M09-008 |
| `crates/samueldb-schema/src/field.rs` | [Source decision](../../crates/samueldb-schema/src/field.contract.md#master-clause-reconciliation-r118-m09-004) | Pinned clause M09-004 |
| `crates/samueldb-schema/src/lib.rs` | [Source decision](../../crates/samueldb-schema/src/lib.contract.md#master-clause-reconciliation-r120-m39-122) | Pinned clause M39-122 |
| `crates/samueldb-schema/src/migration.rs` | [Source decision](../../crates/samueldb-schema/src/migration.contract.md#master-clause-reconciliation-r120-m39-123) | Pinned clause M39-123 |
| `crates/samueldb-schema/src/schema.rs` | [Source decision](../../crates/samueldb-schema/src/schema.contract.md#master-clause-reconciliation-r120-m09-016) | Pinned clause M09-016 |
| `crates/samueldb-schema/src/schema_id.rs` | [Source decision](../../crates/samueldb-schema/src/schema_id.contract.md#master-clause-reconciliation-r120-m39-120) | Pinned clause M39-120 |
| `crates/samueldb-schema/src/schema_version.rs` | [Source decision](../../crates/samueldb-schema/src/schema_version.contract.md#master-clause-reconciliation-r120-m09-020) | Pinned clause M09-020 |
| `crates/samueldb-schema/src/validation.rs` | [Source decision](../../crates/samueldb-schema/src/validation.contract.md#master-clause-reconciliation-r118-m09-005) | Pinned clause M09-005 |
| `crates/samueldb-security/src/audit.rs` | [Source decision](../../crates/samueldb-security/src/audit.contract.md#master-clause-reconciliation-r118-m20-016) | Pinned clause M20-016 |
| `crates/samueldb-security/src/authorization.rs` | [Source decision](../../crates/samueldb-security/src/authorization.contract.md#master-clause-reconciliation-r119-m20-004) | Pinned clause M20-004 |
| `crates/samueldb-security/src/classification.rs` | [Source decision](../../crates/samueldb-security/src/classification.contract.md#master-clause-reconciliation-r120-m20-020) | Pinned clause M20-020 |
| `crates/samueldb-security/src/encryption.rs` | [Source decision](../../crates/samueldb-security/src/encryption.contract.md#master-clause-reconciliation-r118-m20-011) | Pinned clause M20-011 |
| `crates/samueldb-security/src/key_management.rs` | [Source decision](../../crates/samueldb-security/src/key_management.contract.md#master-clause-reconciliation-r119-m20-013) | Pinned clause M20-013 |
| `crates/samueldb-security/src/key_registry.rs` | [Source decision](../../crates/samueldb-security/src/key_registry.contract.md#master-clause-reconciliation-r118-m20-014) | Pinned clause M20-014 |
| `crates/samueldb-security/src/lib.rs` | [Source decision](../../crates/samueldb-security/src/lib.contract.md#master-clause-reconciliation-r119-m53-021) | Pinned clause M53-021 |
| `crates/samueldb-security/src/masking.rs` | [Source decision](../../crates/samueldb-security/src/masking.contract.md#master-clause-reconciliation-r118-m20-010) | Pinned clause M20-010 |
| `crates/samueldb-security/src/permission.rs` | [Source decision](../../crates/samueldb-security/src/permission.contract.md#master-clause-reconciliation-r118-m20-007) | Pinned clause M20-007 |
| `crates/samueldb-security/src/policy.rs` | [Source decision](../../crates/samueldb-security/src/policy.contract.md#master-clause-reconciliation-r121-m20-009) | Pinned clause M20-009 |
| `crates/samueldb-security/src/policy_admin.rs` | [Source decision](../../crates/samueldb-security/src/policy_admin.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-security/src/policy_expression.rs` | [Source decision](../../crates/samueldb-security/src/policy_expression.contract.md#master-clause-reconciliation-r118-m20-006) | Pinned clause M20-006 |
| `crates/samueldb-security/src/policy_fence.rs` | [Source decision](../../crates/samueldb-security/src/policy_fence.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-security/src/principal.rs` | [Source decision](../../crates/samueldb-security/src/principal.contract.md#master-clause-reconciliation-r118-m20-003) | Pinned clause M20-003 |
| `crates/samueldb-security/src/privacy.rs` | [Source decision](../../crates/samueldb-security/src/privacy.contract.md#master-clause-reconciliation-r117-m21-011) | Pinned clause M21-011 |
| `crates/samueldb-security/src/retention.rs` | [Source decision](../../crates/samueldb-security/src/retention.contract.md#master-clause-reconciliation-r119-m21-014) | Pinned clause M21-014 |
| `crates/samueldb-security/src/share_grant.rs` | [Source decision](../../crates/samueldb-security/src/share_grant.contract.md#master-clause-reconciliation-r120-m20-021) | Pinned clause M20-021 |
| `crates/samueldb-server/src/admission.rs` | [Source decision](../../crates/samueldb-server/src/admission.contract.md#master-clause-reconciliation-r119-m53-013) | Pinned clause M53-013 |
| `crates/samueldb-server/src/connection.rs` | [Source decision](../../crates/samueldb-server/src/connection.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-server/src/lib.rs` | [Source decision](../../crates/samueldb-server/src/lib.contract.md#master-clause-reconciliation-r120-m25-002) | Pinned clause M25-002 |
| `crates/samueldb-server/src/listener.rs` | [Source decision](../../crates/samueldb-server/src/listener.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-server/src/request.rs` | [Source decision](../../crates/samueldb-server/src/request.contract.md#master-clause-reconciliation-r118-m15-040) | Pinned clause M15-040 |
| `crates/samueldb-server/src/server.rs` | [Source decision](../../crates/samueldb-server/src/server.contract.md#master-clause-reconciliation-r119-m28-010) | Pinned clause M28-010 |
| `crates/samueldb-server/src/session.rs` | [Source decision](../../crates/samueldb-server/src/session.contract.md#master-clause-reconciliation-r119-m20-008) | Pinned clause M20-008 |
| `crates/samueldb-server/src/session_manager.rs` | [Source decision](../../crates/samueldb-server/src/session_manager.contract.md#master-clause-reconciliation-r120-m53-015) | Pinned clause M53-015 |
| `crates/samueldb-server/src/shutdown.rs` | [Source decision](../../crates/samueldb-server/src/shutdown.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-storage-api/src/batch.rs` | [Source decision](../../crates/samueldb-storage-api/src/batch.contract.md#master-clause-reconciliation-r119-m12-036) | Pinned clause M12-036 |
| `crates/samueldb-storage-api/src/capability.rs` | [Source decision](../../crates/samueldb-storage-api/src/capability.contract.md#master-clause-reconciliation-r117-m12-014) | Pinned clause M12-014 |
| `crates/samueldb-storage-api/src/config.rs` | [Source decision](../../crates/samueldb-storage-api/src/config.contract.md#master-clause-reconciliation-r120-m39-164) | Pinned clause M39-164 |
| `crates/samueldb-storage-api/src/engine.rs` | [Source decision](../../crates/samueldb-storage-api/src/engine.contract.md#master-clause-reconciliation-r119-m12-047) | Pinned clause M12-047 |
| `crates/samueldb-storage-api/src/error.rs` | [Source decision](../../crates/samueldb-storage-api/src/error.contract.md#master-clause-reconciliation-r119-m39-023) | Pinned clause M39-023 |
| `crates/samueldb-storage-api/src/instance.rs` | [Source decision](../../crates/samueldb-storage-api/src/instance.contract.md#master-clause-reconciliation-r120-m39-093) | Pinned clause M39-093 |
| `crates/samueldb-storage-api/src/iterator.rs` | [Source decision](../../crates/samueldb-storage-api/src/iterator.contract.md#master-clause-reconciliation-r120-m14-030) | Pinned clause M14-030 |
| `crates/samueldb-storage-api/src/lib.rs` | [Source decision](../../crates/samueldb-storage-api/src/lib.contract.md#master-clause-reconciliation-r119-m12-001) | Pinned clause M12-001 |
| `crates/samueldb-storage-api/src/media_profile.rs` | [Source decision](../../crates/samueldb-storage-api/src/media_profile.contract.md#master-clause-reconciliation-r119-m12-029) | Pinned clause M12-029 |
| `crates/samueldb-storage-api/src/transaction.rs` | [Source decision](../../crates/samueldb-storage-api/src/transaction.contract.md#master-clause-reconciliation-r119-m14-056) | Pinned clause M14-056 |
| `crates/samueldb-storage-btree/src/cursor.rs` | [Source decision](../../crates/samueldb-storage-btree/src/cursor.contract.md#master-clause-reconciliation-r119-m12-037) | Pinned clause M12-037 |
| `crates/samueldb-storage-btree/src/engine.rs` | [Source decision](../../crates/samueldb-storage-btree/src/engine.contract.md#master-clause-reconciliation-r120-m12-015) | Pinned clause M12-015 |
| `crates/samueldb-storage-btree/src/lib.rs` | [Source decision](../../crates/samueldb-storage-btree/src/lib.contract.md#master-clause-reconciliation-r120-m39-080) | Pinned clause M39-080 |
| `crates/samueldb-storage-btree/src/node.rs` | [Source decision](../../crates/samueldb-storage-btree/src/node.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-storage-btree/src/page.rs` | [Source decision](../../crates/samueldb-storage-btree/src/page.contract.md#master-clause-reconciliation-r119-m39-082) | Pinned clause M39-082 |
| `crates/samueldb-storage-btree/src/tree.rs` | [Source decision](../../crates/samueldb-storage-btree/src/tree.contract.md#master-clause-reconciliation-r118-m12-019) | Pinned clause M12-019 |
| `crates/samueldb-storage-columnar/src/chunk.rs` | [Source decision](../../crates/samueldb-storage-columnar/src/chunk.contract.md#master-clause-reconciliation-r120-m12-039) | Pinned clause M12-039 |
| `crates/samueldb-storage-columnar/src/column.rs` | [Source decision](../../crates/samueldb-storage-columnar/src/column.contract.md#master-clause-reconciliation-r120-m12-038) | Pinned clause M12-038 |
| `crates/samueldb-storage-columnar/src/encoding.rs` | [Source decision](../../crates/samueldb-storage-columnar/src/encoding.contract.md#master-clause-reconciliation-r119-m12-030) | Pinned clause M12-030 |
| `crates/samueldb-storage-columnar/src/engine.rs` | [Source decision](../../crates/samueldb-storage-columnar/src/engine.contract.md#master-clause-reconciliation-r119-m12-022) | Pinned clause M12-022 |
| `crates/samueldb-storage-columnar/src/lib.rs` | [Source decision](../../crates/samueldb-storage-columnar/src/lib.contract.md#master-clause-reconciliation-r120-m39-250) | Pinned clause M39-250 |
| `crates/samueldb-storage-columnar/src/segment.rs` | [Source decision](../../crates/samueldb-storage-columnar/src/segment.contract.md#master-clause-reconciliation-r117-m12-020) | Pinned clause M12-020 |
| `crates/samueldb-storage-lsm/src/bloom.rs` | [Source decision](../../crates/samueldb-storage-lsm/src/bloom.contract.md#master-clause-reconciliation-r120-m12-041) | Pinned clause M12-041 |
| `crates/samueldb-storage-lsm/src/compaction.rs` | [Source decision](../../crates/samueldb-storage-lsm/src/compaction.contract.md#master-clause-reconciliation-r118-m13-005) | Pinned clause M13-005 |
| `crates/samueldb-storage-lsm/src/engine.rs` | [Source decision](../../crates/samueldb-storage-lsm/src/engine.contract.md#master-clause-reconciliation-r119-m12-045) | Pinned clause M12-045 |
| `crates/samueldb-storage-lsm/src/lib.rs` | [Source decision](../../crates/samueldb-storage-lsm/src/lib.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-storage-lsm/src/manifest.rs` | [Source decision](../../crates/samueldb-storage-lsm/src/manifest.contract.md#master-clause-reconciliation-r119-m39-084) | Pinned clause M39-084 |
| `crates/samueldb-storage-lsm/src/memtable.rs` | [Source decision](../../crates/samueldb-storage-lsm/src/memtable.contract.md#master-clause-reconciliation-r120-m14-024) | Pinned clause M14-024 |
| `crates/samueldb-storage-lsm/src/run.rs` | [Source decision](../../crates/samueldb-storage-lsm/src/run.contract.md#master-clause-reconciliation-r118-m12-018) | Pinned clause M12-018 |
| `crates/samueldb-storage-memory/src/engine.rs` | [Source decision](../../crates/samueldb-storage-memory/src/engine.contract.md#master-clause-reconciliation-r119-m12-043) | Pinned clause M12-043 |
| `crates/samueldb-storage-memory/src/lib.rs` | [Source decision](../../crates/samueldb-storage-memory/src/lib.contract.md#master-clause-reconciliation-r120-m39-086) | Pinned clause M39-086 |
| `crates/samueldb-storage-memory/src/snapshot.rs` | [Source decision](../../crates/samueldb-storage-memory/src/snapshot.contract.md#master-clause-reconciliation-r117-m12-016) | Pinned clause M12-016 |
| `crates/samueldb-storage-memory/src/store.rs` | [Source decision](../../crates/samueldb-storage-memory/src/store.contract.md#master-clause-reconciliation-r119-m13-002) | Pinned clause M13-002 |
| `crates/samueldb-storage-native/src/allocator.rs` | [Source decision](../../crates/samueldb-storage-native/src/allocator.contract.md#master-clause-reconciliation-r117-m12-007) | Pinned clause M12-007 |
| `crates/samueldb-storage-native/src/checksum.rs` | [Source decision](../../crates/samueldb-storage-native/src/checksum.contract.md#master-clause-reconciliation-r117-m12-009) | Pinned clause M12-009 |
| `crates/samueldb-storage-native/src/file.rs` | [Source decision](../../crates/samueldb-storage-native/src/file.contract.md#master-clause-reconciliation-r117-m12-005) | Pinned clause M12-005 |
| `crates/samueldb-storage-native/src/free_space.rs` | [Source decision](../../crates/samueldb-storage-native/src/free_space.contract.md#master-clause-reconciliation-r117-m13-013) | Pinned clause M13-013 |
| `crates/samueldb-storage-native/src/io.rs` | [Source decision](../../crates/samueldb-storage-native/src/io.contract.md#master-clause-reconciliation-r118-m12-012) | Pinned clause M12-012 |
| `crates/samueldb-storage-native/src/lib.rs` | [Source decision](../../crates/samueldb-storage-native/src/lib.contract.md#master-clause-reconciliation-r119-m12-002) | Pinned clause M12-002 |
| `crates/samueldb-storage-native/src/manifest.rs` | [Source decision](../../crates/samueldb-storage-native/src/manifest.contract.md#master-clause-reconciliation-r118-m12-006) | Pinned clause M12-006 |
| `crates/samueldb-storage-native/src/page.rs` | [Source decision](../../crates/samueldb-storage-native/src/page.contract.md#master-clause-reconciliation-r117-m12-003) | Pinned clause M12-003 |
| `crates/samueldb-storage-native/src/page_id.rs` | [Source decision](../../crates/samueldb-storage-native/src/page_id.contract.md#master-clause-reconciliation-r119-m12-011) | Pinned clause M12-011 |
| `crates/samueldb-storage-native/src/protected_frame.rs` | [Source decision](../../crates/samueldb-storage-native/src/protected_frame.contract.md#master-clause-reconciliation-r118-m13-014) | Pinned clause M13-014 |
| `crates/samueldb-storage-native/src/recovery.rs` | [Source decision](../../crates/samueldb-storage-native/src/recovery.contract.md#master-clause-reconciliation-r118-m12-013) | Pinned clause M12-013 |
| `crates/samueldb-storage-native/src/segment.rs` | [Source decision](../../crates/samueldb-storage-native/src/segment.contract.md#master-clause-reconciliation-r117-m12-004) | Pinned clause M12-004 |
| `crates/samueldb-stream/src/checkpoint.rs` | [Source decision](../../crates/samueldb-stream/src/checkpoint.contract.md#master-clause-reconciliation-r119-m36-023) | Pinned clause M36-023 |
| `crates/samueldb-stream/src/delivery.rs` | [Source decision](../../crates/samueldb-stream/src/delivery.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-stream/src/lib.rs` | [Source decision](../../crates/samueldb-stream/src/lib.contract.md#master-clause-reconciliation-r120-m39-208) | Pinned clause M39-208 |
| `crates/samueldb-stream/src/publisher.rs` | [Source decision](../../crates/samueldb-stream/src/publisher.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-stream/src/restart_resume.rs` | [Source decision](../../crates/samueldb-stream/src/restart_resume.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-stream/src/stream.rs` | [Source decision](../../crates/samueldb-stream/src/stream.contract.md#local-profile-reconciliation-r121) | Local design |
| `crates/samueldb-stream/src/subscriber.rs` | [Source decision](../../crates/samueldb-stream/src/subscriber.contract.md#master-clause-reconciliation-r118-m14-052) | Pinned clause M14-052 |
| `crates/samueldb-sync/src/change.rs` | [Source decision](../../crates/samueldb-sync/src/change.contract.md#master-clause-reconciliation-r118-m14-058) | Pinned clause M14-058 |
| `crates/samueldb-sync/src/checkpoint.rs` | [Source decision](../../crates/samueldb-sync/src/checkpoint.contract.md#master-clause-reconciliation-r118-m19-046) | Pinned clause M19-046 |
| `crates/samueldb-sync/src/conflict.rs` | [Source decision](../../crates/samueldb-sync/src/conflict.contract.md#master-clause-reconciliation-r117-m14-053) | Pinned clause M14-053 |
| `crates/samueldb-sync/src/lib.rs` | [Source decision](../../crates/samueldb-sync/src/lib.contract.md#master-clause-reconciliation-r119-m18-008) | Pinned clause M18-008 |
| `crates/samueldb-sync/src/offline.rs` | [Source decision](../../crates/samueldb-sync/src/offline.contract.md#master-clause-reconciliation-r119-m19-044) | Pinned clause M19-044 |
| `crates/samueldb-sync/src/reconciliation.rs` | [Source decision](../../crates/samueldb-sync/src/reconciliation.contract.md#master-clause-reconciliation-r118-m19-048) | Pinned clause M19-048 |
| `crates/samueldb-sync/src/schema_sync.rs` | [Source decision](../../crates/samueldb-sync/src/schema_sync.contract.md#master-clause-reconciliation-r117-m19-049) | Pinned clause M19-049 |
| `crates/samueldb-sync/src/synchronizer.rs` | [Source decision](../../crates/samueldb-sync/src/synchronizer.contract.md#master-clause-reconciliation-r117-m19-050) | Pinned clause M19-050 |
| `crates/samueldb-testkit/src/contract_lint.rs` | [Source decision](../../crates/samueldb-testkit/src/contract_lint.contract.md#master-clause-reconciliation-r120-m47-008) | Pinned clause M47-008 |
| `crates/samueldb-testkit/src/database.rs` | [Source decision](../../crates/samueldb-testkit/src/database.contract.md#master-clause-reconciliation-r120-m41-002) | Pinned clause M41-002 |
| `crates/samueldb-testkit/src/fault_injection.rs` | [Source decision](../../crates/samueldb-testkit/src/fault_injection.contract.md#master-clause-reconciliation-r118-m50-016) | Pinned clause M50-016 |
| `crates/samueldb-testkit/src/fixtures.rs` | [Source decision](../../crates/samueldb-testkit/src/fixtures.contract.md#master-clause-reconciliation-r120-m45-009) | Pinned clause M45-009 |
| `crates/samueldb-testkit/src/lib.rs` | [Source decision](../../crates/samueldb-testkit/src/lib.contract.md#master-clause-reconciliation-r120-m49-012) | Pinned clause M49-012 |
| `crates/samueldb-testkit/src/property.rs` | [Source decision](../../crates/samueldb-testkit/src/property.contract.md#master-clause-reconciliation-r118-m40-016) | Pinned clause M40-016 |
| `crates/samueldb-testkit/src/recovery.rs` | [Source decision](../../crates/samueldb-testkit/src/recovery.contract.md#master-clause-reconciliation-r119-m42-004) | Pinned clause M42-004 |
| `crates/samueldb-testkit/src/safe_rust_gate.rs` | [Source decision](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#master-clause-reconciliation-r119-m47-004) | Pinned clause M47-004 |
| `crates/samueldb-testkit/src/storage.rs` | [Source decision](../../crates/samueldb-testkit/src/storage.contract.md#master-clause-reconciliation-r119-m41-006) | Pinned clause M41-006 |
| `crates/samueldb-testkit/src/transactions.rs` | [Source decision](../../crates/samueldb-testkit/src/transactions.contract.md#master-clause-reconciliation-r118-m42-008) | Pinned clause M42-008 |
| `crates/samueldb-transaction/src/closed_scope.rs` | [Source decision](../../crates/samueldb-transaction/src/closed_scope.contract.md#master-clause-reconciliation-r118-m14-019) | Pinned clause M14-019 |
| `crates/samueldb-transaction/src/commit.rs` | [Source decision](../../crates/samueldb-transaction/src/commit.contract.md#master-clause-reconciliation-r117-m14-004) | Pinned clause M14-004 |
| `crates/samueldb-transaction/src/deadlock.rs` | [Source decision](../../crates/samueldb-transaction/src/deadlock.contract.md#master-clause-reconciliation-r117-m14-015) | Pinned clause M14-015 |
| `crates/samueldb-transaction/src/durability.rs` | [Source decision](../../crates/samueldb-transaction/src/durability.contract.md#master-clause-reconciliation-r118-m14-061) | Pinned clause M14-061 |
| `crates/samueldb-transaction/src/isolation.rs` | [Source decision](../../crates/samueldb-transaction/src/isolation.contract.md#master-clause-reconciliation-r117-m14-009) | Pinned clause M14-009 |
| `crates/samueldb-transaction/src/job_receipts.rs` | [Source decision](../../crates/samueldb-transaction/src/job_receipts.contract.md#master-clause-reconciliation-r117-m14-062) | Pinned clause M14-062 |
| `crates/samueldb-transaction/src/lib.rs` | [Source decision](../../crates/samueldb-transaction/src/lib.contract.md#master-clause-reconciliation-r117-m14-001) | Pinned clause M14-001 |
| `crates/samueldb-transaction/src/manager.rs` | [Source decision](../../crates/samueldb-transaction/src/manager.contract.md#master-clause-reconciliation-r118-m14-025) | Pinned clause M14-025 |
| `crates/samueldb-transaction/src/retry.rs` | [Source decision](../../crates/samueldb-transaction/src/retry.contract.md#master-clause-reconciliation-r117-m14-014) | Pinned clause M14-014 |
| `crates/samueldb-transaction/src/rollback.rs` | [Source decision](../../crates/samueldb-transaction/src/rollback.contract.md#master-clause-reconciliation-r117-m14-016) | Pinned clause M14-016 |
| `crates/samueldb-transaction/src/savepoint.rs` | [Source decision](../../crates/samueldb-transaction/src/savepoint.contract.md#master-clause-reconciliation-r117-m14-012) | Pinned clause M14-012 |
| `crates/samueldb-transaction/src/state.rs` | [Source decision](../../crates/samueldb-transaction/src/state.contract.md#master-clause-reconciliation-r117-m14-013) | Pinned clause M14-013 |
| `crates/samueldb-transaction/src/transaction.rs` | [Source decision](../../crates/samueldb-transaction/src/transaction.contract.md#master-clause-reconciliation-r118-m14-005) | Pinned clause M14-005 |
| `crates/samueldb-transaction/src/transaction_id.rs` | [Source decision](../../crates/samueldb-transaction/src/transaction_id.contract.md#master-clause-reconciliation-r117-m14-035) | Pinned clause M14-035 |
| `crates/samueldb-types/src/array.rs` | [Source decision](../../crates/samueldb-types/src/array.contract.md#master-clause-reconciliation-r119-m08-017) | Pinned clause M08-017 |
| `crates/samueldb-types/src/composite.rs` | [Source decision](../../crates/samueldb-types/src/composite.contract.md#master-clause-reconciliation-r117-m08-024) | Pinned clause M08-024 |
| `crates/samueldb-types/src/extension.rs` | [Source decision](../../crates/samueldb-types/src/extension.contract.md#master-clause-reconciliation-r118-m08-053) | Pinned clause M08-053 |
| `crates/samueldb-types/src/lib.rs` | [Source decision](../../crates/samueldb-types/src/lib.contract.md#master-clause-reconciliation-r120-m08-001) | Pinned clause M08-001 |
| `crates/samueldb-types/src/map.rs` | [Source decision](../../crates/samueldb-types/src/map.contract.md#master-clause-reconciliation-r117-m08-020) | Pinned clause M08-020 |
| `crates/samueldb-types/src/optional.rs` | [Source decision](../../crates/samueldb-types/src/optional.contract.md#master-clause-reconciliation-r118-m08-016) | Pinned clause M08-016 |
| `crates/samueldb-types/src/record.rs` | [Source decision](../../crates/samueldb-types/src/record.contract.md#master-clause-reconciliation-r117-m11-005) | Pinned clause M11-005 |
| `crates/samueldb-types/src/reference.rs` | [Source decision](../../crates/samueldb-types/src/reference.contract.md#master-clause-reconciliation-r119-m08-026) | Pinned clause M08-026 |
| `crates/samueldb-types/src/scalar.rs` | [Source decision](../../crates/samueldb-types/src/scalar.contract.md#master-clause-reconciliation-r119-m08-009) | Pinned clause M08-009 |
| `crates/samueldb-types/src/temporal_context.rs` | [Source decision](../../crates/samueldb-types/src/temporal_context.contract.md#master-clause-reconciliation-r120-m08-013) | Pinned clause M08-013 |
| `crates/samueldb-types/src/type_descriptor.rs` | [Source decision](../../crates/samueldb-types/src/type_descriptor.contract.md#master-clause-reconciliation-r118-m08-048) | Pinned clause M08-048 |
| `crates/samueldb-types/src/type_id.rs` | [Source decision](../../crates/samueldb-types/src/type_id.contract.md#master-clause-reconciliation-r119-m08-043) | Pinned clause M08-043 |
| `crates/samueldb-types/src/type_version.rs` | [Source decision](../../crates/samueldb-types/src/type_version.contract.md#master-clause-reconciliation-r117-m08-044) | Pinned clause M08-044 |
| `crates/samueldb-types/src/validation.rs` | [Source decision](../../crates/samueldb-types/src/validation.contract.md#master-clause-reconciliation-r120-m08-047) | Pinned clause M08-047 |
| `crates/samueldb-types/src/value.rs` | [Source decision](../../crates/samueldb-types/src/value.contract.md#master-clause-reconciliation-r121-m08-002) | Pinned clause M08-002 |
| `crates/samueldb-wal/src/archive.rs` | [Source decision](../../crates/samueldb-wal/src/archive.contract.md#master-clause-reconciliation-r117-m14-045) | Pinned clause M14-045 |
| `crates/samueldb-wal/src/flush.rs` | [Source decision](../../crates/samueldb-wal/src/flush.contract.md#master-clause-reconciliation-r117-m14-040) | Pinned clause M14-040 |
| `crates/samueldb-wal/src/lib.rs` | [Source decision](../../crates/samueldb-wal/src/lib.contract.md#master-clause-reconciliation-r119-m39-097) | Pinned clause M39-097 |
| `crates/samueldb-wal/src/log.rs` | [Source decision](../../crates/samueldb-wal/src/log.contract.md#master-clause-reconciliation-r120-m14-060) | Pinned clause M14-060 |
| `crates/samueldb-wal/src/reader.rs` | [Source decision](../../crates/samueldb-wal/src/reader.contract.md#master-clause-reconciliation-r117-m14-042) | Pinned clause M14-042 |
| `crates/samueldb-wal/src/record.rs` | [Source decision](../../crates/samueldb-wal/src/record.contract.md#master-clause-reconciliation-r118-m14-034) | Pinned clause M14-034 |
| `crates/samueldb-wal/src/sequence.rs` | [Source decision](../../crates/samueldb-wal/src/sequence.contract.md#master-clause-reconciliation-r118-m14-036) | Pinned clause M14-036 |
| `crates/samueldb-wal/src/validation.rs` | [Source decision](../../crates/samueldb-wal/src/validation.contract.md#master-clause-reconciliation-r118-m14-037) | Pinned clause M14-037 |
| `crates/samueldb-wal/src/writer.rs` | [Source decision](../../crates/samueldb-wal/src/writer.contract.md#master-clause-reconciliation-r118-m14-038) | Pinned clause M14-038 |
| `examples/arbitrary_precision/src/main.rs` | [Source decision](../../examples/arbitrary_precision/src/main.contract.md#master-clause-reconciliation-r118-m40-008) | Pinned clause M40-008 |
| `examples/backup_restore/src/main.rs` | [Source decision](../../examples/backup_restore/src/main.contract.md#master-clause-reconciliation-r120-m50-008) | Pinned clause M50-008 |
| `examples/distributed/src/main.rs` | [Source decision](../../examples/distributed/src/main.contract.md#master-clause-reconciliation-r119-m43-003) | Pinned clause M43-003 |
| `examples/document/src/main.rs` | [Source decision](../../examples/document/src/main.contract.md#local-profile-reconciliation-r121) | Local design |
| `examples/embedded/src/main.rs` | [Source decision](../../examples/embedded/src/main.contract.md#master-clause-reconciliation-r120-m46-004) | Pinned clause M46-004 |
| `examples/graph/src/main.rs` | [Source decision](../../examples/graph/src/main.contract.md#master-clause-reconciliation-r120-m46-007) | Pinned clause M46-007 |
| `examples/relational/src/main.rs` | [Source decision](../../examples/relational/src/main.contract.md#master-clause-reconciliation-r120-m46-003) | Pinned clause M46-003 |
| `examples/transactions/src/main.rs` | [Source decision](../../examples/transactions/src/main.contract.md#master-clause-reconciliation-r117-m42-009) | Pinned clause M42-009 |
| `examples/vector/src/main.rs` | [Source decision](../../examples/vector/src/main.contract.md#master-clause-reconciliation-r120-m40-002) | Pinned clause M40-002 |
| `fuzz/fuzz_targets/encoding_decode.rs` | [Source decision](../../fuzz/fuzz_targets/encoding_decode.contract.md#master-clause-reconciliation-r117-m45-003) | Pinned clause M45-003 |
| `fuzz/fuzz_targets/numeric_parse.rs` | [Source decision](../../fuzz/fuzz_targets/numeric_parse.contract.md#master-clause-reconciliation-r117-m40-009) | Pinned clause M40-009 |
| `fuzz/fuzz_targets/protocol_decode.rs` | [Source decision](../../fuzz/fuzz_targets/protocol_decode.contract.md#master-clause-reconciliation-r118-m44-006) | Pinned clause M44-006 |
| `fuzz/fuzz_targets/query_parse.rs` | [Source decision](../../fuzz/fuzz_targets/query_parse.contract.md#master-clause-reconciliation-r119-m45-005) | Pinned clause M45-005 |
| `fuzz/fuzz_targets/schema_parse.rs` | [Source decision](../../fuzz/fuzz_targets/schema_parse.contract.md#master-clause-reconciliation-r119-m45-004) | Pinned clause M45-004 |
| `fuzz/fuzz_targets/wal_replay.rs` | [Source decision](../../fuzz/fuzz_targets/wal_replay.contract.md#master-clause-reconciliation-r119-m41-005) | Pinned clause M41-005 |
| `sdks/rust/src/lib.rs` | [Source decision](../../sdks/rust/src/lib.contract.md#master-clause-reconciliation-r117-m27-013) | Pinned clause M27-013 |
| `tests/compatibility/driver_protocol.rs` | [Source decision](../../tests/compatibility/driver_protocol.contract.md#master-clause-reconciliation-r117-m50-015) | Pinned clause M50-015 |
| `tests/compatibility/extension_versions.rs` | [Source decision](../../tests/compatibility/extension_versions.contract.md#master-clause-reconciliation-r121-m26-009) | Pinned clause M26-009 |
| `tests/compatibility/opaque_outcome_adapters.rs` | [Source decision](../../tests/compatibility/opaque_outcome_adapters.contract.md#master-clause-reconciliation-r118-m42-013) | Pinned clause M42-013 |
| `tests/compatibility/protected_bootstrap_metadata.rs` | [Source decision](../../tests/compatibility/protected_bootstrap_metadata.contract.md#master-clause-reconciliation-r119-m41-007) | Pinned clause M41-007 |
| `tests/compatibility/schema_versions.rs` | [Source decision](../../tests/compatibility/schema_versions.contract.md#master-clause-reconciliation-r120-m49-009) | Pinned clause M49-009 |
| `tests/compatibility/storage_formats.rs` | [Source decision](../../tests/compatibility/storage_formats.contract.md#master-clause-reconciliation-r118-m41-012) | Pinned clause M41-012 |
| `tests/compatibility/w1_scoped_sessions.rs` | [Source decision](../../tests/compatibility/w1_scoped_sessions.contract.md#master-clause-reconciliation-r118-m44-002) | Pinned clause M44-002 |
| `tests/fault/distributed_prepared_recovery.rs` | [Source decision](../../tests/fault/distributed_prepared_recovery.contract.md#master-clause-reconciliation-r117-m43-010) | Pinned clause M43-010 |
| `tests/fault/live_authorization.rs` | [Source decision](../../tests/fault/live_authorization.contract.md#master-clause-reconciliation-r119-m44-005) | Pinned clause M44-005 |
| `tests/fault/network_partition.rs` | [Source decision](../../tests/fault/network_partition.contract.md#master-clause-reconciliation-r118-m43-002) | Pinned clause M43-002 |
| `tests/fault/offline_grant_expiry.rs` | [Source decision](../../tests/fault/offline_grant_expiry.contract.md#master-clause-reconciliation-r120-m50-011) | Pinned clause M50-011 |
| `tests/fault/offline_reconnect_disposition.rs` | [Source decision](../../tests/fault/offline_reconnect_disposition.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/fault/online_index_cutover.rs` | [Source decision](../../tests/fault/online_index_cutover.contract.md#master-clause-reconciliation-r120-m50-010) | Pinned clause M50-010 |
| `tests/fault/process_crash.rs` | [Source decision](../../tests/fault/process_crash.contract.md#master-clause-reconciliation-r117-m41-004) | Pinned clause M41-004 |
| `tests/fault/protected_storage.rs` | [Source decision](../../tests/fault/protected_storage.contract.md#master-clause-reconciliation-r117-m44-008) | Pinned clause M44-008 |
| `tests/fault/replica_failure.rs` | [Source decision](../../tests/fault/replica_failure.contract.md#master-clause-reconciliation-r118-m43-004) | Pinned clause M43-004 |
| `tests/fault/serializable_predicate_fences.rs` | [Source decision](../../tests/fault/serializable_predicate_fences.contract.md#master-clause-reconciliation-r119-m42-003) | Pinned clause M42-003 |
| `tests/fault/storage_failure.rs` | [Source decision](../../tests/fault/storage_failure.contract.md#master-clause-reconciliation-r117-m41-013) | Pinned clause M41-013 |
| `tests/integration/adaptive_shadow_and_rollback.rs` | [Source decision](../../tests/integration/adaptive_shadow_and_rollback.contract.md#master-clause-reconciliation-r121-m57-011) | Pinned clause M57-011 |
| `tests/integration/advanced_feature_contracts.rs` | [Source decision](../../tests/integration/advanced_feature_contracts.contract.md#master-clause-reconciliation-r118-m49-005) | Pinned clause M49-005 |
| `tests/integration/archive_format_parity.rs` | [Source decision](../../tests/integration/archive_format_parity.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/backup_restore.rs` | [Source decision](../../tests/integration/backup_restore.contract.md#master-clause-reconciliation-r117-m43-012) | Pinned clause M43-012 |
| `tests/integration/composition_profiles.rs` | [Source decision](../../tests/integration/composition_profiles.contract.md#master-clause-reconciliation-r120-m50-017) | Pinned clause M50-017 |
| `tests/integration/crash_recovery.rs` | [Source decision](../../tests/integration/crash_recovery.contract.md#master-clause-reconciliation-r119-m41-009) | Pinned clause M41-009 |
| `tests/integration/database_lifecycle.rs` | [Source decision](../../tests/integration/database_lifecycle.contract.md#master-clause-reconciliation-r119-m41-011) | Pinned clause M41-011 |
| `tests/integration/distributed_consistency.rs` | [Source decision](../../tests/integration/distributed_consistency.contract.md#master-clause-reconciliation-r119-m43-008) | Pinned clause M43-008 |
| `tests/integration/distributed_faults.rs` | [Source decision](../../tests/integration/distributed_faults.contract.md#master-clause-reconciliation-r118-m43-011) | Pinned clause M43-011 |
| `tests/integration/document_graph_authority.rs` | [Source decision](../../tests/integration/document_graph_authority.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/exact_intervals_and_units.rs` | [Source decision](../../tests/integration/exact_intervals_and_units.contract.md#master-clause-reconciliation-r119-m40-005) | Pinned clause M40-005 |
| `tests/integration/exact_units_and_comparison.rs` | [Source decision](../../tests/integration/exact_units_and_comparison.contract.md#master-clause-reconciliation-r120-m40-013) | Pinned clause M40-013 |
| `tests/integration/external_read_language_profiles.rs` | [Source decision](../../tests/integration/external_read_language_profiles.contract.md#master-clause-reconciliation-r120-m50-003) | Pinned clause M50-003 |
| `tests/integration/federation.rs` | [Source decision](../../tests/integration/federation.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/forecast_explain_rebuild.rs` | [Source decision](../../tests/integration/forecast_explain_rebuild.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/frontier_and_membership.rs` | [Source decision](../../tests/integration/frontier_and_membership.contract.md#master-clause-reconciliation-r117-m43-006) | Pinned clause M43-006 |
| `tests/integration/governance_authority.rs` | [Source decision](../../tests/integration/governance_authority.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/hardware_recovery.rs` | [Source decision](../../tests/integration/hardware_recovery.contract.md#master-clause-reconciliation-r119-m43-005) | Pinned clause M43-005 |
| `tests/integration/idempotency_and_delivery_receipts.rs` | [Source decision](../../tests/integration/idempotency_and_delivery_receipts.contract.md#master-clause-reconciliation-r117-m42-007) | Pinned clause M42-007 |
| `tests/integration/isolation.rs` | [Source decision](../../tests/integration/isolation.contract.md#master-clause-reconciliation-r117-m42-010) | Pinned clause M42-010 |
| `tests/integration/kv_cas_and_pinned_range.rs` | [Source decision](../../tests/integration/kv_cas_and_pinned_range.contract.md#master-clause-reconciliation-r120-m41-003) | Pinned clause M41-003 |
| `tests/integration/media_extraction.rs` | [Source decision](../../tests/integration/media_extraction.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/media_search.rs` | [Source decision](../../tests/integration/media_search.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/model_interoperability.rs` | [Source decision](../../tests/integration/model_interoperability.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/multimodal_assets.rs` | [Source decision](../../tests/integration/multimodal_assets.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/multimodal_qualification.rs` | [Source decision](../../tests/integration/multimodal_qualification.contract.md#master-clause-reconciliation-r120-m50-013) | Pinned clause M50-013 |
| `tests/integration/numeric_extended_profiles.rs` | [Source decision](../../tests/integration/numeric_extended_profiles.contract.md#master-clause-reconciliation-r117-m40-007) | Pinned clause M40-007 |
| `tests/integration/numeric_roundtrip.rs` | [Source decision](../../tests/integration/numeric_roundtrip.contract.md#master-clause-reconciliation-r117-m40-010) | Pinned clause M40-010 |
| `tests/integration/offline_scope_and_merge.rs` | [Source decision](../../tests/integration/offline_scope_and_merge.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/operational_interfaces.rs` | [Source decision](../../tests/integration/operational_interfaces.contract.md#master-clause-reconciliation-r117-m50-012) | Pinned clause M50-012 |
| `tests/integration/outbox_interchange_and_federation.rs` | [Source decision](../../tests/integration/outbox_interchange_and_federation.contract.md#master-clause-reconciliation-r117-m44-010) | Pinned clause M44-010 |
| `tests/integration/physical_adaptation.rs` | [Source decision](../../tests/integration/physical_adaptation.contract.md#master-clause-reconciliation-r121-m07-006) | Pinned clause M07-006 |
| `tests/integration/policy_extension_profiles.rs` | [Source decision](../../tests/integration/policy_extension_profiles.contract.md#master-clause-reconciliation-r118-m44-007) | Pinned clause M44-007 |
| `tests/integration/portability.rs` | [Source decision](../../tests/integration/portability.contract.md#master-clause-reconciliation-r118-m50-020) | Pinned clause M50-020 |
| `tests/integration/portable_functions.rs` | [Source decision](../../tests/integration/portable_functions.contract.md#master-clause-reconciliation-r120-m40-006) | Pinned clause M40-006 |
| `tests/integration/protected_media_and_replica_evidence.rs` | [Source decision](../../tests/integration/protected_media_and_replica_evidence.contract.md#master-clause-reconciliation-r119-m44-009) | Pinned clause M44-009 |
| `tests/integration/repartitioning_maintenance_and_signals.rs` | [Source decision](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#master-clause-reconciliation-r118-m43-007) | Pinned clause M43-007 |
| `tests/integration/resource_isolation.rs` | [Source decision](../../tests/integration/resource_isolation.contract.md#master-clause-reconciliation-r119-m42-011) | Pinned clause M42-011 |
| `tests/integration/rounded_symbolic_and_ad.rs` | [Source decision](../../tests/integration/rounded_symbolic_and_ad.contract.md#master-clause-reconciliation-r118-m40-012) | Pinned clause M40-012 |
| `tests/integration/scientific_descriptors.rs` | [Source decision](../../tests/integration/scientific_descriptors.contract.md#master-clause-reconciliation-r121-m10-062) | Pinned clause M10-062 |
| `tests/integration/sdk_compatibility.rs` | [Source decision](../../tests/integration/sdk_compatibility.contract.md#master-clause-reconciliation-r119-m40-014) | Pinned clause M40-014 |
| `tests/integration/sdl_bounded_procedure.rs` | [Source decision](../../tests/integration/sdl_bounded_procedure.contract.md#master-clause-reconciliation-r120-m40-015) | Pinned clause M40-015 |
| `tests/integration/sdl_conformance.rs` | [Source decision](../../tests/integration/sdl_conformance.contract.md#master-clause-reconciliation-r119-m40-004) | Pinned clause M40-004 |
| `tests/integration/sdl_editor_and_migration_profiles.rs` | [Source decision](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#master-clause-reconciliation-r118-m45-008) | Pinned clause M45-008 |
| `tests/integration/security_isolation.rs` | [Source decision](../../tests/integration/security_isolation.contract.md#master-clause-reconciliation-r120-m50-009) | Pinned clause M50-009 |
| `tests/integration/sparse_views_and_ocr_exports.rs` | [Source decision](../../tests/integration/sparse_views_and_ocr_exports.contract.md#master-clause-reconciliation-r120-m46-005) | Pinned clause M46-005 |
| `tests/integration/storage_reorganization_and_repair.rs` | [Source decision](../../tests/integration/storage_reorganization_and_repair.contract.md#master-clause-reconciliation-r117-m41-010) | Pinned clause M41-010 |
| `tests/integration/subscription_restart.rs` | [Source decision](../../tests/integration/subscription_restart.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/temporal_and_spatial_profiles.rs` | [Source decision](../../tests/integration/temporal_and_spatial_profiles.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/integration/transaction_atomicity.rs` | [Source decision](../../tests/integration/transaction_atomicity.contract.md#master-clause-reconciliation-r118-m42-002) | Pinned clause M42-002 |
| `tests/integration/transaction_boundaries.rs` | [Source decision](../../tests/integration/transaction_boundaries.contract.md#master-clause-reconciliation-r118-m42-006) | Pinned clause M42-006 |
| `tests/integration/typed_document_patch.rs` | [Source decision](../../tests/integration/typed_document_patch.contract.md#master-clause-reconciliation-r119-m42-005) | Pinned clause M42-005 |
| `tests/integration/typed_language_effects.rs` | [Source decision](../../tests/integration/typed_language_effects.contract.md#local-profile-reconciliation-r121) | Local design |
| `tests/security/authorization.rs` | [Source decision](../../tests/security/authorization.contract.md#master-clause-reconciliation-r119-m44-003) | Pinned clause M44-003 |
| `tests/security/defensive_assurance.rs` | [Source decision](../../tests/security/defensive_assurance.contract.md#master-clause-reconciliation-r120-m48-004) | Pinned clause M48-004 |
| `tests/security/malformed_inputs.rs` | [Source decision](../../tests/security/malformed_inputs.contract.md#master-clause-reconciliation-r119-m44-011) | Pinned clause M44-011 |
| `tests/security/tenant_isolation.rs` | [Source decision](../../tests/security/tenant_isolation.contract.md#master-clause-reconciliation-r117-m44-004) | Pinned clause M44-004 |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L35: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | L9: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: SamuelDB · Complete per-file source and profile reconciliation | Review section |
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
