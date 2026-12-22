---
document_id: "SDB-DOC-3DAC762303D4AE15268B"
title: "§28: Developer Tools"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M28-developer-tools"
contract_level: 5
design_path: "docs/implementation/master-trace/M28-developer-tools.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F26","F27","F53","F55","F58","F61","F81"]
prior_document_sha256: "a277998c6e1c5a552928274e1d7e18965275a06d3027376947a93f72d833a01a"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a88e05581958e822b984925ceae197a6376d9430e3b8293cb8febe94c12397bc"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §28: Developer Tools

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1221-L1234). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M28-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1221-L1221) | Planned tools: | Cross-cutting | [Developer ecosystem profiles and deterministic documentation generation](../46-developer-contracts-and-doc-generation.md): Grouped tools have read-only defaults and shared API qualification |
| [M28-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1223-L1223) | - SamuelDB CLI. | Existing | [F55: Studio, schema designer, queries and observation](../features/F55.md): CLI previews and resolves authorized operation receipts |
| [M28-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1224-L1224) | - SamuelDB Studio. | Existing | [F55: Studio, schema designer, queries and observation](../features/F55.md): Studio binds actual local or remote profile, session, policy and target |
| [M28-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1225-L1225) | - Schema Designer. | Existing | [F55: Studio, schema designer, queries and observation](../features/F55.md): Schema designer prepares scoped versioned DDL preview and execution fence |
| [M28-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1226-L1226) | - Query Workbench. | Existing | [F55: Studio, schema designer, queries and observation](../features/F55.md): Workbench output carries bounded typed values, accuracy and actual decision |
| [M28-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1227-L1227) | - Query Plan Explorer. | Existing | [F55: Studio, schema designer, queries and observation](../features/F55.md): Plan explorer exposes scoped explain with redaction, not privileged storage access |
| [M28-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1228-L1228) | - Database Inspector. | Existing | [F55: Studio, schema designer, queries and observation](../features/F55.md): Read-only inspection of permitted metadata, actual readiness and state |
| [M28-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1229-L1229) | - Data Import and Export tools. | Existing | [F61: Lossless typed interchange](../features/F61.md): Lossless interchange controls mapping, metadata and approved import/export |
| [M28-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1230-L1230) | - Migration Assistant. | Existing | [F27: Schema/import migration and Vimbai parity](../features/F27.md): Migration staging, verification, cutover and safe rollback |
| [M28-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1231-L1231) | - Monitoring Dashboard. | Existing | [F26: Standalone readiness, support and audit](../features/F26.md): Operational observability exposes qualified health and resource state |
| [M28-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1232-L1232) | - Backup Manager. | Existing | [F58: Packaging, versioned upgrades and disaster recovery](../features/F58.md): Backup and restore preview/verification without source overwrite |
| [M28-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1233-L1233) | - Extension Development Kit. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Provider kit publishes approved manifest/capability and sandbox lifecycle |
| [M28-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1234-L1234) | - Documentation Generator. | Existing | [F81: Ecosystem releases and deterministic documentation generation](../features/F81.md): Deterministic reference generation with exact-version evidence |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
